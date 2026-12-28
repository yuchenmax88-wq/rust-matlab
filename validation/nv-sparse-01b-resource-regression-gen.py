"""Emit static Rust expected literals from frozen independent 01b public JSON only."""
import json,pathlib,sys,hashlib
root=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2])
small=root/"nv-sparse-01b-r2-resource-public-expected.json";large=root/"nv-sparse-01b-r2-resource-public-large-expected.json"
assert hashlib.sha256(small.read_bytes()).hexdigest()=="92a8345c94834845c5d3e60583a43b0c965f0f813305413ccd615b05d648ed70"
assert hashlib.sha256(large.read_bytes()).hexdigest()=="ce4a124ceea4533ae9f66472c39da5bb7033940ac446df69649e4f7a8135cfc1"
groups="open_metadata poll rebind_ptr rebind_row raw_word original_sym_col original_entry mirror_setup mirror_compare mirror_value_compare hash_header_byte_chunk hash_feed hash_finish alloc init_value init_dot init_mark factor_col slot_prepare source_map normalize_scatter incident_entry update final_cell diag_guard_sqrt offdiag_divide release hash_encode_word final_metadata".split()
assert len(groups)==29
def camel(s):return ''.join(x[:1].upper()+x[1:] for x in s.split('_'))
def arr(a):return "["+",".join(str(x)for x in a)+"]"
def opt(x):return "None"if x is None else f"Some({x})"
def state(v,q,final=False):
 c=v["counts"];g=v["groups"];live=v["live_before_return"]if final else v["live"]
 successes=c.get("successful_reserves",0);requests=c.get("reserve_requests",0)
 # Historical accepted capacity fields; source/plan owners set after valid metadata.
 capacities=[8*q["f"]if successes>=1 else 0,8*q["n"]if successes>=2 else 0,4*q["n"]if successes>=3 else 0]
 last_capacity=None if not successes else capacities[successes-1]
 main=[v["work"],v["polls"],live,v["peak"],requests,successes,g.get("release",0),q["S"]if live else 0,q["P"]if live else 0,*capacities]
 data=[c.get(k,0)for k in ["ptr_matched","rows_matched","raw_checked","scale_words","original_diagonals","mirrors_verified","mirror_comparisons"]]
 data +=[c.get("source_hash_header_bytes",0)+c.get("factor_hash_header_bytes",0),c.get("source_hash_bytes",0)+c.get("factor_hash_bytes",0),c.get("source_hash_blocks",0)+c.get("factor_hash_blocks",0)]
 data +=[c.get(k,0)for k in ["values_initialized","dot_initialized","mark_initialized","slots_prepared","source_maps","normalization_attempts","normalizations","incident_entries","product_attempts","products","add_attempts","adds","updates","subtract_attempts","subtractions","diagonal_attempts","ratio_attempts","ratios","sqrt_attempts","sqrts","divide_attempts","divides","pivots","final_writes","factor_columns_completed"]]
 assert len(data)==35
 return "ExpectedState{main:"+arr(main)+",data:"+arr(data)+",groups:"+arr([g.get(k,0)for k in groups])+",last_capacity:"+opt(last_capacity)+",scale:"+opt(v["scale_bits"])+",eps:"+opt(v["threshold_bits"])+"}"
def event(v,q):
 s=v["event"];kind=""
 if s=="Meter":kind="K::Meter(G::"+camel(v["next_group"])+")"
 elif s.startswith("Begin:"):kind="K::Begin"
 elif s.startswith("BeforeAlloc:"):kind="K::BeforeAlloc(A::"+s.split(":")[1]+")"
 else:kind="K::"+s
 return "ExpectedCut{phase:P::"+v["phase"]+",kind:"+kind+",state:"+state(v,q)+"}"
def quote(q,provided):
 n,m,f,u,h,d=[q[x]for x in ("n","m","f","u","h","d")];bs=76+8*m;bl=140+8*f
 hs=76+bs+64*((bs+9+63)//64);hl=140+bl+64*((bl+9+63)//64)+2*f
 fields=dict(n=n,m=m,f=f,u=u,h=h,d=d,source_owner_bytes=q["S"],plan_owner_bytes=q["P"],packed_bytes=8*f,dot_bytes=8*n,mark_bytes=4*n,retained_factor_bytes=q["retained"],metadata_bytes=8192,resident_bytes=q["B"],payload_bytes=q["payload"],response_bytes=0,
 open_metadata=1024,final_metadata=1024,rebind_ptr=4*(n+1),rebind_row=4*m,raw_word=4*m,original_sym_col=4*n,original_entry=8*m,mirror_setup=6*h,mirror_value_compare=6*h,
 source_hash_header_bytes=76,source_hash_bytes=bs,source_hash_blocks=(bs+9+63)//64,source_hash_work=hs,alloc=192,init_value=2*f,init_dot=2*n,init_mark=2*n,factor_col=4*n,slot_prepare=8*f,source_map=5*m,
 normalize_scatter=12*(h+n),incident_entry=8*d,update=12*u,final_cell=8*f,diag_guard_sqrt=12*n,offdiag_divide=6*d,release=128,
 factor_hash_header_bytes=140,factor_hash_bytes=bl,factor_hash_blocks=(bl+9+63)//64,factor_hash_encode_work=2*f,factor_hash_work=hl,
 fixed_nonpoll_work=q["fixed_nonpoll"],mirror_compare_min_steps=q["mirror_compare_min"],mirror_compare_max_steps=q["mirror_compare_max"],explicit_polls=14,
 meter_polls_upper_bound=(q["fixed_nonpoll"]+4*q["mirror_compare_max"]-2048)//129,work_floor=q["floor"],work_upper_bound=q["upper"])
 return "SparseLltQuoteV1{"+",".join(k+":"+str(v)for k,v in fields.items())+",hard_limits:SparseLltLimitsV1{resident_bytes:8388608,work:40000000,payload_bytes:16777216},order:SparseOrderKindV1::"+("Provided"if provided else"Natural")+"}"
def coords(c):
 # Exact expected fields from independent paid action semantics. Raw/rebind linear
 # index maps to word; numeric original slots and permuted target/term fields distinct.
 if "original_ptr"in c:c={"word":c["original_ptr"]}
 return "LltCoordsV1{"+",".join(k+":"+opt(c.get(old))for k,old in [("original_col","original_col"),("original_row","original_row"),("original_slot","original_slot"),("mirror_slot","mirror_slot"),("col","factor_col"),("row","factor_row"),("prior_col","prior_col"),("prior_slot","prior_slot"),("target_slot","target_slot"),("word","word")])+"}"
def fixture(name,v):
 q=v["quote"];inp=v.get("input",{});provided=inp.get("plan_order")is not None or name.startswith("star-leaf")or name.startswith("provided-identity")
 res=v["result"];outcome=v["outcome"]
 if outcome=="SUCCESS":
  result="Some(ExpectedResult{source:"+arr(bytes.fromhex(res["source_digest"]))+",factor:"+arr(bytes.fromhex(res["factor_digest"]))+",scale:"+str(res["scale_bits"])+",eps:"+str(res["threshold_bits"])+",values:&"+arr(res.get("values_bits",[]))+"})";error="None"
 else:
  result="None";x=outcome;co=dict(x["coords"])
  if x["phase"]=="HashFactor" and "factor_slot"in co:
   co["word"]=140+8*co["factor_slot"] if x["next_group"]=="hash_feed" else co["factor_slot"]
  if x["reason"]=="NOT_SYMMETRIC":
   source_cols=inp["source_cols"];i=co["original_row"];j=co["original_col"]
   co["mirror_slot"]=sum(map(len,source_cols[:i]))+source_cols[i].index(j)
  error="Some(ExpectedError{reason:"+json.dumps(x["reason"])+",phase:P::"+x["phase"]+",need:"+opt(x["need"])+",cap:"+opt(x["cap"])+",delta:"+opt(x["requested_delta"])+",op:"+("None"if x["operation"]is None else"Some("+json.dumps(x["operation"])+")")+",raw:"+opt(x["raw_word"])+",mirror:"+opt(x["mirror_raw_word"])+",actual:"+opt(x["actual"])+",expected:"+opt(x["expected"])+",coords:"+coords(co)+"})"
 plan_order=inp.get("plan_order") or []
 sptr=[0];srow=[]
 for col in inp.get("source_cols",[]):srow+=col;sptr.append(len(srow))
 return "ExpectedFixture{name:"+json.dumps(name)+",quote:"+quote(q,provided)+",caps:"+arr(v["caps"])+",plan_ptr:&"+arr(inp.get("plan_ptr",[]))+",plan_rows:&"+arr(inp.get("plan_rows",[]))+",plan_order:&"+arr(plan_order)+",source_ptr:&"+arr(sptr if srow else[])+",source_rows:&"+arr(srow)+",source_bits:&"+arr(inp.get("source_bits",[]))+",result:"+result+",error:"+error+",final_state:"+state(v,q,True)+",cuts:&[\n"+",\n".join(event(c,q)for c in v["cuts"])+"\n]}"
data=json.loads(small.read_text());big=json.loads(large.read_text())
for name in ("raw-inf","raw-nan","spare-source"):del data[name]
s="// Frozen independent public resource oracle literal conversion only.\nconst PUBLIC_FIXTURES:&[ExpectedFixture]=&[\n"+",\n".join(fixture(k,v)for k,v in data.items())+"\n];\nconst LARGE_FIXTURES:&[ExpectedFixture]=&[\n"+",\n".join(fixture(k,v)for k,v in big.items())+"\n];\n"
out.write_text(s)
