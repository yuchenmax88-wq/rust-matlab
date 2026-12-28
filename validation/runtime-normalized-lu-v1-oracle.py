#!/usr/bin/env python3
"""Independent R1 LU normalized action replay; public synthetic reference.
Source pinned previous public Fraction oracle. No product outputs/imports.
Run python -I -B normalized-lu-reference.py VALIDATION_DIR. Synthetic inputs only.
"""
from fractions import Fraction as Q
from pathlib import Path
import hashlib,json,sys
def load(root):
    global O,C,num,raw,value,rn,add,sub,mul,div,zero,finite,MAX,MIN,PZ,NZ,ONE,NEGONE,SIGN
    p=Path(root)/'runtime-factor-v1-oracle.py'
    b=p.read_bytes().replace(b'\r\n',b'\n')
    assert hashlib.sha256(b).hexdigest()=='650158329ffe81621de62c17edf237ca9deb66b3e109086e14d58095e8b0cf8a'
    O={'__name__':'independent_lu'}
    exec(compile(b,str(p),'exec'),O)
    C=O['Carrier'];num=O['num'];raw=O['hexword'];value=O['value'];rn=O['rn']
    add=O['add'];sub=O['sub'];mul=O['mul'];div=O['div'];zero=O['zero'];finite=O['finite']
    MAX=O['MAX'];MIN=O['MIN'];PZ=O['PZ'];NZ=O['NZ'];ONE=O['ONE'];NEGONE=O['NEGONE'];SIGN=O['SIGN']
def words(xs):return [raw(w) for w in xs]
def qstr(x):return [str(x.numerator),str(x.denominator)]
def qt(xs):return [qstr(x) for x in xs]
def inc(c,k):c[k]=c.get(k,0)+1
class Refusal(Exception):
    def __init__(self,**k):self.data=k

def replay(state,b,direction):
    F,piv,s,A=state;n=len(F);x=list(b);assert len(x)==n
    counts={};trace=[];progress=dict(checked_words=0,boundary_polls=0)
    def snap(event,phase,start=None,row=None,pivot=None,rhs_col=None,term=None):
        if event=='boundary':inc(progress,'boundary_polls')
        else:inc(counts,'polls')
        trace.append(dict(event=event,phase=phase,start=start,row=row,pivot=pivot,rhs_col=rhs_col,term=term,counts=dict(counts),progress=dict(progress),scratch=words(x)if n<=8 else None,scratch_sha256=hashlib.sha256(O['raww'](x)).hexdigest()))
    def op(w,phase,count,name,row,term=None,pivot=None):
        inc(counts,count)
        if not finite(w):
            code={'ForwardPivot':'R_A04_FORWARD_NONFINITE','BackRow':'R_A04_BACK_NONFINITE','UpperTransposeRow':'R_A04_LU_TRANSPOSE_UPPER_NONFINITE','ReverseHistoryPivot':'R_A04_LU_TRANSPOSE_HISTORY_NONFINITE'}[phase]
            raise Refusal(reason='nonfinite',code=code,phase=phase,operation=name,row=row,term=term,pivot=pivot,rhs_col=0,raw_word=raw(w))
        return w
    try:
        snap('boundary','Entry');snap('boundary','Admitted')
        for start in range(0,n,256):
            snap('boundary','InputChunk',start=start)
            for i in range(start,min(n,start+256)):
                inc(progress,'checked_words')
                if not finite(x[i]):
                    raise Refusal(reason='nonfinite_input',code='R_A04_LU_NORMALIZED_INPUT_NONFINITE',phase='InputChunk',word=i,raw_word=raw(x[i]))
        snap('boundary','BeforeBody')
        if direction=='inverse':
            for k,p in enumerate(piv):
                snap('inverse','ForwardPivot',pivot=k,rhs_col=0)
                assert k<=p<n
                if p!=k:x[k],x[p]=x[p],x[k];inc(counts,'forward_row_swaps')
                for i in range(k+1,n):
                    v=op(mul(F[i][k],x[k]),'ForwardPivot','forward_products','rhs_product',i,pivot=k)
                    x[i]=op(sub(x[i],v),'ForwardPivot','forward_subtractions','rhs_subtract',i,pivot=k)
                inc(counts,'forward_pivots_completed')
            for i in reversed(range(n)):
                snap('inverse','BackRow',row=i,rhs_col=0);z=NZ
                for k in range(i+1,n):
                    t=op(mul(F[i][k],x[k]),'BackRow','back_products','back_product',i,k)
                    z=op(add(z,t),'BackRow','back_adds','back_sum',i,k)
                v=op(sub(x[i],z),'BackRow','back_numerator_subtractions','back_numerator',i)
                x[i]=op(div(v,F[i][i]),'BackRow','back_divisions','back_divide',i)
                inc(counts,'back_rows_completed')
        elif direction=='transpose':
            for i in range(n):
                snap('transpose','UpperTransposeRow',row=i,rhs_col=0);z=NZ
                for k in range(i):
                    t=op(mul(F[k][i],x[k]),'UpperTransposeRow','upper_products','transpose_upper_product',i,k)
                    z=op(add(z,t),'UpperTransposeRow','upper_adds','transpose_upper_sum',i,k)
                v=op(sub(x[i],z),'UpperTransposeRow','upper_numerator_subtractions','transpose_upper_numerator',i)
                x[i]=op(div(v,F[i][i]),'UpperTransposeRow','upper_divisions','transpose_upper_divide',i)
                inc(counts,'upper_rows_completed')
            for k in reversed(range(n)):
                snap('transpose','ReverseHistoryPivot',pivot=k,rhs_col=0);p=piv[k]
                inc(counts,'reverse_pivot_reads');assert k<=p<n
                for i in range(k+1,n):
                    v=op(mul(F[i][k],x[i]),'ReverseHistoryPivot','history_products','transpose_history_product',k,i,k)
                    x[k]=op(sub(x[k],v),'ReverseHistoryPivot','history_subtractions','transpose_history_subtract',k,i,k)
                if p!=k:x[k],x[p]=x[p],x[k];inc(counts,'reverse_row_swaps')
                inc(counts,'reverse_pivots_completed')
        else:raise AssertionError(direction)
        error=None
    except Refusal as e:error=e.data
    q=n*(n-1)//2;c=(n+255)//256
    if error is None:
        assert progress==dict(checked_words=n,boundary_polls=c+3)
        swaps=sum(k!=p for k,p in enumerate(piv))
        if direction=='inverse':
            want=dict(forward_pivots_completed=n,forward_row_swaps=swaps,forward_products=q,forward_subtractions=q,back_products=q,back_adds=q,back_numerator_subtractions=n,back_divisions=n,back_rows_completed=n,polls=2*n)
        else:
            want=dict(upper_products=q,upper_adds=q,upper_numerator_subtractions=n,upper_divisions=n,upper_rows_completed=n,reverse_pivot_reads=n,history_products=q,history_subtractions=q,reverse_row_swaps=swaps,reverse_pivots_completed=n,polls=2*n)
        assert counts=={k:v for k,v in want.items()if v}
    return dict(direction=direction,input=words(b),scratch=words(x),scratch_sha256=hashlib.sha256(O['raww'](x)).hexdigest(),counts=counts,boundary_progress=progress,reserved_work=32*q+102*n+c+1027,trace=trace,status='refused' if error else 'computed',error=error)

def exact_solve(A,b):
    # Independent rational Gauss-Jordan, first nonzero pivot.
    n=len(A);F=[r[:]+[w] for r,w in zip(A,b)]
    for k in range(n):
        p=next((i for i in range(k,n) if F[i][k]),None)
        if p is None:return None
        F[k],F[p]=F[p],F[k];d=F[k][k];F[k]=[w/d for w in F[k]]
        for i in range(n):
            if i==k:continue
            t=F[i][k];F[i]=[v-t*w for v,w in zip(F[i],F[k])]
    x=[r[-1] for r in F]
    assert all(sum(v*w for v,w in zip(r,x))==t for r,t in zip(A,b))
    return x
def trans(A):return [list(c) for c in zip(*A)]
def norm1(A):return max(sum(map(abs,col)) for col in zip(*A))
def truth(A):
    # Exact condition of the supplied rational f64 carrier, separate from RN(A/s).
    n=len(A);cols=[exact_solve(A,[Q(i==j)for i in range(n)])for j in range(n)]
    if any(x is None for x in cols):return dict(nonsingular=False)
    I=trans(cols);return dict(nonsingular=True,condition=qstr(norm1(A)*norm1(I)),transpose_condition=qstr(norm1(trans(A))*norm1(trans(I))))
def diag(name,d):return C.owned(name,[[d[i] if i==j else 0 for j in range(len(d))]for i in range(len(d))])
def process(fixtures):
    out=[]
    for label,a,bs in fixtures:
        n=a.shape[0];original=[[value(a.at(i,j))for j in range(n)]for i in range(n)]
        f,state=O['factor'](a)
        r=dict(label=label,A=a.fact(),truth_original=truth(original),factor=f,actions=[])
        if state:
            _,piv,s,_=state;normalized=[[value(div(a.at(i,j),s))for j in range(n)]for i in range(n)];r['truth_normalized']=truth(normalized)
            for b in bs:
                b=list(map(num,b))
                for d in ('inverse','transpose'):
                    q=replay(state,b,d);m=normalized if d=='inverse' else trans(normalized)
                    if all(map(finite,b)):
                        exact=exact_solve(m,list(map(value,b)))
                        q['exact_normalized_solution']=None if exact is None else qt(exact)
                        if exact is not None and q['status']=='computed':
                            obtained=list(map(value,map(lambda w:int(w,16),q['scratch'])))
                            q['max_scaled_forward_error']=qstr(max(abs(x-y)/max(Q(1),abs(y))for x,y in zip(obtained,exact)))
                            q['residual_max']=qstr(max(abs(sum(v*w for v,w in zip(row,obtained))-value(bi))for row,bi in zip(m,b)))
                    r['actions'].append(q)
            if label=='swap-rich-4':
                b4=[1,-2,3,1]
                assert piv==[2,3,3,3]
                assert exact_solve(original,list(map(Q,b4)))==[Q(x,83)for x in [11,-12,-14,121]]
                assert exact_solve(trans(original),list(map(Q,b4)))==[Q(x,83)for x in [58,32,63,-69]]
                u=list(map(Q,b4));v=list(map(Q,[1,0,-1,2]));x=exact_solve(normalized,u);y=exact_solve(trans(normalized),v)
                assert sum(i*j for i,j in zip(v,x))==sum(i*j for i,j in zip(y,u))
        if label=='rank2-singular':assert not r['truth_original']['nonsingular'] and state is None and f['reason']=='pivot_threshold'
        out.append(r)
    return out
def factor_work(n,physical):
    N=n*n;q=n*(n-1)//2;t=n*(n-1)*(2*n-1)//6
    h=lambda x:x+64*((x+9+63)//64)
    return physical+2*N+5*N+3*q+4*n+3*(q+n)+5*q+5*t+q+n+t+16*N+1024+h(24+8*N)+h(68+8*n+8*N)+3+4*n+q+(physical+255)//256

def identity_job(n):
    # Analytic exact identity: all operands/updates are exactly 0 or 1;
    # same immutable prior digest encoding, no cubic Fraction factor replay.
    a=diag('identity-'+str(n),[1]*n)
    F=a.rows();piv=list(range(n));scale=ONE;N=n*n;q=n*(n-1)//2;t=n*(n-1)*(2*n-1)//6
    counts=dict(full_source_scan_words=N,source_visible_scale_words=N,normalization_attempts=N,normalized_coefficients=N,pivot_search_comparisons=q,pivots_completed=n,pivot_active_growth_checks=q+n,pivot_suffix_swaps=0,multiplier_divisions=q,coefficient_products=t,coefficient_subtractions=t,coefficient_growth_checks=t)
    pack=tuple(w for row in F for w in row);src=O['identity_source'](n,a);rw=O['raww']
    f=dict(status='computed',n=n,scale_raw=raw(ONE),eps_raw=raw(rn(Q(n,1<<48))),source_digest=src.hex(),factor_digest=O['identity_factor'](n,scale,src,piv,pack),packed_row_major_sha256=hashlib.sha256(rw(pack)).hexdigest(),pivot_tape_sha256=hashlib.sha256(b''.join(O['u64'](p)for p in piv)).hexdigest(),pivots=piv,counts=counts,source_retained_full_bytes=8*N,packed_bytes=8*N,pivot_bytes=8*n,factor_numeric_resident_bytes=8*(2*N+n),source_hash_bytes=24+8*N,factor_hash_bytes=68+8*n+8*N)
    # Include both directions in real second chunk; nonfinite at physical
    # scratch word 256 proves attempted check count and untouched scratch.
    x=[num(1 if i%3==0 else -2 if i%3==1 else raw(NZ))for i in range(n)]
    bad=x[:];bad[256]=int('7ff80000000000a4',16)
    actions=[replay((F,piv,scale,a),b,d)for b in (x,bad)for d in ('inverse','transpose')]
    return dict(label='identity-chunk-'+str(n),A=dict(a.fact(compact=True),recipe='identity-columns'),factor=f,truth_original=dict(nonsingular=True,condition=['1','1'],transpose_condition=['1','1']),truth_normalized=dict(nonsingular=True,condition=['1','1'],transpose_condition=['1','1']),actions=actions,old_factor_work=factor_work(n,N))

def cases():
    A4=C.owned('swap4',[[0,2,1,1],[1,0,4,-1],[3,1,1,2],[2,5,0,1]])
    b4=[1,-2,3,1]
    # Same A4 logical matrix carried through reversed axes of a larger owner.
    R=[[Q(7)for j in range(6)]for i in range(6)]
    for i in range(4):
        for j in range(4):R[4-i][4-j]=value(A4.at(i,j))
    reverse=C.owned('reverse-parent',R).slice(1,5,4,-1).slice(2,5,4,-1)
    assert reverse.visible()==A4.visible()
    def scale(a,e):return C.owned(a.owner+str(e),[[value(a.at(i,j))*Q(2)**e for j in range(a.shape[1])]for i in range(a.shape[0])])
    fixtures=[
      ('swap-rich-4',A4,[b4,[1,0,-1,2]]),('swap-rich-transpose',C.owned('swap4T',trans([[value(w)for w in r]for r in A4.rows()])),[b4]),
      ('swap-rich-affine',reverse,[b4]),('swap-rich-small-scale',scale(A4,-500),[b4]),('swap-rich-large-scale',scale(A4,500),[b4]),
      ('scalar-signed-zero',diag('scalar',[-3]),[['0000000000000000'],['8000000000000000'],[1],[-1]]),
      ('scalar-minsubnormal',diag('scalar-min',[raw(MIN)]),[[1],[raw(MIN)],[raw(NZ)]]),
      ('pivot-tie-lowest',C.owned('tie',[[1,1],[-1,2]]),[[1,-2]]),
      ('strict-pivot-guard-pass',diag('threshold-pass',[1,Q(2)**-46]),[[1,1],[raw(MAX),raw(MAX)]]),
      ('strict-pivot-guard-equal',diag('threshold-equal',[1,Q(2)**-47]),[]),
      ('strict-pivot-guard-below',diag('threshold-below',[1,raw(num(Q(2)**-47)-1)]),[]),
      ('strict-pivot-guard-above',diag('threshold-above',[1,raw(num(Q(2)**-47)+1)]),[[1,1]]),
      ('rank2-singular',C.owned('rank2',[[1,2,3],[4,5,6],[7,8,9]]),[]),
      ('zero-factor',diag('zero',[0,0]),[]),
      ('source-normalization-erasure',diag('erasure',[raw(MAX),raw(MIN)]),[]),
      ('forward-and-history-overflow',C.owned('lower',[[1,0],[-1,1]]),[[raw(MAX),raw(MAX)],[1,2]]),
      ('transpose-upper-overflow',C.owned('upper',[[1,-1],[0,1]]),[[raw(MAX),raw(MAX)],[1,2]]),
      ('permitted-product-underflow',C.owned('half',[[1,0],[Q(1,2),1]]),[[raw(MIN),raw(NZ)],[raw(NZ),raw(MIN)]]),
      ('all-zero-rounded-action',C.owned('rounded-zero',[[1,1],[-1,1]]),[[0,raw(MIN)]]),
      ('transient-history-overflow',C.owned('transient',[[1,0,0],[-1,1,0],[1,0,1]]),[[raw(MAX),raw(MAX),raw(MAX)]]),
      ('nonnormal-jordan',C.owned('jordan',[[Q(1,8) if i==j else 1 if j==i+1 else 0 for j in range(6)]for i in range(6)]),[[1,-1,1,-1,1,-1]]),
      ('scratch-nonfinite',diag('scratch',[1,1]),[['7ff8000000000042',1],[1,'fff0000000000000']]),
    ]
    out=process(fixtures)
    # Legacy all-forward-before-any-back ordering discriminator.
    a=C.owned('multi-stage',[[1,0],[-1,Q(2)**-46]])
    f,state=O['factor'](a); assert state is not None
    b=C.owned('multi-stage-rhs',[[0,raw(MAX)],[raw(MAX),raw(MAX)]])
    legacy=O['solve'](state,b,all_forward=True);invalid=O['solve'](state,b,all_forward=False)
    assert legacy['phase']=='ForwardPivot' and legacy['column']==1 and invalid['phase']=='BackRow' and invalid['column']==0
    discriminator=dict(A=a.fact(),B=b.fact(),factor=f,legacy=legacy,wrong_col_interleave=invalid)
    # Genuine shared backing and reverse multi-RHS: normalized old source
    # and physical RHS share one immutable owner, no duplicated charge.
    a=C.owned('shared-swap4-rhs',[[0,2,1,1],[1,0,4,-1],[3,1,1,2],[2,5,0,1]])
    f,state=O['factor'](a)
    b=a.slice(1,4,4,-1).slice(2,4,2,-2)
    shared=O['solve'](state,b)
    assert shared['status']=='computed' and shared['rhs_owner_shared_with_retained_a']
    bad=C.owned('hidden-nan-rhs',[[1,2,'7ff800000000002a'],[2,3,0],[3,4,0],[4,5,0]])
    bbad=bad.slice(2,1,2,1)
    assert all(finite(w)for w in bbad.visible())
    hidden=O['solve'](state,bbad)
    assert hidden['status']=='refused' and hidden['reason']=='nonfinite_input'
    out.extend(identity_job(n) for n in (260,261))
    assert factor_work(261,261*261)<=40_000_000<factor_work(262,262*262)
    cap=diag("identity-262-cap",[1]*262)
    return dict(schema="normalized-lu-r1",cases=out,adjacent_old_factor_cap=dict(A=dict(cap.fact(compact=True),recipe='identity-columns'),work=factor_work(262,262*262),code="R_A04_WORK_LIMIT"),legacy_order_discriminator=discriminator,
                legacy_shared=dict(A=a.fact(),B=b.fact(),factor=f,solve=shared),
                legacy_hidden_nan=dict(A=a.fact(),B=bbad.fact(),factor=f,solve=hidden))
if __name__=='__main__':
    load(sys.argv[1]);sys.stdout.buffer.write((json.dumps(cases(),sort_keys=True,separators=(',',':'))+'\n').encode('utf-8'))
