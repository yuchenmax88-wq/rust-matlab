import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
const [wasm,manifest,fixtures,external]=process.argv.slice(2);
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{}),w=instance.exports;
const g=n=>w['nv_view_general_timed_'+n],u=x=>BigInt.asUintN(64,x).toString(),fields=(f,n)=>Array.from({length:n},(_,i)=>u(f(i)));
const cases=JSON.parse(fs.readFileSync(manifest,'utf8'));
assert.equal(g('abi_version')(),1);
assert.equal(w.nv_view_chunk_capacity(),65536);
const points=()=>Array.from({length:g('point_count')()},(_,i)=>[fields(k=>g('point_field')(i,k),35),fields(k=>g('proof_field')(i,0,k),31),fields(k=>g('proof_field')(i,1,k),31)]);
const snapshot=()=>JSON.stringify([g('status')(),g('error_code')(),u(g('error_offset')()),fields(g('progress_field'),29),fields(g('policy_field'),9),fields(g('active_proof_field'),32),fields(g('failure_prefix_field'),33),fields(g('failure_active_field'),6),fields(g('failure_detail_field'),77),points()]);
const send=b=>{new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),b.length).set(b);return g('feed')(b.length);};
const file=c=>[path.join(fixtures,c.name+'.ndjson'),path.join(external||fixtures,c.name+'.ndjson')].find(fs.existsSync);
function verify(c){
 assert.deepEqual(points(),c.points,c.name);
 assert.deepEqual(fields(g('policy_field'),9),c.policy);
 assert.deepEqual(fields(g('failure_prefix_field'),33),c.failure_prefix);
 assert.deepEqual(fields(g('failure_active_field'),6),c.failure_active);
 assert.deepEqual(fields(g('failure_detail_field'),77),c.failure_detail);
 assert.equal(g('active_proof_field')(0),0n);
 const p=fields(g('progress_field'),29);
 for(const [i,v] of [[0,c.bytes],[1,c.bytes],[2,c.frames],[5,c.delivered],[6,c.events],[7,c.callbacks],[8,c.delivered],[9,0],[10,c.points.length],[12,c.shift],[19,1],[26,c.proof_frames],[27,c.failure_prefix[0]],[28,c.failure_active[0]]])assert.equal(p[i],String(v),c.name+' progress '+i);
 assert(BigInt(p[11])>0n&&BigInt(p[11])<=1048576n);
 assert.equal(g('proof_field')(0,2,0),0n);assert.equal(g('proof_field')(0,0,31),0n);assert.equal(g('point_field')(0,35),0n);assert.equal(g('policy_field')(9),0n);assert.equal(g('failure_detail_field')(77),0n);
}
for(const c of cases){
 const raw=fs.readFileSync(file(c));assert.equal(crypto.createHash('sha256').update(raw).digest('hex'),c.sha256);
 assert.equal(g('reset')(BigInt(c.index),c.budget,BigInt(raw.length),BigInt(raw.length),1048576n),0);
 assert.equal(w.nv_view_timed_header_present(),0);assert.equal(w.nv_view_open_timed_header_present(),0);assert.equal(g('point_count')(),0);
 let start=0;
 for(const p of c.prefixes){
  for(let i=start;i<p.offset;i+=65536)assert.equal(send(raw.subarray(i,Math.min(p.offset,i+65536))),0);
  start=p.offset;assert.deepEqual(points(),p.points,c.name+' prefix '+start);assert.equal(g('progress_field')(12),BigInt(p.shift));
  assert.equal(g('active_proof_field')(0),0n);
 }
 for(let i=start;i<raw.length;i+=65536)assert.equal(send(raw.subarray(i,i+65536)),0);
 assert.equal(g('status')(),0);assert.equal(g('end_present')(),1);assert.equal(g('finish')(),c.status);verify(c);
 const snap=snapshot();g('feed')(65537);g('cancel')();g('finish')();assert.equal(snapshot(),snap);
}
const c=cases.find(c=>c.name.startsWith('coupled-0-2')), raw=fs.readFileSync(file(c));
const lines=raw.toString().trimEnd().split('\n').map(x=>Buffer.from(x+'\n'));
const reset=()=>g('reset')(BigInt(c.index),8,BigInt(raw.length),BigInt(raw.length),1048576n);
reset();assert.equal(send(lines[0]),0);const cap=g('progress_field')(11);assert(cap>0n);
g('reset')(BigInt(c.index),8,BigInt(raw.length),BigInt(raw.length),cap-1n);assert.equal(send(lines[0]),5);assert.equal(g('point_count')(),0);assert.equal(g('header_present')(),1);assert.equal(g('error_code')(),11);
reset();for(const line of lines){assert.equal(send(line),0);if(line.includes(Buffer.from('"kind":"linear_proof"'))){assert.equal(g('active_proof_field')(0),1n);assert.equal(g('point_count')(),0);break;}}assert.equal(g('cancel')(),6);assert.equal(g('point_count')(),0);
const fail=cases.find(c=>c.name==='event_fill-0-4'),fr=fs.readFileSync(file(fail));
g('reset')(0n,8,BigInt(fr.length),BigInt(fr.length),1048576n);
for(const ln of fr.toString().trimEnd().split('\n')){assert.equal(send(Buffer.from(ln+'\n')),0);if(ln.includes('"kind":"linear_failure_active"'))break;}
assert.equal(g('failure_detail_field')(0),1n);assert.equal(g('failure_present')(),0);assert.equal(g('end_present')(),0);assert.equal(g('cancel')(),6);assert.equal(g('failure_detail_field')(0),1n);
w.nv_view_timed_reset(0n,8,0n,1n,1048576n);assert.equal(g('point_count')(),0);assert.equal(g('failure_detail_field')(0),0n);assert.equal(g('policy_field')(0),0n);
w.nv_view_open_timed_reset(0n,8,0n,1n,1048576n);assert.equal(g('header_present')(),0);
console.log('Actual schema8 WASM exact prefix/proof/detail cases',cases.length);
