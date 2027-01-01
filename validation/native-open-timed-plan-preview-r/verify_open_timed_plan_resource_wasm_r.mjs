// Independent Node actual recorded data oracle. JSON.parse is external only.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
const [wasm,rawDir,longFile,oldFile]=process.argv.slice(2);
assert(wasm&&rawDir&&longFile&&oldFile,'usage WASM ACTUAL-F-RCASE-DIR LONG_OPEN_RAW OLD_LONG_RAW');
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{});
const w=instance.exports,prefix='nv_view_open_timed_';
const call=(n,...args)=>w[prefix+n](...args);
const u=x=>BigInt.asUintN(64,x);
const bits=x=>BigInt('0x'+x);
const split=x=>[u(x),u(x>>64n)];
const owners=x=>x.flat();
const method=x=>({initial:0n,be:1n,bdf2:2n,event:3n})[x];
const f64=x=>{const v=new DataView(new ArrayBuffer(8));v.setBigUint64(0,x);return v.getFloat64(0);};
const fields=(f,n)=>Array.from({length:n},(_,i)=>u(f(i)));
const point=()=>Array.from({length:call('point_count')},(_,i)=>fields(k=>call('point_field',i,k),69));
const prog=()=>fields(k=>call('progress_field',k),26);
const read=x=>fs.readFileSync(path.join(rawDir,x+'.ndjson'));
function rows(raw){
 // Preserve integer tokens exactly, including u128, without changing string tokens.
 return raw.toString('utf8').trimEnd().split('\n').map(l=>JSON.parse(
 l.replace(/"(?:\\.|[^"\\])*"|-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?/g,s=>s[0]==='"'?s:/^-?\d+$/.test(s)?'"@I'+s+'"':s),
 (_,x)=>typeof x==='string'&&/^@I-?\d+$/.test(x)?BigInt(x.slice(2)):x));
}
const rank=x=>({singleton:1n,weakly_chained_dominant:2n})[x];
const proof=q=>[q.ground_root,q.open_devices,...split(q.gauge_authorized),q.csc_nnz,...q.csc_ptr_owner,...q.csc_row_owner,...q.csc_value_owner,...split(q.canonical_prepaid),rank(q.rank),...split(q.rank_authorized)];
function points(raw,index){
 let state,chosen,previous,all=[];
 for(const r of rows(raw)){
  if(r.kind==='state_begin'){state=r;chosen=undefined;}
  if(r.kind==='observations'){const a=r.values.find(x=>x.index===index);if(a)chosen=a;}
  if(r.kind==='state_end'){
   assert(state&&chosen);const s=state;
   const b=[s.ordinal,bits(s.time_bits),index,chosen.unit==='V'?0n:1n,bits(chosen.bits),method(s.method),s.lineage,BigInt(s.predecessor!==null),s.predecessor??0n,BigInt(s.older_lineage!==null),s.older_lineage??0n,...s.x_owner_id,BigInt(s.h_bits!==null),s.h_bits===null?0n:bits(s.h_bits),...owners(s.drive_owner_ids)];
   const a=proof(s.open_proof);assert.equal(a.length,16);
   if(s.method==='event'){assert(previous);assert.equal(b[1],previous[1]);assert.equal(b[0],previous[0]+1n);b.push(1n,previous[0],previous[1],previous[4],previous[6],previous[5],previous[11],previous[12],...previous.slice(15,21));}
   else b.push(...Array(14).fill(0n));
   b.push(1n,...a);
   if(s.method==='event')b.push(1n,...previous.slice(36,52));else b.push(...Array(17).fill(0n));
   assert.equal(b.length,69);all.push(b);previous=b;
  }
 }
 return all;
}
function oracle(all,shift){
 const map=new Map();for(const p of all){const k=(p[0]>>BigInt(shift)).toString()+'-'+(p[5]===3n);if(!map.has(k))map.set(k,[]);map.get(k).push(p);}
 const out=new Map();for(const v of map.values()){let lo=v[0],hi=v[0];for(const p of v){if(f64(p[4])<f64(lo[4]))lo=p;if(f64(p[4])>f64(hi[4]))hi=p;}for(const p of [v[0],v.at(-1),lo,hi])out.set(p[0],p);}
 return [...out.values()].sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:0);
}
function feed(raw,chunk){for(let i=0;i<raw.length;i+=chunk){const c=raw.subarray(i,i+chunk);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),c.length).set(c);assert.equal(call('feed',c.length),0);}}
function reset(raw,index,budget,limit=1048576n){assert.equal(call('reset',index,budget,BigInt(raw.length),BigInt(raw.length),limit),0);assert.equal(w.nv_view_timed_header_present(),0);assert.equal(w.nv_view_event_header_present(),0);assert.equal(w.nv_view_header_present(),0);}
const snapshot=()=>[call('status'),call('error_code'),u(call('error_offset')),prog(),point()];
assert.equal(w.nv_view_chunk_capacity(),65536);
const long=fs.readFileSync(longFile),old=fs.readFileSync(oldFile);
const cases=[[long,0n,1,8],[long,1n,1,13],[read('fixed_two_v-0-2'),0n,1,8],[read('positive_text5-0-1'),0n,1,8],[read('scale_100k-99999-1'),99999n,1,8],[read('floating-0-1'),0n,3,8],[read('singular-0-1'),0n,3,8],[read('unproven-0-2'),0n,3,8]];
for(const [raw,index,status,budget] of cases){
 const all=points(raw,index);
 for(const chunk of [65536,37]){
  reset(raw,index,budget);feed(raw,chunk);assert.equal(call('end_present'),1);assert.equal(call('finish'),status);
  const p=prog();assert.equal(p[0],BigInt(raw.length));assert.equal(p[1],p[0]);assert.equal(p[8],BigInt(all.length));assert.equal(p[6],BigInt(all.filter(q=>q[5]===3n).length));assert.ok(p[11]>0n&&p[11]<=1048576n);assert.deepEqual(point(),oracle(all,Number(p[12])));
  const snap=snapshot();assert.equal(call('feed',65537),status);assert.equal(call('cancel'),status);assert.deepEqual(snapshot(),snap);
  if(status===3){
   assert.equal(call('failure_present'),1);
   const f=fields(k=>call('failure_field',k),65),r=rows(raw).find(x=>x.kind==='failure'),d=r.open_diagnostic;
   assert.equal(f[0],1n);assert.equal(f[4],13n);assert.equal(f[16],1n);
   const cause={floating:1n,singular_witness:2n,unproven:3n};assert.equal(f[17],cause[d.cause]);
   const g=d.gauge;assert.equal(f[18],1n);assert.equal(f[19],g.outcome==='referenced'?1n:2n);assert.equal(f[20],g.ground_root);assert.equal(f[24],g.open_devices);assert.deepEqual(f.slice(25,27),split(g.authorized));
   if(g.outcome==='floating'){assert.deepEqual(f.slice(21,24),[1n,g.node,g.component_root]);assert.equal(f[27],0n);assert.equal(f[37],0n);}
   else{const c=d.canonical;const k=d.rank;assert.equal(f[27],1n);assert.deepEqual(f.slice(28,37),[c.nnz,...split(c.prepaid),...c.ptr_owner,...c.row_owner,...c.value_owner]);assert.equal(f[37],1n);assert.equal(f[38],k.outcome==='singular_witness'?2n:3n);assert.deepEqual(f.slice(49,51),split(k.authorized));}
   assert.equal(f[51],0n);
  }
 }
}
const raw=read('fixed_two_v-0-2'),first=raw.indexOf(10)+1;
reset(raw,0n,8);feed(raw.subarray(0,first),65536);const cap=prog()[11];assert(cap>0n);
reset(raw,0n,8,cap-1n);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),first).set(raw.subarray(0,first));assert.equal(call('feed',first),5);assert.equal(call('error_code'),11);assert.equal(call('header_present'),1);assert.equal(call('point_count'),0);assert.equal(prog()[11],0n);assert.equal(prog()[7],0n);
reset(raw,0n,8);assert.equal(call('feed',65537),5);assert.equal(call('error_code'),3);assert.equal(prog()[0],0n);
assert.equal(w.nv_view_timed_reset(0n,8,BigInt(old.length),BigInt(old.length),1048576n),0);
assert.equal(call('point_count'),0);assert.equal(call('header_present'),0);
for(let i=0;i<old.length;i+=65536){const c=old.subarray(i,i+65536);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),c.length).set(c);assert.equal(w.nv_view_timed_feed(c.length),0);}
assert.equal(w.nv_view_timed_finish(),1);assert.equal(call('point_count'),0);
reset(raw,0n,8);assert.equal(w.nv_view_timed_point_count(),0);
console.log('G2 actual open timed-plan WASM bounded/proof/old-slot ABI R passed');
