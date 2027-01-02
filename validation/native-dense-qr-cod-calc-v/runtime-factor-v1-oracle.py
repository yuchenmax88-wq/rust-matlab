#!/usr/bin/env python3
"""Independent Numveris A04-01 finite-F64 ordinary suffix-pivot LU oracle.
No product import, NumPy, floating GEMM, or product output. Fraction exact
mathematics plus explicit IEEE binary64 round-to-nearest/even after EACH op.
Public and protected inputs are selected separately; do not disclose hidden.
Emit deterministic JSON on stdout. Python host floats used only to parse
exactly specified small fixture literals, never to evaluate reference ops."""
import argparse,hashlib,json,math,struct
from fractions import Fraction as Q
from dataclasses import dataclass
from functools import lru_cache
PZ=0;NZ=1<<63;SIGN=NZ;FRAC=(1<<52)-1;EXP=0x7ff0000000000000;INF=EXP;MAX=0x7fefffffffffffff;MIN=1
word_le=lambda w:struct.pack("<Q",w)
u64=lambda x:struct.pack("<Q",x)
hexword=lambda w:f"{w:016x}"
raww=lambda xs:b"".join(word_le(w)for w in xs)
hexd=lambda raw:hashlib.sha256(raw).hexdigest()
sha_blocks=lambda n:n//64+1+int(n%64>=56)
def finite(w):return w&EXP != EXP
def zero(w):return w&~SIGN==0
def absw(w):return w&~SIGN
def neg(w):return w^SIGN
def signed_zero(w):return w&SIGN
@lru_cache(maxsize=262144)
def value(w):
    assert finite(w),hexword(w)
    e=(w>>52)&0x7ff;m=w&FRAC
    if e==0:n=m;shift=-1074
    else:n=(1<<52)|m;shift=e-1023-52
    if w&SIGN:n=-n
    return Q(n<<shift,1)if shift>=0 else Q(n,1<<-shift)
def scaled(q,shift):return Q(q.numerator<<shift,q.denominator)if shift>=0 else Q(q.numerator,q.denominator<<-shift)
def nearest_int(q):
    i,r=divmod(q.numerator,q.denominator);z=2*r-q.denominator
    return i+int(z>0 or z==0 and i&1==1)
def rn(q,zero_sign=0):
    """Exact rational -> IEEE binary64 (normal/subnormal/ties/overflow)."""
    q=Q(q)
    if q==0:return zero_sign&SIGN
    sign=SIGN if q<0 else 0;q=abs(q)
    e=q.numerator.bit_length()-q.denominator.bit_length()
    if scaled(q,-e)<1:e-=1
    if e < -1022:
        m=nearest_int(scaled(q,1074))
        assert 0<=m<=(1<<52)
        return sign|m  # m=2^52 is the normal min encoding
    m=nearest_int(scaled(q,52-e))
    if m==(1<<53):m>>=1;e+=1
    if e>1023:return sign|INF
    assert (1<<52)<=m<(1<<53)
    return sign|((e+1023)<<52)|(m-(1<<52))
def num(x):
    if isinstance(x,str):
        # Exact raw literals in hexadecimal, or rational textual constants.
        if len(x)==16 and all(c in "0123456789abcdef"for c in x):return int(x,16)
        return rn(Q(x),SIGN if x.startswith("-") and Q(x)==0 else 0)
    if isinstance(x,float):return struct.unpack("<Q",struct.pack("<d",x))[0]
    return rn(Q(x))
ONE=num(1);NEGONE=num(-1)
def add(a,b):
    assert finite(a)and finite(b)
    if zero(a)and zero(b):return NZ if a==NZ and b==NZ else PZ
    if zero(a):return b
    if zero(b):return a
    return rn(value(a)+value(b))
def sub(a,b):return add(a,neg(b))
def mul(a,b):
    assert finite(a)and finite(b)
    if zero(a)or zero(b):return (a^b)&SIGN
    if absw(a)==ONE:return b^(a&SIGN)
    if absw(b)==ONE:return a^(b&SIGN)
    return rn(value(a)*value(b),(a^b)&SIGN)
def div(a,b):
    assert finite(a)and finite(b)and not zero(b)
    if zero(a):return (a^b)&SIGN
    if absw(b)==ONE:return a^(b&SIGN)
    return rn(value(a)/value(b),(a^b)&SIGN)
def selfcheck():
    assert rn(Q(1,1<<1075))==PZ and rn(-Q(1,1<<1075))==NZ and rn(Q(3,1<<1075))==2
    assert rn(value(MAX)+Q(1<<970))==INF and rn(value(MAX)+Q(1<<969))==MAX
    assert add(NZ,NZ)==NZ and add(NZ,PZ)==PZ and sub(NZ,NZ)==PZ
    assert add(ONE,NEGONE)==PZ and mul(NZ,NEGONE)==PZ and div(NZ,NEGONE)==PZ
    assert rn(Q(1)+Q(1,1<<53))==ONE and rn(Q(1)+Q(3,1<<53))==ONE+2
selfcheck()
@dataclass(frozen=True)
class Carrier:
    owner:str
    parent:tuple
    physical:tuple
    shape:tuple
    offset:int
    strides:tuple
    view:bool=False
    @staticmethod
    def owned(owner,rows):
        rows=tuple(tuple(num(x)for x in r)for r in rows)
        assert rows and rows[0] and all(len(r)==len(rows[0])for r in rows)
        m,p=len(rows),len(rows[0])
        raw=tuple(rows[i][j]for j in range(p)for i in range(m))
        return Carrier(owner,(m,p),raw,(m,p),0,(1,m),False)
    @staticmethod
    def raw_owned(owner,shape,words):
        m,p=shape;assert len(words)==m*p
        return Carrier(owner,tuple(shape),tuple(words),tuple(shape),0,(1,m),False)
    def slice(self,axis,start,length,step):
        k=axis-1;start-=1
        assert k in (0,1) and step and 0<=start<self.shape[k] and length>0 and 0<=start+(length-1)*step<self.shape[k]
        sh=list(self.shape);st=list(self.strides);sh[k]=length;st[k]*=step
        return Carrier(self.owner,self.parent,self.physical,tuple(sh),self.offset+start*self.strides[k],tuple(st),True)
    def at(self,i,j):
        p=self.offset+i*self.strides[0]+j*self.strides[1]
        assert 0<=i<self.shape[0]and 0<=j<self.shape[1]and 0<=p<len(self.physical)
        return self.physical[p]
    def visible(self):return tuple(self.at(i,j)for j in range(self.shape[1])for i in range(self.shape[0]))
    def rows(self):return [[self.at(i,j)for j in range(self.shape[1])]for i in range(self.shape[0])]
    def fact(self,compact=False):
        words=self.visible();assert len(set(self.offset+i*self.strides[0]+j*self.strides[1]for i in range(self.shape[0])for j in range(self.shape[1])))==math.prod(self.shape)
        r=dict(owner=self.owner,shape=list(self.shape),parent_shape=list(self.parent),full_backing_bytes=8*len(self.physical),offset_elements=self.offset,strides=list(self.strides),derived=self.view,
               physical_sha256=hexd(raww(self.physical)),visible_column_major_sha256=hexd(raww(words)))
        if not compact:r.update(physical=[hexword(w)for w in self.physical],visible=[hexword(w)for w in words])
        return r
class Refusal(Exception):
    def __init__(self,phase,op,reason,row=None,column=None,k=None,word=None):
        self.data=dict(status="refused",phase=phase,operation=op,reason=reason,row=row,column=column,pivot_step=k,raw_word=hexword(word)if word is not None else None)
def check(w,phase,op,row=None,column=None,k=None):
    if not finite(w):raise Refusal(phase,op,"nonfinite_arithmetic",row,column,k,w)
    return w
def normalize(w,s,phase,row,column):
    v=check(div(w,s),phase,"divide_scale",row,column)
    if not zero(w)and zero(v):raise Refusal(phase,"divide_scale","normalization_erasure",row,column,None,v)
    return v
def grow(v,eps,phase,row,column,k):
    result=mul(absw(v),eps)
    if not finite(result)or result>=ONE:raise Refusal(phase,"growth_product","growth_threshold",row,column,k,v)
def identity_source(n,A):
    return hashlib.sha256(b"NV-A04-A-F64-v1\0"+u64(n)+raww(A.visible())).digest()
def identity_factor(n,scale,src,piv,pack):
    return hexd(b"NV-A04-LU-PP-Ord-v1\0"+u64(n)+word_le(scale)+src+b"".join(u64(p)for p in piv)+raww(pack))
def factor(A,compact=False):
    n,m=A.shape;assert n==m and n>0
    cnt=dict(full_source_scan_words=0,source_visible_scale_words=0,normalization_attempts=0,normalized_coefficients=0,pivot_search_comparisons=0,pivots_completed=0,pivot_active_growth_checks=0,pivot_suffix_swaps=0,multiplier_divisions=0,coefficient_products=0,coefficient_subtractions=0,coefficient_growth_checks=0)
    trace=[];scale=None;eps=rn(Q(n,1<<48))
    try:
        for w in A.physical:
            cnt["full_source_scan_words"]+=1
            if not finite(w):raise Refusal("Entry","finite_owner_scan","nonfinite_input",word=w)
        scale=PZ
        for j in range(n):
            for i in range(n):
                w=A.at(i,j);cnt["source_visible_scale_words"]+=1
                scale=max(scale,absw(w))
        if zero(scale):raise Refusal("SourceColumn","scale","zero_matrix")
        F=[]
        for i in range(n):
            row=[]
            for j in range(n):
                cnt["normalization_attempts"]+=1
                row.append(normalize(A.at(i,j),scale,"PackRow",i,j))
                cnt["normalized_coefficients"]+=1
            F.append(row)
        piv=[]
        for k in range(n):
            p=k
            for i in range(k+1,n):
                cnt["pivot_search_comparisons"]+=1
                if absw(F[i][k])>absw(F[p][k]):p=i
            chosen=F[p][k]
            if absw(chosen)<=eps:raise Refusal("Pivot","pivot_abs_le_eps","pivot_threshold",p,k,k,chosen)
            if p!=k:
                for j in range(k,n):
                    F[k][j],F[p][j]=F[p][j],F[k][j];cnt["pivot_suffix_swaps"]+=1
            for j in range(k,n):
                cnt["pivot_active_growth_checks"]+=1;grow(F[k][j],eps,"Pivot",k,j,k)
            piv.append(p);cnt["pivots_completed"]+=1
            trace.append(dict(k=k,pivot=p,pivot_raw=hexword(F[k][k])))
            for i in range(k+1,n):
                cnt["multiplier_divisions"]+=1
                f=check(div(F[i][k],F[k][k]),"Eliminate","multiplier_divide",i,k,k);F[i][k]=f
                for j in range(k+1,n):
                    cnt["coefficient_products"]+=1
                    pword=check(mul(f,F[k][j]),"Eliminate","coefficient_product",i,j,k)
                    cnt["coefficient_subtractions"]+=1
                    v=check(sub(F[i][j],pword),"Eliminate","coefficient_subtract",i,j,k)
                    cnt["coefficient_growth_checks"]+=1;grow(v,eps,"Eliminate",i,j,k)
                    F[i][j]=v
    except Refusal as e:
        return {**e.data,"eps_raw":hexword(eps),"scale_raw":hexword(scale)if scale is not None else None,"counts_prefix":cnt,"pivot_prefix":trace},None
    pack=tuple(x for row in F for x in row);src=identity_source(n,A);pivot_bytes=b"".join(u64(p)for p in piv)
    r=dict(status="computed",n=n,scale_raw=hexword(scale),eps_raw=hexword(eps),source_raw_sha256=hexd(raww(A.visible())),source_digest=src.hex(),
           source_hash_bytes=len(b"NV-A04-A-F64-v1\0")+8+8*n*n,source_hash_blocks=sha_blocks(len(b"NV-A04-A-F64-v1\0")+8+8*n*n),
           factor_hash_bytes=len(b"NV-A04-LU-PP-Ord-v1\0")+8+8+32+8*n+8*n*n,factor_hash_blocks=sha_blocks(len(b"NV-A04-LU-PP-Ord-v1\0")+8+8+32+8*n+8*n*n),
           packed_row_major_sha256=hexd(raww(pack)),pivot_tape_sha256=hexd(pivot_bytes),factor_digest=identity_factor(n,scale,src,piv,pack),
           pivots=piv,pivot_trace=trace,counts=cnt,source_retained_full_bytes=8*len(A.physical),packed_bytes=8*n*n,pivot_bytes=8*n,factor_numeric_resident_bytes=8*(len(A.physical)+n*n+n))
    if not compact:r["packed_row_major"]=[hexword(x)for x in pack]
    else:r["packed_sample"]={str(i):hexword(pack[i])for i in sorted({0,n-1,n,n*n//2,n*n-1})}
    return r,(F,piv,scale,A)
def solve(Fcarrier,B,compact=False,known=None,all_forward=True):
    F,piv,scale,A=Fcarrier;n=len(F);m,p=B.shape;assert m==n and p>0
    counts=dict(full_rhs_scan_words=0,rhs_normalization_attempts=0,normalized_rhs_words=0,forward_pivots_completed=0,forward_row_swaps=0,forward_products=0,forward_subtractions=0,back_products=0,back_adds=0,back_numerator_subtractions=0,back_divisions=0,back_rows_completed=0)
    try:
        for w in B.physical:
            counts["full_rhs_scan_words"]+=1
            if not finite(w):raise Refusal("Entry","finite_owner_scan","nonfinite_input",word=w)
        C=[]
        # All columns normalized before any pivot replay.
        for j in range(p):
            col=[]
            for i in range(n):
                counts["rhs_normalization_attempts"]+=1
                col.append(normalize(B.at(i,j),scale,"NormalizeColumn",i,j));counts["normalized_rhs_words"]+=1
            C.append(col)
        def forward(j):
            c=C[j]
            for k,pi in enumerate(piv):
                if pi!=k:c[k],c[pi]=c[pi],c[k];counts["forward_row_swaps"]+=1
                for i in range(k+1,n):
                    counts["forward_products"]+=1
                    pw=check(mul(F[i][k],c[k]),"ForwardPivot","rhs_product",i,j,k)
                    counts["forward_subtractions"]+=1
                    c[i]=check(sub(c[i],pw),"ForwardPivot","rhs_subtract",i,j,k)
                counts["forward_pivots_completed"]+=1
        def back(j):
            c=C[j]
            for i in range(n-1,-1,-1):
                z=NZ
                for k in range(i+1,n):
                    counts["back_products"]+=1
                    term=check(mul(F[i][k],c[k]),"BackRow","back_product",i,j,k)
                    counts["back_adds"]+=1
                    z=check(add(z,term),"BackRow","back_sum",i,j,k)
                counts["back_numerator_subtractions"]+=1
                q=check(sub(c[i],z),"BackRow","back_numerator",i,j)
                counts["back_divisions"]+=1
                c[i]=check(div(q,F[i][i]),"BackRow","back_divide",i,j)
                counts["back_rows_completed"]+=1
        if all_forward:
            for j in range(p):forward(j)
            for j in range(p):back(j)
        else:
            for j in range(p):forward(j);back(j)
    except Refusal as e:return {**e.data,"counts_prefix":counts}
    x=tuple(w for col in C for w in col)
    same_owner=A.owner==B.owner
    if same_owner:assert A.physical==B.physical and A.parent==B.parent
    resident=8*(len(A.physical)+n*n+n+(0 if same_owner else len(B.physical))+n*p)
    r=dict(status="computed",shape=[n,p],x_column_major_sha256=hexd(raww(x)),counts=counts,rhs_owner_shared_with_retained_a=same_owner,rhs_full_bytes=8*len(B.physical),rhs_additional_resident_bytes=0 if same_owner else 8*len(B.physical),output_bytes=8*n*p,solve_numeric_resident_bytes=resident)
    r["exact_residual"]=residual(A,B,x,known,compact)
    if compact:r["x_sample"]={str(i):hexword(x[i])for i in sorted({0,n-1,n if p>1 else 0,n*p//2,n*p-1})}
    else:r["x_column_major"]=[hexword(w)for w in x]
    return r
def rational_solution(A,B):
    n=A.shape[0];p=B.shape[1]
    a=[[value(A.at(i,j))for j in range(n)]for i in range(n)]
    b=[[value(B.at(i,j))for j in range(p)]for i in range(n)]
    # Exact rational RREF: first nonzero pivot, not the product's normalized pivots.
    for k in range(n):
        i=next(i for i in range(k,n)if a[i][k]);a[i],a[k]=a[k],a[i];b[i],b[k]=b[k],b[i]
        f=a[k][k];a[k]=[x/f for x in a[k]];b[k]=[x/f for x in b[k]]
        for i in range(n):
            if i==k:continue
            f=a[i][k]
            if not f:continue
            a[i]=[x-f*y for x,y in zip(a[i],a[k])];b[i]=[x-f*y for x,y in zip(b[i],b[k])]
    return tuple(b[i][j]for j in range(p)for i in range(n))
def rat(v):return [str(v.numerator),str(v.denominator)]
def residual(A,B,x,known,compact):
    n,p=B.shape
    # Sparse exact arithmetic reference for speed; no rounded products.
    rows=[[(j,value(A.at(i,j)))for j in range(n)if not zero(A.at(i,j))]for i in range(n)]
    normA=max(sum(abs(v)for _,v in r)for r in rows)
    margin=min(abs(value(A.at(i,i)))-sum(abs(v)for j,v in rows[i]if j!=i)for i in range(n))
    xs=[value(w)for w in x];rs=tuple(sum(a*xs[j*n+k]for k,a in rows[i])-value(B.at(i,j))for j in range(p)for i in range(n))
    xr=tuple(value(w)for w in known)if known is not None else rational_solution(A,B)
    if known is not None:assert all(sum(a*xr[j*n+k]for k,a in rows[i])==value(B.at(i,j))for j in range(p)for i in range(n))
    fw=tuple(xs[i]-xr[i]for i in range(n*p));mx=max(map(abs,rs));mf=max(map(abs,fw))
    eta=[]
    for j in range(p):
        rr=max(abs(v)for v in rs[j*n:(j+1)*n])
        den=normA*max(abs(v)for v in xs[j*n:(j+1)*n])+max(abs(value(B.at(i,j)))for i in range(n))
        eta.append(Q(0)if den==0 and rr==0 else rr/den)
    out=dict(residual_inf=rat(mx),forward_error_inf=rat(mf),norm_a_inf=rat(normA),per_rhs_normwise_eta=[rat(v)for v in eta],strict_row_diagonal_margin=rat(margin))
    if margin>0:
        out.update(condition_inf_upper_bound=rat(normA/margin),residual_forward_absolute_bound=rat(mx/margin))
        assert mf<=mx/margin
    if not compact:out.update(exact_rational_solution=[rat(v)for v in xr],residual_column_major=[rat(v)for v in rs],forward_error_column_major=[rat(v)for v in fw])
    return out
def Bcols(owner,columns):
    cols=[tuple(num(w)for w in c)for c in columns];n=len(cols[0]);assert all(len(c)==n for c in cols)
    return Carrier.raw_owned(owner,(n,len(cols)),tuple(w for col in cols for w in col))
def job(label,A,bs,compact=False,known=None,all_forward=True):
    f,state=factor(A,compact)
    out=dict(label=label,A=A.fact(compact),factor=f,solves=[])
    if state is not None:
        for k,B in bs:
            x=solve(state,B,compact,known=known.get(k)if known else None,all_forward=all_forward)
            out["solves"].append(dict(label=k,B=B.fact(compact),expected=x))
        pack,piv,scale,retained=state
        assert retained is A and identity_factor(len(pack),scale,identity_source(len(pack),A),piv,tuple(x for r in pack for x in r))==f["factor_digest"] # immutable reference owner
    else:assert not bs,"refusal case must not request successful factor use"
    return out
def wilkinson(n,owner):
    return Carrier.owned(owner,[[1 if j==n-1 or i==j else -1 if i>j else 0 for j in range(n)]for i in range(n)])
def public_small():
    a=Carrier.owned("A-dyadic",[[0,2,1],[1,1,0],[2,0,4]])
    b1=Bcols("B1",[[-1,-1,14]]);b2=Bcols("B2",[[10,3,6]]);bpair=Bcols("B-pair",[[-1,-1,14],[10,3,6]])
    bc=a.slice(2,2,1,1)
    equal=Bcols("B-equal-distinct",[[2,1,0]])
    x=job("two-swap-reusable",a,[("first",b1),("second",b2),("pair",bpair),("source-as-rhs",a),("same-source-column",bc),("equal-distinct-owner",equal),("first-again",b1)])
    r=x["factor"];assert r["pivots"]==[2,2,2]
    assert r["packed_row_major"]==[hexword(num(v))for v in [0.5,0.,1.,0.5,0.5,0.25,0.,0.5,-0.625]]
    assert x["solves"][0]["expected"]["x_column_major"]==[hexword(num(v))for v in (1,-2,3)]
    assert x["solves"][1]["expected"]["x_column_major"]==[hexword(num(v))for v in (-1,4,2)]
    assert x["solves"][2]["expected"]["x_column_major"]==x["solves"][0]["expected"]["x_column_major"]+x["solves"][1]["expected"]["x_column_major"]
    assert x["solves"][4]["expected"]["x_column_major"]==x["solves"][5]["expected"]["x_column_major"]
    out=[x]
    a3=Carrier.owned("A-third",[[1,3],[2,1]])
    out.append(job("non-dyadic-scale3",a3,[("fraction-reference",Bcols("B-third",[[14,13],[-0.,1]]))]))
    out.append(job("n1-negative-scale-and-signed-zero",Carrier.owned("A-n1",[[-3]]),[("many-rhs",Bcols("B-n1",[[0.],[-0.],[6],[-6],[1]]))]))
    out.append(job("strict-first-tie-and-signed-zero",Carrier.owned("A-tie",[[1,-0.],[-1,1]]),[("signed-zeros",Bcols("B-zero",[[0.,-0.],[-0.,0.],[1,-1]]))]))
    # Full physical A has ignored huge sentinel rows; visible reverse slice equals A exactly.
    ap=Carrier.owned("A-larger-parent",[[2,0,4],[1,1,0],[0,2,1],[hexword(MAX),-17,hexword(MAX|SIGN)]])
    av=ap.slice(1,3,3,-1)
    assert av.visible()==a.visible()and av.parent==(4,3)
    bp=Carrier.owned("B-larger-parent",[[hexword(MAX),10,-1],[19,3,-1],[-17,6,14]])
    bv=bp.slice(2,3,2,-1);assert bv.visible()==bpair.visible()
    ac=av.slice(2,2,1,1)
    out.append(job("affine-physical-owners",av,[("reverse-multi-rhs",bv),("contiguous-column",bp.slice(2,3,1,1)),("same-a-parent-column",ac),("distinct-equal-column",equal)]))
    assert out[-1]["factor"]["factor_digest"]==r["factor_digest"]
    eps=num(Q(1,1<<47));lo=eps-1;hi=eps+1
    out.append(job("pivot-equal-threshold",Carrier.raw_owned("A-equal",(2,2),(ONE,PZ,PZ,eps)),[]))
    out.append(job("pivot-next-down",Carrier.raw_owned("A-down",(2,2),(ONE,PZ,PZ,lo)),[]))
    near=Carrier.raw_owned("A-up",(2,2),(ONE,PZ,PZ,hi))
    out.append(job("pivot-next-up",near,[("unit-tiny-rhs",Carrier.raw_owned("B-up",(2,1),(num(2),hi))),("back-div-overflow",Carrier.raw_owned("B-div-overflow",(2,1),(PZ,MAX)))]))
    assert out[-3]["factor"]["reason"]=="pivot_threshold" and out[-2]["factor"]["reason"]=="pivot_threshold"
    out.append(job("rank-deficiency-after-elimination",Carrier.owned("A-singular",[[1,1],[1,1]]),[]))
    out.append(job("zero-matrix",Carrier.owned("A-zero",[[0.,-0.],[-0.,0.]]),[]))
    out.append(job("coefficient-normalization-erasure",Carrier.raw_owned("A-erasure",(2,2),(MAX,PZ,MIN|SIGN,MAX)),[]))
    large=Carrier.raw_owned("A-huge",(1,1),(MAX,))
    out.append(job("rhs-normalization-erasure-second-column",large,[("normalize-all-before-replay",Carrier.raw_owned("B-erasure",(1,2),(MAX,MIN|SIGN))),("recover",Carrier.raw_owned("B-erasure-good",(1,1),(MAX,)))]))
    tiny=Carrier.raw_owned("A-minsub",(1,1),(MIN,))
    out.append(job("rhs-normalization-overflow-second-column",tiny,[("normalize-all-before-replay",Carrier.raw_owned("B-norm-overflow",(1,2),(MIN,MAX))),("recover",Carrier.raw_owned("B-norm-good",(1,1),(MIN,)))]))
    out.append(job("forward-subtraction-overflow",Carrier.owned("A-forward",[[1,0],[1,1]]),[("overflow",Carrier.raw_owned("B-forward",(2,1),(MAX,MAX|SIGN))),("recover",Bcols("B-forward-good",[[1,3]]))]))
    precedence_A=Carrier.raw_owned("A-precedence",(2,2),(ONE,ONE,PZ,hi))
    precedence_B=Carrier.raw_owned("B-precedence",(2,2),(PZ,MAX,MAX,MAX|SIGN))
    z=job("all-forward-before-any-backsolve",precedence_A,[("forward-second-before-back-first",precedence_B),("recover",Bcols("B-precedence-good",[[1,1]]))])
    e=z["solves"][0]["expected"];assert (e["phase"],e["column"],e["counts_prefix"]["back_rows_completed"])==("ForwardPivot",1,0)
    out.append(z)
    out.append(job("back-product-overflow",Carrier.owned("A-back-product",[[1,-1,1],[1,0,-1],[0,0,1]]),[("overflow",Carrier.raw_owned("B-product",(3,1),(PZ,PZ,MAX))),("recover",Bcols("B-product-good",[[1,-1,1]]))]))
    out.append(job("back-sum-overflow",Carrier.owned("A-back-sum",[[1,1,1],[0,1,0],[0,0,1]]),[("overflow",Carrier.raw_owned("B-sum",(3,1),(PZ,MAX,MAX))),("recover",Bcols("B-sum-good",[[3,1,1]]))]))
    out.append(job("back-numerator-overflow",Carrier.owned("A-back-sub",[[1,1],[0,1]]),[("overflow",Carrier.raw_owned("B-sub",(2,1),(MAX|SIGN,MAX))),("recover",Bcols("B-sub-good",[[2,1]]))]))
    # Nonzero normalized subnormal coefficients preserved; ordinary later
    # multiplication may round finite underflows to zero without rescue.
    out.append(job("later-gradual-underflow-permitted",Carrier.raw_owned("A-underflow",(2,2),(ONE,MIN,MIN,ONE)),[("tiny-term",Carrier.raw_owned("B-underflow",(2,1),(MIN,ONE)))]))
    g=job("wilkinson-growth45",wilkinson(45,"A-wilkinson"),[],compact=True)
    assert (g["factor"]["phase"],g["factor"]["pivot_step"],g["factor"]["row"],g["factor"]["column"],g["factor"]["raw_word"])==("Eliminate",42,43,44,hexword(num(1<<43)))
    out.append(g)
    return out
def seeded_scale(n,p,seed):
    """Deterministic dyadic strictly diagonally dominant band; dense factor.
    Exact known X; B rationally computed, then checked representable.
    No random module or product dependency."""
    s=seed
    def nxt():
        nonlocal s;s=(1664525*s+1013904223)&0xffffffff;return s
    a=[[Q(0)for _ in range(n)]for _ in range(n)]
    for i in range(n):
        a[i][i]=Q(8)if i==0 else Q(4+(nxt()%4))
        for delta in (-5,-1,1,3):
            j=i+delta
            if 0<=j<n:a[i][j]=Q((nxt()%7)-3,16)
        assert abs(a[i][i])>sum(abs(v)for j,v in enumerate(a[i])if j!=i)
    x=tuple(rn(Q((nxt()%17)-8,8))for _ in range(n*p))
    rows=[[(j,v)for j,v in enumerate(row)if v]for row in a]
    braw=[]
    for j in range(p):
        for i in range(n):
            q=sum(v*value(x[j*n+k])for k,v in rows[i]);w=rn(q);assert value(w)==q;braw.append(w)
    A=Carrier.raw_owned(f"scale-A-{n}",(n,n),tuple(rn(a[i][j])for j in range(n)for i in range(n)))
    B=Carrier.raw_owned(f"scale-B-{n}",(n,p),tuple(braw))
    out=job(f"seeded-dyadic-scale-{n}",A,[("known-exact-rhs",B)],compact=True,known={"known-exact-rhs":x})
    assert out["factor"]["status"]=="computed" and out["solves"][0]["expected"]["status"]=="computed"
    out["seed"]=seed;out["known_x_sha256"]=hexd(raww(x));return out

def emit(suite,cases):
    print(json.dumps(dict(schema="NV-A04-01-Fraction-RN-v1",suite=suite,packing="row-major-F",rhs_output="column-major-X",pivot_index="zero-based-step",sum_identity="8000000000000000",numeric_scope="ordinary finite F64; normalized suffix-only partial-pivot replay; not certified",cases=cases),indent=2))

if __name__=="__main__":
    pa=argparse.ArgumentParser();pa.add_argument("--suite",choices=["public","scale"],required=True);a=pa.parse_args()
    cases=public_small()if a.suite=="public"else [seeded_scale(n,p,seed)for n,p,seed in [(32,2,20261228),(128,8,126843),(256,16,6710881)]]
    emit(a.suite,cases)
