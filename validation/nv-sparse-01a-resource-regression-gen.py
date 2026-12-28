"""Emit static Rust literals from frozen independent public JSON only."""
import json,pathlib,sys,hashlib,importlib.util
root=pathlib.Path(sys.argv[1]); out=pathlib.Path(sys.argv[2])
small=root/"nv-sparse-01a-resource-public-expected.json";large=root/"nv-sparse-01a-resource-public-large-expected.json"
assert hashlib.sha256(small.read_bytes()).hexdigest()=="577774a76270b8f41fd23fdda0b2ff042828c6345428a29237ffbacb88000522"
assert hashlib.sha256(large.read_bytes()).hexdigest()=="704f88d492209d8f1d06a1645bba140ef588c592e26f92724b581f78351cae6f"
groups="open_metadata poll ptr_pair source_row_col source_row raw_word sym_col sym_entry mirror_setup mirror_compare mirror_finish diag_finish alloc init_word perm perm_verify tree_col tree_map tree_path_check tree_path_step tree_verify drop reach_count_col reach_count_map reach_count_check reach_count_step reach_count_unique count_sum_u fill_admission prefix_initial l_prefix cursor_diag copy_word reach_emit_col reach_emit_map reach_emit_check reach_emit_step reach_emit_unique cursor_check l_col_verify l_row_verify inc_count_col inc_count_slot inc_prefix init_pair inc_cursor_reset inc_emit_col inc_emit_slot inc_row_verify inc_pair_verify hash_header_byte_chunk hash_encode_word hash_feed hash_finish final_metadata".split()
assert len(groups)==55
def camel(s):return ''.join(x[:1].upper()+x[1:] for x in s.split('_'))
def arr(a):return "["+",".join(str(x)for x in a)+"]"
def opt(x):return "None"if x is None else f"Some({x})"
def state(v,final=False):
 c=v["completed"];g=v["groups"]
 d=[c.get(k,0)for k in ["ptr_pairs","source_rows","raw_words","mirrors","diagonal_columns","perm_words","perm_verified","parent_verified"]]
 d += [v["unique_count"],v["unique_emit"],c.get("source_ptr_copied",0)+c.get("source_rows_copied",0)]
 d += [c.get(k,0)for k in ["l_rows_verified","incidence_counts_completed","incidence_writes_completed","incidence_pairs_verified","hash_header_bytes","hash_feed_bytes","hash_blocks"]]
 assert len(d)==18
 fields=[v["work"],v["polls"],v["fill_lower_bound"],v["counted_fill"],v["current_live_before_return" if final else "current_live"],v["peak"],g.get("alloc",0),c.get("reserve_requests",0),g.get("drop",0)]
 return "ExpectedState{main:"+arr(fields)+",data:"+arr(d)+",groups:"+arr([g.get(k,0)for k in groups])+"}"
def event(v):
 s=v["event"];kind=""
 if s=="Meter":kind="K::Meter(G::"+camel(v["next_group"])+")"
 elif s.startswith("Begin:"):kind="K::Begin"
 elif s.startswith("BeforeAlloc:"):
  name=s.split(":")[1];alloc={"lptr":"LPtr","lrows":"LRows","incptr":"IncidentPtr","incpairs":"IncidentPairs"}.get(name,camel(name));kind="K::BeforeAlloc(A::"+alloc+")"
 else:kind="K::"+s
 return "ExpectedCut{phase:P::"+v["phase"]+",kind:"+kind+",state:"+state(v)+"}"
def fixture(name,v):
 outcome=v["outcome"];res=v["result"]
 if outcome=="SUCCESS":
  result="Some(ExpectedResult{f:"+str(res["F"])+",u:"+str(res["U"])+",r:"+arr(res["phase_capacity"])+",retained:"+str(res["plan_bytes"])+",pattern:"+arr(bytes.fromhex(res["pattern_digest"]))+",plan:"+arr(bytes.fromhex(res["plan_digest"]))+",p:&"+arr(res.get("p",[]))+",q:&"+arr(res.get("q",[]))+",source_ptr:&"+arr(res.get("source_ptr",[]))+",source_rows:&"+arr(res.get("source_rows",[]))+",lptr:&"+arr(res.get("Lptr",[]))+",lrow:&"+arr(res.get("Lrow",[]))+",iptr:&"+arr(res.get("incptr",[]))+",pairs:&["+",".join(arr(x)for x in res.get("incpairs",[]))+"]})"
  error="None"
 else:
  result="None";reason=outcome["reason"];phase=outcome["phase"]
  error="Some(ExpectedError{reason:"+json.dumps(reason)+",phase:P::"+phase+",need:"+opt(outcome["need"])+",cap:"+opt(outcome["cap"])+",delta:"+opt(outcome["requested_delta"])+"})"
 return "ExpectedFixture{name:"+json.dumps(name)+",n:"+str(v["n"])+",m:"+str(v["M"])+",owner:"+str(v["S"])+",order_owner:"+str(v["Q"])+",caps:"+arr(v["caps"])+",final_state:"+state(v,True)+",result:"+result+",error:"+error+",cuts:&[\n"+",\n".join(event(c)for c in v["cuts"])+"\n]}"
data=json.loads(small.read_text());big=json.loads(large.read_text())
# Public canonical exact-capacity owner replaces the legal private spare-owner test case.
# Same graph/order/action tariff; independent model recomputes all capacity prefixes.
source=root/"nv-sparse-01a-resource-public-oracle.py"
assert hashlib.sha256(source.read_bytes()).hexdigest()=="ace51cee386a879929d17444dd93dc84ee3d2f687f47fd39fe227402e8ab786c"
spec=importlib.util.spec_from_file_location("resource_oracle",source)
oracle=importlib.util.module_from_spec(spec);spec.loader.exec_module(oracle)
old=data.pop("cycle-perm-spare-owner")
public=oracle.Oracle(oracle.graph_cols(4,[(0,1),(1,2),(2,3),(3,0)]),[2,0,3,1],8,0).run()
assert public["work"]==old["work"] and public["polls"]==old["polls"] and public["peak"]==old["peak"]-96
data["cycle-perm-provided-spare"]=public
# Keep full independent 240 success prefixes; cap/star fixtures need independent final prefix only.
for key,v in data.items():
 if v["outcome"]!="SUCCESS" or key.endswith("-exact"):v["cuts"]=[]
# Add exact-cap real large runs with identical expected events/counts; one-short large
# controls computed independently from the same prereg model. No E data or arithmetic.
for key in ["natural","provided-identity"]:
 v=big[key].copy();v["caps"]=[v["peak"],v["work"],v["peak"]+4096,v["result"]["F"]]
 big[key+"-exact"]=v
cols=[[i]for i in range(100000)]
v=big["natural"];b,w,p,f=v["peak"],v["work"],v["peak"]+4096,v["result"]["F"]
for name,cap in [("resident-1",[b-1,w,p,f]),("payload-1",[b,w,p-1,f]),("work-1",[b,w-1,p,f])]:
 x=oracle.Oracle(cols,caps=tuple(cap),cuts=False,clique_check=False).run();assert x["outcome"]!="SUCCESS";x["cuts"]=[]
 big["natural-"+name]=x

text="// Generated from frozen independent resource JSON; no product source used.\n"
text+="#[rustfmt::skip]\nconst PUBLIC_FIXTURES:&[ExpectedFixture]=&[\n"+",\n".join(fixture(k,v)for k,v in data.items())+"\n];\n"
text+="#[rustfmt::skip]\nconst LARGE_FIXTURES:&[ExpectedFixture]=&[\n"+",\n".join(fixture(k,v)for k,v in big.items())+"\n];\n"
out.write_text(text)
