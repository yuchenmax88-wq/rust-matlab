// Actual embedded WASM + native CLI, independent frozen FFT references.
// Minimal Node DOM is not a real browser or a MATLAB comparison.
import {offlinePage} from './offline_numeric_page.mjs';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import path from 'node:path';
import {tmpdir} from 'node:os';
import {spawnSync} from 'node:child_process';
import assert from 'node:assert/strict';
const [page,cli]=process.argv.slice(2);
assert.ok(page&&cli);
const exe=path.resolve(cli);
const dir=mkdtempSync(path.join(tmpdir(),'numveris-fft-'));
process.on('exit',()=>rmSync(dir,{recursive:true,force:true}));
const base='ruat-workspace 2\nvar\tkeep\t1\t1\t17\n';
writeFileSync(path.join(dir,'base.ruws'),base);
const g=await offlinePage(page);
const bits=x=>{const b=Buffer.alloc(8);b.writeDoubleBE(x);return b.toString('hex')};
const number=x=>Buffer.from(x,'hex').readDoubleBE();
const literal=x=>Object.is(x,-0)?'-0':x.toString();
const lane=(v,column)=>'['+v.map(literal).join(column?';':' ')+']';
const asbits=m=>({rows:m.rows,cols:m.cols,data:Array.from(m.data,bits),imag:m.imag?Array.from(m.imag,bits):null});
const expectedShape=(values,n,column)=>({rows:column?n:1,cols:column?1:n,data:values.filter((_,i)=>i%2===0),imag:values.filter((_,i)=>i%2===1)});
const invoke=script=>{writeFileSync(path.join(dir,'case.m'),script);return spawnSync(exe,['resume','base.ruws','case.m'],{cwd:dir,encoding:'utf8',timeout:30000})};
let referenceBits=0,positive=0;
async function compare(script,shape,label){
    await g.pick('native',g.file('base.ruws',base));
    g.el('source').value=script;g.el('run').click();
    const r=g.get('result.workspace.variables');
    const n=invoke(script);assert.equal(n.status,0,n.stderr+' '+label);
    const vars=JSON.parse(n.stdout).variables;
    assert.deepEqual(asbits(vars.Y),shape,label+' native reference');
    assert.deepEqual(asbits(r.Y),shape,label+' embedded reference');
    referenceBits+=shape.data.length*2;positive++;
}
const fixture=readFileSync(new URL('./fft-native/radix2_holdouts.tsv',import.meta.url),'utf8').trimEnd().split('\n');
let bins=0;
for(const [i,row] of fixture.entries()){
    const [n,inv,real,imag,out]=row.split('\t');
    const N=Number(n),column=i%2===0;
    const y=out.split(',');assert.equal(y.length,2*N);
    const script='Y='+ (inv==='1'?'ifft':'fft')+'(complex('+lane(real.split(',').map(number),column)+','+lane(imag.split(',').map(number),column)+'));';
    await compare(script,expectedShape(y,N,column),'larger '+i);
    bins+=N;
}
assert.equal(fixture.length,10);assert.equal(bins,3968);
await compare('Y=fft([1 0 0 0]);',expectedShape([1,0,1,0,1,0,1,0].map(bits),4,false),'real impulse');
await compare('Y=fft(complex([1;2;-3;4],[0;1;2;-1]));',expectedShape([4,2,6,0,-8,2,2,-4].map(bits),4,true),'complex4');
await compare('Y=ifft([1 1 1 1]);',expectedShape([1,0,0,0,0,0,0,0].map(bits),4,false),'inverse impulse');
await compare('Y=fft(complex(-0,-0));',expectedShape([0,0].map(bits),1,false),'canonical zero');
for(const N of [8,16,32]){
    const real=Array(N).fill(1e300),imag=Array(N).fill(0);imag[0]=Number.MIN_VALUE;
    const expected=Array.from({length:N},(_,k)=>[bits(k===0?N*1e300:0),bits(Number.MIN_VALUE)]).flat();
    await compare('Y=fft(complex('+lane(real,false)+','+lane(imag,false)+'));',expectedShape(expected,N,false),'resolved ambiguity '+N);
}
const bad=[
    'keep=0;Y=fft([1 2;3 4]);',
    'keep=0;Y=fft([1 2 3]);',
    'keep=0;Y=fft(ones(1,2048));',
    'keep=0;Y=fft([1 0],2);',
    'keep=0;Y=ifft([5e-324 0]);',
    'keep=0;Y=fft(complex([8.98846567431158e307 0 -8.98846567431158e307 0],[0 -8.98846567431158e307 0 8.98846567431158e307]));',
    'keep=0;A=ones(1,1024);Y=fft(A);Z=fft(A);',
];
for(const script of bad){
    await g.pick('native',g.file('base.ruws',base));
    g.el('source').value=script;g.el('run').click();
    assert.equal(g.get('result'),null,script);assert.ok(g.el('snapshot').disabled);
    const n=invoke(script);assert.equal(n.status,2,script+' '+n.stderr);assert.equal(n.stderr,'');
    const e=JSON.parse(n.stdout);assert.equal(e.status,'error');assert.equal(e.schema,1);assert.deepEqual(Object.keys(e).sort(),['message','schema','status']);
    await g.pick('native',g.file('base.ruws',base));assert.equal(g.get('result.workspace.variables.keep.data[0]'),17);
}
assert.equal(g.counts.net,0);
assert.equal(positive,17);
assert.equal(referenceBits,7936+26+112);
console.log(JSON.stringify({status:'pass',fft_vectors:positive,large_vectors:10,large_bins:bins,bitwise_components:referenceBits,refusals:bad.length,network:g.counts.net,scope:'Node DOM actual WASM/native CLI + frozen references, not browser/MATLAB'}));
