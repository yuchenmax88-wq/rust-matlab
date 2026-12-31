import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
const [wasm,manifest]=process.argv.slice(2);
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{});const w=instance.exports;
const u=x=>BigInt.asUintN(64,x),n=x=>Number(u(x)),h=x=>u(x).toString(16).padStart(16,'0');
const C=JSON.parse(fs.readFileSync(manifest,'utf8')),D=path.dirname(manifest);
const M=JSON.parse(fs.readFileSync(path.join(D,'mutations.json'),'utf8')),CUT=JSON.parse(fs.readFileSync(path.join(D,'cuts.json'),'utf8'));
for(const c of C)c.path=path.resolve(D,c.path);
const BASE=C.find(c=>c.label==='rc3-binary-0-18');
const statuses=['Reading','CompleteRecorded','Incomplete','Invalid','Cancelled'];
const errors=['None','InvalidOptions','InputLimit','FrameExtent','FrameSyntax','Protocol','Selection','Value','Incomplete','OutputLimit','OutputIo','Cancelled','ReceiptMismatch','ViewportLimit','Allocation','FileExtent'];
const progress=()=>Array.from({length:9},(_,i)=>n(w.nv_view_progress_field(i)));
const repair=()=>Array.from({length:17},(_,i)=>u(w.nv_view_repair_field(i)).toString());
const points=()=>Array.from({length:w.nv_view_point_count()>>>0},(_,i)=>({ordinal:n(w.nv_view_point_field(i,0)),time_bits:h(w.nv_view_point_field(i,1)),index:n(w.nv_view_point_field(i,2)),unit:n(w.nv_view_point_field(i,3)),value_bits:h(w.nv_view_point_field(i,4))}));
function expected(c){let a=[c.schema,c.count,c.last?1:0].map(String);const b=c.last;if(b)a.push(String(b.ordinal),BigInt('0x'+b.time_bits).toString(),String(b.record),String(b.branch_row),...['signed_lower_bits','signed_upper_bits','defect_upper_bits','local_scale_bits','threshold_bits'].map(k=>BigInt('0x'+b[k]).toString()),...b.first_x_owner.map(String),...b.final_x_owner.map(String),String(b.eligibility_authorized));else a.push(...Array(14).fill('0'));return a;}
function feed(c,part,valid){
 let f=fs.openSync(c.path,'r'),size=fs.fstatSync(f).size,buf=Buffer.alloc(part),at=0,digest=crypto.createHash('sha256');
 let status=w.nv_view_reset(BigInt(c.index),c.budget,BigInt(size),134217728n,1048576n);
 assert.equal(status,0);
 while(at<size&&status===0){let bytes=fs.readSync(f,buf,0,Math.min(part,size-at),at);assert.ok(bytes>0);const piece=buf.subarray(0,bytes);digest.update(piece);
 new Uint8Array(w.memory.buffer,w.nv_view_input_ptr()>>>0,bytes).set(piece);at+=bytes;status=w.nv_view_feed(bytes);}
 fs.closeSync(f);assert.equal(at,size);assert.equal(digest.digest('hex'),c.sha256);
 if(status===0)status=w.nv_view_finish();
 assert.equal(status,statuses.indexOf(c.status),c.label);assert.equal(w.nv_view_error_code(),errors.indexOf(c.error),c.label);assert.equal(n(w.nv_view_error_offset()),c.offset);assert.deepEqual(repair(),expected(c),c.label+' summary');assert.equal(u(w.nv_view_repair_field(17)),0n);
 const p=progress();assert.deepEqual(p.slice(0,5),[size,size,c.committed,c.frames,c.complete]);assert.deepEqual(points(),c.retained);
 if(valid){assert.deepEqual(p.slice(7),[c.bins,c.mode]);assert.equal(w.nv_view_header_present(),1);assert.deepEqual(Array.from({length:7},(_,i)=>n(w.nv_view_header_field(i))),c.header);}
 assert.equal(p[5],c.retained.length);assert.ok(p[6]<=1048576);
 const snap=JSON.stringify([progress(),repair(),points(),w.nv_view_status(),w.nv_view_error_code()]);
 w.nv_view_feed(65537);w.nv_view_finish();w.nv_view_cancel();assert.equal(JSON.stringify([progress(),repair(),points(),w.nv_view_status(),w.nv_view_error_code()]),snap);
}
assert.equal(w.nv_view_chunk_capacity()>>>0,65536);assert.deepEqual(repair(),Array(17).fill('0'));
let total=0;
for(const c of C){feed(c,65536,true);total++;if(c.file_bytes<100000){feed(c,7,true);total++;}}
for(const [isCut,obj] of [[false,M],[true,CUT]])for(const [label,e] of Object.entries(obj)){
 let c={...e,label,path:path.join(D,'mutations',e.file),index:0,budget:18,status:isCut?'Incomplete':'Invalid',error:e.code,committed:e.offset,retained:BASE.retained.slice(0,e.complete)};
 feed(c,7,false);total++;
}
assert.equal(w.nv_view_reset(0n,18,BigInt(BASE.file_bytes),BigInt(BASE.file_bytes-1),1048576n),3);assert.equal(w.nv_view_error_code(),2);assert.deepEqual(repair(),Array(17).fill('0'));
assert.equal(w.nv_view_reset(0n,18,BigInt(BASE.file_bytes),134217728n,1n),0);
const fd=fs.openSync(BASE.path,'r'),buf=Buffer.alloc(65536),read=fs.readSync(fd,buf,0,buf.length,0);fs.closeSync(fd);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr()>>>0,read).set(buf.subarray(0,read));
assert.equal(w.nv_view_feed(read),3);assert.equal(w.nv_view_error_code(),13);assert.deepEqual(repair(),Array(17).fill('0'));
console.log('actual recorded WASM cases',total,'passed including exact summary, sticky terminal and cap reset');
