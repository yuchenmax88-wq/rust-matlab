// Independent actual WASM API/ownership and bounded sampler proof. JSON is
// parsed ONLY HERE, in the external oracle, never in the viewer.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import path from 'node:path';
const [wasm,fixtures,longFile,oldFixtures]=process.argv.slice(2);
assert.ok(wasm&&fixtures&&longFile&&oldFixtures,'usage WASM FIXTURES LONG_FILE OLD_FIXTURES');
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{});
const w=instance.exports;
const u=x=>BigInt.asUintN(64,x);
const bits=s=>BigInt('0x'+s);
const f64=x=>{const v=new DataView(new ArrayBuffer(8));v.setBigUint64(0,x);return v.getFloat64(0);};
const method=x=>({initial:0,be:1,bdf2:2,event:3})[x];
const owners=x=>x.flatMap(z=>z.map(BigInt));
const fields=(f,n)=>Array.from({length:n},(_,i)=>u(f(i)));
const point=()=>Array.from({length:w.nv_view_timed_point_count()},(_,i)=>fields(k=>w.nv_view_timed_point_field(i,k),35));
const prog=()=>fields(w.nv_view_timed_progress_field,26);
const snapshot=()=>[w.nv_view_timed_status(),w.nv_view_timed_error_code(),u(w.nv_view_timed_error_offset()),prog(),point()];
function feed(raw,len=65536){for(let i=0;i<raw.length;i+=len){const c=raw.subarray(i,i+len);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),c.length).set(c);assert.equal(w.nv_view_timed_feed(c.length),0);}}
function points(raw,index){
 let state,pv,prev,all=[];
 for(const row of raw.toString('utf8').trimEnd().split('\n').map(JSON.parse)){
  if(row.kind==='state_begin'){state=row;pv=undefined;}
  if(row.kind==='observations'){const v=row.values.find(x=>x.index===index);if(v)pv=v;}
  if(row.kind==='state_end'){
   assert.ok(state&&pv);const s=state,q=[BigInt(s.ordinal),bits(s.time_bits),BigInt(index),pv.unit==='V'?0n:1n,bits(pv.bits),BigInt(method(s.method)),BigInt(s.lineage),BigInt(s.predecessor!==null),BigInt(s.predecessor??0),BigInt(s.older_lineage!==null),BigInt(s.older_lineage??0),...s.x_owner_id.map(BigInt),BigInt(s.h_bits!==null),s.h_bits===null?0n:bits(s.h_bits),...owners(s.drive_owner_ids)];
   if(s.method==='event'){assert.ok(prev);assert.equal(q[1],prev[1]);assert.equal(q[0],prev[0]+1n);q.push(1n,prev[0],prev[1],prev[4],prev[6],prev[5],prev[11],prev[12],...prev.slice(15,21));}else q.push(...Array(14).fill(0n));
   assert.equal(q.length,35);all.push(q);prev=q;
  }
 }
 return all;
}
function oracle(all,shift){
 const map=new Map();
 for(const p of all){const key=(p[0]>>BigInt(shift)).toString()+'-'+(p[5]===3n);if(!map.has(key))map.set(key,[]);map.get(key).push(p);}
 const out=new Map();for(const v of map.values()){let lo=v[0],hi=v[0];for(const p of v){if(f64(p[4])<f64(lo[4]))lo=p;if(f64(p[4])>f64(hi[4]))hi=p;}for(const p of [v[0],v.at(-1),lo,hi])out.set(p[0],p);}return [...out.values()].sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:0);
}
assert.equal(w.nv_view_chunk_capacity(),65536);
const long=fs.readFileSync(longFile);
assert.equal(crypto.createHash('sha256').update(long).digest('hex'),'574b86dd4fc32d2d48bc9f555889de746c9302fc8a6cea87703510a1dcfe6af5');
for(const [raw,index,status,budget] of [[long,0,1,8],[long,4,1,13],[fs.readFileSync(path.join(fixtures,'full.ndjson')),0,1,8],[fs.readFileSync(path.join(fixtures,'range.ndjson')),4,1,8],[fs.readFileSync(path.join(fixtures,'failure.ndjson')),0,3,8],[fs.readFileSync(path.join(fixtures,'exterior.ndjson')),0,3,8]]){
 const all=points(raw,index);
 for(const chunk of [65536,37]){
  assert.equal(w.nv_view_timed_reset(BigInt(index),budget,BigInt(raw.length),BigInt(raw.length),1048576n),0);
  assert.equal(w.nv_view_header_present(),0);assert.equal(w.nv_view_event_header_present(),0);
  feed(raw,chunk);assert.equal(w.nv_view_timed_status(),0);assert.equal(w.nv_view_timed_end_present(),1);
  assert.equal(w.nv_view_timed_finish(),status);assert.equal(w.nv_view_timed_error_code(),0);
  const p=prog();assert.equal(p[0],BigInt(raw.length));assert.equal(p[1],p[0]);assert.equal(p[8],BigInt(all.length));assert.equal(p[6],BigInt(all.filter(x=>x[5]===3n).length));assert.ok(p[11]>0n&&p[11]<=1048576n);
  assert.deepEqual(point(),oracle(all,Number(p[12])));assert.equal(p[15],p[6]);assert.equal(p[17],BigInt(point().filter(x=>x[21]===1n).length));
  const snap=snapshot();assert.equal(w.nv_view_timed_feed(65537),status);assert.equal(w.nv_view_timed_cancel(),status);assert.deepEqual(snapshot(),snap);
  if(status===3){assert.equal(w.nv_view_timed_failure_present(),1);const f=fields(w.nv_view_timed_failure_field,16);assert.equal(f[0],1n);if(raw.toString().includes('\"cause\":\"sample\"')){assert.equal(f[3],7n);assert.equal(f[4],9n);assert.equal(f[5],7n);assert.equal(f[6],11n);}}
 }
}
const raw=fs.readFileSync(path.join(fixtures,'full.ndjson'));const first=raw.indexOf(10)+1;
assert.equal(w.nv_view_timed_reset(0n,8,BigInt(raw.length),BigInt(raw.length),1048576n),0);feed(raw.subarray(0,first));const actual=prog()[11];assert(actual>0n);
assert.equal(w.nv_view_timed_reset(0n,8,BigInt(raw.length),BigInt(raw.length),actual-1n),0);
new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),first).set(raw.subarray(0,first));assert.equal(w.nv_view_timed_feed(first),5);assert.equal(w.nv_view_timed_error_code(),11);assert.equal(w.nv_view_timed_header_present(),1);assert.equal(w.nv_view_timed_point_count(),0);assert.equal(prog()[11],0n);assert.equal(prog()[7],0n);
assert.equal(w.nv_view_timed_reset(0n,8,BigInt(raw.length),BigInt(raw.length),1048576n),0);assert.equal(w.nv_view_timed_feed(65537),5);assert.equal(w.nv_view_timed_error_code(),3);assert.equal(prog()[0],0n);
const old=fs.readFileSync(path.join(oldFixtures,'two_events.ndjson'));
assert.equal(w.nv_view_event_reset(0n,12,BigInt(old.length),BigInt(old.length),1048576n),0);assert.equal(w.nv_view_timed_header_present(),0);assert.equal(w.nv_view_timed_point_count(),0);
for(let i=0;i<old.length;i+=65536){const c=old.subarray(i,i+65536);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),c.length).set(c);assert.equal(w.nv_view_event_feed(c.length),0);}
assert.equal(w.nv_view_event_finish(),1);assert.equal(w.nv_view_event_header_present(),1);assert.equal(w.nv_view_timed_header_present(),0);assert.equal(w.nv_view_timed_point_count(),0);
assert.equal(w.nv_view_reset(0n,12,0n,1n,1048576n),0);assert.equal(w.nv_view_event_header_present(),0);assert.equal(w.nv_view_timed_header_present(),0);
console.log('actual timed-plan WASM bounded/Before/ABI R passed');
