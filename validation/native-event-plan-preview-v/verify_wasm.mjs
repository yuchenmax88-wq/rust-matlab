import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
const [wasm,manifest,fixtures]=process.argv.slice(2);
assert.ok(wasm&&manifest&&fixtures,'usage verify_wasm.mjs WASM MANIFEST FIXTURES');
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{});
const w=instance.exports;
const cases=JSON.parse(fs.readFileSync(manifest,'utf8'));
const u=x=>BigInt.asUintN(64,x).toString();
const fields=(f,n)=>Array.from({length:n},(_,i)=>u(f(i)));
const points=()=>Array.from({length:w.nv_view_event_point_count()},(_,i)=>fields(k=>w.nv_view_event_point_field(i,k),19));
const snapshot=()=>JSON.stringify([w.nv_view_event_status(),w.nv_view_event_error_code(),u(w.nv_view_event_error_offset()),fields(w.nv_view_event_progress_field,30),points()]);
assert.equal(w.nv_view_chunk_capacity(),65536);
for(const c of cases){
  const raw=fs.readFileSync(path.join(fixtures,c.name+'.ndjson'));
  assert.equal(crypto.createHash('sha256').update(raw).digest('hex'),c.sha256);
  for(const chunk of [65536,7]){
    assert.equal(w.nv_view_event_reset(BigInt(c.index),c.budget,BigInt(raw.length),BigInt(raw.length),1048576n),0);
    assert.equal(w.nv_view_header_present(),0);assert.equal(w.nv_view_point_count(),0);
    for(let i=0;i<raw.length;i+=chunk){
      const b=raw.subarray(i,i+chunk);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),b.length).set(b);
      assert.equal(w.nv_view_event_feed(b.length),0,c.name);
    }
    assert.equal(w.nv_view_event_status(),0);assert.equal(w.nv_view_event_end_present(),1);
    assert.equal(w.nv_view_event_finish(),c.status);
    assert.equal(w.nv_view_event_error_code(),0);
    assert.deepEqual(fields(w.nv_view_event_header_field,12),c.header);
    assert.deepEqual(fields(w.nv_view_event_end_field,23),c.end);
    assert.equal(w.nv_view_event_action_present(),c.action===null?0:1);
    if(c.action!==null)assert.deepEqual(fields(w.nv_view_event_action_field,12),c.action);
    assert.deepEqual(points(),c.points);
    const p=fields(w.nv_view_event_progress_field,30);
    for(let i=0;i<p.length;i++)if(c.progress[i]!==null)assert.equal(p[i],c.progress[i],c.name+' progress '+i);
    assert(BigInt(p[14])>0n&&BigInt(p[14])<=1048576n);
    const snap=snapshot();w.nv_view_event_feed(65537);w.nv_view_event_cancel();w.nv_view_event_finish();assert.equal(snapshot(),snap);
  }
}
const c=cases[0],raw=fs.readFileSync(path.join(fixtures,c.name+'.ndjson'));
assert.equal(w.nv_view_event_reset(1n,12,BigInt(raw.length),BigInt(raw.length),1n),0);
new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),raw.length).set(raw);
assert.equal(w.nv_view_event_feed(raw.length),5);assert.equal(w.nv_view_event_error_code(),11);
assert.equal(w.nv_view_event_point_count(),0);
assert.equal(w.nv_view_reset(0n,12,0n,1n,1048576n),0);assert.equal(w.nv_view_event_header_present(),0);assert.equal(w.nv_view_event_point_count(),0);
console.log('actual event-plan WASM ABI cases',cases.length*2,'passed');
