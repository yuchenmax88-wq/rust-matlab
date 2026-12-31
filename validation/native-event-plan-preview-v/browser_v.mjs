// Actual offline Chromium file chooser gate. No injected data/parser, no mock rendering.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const [html,manifest,fixtures,legacy,logs]=process.argv.slice(2);
assert.ok(html&&manifest&&fixtures&&legacy&&logs,'usage browser_v.mjs HTML manifest fixtures legacy logs');
const cases=JSON.parse(fs.readFileSync(manifest,'utf8'));
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-background-networking']});
const context=await browser.newContext({viewport:{width:1280,height:1000},offline:true});
const page=await context.newPage();
const requests=[],errors=[],evidence=[];
context.on('request',r=>{if(/^https?:/i.test(r.url()))requests.push(r.url());});
page.on('pageerror',e=>errors.push(String(e)));
await page.addInitScript(()=>{
  const names=['arc','moveTo','lineTo','stroke','fill','closePath'];
  window.__eventsDraw=Object.fromEntries(names.map(s=>[s,0]));
  for(const n of names){const orig=CanvasRenderingContext2D.prototype[n];CanvasRenderingContext2D.prototype[n]=function(...a){window.__eventsDraw[n]++;return orig.apply(this,a);};}
});
fs.mkdirSync(logs,{recursive:true});
const label=['reading','complete-recorded','stopped-recorded','error-recorded','incomplete','invalid','cancelled'];
const status=()=>page.locator('#status').getAttribute('data-status');
async function wait(s){await page.waitForFunction(x=>document.getElementById('status').dataset.status===x,s,{timeout:120000});assert.equal(await status(),s);}
async function fields(c){
 await page.locator('#selected-index').fill(String(c.index));
 await page.locator('#point-budget').fill(String(c.budget));
 await page.locator('#input-cap').fill('134217728');
 await page.locator('#viewport-cap').fill('1048576');
}
async function sample(c,i){
 const q=c.point_meta[i];const box=page.locator('#sample-index');
 await box.fill(String(i));await box.press('Enter');await box.blur();
 const detail=page.locator('#sample-detail');
 await page.waitForFunction(({o,v})=>{const d=document.getElementById('sample-detail');return d.dataset.ordinal===o&&d.dataset.valueBits===v;},{o:String(q.ordinal),v:q.bits});
 const shown=(await detail.innerText()).toLowerCase();
 for(const token of [q.time_bits,q.bits])assert.ok(shown.includes(token),c.name+' raw bits '+token);
 assert.equal(await detail.getAttribute('data-ordinal'),String(q.ordinal));
 assert.equal(await detail.getAttribute('data-value-bits'),q.bits);
 assert.equal(await detail.getAttribute('data-time-bits'),q.time_bits);
 assert.match(shown,new RegExp(q.role.replaceAll('_','[ _-]'),'i'));
 assert.ok(shown.includes(q.unit.toLowerCase()));
 // Preserve exact raw lineage and side; do not conflate wire ordinal and retained position.
 assert.match(shown,new RegExp('(?:lineage|血缘|谱系)[^0-9]*'+q.lineage+'(?:[^0-9]|$)','i'));
}
async function load(c){
 const file=path.join(fixtures,c.name+'.ndjson');
 assert.equal(crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex'),c.sha256);
 await fields(c);await page.locator('#file-input').setInputFiles(file);await wait(label[c.status]);
 for(let i=0;i<c.point_meta.length;i++)await sample(c,i);
 const summary=await page.locator('#event-summary').innerText();
 const progress=await page.locator('#progress').innerText();
 const legend=await page.locator('#event-legend').innerText();
 assert.match(legend,/ordinary|committed|普通|提交/i);assert.match(legend,/candidate|候选/i);assert.match(legend,/event|事件/i);
 assert.ok((summary+progress).includes(c.progress[3]));assert.ok((summary+progress).includes(c.progress[4]));assert.ok((summary+progress).includes(c.progress[5]));
 const shown=await page.locator('#status').innerText();assert.match(shown,/recorded|记录/i);
 if(c.name==='pending')assert.match(shown+' '+summary,/restart|begin|重启/i);
 if(c.name==='early_finished')assert.match(shown+' '+summary,/finished|stopped|终止|停止/i);
 const pixels=await page.locator('#plot').evaluate(canvas=>{
   const ctx=canvas.getContext('2d'),data=ctx.getImageData(0,0,canvas.width,canvas.height).data;
   const unique=new Set();let nonblank=0;
   for(let i=0;i<data.length;i+=4){if(data[i+3])nonblank++;if(i%40===0)unique.add(Array.from(data.slice(i,i+4)).join(','));}
   return {nonblank,unique:unique.size,draw:window.__eventsDraw};
 });
 assert(pixels.nonblank>0&&pixels.unique>=3&&pixels.draw.arc+pixels.draw.closePath>0);
 evidence.push({name:c.name,index:c.index,budget:c.budget,status:label[c.status],points:c.points.length,sha256:c.sha256,pixels});
}
try{
 await page.goto(pathToFileURL(path.resolve(html)).href);
 assert.equal(await page.locator('#recorded-mode').inputValue(),'legacy');
 await page.locator('#file-input').setInputFiles(legacy);await wait('complete-recorded');
 await page.locator('#recorded-mode').selectOption('event-plan');await wait('invalid'); // explicit schema mismatch, no autodetect.
 assert.equal(await page.locator('#event-axis').inputValue(),'time');
 for(const c of cases){
   await load(c);
   if(c.name==='two_events'){
     await page.screenshot({path:path.join(logs,'actual-event-plan-two-events-time.png'),fullPage:true});
     await page.locator('#event-axis').selectOption('ordinal');
     await sample(c,2);await sample(c,3); // same actual t, distinct true point ordinals/roles.
     await page.screenshot({path:path.join(logs,'actual-event-plan-two-events-ordinal.png'),fullPage:true});
     await page.locator('#event-axis').selectOption('time');
   }
   if(c.name==='pending')await page.screenshot({path:path.join(logs,'actual-event-plan-pending.png'),fullPage:true});
   if(c.name==='twentyfour_events'&&c.budget===12&&c.index===1)await page.screenshot({path:path.join(logs,'actual-event-plan-decimated.png'),fullPage:true});
 }
 const c=cases[0],bytes=fs.readFileSync(path.join(fixtures,c.name+'.ndjson'));
 const parts=bytes.toString().split('\n');
 await fields(c);
 await page.locator('#file-input').setInputFiles({name:'partial.ndjson',mimeType:'application/x-ndjson',buffer:Buffer.from(parts.slice(0,3).join('\n')+'\n')});await wait('incomplete');
 await page.locator('#file-input').setInputFiles({name:'suffix.ndjson',mimeType:'application/x-ndjson',buffer:Buffer.concat([bytes,Buffer.from('x')])});await wait('invalid');
 // True File.slice hold/cancel, not synthesized status. No stale input reaches WASM after release.
 await page.evaluate(()=>{const real=File.prototype.slice;window.__holdRead=true;File.prototype.slice=function(...a){let b=real.apply(this,a);if(window.__holdRead){window.__holdRead=false;const orig=b.arrayBuffer.bind(b);b.arrayBuffer=async()=>{await new Promise(r=>{window.__releaseRead=r;});return orig();};}return b;};});
 await page.locator('#file-input').setInputFiles(path.join(fixtures,c.name+'.ndjson'));
 await page.waitForFunction(()=>typeof window.__releaseRead==='function');await wait('reading');await page.locator('#cancel-button').click();await wait('cancelled');await page.evaluate(()=>window.__releaseRead());await page.waitForTimeout(50);assert.equal(await status(),'cancelled');
 // User explicitly switching to legacy while a schema5 file is selected rejects old parser.
 await page.locator('#recorded-mode').selectOption('legacy');await wait('invalid');
 await page.locator('#file-input').setInputFiles(legacy);await wait('complete-recorded');
 assert.deepEqual(errors,[]);assert.deepEqual(requests,[]);
 fs.writeFileSync(path.join(logs,'actual-event-plan-browser-evidence.json'),JSON.stringify({version:browser.version(),checks:evidence,externalRequests:requests,pageErrors:errors},null,2)+'\n');
 console.log('actual offline Chromium event-plan matrix',evidence.length,'passed');
}finally{await browser.close();}
