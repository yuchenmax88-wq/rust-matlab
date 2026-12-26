// Real emitted Rust/WASM. This explicit computation returns only a receipt;
// it is not the read-only C26 review operation and has no DOM or user files.
import {readFileSync} from 'node:fs';import assert from 'node:assert/strict';
const [html,index]=process.argv.slice(2);
const code=Buffer.from(readFileSync(html,'utf8').match(/atob\('([^']+)'\)/)[1],'base64');
const {instance:{exports:e}}=await WebAssembly.instantiate(code);let checked=0,refused=0;
for(const [model,field,unit,expect] of JSON.parse(readFileSync(index))){
 const b=Buffer.concat([Buffer.from(field+'\n'+unit+'\n'),readFileSync(model)]),p=e.ruat_input(b.length);assert.ok(p);
 new Uint8Array(e.memory.buffer,p,b.length).set(b);const a=e.ruat_trace_receipt();const out=Buffer.from(e.memory.buffer,a,e.ruat_size()).toString();
 if(expect.startsWith('ERR:')){assert.ok(JSON.parse(out).error.includes(expect.slice(4)));refused++;}
 else{assert.equal(out,readFileSync(expect,'utf8'));checked++;}
} console.log(JSON.stringify({checked,refused}));
