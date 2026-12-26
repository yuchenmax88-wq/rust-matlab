// Executes the actual generated HTML handlers and bundled Rust WASM with Node's File API.
// DOM wiring below is an in-memory event harness, NOT a browser or a rendering test.
import assert from 'node:assert/strict';
import vm from 'node:vm';
import {File} from 'node:buffer';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import path from 'node:path';
const [page,archives,engineering,out]=process.argv.slice(2);mkdirSync(out);
const script=readFileSync(page,'utf8').match(/<script>([\s\S]+)<\/script>/)[1];
const elements=new Map(),events={};let idserial=0,calls={compute:0,review:0,input:0},writes=0,network=0;
class Element {
 constructor(id){this.id=id;this.hidden=true;this.disabled=false;this.files=[];this.listeners={};this.dataset={};this.style={};this.checkedClasses=new Set();this.classList={add:k=>this.checkedClasses.add(k),contains:k=>this.checkedClasses.has(k),toggle:()=>{}}}
 set value(v){this._value=v;if(!v&&['reviewArchive','reviewExpected'].includes(this.id))this.files=[]}get value(){return this._value||''}
 focus(){} addEventListener(k,v){this.listeners[k]=v} getContext(){return{}} append(){} close(){}
}
const el=k=>{if(!elements.has(k))elements.set(k,new Element(k));return elements.get(k)};
const window={addEventListener(){}};const doc={body:el('body'),getElementById:el,querySelector:el,querySelectorAll:()=>[],createElement:()=>el('ephemeral-'+ ++idserial)};
const realInstantiate=WebAssembly.instantiate;let didInit=false;
const webasm={instantiate:async(...args)=>{const native=await realInstantiate(...args);
 const e=native.instance.exports;didInit=true;
 // Count invocations but deliver the actual WASM exports, memory, bytes and return values.
 return {instance:{exports:{...e,ruat_compute:()=>{calls.compute++;return e.ruat_compute()},ruat_review_inspect:()=>{calls.review++;return e.ruat_review_inspect()},ruat_input:n=>{calls.input++;return e.ruat_input(n)}}}};
}};
const ctx=vm.createContext({window,document:doc,WebAssembly:webasm,location:{hash:'#review'},atob,TextDecoder,TextEncoder,Uint8Array,DataView,ArrayBuffer,ResizeObserver:class{observe(){}},setTimeout,clearTimeout,fetch:()=>{network++;throw Error('unexpected network')},URL:{createObjectURL(){writes++;throw Error('unexpected download')}},console});
vm.runInContext(script,ctx);for(let n=0;n<500&&!vm.runInContext("typeof engine==='object'",ctx);n++)await new Promise(r=>setTimeout(r,5));
assert.ok(didInit&&el('body').classList.contains('readOnly'));assert.equal(el('reviewPanel').hidden,false);
const slot=el('reviewArchive'),outside=el('reviewExpected'),button=el('reviewCheck'),status=el('reviewOutcome');
const from=f=>new File([readFileSync(f)],path.basename(f));const select=f=>{slot.files=[f];slot.onchange();assert.equal(status.dataset.status,'none');assert.equal(outside.files.length,0)};
const expected=f=>{outside.files=[f];outside.onchange();assert.equal(status.dataset.status,'none')};
const check=async(name,state,contains)=>{await button.onclick();assert.equal(status.dataset.status,state,name+': '+status.textContent);if(contains)assert.ok(status.textContent.includes(contains),name+': '+status.textContent);events[name]={state,visibleText:status.textContent}};
const file=k=>from(path.join(archives,k));const en=(p)=>from(path.join(engineering,p));
const A=en('intended/independent-native.json'),B=en('other/independent-native.json'),T=en('two-native.json');
select(file('intended.rusp'));await check('internal-not-external','internal','1 / 2');expected(A);await check('passed-science','matched','已匹配独立回执');
expected(B);await check('wrong-external','refused','C25_REVIEW_EXTERNAL');select(file('other.rusp'));expected(B);await check('other-matches-its-own-receipt','matched','1 / 2');
select(en('intended/carried.ruaw'));expected(A);await check('plain-reviewed-container','matched','ruat-workbench 2');select(file('two.rusp'));expected(T);await check('two-of-two','matched','2 / 2');
for(const which of ['capture','old']){select(file(which+'.rusp'));await check('legacy-'+which,'absent','未携带');expected(A);await check('legacy-external-'+which,'refused','C25_REVIEW_REQUIRED')}
for(const name of ['v1-carries-v2','v2-carries-v1','v2-missing-engine','unknown-outer','unknown-inner','stale-author','truncated','trailing','nested-science-envelope']){
 select(file('bad-'+name+'.rusp'));await check('bad-'+name,'refused')
}
select(file('intended.rusp'));expected(new File([],'empty.json'));await check('empty-external-is-not-absence','refused','独立回执必须');
expected(new File([new Uint8Array(1048577)],'big.json'));await check('oversize-external','refused','1 MiB');
select(new File([new Uint8Array(6*1048576+1)],'big.rusp'));await check('oversize-project','refused','6 MiB');
select(new File(['1,2\n3,4\n'],'not-project.csv'));await check('numeric-csv-not-run','refused','C26_FORMAT');
let unlock, notify;const waiting=new Promise(res=>notify=res), original=file('intended.rusp'), real=original.arrayBuffer.bind(original);
original.arrayBuffer=async()=>{const raw=await real();notify();await new Promise(res=>unlock=res);return raw};
select(original);expected(A);const pending=button.onclick();await waiting;select(file('other.rusp'));unlock();await pending;assert.equal(status.dataset.status,'none');events.stale={state:'discarded'};
el('reviewClear').onclick();assert.ok(button.disabled);assert.equal(slot.files.length,0);assert.equal(outside.files.length,0);
assert.equal(calls.compute,0);assert.ok(calls.review>=18);assert.equal(network,0);assert.equal(writes,0);assert.equal(vm.runInContext('result',ctx),null);
const result={runtime:process.version,mode:'Node real WASM plus simulated DOM File events; no GUI rendering',calls,network_calls_observed:network,downloads_observed:writes,checks:events};writeFileSync(path.join(out,'summary.json'),JSON.stringify(result,null,2)+'\n');console.log(calls,Object.keys(events).length,'offline event scenarios');
