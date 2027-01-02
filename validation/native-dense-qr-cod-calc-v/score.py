#!/usr/bin/env python3
"""Preliminary N7d3b actual primary CLI COD scoring. Input and expected
numeric words reused from frozen independent N7d3a, never product output.
Wire scorer awaits exact frozen N7d3b contract."""
import json
from pathlib import Path
import strict_ref as S
import ranked_cli as Q
import ranked_ref as R
from cod_prelim import secondary,solve,minnorm_model,original_exact_metrics
P=Path(__file__).resolve().parent
num=S.num;bits=S.bits;U=S.U;raww=S.raww;H=S.H;AType=S.AType;Bcols=S.Bcols;PZ=S.PZ;NZ=S.NZ;ONE=S.ONE;MAX=S.MAX;MIN=S.MIN
ftext=Q.ftext;proj=S.proj
def ctext(K='K',A='A',F='F',cap=None):return f'{K}=qr_cod_factor({A},{F}'+(''if cap is None else ','+str(cap))+');'
def stext(P='P',A='A',F='F',K='K',B='B'):return f'{P}=qr_cod_solve({A},{F},{K},{B});'
def w(x):return [int(v,16)for v in x]
def loads():return json.loads((P/'cod-reference.json').read_text())
def matrices(ref):
 m,n=ref['primary']['shape'];pats='input_patterns'in ref
 xs=ref['input_patterns']if pats else ref['inputs']
 out=[]
 for i,rr in enumerate(xs):
  p=n if i==0 else len(ref['solves'][i-1]['residual_norm'])
  ww=w(rr)
  if pats:ww=[ww[col*4+j%4]for col in range(p)for j in range(m)]
  out.append(AType.raw_owned(('A','B','D')[i],(m,p),ww))
 return out
def fixture(ref,select,cap=None,stream=False,aliases=False,pair=False):
 a,*bs=matrices(ref);m,n=a.shape
 script=ftext('F')+('G=F;'if aliases else '')+ctext(F='G'if aliases else 'F',cap=cap)+('L=K;'if aliases else '')+stext(F='G'if aliases else 'F',K='L'if aliases else 'K')+('Q=P;'if aliases else '')+proj('X','R','P','Q'if aliases else None)
 ins=S.inp(a,bs[0]);ops=[dict(kind='factor',source=a.owner,shape=a.shape,expected=ref['primary']),dict(kind='cod_factor',factor_index=0,cap=cap,expected=ref),dict(kind='cod_solve',cod_index=1,factor_index=0,rhs_name=bs[0].owner,shape=bs[0].shape,expected=ref['solves'][0])]
 words={};shapes={};g=ref['solves'][0];p=bs[0].shape[1];words['X']=w(g['x_column_major']);words['R']=w(g['residual_norm']);shapes['X']=(n,p);shapes['R']=(1,p);px=pr=1;add=0
 if pair:
  assert len(bs)==2
  ins+=S.inp(bs[1]);script+=stext('T',F='G'if aliases else 'F',K='L'if aliases else 'K',B='D')+proj('Y','S','T')
  ops.append(dict(kind='cod_solve',cod_index=1,factor_index=0,rhs_name=bs[1].owner,shape=bs[1].shape,expected=ref['solves'][1]));g=ref['solves'][1]
  words['Y']=w(g['x_column_major']);words['S']=w(g['residual_norm']);shapes['Y']=(n,bs[1].shape[1]);shapes['S']=(1,bs[1].shape[1]);px=pr=2
 if select=='mix':
  script+='mix=X+R;'
  words[select]=[S.R['add'](words['X'][j*n+i],words['R'][j])for j in range(p)for i in range(n)];shapes[select]=(n,p);add=n*p
 if select=='sumX':
  assert pair and shapes['X']==shapes['Y']
  script+='sumX=X+Y;';words[select]=[S.R['add'](u,v)for u,v in zip(words['X'],words['Y'])];shapes[select]=shapes['X'];add=len(words[select])
 if select=='repeat_out':
  script+='X2=qr_solution(P);R2=qr_residual(P);repeat_out=X2+R2;';px+=1;pr+=1
  words[select]=[S.R['add'](words['X'][j*n+i],words['R'][j])for j in range(p)for i in range(n)];shapes[select]=(n,p);add=n*p
 c=S.good(ref['label']+'_'+select,script,ins,select,shapes[select],words[select],ops,px,pr,add=add,stream=stream)
 return c
def preliminary_cases(scale):
 for ref in loads():
  r=ref['primary']['numerical_rank'];m,n=ref['primary']['shape'];full=len(ref['solves'])==2
  if ref['label']=='tall100000':
   if scale:
    for v in ('X','R','Y','S'):yield fixture(ref,v,cap=r,stream=True,aliases=True,pair=True)
   continue
  for v in ('X','R'):
   yield fixture(ref,v,cap=None,aliases=True)
  if full:
   for v in ('Y','S','sumX'):yield fixture(ref,v,cap=r,pair=True,stream=v=='sumX')
  yield dict(fixture(ref,'repeat_out',cap=r,aliases=True),label=ref['label']+'_repeat_explicit_rank_cap')
  if r<n:yield dict(fixture(ref,'X',cap=n,stream=True),label=ref['label']+'_explicit_n_cap')
def migrated_wide_factor_check(o,op):
 g=op['expected'];m,n=op['shape'];l=m*n;desc=o['descriptor'];r=g['numerical_rank']
 assert desc['algorithm']=='dense-qr-cp-householder-v1' and desc['profile']=='ordinary-f64-v1' and desc['shape']==[m,n],desc
 for k in ('source_digest','factor_digest','rank_policy','numerical_rank','rank_reason','original_scale_bits','stopping_pivot_norm_bits'):assert desc[k]==g[k],(k,desc,g)
 for k,v in [('scale_bits','scale'),('initial_max_norm_bits','initial_max_norm'),('rank_threshold_bits','rank_threshold')]:assert desc[k]==g[v],desc
 assert o['rank_tail_words']==n-r,o
 ac=S.caps(o,[8*l,8*n,8*n]);assert desc['factor_capacity_bytes']==ac and len(desc['factor_owner_ids'])==3,desc
 orig=S.oid(desc['source_owner_id']);ids=list(map(S.oid,desc['factor_owner_ids']));assert len({orig,*ids})==4 and desc['source_capacity_bytes']==8*l,desc
 assert o['reserved_work']==g['work'],o
 e=S.counts(g['counts'],dict(polls=g['polls'],affine_reads=2*l,tail_zero_words=sum(m-k-1 for k in range(r)),source_hash_bytes=g['source_hash_bytes'],factor_hash_bytes=g['factor_hash_bytes'],packed_capacity_bytes=ac[0],tau_capacity_bytes=ac[1],perm_capacity_bytes=ac[2]))
 assert o['counts']==e,(o['counts'],e)
 return desc,orig,ids

def check_secondary(o,primary,ref,cap):
    pf=ref['primary'];sf=ref['secondary'];ex=ref['secondary_exact'];m,n=pf['shape'];r=pf['numerical_rank']
    assert o['rank_capacity']==(n if cap is None else int(cap)),o
    cd=o['descriptor'];assert cd['primary']==primary and set(cd)=={'primary','secondary'},cd
    assert o['reserved_work']==ex['work'],o
    assert o['view_counts']==dict(stored_reads=ex['stored'],implicit_zero_reads=ex['implicit']),o
    sec=o['secondary_receipt']
    if r==0:
        assert cd['secondary']is None and sec is None and ex['work']==64,o
        return cd,[]
    d=cd['secondary'];assert sec['descriptor']==d,o
    assert d['algorithm']=='dense-qr-cp-householder-v1' and d['profile']=='ordinary-f64-v1' and d['shape']==[n,r],d
    for k in ('source_digest','factor_digest'):assert d[k]==ex[k],(d,k,ex)
    for k,v in [('scale_bits','scale'),('initial_max_norm_bits','initial_max_norm'),('rank_threshold_bits','rank_threshold')]:assert d[k]==sf[v],d
    assert d['source_owner_id']==primary['factor_owner_ids'][0] and d['source_capacity_bytes']==primary['factor_capacity_bytes'][0],d
    ac=S.caps(sec,[8*n*r,8*r,8*r]);assert d['factor_capacity_bytes']==ac and len(d['factor_owner_ids'])==3,d
    ids=list(map(S.oid,d['factor_owner_ids']));assert len({S.oid(d['source_owner_id']),*ids})==4,d
    assert sec['reserved_work']==o['reserved_work']==ex['work'],o
    exp=S.counts(sf['counts'],dict(owner_scan_words=m*n,polls=ex['polls'],affine_reads=2*n*r,tail_zero_words=sum(n-k-1 for k in range(r)),source_hash_bytes=ex['source_bytes'],factor_hash_bytes=ex['factor_bytes'],packed_capacity_bytes=ac[0],tau_capacity_bytes=ac[1],perm_capacity_bytes=ac[2]))
    assert sec['counts']==exp,(sec['counts'],exp)
    return cd,ids
def check_solve(o,cd,op,source_name,*,migrated=False):
    g=op['expected'];m,p=op['shape'];d=cd['primary'];n=d['shape'][1];r=d['numerical_rank'];np=n*p
    assert o['descriptor']==cd and o['factor']=={k:v for k,v in d.items()if k not in ('rank_policy','numerical_rank','rank_reason','original_scale_bits','stopping_pivot_norm_bits')} and o['rhs_shape']==[m,p] and o['output_shape']==[n,p] and o['residual_shape']==[1,p],o
    scratch=max(m,n) if migrated and r else m
    ac=S.caps(o,[8*scratch,8*np,8*p]);assert ac==[o['scratch_capacity_bytes'],o['output_capacity_bytes'],o['residual_capacity_bytes']],o
    rhs=S.oid(o['rhs_owner_id']);x=S.oid(o['output_owner_id']);res=S.oid(o['residual_owner_id']);orig=S.oid(d['source_owner_id'])
    fi=set(map(S.oid,d['factor_owner_ids']));sid=set(map(S.oid,cd['secondary']['factor_owner_ids']))if r else set()
    assert x!=res and not {x,res}&({rhs,orig}|fi|sid) and o['rhs_owner_shared_with_retained_a']==(rhs==orig)==(op['rhs_name']==source_name),o
    assert o['rhs_capacity_bytes']>=8*m*p and o['rhs_capacity_bytes']%8==0,o
    cap=d['source_capacity_bytes']+sum(d['factor_capacity_bytes'])+(sum(cd['secondary']['factor_capacity_bytes'])if r else 0)+(0 if rhs==orig else o['rhs_capacity_bytes'])
    assert o['distinct_input_bytes']==cap,o
    assert o['reserved_work']==g['work'],o
    cc={k:v for k,v in g['counts'].items()if not k.startswith('arithmetic.forward_')and k!='forward_rows_completed'}
    exp=S.counts(cc,dict(polls=g['polls'],affine_reads=m*p,output_init_words=np,scatter_words=np if r else 0,staged_columns=p,scratch_capacity_bytes=ac[0],x_capacity_bytes=ac[1],residual_capacity_bytes=ac[2],output_adopt_scan_words=np,residual_adopt_scan_words=p,output_adoptions=1,residual_adoptions=1))
    assert o['counts']==exp,(o['counts'],exp)
    cod={k+('_attempts'if k in ('forward_product','forward_add','forward_numerator','forward_divide')else ''):v for k,v in g['cod_counts'].items()}
    assert o['cod_counts']==cod,(o['cod_counts'],cod)
    return rhs,x,res
def success(g,c,data,raw):
    assert g['status']=='computed' and g['plan']=='native-dense-qr-cod-v1' and g['profile']=='ordinary-f64-v1' and g['layout']=='column-major',g
    rec=g['receipt'];assert not any(k in rec for k in ('factor_calls','solve_calls','lu_operations','csc_sources','dense_factor_calls','dense_lu_operations','chol_factor_calls','chol_operations')),rec
    ins={path:x for _,path,x in c['inputs']};words=sum((len(x)-24)//8 for x in ins.values());owners=len(ins);assert rec['input_owners']==owners,rec
    ds={};cs={};soids={};fids=set();cids=set();rids=set();fc=cc=sc=positive=paid=0
    assert len(rec['qr_operations'])==len(c['ops']),rec
    for i,(o,op) in enumerate(zip(rec['qr_operations'],c['ops'])):
        assert o['kind']==op['kind'],o
        paid+=o['reserved_work']
        if op['kind']=='factor':
            fc+=1;factor_check=migrated_wide_factor_check if c['label']=='underdetermined' else Q.factor_check
            desc,orig,ids=factor_check(o,op);assert not set(ids)&(fids|cids|rids|set(soids.values())),o
            if op['source']in soids:assert orig==soids[op['source']],o
            else:soids[op['source']]=orig
            fids.update(ids);ds[i]=(desc,op['source'])
        elif op['kind']=='cod_factor':
            cc+=1;desc,source=ds[op['factor_index']]
            cd,ids=check_secondary(o,desc,op['expected'],op['cap']);positive+=bool(ids)
            assert not set(ids)&(fids|cids|rids|set(soids.values())),o
            cids.update(ids);cs[i]=(cd,op['factor_index'])
        else:
            assert op['kind']=='cod_solve';sc+=1;cd,fi=cs[op['cod_index']];assert fi==op['factor_index']
            desc,source=ds[fi];rhs,x,res=check_solve(o,cd,op,source,migrated=c['label']=='underdetermined')
            if op['rhs_name']in soids:assert soids[op['rhs_name']]==rhs,o
            else:soids[op['rhs_name']]=rhs
            assert not {x,res}&(fids|cids|rids|set(soids.values())),o
            rids.update((x,res))
    assert (rec['qr_factor_calls'],rec['qr_solve_calls'],rec['cod_factor_calls'],rec['cod_solve_calls'],rec['qr_solution_calls'],rec['qr_residual_calls'])==(fc,0,cc,sc,c['px'],c['pr']),rec
    add=int(bool(c['add']));assert rec['kernels_started']==fc+cc+sc+c['px']+c['pr']+add and rec['view_calls']==c['px']+c['pr'] and rec['scale_calls']==0,rec
    assert rec['accepted_allocations']==owners+3*fc+3*positive+3*sc+add,rec
    shape=list(c['shape']);want=c['words'];np=len(want);expect=dict(kind='dense',dtype='f64',shape=shape)
    if c['stream']:
        expected=b'NVDENSE1'+U(shape[0])+U(shape[1])+raww(want);assert data==expected,'actual entire output mismatch'
        expect.update(encoding='nvdense1-le-f64',bytes=len(expected),sha256=H(expected))
        assert rec['output_bytes']==rec['disk_reserved_bytes']==len(expected) and rec['temporary_cleanup_pending']is False,rec
    else:expect.update(encoding='ieee754-binary64-hex-word',bits=list(map(bits,want)))
    assert g['variables']=={c['selected']:expect},(g['variables'],expect)
    total=3*words+paid+9*c['add']+(3*np+3 if c['stream']else np)
    assert rec['work_spent']==total,(rec,total)
    assert rec['payload_spent']==8*words+(len(data)if c['stream']else 0),rec
    assert rec['resident_peak_bytes']<=512<<20 and len(raw)<=rec['response_bound_bytes']+1,rec
def fail(g,c):
    e=c['err'];assert g['status']=='error' and 'variables'not in g and 'receipt'not in g,g
    k=e['kind']
    if k in ('scope','shape','cap_syntax'):
        allowed={'R_NATIVE_DENSE_QR_COD_SCOPE'}
        if k in ('shape','cap_syntax'):allowed|={'R_NATIVE_DENSE_QR_SHAPE','R_CONTROL_SYNTAX','R_NATIVE_DENSE_QR_COD_SHAPE'}
        if c['label']=='fast_scope':allowed.add('R_NATIVE_GEMM_BACKEND_UNAVAILABLE')
        assert g['code'] in allowed and g['kernels_started']==0,g
        assert 'qr_detail' not in g,g
        return
    assert g['stage']=='execute' and g['code']==('R_NATIVE_DENSE_QR'if k=='primary_lower'else'R_NATIVE_DENSE_QR_COD'),g
    d=g['qr_detail'];assert (d['qr_factor_calls'],d['qr_solve_calls'],d['cod_factor_calls'],d['cod_solve_calls'])==(e['fc'],0,e['cc'],e['sc']),g
    assert g['kernels_started']==1+e['fc']+e['cc']+e['sc']+2*e['sc'],g
    if k in ('source','rank_cap'):
        assert d['operation']==e['operation'] and d['cod_stage']==('repin'if e['operation']=='cod_repin'else'factor') and d['stage']=='source',g
        assert d['rank_capacity']==e['rank_capacity'],g
        assert d['reserved_work']==0 and d['requested_bytes']==[0,0,0] and d['actual_capacity_bytes']==[None,None,None],g
        assert 'phase' not in d and 'counts_prefix'not in d,g
        assert d['cod_counts']is None,g
        if d['operation']=='cod_factor':
            assert d['view_counts']==dict(stored_reads=0,implicit_zero_reads=0),g
        else:assert d['view_counts']is None,g
        if k=='rank_cap':assert (d['code'],d['need'],d['cap'])==('rank_capacity',e['rank'],e['rank_capacity']),g
        else:assert (d['code'],d['need'],d['cap'])==('wrong_source',None,None),g
        return
    w=e['g'];assert d['stage']=='lower' and d['code']==e['code'],g
    if k=='primary_lower':
        assert d['operation']=='factor' and 'cod_stage'not in d,g
        assert d['rank_progress']==dict(completed_rank=0,rank_tail_words=0,rank_reason=None,stopping_pivot_norm_bits=None),g
        assert d['reserved_work']==Q.fp(3,2)[0] and d['requested_bytes']==[48,16,16] and d['actual_capacity_bytes']==[48,16,16],g
        assert (d['phase'],d['lower_stage'],d['lower_operation'])==('pack_column_chunk','factor','normalize_divide'),g
        assert d['row']==w['row'] and d['col']==w['column'],g
    else:
        assert k=='cod_lower' and d['operation']=='cod_solve' and d['cod_stage']=='solve',g
        assert d['rank_capacity']==0 and d['reserved_work']==e['work'],g
        assert d['requested_bytes']==[24,16,8] and d['actual_capacity_bytes']==[24,16,8],g
        assert (d['phase'],d['lower_stage'],d['lower_operation'])==('residual_sum_chunk','solve','norm_rescale'),g
        assert d['row']==w['row'] and d['rhs_col']==w['column'],g
        assert d['view_counts']is None and d['cod_counts']=={k:0 for k in 'gather_words gather_normalize_attempts gather_normalized_words forward_product_attempts forward_add_attempts forward_numerator_attempts forward_divide_attempts forward_rows_completed secondary_decisions secondary_applications secondary_identity_skips copy_words cod_scatter_words'.split()},g
    assert d['raw_word_bits']==w['raw_word'],g
    pref=d['counts_prefix']
    for key,v in w['count_prefix'].items():
        got=pref['arithmetic'][key.split('.')[1]]if key.startswith('arithmetic.')else pref[key];assert got==v,(key,pref,w)
def migrated_underdetermined(src,ins):
    # N7d4b intentional migration of exactly the old A2x3/B2x2 case.
    # Keep original label, source, inputs and stream mode; new independent
    # successful reference is frozen in migration-reference.json.
    ref_path=P/'migration-reference.json'
    assert H(ref_path.read_bytes())=='e2c355eeaa5081a5cd738cae4bfc593977f96d011e8517591a806b68db4882e0'
    ref=json.loads(ref_path.read_text())
    c=fixture(ref,'X',stream=True,aliases=False)
    c['label']='underdetermined'
    c['source']=c['source'].replace('X=qr_solution(P);','out=qr_solution(P);')
    c['selected']='out'
    # Legacy checker takes explicit expected authorized cap for the one
    # new wide default. Actual unchanged source omits the cap argument.
    assert c['ops'][1]['cap'] is None
    c['ops'][1]['cap']=2
    assert c['source']==src and c['inputs']==ins
    assert H(src.encode())=='ed110196259c86ede570e97f6843b0b8e2a445227131b7ada333c5cb1715bf94'
    assert {p:H(x)for _,p,x in ins}=={'A.dense':'a6259b109362d93e71041e4b0155ebc4660407f7c12179c54c2ad6d419e7cb2b','B.dense':'3431e4b4539e95ce2f0cfb04f883a64710d48ac36e80d3c4c47a9b88ebf9fddf'}
    return c
def cases(scale):
    from extras import extra_numeric_cases,pre_errors
    from cod_fixture_ref import solve_price
    yield from preliminary_cases(scale)
    yield from extra_numeric_cases()
    for c in pre_errors():
        e=c['err']
        if e['kind']=='source':
            e['rank_capacity']=2
            if e['operation']=='cod_solve':e['operation']='cod_repin'
        elif e['kind']=='rank_cap':
            e['rank']=2;e['rank_capacity']=1
        elif e['kind']=='cap_pending':
            if c['label']=='cap_zero_rank2':e.update(kind='rank_cap',fc=1,rank=2,rank_capacity=0)
            else:e['kind']='cap_syntax'
        elif c['label'] in ('wrong_factor_kind','wrong_cod_kind'):e['kind']='shape'
        yield c
    ref=next(x for x in loads()if x['label']=='duplicate')
    for cap in ('01',):
        yield dict(fixture(ref,'X',cap=cap),label='cap_leading_zero_unsigned')
    a,b,*_=matrices(ref)
    for cap in ('+1','1e0','1+0','18446744073709551616'):
        label={'+' :'plus','1e0':'exponent','1+0':'expression','18446744073709551616':'u64_overflow'}.get(cap,'positive_sign')
        yield S.bad('cap_'+label,ftext('F')+ctext(cap=cap)+stext()+proj('out','R','P'),S.inp(a,b),dict(kind='cap_syntax'),stream=True)
    src=ftext('F')+ctext()+stext()+proj('out','R','P')
    for label,ins in [('underdetermined',S.inp(AType.owned('A',[[1,2,3],[3,2,1]]),b)),('rhs_wrong_rows',S.inp(a,Bcols('B',[[1,2,3]]))),('rhs_zero_cols',S.inp(a)+[('B','B.array',S.arr((2,0),[]))]),('zero_axes',[('A','A.array',S.arr((0,0),[])),('B','B.array',S.arr((0,1),[]))])]:
        if label=='underdetermined':
            yield migrated_underdetermined(src,ins)
        else:
            yield S.bad(label,src,ins,dict(kind='shape'),stream=True)
    csc=b'NVCSC001'+U(2)+U(2)+U(2)+b''.join(map(U,[0,1,2,0,1]))+raww([ONE,ONE])
    yield S.bad('mixed_sparse',src+'Z=spmv(S,v);',S.inp(a,b,Bcols('v',[[1,2]]))+[('S','S.csc',csc)],dict(kind='scope'))
    a=AType.owned('A',[[bits(MAX),0],[0,bits(MIN)],[0,0]]);b=Bcols('B',[[1,2,3]]);e,st=R.factor(a);er=S.lower(e,'factor');er.update(kind='primary_lower',cc=0)
    yield S.bad('primary_normalization_erasure',ftext('F')+ctext(cap=2)+stext()+proj('out','R','P'),S.inp(a,b),er,stream=True)
    a=AType.owned('A',[[0,0],[0,0],[0,0]]);b=Bcols('B',[[bits(MAX),bits(MAX),0]]);f,st=R.factor(a);e=R.solve(st,b);er=S.lower(e,'solve',1);er.update(kind='cod_lower',cc=1,work=solve_price(3,2,0,1)[0])
    yield S.bad('rank0_residual_overflow',ftext('F')+ctext(cap=0)+stext()+proj('out','R','P'),S.inp(a,b),er,stream=True)
def main():
    S.cases=cases;S.success=success;S.fail=fail
    return S.main()
if __name__=='__main__':raise SystemExit(main())
