#!/usr/bin/env python3
"""Independent A04-03a ordinary Cholesky reference. No product import/results.
Uses previous immutable independent Fraction IEEE and exact sqrt/KKT helpers.
Root-frozen numerical order, lower packing and content identities; resource separate."""
import argparse,hashlib,json,math,struct
from fractions import Fraction as Q
from pathlib import Path
def load_refs(qr_path,ieee_path):
    qr_path=Path(qr_path);assert hashlib.sha256(qr_path.read_bytes()).hexdigest()=="a0efe2cf49057de1037a43e17dcae83477c5367af2589dba45642831ad4091dc"
    ns={"__name__":"chol_independent_qr_helpers"};exec(compile(qr_path.read_text(),str(qr_path),"exec"),ns)
    ns["load_ieee"](ieee_path);ns["sqrt_selfcheck"]()
    for key in ("PZ","NZ","SIGN","FRAC","EXP","INF","MAX","MIN","word_le","u64","hexword","raww","hexd","finite","zero","absw","neg","value","scaled","rn","num","ONE","NEGONE","add","sub","mul","div","Carrier","sqrt_rn","kkt","rat","raw_sample","raw_list"):
        globals()[key]=ns[key]
def inc(c,k,v=1):
    if v:c[k]=c.get(k,0)+v
class R(Exception):
    def __init__(self,phase,op,reason,row=None,col=None,term=None,w=None,mirror=None,physical=None):
        self.d=dict(status="refused",phase=phase,operation=op,reason=reason,row=row,column=col,term=term,raw_word=hexword(w)if w is not None else None,mirror_raw_word=hexword(mirror)if mirror is not None else None,physical_word=physical)
def chk(w,c,phase,op,i=None,j=None,k=None):
    inc(c,"arithmetic."+op)
    if not finite(w):raise R(phase,op,"nonfinite_arithmetic",i,j,k,w)
    return w
def normal(v,scale,c,phase,i,j):
    inc(c,"normalization_attempts")
    z=chk(div(v,scale),c,phase,"normalize_divide",i,j)
    if not zero(v)and zero(z):raise R(phase,"normalize_divide","normalization_erasure",i,j,None,z)
    inc(c,"normalized_words");return z
def exact_ldl(A):
    # Independent exact symmetric indefinite/positive test without floating
    # Cholesky. LDL^T with unit lower; no inverse and never forms A^T A.
    n,m=A.shape;assert n==m
    a=[[value(A.at(i,j))for j in range(n)]for i in range(n)]
    symmetric=all(a[i][j]==a[j][i]for j in range(n)for i in range(j+1,n))
    positive_diag=all(a[i][i]>0 for i in range(n))
    if not symmetric:
        return dict(symmetric=False,positive_diagonal=positive_diag,spd=False,reason="asymmetric"),None
    L=[[Q(int(i==j))for j in range(n)]for i in range(n)];D=[]
    for j in range(n):
        d=a[j][j]-sum(L[j][k]*L[j][k]*D[k]for k in range(j));D.append(d)
        if d<=0:
            return dict(symmetric=True,positive_diagonal=positive_diag,spd=False,reason="nonpositive_exact_ldl_pivot",first_nonpositive_pivot=j,ldl_pivot_prefix=list(map(rat,D))),None
        for i in range(j+1,n):
            L[i][j]=(a[i][j]-sum(L[i][k]*L[j][k]*D[k]for k in range(j)))/d
    assert positive_diag
    for j in range(n):
        for i in range(j,n):
            assert sum(L[i][k]*D[k]*L[j][k]for k in range(j+1))==a[i][j]
    return dict(symmetric=True,positive_diagonal=True,spd=True,ldl_pivots=list(map(rat,D))),(a,L,D)
def ldl_solve(state,B):
    a,L,D=state;n=len(a);p=B.shape[1]
    y=[[Q(0)]*p for _ in range(n)];z=[[Q(0)]*p for _ in range(n)];x=[[Q(0)]*p for _ in range(n)]
    b=[[value(B.at(i,j))for j in range(p)]for i in range(n)]
    for j in range(p):
        for i in range(n):y[i][j]=b[i][j]-sum(L[i][k]*y[k][j]for k in range(i))
        for i in range(n):z[i][j]=y[i][j]/D[i]
        for i in range(n-1,-1,-1):x[i][j]=z[i][j]-sum(L[k][i]*x[k][j]for k in range(i+1,n))
    assert all(sum(a[i][k]*x[k][j]for k in range(n))==b[i][j]for i in range(n)for j in range(p))
    # Separate exact augmented KKT check for small matrices.
    xk,r=kkt(a,b);assert x==xk and all(v==0 for row in r for v in row)
    return x
def factor(A,compact=False):
    n,m=A.shape;assert n==m and n>0
    c={};scale=PZ;L=[];trace=[];floor=num(Q(n,1<<47))
    try:
        for t,w in enumerate(A.physical):
            inc(c,"owner_scan_words")
            if not finite(w):raise R("ScanChunk","scan","nonfinite_input",w=w,physical=t)
        # Single original column-major pass. Raw w included in source hash
        # before diagonal or symmetry checks; mirror read not hashed/scaled.
        for j in range(n):
            for i in range(n):
                w=A.at(i,j);inc(c,"visible_scan_words");inc(c,"affine_reads");scale=max(scale,absw(w))
                if i==j:
                    inc(c,"diagonal_checks")
                    if zero(w)or w&SIGN:raise R("SourceColumnChunk","diagonal_nonpositive","source_nonpositive_diagonal",i,j,w=w)
                elif i>j:
                    mirror=A.at(j,i);inc(c,"affine_reads");inc(c,"symmetry_checks")
                    # finite inputs: exact numeric equality; signed zeros are equal.
                    if value(w)!=value(mirror):raise R("SourceColumnChunk","mirror_not_equal","source_asymmetric",i,j,w=w,mirror=mirror)
        assert not zero(scale) and finite(scale)
        for j in range(n):
            col=[]
            for i in range(j,n):
                inc(c,"affine_reads");col.append(normal(A.at(i,j),scale,c,"PackLowerChunk",i,j))
            L.append(col)
        # Left-looking lower packed (column-major triangle). No update of
        # future normalized source values, no explicit full second matrix.
        for j in range(n):
            for i in range(j,n):
                dot=PZ
                for k in range(j):
                    product=chk(mul(L[k][i-k],L[k][j-k]),c,"FactorDotChunk","dot_product",i,j,k)
                    dot=chk(add(dot,product),c,"FactorDotChunk","dot_add",i,j,k)
                a=L[j][i-j]
                d=chk(sub(a,dot),c,"FactorCell","cell_subtract",i,j)
                if i==j:
                    inc(c,"diagonal_pivots")
                    if zero(d)or d&SIGN:
                        trace.append(dict(j=j,original_normalized=hexword(a),dot=hexword(dot),schur=hexword(d),guard=None,accepted=False))
                        raise R("FactorCell","schur_diag_nonpositive","nonpositive_schur_diagonal",i,j,w=d)
                    denom=max(absw(a),dot);assert finite(denom)and not zero(denom)
                    ratio=chk(div(d,denom),c,"FactorCell","diag_ratio",i,j)
                    if ratio<=floor:
                        trace.append(dict(j=j,original_normalized=hexword(a),dot=hexword(dot),schur=hexword(d),guard=hexword(ratio),accepted=False))
                        raise R("FactorCell","diag_ratio_le_threshold","pivot_guard",i,j,w=ratio)
                    diag=chk(sqrt_rn(d),c,"FactorCell","diag_sqrt",i,j)
                    assert finite(diag)and not zero(diag)and not diag&SIGN
                    L[j][0]=diag
                    trace.append(dict(j=j,original_normalized=hexword(a),dot=hexword(dot),schur=hexword(d),guard=hexword(ratio),diagonal=hexword(diag),accepted=True))
                    inc(c,"pivots_completed")
                else:
                    d=chk(div(d,L[j][0]),c,"FactorCell","offdiag_divide",i,j)
                    L[j][i-j]=d
                inc(c,"factor_cells_completed")
        pack=[w for col in L for w in col]
        source=b"NV-A04-CHOL-A-F64-v1\0"+u64(n)+raww(A.visible())
        sd=hashlib.sha256(source).digest()
        pre=b"NV-A04-CHOL-LLT-Ord-v1\0"+u64(n)+u64(scale)+u64(floor)+sd+raww(pack)
        S=n*(n+1)//2;assert len(source)==29+8*n*n and len(pre)==79+8*S
        blocks=lambda v:v//64+1+int(v%64>=56)
        expected=dict(status="computed",shape=[n,n],scale=hexword(scale),threshold=hexword(floor),packed_lower_column_major_sha256=hexd(raww(pack)),original_visible_raw_sha256=hexd(raww(A.visible())),source_digest=sd.hex(),factor_digest=hexd(pre),source_hash_bytes=len(source),source_hash_blocks=blocks(len(source)),factor_hash_bytes=len(pre),factor_hash_blocks=blocks(len(pre)),counts=c)
        if compact:expected.update(packed_sample=raw_sample(pack),pivot_trace_sha256=hexd(json.dumps(trace,sort_keys=True,separators=(",",":")).encode()),trace_count=len(trace))
        else:expected.update(packed_lower_column_major=raw_list(pack),pivot_trace=trace)
        return expected,(A,scale,L)
    except R as er:
        er.d.update(scale_so_far=hexword(scale),threshold=hexword(floor),source_hash_bytes_prefix=0 if er.d["phase"]=="ScanChunk"else 29+8*c.get("visible_scan_words",0),counts_prefix=c,pivot_trace_prefix=trace)
        return er.d,None
def solve(state,B,truth,compact=False,known=None):
    A,scale,L=state;n,m=A.shape;assert n==m and B.shape[0]==n;p=B.shape[1];c={};X=[]
    try:
        for t,w in enumerate(B.physical):
            inc(c,"owner_scan_words")
            if not finite(w):raise R("ScanChunk","scan","nonfinite_input",w=w,physical=t)
        # Sequential whole RHS column: normalize in X, forward then
        # backward in same allocation, stage, then next column.
        for j in range(p):
            x=[]
            for i in range(n):
                inc(c,"affine_reads");x.append(normal(B.at(i,j),scale,c,"NormalizeChunk",i,j))
            for i in range(n):
                z=NZ
                for k in range(i):
                    v=chk(mul(L[k][i-k],x[k]),c,"ForwardDotChunk","forward_product",i,j,k)
                    z=chk(add(z,v),c,"ForwardDotChunk","forward_add",i,j,k)
                v=chk(sub(x[i],z),c,"ForwardRow","forward_numerator",i,j)
                x[i]=chk(div(v,L[i][0]),c,"ForwardRow","forward_divide",i,j)
                inc(c,"forward_rows_completed")
            for i in range(n-1,-1,-1):
                z=NZ
                for k in range(i+1,n):
                    v=chk(mul(L[i][k-i],x[k]),c,"BackwardDotChunk","backward_product",i,j,k)
                    z=chk(add(z,v),c,"BackwardDotChunk","backward_add",i,j,k)
                v=chk(sub(x[i],z),c,"BackwardRow","backward_numerator",i,j)
                x[i]=chk(div(v,L[i][0]),c,"BackwardRow","backward_divide",i,j)
                inc(c,"backward_rows_completed")
            X.append(x);inc(c,"staged_columns")
        w=[x for col in X for x in col]
        r=dict(status="computed",shape=[n,p],x_sha256=hexd(raww(w)),counts=c,exact_math=math_metrics(A,B,w,truth,known,compact))
        if compact:r.update(x_sample=raw_sample(w))
        else:r.update(x_column_major=raw_list(w))
        return r
    except R as er:
        er.d.update(counts_prefix=c,staged_column_prefix=len(X),refused_no_result=True)
        return er.d
def factor_math(state):
    A,scale,L=state;n=A.shape[0];v=[[value(x)for x in col]for col in L]
    # Exact sparse row intersection: no huge R^n dense product for tridiag scale.
    rows=[{k:v[k][i-k]for k in range(i+1)if v[k][i-k]}for i in range(n)]
    maxerr=Q(0)
    for j in range(n):
        for i in range(j,n):
            r1,r2=rows[i],rows[j]
            if len(r1)>len(r2):r1,r2=r2,r1
            dot=sum(w*r2.get(k,Q(0))for k,w in r1.items())
            err=abs(dot-value(A.at(i,j))/value(scale));maxerr=max(maxerr,err)
    tol=Q(128*n,1<<53);assert maxerr<=tol,(A.owner,maxerr,tol)
    return dict(normalized_reconstruction_max_abs=rat(maxerr),gate=rat(tol))
def math_metrics(A,B,words,truth,known,compact):
    n=A.shape[0];p=B.shape[1];a=[[value(A.at(i,j))for j in range(n)]for i in range(n)]
    b=[[value(B.at(i,j))for j in range(p)]for i in range(n)]
    if known is None:
        exact=ldl_solve(truth,B)
    else:
        exact=[[value(known[j*n+i])for j in range(p)]for i in range(n)]
    rows=[[(k,v)for k,v in enumerate(row)if v]for row in a]
    assert all(sum(v*exact[k][j]for k,v in rows[i])==b[i][j]for j in range(p)for i in range(n))
    x=[[value(words[j*n+i])for j in range(p)]for i in range(n)]
    r=[[b[i][j]-sum(v*x[k][j]for k,v in rows[i])for j in range(p)]for i in range(n)]
    fw=[[x[i][j]-exact[i][j]for j in range(p)]for i in range(n)]
    norm_a=max(sum(abs(v)for _,v in row)for row in rows)
    margin=min(abs(a[i][i])-sum(abs(v)for j,v in row if j!=i)for i,row in enumerate(rows))
    tol=Q(128*n,1<<53);eta=[];rss=[];bound=[]
    for j in range(p):
        ri=max(abs(v[j])for v in r);xi=max(abs(v[j])for v in x);bi=max(abs(v[j])for v in b)
        den=norm_a*xi+bi;assert den or not ri
        z=ri/den if den else Q(0);assert z<=tol,(A.owner,B.owner,j,z,tol);eta.append(rat(z));rss.append(rat(sum(v[j]**2 for v in r)))
        if margin>0:
            upper=ri/margin;assert max(abs(v[j])for v in fw)<=upper;bound.append(rat(upper))
    out=dict(norm_a_inf=rat(norm_a),strict_row_diagonal_margin=rat(margin),residual_inf=rat(max(abs(v)for row in r for v in row)),forward_error_inf=rat(max(abs(v)for row in fw for v in row)),max_scaled_coefficient_error=rat(max(abs(fw[i][j])/max(Q(1),abs(exact[i][j]))for i in range(n)for j in range(p))),per_rhs_normwise_eta=eta,eta_gate=rat(tol),rhs_rss=rss,exact_x_sha256=hexd(json.dumps([[rat(v)for v in row]for row in exact],sort_keys=True,separators=(",",":")).encode()))
    if bound:out.update(condition_inf_upper_bound=rat(norm_a/margin),forward_error_inf_bound=bound)
    if compact and p>64:
        # Large RHS breadth: all raw X words plus compact exact mathematical metrics.
        for key in ("per_rhs_normwise_eta","rhs_rss","forward_error_inf_bound"):
            if key in out:
                values=out.pop(key);out[key+"_sha256"]=hexd(json.dumps(values,separators=(",",":")).encode());out[key+"_max"]=rat(max(Q(*map(int,v))for v in values));out[key+"_count"]=len(values)
    if not compact:out.update(exact_x=[[rat(v)for v in row]for row in exact],signed_residual=[[rat(v)for v in row]for row in r],signed_forward_error=[[rat(v)for v in row]for row in fw])
    return out
def Bcols(owner,cols):return Carrier.raw_owned(owner,(len(cols[0]),len(cols)),[num(w)for col in cols for w in col])
def job(label,A,bs,compact=False,spd_cert=None):
    truth,ldl=exact_ldl(A)if spd_cert is None else(spd_cert,None)
    e,state=factor(A,compact);r=dict(label=label,A=A.fact(compact),factor=e,exact_spd_truth=truth,solves=[])
    if state:
        assert truth["spd"],(label,truth,e)
        r["factor_math"]=factor_math(state)
        for name,B,known in bs:r["solves"].append(dict(label=name,B=B.fact(compact),expected=solve(state,B,ldl,compact,known)))
    else:assert not bs,label
    return r
def baseA(name="A-chol-base"):return Carrier.owned(name,[[16,4,-4],[4,5,1],[-4,1,6]])
def baseB(name="B-chol-base"):return Bcols(name,[[-4,-3,12],[-8,18,20]])
def fromlower(name,L):
    a=[[sum(Q(L[i][k])*Q(L[j][k])for k in range(len(L)))for j in range(len(L))]for i in range(len(L))]
    ff=Carrier.owned(name,a)
    assert all(value(ff.at(i,j))==a[i][j]for i in range(len(a))for j in range(len(a)))
    return ff
def affine_copy(A,owner,parent,offset,strides):
    m,n=A.shape;M,N=parent;p=[MAX^(SIGN if i%2 else 0)for i in range(M*N)];used=set()
    for j in range(n):
        for i in range(m):
            index=offset+i*strides[0]+j*strides[1];assert index not in used and 0<=index<len(p);p[index]=A.at(i,j);used.add(index)
    return Carrier(owner,parent,tuple(p),A.shape,offset,strides,True)
def p2scale(A,name,exp):
    return Carrier.raw_owned(name,A.shape,[rn(value(w)*Q(2)**exp,w&SIGN)for w in A.visible()])
def public_small():
    a=baseA();b=baseB();b1=Bcols("B-chol-1",[[-4,-3,12]]);b2=Bcols("B-chol-2",[[-8,18,20]])
    out=[job("exact-spd-reusable-3x3",a,[("first",b1,None),("second",b2,None),("paired",b,None),("same-source-as-rhs",a,None),("same-owner-column",a.slice(2,2,1,1),None),("equal-distinct-column",Carrier.raw_owned("B-equal",(3,1),a.slice(2,2,1,1).visible()),None),("first-again",b1,None)])]
    assert out[0]["factor"]["packed_lower_column_major"]==raw_list(map(num,[1,Q(1,4),Q(-1,4),Q(1,2),Q(1,4),Q(1,2)]))
    assert out[0]["solves"][0]["expected"]["x_column_major"]==raw_list(map(num,[1,-2,3]))
    assert out[0]["solves"][1]["expected"]["x_column_major"]==raw_list(map(num,[-1,4,2]))
    a=Carrier.owned("A-one-ulp-asym",[[3,"3fe8000000000001"],["3fe8000000000002",2]])
    assert div(a.at(0,1),num(3))==div(a.at(1,0),num(3))==int("3fd0000000000001",16)
    out.append(job("asymmetry-erased-by-normalization",a,[]))
    out.append(job("first-mirror-before-later-diagonal",Carrier.owned("A-mirror-precedence",[[2,1],["3ff0000000000001",0]]),[]))
    out.append(job("first-diagonal-before-later-mirror",Carrier.owned("A-diag-precedence",[[0,1],[2,2]]),[]))
    for opposite in (False,True):
        a=Carrier.owned("A-zero-mirror-"+str(opposite),[[2,"-0"if opposite else"0"],["0"if opposite else"-0",1]])
        out.append(job("signed-zero-mirror-"+str(opposite),a,[("signed-rhs",Bcols("B-zero-signs",[["-0","0"],["0","-0"],[4,-2]]),None)]))
    for vv,title in [("0","positive-zero-diagonal"),("-0","negative-zero-diagonal"),(-1,"negative-diagonal")]:
        a=Carrier.owned("A-bad-diag-"+title,[[2,0],[0,vv]])
        out.append(job(title,a,[]))
    out.append(job("semidefinite-exact",Carrier.owned("A-psd",[[1,1],[1,1]]),[]))
    out.append(job("indefinite-positive-diagonal",Carrier.owned("A-indef",[[1,2],[2,1]]),[]))
    out.append(job("near-spd-guard",Carrier.owned("A-near",[[1,Q(1)-Q(1,1<<52)],[Q(1)-Q(1,1<<52),1]]),[]))
    edge=num(Q(1)-Q(1,1<<47))
    for k in (-1,0,1):
        a=Carrier.owned("A-guard-edge-"+str(k),[[1,hexword(edge+k)],[hexword(edge+k),1]])
        if k<0:
            out.append(job("guard-source-next-down-accepted",a,[("dyadic-rhs",Bcols("B-guard",[[1,1]]),None)]))
        else:out.append(job("guard-source-equal"if k==0 else"guard-source-next-up",a,[]))
    a=Carrier.owned("A-tiny-diagonal",[[1,0],[0,hexword(MIN)]])
    out.append(job("tiny-independent-diagonal",a,[("tiny-rhs",Bcols("B-tiny",[[1,hexword(MIN)]]),None)]))
    a=Carrier.owned("A-source-erasure",[[hexword(MAX),0],[0,hexword(MIN)]])
    out.append(job("source-normalization-erasure-spd",a,[]))
    a=Carrier.owned("A-later-underflow",[[1,hexword(MIN)],[hexword(MIN),1]])
    out.append(job("later-finite-underflow",a,[("exact-small",Bcols("B-later-underflow",[[hexword(MIN),1]]),None)]))
    aa=affine_copy(baseA(),"A-affine",(4,4),10,(-1,-4))
    bb=affine_copy(baseB(),"B-affine",(4,3),6,(-1,-4))
    out.append(job("reverse-affine-full-owners",aa,[("pair",bb,None),("same-owner-column",aa.slice(2,2,1,1),None),("same-value-distinct",Carrier.raw_owned("B-distinct-aff",(3,1),aa.slice(2,2,1,1).visible()),None)]))
    # Scale-equivalent values retain ordinary exact power-of-two invariance.
    for exp in (900,-1000):
        a=p2scale(baseA(),"A-pow"+str(exp),exp);b=p2scale(baseB(),"B-pow"+str(exp),exp)
        out.append(job("power2-scale-"+str(exp),a,[("paired",b,None)]))
        assert out[-1]["factor"]["packed_lower_column_major"]==out[0]["factor"]["packed_lower_column_major"]
    # RHS normalization overflow / erasure. No output on late column failure.
    tiny=Q(1,1<<1000);a=Carrier.owned("A-low",[[tiny,0],[0,tiny]])
    good=Bcols("B-low-good",[[tiny,tiny]]);bad=Bcols("B-low-bad",[[tiny,tiny],[hexword(MAX),0]])
    out.append(job("rhs-normalize-overflow",a,[("good",good,None),("second-overflow",bad,None),("recover",good,None)]))
    huge=Q(1<<900);a=Carrier.owned("A-high",[[huge,0],[0,huge]])
    good=Bcols("B-high-good",[[huge,huge]]);bad=Bcols("B-high-bad",[[huge,huge],[hexword(MIN),0]])
    out.append(job("rhs-normalize-erasure",a,[("good",good,None),("second-erasure",bad,None),("recover",good,None)]))
    # Forward versus backward overflow isolated with diagonal SPD.
    a=Carrier.owned("A-tri-over",[[1,0],[0,tiny]]);good=Bcols("B-tri-good",[[1,tiny]])
    fw=Bcols("B-fw-div",[[1,tiny],[0,hexword(MAX)]])
    bw=Bcols("B-bw-div",[[1,tiny],[0,hexword(rn(value(MAX)*Q(1,1<<500)))]])
    out.append(job("triangular-divide-overflows",a,[("good",good,None),("forward",fw,None),("back",bw,None),("recover",good,None)]))
    a=fromlower("A-fw-sum",[[1,0,0],[0,1,0],[Q(5,8),Q(5,8),Q(1,4)]])
    good=Bcols("B-fw-sum-good",[[1,1,1]]);bad=Bcols("B-fw-sum-bad",[[1,1,1],[hexword(MAX),hexword(MAX),0]])
    out.append(job("forward-sum-overflow",a,[("good",good,None),("late",bad,None),("recover",good,None)]))
    a=fromlower("A-bw-sum",[[1,0,0],[Q(5,8),Q(1,2),0],[Q(5,8),0,Q(1,2)]])
    qmax=hexword(rn(value(MAX)/4));good=Bcols("B-bw-sum-good",[[1,1,1]])
    bad=Bcols("B-bw-sum-bad",[[1,1,1],[0,qmax,qmax]])
    out.append(job("back-sum-overflow",a,[("good",good,None),("late",bad,None),("recover",good,None)]))
    a=fromlower("A-numerators",[[1,0],[Q(1,2),Q(1,2)]])
    good=Bcols("B-num-good",[[1,1]]);fw=Bcols("B-fw-num",[[1,1],[hexword(MAX),hexword(MAX|SIGN)]])
    bw=Bcols("B-bw-num",[[1,1],[hexword(MAX|SIGN),hexword(rn(-value(MAX)/4))]])
    out.append(job("triangular-numerator-overflows",a,[("good",good,None),("forward",fw,None),("back",bw,None),("recover",good,None)]))
    # First-column arithmetic failure precedes later normalization failure.
    source=Q(1,1<<500);a=Carrier.owned("A-precedence",[[source,0],[0,tiny]])
    good=Bcols("B-precedence-good",[[source,tiny]])
    bad=Bcols("B-precedence-bad",[[0,hexword(rn(value(MAX)*source))],[hexword(MAX),0]])
    out.append(job("first-arithmetic-before-later-normalize",a,[("good",good,None),("first-forward",bad,None),("recover",good,None)]))
    assert out[-1]["solves"][1]["expected"]["phase"]=="ForwardRow" and out[-1]["solves"][1]["expected"]["column"]==0
    a=Carrier.owned("A-scalar",[[9]])
    out.append(job("scalar-and-signed-zero-rhs",a,[("many",Bcols("B-scalar",[["0"],["-0"],[9],[-18],[1]]),None)]))
    return out
def tridiag_inputs(n,p,seed):
    # Strict-DD SPD normalized chain with known exact dyadic X, no dense
    # exact LDL/KKT at scale. Mathematical SPD by symmetry and Gershgorin;
    # also exact tridiagonal LDL recurrence with positive pivots.
    state=seed
    def nxt():
        nonlocal state;state=(1664525*state+1013904223)&0xffffffff;return state
    off=[Q(-(1+nxt()%4),4)for _ in range(n-1)]
    diag=[Q(3+nxt()%3)+((abs(off[i-1])if i else Q(0))+(abs(off[i])if i<n-1 else Q(0)))for i in range(n)]
    A=[[Q(0)for _ in range(n)]for _ in range(n)]
    for i in range(n):
        A[i][i]=diag[i]
        if i<n-1:A[i][i+1]=A[i+1][i]=off[i]
    D=[]
    for i in range(n):
        v=diag[i]-(off[i-1]**2/D[i-1]if i else Q(0));assert v>0;D.append(v)
    margin=min(diag[i]-(abs(off[i-1])if i else 0)-(abs(off[i])if i<n-1 else 0)for i in range(n));assert margin>0
    X=[[Q(nxt()%17-8,8)for j in range(p)]for i in range(n)]
    B=[]
    for i in range(n):
        B.append([diag[i]*X[i][j]+(off[i-1]*X[i-1][j]if i else 0)+(off[i]*X[i+1][j]if i<n-1 else 0)for j in range(p)])
    a=Carrier.owned(f"A-tridiag-{n}",A);b=Carrier.owned(f"B-tridiag-{n}x{p}",B);known=[num(X[i][j])for j in range(p)for i in range(n)]
    assert all(value(a.at(i,j))==A[i][j]for i in range(n)for j in range(n))
    assert all(value(b.at(i,j))==B[i][j]for i in range(n)for j in range(p))
    cert=dict(symmetric=True,positive_diagonal=True,spd=True,strict_dd_margin=rat(margin),exact_tridiagonal_ldl_pivot_sha256=hexd(json.dumps(list(map(rat,D)),separators=(",",":")).encode()),min_exact_pivot=rat(min(D)),proof="symmetric strict diagonal dominance plus exact positive LDL recurrence")
    return a,b,known,cert
def tridiag(n,p,seed):
    a,b,known,cert=tridiag_inputs(n,p,seed)
    z=job(f"diffusion-tridiag-{n}x{n}-rhs{p}",a,[("multi",b,known)],True,cert);z["seed"]=seed;z["known_x_sha256"]=hexd(raww(known));return z
def scalar_breadth():
    p=100000;a=Carrier.owned("A-breadth-scalar",[[9]])
    vals=[PZ,NZ,num(9),num(-9),num(18),num(-18),num(27),num(-27)];kw=[PZ,PZ,num(1),num(-1),num(2),num(-2),num(3),num(-3)]
    b=Carrier.raw_owned("B-breadth-100000",(1,p),[vals[j%8]for j in range(p)]);known=[kw[j%8]for j in range(p)]
    z=job("scalar-rhs-breadth-100000",a,[("all-rhs",b,known)],True);z["recipe"]="A=[9], RHS columns repeat +0,-0,9,-9,18,-18,27,-27; known beta repeat +0,+0,1,-1,2,-2,3,-3";z["known_x_sha256"]=hexd(raww(known));return z
def main():
    ap=argparse.ArgumentParser();ap.add_argument("qr_helper");ap.add_argument("ieee_helper");ap.add_argument("--scale",action="store_true");args=ap.parse_args()
    load_refs(args.qr_helper,args.ieee_helper)
    cases=[tridiag(*v)for v in [(32,2,17031),(128,4,25413),(256,8,40991),(260,2,62011)]]+[scalar_breadth()]if args.scale else public_small()
    print(json.dumps(dict(schema="chol-rne-public-v1",suite="public-scale"if args.scale else"public-synthetic",cases=cases),sort_keys=True,separators=(",",":")))
if __name__=="__main__":main()
