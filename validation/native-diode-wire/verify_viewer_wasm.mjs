// Actual native producer -> actual shared Rust WASM recorded decoder.
// No browser/UI or external parity claim.
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
const here=path.dirname(fileURLToPath(import.meta.url));
const cli=path.resolve(process.argv[2]), wasm=path.resolve(process.argv[3]);
const {instance}=await WebAssembly.instantiate(await fs.readFile(wasm),{});
const w=instance.exports, n=v=>Number(BigInt.asUintN(64,v));
const cap=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576'];
function play(bytes,chunk=7){
  assert.equal(w.nv_view_reset(0n,16,BigInt(bytes.length),1048576n,1048576n),0);
  for(let at=0;at<bytes.length;at+=chunk){
    const b=bytes.subarray(at,at+chunk);
    new Uint8Array(w.memory.buffer,w.nv_view_input_ptr(),b.length).set(b);
    const rc=w.nv_view_feed(b.length);if(rc!==0)return rc;
  }
  return w.nv_view_finish();
}
function number(bits){const a=new DataView(new ArrayBuffer(8));a.setBigUint64(0,BigInt.asUintN(64,bits),false);return a.getFloat64(0,false);}
for(const schema of [2,3]){
  const args=['native-physics',path.join(here,'fixtures','mixed_rcl_fixed.txt'),'--format','text','--observe-all',...cap];
  if(schema===3)args.push('--physical-refinement');
  const run=spawnSync(cli,args,{maxBuffer:1048576});assert.equal(run.status,0,run.stderr.toString());
  assert.equal(play(run.stdout),1);
  assert.equal(w.nv_view_error_code(),0);
  assert.equal(n(w.nv_view_header_field(7)),1);
  assert.equal(n(w.nv_view_progress_field(4)),4);
  assert.equal(w.nv_view_point_count(),4);
  const expected=[0,.25,.625,.125];
  for(let i=0;i<4;++i){
    assert.equal(w.nv_view_point_field(i,0),BigInt(i));
    assert.equal(number(w.nv_view_point_field(i,4)),expected[i]);
  }
  const mutated=Buffer.from(run.stdout.toString().replace('"device_count":1','"device_count":2'));
  assert.notEqual(play(mutated),1);
  assert.notEqual(w.nv_view_error_code(),0);
  assert.equal(n(w.nv_view_progress_field(4)),0);
}
console.log('actual diode V2/V3 native producer + bounded WASM decoder passed; selected V/A only');
