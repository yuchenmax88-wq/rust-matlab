// Real embedded Rust/WASM engine, no DOM or browser required.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
const [html,root,out]=process.argv.slice(2), page=readFileSync(html,'utf8');
const code=Buffer.from(page.match(/atob\('([^']+)'\)/)[1],'base64');
const {instance:{exports:e}}=await WebAssembly.instantiate(code);
const compute=(s,p)=>{const b=Buffer.from(s+'\0'+p),i=e.ruat_input(b.length);assert.ok(i);new Uint8Array(e.memory.buffer,i,b.length).set(b);const j=e.ruat_compute();const v=JSON.parse(Buffer.from(e.memory.buffer,j,e.ruat_size()).toString());assert.equal(v.error,undefined);return v;};
let result={};
for(const rev of [7,8])for(const tag of ['','.false']){
 const key=rev+tag;
 const lock=readFileSync(join(root,'rev'+key+'.ruat'),'utf8'),d=compute('',lock);
 const wave=d.waveform.trimEnd().split('\n').slice(1).map(r=>r.split(',').map(Number));
 const unit=rev===7?'W':'mW',source='Synthetic revision '+rev;
 const par=d.simulation.parameters.find(x=>x.name==='P');
 assert.equal(par.unit,unit);assert.equal(par.source,source);assert.equal(par.review,'pending');assert.equal(par.record,'Drive@'+rev);
 // Explicit import of native waveform channels into numeric workspace; no
 // retained workspace unit metadata is claimed. Engineering units stay in
 // the original headers/model and checked manifest.
 const lines=d.waveform.trimEnd().split('\n');assert.equal(lines[0],'time_s,E_J,change_J,P_W');
 const w=compute('lastJ=data(1025,3); powerW=data(1,4);',lines.slice(1).join('\n')); // actual CSV import
 const reopened=compute('',w.snapshot), copy=compute('',d.project);
 assert.deepEqual(w.workspace,reopened.workspace);assert.equal(w.workspace.variables.lastJ.data[0],wave.at(-1)[2]);
 assert.equal(d.waveform,copy.waveform);assert.deepEqual(d.simulation,copy.simulation);
 writeFileSync(join(out,'wasm'+key+'.csv'),d.waveform);writeFileSync(join(out,'wasm'+key+'.ruws'),w.snapshot);
 result[key]={status:d.simulation.status,n:wave.length,lastJ:wave.at(-1)[2],source,unit,record:par.record,review:par.review};
}
console.log(JSON.stringify(result));
