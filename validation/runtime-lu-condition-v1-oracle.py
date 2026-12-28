#!/usr/bin/env python3
"""Independent C2 numeric prereg: common frozen Hager arithmetic, C1 LU actions.
No product outputs or implementation loaded. Public synthetic cases only.
Usage: python -I -B validation/runtime-lu-condition-v1-oracle.py validation
"""
from pathlib import Path
from fractions import Fraction as Q
import hashlib,json,sys
from tempfile import TemporaryDirectory
def load(validation,bref=None,c1ref=None):
    global B,L,C,num,raw,value,rn,add,sub,mul,div,zero,finite,MAX,MIN,NZ,ONE
    def load_file(path,sha,name):
        b=Path(path).read_bytes().replace(b'\r\n',b'\n')
        assert hashlib.sha256(b).hexdigest()==sha,name
        ns={'__name__':name};exec(compile(b,str(path),'exec'),ns);return ns
    validation=Path(validation)
    bref=Path(bref)if bref is not None else validation/'runtime-condition-v1-oracle.py'
    c1ref=Path(c1ref)if c1ref is not None else validation/'runtime-normalized-lu-v1-oracle.py'
    B=load_file(bref,'53297a97ccd8d833342c9381fbc0a861c0cd2b39c6a58de85e9caf5fb7f3db9f','spd_independent')
    L=load_file(c1ref,'2b40bacd6f3447506bd9e50558791c58af2e5192afe5a58cc91d50761724f146','lu_independent')
    # The immutable previous helper SHA checks require canonical LF copies
    # when git on Windows checks out scripts with CRLF.
    with TemporaryDirectory(prefix='lu-condition-reference-')as tmp:
        for name in ('runtime-chol-v1-oracle.py','runtime-qr-v1-oracle.py','runtime-factor-v1-oracle.py'):
            (Path(tmp)/name).write_bytes((validation/name).read_bytes().replace(b'\r\n',b'\n'))
        B['load'](tmp)
        L['load'](tmp)
    C=L['C'];num=L['num'];raw=L['raw'];value=L['value'];rn=L['rn'];add=L['add'];sub=L['sub'];mul=L['mul'];div=L['div'];zero=L['zero'];finite=L['finite'];MAX=L['MAX'];MIN=L['MIN'];NZ=L['NZ'];ONE=L['ONE']
    # Transform only independent prior Hager caller, never product code.
    s=Path(bref).read_bytes().replace(b'\r\n',b'\n').decode()
    expr=s[s.index('def estimate(state):'):s.index('def job(',s.index('def estimate(state):'))]
    assert expr.count('A,s,L=state')==1 and expr.count('apply(state,x)')==1
    expr=expr.replace('A,s,L=state','L,piv,s,A=state').replace('apply(state,x)','apply_lu(state,x,role)')
    def apply_lu(state,x,role):
        direction='transpose' if role=='adjoint' else 'inverse'
        t=L['replay'](state,x,direction)
        return [int(w,16) for w in t['scratch']],t
    B['apply_lu']=apply_lu;B['_correct_apply_lu']=apply_lu
    exec(compile(expr,'independent-common-hager','exec'),B)
def qstr(x):return [str(x.numerator),str(x.denominator)]
def qrat(x):return Q(*map(int,x))
def lm(e):
    return value(int(e['mantissa_word'],16))*Q(2)**e['exponent']
def diag(name,vals):return L['diag'](name,vals)
def scaled(a,e,label=None):
    return C.owned(label or a.owner+str(e),[[value(a.at(i,j))*Q(2)**e for j in range(a.shape[1])]for i in range(a.shape[0])])
def affine(a,name,fill=Q(7)):
    n=a.shape[0];r=[[fill for _ in range(n+2)]for _ in range(n+2)]
    for i in range(n):
        for j in range(n):r[n-i][n-j]=value(a.at(i,j))
    ret=C.owned(name,r).slice(1,n+1,n,-1).slice(2,n+1,n,-1)
    assert a.visible()==ret.visible();return ret

def job(label,a,bucket='representative',identity=False,chain_truth=None):
    n=a.shape[0]
    if identity:
        f=L['identity_job'](n)['factor'];state=(a.rows(),list(range(n)),ONE,a)
        t=dict(nonsingular=True,condition=['1','1'],transpose_condition=['1','1'])
        out=dict(label=label,bucket=bucket,A=dict(a.fact(compact=True),recipe='identity-columns'),original_truth=t,factor=f,normalized_truth=t)
    else:
        f,state=L['O']['factor'](a)
        original=[[value(a.at(i,j))for j in range(n)]for i in range(n)]
        t=L['truth'](original) if chain_truth is None else chain_truth
        out=dict(label=label,bucket=bucket,A=a.fact(),original_truth=t,factor=f)
        if state:
            s=state[2]
            normalized=[[value(div(a.at(i,j),s))for j in range(n)]for i in range(n)]
            out['normalized_truth']=L['truth'](normalized)if chain_truth is None else chain_truth
    if state:
        e=B['estimate'](state);out['estimate']=e
        if e['status']=='computed':
            k=lm(e['condition_estimate']);truth=qrat(out['normalized_truth']['condition']);ratio=k/truth
            out['condition_over_normalized_truth']=qstr(ratio)
            out['condition_over_original_truth']=qstr(k/qrat(out['original_truth']['condition']))
            # Independent mathematical requirements, not universal guarantees.
            if bucket=='exact':assert ratio==1,(label,ratio)
            if bucket=='representative':assert truth<=10**8 and Q(1,4)<=ratio<=1+Q(64*n,1<<53)*truth,(label,ratio)
            if bucket=='identity-large':assert abs(ratio-1)<=Q(64*n,1<<53)
        # Compare incorrect adjoint deliberately, using same arithmetic, not tuned against E.
        if bucket in ('transpose-discriminator','challenge'):
            def wrong(state,x,role):
                t=L['replay'](state,x,'inverse')
                return [int(w,16)for w in t['scratch']],t
            B['apply_lu']=wrong
            try:w=B['estimate'](state)
            finally:B['apply_lu']=B['_correct_apply_lu']
            out['wrong_adjoint']=dict(status=w['status'],**{k:w[k]for k in ('condition_estimate','best_witness','main_stop','main_iterations','applications')if k in w})
    return out

def chain(name,n,exps,permute=False,benign=False):
    assert len(exps)==n
    vals=[Q(2)**-k for k in exps];m=n+2 if benign else n
    A=[[Q(0)for j in range(m)]for i in range(m)]
    for i in range(n):
        A[i][i]=vals[i]
        if i+1<n:A[i][i+1]=Q(1)
    if benign:
        A[n][n]=A[n][n+1]=A[n+1][n+1]=Q(1)
    # Independent exact one-norm inverse columns and transpose norm rows
    # of upper bidiagonal; row permutation does not change either induced norm.
    I=[[Q(0)for j in range(m)]for i in range(m)]
    for i in range(n):
        v=Q(1)
        for j in range(i,n):
            v/=vals[j];I[i][j]=v if (j-i)%2==0 else -v
    if benign:I[n][n]=I[n+1][n+1]=Q(1);I[n][n+1]=Q(-1)
    assert all(sum(A[i][k]*I[k][j]for k in range(m))==Q(i==j)for i in range(m)for j in range(m))
    t=dict(nonsingular=True,condition=qstr(L['norm1'](A)*L['norm1'](I)),transpose_condition=qstr(L['norm1'](L['trans'](A))*L['norm1'](L['trans'](I))))
    if permute:A=[A[n-1],*A[:n-1],*A[n:]]
    return C.owned(name,A),t

def cases():
    a4=C.owned('swap4',[[0,2,1,1],[1,0,4,-1],[3,1,1,2],[2,5,0,1]])
    paths=[('swap-rich-4',a4,'transpose-discriminator'),('swap-rich-transpose',C.owned('swap4T',L['trans']([[value(w)for w in r]for r in a4.rows()])),'transpose-discriminator'),
           ('swap-rich-affine',affine(a4,'affine4'),'representative'),('swap-rich-scale-small',scaled(a4,-500),'representative'),('swap-rich-scale-large',scaled(a4,500),'representative'),
           ('scalar-minsub',diag('scalar-min',[raw(MIN)]),'exact'),('scalar-negative',diag('scalar-negative',[-9]),'exact'),
           ('diag-exact-near',diag('diag-near',[1,Q(2)**-46]),'exact'),('diag-threshold-equal',diag('diag-equal',[1,Q(2)**-47]),'factor-refusal'),
           ('diag-threshold-below',diag('diag-below',[1,raw(num(Q(2)**-47)-1)]),'factor-refusal'),('diag-threshold-above',diag('diag-above',[1,raw(num(Q(2)**-47)+1)]),'near-pivot'),
           ('rank2-singular',C.owned('rank2',[[1,2,3],[4,5,6],[7,8,9]]),'factor-refusal'),('zero-factor',diag('zero',[0,0]),'factor-refusal'),
           ('source-erasure',diag('erasure',[raw(MAX),raw(MIN)]),'factor-refusal'),
           ('pivot-tie',C.owned('tie',[[1,1],[-1,2]]),'representative'),
           ('asymmetric-3',C.owned('asym3',[[3,-1,2],[0,4,-2],[2,0,3]]),'representative'),
           ('nonnormal-jordan-small',C.owned('jordan6',[[Q(1,8)if i==j else 1 if j==i+1 else 0 for j in range(6)]for i in range(6)]),'representative')]
    # Deliberate nonsymmetric rank-one challenge; neutral common uniform probe
    # has weak component along an ill-conditioned singular direction.
    v=[1,1,-1,-1,1,1,-1,-1];u=[Q(x)for x in v];u[0]+=Q(1,16);beta=(1-Q(1,8))/sum(x*y for x,y in zip(u,v))
    paths.append(('rank-one-challenge',C.owned('challenge',[[Q(i==j)-beta*u[i]*v[j]for j in range(8)]for i in range(8)]),'challenge'))
    v4=[1,1,-1,-1];u4=[Q(9,8),Q(7,8),Q(-1),Q(-1)];beta4=Q(1,4)-Q(1,32)
    paths.append(('actual-nonsymmetric-underestimate',C.owned('nonsym-underestimate',[[Q(i==j)-beta4*u4[i]*v4[j]for j in range(4)]for i in range(4)]),'challenge'))
    out=[job(*p)for p in paths]
    # Exact scale-invariant rounded actions; compare all result numerics.
    for c in out[2:5]:
        assert {k:v for k,v in c['estimate'].items()if k!='trace'}=={k:v for k,v in out[0]['estimate'].items()if k!='trace'}
    assert out[0]['factor']['pivots']==[2,3,3,3] and qrat(out[0]['original_truth']['condition'])==Q(936,83)
    assert not out[11]['original_truth']['nonsingular'] and out[11]['factor']['reason']=='pivot_threshold'
    assert out[1]['estimate']['best_witness']['index']==3 and out[1]['wrong_adjoint']['best_witness']['index']==0
    assert Q(1,9)<qrat(out[-1]['condition_over_normalized_truth'])<Q(1,7)
    a,t=chain('range-refusal',27,[40]*27);out.append(job('main-range-refusal',a,'range',chain_truth=t))
    a,t=chain('adjoint-range-refusal',26,[40]*10+[39]*16);out.append(job('adjoint-range-refusal',a,'range',chain_truth=t))
    a,t=chain('alternating-range-refusal',26,[40]*9+[39]*17);out.append(job('alternating-range-refusal',a,'range',chain_truth=t))
    assert [x['estimate']['error']['role']for x in out[-3:]]==['forward','adjoint','alternating']
    a,t=chain('scaled-overflow-view',26,[40]*9+[39]*17,True,True);out.append(job('scaled-overflow-view',a,'range',chain_truth=t))
    e=out[-1]['estimate'];assert e['status']=='computed' and e['condition_estimate']['finite_f64_word'] is None and e['condition_estimate']['exponent']==1024
    assert e['reciprocal_condition_estimate']['finite_f64_word'] is not None and e['reciprocal_condition_estimate']['exponent']<=-1024
    for n in (260,261):
        out.append(job('identity-large-'+str(n),diag('identity-'+str(n),[1]*n),'identity-large',identity=True))
    return dict(schema='c2-numeric-pre',cases=out,adjacent_old_factor_cap=dict(n=262,work=L['factor_work'](262,262*262),code='R_A04_WORK_LIMIT'))
if __name__=='__main__':
    load(*sys.argv[1:]);sys.stdout.buffer.write((json.dumps(cases(),sort_keys=True,separators=(',',':'))+'\n').encode())
