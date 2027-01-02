#!/usr/bin/env python3
"""N7a2 independent exact CLI sparse LU scorer and reproducible input generators."""
import argparse,hashlib,json,math,struct,subprocess,time
from fractions import Fraction as Q
from pathlib import Path
U=lambda n:struct.pack('<Q',n)
F=lambda x:struct.pack('<d',float(x))
B=lambda x:struct.pack('>d',float(x)).hex()
H=lambda x:hashlib.sha256(x).hexdigest()
def unique(pairs):
    d={}
    for k,v in pairs:
        assert k not in d,('duplicate JSON',k);d[k]=v
    return d
def invalid(x):raise AssertionError(('invalid JSON',x))
def csc(rows,cols,p,idx,v):
    assert len(p)==cols+1 and p[-1]==len(idx)==len(v)
    return b'NVCSC001'+U(rows)+U(cols)+U(len(idx))+b''.join(map(U,p+idx))+b''.join(map(F,v))
def mat(a):
    r=len(a);c=len(a[0]);p=[0];idx=[];v=[]
    for j in range(c):
        for i in range(r):
            if a[i][j]!=0:idx.append(i);v.append(a[i][j])
        p.append(len(v))
    return csc(r,c,p,idx,v)
def dense(x):return b'NVDENSE1'+U(len(x))+U(1)+b''.join(map(F,x))
def array(x,shape):return b'NVARRAY1'+bytes([len(shape)])+bytes(7)+b''.join(map(U,shape))+b''.join(map(F,x))
def rhs(a,x):
    return [sum((Q(v)*Q(w) for v,w in zip(row,x)),Q(0)) for row in a]
def fac(name,a,slots,p,s):return f'{name}=csc_lu({a},{slots},{p},{s});'
def sol(name,a,f,b,d,t):return f'{name}=csc_solve({a},{f},{b},{d},{t});'
def expected_factor(a,slots,p,s,fill):
    r,c,z=struct.unpack_from('<QQQ',a,8);assert r==c>0
    return dict(n=r,z=z,slots=slots,p=p,s=s,fill=fill)
def policy(d,t):return dict(audit=['rounded_componentwise','exact_componentwise'][d],relative_tolerance_bits=B(float(t)))
def good(label,source,inputs,result,want,op,add=0,stream=False):
    return dict(label=label,source=source,inputs=inputs,result=result,want=want,operations=op,add=add,stream=stream)
def bad(label,source,inputs,detail,stream=False,result='out',flags=None):
    return dict(label=label,source=source,inputs=inputs,result=result,error=detail,stream=stream,flags=flags or [])
def factor_op(meta,source='A'):return dict(kind='factor',meta=meta,source=source)
def solve_op(f,b,d,t,ratio=Q(0)):return dict(kind='solve',f=f,b=b,policy=policy(d,t),ratio=ratio)
def one(label,A,x,slots,p=1,s=0,d=1,t='0',fill=0,ratio=Q(0),rhs_override=None):
    a=mat(A);b=rhs(A,x) if rhs_override is None else rhs_override
    return good(label,fac('F','A',slots,p,s)+sol('out','A','F','b',d,t)+'\n',[('A','A.csc',a),('b','b.dense',dense(b))],'out',x,[factor_op(expected_factor(a,slots,p,s,fill)),solve_op(0,'b',d,t,ratio)])
def pair(label,a,b,c,x,y,slots,p=1,s=0,d=1,t='0',fill=0,result='out',stream=False,same_path=False):
    source=fac('F','A',slots,p,s)+'G=F;'+('' if same_path else 'A2=A;')+sol('x','A2','G','b',d,t)+sol('y','A','F','c',d,t)+'out=x+y;\n'
    inputs=[('A','A.csc',a),('b','b.dense',dense(b)),('c','c.dense',dense(c))]
    if same_path:inputs.append(('A2','A.csc',a))
    w={'x':x,'y':y,'out':[i+j for i,j in zip(x,y)]}[result]
    return good(label,source,inputs,result,w,[factor_op(expected_factor(a,slots,p,s,fill)),solve_op(0,'b',d,t),solve_op(0,'c',d,t)],add=len(x),stream=stream)
def lower(operation,stage,code,kind='input',factor_calls=0,solve_calls=0,**details):
    return dict(outer='R_NATIVE_CSC_LU',operation=operation,stage=stage,kind=kind,code=code,factor_calls=factor_calls,solve_calls=solve_calls,**details)
def cases(scale):
    A=[[1,2],[1,1]];a=mat(A);x=[1,1];y=[2,-1];b=rhs(A,x);c=rhs(A,y)
    assert b==[3,2] and c==[0,1]
    for p in (0,1):
        for d in (0,1):
            yield pair(f'pair_p{p}_d{d}',a,b,c,x,y,4,p=p,d=d)
    yield pair('selected_x',a,b,c,x,y,4,result='x')
    yield pair('selected_y',a,b,c,x,y,4,result='y')
    yield pair('same_path_alias',a,b,c,x,y,4,same_path=True)
    yield pair('stream_pair',a,b,c,x,y,4,stream=True)
    compose=good('solve_then_actual_spmv',fac('F','A',4,1,0)+sol('x','A','F','b',1,'0')+'Y=spmv(A,x);out=Y+b;\n',[('A','A.csc',a),('b','b.dense',dense(b))],'out',[2*i for i in b],[factor_op(expected_factor(a,4,1,0,0)),solve_op(0,'b',1,'0')],add=2)
    compose['spmv']=(2,2,4);yield compose
    # Two actual factors live simultaneously; cross-use in reverse order.
    yield good('two_factors',fac('F','A',4,1,0)+fac('G','A',4,0,0)+sol('x','A','G','b',1,'0')+sol('y','A','F','c',1,'0')+'out=x+y;\n',[('A','A.csc',a),('b','b.dense',dense(b)),('c','c.dense',dense(c))],'out',[3,0],[factor_op(expected_factor(a,4,1,0,0)),factor_op(expected_factor(a,4,0,0,0)),solve_op(1,'b',1,'0'),solve_op(0,'c',1,'0')],add=2)
    for p in (0,1):yield one(f'row_swap_p{p}',[[0,2],[1,1]],[1,1],3,p=p)
    TF=[[1,0,1],[1,1,0],[0,1,0]];ta=mat(TF);tx=[2,-1,3];ty=[-1,2,-2]
    assert rhs(TF,tx)==[5,1,-1] and rhs(TF,ty)==[-3,1,2]
    for p in (0,1):
        yield pair(f'two_fill_p{p}',ta,rhs(TF,tx),rhs(TF,ty),tx,ty,7,p=p,fill=2)
        for cap in (5,6):
            yield bad(f'fill_short_{p}_{cap}',fac('F','A',cap,p,0)+sol('out','A','F','b',1,'0'),[('A','A.csc',ta),('b','b.dense',dense(rhs(TF,tx)))],lower('factor','insert_fill','fill_limit',need=cap+1,cap=cap,row=cap-4,column=2,fill=cap-5),stream=True)
    for slots in ('4','10'):
        yield bad('invalid_known_fill_'+slots,fac('F','A',slots,1,0)+sol('out','A','F','b',1,'0'),[('A','A.csc',ta),('b','b.dense',dense(rhs(TF,tx)))],dict(outer='R_NATIVE_CSC_LU_CAPACITY',pre=True))
    L=Q(2)**600;S=Q(2)**-600
    yield one('exact_row_scaled',[[L,2*L],[S,S]],[1,1],4,s=1)
    for name,aa,code in [('singular',[[1,2],[1,2]],'singular_zero_column'),('unproven',[[3,3],[1,1]],'unproven_pivot')]:
        av=mat(aa);iv=[('A','A.csc',av),('b','b.dense',dense([1,1]))]
        for p in (0,1):
            want=code if p else 'numerical_pivot_unavailable'
            yield bad(f'{name}_p{p}',fac('F','A',4,p,0)+sol('out','A','F','b',1,'0'),iv,lower('factor','pivot_scan',want,kind='numeric',column=1,pivots=1))
    # RN(1/3) is an exactly represented binary64; actual original residual
    # 1-3*RN(1/3)=2^-54. Componentwise denominator 2-2^-54.
    q=Q(float(Q(1,3)));ratio=abs(Q(1)-3*q)/(1+3*q)
    assert ratio==Q(1,(1<<55)-1) and B(q)=='3fd5555555555555'
    yield one('scalar_rounded_zero',[[3]],[q],1,d=0,ratio=Q(0),rhs_override=[1])
    yield one('scalar_exact_accept',[[3]],[q],1,d=1,t=str(2.**-54),ratio=ratio,rhs_override=[1])
    for tol in ('0',str(2.**-55)):
        yield bad('scalar_exact_refuse_'+tol.replace('.','_'),fac('F','A',1,1,0)+sol('out','A','F','b',1,tol),[('A','A.csc',mat([[3]])),('b','b.dense',dense([1]))],lower('solve','audit_rows',None,kind='residual',factor_calls=1,row=0,ratio=ratio,tol=tol),stream=True)
    inputs=[('A','A.csc',a),('A2','A2.csc',a),('b','b.dense',dense(b)),('c','c.dense',dense(c))]
    yield bad('wrong_source_equal_bytes',fac('F','A',4,1,0)+sol('out','A2','F','b',1,'0'),inputs,lower('solve','bind','wrong_source',factor_calls=1,authorized=0),stream=True)
    yield bad('wrong_source_after_valid_solve',fac('F','A',4,1,0)+sol('x','A','F','b',1,'0')+sol('out','A2','F','c',1,'0'),inputs,lower('solve','bind','wrong_source',factor_calls=1,solve_calls=1,authorized=0),stream=True)
    basic=[('A','A.csc',a),('b','b.dense',dense(b))]
    for name,source in [
        ('bad_profile',fac('F','A','4','2','0')+sol('out','A','F','b','1','0')),
        ('bad_scaling',fac('F','A','4','1','2')+sol('out','A','F','b','1','0')),
        ('bad_audit',fac('F','A','4','1','0')+sol('out','A','F','b','2','0')),
        ('bad_tolerance_negative',fac('F','A','4','1','0')+sol('out','A','F','b','1','-0.1')),
        ('bad_tolerance_gt1',fac('F','A','4','1','0')+sol('out','A','F','b','1','1.1')),
        ('bad_fill_decimal',fac('F','A','4.0','1','0')+sol('out','A','F','b','1','0')),
        ('bad_fill_overflow',fac('F','A','18446744073709551616','1','0')+sol('out','A','F','b','1','0')),
        ('nonliteral_fill',fac('F','A','b','1','0')+sol('out','A','F','b','1','0')),
        ('nonliteral_audit',fac('F','A','4','1','0')+sol('out','A','F','b','b','0')),
    ]:
        yield bad(name,source,basic,dict(outer='R_NATIVE_CSC_LU_POLICY',pre=True))
    for label,source,inputs_,result in [
        ('zero_order',fac('F','A',0,1,0)+sol('out','A','F','b',1,'0'),[('A','A.csc',csc(0,0,[0],[],[])),('b','b.array',array([],[0,1]))],'out'),
        ('nonsquare',fac('F','A',4,1,0)+sol('out','A','F','b',1,'0'),[('A','A.csc',mat([[1,2,3],[1,1,1]])),('b','b.dense',dense(b))],'out'),
        ('wrong_rhs_length',fac('F','A',4,1,0)+sol('out','A','F','b',1,'0'),[('A','A.csc',a),('b','b.dense',dense([1]))],'out'),
        ('wrong_rhs_row',fac('F','A',4,1,0)+sol('out','A','F','b',1,'0'),[('A','A.csc',a),('b','b.array',array(b,[1,2]))],'out'),
        ('dense_factor',fac('F','b',4,1,0)+sol('out','A','F','b',1,'0'),basic,'out'),
        ('nonfactor',sol('out','A','A','b',1,'0'),basic,'out'),
        ('opaque_select',fac('F','A',4,1,0),basic,'F'),
        ('opaque_add',fac('F','A',4,1,0)+'out=F+F;',basic,'out'),
        ('opaque_spmv',fac('F','A',4,1,0)+'out=spmv(F,b);',basic,'out'),
        ('opaque_index',fac('F','A',4,1,0)+'out=F(:,1);',basic,'out'),
        ('structured_scope','if lt(0,1);'+fac('F','A',4,1,0)+'out=b;else;'+fac('F','A',4,1,0)+'out=b;end',basic,'out'),
    ]:
        yield bad(label,source,inputs_,dict(outer='scope',pre=True),result=result,stream=label=='opaque_select')
    yield bad('fast_scope',fac('F','A',4,1,0)+sol('out','A','F','b',1,'0'),basic,dict(outer='R_NATIVE_CSC_SCOPE',pre=True),flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'])
    repl=bad('persistent_scope','',basic,dict(outer='R_NATIVE_CSC_SCOPE',pre=True));repl['repl']=True;yield repl
    if scale:
        n=100000;blocks=n//2;p=[0];rr=[];vv=[]
        for col in range(n):
            i=col//2;r=2*i
            if col%2==0 and r:rr.append(r-2);vv.append(Q(1,4))
            rr.extend([r,r+1]);vv.extend([1,1] if col%2==0 else [2,1]);p.append(len(rr))
        z=249999;assert len(rr)==z
        aa=csc(n,n,p,rr,vv)
        xx=[q for i in range(blocks) for q in (i%7-3,i%5-2)]
        yy=[q for i in range(blocks) for q in (i%11-5,2-i%3)]
        def exact_b(q):
            return [v for i in range(blocks) for v in (Q(q[2*i])+2*Q(q[2*i+1])+(Q(q[2*i+2],4) if i+1<blocks else 0),Q(q[2*i])+Q(q[2*i+1]))]
        bb=exact_b(xx);cc=exact_b(yy)
        for q,w in ((xx,bb),(yy,cc)):
            acc=[Q(0)]*n
            for col in range(n):
                for k in range(p[col],p[col+1]):acc[rr[k]]+=Q(vv[k])*q[col]
            assert acc==w
        trial=pair('true_connected_100000',aa,bb,cc,xx,yy,299998,p=1,d=1,fill=49999,stream=True)
        # The Fraction oracle proves every magnitude, but cannot represent
        # IEEE signed zero. Natural row pivots for each exact 2x2 block
        # are +1 and -1. Forward/backward cancellation of equal dyadic
        # terms yields +0 under round-to-nearest-even; the final division
        # changes its sign only on the odd (-1 pivot) coordinate. Adding
        # two negative zeros preserves -0; opposite-sign zeros or exact
        # cancellation of nonzero terms gives +0. Derive both actual
        # solution signs from the manufactured mathematical inputs.
        sx=[-0.0 if i%2 and v==0 else float(v) for i,v in enumerate(xx)]
        sy=[-0.0 if i%2 and v==0 else float(v) for i,v in enumerate(yy)]
        signed=[a+b for a,b in zip(sx,sy)]
        assert signed==trial['want']  # No mathematical value changed.
        negative_zero=[i for i,v in enumerate(signed) if B(v)=='8000000000000000']
        assert negative_zero==[2*i+1 for i in range(blocks) if i%15==2]
        trial['want']=signed
        yield trial

def owner(x):
    assert set(x)=={'slot','generation'} and all(type(i)==int and i>=0 for i in x.values()),x
    return (x['slot'],x['generation'])
def work(w):
    assert set(w)=={'prepaid','authorized','unused','actions','refills','barriers'},w
    assert all(type(v)==int and v>=0 for v in w.values()),w
    assert w['prepaid']==w['authorized']+w['unused'] and w['unused']<4096,w
    return w['prepaid']
def bound(v):
    assert set(v)=={'row','numerator_mantissa','denominator_mantissa','numerator_exponent','denominator_exponent'},v
    assert v['row']==0,v
    a,b=v['numerator_mantissa'],v['denominator_mantissa']
    assert a>=0 and b>=0,v
    if a==0:return Q(0)
    assert (1<<52)<=a<(1<<53) and (1<<52)<=b<(1<<53),v
    shift=v['numerator_exponent']-v['denominator_exponent']
    # Binary64 original residual bounds in this specific scalar oracle can
    # never need arbitrary exponent shifts. Reject impossible values rather
    # than allocating a hostile huge integer.
    assert -100<=shift<=100,v
    return Q(a,b)*Q(2)**shift
def audit(g,pol,ratio):
    if pol['audit']=='rounded_componentwise':
        assert g==dict(kind='rounded',row=0,ratio_bits=B(ratio)),g
    else:
        assert set(g)=={'kind','lower','upper'} and g['kind']=='exact',g
        lo,hi=bound(g['lower']),bound(g['upper'])
        assert lo<=ratio<=hi,(g,ratio)
        if ratio==0:assert lo==hi==0,g
        else:assert lo>0 and hi>0,g
def actual_cap(g,ls,nullable=False):
    assert g['lengths']==ls and g['requested_bytes']==[8*i for i in ls],(g,ls)
    vals=g['actual_capacity_bytes'];assert len(vals)==len(ls),g
    for v,n in zip(vals,ls):
        if nullable and not n:assert v is None,g
        else:assert type(v)==int and v>=8*n and v%8==0,g
    return vals
def check_source(receipt,inputs):
    bypath={}
    for name,path,raw in inputs:
        if path in bypath:
            assert bypath[path][0]==raw;bypath[path][1].append(name)
        else:bypath[path]=[raw,[name]]
    source_metas=[];owners=0;ingress=payload=0
    for raw,names in bypath.values():
        if raw[:8]==b'NVCSC001':
            r,c,z=struct.unpack_from('<QQQ',raw,8);storage=[8*(c+1),8*z,8*z];vw=2*(c+1)+c+4*z
            source_metas.append(dict(names=sorted(names),shape=[r,c],nnz=z,validation_work=vw,storage=storage))
            owners+=3;ingress+=2*(c+1)+5*z+vw;payload+=sum(storage)
        else:
            n=(len(raw)-24)//8 if raw[:8]==b'NVDENSE1' else (len(raw)-16-8*raw[8])//8
            owners+=1;ingress+=3*n;payload+=8*n
    assert receipt['input_owners']==owners,receipt
    source_metas.sort(key=lambda x:x['names'][0])
    assert len(receipt['csc_sources'])==len(source_metas),receipt
    result={};ids=set()
    for s,m in zip(receipt['csc_sources'],source_metas):
        assert set(s)=={'names','shape','nnz','owner_ids','capacity_bytes','validation_calls','validation_work'},s
        for k in ('names','shape','nnz','validation_work'):assert s[k]==m[k],(s,m)
        assert s['validation_calls']==1 and len(s['owner_ids'])==len(s['capacity_bytes'])==3,s
        for v,cap,mn in zip(s['owner_ids'],s['capacity_bytes'],m['storage']):
            oid=owner(v);assert oid not in ids;ids.add(oid)
            assert type(cap)==int and cap>=mn and cap%8==0,(s,m)
        r,c=s['shape'];z=s['nnz'];p,i,v=s['owner_ids'];pc,ic,vc=s['capacity_bytes']
        sd=dict(shape={'rows':r,'cols':c},logical_elements=r*c,nnz=z,logical_storage_bytes=sum(m['storage']),ptr_owner=p,row_owner=i,value_owner=v,ptr_capacity_bytes=pc,row_capacity_bytes=ic,value_capacity_bytes=vc,distinct_backing_bytes=pc+ic+vc)
        for name in s['names']:result[name]=sd
    return result,ids,owners,ingress,payload
def check_factor(g,m,source):
    n,z,f,p,s,fill=[m[x] for x in ('n','z','slots','p','s','fill')]
    desc=g['descriptor'];assert desc['source']==source,(desc,source)
    expected=dict(backend='native_row_pivot_v1',profile=['ordinary_f64','certified_pivots'][p],scaling=['none','exact_power_of_two_rows'][s],fill_slots=f)
    assert desc['policy']==expected,desc
    assert desc['rank']==dict(kind=['numerical_only','proven_non_singular'][p],pivots=n),desc
    assert (desc['placements'],desc['fill_insertions'],desc['pivots'])==(z+fill,fill,n),desc
    ls=[4*(n+f),f,(4+2*s)*n,2*f*p];cap=actual_cap(g,ls,True)
    assert desc['factor_capacity_bytes']==cap[:2],desc
    assert len(desc['factor_owner_ids'])==2
    ids=[owner(v) for v in desc['factor_owner_ids']]
    assert ids[0]!=ids[1],desc
    prog=g['progress'];assert prog['initialized']==ls and prog['ingest_columns']==n and prog['ingested']==z and prog['pivots']==n and prog['fill_insertions']==fill,prog
    assert (prog['scaling_columns'],prog['scaling_entries'],prog['scaled_rows'])==((n,z,n) if s else (0,0,0)),prog
    return desc,ids
def check_solve(g,desc,expect):
    n,z=desc['source']['shape']['rows'],desc['source']['nnz']
    assert g['factor']==desc,g
    assert g['policy']==expect['policy'],g
    audit(g['audit'],expect['policy'],expect['ratio'])
    cap=actual_cap(g,[n,2*(n+z)+1])
    assert g['output_capacity_bytes']==cap[0],g
    rhsid,outid=owner(g['rhs_owner_id']),owner(g['output_owner_id'])
    # RHS is an independently imported dense vector; actual distinct sum
    # includes source + factor + RHS allocator capacity, not logical dense A.
    base=desc['source']['distinct_backing_bytes']+sum(desc['factor_capacity_bytes'])
    assert g['distinct_input_bytes']>=base+8*n and (g['distinct_input_bytes']-base)%8==0,g
    p=g['progress']
    assert (p['forward_rows'],p['backward_rows'],p['audited_rows'],p['audit_terms'])==(n,n,n,z),p
    assert (p['plan_initialized'],p['plan_count_columns'],p['plan_count_entries'],p['plan_prefix_rows'],p['plan_emit_columns'],p['plan_emit_entries'],p['plan_verify_rows'])==(2*(n+z)+1,n,z,n,n,z,n),p
    return rhsid,outid
def success(g,case,out,raw):
    assert g['status']=='computed' and g['plan']=='native-csc-lu-v1' and g['layout']=='column-major' and g['profile']=='ordinary-f64-v1',g
    receipt=g['receipt'];source,ids,owners,ingress,payload=check_source(receipt,case['inputs'])
    expected_ops=case['operations'];ops=receipt['lu_operations'];assert len(ops)==len(expected_ops),receipt
    fs=[];known_factor_ids=set();result_ids=set();rhs_ids=set();paid=0;factor_count=solve_count=0
    for p,w in zip(ops,expected_ops):
        assert p['kind']==w['kind'],(p,w);paid+=work(p['work'])
        if w['kind']=='factor':
            factor_count+=1
            d,new=check_factor(p,w['meta'],source[w['source']])
            assert not set(new)&(ids|known_factor_ids),p
            known_factor_ids.update(new);fs.append(d)
        else:
            solve_count+=1
            rhsid,outid=check_solve(p,fs[w['f']],w)
            assert rhsid not in ids|known_factor_ids|result_ids and outid not in ids|known_factor_ids|rhs_ids|result_ids and rhsid!=outid,p
            rhs_ids.add(rhsid);result_ids.add(outid)
    spmv=int('spmv' in case);sw=0
    if spmv:
        rr,cc,z=case['spmv'];sw=rr+2*cc+8*z
    assert (receipt['factor_calls'],receipt['solve_calls'],receipt['spmv_calls'],receipt['spmv_work'])==(factor_count,solve_count,spmv,sw),receipt
    add=int(bool(case['add']))
    assert receipt['kernels_started']==factor_count+solve_count+spmv+add,receipt
    # This is the ledger's cumulative accepted allocation count, not
    # retained owners. Each LU factor allocates its 2 outputs + elimination
    # scratch (+ interval scratch for certified); each solve allocates its
    # output + original-row audit plan, even though scratch is later released.
    lower_allocations=sum(3+w['meta']['p'] if w['kind']=='factor' else 2 for w in expected_ops)
    assert receipt['accepted_allocations']==owners+lower_allocations+spmv+add,receipt
    want=case['want'];n=len(want)
    expected=dict(kind='dense',dtype='f64',shape=[n,1])
    if case['stream']:
        data=dense(want);assert out==data,'actual entire file not exact'
        expected.update(encoding='nvdense1-le-f64',bytes=len(data),sha256=H(data))
        assert receipt['output_bytes']==receipt['disk_reserved_bytes']==len(data) and receipt['temporary_cleanup_pending'] is False,receipt
    else:expected.update(encoding='ieee754-binary64-hex-word',bits=[B(i) for i in want])
    assert g['variables']=={case['result']:expected},g
    total=ingress+paid+sw+9*case['add']+(3*n+3 if case['stream'] else n)
    assert receipt['work_spent']==total,(total,receipt)
    assert receipt['payload_spent']==payload+(len(out) if case['stream'] else 0),receipt
    assert 0<receipt['resident_peak_bytes']<=512<<20 and receipt['metadata_bytes']>=8192 and len(raw)<=receipt['response_bound_bytes']+1,receipt
def failure(g,case):
    e=case['error'];assert g['status']=='error' and 'variables' not in g and 'receipt' not in g,g
    if e['outer']=='scope':
        assert g['code'].startswith('R_') and g['code'] not in ('R_PARSE','R_UNKNOWN_NAME','R_CONTROL_SYNTAX'),g
    else:assert g['code']==e['outer'],g
    if e.get('pre'):
        assert g['kernels_started']==0,g
        if not case.get('repl'):assert type(g['start'])==int and g['end']>=g['start']>=0,g
        return
    assert g['stage']=='execute',g
    d=g['lu_detail']
    assert (d['operation'],d['stage'],d['factor_calls'],d['solve_calls'])==(e['operation'],e['stage'],e['factor_calls'],e['solve_calls']),g
    assert g['kernels_started']==1+e['factor_calls']+e['solve_calls'],g
    cause=d['cause'];assert cause['kind']==e['kind'],g
    if e['code'] is not None:assert cause['code']==e['code'],g
    for k in ('row','column'):
        if k in e:assert d['site'][k]==e[k],g
    for k in ('need','cap'):
        if k in e:assert cause[k]==e[k],g
    p=d['progress'];assert p['kind']==e['operation'],g
    if 'pivots' in e:assert p['pivots']==e['pivots'],g
    if 'fill' in e:assert p['fill_insertions']==e['fill'],g
    if 'authorized' in e:assert d['work']['authorized']==e['authorized'],g
    work(d['work'])
    if e['kind']=='residual':
        assert cause['tolerance_bits']==B(float(e['tol'])),g
        audit(cause['evidence'],policy(1,e['tol']),e['ratio'])
        assert (p['forward_rows'],p['backward_rows'],p['audit_terms'],p['audited_rows'])==(1,1,1,0),g
def main():
    ap=argparse.ArgumentParser();ap.add_argument('exe',type=Path);ap.add_argument('out',type=Path);ap.add_argument('--scale',action='store_true');a=ap.parse_args()
    exe=a.exe.resolve();root=a.out.resolve();root.mkdir(parents=True,exist_ok=False);results=[]
    base=['--resident-bytes',str(512<<20),'--work-credits','4000000000','--payload-bytes',str(64<<20),'--metadata-bytes',str(64<<20)]
    for c in cases(a.scale):
        d=root/c['label'];d.mkdir();src=d/'source.rscript';src.write_text(c['source'],encoding='ascii');out=d/'result.nvdense';paths={}
        cmd=[str(exe),'calc',str(src),'--result',c['result'],*base]
        if c.get('repl'):cmd=[str(exe),'repl','--native-session',*base,'--disk-bytes','0','--owner-slots','64']
        if c['stream']:cmd+=['--output',str(out),'--disk-bytes',str(16<<20)]
        cmd+=c.get('flags',[])
        for name,path,raw in c['inputs']:
            if path in paths:assert paths[path]==raw
            else:paths[path]=raw;(d/path).write_bytes(raw)
            cmd+=['--native-input',name+'='+str(d/path)]
        before=set(d.iterdir());start=time.monotonic();r=subprocess.run(cmd,input=b':quit\n' if c.get('repl') else None,capture_output=True,timeout=180);elapsed=time.monotonic()-start
        raw=r.stdout;data=out.read_bytes() if out.exists() else None
        row=dict(label=c['label'],exit=r.returncode,seconds=elapsed,source_sha256=H(src.read_bytes()),input_sha256={p:H(x) for p,x in paths.items()},stdout_sha256=H(raw),output_sha256=H(data) if data is not None else None)
        try:
            assert not r.stderr,r.stderr[:500]
            assert raw.endswith(b'\n') and len(raw.splitlines())==1,raw[:500]
            g=json.loads(raw,object_pairs_hook=unique,parse_constant=invalid)
            assert g['schema']==3 and g['scope']=='typed-calc-v1',g
            assert all((d/p).read_bytes()==x for p,x in paths.items()) and src.read_text(encoding='ascii')==c['source'],'immutable input'
            if 'error' in c:
                assert r.returncode==2 and data is None and set(d.iterdir())==before,(r.returncode,g)
                failure(g,c)
            else:
                assert r.returncode==0 and set(d.iterdir())==before|({out} if c['stream'] else set()),(r.returncode,g)
                success(g,c,data,raw)
            row.update(passed=True,response=g)
        except Exception as exc:row.update(passed=False,failure=str(exc),stderr=r.stderr[:2000].decode('utf-8','replace'))
        (d/'stdout.json').write_bytes(raw);(d/'stderr.txt').write_bytes(r.stderr);results.append(row)
        print(json.dumps({k:v for k,v in row.items() if k!='response'},sort_keys=True),flush=True)
    s=dict(total=len(results),passed=sum(x['passed'] for x in results),failed=sum(not x['passed'] for x in results),cases=results)
    (root/'actual-score.json').write_text(json.dumps(s,sort_keys=True,indent=2)+'\n')
    print(json.dumps({k:v for k,v in s.items() if k!='cases'}),flush=True)
    return bool(s['failed'])
if __name__=='__main__':raise SystemExit(main())
