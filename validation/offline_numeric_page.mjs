// Drives the actual generated HTML, WASM, native File reader and wired event callbacks.
// The minimal in-memory DOM / canvas is an event harness, not a browser render.
import vm from 'node:vm';
import {File,resolveObjectURL} from 'node:buffer';
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
export async function offlinePage(page, allowDownloads=false){
const script=readFileSync(page,'utf8').match(/<script>([\s\S]+)<\/script>/)[1];

const ids=new Map(),navs=[],s={compute:0,review:0,dl:0,net:0},downloads=[];
class E {
 constructor(id){this.id=id;this.dataset={};this.children=[];this.style={};this.textContent='';this.value='';this.files=[];this.disabled=false;this.classList={add(){},toggle(){}};this.selectedIndex=-1;}
 append(...xs){for(const x of xs){this.children.push(x);if(x instanceof E){if(x.id)ids.set(x.id,x);if(this.id==='nav')navs.push(x)}}}
 replaceChildren(...xs){this.children=xs}
 insertRow(){const b=new E();this.append(b);return b}
 insertCell(){const b=new E();this.append(b);return b}
 get lastChild(){return this.children.at(-1)}
 getContext(){return new Proxy({},{get(){return ()=>{}},set(){return true}})}
 setAttribute(){} focus(){} click(){if(this.tag==='a'&&this.href){const blob=resolveObjectURL(this.href);assert.ok(blob instanceof Blob);downloads.push({filename:this.download,blob});return}this.onclick?.({type:'click',target:this})}
}
const el=id=>ids.get(id);
for(const m of readFileSync(page,'utf8').matchAll(/\bid="([^"]+)"/g))ids.set(m[1],new E(m[1]));
for(const id of ['canvas','body','nav'])ids.set(id,new E(id));
const doc={getElementById:el,querySelector:el,querySelectorAll:()=>navs,createElement:tag=>Object.assign(new E(),{tag}),body:el('body')};
const wasm={instantiate:async(...args)=>{const {instance}=await WebAssembly.instantiate(...args),e=instance.exports;return {instance:{exports:{...e,ruat_compute:()=>{s.compute++;return e.ruat_compute()},ruat_review_inspect:()=>{s.review++;return e.ruat_review_inspect()}}}}}};
const ctx=vm.createContext({document:doc,window:{addEventListener(){}},WebAssembly:wasm,location:{hash:''},atob,TextDecoder,TextEncoder,Uint8Array,DataView,ArrayBuffer,
 Blob,Option:class{constructor(label,value){this.value=value}},ResizeObserver:class{observe(){}},fetch:()=>{s.net++;throw Error('network')},URL:{createObjectURL(blob){s.dl++;if(!allowDownloads)throw Error('unexpected download');return URL.createObjectURL(blob)},revokeObjectURL:u=>URL.revokeObjectURL(u)},console,setTimeout,clearTimeout});
vm.runInContext(script,ctx);
const get=js=>vm.runInContext(js,ctx);
for(let i=0;i<500&&!get('!!engine');i++)await new Promise(r=>setTimeout(r,4));
assert.ok(get('!!engine')&&s.compute>0);assert.ok(get('result')?.project,'initial filter demo failed: '+el('message').textContent);
const file=(name,text)=>new File([text],name);
const pick=async(slot,f)=>{const e=el(slot);e.files=f?[f]:[];return e.onchange({target:e})};
return {el,get,counts:s,downloads,file,pick};
}
