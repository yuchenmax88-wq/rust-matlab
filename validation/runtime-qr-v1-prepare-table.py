#!/usr/bin/env python3
"""Generate public synthetic-only CPQR reference table (no product outputs).
Usage: generate.py PUBLIC_PREREG quote-polls.py output.inc.rs
Use - for read-only hash audit. All scale carriers are compact deterministic recipes."""
import pathlib,json,hashlib,sys,struct,math,runpy
from fractions import Fraction as Q
D,PR=map(pathlib.Path,sys.argv[1:3]);target=sys.argv[3]
sha=lambda b:hashlib.sha256(b).hexdigest()
def read(path,h):
 b=path.read_bytes();assert sha(b)==h,path;return json.loads(b)
assert sha((D/"PRE_REG.md").read_bytes())=="3014595cb1515c35009a453b8bed1d3e76e583d010a08f8dd59e0f882469e280"
pub=read(D/"public-synthetic.json","cac9bfc1bf7df5719febbf1fd32770bf4e91e06c347ba1c2b758887029d18361")
scale=read(D/"public-scale.json","f00a53e520b70bf8aa0f1ce1db2d98e4b8174cc85e87afa420d5dc824c2c5aec")
assert sha(PR.read_bytes())=="2a831e8c380d1917c02883831ccc5004366ce2fcc5b765d142f78eaaab51c405"
q=runpy.run_path(PR);fquote=q["factor_quote"];squote=q["solve_quote"];fpolls=q["factor_poll_schedule"];spolls=q["solve_poll_schedule"]
def u64(w):return struct.pack("<Q",w)
def braw(xs):return b"".join(map(u64,xs))
def exact_dyadic_word(x):
 x=Q(x);v=float(x);assert Q(v)==x
 return struct.unpack("<Q",struct.pack("<d",v))[0]
def scale_inputs(c):
 m,n=c["A"]["shape"];p=c["solves"][0]["B"]["shape"][1]
 if "recipe"in c:
  assert (m,n,p)==(100000,1,1)
  return ([exact_dyadic_word(1)]*m,[exact_dyadic_word(Q(5,2))if i%2==0 else exact_dyadic_word(Q(3,2))for i in range(m)],[exact_dyadic_word(2)])
 seed=c["seed"];state=seed
 def nxt():
  nonlocal state;state=(1664525*state+1013904223)&0xffffffff;return state
 C=[]
 assert m%2==0 and n in (8,16,32) and m//2>=n
 for i in range(m//2):
  row=[Q(0)]*n
  if i<n:
   row[i]=Q(4+nxt()%4,1)
   for j in ((i+1)%n,(i+3)%n,(i+5)%n):
    if j!=i:row[j]=Q(nxt()%5-2,32*n)
  else:
   for d in (0,3,7):
    j=(i+d)%n;row[j]+=Q(nxt()%9-4,16)
  C.append(row)
 for i in range(n):assert abs(C[i][i])>sum(abs(v)for j,v in enumerate(C[i])if i!=j)
 X=[[Q(nxt()%17-8,8)for j in range(p)]for i in range(n)]
 A=[];B=[]
 for row in C:
  base=[sum(a*x[j]for a,x in zip(row,X))for j in range(p)]
  e=[Q(nxt()%17-8,8)for j in range(p)]
  A.extend((list(row),list(row)));B.extend(([a+v for a,v in zip(base,e)],[a-v for a,v in zip(base,e)]))
 return ([exact_dyadic_word(A[i][j])for j in range(n)for i in range(m)],[exact_dyadic_word(B[i][j])for j in range(p)for i in range(m)],[exact_dyadic_word(X[i][j])for j in range(p)for i in range(n)])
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
 z="None" if recipe is None else "Some("+rec("RecipeDef",m=str(recipe[0]),n=str(recipe[1]),p=str(recipe[2]),seed=str(recipe[3]),rhs=str(recipe[4]).lower(),rank1=str(recipe[5]).lower())+")"
 return rec("CarrierDef",owner=rs(a["owner"]),shape=dims(a["shape"]),parent=dims(a["parent_shape"]),offset=str(a["offset_elements"]),strides=dims(a["strides"]),view=str(bool(a["derived"])).lower(),raw=arr(str(v)+"u64"for v in raw)if recipe is None else"&[]",recipe=z,physical_sha=rs(a["physical_sha256"]),visible_sha=rs(a["visible_column_major_sha256"]),capacity=str(a["full_backing_bytes"]))
def qdef(q):
 return rec("QuoteDef",resident=str(q["resident_bytes"]),work=str(q["work"]),payload=str(q["payload_bytes"]),response=str(q["response_bytes"]),poll_max=str(q["poll_max"]),charges=kv(q["charges"]))
def failure_factor_polls(a,e):
 m,n=a["shape"];rA=a["full_backing_bytes"]//8;C=q["C"]
 if e["phase"]=="SourceColumn":return 3+C(rA)+n*C(m)
 pre=5+C(rA)+n*C(m)+C(n)
 if e["phase"]=="PackColumn":return pre+e["column"]*C(m)+C(e["row"]+1)
 assert e["phase"]=="Pivot",e
 pre+=n*C(m)
 for tr in e["pivot_trace_prefix"]:
  k=tr["k"];h=m-k
  pre+=sum(C(h)*(1+(not q["iszero"](v)))for v in tr["norms"])+1 # candidate chunks then PivotDecision
  if not tr["accepted"]:assert k==e["pivot_step"];return pre
  pre+=int(tr["selected_position"]!=k)*C(m)+1+C(h-1)
  if not q["iszero"](tr["tau"]):pre+=C(h-1)+2*(n-k-1)*C(h)
 raise AssertionError("bad failure pivot trace")
def visible_column(c,j):
 m,n=c["shape"];p=c["physical"];o=c["offset_elements"];s,t=c["strides"];return tuple(p[o+i*s+j*t]for i in range(m))
def prior_norms(c,s):
 e=s["expected"];b=s["B"];out=[]
 for j in range(e["staged_column_prefix"]):
  target=visible_column(b,j);found=[]
  for x in c["solves"]:
   if x is s:break
   e0=x["expected"]
   if e0["status"]!="computed":continue
   for k in range(x["B"]["shape"][1]):
    if visible_column(x["B"],k)==target:found.append(e0["residual_norm"][k])
  assert found and all(v==found[0]for v in found),(c["label"],s["label"],j)
  out.append(found[0])
 return out
def failure_solve_polls(c,s):
 a=c["A"];b=s["B"];f=c["factor"];e=s["expected"];m,n=a["shape"];rB=b["full_backing_bytes"]//8;C=q["C"];tau=f["tau"];zero=q["iszero"]
 prior=prior_norms(c,s)
 app=lambda k:1+(0 if zero(tau[k])else 2*C(m-k))
 norm=lambda z:C(m-n)*(1+(not zero(z)))+1
 back=sum(1+C(n-k-1)for k in range(n));per_common=C(m)+sum(app(k)for k in range(n))+back+2*C(n)
 count=3+C(rB)+sum(per_common+norm(v)for v in prior)
 phase=e["phase"];op=e["operation"];row=e["row"];pivot=e["pivot_step"]
 if phase=="NormalizeColumn":return count+C(row+1)
 count+=C(m)
 if phase=="ApplyReflector":
  k=pivot;count+=sum(app(t)for t in range(k))+1
  assert not zero(tau[k])
  if op in ("reflector_dot_product","reflector_dot_add"):return count+C(row-k+1)
  if op in ("reflector_gamma","reflector_head_subtract","reflector_tail_product","reflector_tail_subtract"):
   return count+C(m-k)+C(row-k+1)
  raise AssertionError(op)
 count+=sum(app(k)for k in range(n))
 if phase=="ResidualNorm":
  # Norm sqrt and max rescale are before ResidualFinalize; scale-back after.
  if op in ("norm_sqrt","norm_rescale"):return count+2*C(m-n)
  if op=="residual_rescale":return count+2*C(m-n)+1
  raise AssertionError(op)
 assert phase=="BackRow",e
 current_zero=e["count_prefix"].get("norm_zero_returns",0)-sum(zero(v)for v in prior)
 assert current_zero in (0,1)
 count+=C(m-n)*(2-current_zero)+1
 count+=sum(1+C(n-k-1)for k in range(n-1,row,-1))+1
 if op in ("back_product","back_add"):return count+C(pivot-row)
 assert op in ("back_numerator","back_divide")
 return count+C(n-row-1)
def diag(e,poll_count):
 return rec("OracleDiag",phase=rs(e["phase"]),op=rs(e["operation"]),reason=rs(e["reason"]),row=opt(e["row"]),column=opt(e["column"]),pivot=opt(e["pivot_step"]),raw=opt(hx(e["raw_word"])if e["raw_word"]else None),staged=opt(e.get("staged_column_prefix")),poll_actual=str(poll_count))
def coord(d):
 keys=["physical_word","row","col","pivot","rhs_col","term"];assert set(d)<=set(keys),d
 return rec("CoordsDef",**{k:opt(d.get(k))for k in keys})
def probe(y):return rec("ProbeDef",phase=rs(y["phase"]),coords=coord(y["coords"]))
def fexp(e,ca):
 if e["status"]!="computed":return rec("FExpected",success="None",failure="Some("+diag(e,failure_factor_polls(ca,e))+")",counts=kv(e["count_prefix"]))
 m,n=ca["shape"];rA=ca["full_backing_bytes"]//8
 sc=fpolls(m,n,rA,e["permutation"],e["tau"],[x["norms"]for x in e["pivot_trace"]]if "pivot_trace"in e else None)
 x=rec("FSuccess",scale=hx(e["scale"]),initial_max=hx(e["initial_max_norm"]),threshold=hx(e["rank_threshold"]),source_id=rs(e["source_digest"]),factor_id=rs(e["factor_digest"]),source_bytes=str(e["source_hash_bytes"]),source_blocks=str(e["source_hash_blocks"]),factor_bytes=str(e["factor_hash_bytes"]),factor_blocks=str(e["factor_hash_blocks"]),packed_sha=rs(e["packed_column_major_sha256"]),tau_sha=rs(e["tau_sha256"]),perm_sha=rs(e["permutation_sha256"]),packed=raw_words(e.get("packed_column_major",[])),packed_sample=sample(e,"packed_sample"),tau=raw_words(e["tau"]),perm=arr(map(str,e["permutation"])),poll_actual=str(len(sc)))
 return rec("FExpected",success="Some("+x+")",failure="None",counts=kv(e["counts"]))
def sexp(e,ca,cb,f,case,solve):
 if e["status"]!="computed":return rec("SExpected",success="None",failure="Some("+diag(e,failure_solve_polls(case,solve))+")",counts=kv(e["count_prefix"]))
 m,n=ca["shape"];p=cb["shape"][1];sc=spolls(m,n,p,cb["full_backing_bytes"]//8,f["tau"],e["residual_norm"])
 x=rec("SSuccess",shape=dims(e["shape"]),res_shape=dims(e["residual_norm_shape"]),x_sha=rs(e["x_sha256"]),res_sha=rs(e["residual_norm_sha256"]),x=raw_words(e.get("x_column_major",[])),x_sample=sample(e,"x_sample"),res=raw_words(e["residual_norm"]),poll_actual=str(len(sc)))
 return rec("SExpected",success="Some("+x+")",failure="None",counts=kv(e["counts"]))
cases=pub["cases"]+scale["cases"];assert len(cases)==25
table=[]
for i,c in enumerate(cases):
 a=c["A"];f=c["factor"];m,n=a["shape"];rA=a["full_backing_bytes"]//8;ra=rb=x=None;ar=br=None
 if "seed"in c or "recipe"in c:
  ra,rb,x=scale_inputs(c);assert sha(braw(x))==c["known_x_sha256"]
  p=c["solves"][0]["B"]["shape"][1];seed=c.get("seed",0);rank1="recipe"in c;ar=(m,n,p,seed,False,rank1);br=(m,n,p,seed,True,rank1)
 fq=fquote(m,n,rA);solves=[]
 for j,s in enumerate(c["solves"]):
  b=s["B"];e=s["expected"];ncols=b["shape"][1];rB=b["full_backing_bytes"]//8
  sq=squote(m,n,ncols,rA,rB,a["owner"]==b["owner"])
  solves.append(rec("SolveDef",label=rs(s["label"]),b=cdef(b,rb,br),quote=qdef(sq),expected=sexp(e,a,b,f,c,s)))
 table.append(rec("FactorCase",label=rs(c["label"]),a=cdef(a,ra,ar),quote=qdef(fq),expected=fexp(f,a),solves=arr(solves)))
base=pub["cases"][0];a=base["A"];f=base["factor"];m,n=a["shape"]
F=fpolls(m,n,a["full_backing_bytes"]//8,f["permutation"],f["tau"],[v["norms"]for v in f["pivot_trace"]])
def ps(i):
 s=base["solves"][i];return spolls(m,n,s["B"]["shape"][1],s["B"]["full_backing_bytes"]//8,f["tau"],s["expected"]["residual_norm"])
S1=ps(0);S2=ps(2);assert (len(F),len(S1),len(S2))==(53,29,49)
schema="""// Generated synthetic-only CPQR reference table. No external observed data.
#[derive(Clone,Copy,Debug)] struct RecipeDef{m:u64,n:u64,p:u64,seed:u32,rhs:bool,rank1:bool}
#[derive(Clone,Copy,Debug)] struct CarrierDef{owner:&'static str,shape:[u64;2],parent:[u64;2],offset:u64,strides:[i64;2],view:bool,raw:&'static[u64],recipe:Option<RecipeDef>,physical_sha:&'static str,visible_sha:&'static str,capacity:u64}
#[derive(Clone,Copy,Debug)] struct QuoteDef{resident:u64,work:u64,payload:u64,response:u64,poll_max:u64,charges:&'static[(&'static str,u64)]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct CoordsDef{physical_word:Option<u64>,row:Option<u64>,col:Option<u64>,pivot:Option<u64>,rhs_col:Option<u64>,term:Option<u64>}
#[derive(Clone,Copy,Debug)] struct OracleDiag{phase:&'static str,op:&'static str,reason:&'static str,row:Option<u64>,column:Option<u64>,pivot:Option<u64>,raw:Option<u64>,staged:Option<u64>,poll_actual:u64}
#[derive(Clone,Copy,Debug)] struct FSuccess{scale:u64,initial_max:u64,threshold:u64,source_id:&'static str,factor_id:&'static str,source_bytes:u64,source_blocks:u64,factor_bytes:u64,factor_blocks:u64,packed_sha:&'static str,tau_sha:&'static str,perm_sha:&'static str,packed:&'static[u64],packed_sample:&'static[(usize,u64)],tau:&'static[u64],perm:&'static[u64],poll_actual:u64}
#[derive(Clone,Copy,Debug)] struct SSuccess{shape:[u64;2],res_shape:[u64;2],x_sha:&'static str,res_sha:&'static str,x:&'static[u64],x_sample:&'static[(usize,u64)],res:&'static[u64],poll_actual:u64}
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
print(json.dumps(dict(table_bytes=len(tab),table_sha256=sha(tab),case_count=25,solve_count=39,compact_scale_cases=4,polls=[len(F),len(S1),len(S2)]),sort_keys=True))
