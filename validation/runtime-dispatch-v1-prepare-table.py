#!/usr/bin/env python3
"""A04-03b PUBLIC compact synthetic reference table.
Usage: prepare-table.py OUTPUT PUBLIC_JSON MIRROR_JSON
Use - for hash audit without writing."""
import sys,pathlib,json,hashlib
sha=lambda x:hashlib.sha256(x).hexdigest()
allowed={"625ec60a0be8b95a96be76a72967180b955c9d22f4e9db11e8759e6f87cbe74b","f1bdae07f2868220f1ace26baa2c11e2721a37b7c1c3cfcaedd6bfa1f2726453"}
assert len(sys.argv)==4;target=sys.argv[1];cases=[]
for p in sys.argv[2:]:
 b=pathlib.Path(p).read_bytes();assert sha(b)in allowed;p=json.loads(b);assert p["schema"]=="dispatcher-numerical-reference-v1";cases.extend(p["cases"])
def q(x):return json.dumps(x)
def arr(xs):return "&["+",".join(xs)+"]"
def dim(a):return "["+",".join(map(str,a))+"]"
def raw(ws):return arr("0x"+w+"u64"for w in ws)
def hx(w):return "0x"+w+"u64"
def rec(t,**f):return t+"{"+",".join(k+":"+v for k,v in f.items())+"}"
def carrier(a):
 return rec("CarrierDef",owner=q(a["owner"]),shape=dim(a["shape"]),parent=dim(a["parent_shape"]),offset=str(a["offset_elements"]),strides=dim(a["strides"]),view=str(a["derived"]).lower(),raw=raw(a["physical"]),visible=raw(a["visible"]),capacity=str(a["full_backing_bytes"]))
def code(route,e):
 if e["status"]=="admission_refused":return e["code"]
 if e["status"]=="computed":return ""
 r=e["reason"]
 pre="R_A04_"if route=="lu"else"R_A04_"+route.upper()+"_"
 kinds={"pivot_threshold":"NEAR_PIVOT","rank_threshold":"RANK_DEFICIENT","nonpositive_schur_diagonal":"NOT_SPD","source_nonpositive_diagonal":"DIAGONAL_NONPOSITIVE","source_asymmetric":"NOT_SYMMETRIC","pivot_guard":"NEAR_PIVOT"}
 if r in kinds:return pre+kinds[r]
 if r in ("nonfinite_arithmetic","normalization_erasure"):
  if e["phase"]in ("NormalizeColumn","NormalizeChunk"):return pre+("B_NORMALIZATION_ERASURE"if r=="normalization_erasure"else"B_NORMALIZATION_NONFINITE")
  if e["phase"]in ("PackLowerChunk","PackColumn","PackRow"):return pre+("A_NORMALIZATION_ERASURE"if r=="normalization_erasure"else"A_NORMALIZATION_NONFINITE")
 raise AssertionError((route,e))
def status(e):return str({"computed":0,"refused":1,"admission_refused":2}[e["status"]])
def fexp(route,e):
 computed=e["status"]=="computed"
 return rec("FExpected",status=status(e),code=q(code(route,e)),source=q(e["source_digest"]if computed else""),factor=q(e["factor_digest"]if computed else""),scale=hx(e["scale_raw"]if route=="lu"else e["scale"])if computed else"0",threshold=hx(e["eps_raw"]if route=="lu"else e["rank_threshold"]if route=="qr"else e["threshold"])if computed else"0",initial=hx(e["initial_max_norm"])if computed and route=="qr"else"0")
def sexp(route,e,label,i):
 computed=e["status"]=="computed";x=e["x_column_major"]if computed else []
 res=e["residual_norm"]if computed and route=="qr"else[]
 return rec("SExpected",label=q(label),index=str(i),status=status(e),code=q(code(route,e)),x=raw(x),res=raw(res))
def case(c):
 A=carrier(c["A"]);bs=c["B"];bnames=[x["label"]for x in bs];r=[]
 for route in ("lu","qr","chol"):
  d=c["routes"][route];f=fexp(route,d["factor"])
  solves=[sexp(route,s["expected"],s["label"],bnames.index(s["label"]))for s in d["solves"]]
  r.append(rec("RouteDef",name=q(route),factor=f,solves=arr(solves)))
 return rec("CaseDef",label=q(c["label"]),a=A,b=arr(carrier(t["carrier"])for t in bs),routes=arr(r))
schema="""// Generated from frozen independent synthetic dispatcher numeric references.
#[derive(Clone,Copy,Debug)] struct CarrierDef{owner:&'static str,shape:[u64;2],parent:[u64;2],offset:u64,strides:[i64;2],view:bool,raw:&'static[u64],visible:&'static[u64],capacity:u64}
#[derive(Clone,Copy,Debug)] struct FExpected{status:u8,code:&'static str,source:&'static str,factor:&'static str,scale:u64,threshold:u64,initial:u64}
#[derive(Clone,Copy,Debug)] struct SExpected{label:&'static str,index:usize,status:u8,code:&'static str,x:&'static[u64],res:&'static[u64]}
#[derive(Clone,Copy,Debug)] struct RouteDef{name:&'static str,factor:FExpected,solves:&'static[SExpected]}
#[derive(Clone,Copy,Debug)] struct CaseDef{label:&'static str,a:CarrierDef,b:&'static[CarrierDef],routes:&'static[RouteDef]}
"""
out=(schema+"static CASES:&[CaseDef]="+arr(case(c)for c in cases)+";\n").encode()
assert len(set(c["label"]for c in cases))==len(cases)==9
assert sha(out)=="9a1e201db11bd308ef0dd412db3fbbf53f37ddcdbca5b989db4c7890884cf5ea"
if target!="-":
 p=pathlib.Path(target);assert not p.exists();p.write_bytes(out)
print(json.dumps(dict(table_bytes=len(out),table_sha256=sha(out),cases=len(cases),factors=sum(len(c["routes"])for c in cases),solves=sum(len(r["solves"])for c in cases for r in c["routes"].values())),sort_keys=True))
