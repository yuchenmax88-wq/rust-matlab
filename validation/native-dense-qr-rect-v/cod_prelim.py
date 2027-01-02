"""Independent draft COD numeric reference. No product import/output.
Await exact frozen secondary digest and tariff before final prereg."""
from fractions import Fraction as Q
import json
import ranked_ref as P
S=P.S; R=P.R
num=S.num; bits=S.bits; AType=S.AType; Bcols=S.Bcols; PZ=S.PZ; NZ=S.NZ
value=P.value; chk=P.chk; norm=P.norm; inc=P.inc; apply=P.apply; normalize=P.normalize; zero=P.zero; Refusal=P.Refusal
def secondary(primary):
    A,s,F,tau,perm,r=primary;m,n=A.shape
    if r==0:return None,None
    # Virtual Rtop transpose, never primary stored Householder tails.
    t=AType.raw_owned('virtual_R_top_transpose',(n,r),tuple(F[j][i] if j>=i else PZ for i in range(r) for j in range(n)))
    sf,st=R['factor'](t)
    assert sf['status']=='computed',(sf, t.visible())
    return sf,st
def solve(primary,sec,B):
    A,s,F,tau,perm,r=primary;m,n=A.shape;p=B.shape[1]
    c={};out=[];rr=[];targets=[]
    try:
        for i,w in enumerate(B.physical):
            inc(c,'owner_scan_words')
            if not R['finite'](w):raise Refusal('ScanChunk','scan','nonfinite_input',row=i,word=w)
        for j in range(p):
            x=[]
            for i in range(m):
                inc(c,'normalization_attempts');x.append(normalize(B.at(i,j),s,c,'NormalizeColumn',i,j));inc(c,'normalized_words')
            for k in range(r):apply(F[k],tau[k],x,c,'ApplyReflector',k,j)
            local=norm(x[r:],c,'ResidualNorm',j,None,r)
            residual=chk(R['mul'](local,s),c,'ResidualNorm','residual_rescale',r,j)
            if not zero(local) and zero(residual):raise Refusal('ResidualNorm','residual_rescale','residual_erasure',r,j,None,residual)
            targets.append(x[:r])
            if r:
                T,s2,U,t2,C=sec
                w=[normalize(x[C[i]],s2,c,'SecondaryNormalize',i,j)for i in range(r)]+[PZ]*(n-r)
                for i in range(r):
                    z=NZ
                    for k in range(i):
                        term=chk(R['mul'](U[i][k],w[k]),c,'ForwardRow','forward_product',i,j,k)
                        z=chk(R['add'](z,term),c,'ForwardRow','forward_add',i,j,k)
                    v=chk(R['sub'](w[i],z),c,'ForwardRow','forward_numerator',i,j)
                    w[i]=chk(R['div'](v,U[i][i]),c,'ForwardRow','forward_divide',i,j);inc(c,'forward_rows_completed')
                for k in range(r-1,-1,-1):apply(U[k],t2[k],w,c,'SecondaryApplyReflector',k,j)
            else:w=[PZ]*n
            orig=[PZ]*n
            for i in range(n):orig[perm[i]]=w[i]
            out.extend(orig);rr.append(residual)
        return dict(status='computed',x_column_major=P.rawlist(out),residual_norm=P.rawlist(rr),counts=c),out,rr,targets
    except Refusal as e:return dict(status='refused',error=e.data,counts=c),None,None,None
def minnorm_model(primary,targets,out):
    A,s,F,tau,perm,r=primary;m,n=A.shape;p=len(targets)
    T=[[value(F[j][i]) if j>=i else Q(0) for j in range(n)]for i in range(r)]
    if not r:ideal=[[Q(0)]*p for j in range(n)]
    else:
        # Independent exact saddle system [I T'; T 0][x,lambda]'=[0,c]'.
        K=[[Q(i==j)for j in range(n)]+[T[k][i]for k in range(r)]for i in range(n)] + [row+[Q(0)]*r for row in T]
        sol=R['gauss_exact'](K,[[Q(0)]*p for j in range(n)]+[[value(targets[j][i])for j in range(p)]for i in range(r)])
        ideal=sol[:n]
    q=[[value(out[j*n+perm[i]])for j in range(p)]for i in range(n)]
    err=max(abs(q[i][j]-ideal[i][j])/max(Q(1),abs(ideal[i][j]))for i in range(n)for j in range(p))
    assert err<=Q(512*max(m,n),1<<53),err
    # Explicit exact model equality and norm-minimality of rational KKT.
    assert all(sum(T[i][k]*ideal[k][j]for k in range(n))==value(targets[j][i])for i in range(r)for j in range(p))
    return dict(max_scaled_model_coefficient_error=R['rat'](err))
def original_exact_metrics(A,B,out,rr,ideal,null):
    m,n=A.shape;p=B.shape[1]
    # Known analytic coefficients are exact rational, not rounded to binary64.
    # Validate all original gradients, nullspace orthogonality, objective excess.
    a=[[value(A.at(i,k))for k in range(n)]for i in range(m)]
    b=[[value(B.at(i,j))for j in range(p)]for i in range(m)]
    assert all(sum(a[i][k]*z[k]for k in range(n))==0 for i in range(m)for z in null)
    assert all(sum(ideal[j][k]*z[k]for k in range(n))==0 for j in range(p)for z in null)
    q=[[value(out[j*n+k])for k in range(n)]for j in range(p)]
    metrics=[]
    for j in range(p):
        res0=[b[i][j]-sum(a[i][k]*ideal[j][k]for k in range(n))for i in range(m)]
        res=[b[i][j]-sum(a[i][k]*q[j][k]for k in range(n))for i in range(m)]
        assert all(sum(a[i][k]*res0[i]for i in range(m))==0 for k in range(n))
        rss0=sum(v*v for v in res0);rss=sum(v*v for v in res)
        assert rss-rss0==sum((res[i]-res0[i])**2 for i in range(m))>=0
        er=max(abs(q[j][k]-ideal[j][k])/max(Q(1),abs(ideal[j][k]))for k in range(n))
        nullerr=max((abs(sum(q[j][k]*z[k]for k in range(n)))/max(Q(1),sum(abs(q[j][k]*z[k])for k in range(n)))for z in null),default=Q(0))
        rrerr=abs(value(rr[j])**2-rss)/(sum(b[i][j]**2 for i in range(m))+rss) if any(b[i][j] for i in range(m)) or rss else Q(0)
        assert max(er,nullerr,rrerr)<=Q(512*max(m,n),1<<53),(er,nullerr,rrerr)
        metrics.append(dict(exact_rss=R['rat'](rss0),objective_excess=R['rat'](rss-rss0),max_scaled_coefficient_error=R['rat'](er),normalized_nullspace_dot=R['rat'](nullerr),residual_norm_square_error=R['rat'](rrerr)))
    return metrics
def run():
    A=AType.owned('A',[[1,1],[0,0]])
    B=Bcols('B',[[1,0],[2,1]])
    pf,st=P.factor(A);sf,ss=secondary(st);g,o,rr,t=solve(st,ss,B)
    print('duplicate',g,sf['permutation'],minnorm_model(st,t,o),original_exact_metrics(A,B,o,rr,[[Q(1,2),Q(1,2)],[Q(1),Q(1)]],[[1,-1]]))
if __name__=='__main__':run()
