#!/usr/bin/env python3
"""Independent CPQR numeric oracle; no product import or results.
Uses prior independent exact binary64 Fraction helper (verified immutable SHA).
Operation order per root selected ordinary CPQR; quotes/diagnostic names separate.
Public synthetic only. Protected/NIST cases selected by separate private generator."""
import argparse,hashlib,json,math,struct,runpy
from fractions import Fraction as Q
from pathlib import Path
from functools import lru_cache
def load_ieee(path):
    path=Path(path)
    assert hashlib.sha256(path.read_bytes()).hexdigest()=="650158329ffe81621de62c17edf237ca9deb66b3e109086e14d58095e8b0cf8a"
    ref=runpy.run_path(path)
    for name in ("PZ","NZ","SIGN","FRAC","EXP","INF","MAX","MIN","word_le","u64","hexword","raww","hexd","finite","zero","absw","neg","value","scaled","nearest_int","rn","num","ONE","NEGONE","add","sub","mul","div","Carrier","Refusal"):
        globals()[name]=ref[name]
@lru_cache(maxsize=262144)
def sqrt_rn(w):
    assert finite(w) and (not w&SIGN or zero(w)),hexword(w)
    if zero(w):return w
    q=value(w);e=q.numerator.bit_length()-q.denominator.bit_length()
    if scaled(q,-e)<1:e-=1
    e//=2; y=scaled(q,2*(52-e));p,d=y.numerator,y.denominator
    a=math.isqrt(p//d);mid=(2*a+1)**2*d
    a+=int(4*p>mid or (4*p==mid and a%2==1))
    if a==1<<53:a>>=1;e+=1
    assert (1<<52)<=a<1<<53 and -1022<=e<=1023
    z=((e+1023)<<52)|(a-(1<<52))
    # Independent exact interval proof: sqrt(q) lies within adjacent midpoints.
    lo=(value(z-1)+value(z))/2;hi=(value(z+1)+value(z))/2
    assert lo*lo<=q<=hi*hi
    if q in (lo*lo,hi*hi):assert z%2==0
    return z
def sqrt_selfcheck():
    assert sqrt_rn(ONE)==ONE and sqrt_rn(NZ)==NZ and sqrt_rn(num(4))==num(2)
    assert sqrt_rn(num(2))==int("3ff6a09e667f3bcd",16)
    assert sqrt_rn(MIN)==num(Q(1,1<<537))
def rat(x):x=Q(x);return [str(x.numerator),str(x.denominator)]
def gauss_exact(A,B):
    M=len(A);N=len(A[0]);p=len(B[0]);assert M==N
    T=[list(a)+list(b)for a,b in zip(A,B)]
    for k in range(N):
        inds=[i for i in range(k,M)if T[i][k]]
        if not inds:raise ValueError("singular augmented KKT")
        i=min(inds,key=lambda i:(T[i][k].numerator.bit_length()+T[i][k].denominator.bit_length(),i))
        T[k],T[i]=T[i],T[k];pivot=T[k][k];T[k]=[v/pivot for v in T[k]]
        for i in range(M):
            if i==k or not T[i][k]:continue
            q=T[i][k];T[i]=[x-q*y for x,y in zip(T[i],T[k])]
    assert all(T[i][:N]==[Q(int(i==j))for j in range(N)]for i in range(N))
    X=[t[N:]for t in T]
    assert all(sum(a*x[j]for a,x in zip(row,X))==B[i][j]for i,row in enumerate(A)for j in range(p))
    return X
def kkt(A,B):
    m=len(A);n=len(A[0]);p=len(B[0]);assert m>=n and len(B)==m
    K=[[Q(int(i==j))for j in range(m)]+list(A[i])for i in range(m)]
    K += [[A[i][j]for i in range(m)]+[Q(0)]*n for j in range(n)]
    X=gauss_exact(K,[list(b)for b in B]+[[Q(0)]*p for _ in range(n)])
    r=X[:m];beta=X[m:]
    assert all(sum(A[i][k]*r[i][j]for i in range(m))==0 for j in range(p)for k in range(n))
    assert all(r[i][j]==B[i][j]-sum(a*x[j]for a,x in zip(A[i],beta))for j in range(p)for i in range(m))
    return beta,r
def inc(c,k,n=1):c[k]=c.get(k,0)+n
def checked(w,c,phase,op,row=None,col=None,k=None):
    inc(c,"arithmetic."+op)
    if not finite(w):raise Refusal(phase,op,"nonfinite_arithmetic",row,col,k,w)
    return w
def nz_norm(w,s,c,phase,row,col):
    z=checked(div(w,s),c,phase,"normalize_divide",row,col)
    if not zero(w) and zero(z):raise Refusal(phase,"normalize_divide","normalization_erasure",row,col,None,z)
    return z
def norm(words,c,phase,col,k,row0):
    # actual semantics: maxabs pass, then RN divide, square, add from +0.
    inc(c,"norm_calls")
    scale=PZ
    for w in words:
        inc(c,"norm_max_words");scale=max(scale,absw(w))
    if zero(scale):inc(c,"norm_zero_returns");return PZ
    acc=PZ
    for i,w in enumerate(words,row0):
        inc(c,"norm_scaled_words")
        r=checked(div(w,scale),c,phase,"norm_divide",i,col,k)
        r2=checked(mul(r,r),c,phase,"norm_square",i,col,k)
        acc=checked(add(acc,r2),c,phase,"norm_add",i,col,k)
    root=checked(sqrt_rn(acc),c,phase,"norm_sqrt",row0,col,k)
    return checked(mul(root,scale),c,phase,"norm_rescale",row0,col,k)
def apply(Fcol,tau,x,c,phase,k,j):
    if zero(tau):inc(c,"identity_applications_skipped");return
    inc(c,"reflector_applications")
    dot=x[k]
    for i in range(k+1,len(x)):
        prod=checked(mul(Fcol[i],x[i]),c,phase,"reflector_dot_product",i,j,k)
        dot=checked(add(dot,prod),c,phase,"reflector_dot_add",i,j,k)
    gamma=checked(mul(tau,dot),c,phase,"reflector_gamma",k,j,k)
    x[k]=checked(sub(x[k],gamma),c,phase,"reflector_head_subtract",k,j,k)
    for i in range(k+1,len(x)):
        prod=checked(mul(Fcol[i],gamma),c,phase,"reflector_tail_product",i,j,k)
        x[i]=checked(sub(x[i],prod),c,phase,"reflector_tail_subtract",i,j,k)
def raw_list(words):return list(map(hexword,words))
def raw_sample(words,count=16):
    if len(words)<=count:return {str(i):hexword(w)for i,w in enumerate(words)}
    ids=sorted(set([0,len(words)-1]+[(len(words)-1)*i//(count-1)for i in range(count)]))
    return {str(i):hexword(words[i])for i in ids}
def factor(A,compact=False):
    m,n=A.shape;assert m>=n>0
    c={};trace=[];F=[];tau=[];perm=list(range(n));scale=None;th=None;initial=None
    try:
        for i,w in enumerate(A.physical):
            inc(c,"owner_scan_words")
            if not finite(w):raise Refusal("ScanChunk","scan","nonfinite_input",row=i,word=w)
        scale=PZ
        for j in range(n):
            for i in range(m):
                inc(c,"visible_scale_words");scale=max(scale,absw(A.at(i,j)))
        if zero(scale):raise Refusal("SourceColumn","scale","zero_matrix")
        for j in range(n):
            col=[]
            for i in range(m):
                inc(c,"normalization_attempts");col.append(nz_norm(A.at(i,j),scale,c,"PackColumn",i,j));inc(c,"normalized_words")
            F.append(col)
        for k in range(n):
            norms=[];best=k;chosen=PZ
            for j in range(k,n):
                x=norm(F[j][k:],c,"PivotNorm",j,k,k);norms.append(x)
                inc(c,"candidate_norms")
                if j==k:chosen=x
                else:
                    inc(c,"pivot_comparisons")
                    if x>chosen:chosen=x;best=j
            if k==0:
                initial=chosen
                th=checked(mul(num(Q(max(m,n),1<<48)),initial),c,"PivotNorm","rank_threshold",k,best,k)
            assert th is not None
            if chosen<=th:
                trace.append(dict(k=k,selected_position=best,original_column=perm[best],norms=raw_list(norms),chosen=hexword(chosen),accepted=False))
                raise Refusal("Pivot","norm_le_threshold","rank_threshold",k,best,k,chosen)
            p=perm[best]
            if best!=k:
                # Full columns, not truncated to rows k..m: previous R entries move.
                F[best],F[k]=F[k],F[best];perm[best],perm[k]=perm[k],perm[best]
                inc(c,"full_column_swap_pairs",m);inc(c,"permutation_swaps")
            x0=F[k][k]
            if all(zero(x)for x in F[k][k+1:]):
                t=PZ;inc(c,"identity_reflectors")
            else:
                inc(c,"nontrivial_reflectors")
                beta=chosen if x0&SIGN else neg(chosen)
                v0=checked(sub(x0,beta),c,"Reflector","reflector_v0",k,k,k)
                assert not zero(v0)
                for i in range(k+1,m):
                    F[k][i]=checked(div(F[k][i],v0),c,"Reflector","reflector_tail_divide",i,k,k)
                quotient=checked(div(x0,beta),c,"Reflector","reflector_tau_ratio",k,k,k)
                t=checked(sub(ONE,quotient),c,"Reflector","reflector_tau_subtract",k,k,k)
                F[k][k]=beta
            tau.append(t);inc(c,"pivots_completed")
            event=dict(k=k,selected_position=best,original_column=p,norms=raw_list(norms),chosen=hexword(chosen),alpha=hexword(x0),diagonal=hexword(F[k][k]),tau=hexword(t),perm=list(perm),accepted=True)
            trace.append(event)
            for j in range(k+1,n):apply(F[k],t,F[j],c,"TrailingColumn",k,j)
        w=[x for col in F for x in col]
        source=b"NV-A04-QR-A-F64-v1\0"+u64(m)+u64(n)+raww(A.visible())
        sd=hashlib.sha256(source).digest()
        factor_bytes=b"NV-A04-QR-CP-Ord-v1\0"+u64(m)+u64(n)+u64(scale)+u64(th)+sd+raww(perm)+raww(tau)+raww(w)
        assert len(source)==35+8*m*n and len(factor_bytes)==84+16*n+8*m*n
        blocks=lambda n:n//64+1+int(n%64>=56)
        r=dict(status="computed",shape=[m,n],scale=hexword(scale),initial_max_norm=hexword(initial),rank_threshold=hexword(th),permutation=perm,tau=raw_list(tau),packed_column_major_sha256=hexd(raww(w)),tau_sha256=hexd(raww(tau)),permutation_sha256=hexd(raww(perm)),source_digest=sd.hex(),factor_digest=hexd(factor_bytes),source_hash_bytes=len(source),source_hash_blocks=blocks(len(source)),factor_hash_bytes=len(factor_bytes),factor_hash_blocks=blocks(len(factor_bytes)),counts=c)
        if compact:
            r.update(packed_sample=raw_sample(w),pivot_trace_sha256=hexd(json.dumps(trace,sort_keys=True,separators=(",",":")).encode()),trace_count=len(trace))
        else:r.update(packed_column_major=raw_list(w),pivot_trace=trace)
        return r,(A,scale,F,tau,perm)
    except Refusal as e:
        d=e.data;d.update(scale=hexword(scale)if scale is not None else None,initial_max_norm=hexword(initial)if initial is not None else None,rank_threshold=hexword(th)if th is not None else None,count_prefix=c,pivot_trace_prefix=trace)
        return d,None
def solve(state,B,compact=False,known=None):
    A,scale,F,tau,perm=state;m,n=A.shape;assert B.shape[0]==m;p=B.shape[1]
    c={};out=[];nr=[];trace=[]
    try:
        for i,w in enumerate(B.physical):
            inc(c,"owner_scan_words")
            if not finite(w):raise Refusal("ScanChunk","scan","nonfinite_input",row=i,word=w)
        for j in range(p):
            x=[]
            for i in range(m):
                inc(c,"normalization_attempts");x.append(nz_norm(B.at(i,j),scale,c,"NormalizeColumn",i,j));inc(c,"normalized_words")
            for k in range(n):apply(F[k],tau[k],x,c,"ApplyReflector",k,j)
            transformed=tuple(x)
            local=norm(x[n:],c,"ResidualNorm",j,None,n)
            residual=checked(mul(local,scale),c,"ResidualNorm","residual_rescale",n,j)
            if not zero(local)and zero(residual):raise Refusal("ResidualNorm","residual_rescale","residual_erasure",n,j,None,residual)
            for i in range(n-1,-1,-1):
                z=NZ
                for k in range(i+1,n):
                    prod=checked(mul(F[k][i],x[k]),c,"BackRow","back_product",i,j,k)
                    z=checked(add(z,prod),c,"BackRow","back_add",i,j,k)
                v=checked(sub(x[i],z),c,"BackRow","back_numerator",i,j)
                x[i]=checked(div(v,F[i][i]),c,"BackRow","back_divide",i,j)
                inc(c,"back_rows_completed")
            original=[None]*n
            for k in range(n):original[perm[k]]=x[k];inc(c,"scatter_words")
            assert all(z is not None for z in original)
            out.extend(original);nr.append(residual);inc(c,"staged_columns")
            if not compact:trace.append(dict(rhs_column=j,qtb=raw_list(transformed),residual_scaled=hexword(local),residual_norm=hexword(residual),x_pivot_order=raw_list(x[:n]),x_original_order=raw_list(original)))
        result=dict(status="computed",shape=[n,p],residual_norm_shape=[1,p],x_sha256=hexd(raww(out)),residual_norm_sha256=hexd(raww(nr)),counts=c)
        if compact:result.update(x_sample=raw_sample(out),residual_norm=raw_list(nr))
        else:result.update(x_column_major=raw_list(out),residual_norm=raw_list(nr),solve_trace=trace)
        result["exact_math"]=math_metrics(A,B,out,nr,scale,known,compact)
        return result
    except Refusal as e:
        d=e.data;d.update(count_prefix=c,staged_column_prefix=len(nr),refused_no_result=True)
        return d
def factor_math(state,compact=False):
    # Exact Fraction reconstruction from rounded factor storage, not another
    # floating QR or normal equations. Q is instantiated only for tiny cases.
    A,scale,F,tau,perm=state;m,n=A.shape
    fs=[[value(x)for x in col]for col in F];ts=list(map(value,tau))
    R=[[fs[j][i]if i<=j else Q(0)for i in range(m)]for j in range(n)]
    def reflect(k,x):
        v=[Q(1)]+fs[k][k+1:];t=ts[k]
        if t:
            d=sum(a*b for a,b in zip(v,x[k:]))
            for i,w in enumerate(v,k):x[i]-=t*w*d
    # Q=H0 H1 ... Hn-1, so vector application uses reverse k.
    for j in range(n):
        for k in range(n-1,-1,-1):reflect(k,R[j])
    err=max(abs(R[j][i]-value(A.at(i,perm[j]))/value(scale))for j in range(n)for i in range(m))
    tol=Q(128*max(m,n),1<<53);assert err<=tol,(A.owner,err,tol)
    # For tall problems no m*m Q. A rigorous product-of-local defect bound
    # follows from each H^T H−I rank-one outer product.
    defect=Q(1);local=Q(0)
    for k,t in enumerate(ts):
        vv=1+sum(v*v for v in fs[k][k+1:])
        e=abs(t*t*vv-2*t)*vv
        local=max(local,e);defect*=1+e
    defect-=1
    assert defect<=tol,(A.owner,defect,tol)
    out=dict(normalized_reconstruction_max_abs=rat(err),gate=rat(tol),max_local_orthogonality_defect_2=rat(local),orthogonality_product_bound_2=rat(defect))
    if m<=12:
        qmat=[[Q(int(i==j))for i in range(m)]for j in range(m)]
        for j in range(m):
            for k in range(n-1,-1,-1):reflect(k,qmat[j])
        e=max(abs(sum(a*b for a,b in zip(qmat[i],qmat[j]))-(i==j))for i in range(m)for j in range(m))
        assert e<=tol,(A.owner,e,tol);out["Q_transpose_Q_max_abs"]=rat(e)
    return out
def math_metrics(A,B,xwords,nr,scale,known,compact):
    m,n=A.shape;p=B.shape[1];a=[[value(A.at(i,j))for j in range(n)]for i in range(m)];b=[[value(B.at(i,j))for j in range(p)]for i in range(m)]
    xs=[[value(xwords[j*n+i])for j in range(p)]for i in range(n)]
    if known is None:beta,rstar=kkt(a,b)
    else:
        beta=[[value(known[j*n+i])for j in range(p)]for i in range(n)]
        rstar=[[b[i][j]-sum(t*u[j]for t,u in zip(a[i],beta))for j in range(p)]for i in range(m)]
        assert all(sum(a[i][k]*rstar[i][j]for i in range(m))==0 for k in range(n)for j in range(p))
    r=[[b[i][j]-sum(t*u[j]for t,u in zip(a[i],xs))for j in range(p)]for i in range(m)]
    fw=[[xs[i][j]-beta[i][j]for j in range(p)]for i in range(n)]
    excess=[];rss=[];r0=[];sta=[];rerr=[];tol=Q(128*m,1<<53)
    for j in range(p):
        ss=sum(r[i][j]**2 for i in range(m));s0=sum(rstar[i][j]**2 for i in range(m));ex=ss-s0
        assert ex==sum(sum(a[i][k]*fw[k][j]for k in range(n))**2 for i in range(m)) and ex>=0
        rss.append(rat(ss));r0.append(rat(s0));excess.append(rat(ex))
        grad=[]
        for k in range(n):
            numerator=abs(sum(a[i][k]*r[i][j]for i in range(m)))
            denominator=sum(abs(a[i][k])*(abs(b[i][j])+sum(abs(a[i][l]*xs[l][j])for l in range(n)))for i in range(m))
            assert denominator or not numerator
            grad.append(numerator/denominator if denominator else Q(0))
        stationarity=max(grad);assert stationarity<=tol,(A.owner,B.owner,j,stationarity,tol);sta.append(rat(stationarity))
        # Residual norm returned by Q^T b tail should agree with original objective,
        # but not claim exact equality because of ordinary floating reflectors.
        # Divide by normalized B magnitude squared plus objective to avoid
        # spurious high/low scaling and near-zero residual division.
        raw_norm=value(nr[j]);denom=sum(b[i][j]**2 for i in range(m))+ss
        delta=abs(raw_norm**2-ss)
        assert denom or not delta
        error=delta/denom if denom else Q(0)
        assert error<=Q(256*max(m,n),1<<53),(A.owner,B.owner,j,error);rerr.append(rat(error))
    out=dict(beta_sha256=hexd(json.dumps([[rat(v)for v in row]for row in beta],separators=(",",":")).encode()),max_abs_beta_error=rat(max(abs(v)for row in fw for v in row)),max_scaled_coefficient_error=rat(max(abs(fw[i][j])/max(Q(1),abs(beta[i][j]))for i in range(n)for j in range(p))),exact_rss=r0,actual_rss=rss,objective_excess=excess,normalized_stationarity=sta,normalized_stationarity_gate=rat(tol),residual_norm_square_relative_error=rerr)
    if not compact:out.update(beta=[[rat(v)for v in row]for row in beta],residual=[[rat(v)for v in row]for row in r],residual_exact_minimizer=[[rat(v)for v in row]for row in rstar],forward_error=[[rat(v)for v in row]for row in fw])
    return out
def Bcols(owner,cols):
    n=len(cols[0]);return Carrier.raw_owned(owner,(n,len(cols)),[num(v)for col in cols for v in col])
def job(label,A,bs,compact=False):
    e,state=factor(A,compact);out=dict(label=label,A=A.fact(compact),factor=e,solves=[])
    if state:
        out["factor_math"]=factor_math(state,compact)
        for name,B,known in bs:out["solves"].append(dict(label=name,B=B.fact(compact),expected=solve(state,B,compact,known)))
    else:assert not bs,(label,e)
    return out
def baseA(name="A-base"):return Carrier.owned(name,[[1,2,4],[2,1,0],[1,0,3],[0,Q(1,2),1]])
def baseB(name="B-base"):return Bcols(name,[[8,Q(3,8),Q(41,4),Q(21,4)],[Q(31,2),Q(29,16),Q(39,8),Q(19,8)]])
def affine_copy(A,owner,parent,offset,strides):
    m,n=A.shape;M,N=parent
    p=[MAX^(SIGN if i%2 else 0)for i in range(M*N)]
    used=set()
    for j in range(n):
        for i in range(m):
            k=offset+i*strides[0]+j*strides[1];assert k not in used and 0<=k<len(p);used.add(k);p[k]=A.at(i,j)
    return Carrier(owner,parent,tuple(p),A.shape,offset,strides,True)
def powerscaled(A,name,e):
    return Carrier.raw_owned(name,A.shape,[rn(value(w)*(Q(2)**e),w&SIGN)for w in A.visible()])
def threshold_delta(m,n,step):
    w=num(Q(max(m,n),1<<48));return hexword(w+step)
def diagonal(name,delta):return Carrier.owned(name,[[1,0],[0,delta],[0,0]])
def public_small():
    a=baseA();b=baseB();b1=b.slice(2,1,1,1);b2=b.slice(2,2,1,1)
    result=[job("two-full-column-swaps-nonzero-ls",a,[("first",b1,None),("second",b2,None),("paired",b,None),("source-as-rhs",a,None),("source-column",a.slice(2,2,1,1),None),("first-again",b1,None)])]
    assert result[0]["factor"]["permutation"]==[2,0,1]
    for negative in (False,True):
        a=Carrier.owned("A-x0-negative-zero"if negative else"A-x0-positive-zero",[["-0"if negative else"0",1],[2,0],[1,1]])
        result.append(job("reflector-x0-negative-zero"if negative else"reflector-x0-positive-zero",a,[("nonzero-residual",Bcols("B-x0",[[Q(-1,2),Q(17,4),Q(1,2)]]),None)]))
    a=Carrier.owned("A-tail-zero",[[-2,"0"],["-0",-1],["0","-0"],["-0","0"]])
    result.append(job("identity-reflectors-signed-tails",a,[("identity",Bcols("B-tail",[[ -2,2,3,-4]]),None)]))
    assert result[-1]["factor"]["tau"]==["0000000000000000"]*2
    result.append(job("strict-first-norm-tie",Carrier.owned("A-tie",[[1,1],[1,-1],[0,0]]),[("tie",Bcols("B-tie",[[1,3,Q(1,2)]]),None)]))
    aa=affine_copy(baseA(),"A-affine",(5,4),13,(-1,-5))
    bb=affine_copy(baseB(),"B-affine",(5,3),8,(-1,-5))
    result.append(job("reverse-two-axis-physical-owners",aa,[("affine",bb,None),("same-owner-column",aa.slice(2,2,1,1),None),("equal-distinct",Carrier.raw_owned("B-equal-distinct",(4,1),aa.slice(2,2,1,1).visible()),None)]))
    for exp in (900,-1000):
        a=powerscaled(baseA(),f"A-scale-{exp}",exp);b=powerscaled(baseB(),f"B-scale-{exp}",exp)
        result.append(job(f"power2-scale-{exp}",a,[("pair",b,None)]))
        assert result[-1]["factor"]["packed_column_major"]==result[0]["factor"]["packed_column_major"]
        assert result[-1]["solves"][0]["expected"]["x_column_major"]==result[0]["solves"][2]["expected"]["x_column_major"]
    for step in (-1,0,1):
        delta=threshold_delta(3,2,step);a=diagonal(f"A-threshold-{step}",delta)
        if step<=0:result.append(job("rank-threshold-next-down"if step<0 else"rank-threshold-equal",a,[]))
        else:result.append(job("rank-threshold-next-up",a,[("good",Bcols("B-threshold-good",[[1,delta,1]]),None),("back-overflow-second",Bcols("B-threshold-bad",[[1,delta,1],[0,hexword(MAX),0]]),None),("recover",Bcols("B-threshold-good",[[1,delta,1]]),None)]))
    result.append(job("rank-deficient-identical-columns",Carrier.owned("A-duplicate",[[1,1],[2,2],[3,3]]),[]))
    result.append(job("zero-source",Carrier.owned("A-zero",[["0","-0"],["-0","0"],["0","0"]]),[]))
    result.append(job("source-normalization-erasure",Carrier.owned("A-erasure",[[hexword(MAX),0],[0,hexword(MIN)],[0,0]]),[]))
    a=Carrier.owned("A-low",[[Q(1,1<<1000),0],[0,Q(1,1<<1000)],[0,0]])
    tiny=hexword(num(Q(1,1<<1000)))
    result.append(job("rhs-normalization-overflow-sequential",a,[("good",Bcols("B-low-good",[[tiny,tiny,0]]),None),("second-overflow",Bcols("B-low-overflow",[[tiny,tiny,0],[hexword(MAX),0,0]]),None),("recover",Bcols("B-low-good",[[tiny,tiny,0]]),None)]))
    a=Carrier.owned("A-high",[[Q(1<<900),0],[0,Q(1<<900)],[0,0]])
    huge=hexword(num(Q(1<<900)))
    result.append(job("rhs-normalization-erasure-sequential",a,[("first-good",Bcols("B-high-good",[[huge,huge,0]]),None),("second-erasure",Bcols("B-high-erasure",[[huge,huge,0],[hexword(MIN),0,0]]),None),("recover",Bcols("B-high-good",[[huge,huge,0]]),None)]))
    # Actual nonfinite dot intermediate even though mathematical Householder
    # application could be represented with an alternative scaled algorithm.
    a=Carrier.owned("A-nontrivial-axis",[[0],[1]])
    result.append(job("reflector-dot-overflow",a,[("good",Bcols("B-axis-good",[[1,2]]),None),("second-dot-overflow",Bcols("B-axis-over",[[1,2],[hexword(MAX),hexword(MAX)]]),None),("recover",Bcols("B-axis-good",[[1,2]]),None)]))
    # Empty residual tail in square problems; residual +0 even with signed inputs.
    result.append(job("square-empty-residual",Carrier.owned("A-square",[[-3,"-0"],["0",2]]),[("square",Bcols("B-square",[["-0","-0"],[6,2]]),None)]))
    # n=1 tail-zero tall and exact residual rescale; scaled residual norm may
    # legitimately overflow/erase and must refuse, not silently report finite.
    a=Carrier.owned("A-residual-norm-over",[[1],[0],[0]])
    result.append(job("residual-stable-norm-overflow",a,[("ordinary",Bcols("B-residual-good",[[2,3,4]]),None),("second-residual-overflow",Bcols("B-residual-over",[[2,3,4],[0,hexword(MAX),hexword(MAX)]]),None)]))
    a=Carrier.owned("A-residual-rescale-over",[[2],[0],[0]])
    result.append(job("residual-rescale-overflow",a,[("ordinary",Bcols("B-rescale-good",[[4,3,4]]),None),("second-rescale-overflow",Bcols("B-rescale-over",[[4,3,4],[0,hexword(MAX),hexword(MAX)]]),None)]))
    a=Carrier.raw_owned("A-residual-erasure",(2,1),[MIN,2*MIN]);good=Bcols("B-residual-zero",[["0","-0"]]);bad=Carrier.raw_owned("B-residual-erasure-pair",(2,2),[PZ,NZ,MIN,2*MIN])
    result.append(job("residual-rescale-erasure",a,[("zero",good,None),("second-residual-erasure",bad,None),("recover",good,None)]))
    return result
def tall(m,n,p,seed):
    assert m%2==0 and m//2>=n and n in (8,16,32)
    state=seed
    def nxt():
        nonlocal state;state=(1664525*state+1013904223)&0xffffffff;return state
    C=[]
    for i in range(m//2):
        row=[Q(0)]*n
        if i<n:
            row[i]=Q(4+(nxt()%4),1)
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
    a=Carrier.owned(f"A-tall-{m}-{n}",A);b=Carrier.owned(f"B-tall-{m}-{n}",B)
    assert all(value(a.at(i,j))==A[i][j]for i in range(m)for j in range(n))
    assert all(value(b.at(i,j))==B[i][j]for i in range(m)for j in range(p))
    known=[num(X[i][j])for j in range(p)for i in range(n)];assert all(value(known[j*n+i])==X[i][j]for i in range(n)for j in range(p))
    ans=job(f"tall-paired-{m}x{n}-rhs{p}",a,[("multi-rhs",b,known)],True);ans["seed"]=seed;ans["known_x_sha256"]=hexd(raww(known));return ans
def tall_rank1():
    m=100000;a=Carrier.raw_owned("A-rank1-100000",(m,1),[ONE]*m)
    b=Carrier.raw_owned("B-rank1-100000",(m,1),[num(Q(5,2))if i%2==0 else num(Q(3,2))for i in range(m)])
    known=[num(2)];ans=job("tall-rank1-100000",a,[("alternating-residual",b,known)],True)
    assert ans["solves"][0]["expected"]["exact_math"]["exact_rss"]==[["25000","1"]]
    ans["recipe"]="A(i)=1; B(i)=5/2 for zero-based even i,3/2 else; exact beta2,r alternating +/-1/2";ans["known_x_sha256"]=hexd(raww(known));return ans
def main():
    ap=argparse.ArgumentParser();ap.add_argument("ieee_helper");ap.add_argument("--scale",action="store_true");args=ap.parse_args();load_ieee(args.ieee_helper);sqrt_selfcheck()
    cases=[tall(*v)for v in [(64,16,2,11235),(256,32,4,22091),(1024,8,2,45777)]]+[tall_rank1()] if args.scale else public_small()
    print(json.dumps(dict(schema="cpqr-rne-public-v1",status="numeric per-operation and mathematical independent reference; resource and diagnostic naming separate",suite="public-scale"if args.scale else"public-synthetic",cases=cases),sort_keys=True,separators=(",",":")))
if __name__=="__main__":main()
