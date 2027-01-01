// Genuine local File input + compiled WASM + real Chromium canvas. No mock results.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const [html,manifest,fixtures,legacy,logs]=process.argv.slice(2);assert.ok(html&&manifest&&fixtures&&legacy&&logs);
const cases=JSON.parse(fs.readFileSync(manifest,'utf8'));
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-background-networking']});
const context=await browser.newContext({viewport:{width:1280,height:1000},offline:true});
const page=await context.newPage(),requests=[],errors=[],evidence=[];
context.on('request',r=>{if(/^https?:/i.test(r.url()))requests.push(r.url());});page.on('pageerror',e=>errors.push(String(e)));
await page.addInitScript(()=>{
 window.__vDraw={arcs:[],diamonds:0};
 const clear=CanvasRenderingContext2D.prototype.clearRect;CanvasRenderingContext2D.prototype.clearRect=function(...a){window.__vDraw={arcs:[],diamonds:0};return clear.apply(this,a);};
 const arc=CanvasRenderingContext2D.prototype.arc;CanvasRenderingContext2D.prototype.arc=function(...a){window.__vDraw.arcs.push(a.slice(0,3));return arc.apply(this,a);};
 const close=CanvasRenderingContext2D.prototype.closePath;CanvasRenderingContext2D.prototype.closePath=function(...a){window.__vDraw.diamonds++;return close.apply(this,a);};
});
fs.mkdirSync(logs,{recursive:true});
let selectedPath=null,activeCase=null,activeSample=null;
const stat=()=>page.locator('#status').getAttribute('data-status');
const wait=async s=>{await page.waitForFunction(x=>document.getElementById('status').dataset.status===x,s,{timeout:120000});assert.equal(await stat(),s);};
async function fields(c){await page.locator('#selected-index').fill(String(c.index));await page.locator('#point-budget').fill(String(c.budget));await page.locator('#input-cap').fill('134217728');await page.locator('#viewport-cap').fill('1048576');}
async function actualABI(){return page.evaluate(()=>{
 const u=x=>BigInt.asUintN(64,x).toString(),fields=(f,n)=>Array.from({length:n},(_,i)=>u(f(i)));
 return {status:engine.nv_view_open_timed_status(),header:fields(engine.nv_view_open_timed_header_field,13),progress:fields(engine.nv_view_open_timed_progress_field,26),points:Array.from({length:engine.nv_view_open_timed_point_count()},(_,i)=>fields(k=>engine.nv_view_open_timed_point_field(i,k),69)),end:fields(engine.nv_view_open_timed_end_field,18),failure:engine.nv_view_open_timed_failure_present()?fields(engine.nv_view_open_timed_failure_field,65):null};
});}
async function sample(c,i){
 const q=c.point_meta[i];activeSample={slot:i,expected:q};
 const box=page.locator('#sample-index');await box.fill(String(i));await box.press('Enter');await box.blur();
 const detail=page.locator('#sample-detail');
 await page.waitForFunction(({o,v})=>{const d=document.getElementById('sample-detail');return d.dataset.ordinal===o&&d.dataset.valueBits===v;},{o:String(q.ordinal),v:q.bits});
 assert.equal(await detail.getAttribute('data-time-bits'),q.time_bits);
 const shown=(await detail.innerText()).toLowerCase();
 const method={initial:/initial/,be:/\bbe\b|backward.euler/,bdf2:/bdf2/,event:/event/}[q.method];
 assert.match(shown,method);assert.ok(shown.includes(q.time_bits)&&shown.includes(q.bits));
 assert.match(shown,new RegExp('(?:lineage|血缘|谱系)[^0-9]*'+q.lineage+'(?:[^0-9]|$)','i'));
 assert.ok(shown.includes(q.unit.toLowerCase()));assert.match(shown,/owner|所有者/);
 assert.match(shown,/proof|证明|证据/i);assert.match(shown,/rank|秩/i);assert.match(shown,/csc/i);
 assert.ok(shown.includes(String(q.open_proof.open_devices)));
 if(q.before){
  assert.match(shown,/before|之前|前态|事件前/);
  assert.ok(shown.includes(q.before.time_bits)&&shown.includes(q.before.bits));
  assert.ok(shown.includes(q.before.open_proof.rank.replaceAll('_',' '))||shown.includes(q.before.open_proof.rank)||/dominant|singleton|占优|单例/i.test(shown));
  assert.match(shown,new RegExp('(?:ordinal|序号)[^0-9]*'+q.before.ordinal+'(?:[^0-9]|$)','i'));
  assert.match(shown,new RegExp('(?:lineage|血缘|谱系)[^0-9]*'+q.before.lineage+'(?:[^0-9]|$)','i'));
 }
}
async function rendered(c){
 const v=await page.locator('#plot').evaluate(canvas=>{
  const d=canvas.getContext('2d').getImageData(0,0,canvas.width,canvas.height).data;const unique=new Set();let nonblank=0;
  for(let i=0;i<d.length;i+=4){if(d[i+3])nonblank++;if(i%40===0)unique.add(Array.from(d.slice(i,i+4)).join(','));}
  return {nonblank,unique:unique.size,draw:window.__vDraw};
 });
 assert(v.nonblank>0&&v.unique>=3);
 assert(v.draw.arcs.length>=Number(c.progress[16])+Number(c.progress[17]),c.name+' actual ordinary + Event-before ring draw count');
 assert(v.draw.diamonds>=Number(c.progress[17]),c.name+' actual Event-right diamond draw count');
 return v;
}
async function load(c){
 activeCase={name:c.name,index:c.index,budget:c.budget};activeSample=null;
 const file=path.join(fixtures,c.name+'.ndjson');assert.equal(crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex'),c.sha256);
 await fields(c);await page.evaluate(()=>{window.__vPreviousGeneration=generation;});
 if(selectedPath===file) await page.locator('#load-button').click();else await page.locator('#file-input').setInputFiles(file);selectedPath=file;
 await page.waitForFunction(()=>generation!==window.__vPreviousGeneration);
 await wait(c.status===1?'complete-recorded':'error-recorded');
 const actual=await actualABI();
 assert.equal(actual.status,c.status);assert.deepEqual(actual.header,c.header);assert.deepEqual(actual.points,c.points);assert.deepEqual(actual.end,c.end);assert.deepEqual(actual.failure,c.failure);
 for(let i=0;i<26;i++)if(c.progress[i]!==null)assert.equal(actual.progress[i],c.progress[i],c.name+' progress '+i);
 const metadata=await page.locator('#metadata').innerText(),progress=await page.locator('#progress').innerText();
 assert.match(metadata,/schema\s*7/i);assert.match(metadata,/program|程序/i);assert.match(metadata,/event|事件/i);
 assert.match(progress,/report|报告/i);assert.match(progress,/complete|完整/i);assert.match(progress,/delivered|交付/i);
 const legend=await page.locator('#event-legend').innerText();assert.match(legend,/ordinary|普通/i);assert.match(legend,/event|事件/i);assert.match(legend,/before|事件前/i);assert.doesNotMatch(legend,/candidate|候选/i);
 const summary=await page.locator('#event-summary').innerText();
 if(c.failure_meta){for(const v of [c.failure_meta.class,c.failure_meta.cause,c.failure_meta.code,c.failure_meta.lower_stage].filter(Boolean))assert.ok(summary.toLowerCase().includes(v.toLowerCase())||(await page.locator('#status').innerText()).toLowerCase().includes(v.toLowerCase()),c.name+' actual failure '+v);}
 for(let i=0;i<c.point_meta.length;i++)await sample(c,i);
 const pixels=await rendered(c);
 evidence.push({name:c.name,index:c.index,budget:c.budget,status:c.status,sha256:c.sha256,points:c.points.length,pixels});
}
try{
 await page.goto(pathToFileURL(path.resolve(html)).href);
 assert.equal(await page.locator('#recorded-mode').inputValue(),'legacy');
 await page.locator('#file-input').setInputFiles(legacy);await wait('complete-recorded');
 await page.locator('#recorded-mode').selectOption('open-timed-plan');await wait('invalid');
 assert.equal((await actualABI()).points.length,0);
 for(const c of cases){
  await load(c);
  if(c.name==='fixed_two_v-0-2'&&c.index===0){
   await sample(c,2);await page.screenshot({path:path.join(logs,'actual-open-timed-plan-time.png'),fullPage:true});
   await page.locator('#event-axis').selectOption('ordinal');await sample(c,2);
   await page.screenshot({path:path.join(logs,'actual-open-timed-plan-ordinal.png'),fullPage:true});
   await page.locator('#event-axis').selectOption('time');
  }
  if(c.name==='floating-0-1')await page.screenshot({path:path.join(logs,'actual-open-timed-plan-incompatible.png'),fullPage:true});
  if(c.name==='singular-0-1')await page.screenshot({path:path.join(logs,'actual-open-timed-plan-exterior.png'),fullPage:true});
  if(c.name==='open_long'&&c.budget===8&&c.index===0){
   const i=c.point_meta.findIndex(p=>p.before&&!c.point_meta.some(q=>q.ordinal===p.before.ordinal));
   assert(i>=0);await sample(c,i);await page.screenshot({path:path.join(logs,'actual-open-timed-plan-decimated.png'),fullPage:true});
  }
 }
 const c=cases[0],bytes=fs.readFileSync(path.join(fixtures,'fixed_two_v-0-2.ndjson'));
 const prefix=Buffer.from(bytes.toString().split('\n').slice(0,6).join('\n')+'\n');await fields(c);
 await page.locator('#file-input').setInputFiles({name:'partial.ndjson',mimeType:'application/x-ndjson',buffer:prefix});await wait('incomplete');
 const actual=await actualABI();assert.equal(actual.points.length,1);assert.equal(actual.progress[3],'2');assert.equal(actual.progress[5],'1');
 await page.screenshot({path:path.join(logs,'actual-open-timed-plan-partial.png'),fullPage:true});
 await page.locator('#file-input').setInputFiles({name:'suffix.ndjson',mimeType:'application/x-ndjson',buffer:Buffer.concat([bytes,Buffer.from('x')])});await wait('invalid');assert.equal((await actualABI()).points.length,6);
 await page.evaluate(()=>{const real=File.prototype.slice;window.__holdRead=true;File.prototype.slice=function(...a){const b=real.apply(this,a);if(window.__holdRead){window.__holdRead=false;const orig=b.arrayBuffer.bind(b);b.arrayBuffer=async()=>{await new Promise(r=>{window.__releaseRead=r;});return orig();};}return b;};});
 await page.locator('#file-input').setInputFiles(path.join(fixtures,'fixed_two_v-0-2.ndjson'));await page.waitForFunction(()=>typeof window.__releaseRead==='function');await wait('reading');
 await page.locator('#cancel-button').click();await wait('cancelled');await page.evaluate(()=>window.__releaseRead());await page.waitForTimeout(50);assert.equal(await stat(),'cancelled');assert.equal((await actualABI()).points.length,0);
 await page.locator('#recorded-mode').selectOption('timed-plan');await wait('invalid');
 await page.locator('#recorded-mode').selectOption('open-timed-plan');await wait('complete-recorded');
 const bad=Buffer.from(bytes.toString().replace('"rank":"singleton"','"rank":"invalid"'));
 await page.locator('#file-input').setInputFiles({name:'bad-proof.ndjson',mimeType:'application/x-ndjson',buffer:bad});await wait('invalid');assert.equal((await actualABI()).points.length,0);
 await page.locator('#recorded-mode').selectOption('legacy');await wait('invalid');
 await page.locator('#file-input').setInputFiles(legacy);await wait('complete-recorded');
 assert.deepEqual(errors,[]);assert.deepEqual(requests,[]);
 fs.writeFileSync(path.join(logs,'actual-open-timed-plan-browser-evidence.json'),JSON.stringify({version:browser.version(),checks:evidence,externalRequests:requests,pageErrors:errors},null,2)+'\n');
 console.log('Actual offline Chromium schema7 cases',evidence.length,'passed');
}catch(error){
 const actual=await actualABI().catch(e=>({error:String(e)}));const dom=await page.evaluate(()=>Object.fromEntries(['status','progress','metadata','event-summary','event-legend','sample-detail','plot-note'].map(id=>{const n=document.getElementById(id);return [id,{text:n?.innerText,data:{...n?.dataset}}];}))).catch(e=>({error:String(e)}));
 const diagnosis={case:activeCase,sample:activeSample,error:String(error),actual,dom};fs.writeFileSync(path.join(logs,'open-timed-plan-browser-failure.json'),JSON.stringify(diagnosis,null,2)+'\n');console.error(JSON.stringify(diagnosis));throw error;
}finally{await browser.close();}
