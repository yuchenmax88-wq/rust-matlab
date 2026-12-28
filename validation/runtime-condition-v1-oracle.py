#!/usr/bin/env python3
"""Independent A04-04b condition-estimate numerical reference.
No product invocation or output. Prior independent Cholesky oracle pinned.
R2 numerical algorithm approved by root; outer progress/resource oracle separate.
Run python -I -B validation/runtime-condition-v1-oracle.py validation [--small]
Pass --table to emit the compact Rust public fixture.
Synthetic public fixtures only. No production executable or output is loaded.
"""
from fractions import Fraction as Q
import argparse, hashlib, json, pathlib, sys

def load(path):
    global O,C,PZ,NZ,ONE,NEGONE,MIN,MAX,INF,SIGN,num,value,rn,add,sub,mul,div,finite,zero,hexword,raww,rat,absw,neg
    path=pathlib.Path(path)
    p=path/'runtime-chol-v1-oracle.py';raw=p.read_bytes()
    assert hashlib.sha256(raw).hexdigest()=="92d2809e6b823051fc0c2c41feb80c4db8f2630318a8edb10985f187cae4f750"
    O={'__name__':'independent_chol'}
    exec(compile(raw,str(p),'exec'),O)
    O['load_refs'](path/'runtime-qr-v1-oracle.py',path/'runtime-factor-v1-oracle.py')
    C=O['Carrier'];PZ=O['PZ'];NZ=O['NZ'];ONE=O['ONE'];NEGONE=O['NEGONE'];MIN=O['MIN'];MAX=O['MAX'];INF=O['INF'];SIGN=O['SIGN']
    num=O['num'];value=O['value'];rn=O['rn'];add=O['add'];sub=O['sub'];mul=O['mul'];div=O['div'];finite=O['finite'];zero=O['zero']
    hexword=O['hexword'];raww=O['raww'];rat=O['rat'];absw=O['absw'];neg=O['neg']

def power2(e):return Q(2)**e
def sha(b):return hashlib.sha256(b).hexdigest()
def words(v):return [hexword(w) for w in v]
def inc(c,k,n=1):c[k]=c.get(k,0)+n
class Refuse(Exception):
    def __init__(self, **details):self.details=details
def checked(w, op, **kwargs):
    if not finite(w):raise Refuse(operation=op,raw_word=hexword(w),reason='nonfinite',**kwargs)
    return w
def sumrn(v):
    z=PZ
    for w in v:z=checked(add(z,w),'positive_sum')
    return z
def mag(w):
    """Positive finite raw word -> (signed exponent, normal mantissa word)."""
    assert finite(w) and not zero(w) and not w&SIGN
    q=value(w);e=q.numerator.bit_length()-q.denominator.bit_length()
    if q<power2(e):e-=1
    m=rn(q/power2(e));assert ONE<=m<num(2) and value(m)*power2(e)==q
    return e,m
def mag_value(x):
    return value(x[1])*power2(x[0])
def times(x,y):
    e,m=mag(checked(mul(x[1],y[1]),'scaled_product'))
    return x[0]+y[0]+e,m
def divide(x,y):
    e,m=mag(checked(div(x[1],y[1]),'scaled_ratio'))
    return x[0]-y[0]+e,m
def reciprocal(x):
    e,m=mag(checked(div(ONE,x[1]),'scaled_reciprocal'))
    return -x[0]+e,m
def view(x):
    """Single RN to finite nonzero f64; independent rational cross-check."""
    e,m=x
    v=rn(mag_value(x)); sig=(1<<52)|(m&((1<<52)-1))
    if e>1023:word=None
    elif e>=-1022:word=((e+1023)<<52)|(sig-(1<<52))
    else:
        d=-1022-e
        if d>53:word=None
        else:
            q,r=divmod(sig,1<<d);h=1<<(d-1)
            w=q+int(r>h or (r==h and q&1))
            word=w or None
    assert word==(v if finite(v) and not zero(v) else None),(x,word,v)
    return None if word is None else hexword(word)
def field(x):
    return dict(mantissa_word=hexword(x[1]),exponent=x[0],finite_f64_word=view(x))
def norm(v):
    mx=max(map(absw,v))
    if zero(mx):raise Refuse(operation='norm',reason='zero_norm',raw_word=hexword(mx))
    total=sumrn(checked(div(absw(w),mx),'scaled_norm_divide') for w in v)
    return times(mag(mx),mag(total))
def exact_truth(A,kind=None):
    n=A.shape[0]
    if kind=='laplacian':
        a=Q(4 if n>=3 else 3 if n==2 else 2)
        inv=Q((n+1)**2//4,2)
        # The exact inverse entries min(i,j)*(n+1-max(i,j))/(n+1).
        assert all(value(A.at(i,j))==Q(2 if i==j else -1 if abs(i-j)==1 else 0) for i in range(n) for j in range(n))
    elif kind=='diagonal':
        d=[value(A.at(i,i)) for i in range(n)]
        assert all(x>0 for x in d) and all(not value(A.at(i,j)) for j in range(n) for i in range(n) if i!=j)
        a=max(d);inv=1/min(d)
    else:
        status,state=O['exact_ldl'](A)
        if not state:return dict(spd=False,reason=status['reason'])
        a,L,D=state;anorm=max(sum(abs(a[i][j]) for i in range(n)) for j in range(n));invnorm=Q(0)
        for j in range(n):
            y=[]
            for i in range(n):y.append(Q(i==j)-sum(L[i][k]*y[k] for k in range(i)))
            z=[y[i]/D[i] for i in range(n)];x=[Q(0)]*n
            for i in reversed(range(n)):x[i]=z[i]-sum(L[k][i]*x[k] for k in range(i+1,n))
            assert all(sum(a[i][k]*x[k] for k in range(n))==Q(i==j) for i in range(n))
            invnorm=max(invnorm,sum(map(abs,x)))
        a,inv=anorm,invnorm
    k=a*inv;assert k>=1
    return dict(spd=True,norm_a=rat(a),norm_inverse=rat(inv),condition=rat(k),rcond=rat(1/k))
def apply(state,zin):
    """Independent native ordered triangular replay, exact RNE words, attempted prefixes."""
    A,s,L=state;n=A.shape[0];x=zin[:];c={};trace=[]
    def poll(phase,i,k=None):
        inc(c,'polls')
        if n<=8 or (k is not None and (k==256 or k==257)):
            trace.append(dict(phase=phase,row=i,term=k,counts=dict(c),scratch=words(x) if n<=8 else None,scratch_sha256=sha(raww(x))))
    def ar(w,op,phase,i,k=None):
        inc(c,'arithmetic.'+op)
        return checked(w,op,phase=phase,row=i,term=k)
    try:
        for i in range(n):
            poll('ForwardRow',i);z=NZ
            for start in range(0,i,256):
                poll('ForwardDotChunk',i,start)
                for k in range(start,min(i,start+256)):
                    inc(c,'forward_term_reads');inc(c,'forward_x_term_reads')
                    w=ar(mul(L[k][i-k],x[k]),'forward_product','ForwardDotChunk',i,k)
                    z=ar(add(z,w),'forward_add','ForwardDotChunk',i,k);inc(c,'forward_cursor_advances')
            w=ar(sub(x[i],z),'forward_numerator','ForwardRow',i);inc(c,'forward_diagonal_reads')
            x[i]=ar(div(w,L[i][0]),'forward_divide','ForwardRow',i);inc(c,'forward_rows_completed')
        for i in reversed(range(n)):
            poll('BackwardRow',i);z=NZ
            for start in range(i+1,n,256):
                poll('BackwardDotChunk',i,start)
                for k in range(start,min(n,start+256)):
                    inc(c,'backward_term_reads');inc(c,'backward_x_term_reads')
                    w=ar(mul(L[i][k-i],x[k]),'backward_product','BackwardDotChunk',i,k)
                    z=ar(add(z,w),'backward_add','BackwardDotChunk',i,k);inc(c,'backward_cursor_advances')
            w=ar(sub(x[i],z),'backward_numerator','BackwardRow',i);inc(c,'backward_diagonal_reads')
            x[i]=ar(div(w,L[i][0]),'backward_divide','BackwardRow',i);inc(c,'backward_rows_completed')
            if i>0:inc(c,'backward_col_retreats')
        status='computed';error=None
    except Refuse as er:
        status='refused';error=er.details
    q=n*(n-1)//2;C=sum((i+255)//256 for i in range(n));b=(n+255)//256+2
    assert status!='computed' or c.get('polls')==2*n+2*C
    return x,dict(status=status,error=error,input=words(zin),scratch=words(x),scratch_sha256=sha(raww(x)),counts=c,trace=trace,boundary_progress=dict(checked_words=n,boundary_polls=b),reserved_work=20*q+44*n+2*n+2*C+n+b+512+64*n)
def estimate(state):
    A,s,L=state;n=A.shape[0];trace=[];columns=[];best=None;winner=None;seen=[];attempts=0;completed=0;probe_kind='Uniform';basis_index=None
    def inv(x,role,it):
        nonlocal attempts,completed
        attempts+=1;z,t=apply(state,x);trace.append(dict(role=role,iteration=it,**t))
        if t['status']!='computed':raise Refuse(operation='normalized_inverse',reason='native_body',role=role,iteration=it,error=t['error'])
        completed+=1
        return z
    def witness(y,den,role,it):
        nonlocal best,winner
        w=divide(norm(y),mag(den));prev=best
        if best is None or w>best:
            best=w;winner=dict(kind=('Alternating' if role=='alternating' else probe_kind),index=(basis_index if role!='alternating' and probe_kind=='Basis' else None),main_iteration=(None if role=='alternating' else it))
        trace.append(dict(role='witness',iteration=it,witness=role,denominator_word=hexword(den),value=field(w),best=field(best),improved=prev is None or w>prev))
        return prev,w
    try:
        for j in range(n):
            x=[checked(div(A.at(i,j),s),'source_normalize',row=i,column=j) for i in range(n)]
            for i,w in enumerate(x):
                if not zero(A.at(i,j)) and zero(w):raise Refuse(operation='source_normalize',reason='erasure',row=i,column=j,raw_word=hexword(w))
            total=sumrn(map(absw,x))
            if zero(total):raise Refuse(operation='source_norm_max',reason='zero_norm',column=j)
            columns.append(mag(total))
        src=max(columns)
        x=[checked(div(ONE,num(n)),'uniform_probe')]*n;den=sumrn(map(absw,x))
        for it in range(1,6):
            y=inv(x,'forward',it);prev,w=witness(y,den,'ordinary',it)
            if n==1:stop='Scalar';break
            if prev is not None and w<=prev:stop='NoIncrease';break
            if it==5:stop='Limit';break
            signs=[NEGONE if w&SIGN and not zero(w) else ONE for w in y]
            z=inv(signs,'adjoint',it);j=max(range(n),key=lambda i:absw(z[i]));zm=absw(z[j])
            if zero(zm):raise Refuse(operation='stationarity',reason='zero_zmax',iteration=it)
            # Signed sequential score, starting +0.
            score=PZ
            for zi,xi in zip(z,x):
                score=checked(add(score,checked(mul(checked(div(zi,zm),'stationarity_divide'),xi),'stationarity_product')),'stationarity_add')
            trace.append(dict(role='decision',iteration=it,index=j,zmax_word=hexword(zm),score_word=hexword(score),denominator_word=hexword(den),seen=seen[:]))
            if value(score)>=value(den):stop='Stationary';break
            if j in seen:stop='Cycle';break
            seen.append(j);x=[PZ]*n;x[j]=ONE;den=ONE;probe_kind='Basis';basis_index=j
        if n>1:
            a=[checked(add(ONE,checked(div(num(i),num(n-1)),'alternating_divide')),'alternating_add') for i in range(n)]
            x=[neg(w) if i%2 else w for i,w in enumerate(a)];den=sumrn(a);witness(inv(x,'alternating',it),den,'alternating',it)
        raw=times(src,best);floor=Q(1)-Q(64*n,1<<53)
        if mag_value(raw)<floor:raise Refuse(operation='kappa_floor',reason='inconsistent_below_one')
        clamped=mag_value(raw)<1;k=mag(ONE) if clamped else raw
        return dict(status='computed',source_columns=[field(v) for v in columns],source_norm=field(src),inverse_norm_estimate=field(best),raw_condition_estimate=field(raw),condition_estimate=field(k),reciprocal_condition_estimate=field(reciprocal(k)),clamped_to_unity=clamped,best_witness=winner,main_stop=stop,main_iterations=it,applications=completed,hook_calls_started=attempts,trace=trace)
    except Refuse as er:
        return dict(status='refused',error=er.details,applications=completed,hook_calls_started=attempts,trace=trace)
def job(label,A,kind=None,bucket='representative'):
    truth=exact_truth(A,kind);expected,state=O['factor'](A,compact=A.shape[0]>32)
    out=dict(label=label,bucket=bucket,A=A.fact(),truth=truth,factor=expected)
    if state is not None:
        assert truth['spd'];out['estimate']=estimate(state)
        if out['estimate']['status']=='computed':
            e=out['estimate']['condition_estimate'];k=value(int(e['mantissa_word'],16))*power2(e['exponent'])
            true=Q(*map(int,truth['condition']));out['condition_over_truth']=rat(k/true)
    return out
def diagonal(name,x):return C.owned(name,[[x[i] if i==j else 0 for j in range(len(x))] for i in range(len(x))])
def laplacian(name,n):return C.owned(name,[[2 if i==j else -1 if abs(i-j)==1 else 0 for j in range(n)]for i in range(n)])
def challenge(name,k,n=4):
    v=[1,1,-1,-1]*(n//4);b=Q(1,n)-power2(-k)
    return C.owned(name,[[Q(i==j)-b*v[i]*v[j] for j in range(n)]for i in range(n)])
def range_block(name,tiny,last=False):
    a=[[tiny if i==j==0 else 0 if i==0 or j==0 else 1 if i==j else Q(3,4) for j in range(4)]for i in range(4)]
    if last:a=[r[1:]+r[:1] for r in a[1:]+a[:1]]
    return C.owned(name,a)
def public_cases(small=False):
    A=O['baseA']()
    cases=[('scalar-ordinary',diagonal('scalar',[9]),'diagonal','exact'),('minsub-identity',diagonal('minsub',[hexword(MIN)]*3),'diagonal','exact'),('diag-dyadic',diagonal('dyadic',[1,power2(-40),Q(1,2)]),'diagonal','exact'),('existing-base',A,None,'representative'),
           ('base-scale-small',O['p2scale'](A,'base-small',-500),None,'representative'),('base-scale-large',O['p2scale'](A,'base-large',500),None,'representative'),
           ('base-affine-reverse',O['affine_copy'](A,'base-affine',(5,5),18,(-1,-5)),None,'representative'),
           ('pathological-8',challenge('challenge8',8),None,'challenge'),('pathological-12',challenge('challenge12',12),None,'challenge'),('actual-underestimate-8',challenge('underestimate8',6,8),None,'challenge'),
           ('scalar-overflow-view',range_block('range-view',power2(-1023)),None,'range'),
           ('alternating-range-refusal',range_block('alt-range',25*power2(-1028),True),None,'range'),
           ('native-solve-overflow',diagonal('native-range',[1,hexword(MIN)]),'diagonal','range'),
           ('factor-pivot-refusal',C.owned('near-guard',[[1,Q(1)-power2(-52)],[Q(1)-power2(-52),1]]),None,'factor-refusal')]
    if not small:cases += [('laplacian-32',laplacian('lap32',32),'laplacian','analytic'),('identity-second-chunk',diagonal('id260',[1]*260),'diagonal','analytic')]
    return [job(*c) for c in cases]
def rust_word(word):
    return '0x'+word

def rust_opt(value):
    return 'None' if value is None else f'Some({value})'

def rust_record(name, **fields):
    return name+'{'+','.join(k+':'+str(v) for k,v in fields.items())+'}'

def rust_str(s):
    return json.dumps(s,ensure_ascii=True)

def rust_arr(items):
    return '&['+','.join(items)+']'

def rust_mag(m):
    return '('+rust_word(m['mantissa_word'])+','+str(m['exponent'])+','+rust_opt(None if m['finite_f64_word'] is None else rust_word(m['finite_f64_word']))+')'

def rust_count_words(c):
    # Explicit stable field order matching counts_words in integration test.
    names=('owner_scan_words visible_scan_words affine_reads diagonal_checks symmetry_checks normalization_attempts normalized_words diagonal_pivots pivots_completed factor_cells_completed forward_rows_completed backward_rows_completed staged_columns polls source_hash_bytes factor_hash_bytes packed_capacity_bytes x_capacity_bytes output_adopt_scan_words output_adoptions mirror_reads packed_cell_reads packed_cell_writes packed_dot_reads factor_cursor_advances packed_col_advances forward_term_reads backward_term_reads forward_cursor_advances backward_cursor_advances forward_x_term_reads backward_x_term_reads forward_diagonal_reads backward_diagonal_reads backward_col_retreats').split()
    names+=['arithmetic.'+v for v in ('normalize_divide dot_product dot_add cell_subtract diag_ratio diag_sqrt offdiag_divide forward_product forward_add forward_numerator forward_divide backward_product backward_add backward_numerator backward_divide').split()]
    assert set(c)<=set(names)
    return '['+','.join(str(c.get(k,0)) for k in names)+']'

def render_table(cases):
    lines=['// Generated by validation/runtime-condition-v1-oracle.py validation --table.',
           '// Synthetic public data. Explicit raw non-positive-zero words; all omitted words are +0.',
           '#[rustfmt::skip]', 'static CASES: &[Case] = &[']
    for c in cases:
        a,f=c['A'],c['factor'];n=a['shape'][0]
        base=rust_record('Carrier',n=n,parent=str(a['parent_shape']),offset=a['offset_elements'],strides=str(a['strides']),view=str(a['derived']).lower(),nonzero=rust_arr(f'({i},{rust_word(w)})' for i,w in enumerate(a['physical']) if w!='0000000000000000'))
        if f['status']=='refused':
            out='Outcome::FactorRefused('+rust_record('FactorFailure',row=f['row'],col=f['column'],op=rust_str(f['operation']),raw=rust_word(f['raw_word']),scale=rust_word(f['scale_so_far']),threshold=rust_word(f['threshold']))+')'
        else:
            e=c['estimate']; completed=[t for t in e['trace'] if t['role'] in ('forward','adjoint','alternating') and t['status']=='computed']
            sums={}
            for t in completed:
                for k,v in t['counts'].items():sums[k]=sums.get(k,0)+v
            progress=rust_record('Applications',started=e['hook_calls_started'],completed=e['applications'],main=sum(t['role']=='forward' for t in completed),adjoint=sum(t['role']=='adjoint' for t in completed),alternating=sum(t['role']=='alternating' for t in completed),work=sum(t['reserved_work'] for t in completed),body_counts=rust_count_words(sums))
            if e['status']=='computed':
                ratio=Q(*map(int,c['condition_over_truth']))
                if c['bucket']=='exact': assert ratio==1
                if c['bucket']=='representative': assert Q(1,4)<=ratio<=1+Q(64*n,1<<53)
                if c['bucket']=='analytic': assert abs(ratio-1)<=Q(64*n,1<<53)
                # The documented pathological underestimate must stay a counterexample, not be retuned.
                if c['label']=='actual-underestimate-8':assert Q(1,9)<ratio<Q(1,7)
                witness=e['best_witness'];w='ConditionWitnessV1::'+(witness['kind'] if witness['kind']!='Basis' else f'Basis{{index:{witness["index"]}}}')
                outcome='EstimateOutcome::Computed(&'+rust_record('Expected',magnitudes='['+','.join(rust_mag(e[k]) for k in ('source_norm','inverse_norm_estimate','raw_condition_estimate','condition_estimate','reciprocal_condition_estimate'))+']',clamped=str(e['clamped_to_unity']).lower(),witness=w,iteration=rust_opt(witness['main_iteration']),main_stop='ConditionStopV1::'+e['main_stop'],main_iterations=e['main_iterations'])+')'
            else:
                t=e['trace'][-1];d=t['error']; assert d['reason']=='nonfinite'
                role='ConditionRoleV1::'+({'forward':f'Main{{iteration:{t["iteration"]}}}','adjoint':f'Adjoint{{iteration:{t["iteration"]}}}','alternating':'Alternating'}[t['role']])
                outcome='EstimateOutcome::Refused(&'+rust_record('HookFailure',role=role,phase='CholPhaseV1::'+d['phase'],row=d['row'],term=rust_opt(d['term']),operation=rust_str(d['operation']),raw=rust_word(d['raw_word']),counts=rust_count_words(t['counts']))+')'
            out='Outcome::Factored(&'+rust_record('Factored',source=rust_str(f['source_digest']),factor=rust_str(f['factor_digest']),scale=rust_word(f['scale']),threshold=rust_word(f['threshold']),progress=progress,outcome=outcome)+')'
        lines.append('    '+rust_record('Case',label=rust_str(c['label']),carrier=base,outcome=out)+',')
    lines+= ['];','']
    return '\n'.join(lines)

def main():
    from tempfile import TemporaryDirectory
    p=argparse.ArgumentParser()
    p.add_argument('validation_dir',type=pathlib.Path)
    p.add_argument('--small',action='store_true')
    p.add_argument('--table',action='store_true')
    a=p.parse_args()
    # Canonical LF copies preserve immutable helper SHA checks even under
    # a Windows git checkout with CRLF. No helper source is edited.
    with TemporaryDirectory(prefix='condition-reference-') as tmp:
        for name in ('runtime-chol-v1-oracle.py','runtime-qr-v1-oracle.py','runtime-factor-v1-oracle.py'):
            content=(a.validation_dir/name).read_bytes().replace(b'\r\n',b'\n')
            (pathlib.Path(tmp)/name).write_bytes(content)
        load(tmp)
        cases=public_cases(a.small)
    if a.table:
        data=render_table(cases)
    else:
        data=json.dumps(dict(schema='a0404b-numeric-r2',suite='public',cases=cases),sort_keys=True,separators=(',',':'))+'\n'
    sys.stdout.buffer.write(data.encode('utf-8'))
if __name__=='__main__':main()
