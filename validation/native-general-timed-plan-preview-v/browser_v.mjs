import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import crypto from 'node:crypto';import {pathToFileURL} from 'node:url';
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE||'playwright');
const [html,manifest,fixtures,external,logs]=process.argv.slice(2);
const all=JSON.parse(fs.readFileSync(manifest)),cases=all.filter(c=>c.name==='general_long'&&c.budget===8||c.index===0&&/^(event_fill-0|exact_solve|uncertified|singular|floating|exterior|coupled-0-2-certified-pivots-none-exact)/.test(c.name)||c.name==='coupled-1-1-signed-zero-policy');
const browser=await chromium.launch({headless:true,...(process.env.CHROMIUM_PATH?{executablePath:process.env.CHROMIUM_PATH}:{}),args:['--disable-background-networking']});
const context=await browser.newContext({viewport:{width:1280,height:1000},offline:true}),page=await context.newPage(),requests=[],errors=[];
context.on('request',r=>{if(/^https?:/i.test(r.url()))requests.push(r.url());});page.on('pageerror',e=>errors.push(String(e)));
await page.addInitScript(()=>{window.__vDraw={arcs:[],diamonds:0};const clear=CanvasRenderingContext2D.prototype.clearRect,arc=CanvasRenderingContext2D.prototype.arc,close=CanvasRenderingContext2D.prototype.closePath;CanvasRenderingContext2D.prototype.clearRect=function(...a){window.__vDraw={arcs:[],diamonds:0};return clear.apply(this,a);};CanvasRenderingContext2D.prototype.arc=function(...a){window.__vDraw.arcs.push(a.slice(0,3));return arc.apply(this,a);};CanvasRenderingContext2D.prototype.closePath=function(...a){window.__vDraw.diamonds++;return close.apply(this,a);};});
fs.mkdirSync(logs,{recursive:true});const wait=s=>page.waitForFunction(x=>document.getElementById('status').dataset.status===x,s,{timeout:120000});
let last=null;
try{
 await page.goto(pathToFileURL(path.resolve(html)).href);await page.locator('#recorded-mode').selectOption('general-timed-plan');
 for(const c of cases){
  const file=[path.join(fixtures,c.name+'.ndjson'),path.join(external,c.name+'.ndjson')].find(fs.existsSync);
  assert.equal(crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex'),c.sha256);
  await page.locator('#selected-index').fill(String(c.index));await page.locator('#point-budget').fill(String(c.budget));await page.locator('#input-cap').fill('134217728');await page.locator('#viewport-cap').fill('1048576');
  await page.evaluate(()=>window.__vGeneration=generation);
  if(last===file)await page.locator('#load-button').click();else await page.locator('#file-input').setInputFiles(file);last=file;
  await page.waitForFunction(()=>generation!==window.__vGeneration);await wait(c.status===1?'complete-recorded':'error-recorded');
  const actual=await page.evaluate(()=>{const g=n=>engine['nv_view_general_timed_'+n],u=x=>BigInt.asUintN(64,x).toString(),f=(fn,n)=>Array.from({length:n},(_,i)=>u(fn(i)));return {points:Array.from({length:g('point_count')()},(_,i)=>[f(k=>g('point_field')(i,k),35),f(k=>g('proof_field')(i,0,k),31),f(k=>g('proof_field')(i,1,k),31)]),policy:f(g('policy_field'),9),prefix:f(g('failure_prefix_field'),33),active:f(g('failure_active_field'),6),detail:f(g('failure_detail_field'),77)};});
  assert.deepEqual(actual.points,c.points);assert.deepEqual(actual.policy,c.policy);assert.deepEqual(actual.prefix,c.failure_prefix);assert.deepEqual(actual.active,c.failure_active);assert.deepEqual(actual.detail,c.failure_detail);
  assert.match(await page.locator('#metadata').innerText(),/schema\s*8/i);
  if(c.active_meta?.cause?.error?.cause?.code){assert.match(await page.locator('#event-summary').innerText(),new RegExp(c.active_meta.cause.error.cause.code,'i'));}
  if(c.active_meta?.cause?.error?.cause?.kind==='residual')assert.match(await page.locator('#event-summary').innerText(),/AuditRows|residual/i);
  for(let i=0;i<c.points.length;i++){
   const q=c.points[i][0],box=page.locator('#sample-index');await box.fill(String(i));await box.press('Enter');await box.blur();
   await page.waitForFunction(({o,b})=>{const d=document.getElementById('sample-detail');return d.dataset.ordinal===o&&d.dataset.valueBits===b;},{o:q[0],b:BigInt(q[4]).toString(16).padStart(16,'0')});
   const shown=await page.locator('#sample-detail').innerText();assert.match(shown,/proof|证据|证明/i);
   if(q[21]==='1')assert.match(shown,/before|事件前/i);
  }
  const rings=c.points.filter(p=>p[0][21]==='1').length,draw=await page.evaluate(()=>window.__vDraw);
  assert(draw.arcs.length>=c.points.length&&draw.diamonds>=rings);
  await page.screenshot({path:path.join(logs,c.name+'-'+c.index+'-time.png'),fullPage:true});
  if(rings){await page.locator('#event-axis').selectOption('ordinal');await page.screenshot({path:path.join(logs,c.name+'-'+c.index+'-ordinal.png'),fullPage:true});await page.locator('#event-axis').selectOption('time');}
 }
 await page.locator('#recorded-mode').selectOption('timed-plan');await wait('invalid');assert.equal(await page.evaluate(()=>engine.nv_view_general_timed_point_count()),0);
 await page.locator('#recorded-mode').selectOption('open-timed-plan');await wait('invalid');assert.equal(await page.evaluate(()=>engine.nv_view_general_timed_failure_detail_field(0).toString()),'0');
 assert.deepEqual(requests,[]);assert.deepEqual(errors,[]);console.log('Actual browser cases',cases.length,'zero external requests/page errors');
}finally{await browser.close();}
