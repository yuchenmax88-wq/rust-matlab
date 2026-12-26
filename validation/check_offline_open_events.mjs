// Real numeric WASM/Node File events; DOM and canvas are simulated.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync} from 'node:fs';
import {offlinePage} from './offline_numeric_page.mjs';
const [page,projectFile,mode,out]=process.argv.slice(2);
const {el,get,counts:s,file,pick}=await offlinePage(page);
const logs={}, hash=x=>createHash('sha256').update(x).digest('hex');
const A=file('first.ruws','ruat-workspace 1\nvar\tbase\t1\t1\t2.0\nhistory\tnever=missing;\n');
const B=file('next.ruws','ruat-workspace 1\nvar\tother\t1\t1\t5.25\n');
const P=file('good.ruat',readFileSync(projectFile));const bad=file('corrupt.ruws','ruat-workspace 1\nvar\tx\t1\t2\t1.0\n');
const input=src=>{el('source').value=src;el('source').oninput({target:el('source')})};
const state=()=>({selected:get('preset'),filename:el('file').textContent,draft:el('source').value,opened:hash(get('opened')),csv:hash(get('fileData')),
    snapshot:get('result')?.snapshot?hash(get('result.snapshot')):null,project:get('result')?.project?hash(get('result.project')):null,
    saveDisabled:el('snapshot').disabled,graphDisabled:el('wave').disabled,projectDisabled:el('saveProject').disabled,vars:el('count').textContent});
async function documentA(isProject=false){await pick('native',isProject?P:A);input(isProject?'kept=tau*2;':'kept=base*3;');el('run').click();assert.ok(get('result.workspace.variables.kept'));if(isProject)assert.ok(get('result.project'));}
async function trial(k,act,{project=false,dirty=false}={}){
 await documentA(project);if(dirty)input(project?'unsaved=tau*4;':'unsaved=base*4;');
 const before=state(),c=s.compute;await act();const after=state();
 logs[k]={preserved:JSON.stringify(before)===JSON.stringify(after),before,after,compute:s.compute-c,message:el('message').textContent};
}
await trial('malformed-snapshot-clean',()=>pick('native',bad));
await trial('malformed-snapshot-dirty',()=>pick('native',bad),{dirty:true});
await trial('malformed-project',()=>pick('native',file('bad.ruat','ruat 2\ninvalid\n')),{project:true});
await trial('malformed-csv',()=>pick('csv',file('ragged.csv','1,2\n3\n')),{project:true,dirty:true});
await trial('cancel',()=>pick('native',null),{dirty:true});
await trial('utf8',()=>pick('native',file('bad.ruws',new Uint8Array([0xff]))));
await trial('unknown-header',()=>pick('native',file('wrong.txt','x')));
await trial('empty',()=>pick('native',file('empty.ruws','')));
const slow=(name,body)=>{const f=file(name,body);let release;const ready=new Promise(r=>release=r);const fn=f.arrayBuffer.bind(f);f.arrayBuffer=async()=>{await ready;return fn()};return {f,release}};
await documentA();let delayed=slow('slow.ruws','ruat-workspace 1\nvar\tslow\t1\t1\t55.0\n');let pending=pick('native',delayed.f);
await pick('native',B);const before=state();delayed.release();await pending;logs['latest-selected-file']={preserved:JSON.stringify(before)===JSON.stringify(state()),before,after:state()};
await documentA();delayed=slow('slow.ruws','ruat-workspace 1\nvar\tslow\t1\t1\t55.0\n');pending=pick('native',delayed.f);
input('my_newer_draft=base+17;');const userDraft=state();delayed.release();await pending;logs['edit-during-read']={preserved:JSON.stringify(userDraft)===JSON.stringify(state()),before:userDraft,after:state()};
await documentA();const start=s.compute;await pick('native',B);assert.equal(get('result.workspace.variables.other.data[0]'),5.25);assert.equal(s.compute-start,1);
await pick('csv',file('two.csv','1,2\n3,4\n'));assert.deepEqual(Array.from(get('result.workspace.variables.x.data')),[1,3]);
const supplemental={};
if(mode==='new'){
 const keep=async(k,op)=>{
  const before=state(),beforeMessage=el('message').textContent;await op();
  assert.deepEqual(state(),before,k);
  supplemental[k]={unchanged:true,visibleMessage:el('message').textContent,
    diagnosticUnchanged:beforeMessage===el('message').textContent};
 };
 await documentA(true);
 const oldrun=s.compute, blind=file('cannot-read.csv','1');blind.arrayBuffer=()=>Promise.reject(Error('synthetic local read error'));
 await keep('file-read-error',()=>pick('csv',blind));assert.equal(s.compute,oldrun);
 await keep('crossed-size-cap',()=>pick('native',file('big.ruws',new Uint8Array(8*1024*1024+1))));
 await keep('NUL-in-workspace',()=>pick('native',file('zero.ruws','ruat-workspace 1\n'+'history\t'+'a\0b\n')));
 assert.equal(s.compute,oldrun);
 await keep('mislabelled-script',()=>pick('native',file('not-source.ruws','must_not_execute=7;')));
 await keep('script-in-csv',()=>pick('csv',file('not-data.csv','unexpected=3;')));
 assert.equal(get('result.workspace.variables.unexpected'),undefined);
 assert.equal(get('result.workspace.variables.never'),undefined);
 for(const intent of ['cancel-picker','choose-another-tab','new-native-after-slow-csv','new-csv-after-slow-native','stale-read-error']){
  await documentA();const candidate=slow('old.ruws','ruat-workspace 1\nvar\tshould_not_install\t1\t1\t8.0\n');
  if(intent==='stale-read-error'){
    const method=candidate.f.arrayBuffer.bind(candidate.f);
    candidate.f.arrayBuffer=async()=>{await method();throw Error('not the current request')};
  }
  const promise=pick(intent==='new-native-after-slow-csv'?'csv':'native',candidate.f);
  if(intent==='cancel-picker'){el('open').click();el('native').oncancel();}
  else if(intent==='choose-another-tab') get("choose('solve')");
  else if(intent==='new-csv-after-slow-native') await pick('csv',file('fresh.csv','1,2\n3,4\n'));
  else await pick('native',B);
  const msg=el('message').textContent, calls=s.compute;
  await keep(intent,async()=>{candidate.release();await promise}); assert.equal(el('message').textContent,msg);
  assert.equal(s.compute,calls,'stale read should never run the engine');
 }
 const wrong=readFileSync(projectFile,'utf8').replace('check I 0 0.005 ','check I 0 0.007 ');
 assert.notEqual(wrong,readFileSync(projectFile,'utf8'));
 const beforeFail=s.compute;await pick('native',file('reference-mismatch.ruat',wrong));
 assert.equal(get('result.simulation.status'),'fail');assert.equal(s.compute,beforeFail+1);assert.equal(el('saveProject').disabled,false);
 supplemental['reference-mismatch-is-a-valid-document']={verdict:'fail',computations:1};
 // Native drafts and saved histories are never passed to the engine while opening a file.
 await pick('native',A);assert.equal(get('result.workspace.variables.never'),undefined);
}
assert.equal(s.net,0);assert.equal(s.dl,0);assert.equal(s.review,0);
if(out)writeFileSync(out,JSON.stringify({mode,events:logs,supplemental,counts:s},null,2)+'\n');
const failed=Object.entries(logs).filter(([_,v])=>!v.preserved).map(([k])=>k);
if(mode==='old')assert.deepEqual(failed,['malformed-snapshot-clean','malformed-snapshot-dirty','malformed-project','malformed-csv','latest-selected-file','edit-during-read']);else assert.deepEqual(failed,[]);
console.log('Embedded WASM/Node mock DOM:',Object.keys(logs).length,'frozen scenarios;',Object.keys(supplemental).length,'supplemental; unexpected replacements:',JSON.stringify(failed));
