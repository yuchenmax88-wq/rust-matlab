// Actual offline Chromium resource gate, Node Playwright 1.62.1. No fake DOM or WASM.
// Usage: node validation/native-physics-viewer/browser-r.mjs VIEWER.html SCALE.ndjson OUT
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdirSync,readFileSync,writeFileSync,statSync,openSync,readSync,closeSync} from 'node:fs';
import {resolve,dirname,basename,join} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE?pathToFileURL(resolve(process.env.PLAYWRIGHT_MODULE)).href:'playwright');
const [viewer,large,out]=process.argv.slice(2).map(x=>resolve(x));
assert.ok(viewer&&large&&out,'viewer, actual 100k raw file, output directory required');mkdirSync(out,{recursive:true});
const fixture=dirname(fileURLToPath(import.meta.url));
const rc=join(fixture,'rc.ndjson'),partial=join(fixture,'storage-refusal.ndjson');
const rcBytes=readFileSync(rc),n=rcBytes.length,m=statSync(large).size,partialBytes=readFileSync(partial);
assert.equal(n,12063);assert.equal(createHash('sha256').update(rcBytes).digest('hex'),'bbee22ed84429726790b482578f64e6203715baaeaf288f1fb0d207ed6539a55');
assert.equal(partialBytes.length,14585);assert.equal(createHash('sha256').update(partialBytes).digest('hex'),'0ba4dbe96cf8147bfaded095747e112eccb6b7420da13d4803d43624190dccd7');
// External test-only metadata check; product receives raw bytes only through WASM.
const firstBuffer=Buffer.alloc(4096),fd=openSync(large,'r');let headerBytes;try{headerBytes=readSync(fd,firstBuffer,0,4096,0);}finally{closeSync(fd);}
const lineEnd=firstBuffer.subarray(0,headerBytes).indexOf(10);assert.ok(lineEnd>=0);const first=JSON.parse(firstBuffer.subarray(0,lineEnd).toString('utf8'));
assert.equal(first.schema,2);assert.equal(first.kind,'header');assert.equal(first.targets,3);assert.ok(first.unknowns>=100000&&m>65536);const largeIndex=first.observe_start;
const trailing=join(out,'trailing-actual-rc.ndjson');writeFileSync(trailing,Buffer.concat([rcBytes,Buffer.from('x')]));
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-dev-shm-usage','--disable-background-networking']});
try{
 const context=await browser.newContext({offline:true,viewport:{width:1200,height:900}});const page=await context.newPage();const requests=[],errors=[],records={};
 page.on('request',r=>requests.push(r.url()));page.on('pageerror',e=>errors.push(String(e)));
 // Forward actual exports unchanged. Instrument real File slices/reads, no simulated data.
 await page.addInitScript(()=>{
  const slice=Blob.prototype.slice,read=Blob.prototype.arrayBuffer,blobText=Blob.prototype.text,info=new WeakMap(),instantiate=WebAssembly.instantiate;
  window.rWasmReady=false;WebAssembly.instantiate=async function(...args){const result=await instantiate.apply(this,args);window.rActualExports=result.instance.exports;window.rWasmReady=true;return result;};
  window.rCalls=[];window.rHold=false;window.rRelease=null;window.rWhole=0;window.rActive=0;window.rPeak=0;
  const prohibit=()=>{window.rWhole++;throw Error('whole-file read prohibited by independent R');};
  Blob.prototype.slice=function(a,b,t){const out=slice.call(this,a,b,t);if(this instanceof File){const e={name:this.name,start:a,end:b,size:this.size,bytes:out.size};window.rCalls.push(e);info.set(out,e);}return out;};
  Blob.prototype.arrayBuffer=async function(){if(this instanceof File)return prohibit();const e=info.get(this);if(e){e.read=true;window.rActive++;window.rPeak=Math.max(window.rPeak,window.rActive);}let data;try{data=await read.call(this);}finally{if(e)window.rActive--;}
   if(e){e.actual=data.byteLength;if(window.rHold){window.rHold=false;await new Promise(resolve=>window.rRelease=resolve);}}return data;};
  Blob.prototype.text=function(...args){if(this instanceof File)return prohibit();return blobText.apply(this,args);};
  for(const key of ['readAsArrayBuffer','readAsText','readAsDataURL','readAsBinaryString']){const actual=FileReader.prototype[key];if(typeof actual==='function')FileReader.prototype[key]=function(blob,...args){if(blob instanceof File)return prohibit();return actual.call(this,blob,...args);};}
 });
 await page.goto(pathToFileURL(viewer).href);await page.waitForFunction(()=>window.rWasmReady===true);await page.waitForFunction(()=>!document.getElementById('load-button').disabled);
 const field=async(id,v)=>page.locator('#'+id).fill(String(v));
 const options=async(index,cap,budget,viewport)=>{for(const [id,v] of [['selected-index',index],['input-cap',cap],['point-budget',budget],['viewport-cap',viewport]])await field(id,v);};
 const clearCalls=()=>page.evaluate(()=>{window.rCalls=[];window.rPeak=window.rActive;});
 const select=path=>page.locator('#file-input').setInputFiles(path);
 const replay=()=>page.locator('#load-button').click();
 const expectStatus=async s=>{try{await page.waitForFunction(s=>document.getElementById('status').dataset.status===s,s,{timeout:180000});}catch(error){
  const observed=await page.evaluate(()=>{const status=document.getElementById('status'),progress=document.getElementById('progress'),f=document.getElementById('file-input').files[0],e=window.rActualExports;return {status:status.dataset.status,text:status.textContent,progress:{...progress.dataset},file:f?{name:f.name,size:f.size}:null,wasm:e?{status:e.nv_view_status(),error:e.nv_view_error_code(),header:e.nv_view_header_present(),points:e.nv_view_point_count()>>>0,capacity:BigInt.asUintN(64,e.nv_view_progress_field(6)).toString()}:null};});
  console.error('Expected terminal status',s,'observed',JSON.stringify(observed));throw error;
 }};
 const progress=()=>page.locator('#progress').evaluate(el=>({...el.dataset}));
 const assertProgress=async expected=>{const d=await progress();for(const [k,v] of Object.entries(expected))assert.equal(d[k],String(v),k+' '+JSON.stringify(d));return d;};
 const readExpect=async path=>{const {calls,whole,peak}=await page.evaluate(()=>({calls:window.rCalls,whole:window.rWhole,peak:window.rPeak}));assert.ok(calls.length>0);const size=statSync(path).size;let offset=0;
  for(const x of calls){assert.equal(x.name,basename(path));assert.equal(x.read,true);assert.equal(x.actual,x.bytes);assert.ok(x.bytes>0&&x.bytes<=65536);assert.equal(x.start,offset);assert.equal(x.end,offset+x.bytes);assert.equal(x.size,size);offset=x.end;}
  assert.equal(offset,size);assert.equal(whole,0);assert.equal(peak,1,'serial actual File.slice reads');return calls.length;};
 const actualWasm=()=>page.evaluate(()=>{const e=window.rActualExports;return {header:e.nv_view_header_present(),points:e.nv_view_point_count()>>>0,capacity:BigInt.asUintN(64,e.nv_view_progress_field(6)).toString(),status:e.nv_view_status(),error:e.nv_view_error_code()};});
 const noSlice=async()=>assert.deepEqual(await page.evaluate(()=>window.rCalls),[]);
 const waitHold=()=>page.waitForFunction(()=>typeof window.rRelease==='function');
 const armHold=()=>page.evaluate(()=>{window.rHold=true;window.rRelease=null;});
 const release=()=>page.evaluate(()=>window.rRelease());
 const actualEmpty={header:0,points:0,capacity:'0',status:3,error:1};
 await options(0,n,8,1048576);await clearCalls();await select(rc);await expectStatus('complete-recorded');let d=await assertProgress({received:n,processed:n,committed:n,frames:20,complete:6,retained:6,bins:0,errorCode:0});assert.equal(await readExpect(rc),1);const pointBytes=Number(d.capacity)/6;assert.ok(Number.isSafeInteger(pointBytes)&&pointBytes>0);records.rc_exact=d;
 const actualRc={header:1,points:6,capacity:String(6*pointBytes),status:1,error:0};assert.deepEqual(await actualWasm(),actualRc);
 await options(0,n-1,8,1048576);await clearCalls();await replay();await expectStatus('invalid');await assertProgress({received:0,processed:0,committed:0,complete:0,retained:0,capacity:0,errorCode:2,errorOffset:0});await noSlice();
 await options(0,n,8,6*pointBytes-1);await clearCalls();await replay();await expectStatus('invalid');d=await assertProgress({received:n,processed:907,committed:0,complete:0,retained:0,capacity:0,errorCode:13,errorOffset:0});assert.equal(await readExpect(rc),1);records.viewport_one_short=d;
 await options(0,n,4,4*pointBytes);await clearCalls();await replay();await expectStatus('complete-recorded');d=await assertProgress({received:n,processed:n,committed:n,frames:20,complete:6,retained:2,capacity:4*pointBytes,bins:1,errorCode:0});records.reduced=d;
 for(const [slot,ordinal,value] of [[0,0,'0000000000000000'],[1,5,'4016000000000000']]){await field('sample-index',slot);await page.waitForFunction(o=>document.getElementById('sample-detail').dataset.ordinal===String(o),ordinal);assert.equal(await page.locator('#sample-detail').getAttribute('data-value-bits'),value);}
 // Real lower StorageLaw failure session: 18 declared, 8 completed, 25 frames, no footer.
 const pn=partialBytes.length;await options(0,pn,20,1048576);await clearCalls();await select(partial);await expectStatus('incomplete');d=await assertProgress({received:pn,processed:pn,committed:pn,frames:25,complete:8,retained:8,errorCode:8,errorOffset:pn});assert.equal(await readExpect(partial),1);records.partial_lower_storage=d;
 await options(0,n+1,8,1048576);await clearCalls();await select(trailing);await expectStatus('invalid');d=await assertProgress({received:n+1,processed:n+1,committed:n,frames:20,complete:6,retained:6,errorCode:5,errorOffset:n});records.trailing=d;
 await options(largeIndex,m,4,4*pointBytes);await clearCalls();await select(large);await expectStatus('complete-recorded');d=await assertProgress({received:m,processed:m,committed:m,complete:3,retained:3,capacity:3*pointBytes,errorCode:0});records.scale={progress:d,actual_slices:await readExpect(large),unknowns:first.unknowns,targets:3};await page.screenshot({path:join(out,'actual-scale-recorded.png'),animations:'disabled'});
 // Real already acquired but delayed File.slice completion cannot mutate a new preview generation.
 await options(largeIndex,m,4,4*pointBytes);await clearCalls();await armHold();await replay();await waitHold();await options(0,n,8,1048576);await select(rc);await expectStatus('complete-recorded');let prior=await progress();await release();await page.waitForTimeout(200);assert.deepEqual(await progress(),prior);assert.equal(await page.locator('#status').getAttribute('data-status'),'complete-recorded');await assertProgress({complete:6,retained:6});assert.deepEqual(await actualWasm(),actualRc);records.stale_switch=true;
 await options(largeIndex,m,4,4*pointBytes);await armHold();await select(large);await waitHold();await page.locator('#cancel-button').click();await expectStatus('cancelled');prior=await progress();await assertProgress({received:0,processed:0,committed:0,complete:0,retained:0,errorCode:11,errorOffset:0});await release();await page.waitForTimeout(200);assert.deepEqual(await progress(),prior);assert.equal(await page.locator('#status').getAttribute('data-status'),'cancelled');records.stale_cancel=true;
 await options(0,n,8,1048576);await select(rc);await expectStatus('complete-recorded');assert.deepEqual(await actualWasm(),actualRc);
 await options('1e0',m,4,4*pointBytes);await clearCalls();await replay();await expectStatus('invalid');await assertProgress({received:0,processed:0,committed:0,complete:0,retained:0,capacity:0,errorCode:1,errorOffset:0});await noSlice();assert.equal(await page.locator('#metadata').getAttribute('data-index'),null);assert.deepEqual(await actualWasm(),actualEmpty);records.invalid_ui_releases_actual_wasm=true;
 await options(0,n,8,1048576);assert.deepEqual(await page.locator('#file-input').evaluate(el=>({name:el.files[0].name,size:el.files[0].size})),{name:basename(rc),size:n});await replay();await expectStatus('complete-recorded');assert.deepEqual(await actualWasm(),actualRc);assert.equal(await readExpect(rc),1);await clearCalls();await select([]);await expectStatus('idle');await noSlice();assert.deepEqual(await actualWasm(),actualEmpty);assert.equal(await page.locator('#metadata').getAttribute('data-index'),null);records.empty_file_releases_actual_wasm=true;
 await options(largeIndex,m,4,4*pointBytes);await armHold();await select(large);await waitHold();await select([]);await expectStatus('idle');assert.deepEqual(await actualWasm(),actualEmpty);await release();await page.waitForTimeout(200);assert.deepEqual(await actualWasm(),actualEmpty);assert.equal(await page.locator('#status').getAttribute('data-status'),'idle');records.stale_clear_actual_wasm=true;
 assert.deepEqual(errors,[]);assert.deepEqual(requests.filter(r=>/^(https?|wss?):/.test(r)),[]);assert.equal(await page.evaluate(()=>window.rWhole),0);
 const result={browser:browser.version(),actual_local_file_inputs:true,no_whole_file_reads:true,network_requests:[],records};writeFileSync(join(out,'browser-resource.json'),JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result));
}finally{await browser.close();}
