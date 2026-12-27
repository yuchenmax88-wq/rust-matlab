#!/usr/bin/env python3
"""Independent scalar Fraction rounded-to-binary64 oracle. No Numveris imports."""
import struct, math, hashlib, json
from fractions import Fraction
from pathlib import Path

def bits(x): return struct.unpack("<Q", struct.pack("<d", x))[0]
def words(xs): return [f"{bits(x):016x}" for x in xs]
def raw_sha(xs): return hashlib.sha256(b"".join(struct.pack("<d",x) for x in xs)).hexdigest()
def u64sha(xs): return hashlib.sha256(b"".join(struct.pack("<Q",x) for x in xs)).hexdigest()
def rounded(x):
    try: y=float(x)
    except OverflowError: raise ArithmeticError("SPMV_OVERFLOW")
    if not math.isfinite(y): raise ArithmeticError("SPMV_OVERFLOW")
    return y
def mul(a,b): return rounded(Fraction.from_float(float(a))*Fraction.from_float(float(b)))
def add(a,b): return rounded(Fraction.from_float(float(a))+Fraction.from_float(float(b)))
def csc(m,c,ptr,row,values,cap=None):
    v=[float(x) for x in values]
    assert len(ptr)==c+1 and ptr[0]==0 and ptr[-1]==len(row)==len(v)
    for i in range(c):
        rr=row[ptr[i]:ptr[i+1]]
        assert 0<=ptr[i]<=ptr[i+1]<=len(row) and all(0<=x<m for x in rr)
        assert all(a<b for a,b in zip(rr,rr[1:]))
    assert all(math.isfinite(x) and x!=0 for x in v)
    logical=8*(c+1)+16*len(v)
    cap=logical if cap is None else cap
    assert cap>=logical
    return dict(m=m,c=c,ptr=ptr,row=row,v=v,cap=cap)
def csc_record(a):
    return dict(kind="CSC",shape=[a["m"],a["c"]],nnz=len(a["row"]),backing=a["cap"],
                ptr=a["ptr"],row=a["row"],f64le_words=words(a["v"]),
                ptr_sha=u64sha(a["ptr"]),row_sha=u64sha(a["row"]),values_sha=raw_sha(a["v"]))
def dense_record(shape,v):
    return dict(kind="Dense",shape=shape,backing=8*len(v),f64le_words=words(v),values_sha=raw_sha(v))
def spmv(a,x):
    assert len(x)==a["c"]
    y=[0.0]*a["m"]
    terms=0
    for j in range(a["c"]):
        for i in range(a["ptr"][j],a["ptr"][j+1]):
            y[a["row"][i]]=add(y[a["row"][i]],mul(a["v"][i],x[j]))
            terms+=1
    return y,terms
def sense(h,y):
    out=0.
    for a,b in zip(h,y): out=add(out,mul(a,b))
    return 0.0 if out==0 else out

def case(label,a,b,h,x,y0,z,n,l=6,same_ab=False):
    m,c=a["m"],a["c"]
    assert (m,c)==(b["m"],b["c"]) and n<=l
    h=list(map(float,h));x=list(map(float,x));y0=list(map(float,y0));z=float(z)
    f=a["cap"]+b["cap"]+8*(2*m+c+2) - (b["cap"] if same_ab else 0)
    roots=6 if same_ab else 7
    y=y0[:];p=z;m_name="B";terms=0;paths=[]
    for i in range(n):
        p=sense(h,y)
        m_name="A" if p<z else "B"
        paths.append(m_name)
        y,t=spmv(a if m_name=="A" else b,x)
        terms+=t
    rec={
      "A":csc_record(a),"B":csc_record(b),
      "H":dense_record([1,m],h),"X":dense_record([c,1],x),"Y":dense_record([m,1],y),
      "Z":dense_record([1,1],[z]),"N":dense_record([1,1],[float(n)]),
      "M":csc_record(a if m_name=="A" else b),
      "P":dense_record([1,1],[p]),"SavedY":dense_record([m,1],y0),"Out":dense_record([m,1],y)
    }
    owner={k:k for k in "A B H X Z N".split()}
    owner["B"]="A" if same_ab else "B"
    owner["M"]=owner[m_name];owner["SavedY"]="Y_ingress"
    owner["Y"]="Y_generated" if n else "Y_ingress"; owner["Out"]=owner["Y"]
    owner["P"]="P_generated" if n else "Z"
    cuts=5+8*n; refs=66+111*n
    return dict(label=label,N=n,MAX=l,ingress_roots=roots,bindings=rec,owner_classes=owner,paths=paths,
       actual_native_terms=terms,ingress=f,backing_quote=f+8*(m+1)*l,
       peak=f+(8*(2*m+1) if n>=2 else 8*(m+1) if n else 0),
       final=f+(8*(m+1) if n else 0),generated_dense_buffers=2*n,generated_dense_capacity=8*(m+1)*n,
       gemm_calls=n,gemm_borrowed_bytes=16*m*n,gemm_output_bytes=8*n,gemm_work=(4*m+1)*n,
       gemm_coefficient_sum=4*m*n,native_calls=n,native_output_bytes=8*m*n,
       native_borrowed_dense_bytes=8*c*n,native_adopted_buffers=n,
       numeric_visits=2+3*n,visits=4+8*n,kernels=2*n,instructions_visited=17+24*n,bindings_visited=4+3*n,
       edge_pairs=31+65*n,edges=3+8*n,census_cuts=cuts,census_candidates=refs,census_references=refs+roots*cuts,
       probes=43+62*n,transitions=10+19*n,calls_started=n,calls_completed=n,predicates=n,latches=n,heads=n+1,depth=int(n>0))

def public_cases():
    a=csc(3,2,[0,2,3],[0,2,1],[.5,1,-.5])
    b=csc(3,2,[0,2,4],[0,1,1,2],[-1,.25,.5,-.5])
    e=csc(3,2,[0,0,0],[],[])
    h,x,y,z=[1,0,0],[2,-4],[-1,0,0],0
    cases=[case(f"base-{n}",a,b,h,x,y,z,n) for n in (0,1,2,5,6)]
    cases += [case("empty-A",e,b,h,x,y,z,3),
              case("same-owner-AB",a,a,h,x,y,z,3,same_ab=True),
              case("equal-content-distinct-AB",a,a,h,x,y,z,3),
              case("legacy-reserve-A-N1",{**a,"cap":88},b,h,x,y,z,1),
              case("legacy-reserve-A-N2",{**a,"cap":88},b,h,x,y,z,2)]
    return cases
if __name__=="__main__":
    print(json.dumps(public_cases(),indent=2,sort_keys=True))
