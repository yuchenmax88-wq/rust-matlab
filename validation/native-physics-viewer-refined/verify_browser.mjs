// Actual standalone file:// Chromium validation, no fake DOM/curve/parser.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
const [html,manifest,logs]=process.argv.slice(2);
const mod=await import(process.env.PLAYWRIGHT_MODULE?pathToFileURL(path.resolve(process.env.PLAYWRIGHT_MODULE)).href:'playwright');
const chromium=mod.chromium ?? mod.default?.chromium;
assert.ok(chromium);
fs.mkdirSync(logs,{recursive:true});
const C=JSON.parse(fs.readFileSync(manifest,'utf8')),D=path.dirname(manifest),M=JSON.parse(fs.readFileSync(path.join(D,'mutations.json'),'utf8')),CUT=JSON.parse(fs.readFileSync(path.join(D,'cuts.json'),'utf8'));
for(const c of C)c.path=path.resolve(D,c.path);
const get=l=>{const c=C.find(c=>c.label===l);assert.ok(c,l);return c;};
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-background-networking','--disable-dev-shm-usage']});
const context=await browser.newContext({offline:true,viewport:{width:1280,height:900}});const page=await context.newPage();const network=[],errors=[];
context.on('request',r=>{if(/^(https?|wss?):/.test(r.url()))network.push(r.url());});page.on('pageerror',e=>errors.push(String(e)));
const attr=(id,k)=>page.locator('#'+id).getAttribute('data-'+k);
const statusNames={CompleteRecorded:'complete-recorded',Incomplete:'incomplete',Invalid:'invalid'};
async function fields(c){for(const [id,x] of [['selected-index',c.index],['point-budget',c.budget],['input-cap',134217728],['viewport-cap',1048576]])await page.locator('#'+id).fill(String(x));}
async function repair(c){
 const el=page.locator('#repair-summary');assert.equal(await attr('repair-summary','schema'),String(c.schema));
 assert.equal(await attr('repair-summary','completed-repairs'),String(c.count));assert.equal(await attr('repair-summary','last-present'),c.last?'1':'0');
 const keys=['ordinal','record','branch-row','time-bits','signed-lower-bits','signed-upper-bits','defect-upper-bits','local-scale-bits','threshold-bits','first-owner-slot','first-owner-generation','final-owner-slot','final-owner-generation','eligibility-authorized'];
 if(c.last){const l=c.last;const values=[l.ordinal,l.record,l.branch_row,l.time_bits,l.signed_lower_bits,l.signed_upper_bits,l.defect_upper_bits,l.local_scale_bits,l.threshold_bits,...l.first_x_owner,...l.final_x_owner,l.eligibility_authorized];for(let i=0;i<keys.length;i++)assert.equal(await attr('repair-summary',keys[i]),String(values[i]));}
 else for(const k of keys)assert.equal(await attr('repair-summary',k),null);
 const text=await el.innerText();assert.match(text,/record|记录/iu);if(c.schema===3)assert.ok(text.includes(String(c.count)));
}
async function check(c){
 await page.waitForFunction(({s,p,r,i})=>document.getElementById('status').dataset.status===s&&document.getElementById('progress').dataset.complete===String(p)&&document.getElementById('repair-summary').dataset.completedRepairs===String(r)&&document.getElementById('metadata').dataset.index===String(i),{s:statusNames[c.status],p:c.complete,r:c.count,i:c.index},{timeout:120000});
 await repair(c);assert.equal(await attr('progress','committed'),String(c.committed));assert.equal(await attr('progress','retained'),String(c.retained.length));
 for(let k=0;k<c.retained.length;k++){
  const p=c.retained[k];const box=page.locator('#sample-index');await box.fill(String(k));await box.press('Enter');await box.blur();
  await page.waitForFunction(({o,v})=>document.getElementById('sample-detail').dataset.ordinal===o&&document.getElementById('sample-detail').dataset.valueBits===v,{o:String(p.ordinal),v:p.value_bits});
  for(const [key,x] of [['ordinal',p.ordinal],['index',p.index],['unit',p.unit?'A':'V'],['time-bits',p.time_bits],['value-bits',p.value_bits]])assert.equal(await attr('sample-detail',key),String(x));
 }
 if(c.retained.length){const pix=await page.locator('#plot').evaluate(canvas=>{const d=canvas.getContext('2d').getImageData(0,0,canvas.width,canvas.height).data;const u=new Set();for(let i=0;i<d.length;i+=40)u.add(Array.from(d.slice(i,i+4)).join(','));return u.size;});assert.ok(pix>=3);}
 assert.match(await page.locator('#status').innerText(),/record|记录/i);
}
async function load(c,replay=false){await fields(c);if(replay)await page.locator('#load-button').click();else await page.locator('#file-input').setInputFiles(c.path);await check(c);}
let rc=get('rc3-binary-0-18');
try{
 await page.goto(pathToFileURL(path.resolve(html)).href);
 await page.waitForFunction(()=>!document.getElementById('load-button').disabled);
 await load(rc);await page.screenshot({path:path.join(logs,'actual-schema3-repair.png'),fullPage:true});
 await load(get('rc3-binary-1-4'),true);await page.screenshot({path:path.join(logs,'actual-schema3-current-extrema.png'),fullPage:true});
 await load(get('rc3-text-0-8'));
 await load(get('ramp3-binary-1-18'));
 for(const [label,e] of [['cut-after-evidence',CUT.after_repair_evidence],['cut-after-state-end',CUT.after_repair_state_end],['mutated-evidence',M.defect_mismatch]]){
  const c={...e,label,path:path.join(D,'mutations',e.file),index:0,budget:18,status:label.startsWith('cut')?'Incomplete':'Invalid',committed:e.offset,retained:rc.retained.slice(0,e.complete)};
  await load(c);
 }
 await load(get('ratio3-binary-0-4'));
 await load(get('scale3-range-99999-4'));await load(get('scale3-range-100000-4'),true);
 await load(get('strict2-rc-0-18'));assert.equal(await attr('repair-summary','last-present'),'0');
 // Actual delayed File.slice old generation cannot replace newly committed metadata.
 await page.evaluate(()=>{const orig=File.prototype.slice;window.__holdNext=true;File.prototype.slice=function(...args){const b=orig.apply(this,args);if(window.__holdNext){window.__holdNext=false;const read=b.arrayBuffer.bind(b);b.arrayBuffer=async()=>{await new Promise(r=>window.__releaseRead=r);return read();};}return b;};});
 await fields(rc);await page.locator('#file-input').setInputFiles(rc.path);await page.waitForFunction(()=>typeof window.__releaseRead==='function');
 const strict=get('strict2-refusal-0-18');await load(strict);await page.evaluate(()=>window.__releaseRead());await page.waitForTimeout(100);await check(strict);
 await load(rc);await page.locator('#selected-index').fill('-1');await page.locator('#load-button').click();await page.waitForFunction(()=>document.getElementById('status').dataset.status==='invalid');
 assert.equal(await attr('repair-summary','schema'),null);assert.equal(await attr('repair-summary','ordinal'),null);assert.equal(await attr('progress','retained'),'0');
 assert.deepEqual(await page.locator('#file-input').evaluate(el=>({name:el.files[0]?.name,size:el.files[0]?.size})),{name:path.basename(rc.path),size:rc.file_bytes});
 await load(rc,true);await page.locator('#file-input').setInputFiles([]);await page.waitForFunction(()=>document.getElementById('status').dataset.status==='idle');assert.equal(await attr('repair-summary','schema'),null);
 assert.deepEqual(network,[]);assert.deepEqual(errors,[]);
 fs.writeFileSync(path.join(logs,'browser-result.json'),JSON.stringify({actual:'passed',browser:await browser.version(),network,errors},null,2)+'\n');console.log('actual offline schema3 viewer passed');
}finally{await browser.close();}
