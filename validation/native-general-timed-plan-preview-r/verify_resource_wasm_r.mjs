// Independent external oracle; JSON.parse only in test, never product.
import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';
const [wasm,dir,longFile]=process.argv.slice(2);assert(wasm&&dir,'usage WASM FIXTURE_DIR [actual long raw]');
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm),{}),w=instance.exports;
const prefix='nv_view_general_timed_',g=(n,...args)=>w[prefix+n](...args);
const u=x=>BigInt.asUintN(64,x),bits=x=>BigInt('0x'+x),words=x=>[u(x),u(x>>64n)];
const rows=raw=>raw.toString('utf8').trimEnd().split('\n').map(l=>JSON.parse(l.replace(/"(?:\\.|[^"\\])*"|-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?/g,s=>s[0]==='"'?s:/^-?\d+$/.test(s)?'"@I'+s+'"':s),(_,x)=>typeof x==='string'&&/^@I-?\d+$/.test(x)?BigInt(x.slice(2)):x));
const fields=(name,n,...prefixArgs)=>Array.from({length:n},(_,i)=>u(g(name,...prefixArgs,i)));
const prog=()=>fields('progress_field',29);
const read=name=>fs.readFileSync(path.join(dir,name+'.ndjson'));
const frames=raw=>raw.toString('utf8').split(/(?<=\n)/).filter(Boolean).map(x=>Buffer.from(x));
const reset=(raw,index=0n,budget=8,cap=1048576n)=>assert.equal(g('reset',index,budget,BigInt(raw.length),BigInt(raw.length),cap),0);
const feed=(raw,size=65536,expected=0)=>{for(let i=0;i<raw.length;i+=size){let b=raw.subarray(i,i+size);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr()>>>0,b.length).set(b);assert.equal(g('feed',b.length),expected);}};
function proof(q){const c=q.canonical,f=q.terminal_factor,d=q.directions;return [1n,1n,q.gauge.ground_root,q.gauge.open_devices,...words(q.gauge.authorized),c.nnz,...c.ptr_owner,...c.row_owner,...c.value_owner,...words(c.prepaid),2n,...f.factor_owner_ids.flat(),...words(f.prepaid),...words(f.authorized),...words(d.factor_prepaid),...words(d.solve_prepaid),...words(d.solver_prepaid),BigInt(d.last_completed!==null)];}
function detail(r){
 const out=Array(77).fill(0n),c=r.cause;if(c===null)return out;
 out[0]=1n;
 if(c.kind==='floating'){out[1]=12n;return out;}
 const e=c.error,k=e.cause;
 out[1]={input:2n,numeric:3n,residual:7n}[k.kind];
 out[2]={factor:1n,solve:2n}[c.kind];out[3]=1n;
 const stages='Bind Validate Metadata Admit Allocate Initialize ScaleScan ScaleRow Ingest PivotStart PivotScan PivotRecord EliminateScan Multiplier MapRow UpdateVisit UpdateValue InsertFill Finalize Forward Backward AuditPlan AuditRows ScratchRelease Seal Prepare Commit'.split(' ');
 out[4]=BigInt(stages.indexOf(e.stage)+1);assert(out[4]>0n);
 const codes='ForeignContext WrongJob WrongSource Shape Capacity Overflow InvalidTolerance NonFinite NumericalPivotUnavailable SingularZeroColumn UnprovenPivot NumericArithmetic ScaleArithmetic FillLimit AuditArithmetic ResidualRejected Invariant'.split(' ');
 if(k.code!==undefined){out[5]=4n;out[6]=BigInt(codes.indexOf(k.code)+1);assert(out[6]>0n);}
 for(const [i,name] of ['row','column','slot','index'].entries()){if(e.site[name]!==null){out[12+2*i]=1n;out[13+2*i]=e.site[name];}}
 if(k.raw_word!=null){out[34]=1n;out[35]=bits(k.raw_word);}
 if(k.need!=null){out[36]=1n;out.splice(37,2,...words(k.need));}
 if(k.cap!=null){out[39]=1n;out.splice(40,2,...words(k.cap));}
 out[42]=1n;out.splice(43,2,...words(e.prepaid));out[45]=1n;out.splice(46,2,...words(e.authorized));
 if(k.bound_bits!=null){out[48]=1n;out[49]=bits(k.bound_bits[0]);out[50]=bits(k.bound_bits[1]);}
 if(k.evidence){out[51]=1n;out[52]=bits(k.tolerance_bits);if(k.evidence.kind==='exact'){out[48]=3n;out.splice(55,5,...k.evidence.lower.map(u));out.splice(60,5,...k.evidence.upper.map(u));}else{out[48]=2n;out[53]=k.evidence.row;out[54]=bits(k.evidence.ratio_bits);}}
 return out;
}
function empty(){for(const n of ['policy_field','active_proof_field','failure_prefix_field','failure_active_field','failure_detail_field'])assert.equal(u(g(n,0)),0n,n);assert.equal(g('point_count'),0);assert.equal(g('failure_present'),0);assert.equal(g('end_present'),0);}
assert.equal(w.nv_view_chunk_capacity(),65536);assert.equal(g('abi_version'),1);
const caseNames=['coupled-0-2-certified-pivots-none-exact-componentwise','event_fill-0-4','exact_solve_refusal-0-1','uncertified-0-2','singular-0-1','floating-0-1','exterior-0-1','coupled-1-1-signed-zero-policy'];
for(const name of caseNames){
 const raw=read(name),data=rows(raw),index=data[0].observe_start;
 reset(raw,index,16);empty();let previous=null,pending=null,pointCount=0;
 for(const [i,line] of frames(raw).entries()){
  const r=data[i];feed(line,37);
  if(r.kind==='header'){assert.equal(u(g('policy_field',0)),1n);assert.equal(u(g('policy_field',5)),bits(r.linear_policy.solve.relative_tolerance_bits));}
  if(r.kind==='state_begin'){assert.equal(u(g('active_proof_field',0)),0n);}
  if(r.kind==='linear_proof'){pending=proof(r);assert.deepEqual(fields('active_proof_field',32),[1n,r.ordinal,...pending.slice(1)]);assert.equal(g('point_count'),pointCount);}
  if(r.kind==='state_end'){
   assert.equal(u(g('active_proof_field',0)),0n);assert.equal(g('point_count'),pointCount+1);
   assert.deepEqual(fields('proof_field',31,pointCount,0),pending);
   const state=data.slice(0,i).findLast(x=>x.kind==='state_begin');
   assert.deepEqual(fields('proof_field',31,pointCount,1),state.method==='event'?previous:Array(31).fill(0n));
   assert.equal(u(g('proof_field',pointCount,2,0)),0n);assert.equal(u(g('proof_field',pointCount,0,31)),0n);
   previous=pending;pending=null;pointCount++;
  }
  if(r.kind==='linear_failure_prefix'){assert.equal(u(g('failure_prefix_field',0)),1n);assert.equal(u(g('failure_active_field',0)),0n);assert.equal(u(g('failure_detail_field',0)),0n);assert.equal(g('failure_present'),0);}
  if(r.kind==='linear_failure_active'){assert.equal(u(g('failure_active_field',0)),1n);assert.deepEqual(fields('failure_detail_field',77),detail(r));assert.equal(g('failure_present'),0);}
 }
 assert.equal(g('finish'),data.at(-1).outcome==='complete'?1:3);
 for(const n of ['policy_field','active_proof_field','failure_prefix_field','failure_active_field','failure_detail_field','progress_field','failure_field','header_field','end_field'])assert.equal(u(g(n,0xffffffff)),0n,n);
 // Genuine active/prefix cuts with late trailing mutation, compare every optional leaf field.
 for(const [i,r] of data.entries())if(['linear_proof','linear_failure_prefix','linear_failure_active'].includes(r.kind)){
  const all=frames(raw),pre=Buffer.concat(all.slice(0,i)),line=all[i],bad=Buffer.concat([line.subarray(0,line.length-1),Buffer.from('0\n')]);
  const proposed=Buffer.concat([pre,bad]);reset(proposed,index,16);feed(pre);
  const before=['policy_field','active_proof_field','failure_prefix_field','failure_active_field','failure_detail_field'].map((n,j)=>fields(n,[9,32,33,6,77][j]));
  const p=prog();feed(bad,65536,5);
  assert.equal(u(g('error_offset')),BigInt(pre.length));assert.equal(g('finish'),5);
  assert.deepEqual(['policy_field','active_proof_field','failure_prefix_field','failure_active_field','failure_detail_field'].map((n,j)=>fields(n,[9,32,33,6,77][j])),before);
  assert.equal(prog()[8],p[8]);assert.equal(prog()[10],p[10]);
 }
}
// Actual previous schema fixture, then wrong-mode bridge reads, then reverse.
const raw=read(caseNames[0]),old=read('legacy-old_long'),open=read('legacy-pure_g-0-1');
reset(raw);feed(raw);assert.equal(g('finish'),1);
for(const [pre,b] of [['nv_view_timed_',old],['nv_view_open_timed_',open]]) {
 const c=(n,...a)=>w[pre+n](...a);assert.equal(c('reset',0n,8,BigInt(b.length),BigInt(b.length),1048576n),0);empty();
 for(let i=0;i<b.length;i+=65536){const chunk=b.subarray(i,i+65536);new Uint8Array(w.memory.buffer,w.nv_view_input_ptr()>>>0,chunk.length).set(chunk);assert.equal(c('feed',chunk.length),0);}
 assert.equal(c('finish'),1);empty();
}
reset(raw);assert.equal(w.nv_view_timed_point_count(),0);assert.equal(w.nv_view_open_timed_point_count(),0);empty();
const h=frames(raw)[0];feed(h);const cap=prog()[11];assert(cap>0n);
reset(raw,0n,8,cap-1n);feed(h,65536,5);assert.equal(g('error_code'),11);assert.equal(g('header_present'),1);assert.equal(g('point_count'),0);assert.equal(prog()[11],0n);assert.equal(prog()[7],0n);
reset(raw);assert.equal(g('feed',65537),5);assert.equal(g('error_code'),3);assert.equal(prog()[0],0n);
if(longFile){
 const long=fs.readFileSync(longFile),all=rows(long),expected=all.filter(r=>r.kind==='state_end').length;assert(expected>16);
 for(const budget of [8,9,16]){
  reset(long,0n,budget);let last=0n,cap=0n,groups=0;
  for(const line of frames(long)){feed(line);let p=prog();assert(p[10]<=BigInt(budget));assert(p[12]>=last);last=p[12];if(cap)assert.equal(p[11],cap);else cap=p[11];if(p[8]>BigInt(groups))groups++;}
  assert.equal(groups,expected);assert.equal(g('finish'),1);assert(last>0n);
 }
}
console.log('N6a7d actual WASM R resource, typed leaf, transactional partial and cross-schema reset passed');
