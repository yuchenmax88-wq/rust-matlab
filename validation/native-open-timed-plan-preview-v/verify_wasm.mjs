import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
const [wasm,manifest,fixtures]=process.argv.slice(2);
assert.ok(wasm&&manifest&&fixtures);
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{});const w=instance.exports;
const cases=JSON.parse(fs.readFileSync(manifest,'utf8'));
const u=x=>BigInt.asUintN(64,x).toString();
const fields=(f,n)=>Array.from({length:n},(_,i)=>u(f(i)));
const points=()=>Array.from({length:w.nv_view_open_timed_point_count()},(_,i)=>fields(k=>w.nv_view_open_timed_point_field(i,k),69));
const snapshot=()=>JSON.stringify([w.nv_view_open_timed_status(),w.nv_view_open_timed_error_code(),u(w.nv_view_open_timed_error_offset()),fields(w.nv_view_open_timed_progress_field,26),points()]);
const send=b=>{new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),b.length).set(b);return w.nv_view_open_timed_feed(b.length);};
assert.equal(w.nv_view_chunk_capacity(),65536);
for(const c of cases){
 const raw=fs.readFileSync(path.join(fixtures,c.name+'.ndjson'));
 assert.equal(crypto.createHash('sha256').update(raw).digest('hex'),c.sha256);
 for(const chunk of [65536,7]){
  assert.equal(w.nv_view_open_timed_reset(BigInt(c.index),c.budget,BigInt(raw.length),BigInt(raw.length),1048576n),0);
  assert.equal(w.nv_view_event_header_present(),0);assert.equal(w.nv_view_timed_header_present(),0);assert.equal(w.nv_view_timed_point_count(),0);assert.equal(w.nv_view_open_timed_point_count(),0);
  for(let i=0;i<raw.length;i+=chunk)assert.equal(send(raw.subarray(i,i+chunk)),0,c.name);
  assert.equal(w.nv_view_open_timed_status(),0);assert.equal(w.nv_view_open_timed_end_present(),1);
  assert.equal(w.nv_view_open_timed_finish(),c.status);assert.equal(w.nv_view_open_timed_error_code(),0);
  assert.deepEqual(fields(w.nv_view_open_timed_header_field,13),c.header);
  assert.deepEqual(fields(w.nv_view_open_timed_end_field,18),c.end);
  assert.equal(w.nv_view_open_timed_failure_present(),c.failure===null?0:1);
  if(c.failure!==null)assert.deepEqual(fields(w.nv_view_open_timed_failure_field,65),c.failure);
  else assert.deepEqual(fields(w.nv_view_open_timed_failure_field,65),Array(65).fill('0'));
  assert.deepEqual(points(),c.points,c.name);
  const p=fields(w.nv_view_open_timed_progress_field,26);
  for(let i=0;i<p.length;i++)if(c.progress[i]!==null)assert.equal(p[i],c.progress[i],c.name+' progress '+i);
  assert(BigInt(p[11])>0n&&BigInt(p[11])<=1048576n);
  assert.equal(w.nv_view_open_timed_point_field(c.points.length,0),0n);
  assert.equal(w.nv_view_open_timed_point_field(0,69),0n);
  const snap=snapshot();w.nv_view_open_timed_feed(65537);w.nv_view_open_timed_cancel();w.nv_view_open_timed_finish();assert.equal(snapshot(),snap);
 }
}
const c=cases[0],raw=fs.readFileSync(path.join(fixtures,c.name+'.ndjson'));
assert.equal(w.nv_view_open_timed_reset(0n,8,BigInt(raw.length),BigInt(raw.length),1n),0);
assert.equal(send(raw),5);assert.equal(w.nv_view_open_timed_error_code(),11);assert.equal(w.nv_view_open_timed_point_count(),0);
assert.equal(w.nv_view_open_timed_reset(0n,8,BigInt(raw.length),BigInt(raw.length),1048576n),0);
const partial=Buffer.from(raw.toString().split('\n').slice(0,6).join('\n')+'\n');
assert.equal(send(partial),0);assert.equal(w.nv_view_open_timed_point_count(),1);assert.equal(w.nv_view_open_timed_cancel(),6);assert.equal(w.nv_view_open_timed_point_count(),1);
assert.equal(w.nv_view_reset(0n,12,0n,1n,1048576n),0);assert.equal(w.nv_view_open_timed_header_present(),0);assert.equal(w.nv_view_open_timed_point_count(),0);
console.log('Actual schema7 WASM exact ABI:',cases.length*2,'valid cases + cap/partial/cancel/legacy reset');
