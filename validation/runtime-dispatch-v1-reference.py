#!/usr/bin/env python3
"""A04-03b public independent ordinary numerical reference.
Regenerates the already published LU, QR and Cholesky synthetic inputs
from SHA-pinned prior oracles. No Rust product invocation, third-party data,
or network. Usage: python3 -I -B runtime-dispatch-v1-reference.py --suite public|mirror"""
import sys,pathlib,json,hashlib,argparse,subprocess
from fractions import Fraction as F
P=pathlib.Path(__file__).resolve().parent
LU=P/"runtime-factor-v1-oracle.py";QR=P/"runtime-qr-v1-oracle.py";CH=P/"runtime-chol-v1-oracle.py"
sha=lambda b:hashlib.sha256(b).hexdigest()
def regenerate(args,hash):
 runner="import runpy,sys;sys.stdout.reconfigure(encoding=\'utf-8\',newline=\'\\n\');sys.argv=sys.argv[1:];runpy.run_path(sys.argv[0],run_name=\'__main__\')"
 p=subprocess.run([sys.executable,"-I","-B","-c",runner,*map(str,args)],capture_output=True,check=True,timeout=60)
 assert not p.stderr and sha(p.stdout)==hash,(args,sha(p.stdout));return json.loads(p.stdout)
def script(path,hash,name):
 b=path.read_bytes();assert sha(b)==hash
 d={"__name__":name};exec(compile(b,str(path),"exec"),d);return d
L=script(LU,"650158329ffe81621de62c17edf237ca9deb66b3e109086e14d58095e8b0cf8a","lu_ref")
Q=script(QR,"a0efe2cf49057de1037a43e17dcae83477c5367af2589dba45642831ad4091dc","qr_ref");Q["load_ieee"](LU);Q["sqrt_selfcheck"]()
C=script(CH,"92d2809e6b823051fc0c2c41feb80c4db8f2630318a8edb10985f187cae4f750","chol_ref");C["load_refs"](QR,LU)
Carrier=C["Carrier"];PZ=C["PZ"];NZ=C["NZ"];num=C["num"];raww=C["raww"]
def from_fact(f):
 a=Carrier(f["owner"],tuple(f["parent_shape"]),tuple(int(x,16)for x in f["physical"]),tuple(f["shape"]),f["offset_elements"],tuple(f["strides"]),f["derived"])
 assert a.fact()==f
 return a
def oldcase(record,label,solves):
 c=next(x for x in record["cases"]if x["label"]==label)
 return from_fact(c["A"]),[(name,from_fact(next(s["B"]for s in c["solves"]if s["label"]==name)))for name in solves]
def job(label,A,bs):
 out=dict(label=label,A=A.fact(),B=[dict(label=k,carrier=b.fact())for k,b in bs],routes={})
 m,n=A.shape
 for route,r in [("lu",L),("qr",Q),("chol",C)]:
  if (route=="qr"and m<n)or(route!="qr"and m!=n):
   out["routes"][route]=dict(factor={"status":"admission_refused","code":("R_A04_SHAPE"if route=="lu"else"R_A04_"+route.upper()+"_SHAPE")},solves=[]);continue
  fe,state=r["factor"](A,False);result=dict(factor=fe,solves=[])
  if state is not None:
   truth=None
   if route=="chol":
    truth,ldl=C["exact_ldl"](A);assert truth["spd"];result["factor_math"]=C["factor_math"](state)
   elif route=="qr":result["factor_math"]=Q["factor_math"](state,False)
   for bname,B in bs:
    if B.shape[0]!=m:
     se={"status":"admission_refused","code":("R_A04_SHAPE"if route=="lu"else"R_A04_"+route.upper()+"_SHAPE")}
    elif route=="chol":se=C["solve"](state,B,ldl,False,None)
    else:se=r["solve"](state,B,False,None)
    result["solves"].append(dict(label=bname,expected=se))
  out["routes"][route]=result
 return out
def public():
 cl=regenerate([CH,QR,LU],"09c6f2c1876093f29d2bba9cdeeb22e3d882bad26cfb27a748c2ec979c16cc79")
 lu=regenerate([LU,"--suite","public"],LU_SHA);qr=regenerate([QR,LU],"cac9bfc1bf7df5719febbf1fd32770bf4e91e06c347ba1c2b758887029d18361")
 A,bs=oldcase(cl,"exact-spd-reusable-3x3",["first","paired","same-source-as-rhs","same-owner-column","equal-distinct-column","first-again"])
 bs.append(("wrong-rows",Carrier.owned("D-wrong",[[1],[2]])))
 out=[job("common-spd",A,bs)]
 A,bs=oldcase(cl,"reverse-affine-full-owners",["pair","same-owner-column","same-value-distinct"]);out.append(job("common-reverse-affine",A,bs))
 A,bs=oldcase(qr,"two-full-column-swaps-nonzero-ls",["first","paired"]);out.append(job("tall-ls",A,bs))
 A=Carrier.owned("D-indefinite",[[1,2],[2,1]]);B=Carrier.owned("D-indefinite-rhs",[[5,1],[4,-1]]);out.append(job("indefinite-not-auto",A,[("pair",B)]))
 A=Carrier.owned("D-singular",[[1,1],[1,1]]);out.append(job("singular-no-fallback",A,[]))
 A,bs=oldcase(lu,"two-swap-reusable",["first","pair"]);out.append(job("nonsymmetric-two-swap",A,bs))
 A,bs=oldcase(cl,"signed-zero-mirror-True",["signed-rhs"]);out.append(job("signed-zero-mirror",A,bs))
 A,bs=oldcase(cl,"rhs-normalize-overflow",["good","second-overflow","recover"]);out.append(job("late-normalize-recovery",A,bs))
 assert all(out[0]["routes"][r]["factor"]["status"]=="computed"for r in out[0]["routes"])
 assert [out[i]["routes"]["chol"]["factor"]["status"]for i in (3,4,5)]==["refused"]*3
 assert out[2]["routes"]["lu"]["factor"]["status"]=="admission_refused"and out[2]["routes"]["qr"]["factor"]["status"]=="computed"
 assert all(v["factor"]["status"]=="refused"for v in out[4]["routes"].values())
 return out
LU_SHA="2213d12af9e481d67c4403d6f3ad9872cbc0bbeb17c72145d14f794ea141a2cf"
def report(cases):
 return dict(schema="dispatcher-numerical-reference-v1",cases=cases)
def mirror():
 cl=regenerate([CH,QR,LU],"09c6f2c1876093f29d2bba9cdeeb22e3d882bad26cfb27a748c2ec979c16cc79")
 A,_=oldcase(cl,"asymmetry-erased-by-normalization",[])
 B=Carrier.owned("D-mirror-rhs",[[1,2],[-2,1]])
 c=job("exact-mirror-mismatch",A,[("pair",B)])
 e=c["routes"]["chol"]["factor"];assert e["reason"]=="source_asymmetric"and e["mirror_raw_word"]and e["scale_so_far"]and e["threshold"]
 for k in ("lu","qr"):assert c["routes"][k]["factor"]["status"]=="computed"and c["routes"][k]["solves"][0]["expected"]["status"]=="computed"
 return [c]
if __name__=="__main__":
 p=argparse.ArgumentParser();p.add_argument("--suite",choices=["public","mirror"],required=True);a=p.parse_args()
 text=json.dumps(report(public()if a.suite=="public"else mirror()),sort_keys=True,separators=(",",":"))+"\n"
 expected={"public":"625ec60a0be8b95a96be76a72967180b955c9d22f4e9db11e8759e6f87cbe74b","mirror":"f1bdae07f2868220f1ace26baa2c11e2721a37b7c1c3cfcaedd6bfa1f2726453"}[a.suite]
 assert sha(text.encode())==expected
 sys.stdout.buffer.write(text.encode("utf-8"))
