/* Independent browser-only supplement to frozen V. No mocked numerical data.
   Genuine File-input replay, with only deterministic suspension of second local
   Blob.arrayBuffer delivery for cancel; no bytes modified in cancellation lane. */
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const [html,fixtures,external,logs]=process.argv.slice(2);
assert(html&&fixtures&&external&&logs);
const scratch=fs.mkdtempSync(path.join(os.tmpdir(),'nv-schema8-browser-prefix-'));
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-background-networking']});
const ctx=await browser.newContext({viewport:{width:1280,height:1000},offline:true}),page=await ctx.newPage();
const requests=[],errors=[];
ctx.on('request',r=>{if(/^https?:/i.test(r.url()))requests.push(r.url());});page.on('pageerror',e=>errors.push(String(e)));
await page.addInitScript(()=>{
 const original=Blob.prototype.arrayBuffer;
 window.__vHold={armed:false,reads:0,waiting:false,completed:false,release:null};
 Blob.prototype.arrayBuffer=async function(...a){
   const hold=window.__vHold;
   if(hold.armed&&++hold.reads===2){
     hold.waiting=true;
     await new Promise(resolve=>{hold.release=resolve;});
     hold.waiting=false;
     const bytes=await original.apply(this,a);hold.completed=true;return bytes;
   }
   return original.apply(this,a);
 };
});
const wait=s=>page.waitForFunction(x=>document.getElementById('status').dataset.status===x,s,{timeout:120000});
async function settings(index=0){
 await page.locator('#selected-index').fill(String(index));await page.locator('#point-budget').fill('8');
 await page.locator('#input-cap').fill('134217728');await page.locator('#viewport-cap').fill('1048576');
}
async function select(mode){await page.locator('#recorded-mode').selectOption(mode);}
async function load(file,status){
 await page.evaluate(()=>window.__vOldGeneration=generation);
 await page.locator('#file-input').setInputFiles(file);
 await page.waitForFunction(()=>generation!==window.__vOldGeneration);
 await wait(status);
}
const snapshot=()=>page.evaluate(()=>{
 const g=n=>engine['nv_view_general_timed_'+n],str=x=>BigInt.asUintN(64,x).toString(),fields=(fn,n)=>Array.from({length:n},(_,i)=>str(fn(i)));
 return {status:g('status')(),code:g('error_code')(),progress:fields(g('progress_field'),29),header:g('header_present')(),policy:fields(g('policy_field'),9),partial:fields(g('active_proof_field'),32),prefix:fields(g('failure_prefix_field'),33),active:fields(g('failure_active_field'),6),detail:fields(g('failure_detail_field'),77),base:g('failure_present')(),end:g('end_present')(),points:Array.from({length:g('point_count')()},(_,i)=>[fields(k=>g('point_field')(i,k),35),fields(k=>g('proof_field')(i,0,k),31),fields(k=>g('proof_field')(i,1,k),31)])};
});
const datasets=()=>page.evaluate(()=>Object.fromEntries(['metadata','progress','event-summary','sample-detail'].map(id=>[id,{...document.getElementById(id).dataset}])));
const body=()=>page.locator('#event-summary').innerText();
const proofFile=path.join(fixtures,'coupled-0-2-certified-pivots-none-exact-componentwise.ndjson'),failFile=path.join(fixtures,'event_fill-0-4.ndjson');
function frames(file){return fs.readFileSync(file,'utf8').trimEnd().split('\n').map(line=>line+'\n');}
function until(file,kind){const a=frames(file),i=a.findIndex(s=>JSON.parse(s).kind===kind);assert(i>=0);return a.slice(0,i+1);}
function local(name,lines){const p=path.join(scratch,name+'.ndjson');fs.writeFileSync(p,lines.join(''));return p;}
function malformed(lines,fn){const out=[...lines],i=out.length-1;const old=out[i];out[i]=fn(old);assert.notEqual(out[i],old);return out;}
const base=until(failFile,'failure'),active=until(failFile,'linear_failure_active'),prefix=until(failFile,'linear_failure_prefix'),proof=until(proofFile,'linear_proof');
const stateCases=[
 ['partial-proof',proof,'incomplete',0,1,0,0,0,0],
 ['truncated-proof',malformed(proof,s=>s.slice(0,Math.floor(s.length/2))),'incomplete',0,0,0,0,0,0],
 ['malformed-proof',malformed(proof,s=>s.replace('"ordinal":0','"ordinal":1')),'invalid',0,0,0,0,0,0],
 ['failure-prefix',prefix,'incomplete',2,0,1,0,0,0],
 ['truncated-active',malformed(active,s=>s.slice(0,Math.floor(s.length/2))),'incomplete',2,0,1,0,0,0],
 ['malformed-active',malformed(active,s=>s.replace('"need":10','"need":11')),'invalid',2,0,1,0,0,0],
 ['failure-active',active,'incomplete',2,0,1,1,1,0],
 ['failure-base-no-footer',base,'incomplete',2,0,1,1,1,1],
];
const legacy6=path.join(fixtures,'legacy-old_long.ndjson'),legacy7=path.join(fixtures,'legacy-fixed_two_v-0-2.ndjson');
async function old(mode,file){
 await select(mode);await load(file,'complete-recorded');
 const s=await snapshot();assert.equal(s.header,0);assert.equal(s.points.length,0);
 for(const key of ['policy','partial','prefix','active','detail'])assert(s[key].every(x=>x==='0'),key+' stale schema8 ABI');
 await page.locator('#sample-index').fill('0');await page.locator('#sample-index').press('Enter');await page.locator('#sample-index').blur();
 await page.waitForFunction(()=>document.getElementById('sample-detail').dataset.ordinal==='0');
 return datasets();
}
try{
 fs.mkdirSync(logs,{recursive:true});
 await page.goto(pathToFileURL(path.resolve(html)).href);
 await page.waitForFunction(()=>!document.getElementById('load-button').disabled);
 await settings();
 const old6=await old('timed-plan',legacy6),old7=await old('open-timed-plan',legacy7);
 await select('general-timed-plan');await wait('invalid');
 for(const [name,lines,status,n,p,fp,fa,fd,fb] of stateCases){
  await load(local(name,lines),status);
  const s=await snapshot();
  assert.equal(s.points.length,n,name+' retained count');assert.equal(s.progress[8],String(n),name+' delivered count');
  assert.equal(s.partial[0],String(p));assert.equal(s.prefix[0],String(fp));assert.equal(s.active[0],String(fa));assert.equal(s.detail[0],String(fd));assert.equal(s.base,fb);assert.equal(s.end,0);
  assert.equal(s.progress[19],'0');assert.equal(s.progress[26],String(n+p));
  assert.equal(s.progress[27],String(fp));assert.equal(s.progress[28],String(fa));
  const text=await body();
  if(p)assert.match(text,/partial|incomplete|validated|未完成|部分/i);
  if(fp)assert.match(text,/prefix|前缀/i);
  if(fa)assert.match(text,/active|活动|当前/i);
  if(fd)assert.match(text,/FillLimit/i);
  assert.doesNotMatch(text,/recorded footer finished|完整的记录页脚/i);
  if(n===0)assert.match(await page.locator('#sample-detail').innerText(),/no retained sample|无.*样本/i);
  if(name==='failure-active'||name==='partial-proof')await page.screenshot({path:path.join(logs,name+'.png'),fullPage:true});
 }
 // Genuine complete failure then exact valid old lane reloads. Compare old
 // dataset snapshots to their own pre-schema8 baseline, not a guessed key list.
 await load(failFile,'error-recorded');
 const generalFailure=await snapshot();assert.equal(generalFailure.detail[0],'1');assert.equal(generalFailure.end,1);
 assert.deepEqual(await old('timed-plan',legacy6),old6,'schema6 metadata after schema8 failure reset');
 await select('general-timed-plan');await load(proofFile,'complete-recorded');
 assert.equal((await snapshot()).policy[0],'1');
 assert.deepEqual(await old('open-timed-plan',legacy7),old7,'schema7 metadata after schema8 success reset');
 // Deterministic cancel between real File slices. The second arrayBuffer is
 // held before delivery while first has been accepted. No fabricated file or
 // fake Rust/JS results: the actual source is real full-scale or genuine long.
 const large=[path.join(external,'scale-0-100000.ndjson'),path.join(external,'general_long.ndjson')].find(f=>fs.existsSync(f)&&fs.statSync(f).size>65536);
 assert(large,'genuine schema8 multi-slice file required');
 await select('general-timed-plan');await wait('invalid');
 await page.evaluate(()=>{Object.assign(window.__vHold,{armed:true,reads:0,waiting:false,completed:false,release:null});});
 await page.locator('#file-input').setInputFiles(large);
 await page.waitForFunction(()=>window.__vHold.waiting&&engine.nv_view_general_timed_progress_field(0)===65536n);
 const before=await snapshot();assert.equal(before.status,0);assert.equal(before.progress[0],'65536');assert.equal(before.end,0);
 await page.locator('#cancel-button').click();await wait('cancelled');
 const cancelled=await snapshot();assert.equal(cancelled.status,6);assert.equal(cancelled.progress[0],'65536');assert.deepEqual(cancelled.points,before.points);assert.equal(cancelled.end,0);
 await page.evaluate(()=>{window.__vHold.armed=false;window.__vHold.release();});
 await page.waitForFunction(()=>window.__vHold.completed&&!window.__vHold.waiting);
 // The cancelled replay resumes its awaited real bytes before the next two browser frames.
 await page.evaluate(async()=>{await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
 assert.deepEqual(await snapshot(),cancelled,'stale generation delivered cancelled second-slice data');
 await load(proofFile,'complete-recorded');assert.equal((await snapshot()).status,1);
 assert.deepEqual(requests,[]);assert.deepEqual(errors,[]);
 console.log('Actual independent browser supplement:',stateCases.length,'prefix/truncation/mutation cases; valid schema6→8→6 and schema7→8→7, deterministic real second-slice cancel, zero external requests/page errors');
}finally{await browser.close();fs.rmSync(scratch,{recursive:true,force:true});}
