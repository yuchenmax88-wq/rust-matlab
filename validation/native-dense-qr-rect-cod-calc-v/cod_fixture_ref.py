from cod_prelim import *
from pathlib import Path
import hashlib
PTH=Path(__file__).parent
def H(b):return b+64*((b+72)//64)
K=S.C
def sec_meta(primary,secondary):
    m,n=primary['shape'];r=primary['numerical_rank']
    if not r:return dict(work=64,polls=1,stored=0,implicit=0)
    # independent virtual source from secondary factor's source as passed by caller
    return None
def sec_digest(pf,sf,raw):
    m,n=pf['shape'];r=pf['numerical_rank'];nr=n*r;mn=m*n
    h=b'NV-A04-QR-COD-T-v1\0'+S.U(m)+S.U(n)+S.U(r)+bytes.fromhex(pf['source_digest'])+bytes.fromhex(pf['factor_digest'])
    assert len(h)==107;sd=hashlib.sha256(h+S.raww(raw)).digest()
    h2=b'NV-A04-QR-CP-Ord-v1\0'+S.U(n)+S.U(r)+S.U(int(sf['scale'],16))+S.U(int(sf['rank_threshold'],16))+sd
    assert len(h2)==84
    fd=hashlib.sha256(h2+S.raww(sf['permutation'])+S.raww(int(w,16)for w in sf['tau'])+S.raww(int(w,16)for w in sf['packed_column_major'])).hexdigest()
    oldwork,oldpoll=S.fp(n,r)
    work=oldwork+(mn-nr)+(K(mn)-K(nr))-H(35+8*nr)+H(107+8*nr)+64
    poll=S.factor_polls(n,r,sf)+K(mn)-K(nr)
    return dict(source_digest=sd.hex(),factor_digest=fd,source_bytes=107+8*nr,factor_bytes=84+8*nr+16*r,work=work,polls=poll,quote_polls=oldpoll+K(mn)-K(nr),stored=2*nr-r*(r-1),implicit=r*(r-1))
def solve_price(m,n,r,p):
    u=r*(r-1)//2;t=lambda d:r*(d-r)+u;j=lambda d:sum(K(i)for i in range(d-r+1,d+1))
    poll=8+K(m*p)+p*(K(m)+r+2*j(m)+2*K(m-r)+1+K(n)+K(r)+r+sum(K(i)for i in range(1,r))+r+2*j(n)+(2*K(n)if r else 0))
    work=m*p+5*m*p+8*m*p+r*p+p*(6*r+9*t(m))+p*(8*(m-r)+4)+5*p+n*p+8*r*p+4*u*p+5*r*p+r*p+p*(6*r+9*t(n))+(7*n*p if r else 0)+n*p+p+1536+64*n+64+poll
    return work,poll
def augment(pf,sf,g):
    m,n=pf['shape'];r=pf['numerical_rank'];p=len(g['residual_norm'])
    z=g['residual_norm'];tau=pf['tau'];t2=sf['tau']if sf else []
    nz=lambda w:int(w,16)&((1<<63)-1)!=0
    polls=8+K(m*p)
    for j in range(p):
        polls+=K(m)+r+sum(2*K(m-i)for i in range(r)if nz(tau[i]))+K(m-r)+(K(m-r)if nz(z[j])else 0)+1+K(n)+K(r)+r+sum(K(i)for i in range(1,r))+r+sum(2*K(n-i)for i in range(r)if nz(t2[i]))+(2*K(n)if r else 0)
    work,pq=solve_price(m,n,r,p);assert polls<=pq
    g.update(work=work,polls=polls,quote_polls=pq,cod_counts=dict(gather_words=r*p,gather_normalize_attempts=r*p,gather_normalized_words=r*p,forward_product=r*(r-1)//2*p,forward_add=r*(r-1)//2*p,forward_numerator=r*p,forward_divide=r*p,forward_rows_completed=r*p,secondary_decisions=r*p,secondary_applications=sum(nz(w)for w in t2)*p,secondary_identity_skips=sum(not nz(w)for w in t2)*p,copy_words=n*p if r else 0,cod_scatter_words=n*p if r else 0))
    return g
def case(label,A,Bs,ideals=None,null=(),model_only=False):
    pf,st=P.factor(A);assert st
    sf,ss=secondary(st);r=st[-1]
    sd=sec_digest(pf,sf,ss[0].visible())if r else sec_meta(pf,sf)
    gs=[]
    for i,B in enumerate(Bs):
        g,o,rr,t=solve(st,ss,B);assert o is not None,g
        g['exact_model']=minnorm_model(st,t,o)
        if ideals is not None:g['original_exact']=original_exact_metrics(A,B,o,rr,ideals[i],null)
        if model_only:g['original_exact_fit_residual']=R['rat'](Q(0));assert rr==[num(1)]
        gs.append(augment(pf,sf,g))
    return dict(label=label,primary=pf,secondary=sf,secondary_exact=sd,solves=gs,inputs=[P.rawlist(A.visible())]+[P.rawlist(B.visible())for B in Bs])
def small():
    yield case('duplicate',AType.owned('A',[[1,1],[0,0]]),[Bcols('B',[[1,0],[2,1]]),Bcols('C',[[-1,2],[-2,-1]])],[[[Q(1,2),Q(1,2)],[Q(1),Q(1)]],[[Q(-1,2),Q(-1,2)],[Q(-1),Q(-1)]]],[[1,-1]])
    A=AType.owned('A',[[3,-3,1,-2],[3,-3,3,12],[-8,8,-3,3],[-2,2,-1,-1]])
    vv=[[-2,2,-1,-1],[1,-1,0,-3]]
    def make(zs):
        ix=[[sum(Q(vv[i][k])*z[i]for i in range(2))for k in range(4)]for z in zs]
        b=Bcols('B',[[sum(value(A.at(i,k))*x[k]for k in range(4))for i in range(4)]for x in ix]);return b,ix
    b,x=make([[1,2],[-1,3]]);c,y=make([[2,-1],[-2,-3]])
    # nullspace basis by free coordinates: v1 dot z=v2 dot z=0.
    null=[[1,1,0,0],[3,0,-7,1]]
    q=case('rank2_secondary_swap',A,[b,c],[x,y],null);assert q['secondary']['permutation']==[1,0];yield q
    A=AType.owned('A',[[2,-3,4,2],[-5,-1,2,2],[0,-2,-5,-4],[1,4,-1,2]])
    xx=[[Q(1),Q(-2),Q(3),Q(4)],[Q(-1),Q(1,2),Q(2),Q(-3)]]
    B=Bcols('B',[[sum(value(A.at(i,k))*x[k]for k in range(4))for i in range(4)]for x in xx])
    q=case('full_rank_secondary_swap',A,[B],[xx],[]);assert q['secondary']['permutation']==[0,2,1,3];yield q
    A=AType.raw_owned('A',(4,3),tuple([PZ,NZ]*6))
    B=Bcols('B',[[3,4,0,0],[-3,0,4,0]])
    yield case('zero_scale',A,[B],[[[Q(0)]*3]*2],[[1,0,0],[0,1,0],[0,0,1]])
    t=Q(3,1<<48);A=AType.owned('A',[[1,0],[0,t],[0,0]])
    yield case('equal_threshold_model',A,[Bcols('B',[[1,1,0]])],model_only=True)
    A=AType.raw_owned('A',(3,2),[num(1),PZ,PZ,PZ,num(t)+1,PZ])
    B=Bcols('B',[[1,value(num(t)+1),0]])
    yield case('above_threshold_full',A,[B],[[[Q(1),Q(1)]],[]][:1],[])
def tall():
    # Cached independent exact rank2 simulation from prior draft, no product values.
    a,b,d,kb,kd=P.tall_inputs();old=json.loads((PTH/'tall-cod-preliminary.json').read_text())
    pf=old['primary'];sf=old['secondary']
    # Rtop T raw values independently reconstruct by old factor math from
    # retained secondary normalized packed? don't reverse rounded values.
    # Original independent primary factor run solely to recover raw T.
    pf2,st=P.factor(a);assert pf2==pf
    _,ss=secondary(st);sd=sec_digest(pf,sf,ss[0].visible())
    return dict(label='tall100000',primary=pf,secondary=sf,secondary_exact=sd,solves=[augment(pf,sf,g)for g in old['solves']],input_patterns=[P.rawlist(v.visible()[j*v.shape[0]+i]for j in range(v.shape[1])for i in range(4))for v in (a,b,d)])
if __name__=='__main__':
    cases=list(small());cases.append(tall())
    for c in cases:print(c['label'],c['secondary_exact'],[(g['work'],g['polls'],g['x_column_major'])for g in c['solves']],flush=True)
    (PTH/'cod-reference.json').write_text(json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n')
