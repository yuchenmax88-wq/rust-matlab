#!/usr/bin/env python3
"""Generate public synthetic-only Cholesky reference table from frozen prereg.
Usage: generate.py PUBLIC_PREREG quote-polls.py table.inc.rs
Use - to audit hash without writing. Scale carriers are deterministic recipes."""
import pathlib,json,hashlib,sys,struct,math
P,PR=map(pathlib.Path,sys.argv[1:3]);target=sys.argv[3]
sha=lambda b:hashlib.sha256(b).hexdigest()
def read(path,h):
 b=path.read_bytes();assert sha(b)==h,path;return json.loads(b)
assert sha((P/"RESOURCE-PRE_REG.md").read_bytes())=="152576efc76bd49264d71ed5206b742c6da99601fd3a4affa030c5caf0993962"
pub=read(P/"public-synthetic.json","09c6f2c1876093f29d2bba9cdeeb22e3d882bad26cfb27a748c2ec979c16cc79")
scale=read(P/"public-scale.json","eccd756aa83611d4186a8e157b5ca865a41a2c8794abba5b07f5b833d6b4460d")
pr_bytes=PR.read_bytes();assert sha(pr_bytes)=="98a02ad2b75567c645b55e38615613f0610300982a4c7f0d34e7414b5721aa76"
q={"__name__":"quote"};exec(compile(pr_bytes,str(PR),"exec"),q)
fquote=q["factor_quote"];squote=q["solve_quote"];fpolls=q["factor_poll_schedule"];spolls=q["solve_poll_schedule"];failure_polls=q["failure_polls"]
C=P/"chol-rne.py";assert sha(C.read_bytes())=="92d2809e6b823051fc0c2c41feb80c4db8f2630318a8edb10985f187cae4f750"
o={"__name__":"independent_chol"};exec(compile(C.read_text(),str(C),"exec"),o);o["load_refs"](P/"public-cpqr-rne.py",P/"ieee-helper.py")
def u64(w):return struct.pack("<Q",w)
def braw(xs):return b"".join(map(u64,xs))
def scale_inputs(c):
 n,m=c["A"]["shape"];assert n==m;p=c["solves"][0]["B"]["shape"][1]
 if "recipe"in c:
  assert (n,p)==(1,100000);num=o["num"];PZ=o["PZ"];NZ=o["NZ"];v=[PZ,NZ,num(9),num(-9),num(18),num(-18),num(27),num(-27)];kw=[PZ,PZ,num(1),num(-1),num(2),num(-2),num(3),num(-3)]
  return [num(9)],[v[j%8]for j in range(p)],[kw[j%8]for j in range(p)]
 a,b,known,cert=o["tridiag_inputs"](n,p,c["seed"]);assert cert==c["exact_spd_truth"]
 return a.physical,b.physical,known
def verify(c,words):
 assert len(words)==math.prod(c["parent_shape"]) and 8*len(words)==c["full_backing_bytes"]
 m,n=c["shape"];s,t=c["strides"];o=c["offset_elements"]
 v=[words[o+i*s+j*t]for j in range(n)for i in range(m)]
 assert sha(braw(words))==c["physical_sha256"] and sha(braw(v))==c["visible_column_major_sha256"]
 if "physical"in c:assert [f"{x:016x}"for x in words]==c["physical"]
 if "visible"in c:assert [f"{x:016x}"for x in v]==c["visible"]
 return braw(words)
def rs(x):return json.dumps(x,ensure_ascii=True)
def arr(x):return "&["+",".join(x)+"]"
def raw_words(xs):return arr(["0x"+w+"u64"for w in xs])
def rec(ty,**fields):return ty+"{"+",".join(k+":"+v for k,v in fields.items())+"}"
def dims(x):return "["+",".join(map(str,x))+"]"
def opt(x):return "None"if x is None else"Some("+str(x)+")"
def hx(w):return "0x"+w+"u64"
def kv(x):return arr(["("+rs(k)+","+str(v)+")"for k,v in sorted(x.items())])
def sample(e,key):return arr(["("+k+","+hx(v)+")"for k,v in sorted(e.get(key,{}).items(),key=lambda kv:int(kv[0]))])
def cdef(a,raw=None,recipe=None):
 if raw is None:raw=[int(x,16)for x in a["physical"]]
 verify(a,raw)
 z="None"if recipe is None else"Some("+rec("RecipeDef",n=str(recipe[0]),p=str(recipe[1]),seed=str(recipe[2]),rhs=str(recipe[3]).lower(),scalar=str(recipe[4]).lower())+")"
 return rec("CarrierDef",owner=rs(a["owner"]),shape=dims(a["shape"]),parent=dims(a["parent_shape"]),offset=str(a["offset_elements"]),strides=dims(a["strides"]),view=str(bool(a["derived"])).lower(),raw=arr(str(v)+"u64"for v in raw)if recipe is None else"&[]",recipe=z,physical_sha=rs(a["physical_sha256"]),visible_sha=rs(a["visible_column_major_sha256"]),capacity=str(a["full_backing_bytes"]))
def qdef(q):
 return rec("QuoteDef",resident=str(q["resident_bytes"]),work=str(q["work"]),payload=str(q["payload_bytes"]),response=str(q["response_bytes"]),poll_max=str(q["poll_max"]),charges=kv(q["charges"]))
def diag(e,poll_count):
 return rec("OracleDiag",phase=rs(e["phase"]),op=rs(e["operation"]),reason=rs(e["reason"]),row=opt(e["row"]),column=opt(e["column"]),term=opt(e["term"]),physical=opt(e["physical_word"]),raw=opt(hx(e["raw_word"])if e["raw_word"]else None),mirror=opt(hx(e["mirror_raw_word"])if e["mirror_raw_word"]else None),scale=opt(hx(e["scale_so_far"])if e.get("scale_so_far")else None),threshold=opt(hx(e["threshold"])if e.get("threshold")else None),source_bytes=opt(e.get("source_hash_bytes_prefix")),staged=opt(e.get("staged_column_prefix")),poll_actual=str(poll_count))
def coord(d):
 keys=["physical_word","row","col","pivot","rhs_col","term"];assert set(d)<=set(keys),d
 return rec("CoordsDef",**{k:opt(d.get(k))for k in keys})
def probe(y):return rec("ProbeDef",phase=rs(y["phase"]),coords=coord(y["coords"]))
def fexp(e,ca):
 n=ca["shape"][0];r=ca["full_backing_bytes"]//8
 if e["status"]!="computed":return rec("FExpected",success="None",failure="Some("+diag(e,failure_polls(n,r,e,"F"))+")",counts=kv(e["counts_prefix"]))
 x=rec("FSuccess",scale=hx(e["scale"]),threshold=hx(e["threshold"]),source_id=rs(e["source_digest"]),factor_id=rs(e["factor_digest"]),source_bytes=str(e["source_hash_bytes"]),source_blocks=str(e["source_hash_blocks"]),factor_bytes=str(e["factor_hash_bytes"]),factor_blocks=str(e["factor_hash_blocks"]),packed_sha=rs(e["packed_lower_column_major_sha256"]),packed=raw_words(e.get("packed_lower_column_major",[])),packed_sample=sample(e,"packed_sample"),poll_actual=str(fquote(n,r)["poll_max"]))
 return rec("FExpected",success="Some("+x+")",failure="None",counts=kv(e["counts"]))
def sexp(e,ca,cb):
 n=ca["shape"][0];p=cb["shape"][1];r=cb["full_backing_bytes"]//8
 if e["status"]!="computed":return rec("SExpected",success="None",failure="Some("+diag(e,failure_polls(n,r,e,"S",p))+")",counts=kv(e["counts_prefix"]))
 x=rec("SSuccess",shape=dims(e["shape"]),x_sha=rs(e["x_sha256"]),x=raw_words(e.get("x_column_major",[])),x_sample=sample(e,"x_sample"),poll_actual=str(squote(n,p,ca["full_backing_bytes"]//8,r,ca["owner"]==cb["owner"])["poll_max"]))
 return rec("SExpected",success="Some("+x+")",failure="None",counts=kv(e["counts"]))
cases=pub["cases"]+scale["cases"];assert len(cases)==34
table=[]
for i,c in enumerate(cases):
 a=c["A"];f=c["factor"];n=a["shape"][0];rA=a["full_backing_bytes"]//8;ra=rb=x=None;ar=br=None
 if "seed"in c or "recipe"in c:
  ra,rb,x=scale_inputs(c);assert sha(braw(x))==c["known_x_sha256"]
  p=c["solves"][0]["B"]["shape"][1];seed=c.get("seed",0);scalar="recipe"in c;ar=(n,p,seed,False,scalar);br=(n,p,seed,True,scalar)
 fq=fquote(n,rA);solves=[]
 for j,s in enumerate(c["solves"]):
  b=s["B"];e=s["expected"];p=b["shape"][1];rB=b["full_backing_bytes"]//8
  sq=squote(n,p,rA,rB,a["owner"]==b["owner"])
  solves.append(rec("SolveDef",label=rs(s["label"]),b=cdef(b,rb,br),quote=qdef(sq),expected=sexp(e,a,b)))
 table.append(rec("FactorCase",label=rs(c["label"]),a=cdef(a,ra,ar),quote=qdef(fq),expected=fexp(f,a),solves=arr(solves)))
base=pub["cases"][0];a=base["A"];n=a["shape"][0]
F=list(fpolls(n,a["full_backing_bytes"]//8))
def ps(i):
 b=base["solves"][i]["B"];return list(spolls(n,b["shape"][1],b["full_backing_bytes"]//8))
S1=ps(0);S2=ps(2);assert (len(F),len(S1),len(S2))==(27,18,29)
schema="""// Generated public synthetic-only Cholesky reference table. No actual product data.
#[derive(Clone,Copy,Debug)] struct RecipeDef{n:u64,p:u64,seed:u32,rhs:bool,scalar:bool}
#[derive(Clone,Copy,Debug)] struct CarrierDef{owner:&'static str,shape:[u64;2],parent:[u64;2],offset:u64,strides:[i64;2],view:bool,raw:&'static[u64],recipe:Option<RecipeDef>,physical_sha:&'static str,visible_sha:&'static str,capacity:u64}
#[derive(Clone,Copy,Debug)] struct QuoteDef{resident:u64,work:u64,payload:u64,response:u64,poll_max:u64,charges:&'static[(&'static str,u64)]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct CoordsDef{physical_word:Option<u64>,row:Option<u64>,col:Option<u64>,pivot:Option<u64>,rhs_col:Option<u64>,term:Option<u64>}
#[derive(Clone,Copy,Debug)] struct OracleDiag{phase:&'static str,op:&'static str,reason:&'static str,row:Option<u64>,column:Option<u64>,term:Option<u64>,physical:Option<u64>,raw:Option<u64>,mirror:Option<u64>,scale:Option<u64>,threshold:Option<u64>,source_bytes:Option<u64>,staged:Option<u64>,poll_actual:u64}
#[derive(Clone,Copy,Debug)] struct FSuccess{scale:u64,threshold:u64,source_id:&'static str,factor_id:&'static str,source_bytes:u64,source_blocks:u64,factor_bytes:u64,factor_blocks:u64,packed_sha:&'static str,packed:&'static[u64],packed_sample:&'static[(usize,u64)],poll_actual:u64}
#[derive(Clone,Copy,Debug)] struct SSuccess{shape:[u64;2],x_sha:&'static str,x:&'static[u64],x_sample:&'static[(usize,u64)],poll_actual:u64}
#[derive(Clone,Copy,Debug)] struct FExpected{success:Option<FSuccess>,failure:Option<OracleDiag>,counts:&'static[(&'static str,u64)]}
#[derive(Clone,Copy,Debug)] struct SExpected{success:Option<SSuccess>,failure:Option<OracleDiag>,counts:&'static[(&'static str,u64)]}
#[derive(Clone,Copy,Debug)] struct SolveDef{label:&'static str,b:CarrierDef,quote:QuoteDef,expected:SExpected}
#[derive(Clone,Copy,Debug)] struct FactorCase{label:&'static str,a:CarrierDef,quote:QuoteDef,expected:FExpected,solves:&'static[SolveDef]}
#[derive(Clone,Copy,Debug)]struct ProbeDef{phase:&'static str,coords:CoordsDef}
"""
raw_table=schema+"static CASES:&[FactorCase]="+arr(table)+";\n"
for name,polls in (("F_POLLS",F),("S1_POLLS",S1),("S2_POLLS",S2)):raw_table+="static "+name+":&[ProbeDef]="+arr(map(probe,polls))+";\n"
tab=raw_table.encode()
if target!="-":
 O=pathlib.Path(target).resolve();assert not O.exists(),O;O.write_bytes(tab)
print(json.dumps(dict(table_bytes=len(tab),table_sha256=sha(tab),case_count=34,solve_count=46,compact_scale_cases=5,polls=[len(F),len(S1),len(S2)]),sort_keys=True))
