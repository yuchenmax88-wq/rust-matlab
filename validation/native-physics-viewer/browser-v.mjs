// Independent actual Chromium/Playwright local-file gate, derived from the frozen
// N2d4c browser contract and native fixtures. No injected parser, plotted data,
// solver or screenshots. Browser is offline; only actual chooser File bytes.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {fileURLToPath,pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';

const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const here=path.dirname(fileURLToPath(import.meta.url));
const [html,large,logs]=process.argv.slice(2);
assert.ok(html&&large&&logs,'usage: node browser-v.mjs VIEWER.html ACTUAL-100K.ndjson PROOF-DIR');
assert.ok(fs.statSync(large).size>10000000,'actual large V2 record required');
fs.mkdirSync(logs,{recursive:true});
const all=JSON.parse(fs.readFileSync(path.join(here,'browser-v-expectations.json'),'utf8'));
const sha=f=>crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
for(const c of all){
  const generated=c.path==='@large';
  c.path=generated?path.resolve(large):path.join(here,c.path);
  if(generated){
    // Native CLI versus direct host caps may change only resource/footer bytes;
    // exact frame count, headers, retained ordinals, units and raw bits remain frozen.
    c.file_bytes=c.committed=fs.statSync(c.path).size;
  }else assert.equal(sha(c.path),c.sha256,c.label+' immutable recorded carrier');
}
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-background-networking']});
const context=await browser.newContext({viewport:{width:1280,height:900},offline:true});
const page=await context.newPage();
const external=[],errors=[],checks=[];
context.on('request',r=>{if(/^https?:/i.test(r.url()))external.push(r.url());});
page.on('pageerror',e=>errors.push(String(e)));
await page.addInitScript(()=>{
  const symbols=['arc','fillRect','lineTo','moveTo','stroke','fill'];
  window.__drawCalls=Object.fromEntries(symbols.map(s=>[s,0]));
  for(const s of symbols){
    const orig=CanvasRenderingContext2D.prototype[s];
    CanvasRenderingContext2D.prototype[s]=function(...args){window.__drawCalls[s]++;return orig.apply(this,args);};
  }
});
const status={1:'complete-recorded',2:'incomplete',3:'invalid',4:'cancelled'};
const attr=async(id,k)=>page.locator('#'+id).getAttribute('data-'+k);
const get=(name,index,budget)=>{const c=all.find(c=>c.label===name+'-'+index+'-'+budget);assert.ok(c,name);return c;};
const rc=get('rc_ramp-binary-all-normal',0,1024);
const rcA=get('rc_ramp-binary-all-normal',1,1024);
const resistor=b=>get('nonmonotonic_resistor-binary-all-normal',0,b);
const incomplete=i=>get('nonmonotonic_rc-text-all-normal',i,18);
const ladder=i=>get('ladder100000-binary-all-normal',i,1024);

async function fields(c){
  await page.locator('#selected-index').fill(String(c.index));
  await page.locator('#point-budget').fill(String(c.budget));
  await page.locator('#input-cap').fill('134217728');
  await page.locator('#viewport-cap').fill('1048576');
}
async function awaitTerminal(c){
  await page.waitForFunction(({s,p,b,i,r,bins})=>{
    const status=document.getElementById('status'), progress=document.getElementById('progress'), meta=document.getElementById('metadata');
    return status.dataset.status===s&&progress.dataset.complete===p&&progress.dataset.committed===b&&meta.dataset.index===i&&progress.dataset.retained===r&&progress.dataset.bins===bins;
  },{s:status[c.status],p:String(c.complete),b:String(c.committed),i:String(c.index),r:String(c.retained.length),bins:String(c.bins)},{timeout:120000});
}
async function sample(c,slot){
  const box=page.locator('#sample-index');
  await box.fill(String(slot));await box.press('Enter');await box.blur();
  const p=c.retained[slot];
  await page.waitForFunction(({o,v})=>document.getElementById('sample-detail').dataset.ordinal===o&&document.getElementById('sample-detail').dataset.valueBits===v,{o:String(p.ordinal),v:p.value_bits});
  for(const [k,v] of [['ordinal',p.ordinal],['index',p.index],['unit',p.unit?'A':'V'],['time-bits',p.time_bits],['value-bits',p.value_bits]]) assert.equal(await attr('sample-detail',k),String(v));
  const shown=await page.locator('#sample-detail').innerText();
  assert.ok(shown.includes(p.unit?'A':'V'));
  if(p.value_bits==='8000000000000000'||p.time_bits==='8000000000000000') assert.ok(shown.includes('-0'));
}
async function assertUI(c){
  await awaitTerminal(c);
  for(const [k,v] of [['received',c.file_bytes],['processed',c.file_bytes],['committed',c.committed],['frames',c.frames],['complete',c.complete],['retained',c.retained.length],['bins',c.bins],['error-code',c.error_code],['error-offset',c.offset]]) assert.equal(await attr('progress',k),String(v),c.label+' '+k);
  for(const [k,v] of [['index',c.index],['unit',c.header[6]?'A':'V'],['targets',c.header[2]],['observe-start',c.header[3]],['observe-count',c.header[4]]]) assert.equal(await attr('metadata',k),String(v));
  for(let i=0;i<c.retained.length;i++) await sample(c,i);
  const pix=await page.locator('#plot').evaluate(canvas=>{
    const ctx=canvas.getContext('2d'),d=ctx.getImageData(0,0,canvas.width,canvas.height).data;
    let nonblank=0;const unique=new Set();
    for(let i=0;i<d.length;i+=4){if(d[i+3])nonblank++;if(i%40===0)unique.add(Array.from(d.slice(i,i+4)).join(','));}
    return {nonblank,unique:unique.size,draw:window.__drawCalls,width:canvas.width,height:canvas.height};
  });
  assert.ok(pix.nonblank>0&&pix.unique>=3&&pix.draw.arc+pix.draw.fillRect>0,c.label+' real canvas');
  const shown=await page.locator('#status').innerText();
  assert.ok(!/verified external|verified by matlab/i.test(shown));
  // The contract explicitly labels complete playback a recorded/untrusted result.
  // A complete-recorded DOM status alone is not certification.
  if(c.status===1) assert.match(shown,/recorded|untrusted|记录|未验证|不可信/i);
  checks.push({label:c.label,sha256:sha(c.path),complete:c.complete,retained:c.retained.length,canvas:pix});
}
async function load(c,replay=false){
  await fields(c);
  if(replay) await page.locator('#load-button').click();
  else await page.locator('#file-input').setInputFiles(c.path);
  await assertUI(c);
}
try{
  await page.goto(pathToFileURL(path.resolve(html)).href);
  await load(rc);
  await page.screenshot({path:path.join(logs,'actual-rc-voltage.png'),fullPage:true});
  await load(rcA,true);
  await page.screenshot({path:path.join(logs,'actual-rc-current.png'),fullPage:true});
  await load(resistor(8));
  await page.screenshot({path:path.join(logs,'actual-resistor-extrema.png'),fullPage:true});
  for(const budget of [4,12,17,18]) await load(resistor(budget),true);
  await load(incomplete(0));
  await load(incomplete(1),true);
  await page.screenshot({path:path.join(logs,'actual-storage-refusal.png'),fullPage:true});
  await load(ladder(99999));
  await load(ladder(100000),true);
  await load(ladder(0),true);
  await page.screenshot({path:path.join(logs,'actual-ladder100k.png'),fullPage:true});

  // Same exact frozen wrong-unit mutation from genuine RC bytes, no parser or
  // synthesized success. Keep first three genuine frames, replace second observation A with V.
  const raw=fs.readFileSync(rc.path,'utf8');
  const bad=raw.split('\n').slice(0,3).join('\n').concat('\n').replace('"index":1,"unit":"A"','"index":1,"unit":"V"');
  assert.notEqual(bad,raw);
  assert.equal(crypto.createHash('sha256').update(bad).digest('hex'),'830baa57e549044395935fa755ce8f0e35119939cf11c79bc4f220057acb50fd');
  await fields(rc);
  await page.locator('#file-input').setInputFiles({name:'wrong_unit.ndjson',mimeType:'application/x-ndjson',buffer:Buffer.from(bad)});
  await page.waitForFunction(()=>document.getElementById('status').dataset.status==='invalid');
  for(const [k,v] of [['error-code',5],['error-offset',1911],['complete',0],['retained',0],['committed',1911],['frames',2]]) assert.equal(await attr('progress',k),String(v));
  assert.equal(await attr('sample-detail','ordinal'),null);
  checks.push({label:'wrong_unit',code:5,offset:1911});

  // Real previously selected File.slice is delayed, newer actual File accepted
  // while it waits. Release older read; stale content must not reach WASM/DOM.
  await page.evaluate(()=>{
    const real=File.prototype.slice;
    window.__sliceReads=0;window.__holdNext=true;
    File.prototype.slice=function(...args){
      const blob=real.apply(this,args);window.__sliceReads++;
      if(window.__holdNext){
        window.__holdNext=false;const orig=blob.arrayBuffer.bind(blob);
        blob.arrayBuffer=async()=>{await new Promise(resolve=>{window.__releaseRead=resolve;});return orig();};
      }
      return blob;
    };
  });
  await fields(rc);
  await page.locator('#file-input').setInputFiles(rc.path);
  await page.waitForFunction(()=>typeof window.__releaseRead==='function');
  await load(resistor(8));
  await page.evaluate(()=>window.__releaseRead());
  await page.waitForTimeout(100);
  await assertUI(resistor(8));
  checks.push({label:'generation-replacement'});
  const count=await page.evaluate(()=>window.__sliceReads);
  await page.locator('#selected-index').fill('-1');
  await page.locator('#load-button').click();
  await page.waitForFunction(()=>document.getElementById('status').dataset.status==='invalid');
  assert.equal(await attr('progress','error-code'),'1');
  assert.equal(await attr('progress','error-offset'),'0');
  assert.equal(await page.evaluate(()=>window.__sliceReads),count);
  assert.equal(await attr('metadata','index'),null);
  checks.push({label:'invalid-option-no-read'});
  await page.evaluate(()=>{window.__holdNext=true;delete window.__releaseRead;});
  await fields(rc);
  await page.locator('#file-input').setInputFiles(rc.path);
  await page.waitForFunction(()=>typeof window.__releaseRead==='function');
  await page.locator('#cancel-button').click();
  await page.waitForFunction(()=>document.getElementById('status').dataset.status==='cancelled');
  await page.evaluate(()=>window.__releaseRead());
  await page.waitForTimeout(100);
  assert.equal(await attr('status','status'),'cancelled');
  assert.equal(await attr('progress','committed'),'0');
  assert.equal(await attr('progress','retained'),'0');
  checks.push({label:'cancel-pending-read'});
  assert.deepEqual(external,[]);
  assert.deepEqual(errors,[]);
  fs.writeFileSync(path.join(logs,'browser-result.json'),JSON.stringify({actual:'passed',browser:await browser.version(),offline:true,viewport:{width:1280,height:900},external,errors,html_sha256:sha(html),checks},null,2)+'\n');
  console.log('actual offline Chromium viewer gate passed',checks.length,'checks; screenshots from genuine recorded inputs');
}finally{
  await browser.close();
}
