// Independent pre-code real offline Chromium resource/ABI test.
// Usage: node browser-event-plan-resource-r.mjs BUILT_VIEWER.html FIXTURES OUT
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync,statSync} from 'node:fs';
import {resolve,join,basename} from 'node:path';
import {pathToFileURL} from 'node:url';
const [viewer,fixtures,out]=process.argv.slice(2).map(x=>resolve(x));
assert.ok(viewer&&fixtures&&out);mkdirSync(out,{recursive:true});
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE?pathToFileURL(resolve(process.env.PLAYWRIGHT_MODULE)).href:'playwright');
const f=name=>join(fixtures,name+'.ndjson');
const two=f('two_events'),long=f('twentyfour_events'),multi=f('multichunk'),range=f('multichunk_range'),pending=f('pending'),stopped=f('early_finished'),incompatible=f('incompatible'),legacy=f('rc'),refined=f('refined-rc');
const n=statSync(two).size;const twoBytes=readFileSync(two);
const suffix=join(out,'negative-trailing.ndjson');writeFileSync(suffix,Buffer.concat([twoBytes,Buffer.from('x')]));
const partial=join(out,'negative-partial.ndjson');writeFileSync(partial,twoBytes.subarray(0,n-1));
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-dev-shm-usage','--disable-background-networking']});
try{
 const context=await browser.newContext({offline:true,viewport:{width:1280,height:900}});
 const page=await context.newPage();const requests=[],errors=[],record={};
 context.on('request',r=>{if(/^(https?|wss?):/.test(r.url()))requests.push(r.url());});
 await context.route(/^(https?|wss?):/,route=>route.abort());
 page.on('pageerror',e=>errors.push(String(e)));
 await page.addInitScript(()=>{
  const slice=Blob.prototype.slice,read=Blob.prototype.arrayBuffer,blobText=Blob.prototype.text,info=new WeakMap(),instantiate=WebAssembly.instantiate,parse=JSON.parse;
  window.rReady=false;window.rCalls=[];window.rWhole=0;window.rActive=0;window.rPeak=0;window.rHold=false;window.rRelease=null;window.rFrameJson=0;
  WebAssembly.instantiate=async function(...args){const result=await instantiate.apply(this,args);window.rExports=result.instance.exports;window.rReady=true;return result;};
  JSON.parse=function(raw,...args){if(typeof raw==='string'&&raw.includes('"schema":')&&raw.includes('"kind":')){window.rFrameJson++;throw Error('product JSON frame parsing prohibited');}return parse.call(this,raw,...args);};
  const prohibit=()=>{window.rWhole++;throw Error('whole-file read prohibited');};
  Blob.prototype.slice=function(a,b,t){const out=slice.call(this,a,b,t);if(this instanceof File){const e={name:this.name,start:a,end:b,size:this.size,bytes:out.size};window.rCalls.push(e);info.set(out,e);}return out;};
  Blob.prototype.arrayBuffer=async function(){if(this instanceof File)return prohibit();const e=info.get(this);if(e){e.read=true;window.rActive++;window.rPeak=Math.max(window.rPeak,window.rActive);}let data;try{data=await read.call(this);}finally{if(e)window.rActive--;}
   if(e){e.actual=data.byteLength;if(window.rHold){window.rHold=false;await new Promise(resolve=>window.rRelease=resolve);}}return data;};
  Blob.prototype.text=function(...args){if(this instanceof File)return prohibit();return blobText.apply(this,args);};
  for(const k of ['readAsArrayBuffer','readAsText','readAsDataURL','readAsBinaryString']){const fn=FileReader.prototype[k];if(typeof fn==='function')FileReader.prototype[k]=function(b,...args){if(b instanceof File)return prohibit();return fn.call(this,b,...args);};}
 });
 await page.goto(pathToFileURL(viewer).href);await page.waitForFunction(()=>window.rReady===true&&!document.getElementById('load-button').disabled);
 const mode=async value=>page.locator('#recorded-mode').selectOption(value);
 const opts=async(index,size,budget,viewport)=>{for(const [id,v] of [['selected-index',index],['input-cap',size],['point-budget',budget],['viewport-cap',viewport]])await page.locator('#'+id).fill(String(v));};
 const choose=path=>page.locator('#file-input').setInputFiles(path);
 const replay=()=>page.locator('#load-button').click();
 const wait=async s=>{try{await page.waitForFunction(s=>document.getElementById('status').dataset.status===s,s,{timeout:180000});}catch(error){
  console.error('Actual browser status timeout',s,await page.locator('#status').innerText(),await page.locator('#progress').innerText(),await page.locator('#metadata').innerText());throw error;
 }};
 const clear=()=>page.evaluate(()=>{window.rCalls=[];window.rPeak=window.rActive;});
 const data=()=>page.evaluate(()=>{const e=window.rExports;const u=x=>BigInt.asUintN(64,x).toString();return{
  eventStatus:e.nv_view_event_status(),eventError:e.nv_view_event_error_code(),eventOffset:u(e.nv_view_event_error_offset()),
  header:e.nv_view_event_header_present(),end:e.nv_view_event_end_present(),action:e.nv_view_event_action_present(),
  oldHeader:e.nv_view_header_present(),oldPoints:e.nv_view_point_count(),
  p:Array.from({length:30},(_,i)=>u(e.nv_view_event_progress_field(i))),
  points:Array.from({length:e.nv_view_event_point_count()},(_,i)=>Array.from({length:19},(_,j)=>u(e.nv_view_event_point_field(i,j)))),
  endFields:Array.from({length:23},(_,i)=>u(e.nv_view_event_end_field(i)))
 };});
 const readAll=async path=>{const q=await page.evaluate(()=>({calls:window.rCalls,whole:window.rWhole,peak:window.rPeak}));let at=0;
  assert.ok(q.calls.length>0);for(const c of q.calls){assert.equal(c.name,basename(path));assert.ok(c.read);assert.equal(c.actual,c.bytes);assert.ok(c.bytes>0&&c.bytes<=65536);assert.equal(c.start,at);at+=c.bytes;assert.equal(c.end,at);}
  assert.equal(at,statSync(path).size);assert.equal(q.whole,0);assert.equal(q.peak,1);return q.calls.length;};
 const load=async(path,index=0,budget=12,viewport=1048576,status='complete-recorded')=>{await opts(index,statSync(path).size,budget,viewport);await clear();await choose(path);await wait(status);return data();};
 assert.equal(await page.locator('#recorded-mode').inputValue(),'legacy');
 await opts(0,statSync(legacy).size,8,1048576);await choose(legacy);await wait('complete-recorded');
 let a=await data();assert.equal(a.oldHeader,1);assert.equal(a.oldPoints,6);assert.equal(a.header,0);assert.equal(a.points.length,0);
 await page.locator('#point-budget').fill('12');await mode('event-plan');await wait('invalid');a=await data();assert.equal(a.oldHeader,0);assert.equal(a.oldPoints,0);assert.equal(a.header,0);
 a=await load(two);assert.equal(a.eventStatus,1);assert.equal(a.eventError,0);assert.equal(a.oldHeader,0);assert.equal(a.oldPoints,0);
 assert.deepEqual(a.p.slice(3,10),['7','3','4','4','2','2','2']);
 assert.deepEqual(a.p.slice(13,17),['7',a.p[14],'0','1']);
 assert.deepEqual(a.p.slice(17,23),['1','4','2','1','4','2']);
 assert.equal(a.p[23],'1');assert.equal(a.p[24],'1');assert.ok(a.header&&a.end&&a.action);
 assert.deepEqual(a.points.map(p=>p[0]),['0','1','2','3','4','5','6']);
 assert.deepEqual(a.points.map(p=>p[5]),['0','3','4','5','3','4','5']);
 assert.deepEqual(a.points.map(p=>p[6]),['1','0','0','1','0','0','1']);
 assert.equal(a.points[2][1],a.points[3][1]);assert.equal(a.points[5][1],a.points[6][1]);
 assert.notEqual(a.points[2][0],a.points[3][0]);assert.notEqual(a.points[5][0],a.points[6][0]);
 const cap=Number(a.p[14]);assert.ok(Number.isSafeInteger(cap)&&cap>0);assert.equal(await readAll(two),1);record.two=a;
 assert.ok(await page.locator('#event-summary').isVisible());assert.ok(await page.locator('#event-legend').isVisible());
 await page.locator('#event-axis').selectOption('ordinal');
 await page.locator('#sample-index').fill('3');await page.locator('#sample-index').press('Enter');
 await page.waitForFunction(()=>document.getElementById('sample-detail').textContent.toLowerCase().includes('event'));
 await page.screenshot({path:join(out,'actual-two-events-ordinal.png'),fullPage:true,animations:'disabled'});
 await opts(0,n,12,cap-1);await clear();await replay();await wait('invalid');a=await data();
 assert.equal(a.eventError,11);assert.equal(a.eventOffset,'0');
 assert.equal(a.p[2],'1');assert.equal(a.p[11],'0');assert.equal(a.p[13],'0');assert.equal(a.p[14],'0');assert.equal(a.header,1);record.viewport_short=a;
 a=await load(multi,95);assert.equal(a.p[3],'7');assert.equal(a.p[4],'3');assert.equal(a.p[5],'4');assert.equal(await readAll(multi),2);record.multichunk=a;
 a=await load(range,64);assert.equal(a.p[3],'7');assert.deepEqual(a.points.map(p=>p[2]),Array(7).fill('64'));assert.deepEqual(a.points.map(p=>p[3]),Array(7).fill('1'));
 // The same FileChooser path may not emit a second change event. Use the
 // actual explicit replay control after changing the coordinate.
 await opts(0,statSync(range).size,12,1048576);await clear();await replay();await wait('invalid');a=await data();
 assert.equal(a.eventStatus,5);assert.equal(a.eventError,6);assert.equal(a.p[14],'0');assert.equal(a.p[13],'0');assert.equal(await readAll(range),1);
 a=await load(pending,0,12,1048576,'error-recorded');assert.equal(a.eventStatus,3);assert.deepEqual(a.p.slice(3,11),['4','2','2','2','1','0','0','3']);assert.equal(a.endFields[0],'2');assert.equal(a.endFields[1],'0');record.pending=a;
 await page.screenshot({path:join(out,'actual-pending-event.png'),fullPage:true,animations:'disabled'});
 a=await load(stopped,0,12,1048576,'stopped-recorded');assert.equal(a.eventStatus,2);assert.equal(a.endFields[0],'1');assert.equal(a.p[29],'1');
 a=await load(incompatible,0,12,1048576,'error-recorded');assert.equal(a.p[7],'0');assert.equal(a.p[8],'0');
 a=await load(partial,0,12,1048576,'incomplete');assert.equal(a.eventError,8);assert.equal(a.p[3],'7');
 a=await load(suffix,0,12,1048576,'invalid');assert.equal(a.eventError,5);assert.equal(a.eventOffset,String(n));assert.equal(a.end,1);assert.equal(a.p[24],'0');record.trailing=a;
 // Actual long file (>12 groups), bounded final viewport. Test-only JSON
 // parses fixture offline for independent sampled ordinal/reference evidence.
 a=await load(long,0,12);assert.equal(a.p[3],'73');assert.deepEqual(a.p.slice(17,20),['1','48','24']);
 assert.ok(Number(a.p[13])<=12);assert.ok(Number(a.p[15])>0);assert.equal(a.p[16],'2');
 const all=[];let current=null;for(const line of readFileSync(long,'utf8').trimEnd().split('\n')){const q=JSON.parse(line);if(q.kind==='state_begin')current=q;else if(q.kind==='observations'&&q.first_index===0)current.value=q.values[0];else if(q.kind==='state_end'){assert.ok(current?.value);all.push(current);}}
 const cls=p=>p.role==='event'?2:p.committed?0:1;
 const bins=new Map();const shift=BigInt(a.p[15]);for(const p of all){const k=(BigInt(p.ordinal)>>shift).toString()+':'+cls(p);if(!bins.has(k))bins.set(k,[]);bins.get(k).push(p);}
 const rep=[];for(const q of bins.values()){let lo=q[0],hi=q[0];for(const p of q.slice(1)){if(p.value.value<lo.value.value)lo=p;if(p.value.value>hi.value.value)hi=p;}rep.push(q[0],q.at(-1),lo,hi);}
 const expected=[...new Map(rep.map(p=>[p.ordinal,p])).values()].sort((a,b)=>a.ordinal-b.ordinal);
 assert.deepEqual(a.points.map(p=>p[0]),expected.map(p=>String(p.ordinal)));
 assert.deepEqual(a.points.map(p=>BigInt(p[4]).toString(16).padStart(16,'0')),expected.map(p=>p.value.bits));
 record.decimated=a;record.longSlices=await readAll(long);await page.screenshot({path:join(out,'actual-decimated-events.png'),fullPage:true,animations:'disabled'});
 // A real delayed file read must not overwrite state of a switched mode,
 // and cancel while a real file read is held must stay cancelled.
 const hold=()=>page.evaluate(()=>{window.rHold=true;window.rRelease=null;});
 const held=()=>page.waitForFunction(()=>typeof window.rRelease==='function');
 const release=()=>page.evaluate(()=>window.rRelease());
 await opts(0,statSync(multi).size,12,1048576);await hold();await choose(multi);await held();
 await mode('legacy');await opts(0,statSync(refined).size,32,1048576);await choose(refined);await wait('complete-recorded');
 let b=await data();assert.equal(b.header,0);assert.equal(b.points.length,0);assert.ok(b.oldHeader&&b.oldPoints>0);
 await release();await page.waitForTimeout(150);assert.deepEqual(await data(),b);
 await mode('event-plan');await wait('invalid');await opts(0,statSync(multi).size,12,1048576);await hold();await choose(multi);await held();
 await page.locator('#cancel-button').click();await wait('cancelled');b=await data();assert.equal(b.eventStatus,6);assert.equal(b.p[0],'0');
 await release();await page.waitForTimeout(150);assert.deepEqual(await data(),b);
 assert.deepEqual(requests,[]);assert.deepEqual(errors,[]);
 assert.deepEqual(await page.evaluate(()=>[window.rWhole,window.rFrameJson]),[0,0]);
 writeFileSync(join(out,'browser-resource.json'),JSON.stringify({browser:browser.version(),requests,errors,actualLocalInput:true,records:record},null,2)+'\n');
}finally{await browser.close();}
