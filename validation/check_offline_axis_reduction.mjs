// Actual generated HTML and embedded WASM via an in-memory Node DOM/event harness.
// This is not a real browser or a MATLAB comparison.
import {offlinePage} from './offline_numeric_page.mjs';
import {writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import path from 'node:path';
import {tmpdir} from 'node:os';
import {spawnSync} from 'node:child_process';
import assert from 'node:assert/strict';
const [page,cli]=process.argv.slice(2);
assert.ok(page&&cli);
const exe=path.resolve(cli);
const dir=mkdtempSync(path.join(tmpdir(),'ruat-axis-'));
process.on('exit',()=>rmSync(dir,{recursive:true,force:true}));
const base='ruat-workspace 2\nvar\tkeep\t1\t1\t17\n';
writeFileSync(path.join(dir,'base.ruws'),base);
const g=await offlinePage(page);
const bits=x=>{const b=Buffer.alloc(8);b.writeDoubleBE(x);return b.toString('hex')};
const shape=m=>({rows:m.rows,cols:m.cols,data:Array.from(m.data,bits),imag:m.imag?Array.from(m.imag,bits):null});
const code='A=[2 -5 9;7 11 -3;-6 1 8;1 2 0];a=sum(A,1);b=mean(A,1);c=sum(A,2);d=mean(A,2);Z=complex([1e16 1 -1e16;-0 -0 -0],[-1e16 2 1e16;0 -0 0]);s=sum(Z,2);m=mean(Z,2);r=sum([1 2 3],1);v=mean([1;2;3],2);T=[5e-324 1e-323 1.5e-323;5e-324 5e-324 0;0 1e-323 2e-323];u=mean(T,1);';
const invoke=(script)=>{writeFileSync(path.join(dir,'case.m'),script);return spawnSync(exe,['resume','base.ruws','case.m'],{cwd:dir,encoding:'utf8',timeout:30000})};
await g.pick('native',g.file('base.ruws',base));
g.el('source').value=code;
g.el('run').click();
const wasm=g.get('result.workspace.variables');
const nat=invoke(code);
assert.equal(nat.status,0,nat.stderr);
const native=JSON.parse(nat.stdout).variables;
const names=['a','b','c','d','s','m','r','v','u'];
for(const name of names)assert.deepEqual(shape(wasm[name]),shape(native[name]),name);
// Independent binary64 reference: asymmetric lanes, exact cancellation,
// signed zero, singleton axis, minimum-subnormal ties.
assert.deepEqual(shape(wasm.a),{rows:1,cols:3,data:['4010000000000000','4022000000000000','402c000000000000'],imag:null});
assert.deepEqual(shape(wasm.d),{rows:4,cols:1,data:['4000000000000000','4014000000000000','3ff0000000000000','3ff0000000000000'],imag:null});
assert.deepEqual(shape(wasm.s),{rows:2,cols:1,data:['3ff0000000000000','8000000000000000'],imag:['4000000000000000','0000000000000000']});
assert.deepEqual(shape(wasm.u),{rows:1,cols:3,data:['0000000000000001','0000000000000002','0000000000000002'],imag:null});
const refusals=['keep=0;bad=sum([1 2],3);','keep=0;bad=mean([1 2],complex(1,0));','keep=0;bad=mean([5e-324 0;1.5e-323 0],2);'];
for(const bad of refusals){
 g.el('source').value=bad; g.el('run').click();
 assert.equal(g.get('result'),null);assert.ok(g.el('snapshot').disabled);
 const r=invoke(bad);assert.equal(r.status,2);assert.equal(r.stderr,'');
 const error=JSON.parse(r.stdout);assert.equal(error.schema,1);assert.equal(error.status,'error');assert.equal(typeof error.message,'string');assert.ok(error.message.startsWith('line 1:'));assert.deepEqual(Object.keys(error).sort(),['message','schema','status']);
 await g.pick('native',g.file('base.ruws',base));assert.equal(g.get('result.workspace.variables.keep.data[0]'),17);
}
const shapeCode='A=[-0 5e-324 1.7976931348623157e308;0 -5e-324 -1.7976931348623157e308];B=reshape(A,3,2);C=reshape(A,1,6);D=reshape(B,2,3);Z=reshape(complex(A,[1 2 3;4 5 6]),3,2);';
g.el('source').value=shapeCode;g.el('run').click();
const reshapeWasm=g.get('result.workspace.variables'); const reshapeNative=invoke(shapeCode);assert.equal(reshapeNative.status,0,reshapeNative.stderr);
const nr=JSON.parse(reshapeNative.stdout).variables;
const reshapeNames=['B','C','D','Z'];
for(const name of reshapeNames)assert.deepEqual(shape(reshapeWasm[name]),shape(nr[name]),name);
assert.deepEqual(shape(reshapeWasm.B),{rows:3,cols:2,data:['8000000000000000','8000000000000001','0000000000000000','7fefffffffffffff','0000000000000001','ffefffffffffffff'],imag:null});
assert.deepEqual(shape(reshapeWasm.Z).imag,['3ff0000000000000','4014000000000000','4010000000000000','4008000000000000','4000000000000000','4018000000000000']);
assert.deepEqual(shape(reshapeWasm.D),shape(reshapeWasm.A));
const reshapeRefusals=['keep=0;bad=reshape([1 2],3,1);','keep=0;bad=reshape([1 2],1,complex(2,0));','keep=0;bad=reshape([1 2],100000,100000);'];
for(const bad of reshapeRefusals){
 g.el('source').value=bad;g.el('run').click();assert.equal(g.get('result'),null);assert.ok(g.el('snapshot').disabled);
 const r=invoke(bad);assert.equal(r.status,2);assert.equal(r.stderr,'');
 const error=JSON.parse(r.stdout);assert.equal(error.schema,1);assert.equal(error.status,'error');assert.ok(error.message.startsWith('line 1:'));assert.deepEqual(Object.keys(error).sort(),['message','schema','status']);
 await g.pick('native',g.file('base.ruws',base));assert.equal(g.get('result.workspace.variables.keep.data[0]'),17);
}
assert.equal(g.counts.net,0);
console.log(JSON.stringify({status:'pass',native_wasm_bitwise_variables:names.length,refusals:refusals.length,reshape_bitwise_variables:reshapeNames.length,reshape_refusals:reshapeRefusals.length,network:g.counts.net,scope:'Node DOM actual WASM, native CLI, not browser/MATLAB'}));
