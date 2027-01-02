#!/usr/bin/env python3
"""N7d4b preliminary independent wide COD primary actual CLI scorer.
Prior frozen direct reference is retained exactly. Product unpublished."""
import json
from pathlib import Path
import strict_ref as S
import cod_cli as C
import ranked_cli as Q
import rect_ref as W
from wide_cod import second,solve,exact_model
from freeze_rect import quote,primary_polls,secondary_meta,solve_price,augment
P=Path(__file__).resolve().parent
AType=S.AType;Bcols=S.Bcols;num=S.num;bits=S.bits;U=S.U;raww=S.raww;H=S.H;PZ=S.PZ;NZ=S.NZ;ONE=S.ONE;MIN=S.MIN;MAX=S.MAX
ftext=C.ftext;ctext=C.ctext;stext=C.stext;proj=S.proj;w=C.w
def loads():return json.loads((P/'small-reference.json').read_text())+[json.loads((P/'scale-final.json').read_text())]
def expand_patterns(patterns):
 out=[]
 for part in patterns:
  p=w(part['prefix']);cycle=w(part['period']);n=part['n'];assert cycle and len(p)<=n
  out.extend(p+[cycle[i%len(cycle)]for i in range(n-len(p))])
 return out
def matrices(ref):
 m,n=ref['primary']['shape'];pats='input_patterns'in ref
 xs=ref['input_patterns']if pats else ref['inputs'];out=[]
 for i,rr in enumerate(xs):
  p=n if i==0 else len(ref['solves'][i-1]['residual_norm']);ww=w(rr)
  if pats and i==0:ww=[ww[j%len(ww)]for j in range(m*p)]
  assert len(ww)==m*p
  out.append(AType.raw_owned(('A','B','D')[i],(m,p),ww))
 return out
def fixture(ref,select,cap=None,stream=False,aliases=True,pair=False):
 a,*bs=matrices(ref);m,n=a.shape
 script=ftext('F')+('G=F;'if aliases else '')+ctext(F='G'if aliases else 'F',cap=cap)+('L=K;'if aliases else '')+stext(F='G'if aliases else 'F',K='L'if aliases else 'K')+('Q=P;'if aliases else '')+proj('X','R','P','Q'if aliases else None)
 ins=S.inp(a,bs[0]);ops=[dict(kind='factor',source=a.owner,shape=a.shape,expected=ref['primary']),dict(kind='cod_factor',factor_index=0,cap=cap,expected=ref),dict(kind='cod_solve',cod_index=1,factor_index=0,rhs_name=bs[0].owner,shape=bs[0].shape,expected=ref['solves'][0])]
 words={};shapes={};g=ref['solves'][0];p=bs[0].shape[1];words['X']=expand_patterns(g['x_pattern'])if 'x_pattern'in g else w(g['x_column_major']);words['R']=w(g['residual_norm']);shapes['X']=(n,p);shapes['R']=(1,p);px=pr=1;add=0
 if pair:
  assert len(bs)==2
  ins+=S.inp(bs[1]);script+=stext('T',F='G'if aliases else 'F',K='L'if aliases else 'K',B='D')+proj('Y','S','T')
  ops.append(dict(kind='cod_solve',cod_index=1,factor_index=0,rhs_name=bs[1].owner,shape=bs[1].shape,expected=ref['solves'][1]));g=ref['solves'][1]
  words['Y']=expand_patterns(g['x_pattern'])if 'x_pattern'in g else w(g['x_column_major']);words['S']=w(g['residual_norm']);shapes['Y']=(n,bs[1].shape[1]);shapes['S']=(1,bs[1].shape[1]);px=pr=2
 if select=='mix':
  script+='mix=X+R;'
  words[select]=[S.R['add'](words['X'][j*n+i],words['R'][j])for j in range(p)for i in range(n)];shapes[select]=(n,p);add=n*p
 if select=='sumX':
  assert pair and shapes['X']==shapes['Y']
  script+='sumX=X+Y;';words[select]=[S.R['add'](u,v)for u,v in zip(words['X'],words['Y'])];shapes[select]=shapes['X'];add=len(words[select])
 if select=='repeat_out':
  script+='X2=qr_solution(P);R2=qr_residual(P);repeat_out=X2+R2;';px+=1;pr+=1
  words[select]=[S.R['add'](words['X'][j*n+i],words['R'][j])for j in range(p)for i in range(n)];shapes[select]=(n,p);add=n*p
 return S.good(ref['label']+'_'+select,script,ins,select,shapes[select],words[select],ops,px,pr,add=add,stream=stream)
def preliminary_cases(scale):
 for ref in loads():
  r=ref['primary']['numerical_rank'];m,n=ref['primary']['shape'];d=min(m,n);full=len(ref['solves'])==2
  if ref['label']=='wide_true_3x100000':
   if scale:
    for v in ('X','R','Y','S'):yield fixture(ref,v,cap=r,stream=True,aliases=True,pair=True)
   continue
  if m>=n:continue # Old exact native raw/host remain separate gates.
  for v in ('X','R'):
   yield fixture(ref,v,cap=None)
  if full:
   for v in ('Y','S','sumX'):yield fixture(ref,v,cap=r,pair=True,stream=v=='sumX')
  yield dict(fixture(ref,'repeat_out',cap=r),label=ref['label']+'_repeat_explicit_rank_cap')
  if r<d:yield dict(fixture(ref,'X',cap=d,stream=True),label=ref['label']+'_explicit_d_cap')
def wide_factor_check(o,op):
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

def wide_solve_check(o,cd,op,source_name):
    g=op['expected'];m,p=op['shape'];d=cd['primary'];n=d['shape'][1];r=d['numerical_rank'];np=n*p;scratch=max(m,n) if r else m
    assert o['descriptor']==cd and o['factor']=={k:v for k,v in d.items()if k not in ('rank_policy','numerical_rank','rank_reason','original_scale_bits','stopping_pivot_norm_bits')} and o['rhs_shape']==[m,p] and o['output_shape']==[n,p] and o['residual_shape']==[1,p],o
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

BASE_SECONDARY=C.check_secondary
BASE_FAIL=C.fail
def wide_secondary_check(o,primary,ref,cap):
    m,n=ref['primary']['shape']
    return BASE_SECONDARY(o,primary,ref,min(m,n)if cap is None else cap)
def success(g,c,data,raw):
    C.Q.factor_check=wide_factor_check
    C.check_secondary=wide_secondary_check
    C.check_solve=wide_solve_check
    return C.success(g,c,data,raw)
def fail(g,c):
    e=c['err']
    if e['kind']=='compile_shape':
        assert g['schema']==3 and g['scope']=='typed-calc-v1' and g['status']=='error',g
        assert g['code']=='R_NATIVE_DENSE_QR_SHAPE' and g['stage']=='compile' and g['kernels_started']==0,g
        assert [g['start'],g['end']]==e['span'],(g,e)
        assert 'variables'not in g and 'receipt'not in g and 'qr_detail'not in g,g
        return
    if e['kind'] in ('wide_primary_lower','wide_cod_lower'):
        primary=e['kind']=='wide_primary_lower'
        assert g['status']=='error' and g['stage']=='execute' and g['code']==('R_NATIVE_DENSE_QR'if primary else 'R_NATIVE_DENSE_QR_COD'),g
        assert 'variables'not in g and 'receipt'not in g,g
        d=g['qr_detail'];w=e['g']
        assert (d['qr_factor_calls'],d['qr_solve_calls'],d['cod_factor_calls'],d['cod_solve_calls'])==(e['fc'],0,e['cc'],e['sc']),g
        assert g['kernels_started']==1+e['fc']+e['cc'],g
        assert d['stage']=='lower' and d['code']==e['code'] and d['reserved_work']==e['work'] and d['raw_word_bits']==w['raw_word'],g
        if primary:
            assert d['operation']=='factor' and 'cod_stage'not in d,g
            assert d['rank_progress']==dict(completed_rank=0,rank_tail_words=0,rank_reason=None,stopping_pivot_norm_bits=None),g
            assert d['requested_bytes']==[64,32,32] and d['actual_capacity_bytes']==[64,32,32],g
            assert (d['phase'],d['lower_stage'],d['lower_operation'])==('pack_column_chunk','factor','normalize_divide'),g
            assert d['row']==w['row'] and d['col']==w['column'],g
        else:
            assert d['operation']=='cod_solve' and d['cod_stage']=='solve' and d['rank_capacity']==0,g
            assert d['requested_bytes']==[16,32,8] and d['actual_capacity_bytes']==[16,32,8],g
            assert (d['phase'],d['lower_stage'],d['lower_operation'])==('residual_sum_chunk','solve','norm_rescale'),g
            assert d['row']==w['row'] and d['rhs_col']==w['column'],g
            assert d['view_counts']is None and d['cod_counts']=={k:0 for k in 'gather_words gather_normalize_attempts gather_normalized_words forward_product_attempts forward_add_attempts forward_numerator_attempts forward_divide_attempts forward_rows_completed secondary_decisions secondary_applications secondary_identity_skips copy_words cod_scatter_words'.split()},g
        pref=d['counts_prefix']
        for key,v in w['count_prefix'].items():
            got=pref['arithmetic'][key.split('.')[1]]if key.startswith('arithmetic.')else pref[key];assert got==v,(key,pref,w)
        return
    return BASE_FAIL(g,c)
def cases(scale):
    from extras import extra_numeric_cases,pre_errors
    yield from preliminary_cases(scale)
    yield from extra_numeric_cases()
    yield from pre_errors()
def main():
    S.cases=cases;S.success=success;S.fail=fail
    return S.main()
if __name__=='__main__':raise SystemExit(main())
