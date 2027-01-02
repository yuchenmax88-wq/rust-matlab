#!/usr/bin/env python3
"""N7d2 independent ranked primary CLI and actual receipt oracle."""
import json,struct,runpy
from pathlib import Path
from fractions import Fraction as Q
import strict_ref as S
import ranked_ref as R
P=Path(__file__).resolve().parent
num=S.num;bits=S.bits;U=S.U;raww=S.raww;H=S.H;AType=S.AType;Bcols=S.Bcols;PZ=S.PZ;NZ=S.NZ;ONE=S.ONE;MIN=S.MIN;MAX=S.MAX;C=S.C
oid=S.oid;caps=S.caps;counts=S.counts;lower=S.lower;good=S.good;bad=S.bad;inp=S.inp;opf=S.opf;ops=S.ops;proj=S.proj;stext=S.stext;dense=S.dense;arr=S.arr;xwords=S.xwords;rwords=S.rwords
def ftext(F,A='A'):return f'{F}=dense_qr_ranked({A});'
def fp(m,n):
 w,p=S.fp(m,n);hp=lambda b:b+64*((b+72)//64);old=84+8*m*n+16*n;new=125+8*m*n+16*n
 return w-hp(old)+hp(new)+n+C(n)+64,p+C(n)
def sp(m,n,p):
 w,e=S.sp(m,n,p);return w+8*n*p+2*p*C(n),e+2*p*C(n)
def factor_polls(m,n,g):
 # All source/pack/hash phases execute on genuine ranked success.
 r=g['numerical_rank'];tau=g['tau'];seq=list(range(n));poll=8+C(m*n)+3*n*C(m)+3*C(n)+C(n-r)
 for t in g['pivot_trace']:
  k=t['k'];poll+=((n-k)+sum(int(w,16)&((1<<63)-1)!=0 for w in t['norms']))*C(m-k)+1
  if not t['accepted']:break
  poll+=1+C(m-k-1);j=t['selected_position']
  if j!=k:poll+=C(m);seq[k],seq[j]=seq[j],seq[k]
  if int(tau[k],16)&((1<<63)-1):poll+=C(m-k-1)+2*(n-k-1)*C(m-k)
 assert seq==g['permutation'] and poll<=fp(m,n)[1];return poll
def solve_polls(m,n,p,f,g):
 r=f['numerical_rank'];tau=f['tau'];z=g['residual_norm'];poll=8+C(m*p)
 for j in range(p):
  poll+=C(m)+r+sum(2*C(m-k)for k in range(r)if int(tau[k],16)&((1<<63)-1))+C(m-r)
  if int(z[j],16)&((1<<63)-1):poll+=C(m-r)
  poll+=1+r+sum(C(k)for k in range(r))+C(n)+C(r)
 assert poll<=sp(m,n,p)[1];return poll
def one(label,A,B,result='X',stream=False):
 f,st=R.factor(A);x=R.solve(st,B);assert f['status']==x['status']=='computed'
 script=ftext('F')+'G=F;'+stext('P','G','B')+'Q=P;'+proj('X','R','P','Q')
 return good(label,script,inp(A,B),result,tuple(x['shape']if result=='X'else x['residual_norm_shape']),xwords(x)if result=='X'else rwords(x),[opf(A,f),ops(0,B,x)],1,1,stream=stream)
def pair(label,A,B,D,result='X',stream=False,same_path=False,refs=None):
 if refs:f,x,y=refs
 else:f,st=R.factor(A);x=R.solve(st,B);y=R.solve(st,D)
 c=S.pair(label,A,B,D,result,stream,same_path,refs=(f,x,y))
 c['source']=c['source'].replace('dense_qr(','dense_qr_ranked(')
 return c
def cases(scale):
 A=AType.owned('A',[[1,1],[0,0]])
 B=Bcols('B',[[1,0],[2,3]]);D=Bcols('C',[[-1,2],[4,5]])
 f,st=R.factor(A);x=R.solve(st,B)
 assert f['numerical_rank']==1 and f['permutation']==[0,1] and xwords(x)[:2]==[ONE,PZ]
 assert x['exact_math']['exact_rss']==[['0','1'],['9','1']]
 for v in ('X','R'):
  yield one('duplicate_basic_'+v,A,B,v)
 yield pair('duplicate_pair_broadcast',A,B,D,'mix')
 yield pair('duplicate_repeat',A,B,D,'repeat')
 A2=AType.owned('A',[[1,0,2],[0,1,0],[1,0,2],[0,1,0],[1,1,2]])
 B2=Bcols('B',[[2,3,1,-1,4],[1,0,-2,4,3]]);D2=Bcols('C',[[3,4,5,6,7],[-1,-2,-3,-4,-5]])
 f,st=R.factor(A2);assert f['numerical_rank']==2 and f['permutation']==[2,1,0],f
 for v in ('X','R','Y','S','sumX','sumR'):yield pair('rank2_dependent_'+v,A2,B2,D2,v,stream=v in ('sumX','sumR'))
 yield pair('same_path_alias',A2,B2,D2,'mix',same_path=True)
 for e in (900,-1000):
  a=S.R['powerscaled'](A2,'A',e);b=S.R['powerscaled'](B2,'B',e)
  yield one('scaled_rank2_'+str(e),a,b,'X')
 A0=AType.owned('A',[[0,0,0],['-0',0,'-0'],[0,'-0',0],[0,0,'-0']])
 B0=Bcols('B',[[3,4,0,0],['-0','0','-0','0']]);D0=Bcols('C',[[1,-1,1,-1],[0,0,0,2]])
 f,st=R.factor(A0);x=R.solve(st,B0);assert f['numerical_rank']==0 and f['rank_reason']=='zero-scale' and xwords(x)==[PZ]*6 and rwords(x)==[num(5),PZ]
 for v in ('X','R','Y','S','mix'):yield pair('zero_rank_'+v,A0,B0,D0,v,stream=v in ('X','R'))
 az=AType.owned('A',[[0,0,0],[0,0,0],[0,0,0],[0,0,0]])
 yield one('all_positive_zero',az,B0,'R')
 # Padding crosses actual 256-word boundary. Rank0 with m=n=257,
 # all zero finite input, B two actual exact nonzero vectors, no dense
 # arithmetic hidden inside projections.
 n=257;wide=AType.raw_owned('A',(n,n),[PZ]*(n*n));b=Bcols('B',[[1]+[0]*(n-1),[0]*(n-1)+[2]])
 yield one('zero_padding_257',wide,b,'R')
 # Threshold below/equal are actual ranked truncation; selected-column
 # residual has nonzero discarded gradient for nonzero delta.
 for step in (-1,0,1):
  delta=S.R['threshold_delta'](3,2,step);a=S.R['diagonal']('A',delta);b=Bcols('B',[[1,1,1],[2,-1,0]])
  f,st=R.factor(a);g=R.solve(st,b)
  assert f['numerical_rank']==(1 if step<=0 else 2)
  if step<=0:
   assert xwords(g)[1]==PZ and xwords(g)[3]==PZ
   # B row1 residual =1 at omitted coordinate, exact original gradient delta !=0.
   assert S.R['value'](a.at(1,1))!=0 and S.R['value'](b.at(1,0))==1
  for v in ('X','R'):yield one('threshold_'+str(step)+'_'+v,a,b,v)
 # Full rank ranked ordinary numerical values/digest of packed data and
 # actual pivot trace agree with strict except distinct factor authority hash.
 a=S.R['baseA']('A');b=S.R['baseB']('B');f,st=R.factor(a);x=R.solve(st,b)
 old,ost=S.R['factor'](a);ox=S.R['solve'](ost,b)
 assert f['numerical_rank']==a.shape[1] and f['packed_sha256']==old['packed_column_major_sha256'] and f['tau']==old['tau'] and f['permutation']==old['permutation'] and xwords(x)==xwords(ox) and rwords(x)==rwords(ox) and f['factor_digest']!=old['factor_digest']
 for v in ('X','R'):yield one('ranked_full_'+v,a,b,v)
 # Same original A as RHS, actual source/owner sharing.
 f,st=R.factor(A2);g=R.solve(st,A2)
 yield good('source_as_rhs',ftext('F')+stext('P','F','A')+proj('X','R','P'),inp(A2),'X',g['shape'],xwords(g),[opf(A2,f),ops(0,A2,g)],1,1)
 # Another genuine factor of same original source, independent owners.
 x=R.solve(st,B2);y=R.solve(st,D2);z=[S.R['add'](a,b)for a,b in zip(xwords(x),xwords(y))]
 yield good('two_rank_factors',ftext('F')+ftext('G')+stext('P','G','B')+proj('X','R','P')+stext('T','F','C')+proj('Y','S','T')+'out=X+Y;',inp(A2,B2,D2),'out',x['shape'],z,[opf(A2,f),opf(A2,f),ops(1,B2,x),ops(0,D2,y)],2,2,add=len(z))
 # Factor normalization erasure remains typed arithmetic failure, cannot
 # manufacture rank zero from a nonzero source.
 a=AType.owned('A',[[bits(MAX),0],[0,bits(MIN)],[0,0]]);b=Bcols('B',[[1,2,3]])
 e,_=R.factor(a);yield bad('normalization_erasure',ftext('F')+stext('P','F','B')+proj('out','R','P'),inp(a,b),lower(e,'factor'),stream=True)
 # Ranked rank0 does not bypass ordinary residual-norm overflow.
 a=AType.owned('A',[[0,0],[0,0],[0,0]]);b=Bcols('B',[[bits(MAX),bits(MAX),0]]);f,st=R.factor(a);e=R.solve(st,b)
 yield bad('rank0_residual_overflow',ftext('F')+stext('P','F','B')+proj('out','R','P'),inp(a,b),lower(e,'solve',1),stream=True)
 ins=inp(A2,B2,D2)+[('A2','equal.dense',dense(A2))]
 yield bad('wrong_source_equal_bytes',ftext('F')+stext('P','F','B','A2')+proj('out','R','P'),ins,dict(kind='source',operation='solve',fc=1,sc=0),stream=True)
 yield bad('wrong_source_after_solve',ftext('F')+stext('P','F','B')+proj('X','R','P')+stext('T','F','C','A2')+proj('out','S','T'),ins,dict(kind='source',operation='solve',fc=1,sc=1),stream=True)
 def plain():return ftext('F')+stext('P','F','B')+proj('out','R','P')
 for tag,src,ins_,sel in [
 ('underdetermined',plain(),inp(AType.owned('A',[[1,2,3],[3,2,1]]),B),'out'),
 ('zero_axes',plain(),[('A','A.array',arr((0,0),[])),('B','B.array',arr((0,1),[]))],'out'),
 ('rhs_wrong_rows',plain(),inp(A2,Bcols('B',[[1,2]])),'out'),
 ('rhs_zero_cols',plain(),inp(A2)+[('B','B.array',arr((5,0),[]))],'out'),
 ('factor_selected',ftext('F'),inp(A2),'F'),
 ('pair_selected',ftext('F')+stext('P','F','B'),inp(A2,B2),'P'),
 ('factor_arithmetic',ftext('F')+'out=F+F;',inp(A2),'out'),
 ('pair_arithmetic',ftext('F')+stext('P','F','B')+'out=P+P;',inp(A2,B2),'out'),
 ('pair_index',ftext('F')+stext('P','F','B')+'out=P(:,1);',inp(A2,B2),'out'),
 ('mixed_strict',plain()+'G=dense_qr(A);',inp(A2,B2),'out'),
 ('mixed_lu',plain()+'G=dense_lu(L);',inp(A2,B2,AType.owned('L',[[1,0],[0,1]])),'out'),
 ('mixed_chol',plain()+'G=dense_chol(L);',inp(A2,B2,AType.owned('L',[[1,0],[0,1]])),'out'),
 ('structured_scope','if lt(0,1);'+ftext('F')+'out=B;else;'+ftext('F')+'out=B;end',inp(A2,B2),'out'),
 ]:yield bad(tag,src,ins_,dict(kind='scope'),selected=sel,stream=tag in ('factor_selected','pair_selected'))
 yield bad('fast_scope',plain(),inp(A2,B2),dict(kind='scope'),flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'])
 csc=b'NVCSC001'+U(2)+U(2)+U(2)+b''.join(map(U,[0,1,2,0,1]))+raww([ONE,ONE])
 yield bad('mixed_sparse',plain()+'Z=spmv(S,v);',inp(A2,B2,Bcols('v',[[1,2]]))+[('S','S.csc',csc)],dict(kind='scope'))
 repl=bad('persistent_ranked_scope',ftext('F'),inp(A2),dict(kind='scope'));repl['repl']=True;yield repl
 if scale:
  a,b,d,kb,kd=R.tall_inputs();ref=json.loads((P/'tall-ranked-reference.json').read_text())
  assert {v.owner:H(dense(v))for v in (a,b,d)}==ref['inputs']
  for result in ('X','R','Y','S'):yield pair('true_rank2_tall_'+result,a,b,d,result,stream=True,refs=(ref['factor'],ref['first'],ref['second']))

def factor_check(o,w):
 g=w['expected'];m,n=w['shape'];l=m*n;desc=o['descriptor'];r=g['numerical_rank']
 assert desc['algorithm']=='dense-qr-cp-householder-v1' and desc['profile']=='ordinary-f64-v1' and desc['shape']==[m,n],desc
 for k in ('source_digest','factor_digest','rank_policy','numerical_rank','rank_reason','original_scale_bits','stopping_pivot_norm_bits'):assert desc[k]==g[k],(k,desc,g)
 for k,v in [('scale_bits','scale'),('initial_max_norm_bits','initial_max_norm'),('rank_threshold_bits','rank_threshold')]:assert desc[k]==g[v],desc
 assert o['rank_tail_words']==n-r,o
 ac=caps(o,[8*l,8*n,8*n]);assert desc['factor_capacity_bytes']==ac and len(desc['factor_owner_ids'])==3,desc
 orig=oid(desc['source_owner_id']);ids=list(map(oid,desc['factor_owner_ids']));assert len({orig,*ids})==4 and desc['source_capacity_bytes']>=8*l,desc
 work,_=fp(m,n);assert o['reserved_work']==work,o
 poll=factor_polls(m,n,g)
 e=counts(g['counts'],dict(polls=poll,affine_reads=2*l,tail_zero_words=sum(m-k-1 for k in range(r)),source_hash_bytes=g['source_hash_bytes'],factor_hash_bytes=g['factor_hash_bytes'],packed_capacity_bytes=ac[0],tau_capacity_bytes=ac[1],perm_capacity_bytes=ac[2]))
 assert o['counts']==e,(o['counts'],e)
 return desc,orig,ids
def solve_check(o,desc,w,f,source_name):
 g=w['expected'];m,p=w['shape'];n=desc['shape'][1];np=n*p
 assert o['factor']==desc and o['rhs_shape']==[m,p] and o['output_shape']==[n,p] and o['residual_shape']==[1,p] and 'rank_tail_words'not in o,o
 ac=caps(o,[8*m,8*np,8*p]);assert ac==[o['scratch_capacity_bytes'],o['output_capacity_bytes'],o['residual_capacity_bytes']],o
 rhs=oid(o['rhs_owner_id']);x=oid(o['output_owner_id']);r=oid(o['residual_owner_id']);orig=oid(desc['source_owner_id']);fi=set(map(oid,desc['factor_owner_ids']))
 assert x!=r and not {x,r}&({rhs,orig}|fi) and o['rhs_owner_shared_with_retained_a']==(rhs==orig)==(w['rhs_name']==source_name),o
 assert o['rhs_capacity_bytes']>=8*m*p and o['rhs_capacity_bytes']%8==0,o
 assert o['distinct_input_bytes']==desc['source_capacity_bytes']+sum(desc['factor_capacity_bytes'])+(0 if rhs==orig else o['rhs_capacity_bytes']),o
 work,_=sp(m,n,p);assert o['reserved_work']==work,o
 e=counts(g['counts'],dict(polls=solve_polls(m,n,p,f,g),affine_reads=m*p,output_init_words=np,scratch_capacity_bytes=ac[0],x_capacity_bytes=ac[1],residual_capacity_bytes=ac[2],output_adopt_scan_words=np,residual_adopt_scan_words=p,output_adoptions=1,residual_adoptions=1))
 assert o['counts']==e,(o['counts'],e)
 return rhs,x,r
def success(g,c,data,raw):
 assert g['status']=='computed' and g['plan']=='native-dense-qr-ranked-v2' and g['profile']=='ordinary-f64-v1' and g['layout']=='column-major',g
 rec=g['receipt'];assert not any(k in rec for k in ('factor_calls','solve_calls','lu_operations','csc_sources','dense_factor_calls','dense_lu_operations','chol_factor_calls','chol_operations')),rec
 ins={p:x for _,p,x in c['inputs']};words=sum((len(x)-24)//8 for x in ins.values());owners=len(ins);assert rec['input_owners']==owners,rec
 ds=[];soids={};fids=set();rids=set();fc=sc=paid=0
 assert len(rec['qr_operations'])==len(c['ops']),rec
 for o,w in zip(rec['qr_operations'],c['ops']):
  assert o['kind']==w['kind'];paid+=o['reserved_work']
  if w['kind']=='factor':
   fc+=1;desc,orig,ids=factor_check(o,w);assert not set(ids)&(fids|set(soids.values()))
   if w['source']in soids:assert orig==soids[w['source']]
   else:soids[w['source']]=orig
   fids.update(ids);ds.append((desc,w['source'],w['expected']))
  else:
   sc+=1;desc,name,f=ds[w['factor_index']];rhs,x,r=solve_check(o,desc,w,f,name)
   if w['rhs_name']in soids:assert soids[w['rhs_name']]==rhs
   else:soids[w['rhs_name']]=rhs
   assert not {x,r}&(fids|rids|set(soids.values()));rids.update((x,r))
 assert (rec['qr_factor_calls'],rec['qr_solve_calls'],rec['qr_solution_calls'],rec['qr_residual_calls'])==(fc,sc,c['px'],c['pr']),rec
 scale=int(bool(c.get('computed_source')));add=int(bool(c['add']))
 assert rec['kernels_started']==fc+sc+c['px']+c['pr']+scale+add and rec['view_calls']==c['px']+c['pr'] and rec['scale_calls']==scale,rec
 assert rec['accepted_allocations']==owners+3*fc+3*sc+scale+add,rec
 shape=list(c['shape']);want=c['words'];np=len(want);expect=dict(kind='dense',dtype='f64',shape=shape)
 if c['stream']:
  expected=b'NVDENSE1'+U(shape[0])+U(shape[1])+raww(want);assert data==expected,'actual entire output mismatch'
  expect.update(encoding='nvdense1-le-f64',bytes=len(expected),sha256=H(expected))
  assert rec['output_bytes']==rec['disk_reserved_bytes']==len(expected) and rec['temporary_cleanup_pending']is False,rec
 else:expect.update(encoding='ieee754-binary64-hex-word',bits=list(map(bits,want)))
 assert g['variables']=={c['selected']:expect},(g['variables'],expect)
 total=3*words+paid+9*c['add']+4*c.get('computed_source',0)+(3*np+3 if c['stream']else np)
 assert rec['work_spent']==total,(rec,total)
 assert rec['payload_spent']==8*words+(len(data)if c['stream']else 0),rec
 assert rec['resident_peak_bytes']<=512<<20 and len(raw)<=rec['response_bound_bytes']+1,rec
STRICT_FAIL=S.fail
def fail(g,c):
 STRICT_FAIL(g,c)
 e=c['err']
 if e['kind']=='lower' and e['operation']=='factor':
  d=g['qr_detail'];p=d['rank_progress'];assert p==dict(completed_rank=e['g']['count_prefix'].get('pivots_completed',0),rank_tail_words=0,rank_reason=None,stopping_pivot_norm_bits=None),g
def main():
 S.cases=cases;S.success=success;S.fail=fail
 return S.main()
if __name__=='__main__':raise SystemExit(main())
