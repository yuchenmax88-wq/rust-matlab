#!/usr/bin/env python3
"""Independent native dense LU actual CLI, exact IEEE and Fraction references."""
import argparse,hashlib,json,struct,subprocess,time,math
from pathlib import Path
from fractions import Fraction as Q
import ieee_ref as R
U=R.u64; H=R.hexd; bits=R.hexword
def dense(carrier):return b'NVDENSE1'+U(carrier.shape[0])+U(carrier.shape[1])+R.raww(carrier.visible())
def arr(shape,words):return b'NVARRAY1'+bytes([len(shape)])+bytes(7)+b''.join(map(U,shape))+R.raww(words)
def unique(pairs):
 d={}
 for k,v in pairs:assert k not in d,(k,'duplicate JSON');d[k]=v
 return d
def invalid(x):raise AssertionError(('nonfinite JSON',x))
def cols(name,columns):return R.Carrier.raw_owned(name,(len(columns[0]),len(columns)),tuple(R.num(x)for c in columns for x in c))
def factor(name,A):return f'{name}=dense_lu({A});'
def solve(name,A,F,B):return f'{name}=dense_solve({A},{F},{B});'
def fp(n):
 nn=n*n;q=n*(n-1)//2;t=n*(n-1)*(2*n-1)//6
 sb=24+8*nn;fb=68+8*n+8*nn;hp=lambda x:x+64*((x+72)//64)
 poll=3+4*n+q+(nn+255)//256
 return nn+2*nn+5*nn+3*q+4*n+3*(q+n)+5*q+5*t+q+n+t+16*nn+1024+hp(sb)+hp(fb)+poll,poll
def sp(n,p):
 np=n*p;qp=n*(n-1)//2*p;poll=4+p+2*np+(np+255)//256
 return np+5*np+3*np+5*qp+4*qp+5*np+np+8*np+1536+poll,poll
def fref(A):
 g,state=R.factor(A);return g,state
def opf(A,g):
 return dict(kind='factor',source=A.owner,expected=g,n=A.shape[0])
def ops(findex,B,g):
 return dict(kind='solve',factor_index=findex,rhs_name=B.owner,expected=g,shape=B.shape)
def good(label,source,inputs,selected,shape,words,operations,add=0,stream=False):
 return dict(label=label,source=source,inputs=inputs,selected=selected,shape=shape,words=words,ops=operations,add=add,stream=stream)
def bad(label,source,inputs,err,selected='out',stream=False,flags=None):
 return dict(label=label,source=source,inputs=inputs,selected=selected,err=err,stream=stream,flags=flags or [])
def inputs(*a):return [(x.owner,x.owner+'.dense',dense(x))for x in a]
def pair(label,A,B,C,result='out',stream=False,same_path=False):
 f,state=fref(A);x=R.solve(state,B);y=R.solve(state,C)
 assert f['status']==x['status']==y['status']=='computed'
 xw=[int(i,16)for i in x['x_column_major']];yw=[int(i,16)for i in y['x_column_major']]
 sw=[R.add(a,b)for a,b in zip(xw,yw)]
 source=factor('F','A')+'G=F;'+('' if same_path else 'A2=A;')+solve('X','A2','G','B')+solve('Y','A','F','C')+'out=X+Y;'
 ins=inputs(A,B,C)
 if same_path:ins.append(('A2','A.dense',dense(A)))
 return good(label,source,ins,result,B.shape,{'X':xw,'Y':yw,'out':sw}[result],[opf(A,f),ops(0,B,x),ops(0,C,y)],add=len(sw),stream=stream)
def one(label,A,B):
 f,state=fref(A);x=R.solve(state,B)
 assert x['status']=='computed'
 return good(label,factor('F','A')+solve('out','A','F','B'),inputs(A,B),'out',B.shape,[int(v,16)for v in x['x_column_major']],[opf(A,f),ops(0,B,x)])
def failure_ref(g,op,fc=0,sc=0):
 assert g['status']=='refused',g
 code={
  ('SourceColumn','scale'):'R_A04_ZERO_SCALE',
  ('Pivot','pivot_abs_le_eps'):'R_A04_NEAR_PIVOT',
  ('PackRow','divide_scale'):'R_A04_A_NORMALIZATION_ERASURE' if g['reason']=='normalization_erasure' else 'R_A04_A_NORMALIZATION_NONFINITE',
  ('NormalizeColumn','divide_scale'):'R_A04_B_NORMALIZATION_ERASURE' if g['reason']=='normalization_erasure' else 'R_A04_B_NORMALIZATION_NONFINITE',
  ('BackRow','back_divide'):'R_A04_BACK_NONFINITE',
  ('BackRow','back_sum'):'R_A04_BACK_NONFINITE',
  ('BackRow','back_product'):'R_A04_BACK_NONFINITE',
  ('ForwardPivot','rhs_product'):'R_A04_FORWARD_NONFINITE',
  ('ForwardPivot','rhs_subtract'):'R_A04_FORWARD_NONFINITE',
 }.get((g['phase'],g['operation']))
 if g['reason']=='growth_threshold':code='R_A04_GROWTH'
 assert code,g
 return dict(kind='lower',operation=op,code=code,g=g,fc=fc,sc=sc)
def cases(scale):
 A=R.Carrier.owned('A',[[0,2],[1,1]])
 B=cols('B',[[2,2],[4,-1]]);C=cols('C',[[0,3],[-2,5]])
 for r in ('X','Y','out'):yield pair('pivot_multi_'+r,A,B,C,r)
 yield pair('pivot_multi_stream',A,B,C,stream=True)
 yield pair('same_path_alias',A,B,C,same_path=True)
 late=R.Carrier.owned('A',[[1,1,0],[1,1,1],[0,1,1]])
 yield pair('late_suffix_pivot',late,cols('B',[[1,2,3],[-2,4,0]]),cols('C',[[3,-5,2],[0,1,3]]))
 legacy=R.Carrier.owned('A',[[0,2,1],[1,1,0],[2,0,4]])
 yield pair('legacy_two_swap_exact',legacy,cols('B',[[-1,-1,14],[10,3,6]]),cols('C',[[14,13,5],[0,-2,1]]))
 yield one('nondyadic_scale',R.Carrier.owned('A',[[1,3],[2,1]]),cols('B',[[14,13],[-0.,1]]))
 yield one('signed_zero_scalar',R.Carrier.owned('A',[[-3]]),cols('B',[[0.],[-0.],[6],[-6],[1]]))
 yield one('signed_zero_first_tie',R.Carrier.owned('A',[[1,-0.],[-1,1]]),cols('B',[[0.,-0.],[-0.,0.],[1,-1]]))
 # Original A as actual RHS, physically shared source; no repeated allocation.
 f,state=fref(A);x=R.solve(state,A)
 yield good('source_as_rhs',factor('F','A')+solve('out','A','F','A'),inputs(A),'out',A.shape,[int(v,16)for v in x['x_column_major']],[opf(A,f),ops(0,A,x)])
 # Two genuine factors simultaneously alive; both actual descriptor/digest
 # identical mathematically, owner identities must not be identical.
 x=R.solve(state,B);y=R.solve(state,C)
 yield good('two_factor_owners',factor('F','A')+factor('G','A')+solve('X','A','G','B')+solve('Y','A','F','C')+'out=X+Y;',inputs(A,B,C),'out',B.shape,[R.add(int(a,16),int(b,16))for a,b in zip(x['x_column_major'],y['x_column_major'])],[opf(A,f),opf(A,f),ops(1,B,x),ops(0,C,y)],add=4)
 # A as native computed canonical dense from real existing scale kernel.
 comp=one('computed_source',A,B);comp['source']='A=scale_f64(A0,1);'+comp['source'];comp['inputs']=[('A0','A0.dense',dense(A)),('B','B.dense',dense(B))];comp['computed_source']=4;yield comp
 eps=R.num(Q(1,1<<47))
 for label,aa in [
   ('pivot_equal_threshold',R.Carrier.raw_owned('A',(2,2),(R.ONE,R.PZ,R.PZ,eps))),
   ('pivot_next_down',R.Carrier.raw_owned('A',(2,2),(R.ONE,R.PZ,R.PZ,eps-1))),
   ('singular_after_pivot',R.Carrier.owned('A',[[1,1],[1,1]])),
   ('zero_matrix',R.Carrier.owned('A',[[0.,-0.],[-0.,0.]])),
   ('a_normalization_erasure',R.Carrier.raw_owned('A',(2,2),(R.MAX,R.PZ,R.MIN|R.SIGN,R.MAX))),
 ]:
  fail,_=fref(aa);yield bad(label,factor('F','A')+solve('out','A','F','B'),inputs(aa,B),failure_ref(fail,'factor'),stream=True)
 near=R.Carrier.raw_owned('A',(2,2),(R.ONE,R.PZ,R.PZ,eps+1))
 yield one('pivot_next_up',near,R.Carrier.raw_owned('B',(2,1),(R.num(2),eps+1)))
 for label,aa,bb in [
   ('b_normalization_erasure',R.Carrier.raw_owned('A',(1,1),(R.MAX,)),R.Carrier.raw_owned('B',(1,1),(R.MIN,))),
   ('b_normalization_overflow',R.Carrier.raw_owned('A',(1,1),(R.MIN,)),R.Carrier.raw_owned('B',(1,1),(R.MAX,))),
   ('back_divide_overflow',near,R.Carrier.raw_owned('B',(2,1),(R.PZ,R.MAX))),
 ]:
  _,st=fref(aa);s=R.solve(st,bb);yield bad(label,factor('F','A')+solve('out','A','F','B'),inputs(aa,bb),failure_ref(s,'solve',1),stream=True)
 _,st=fref(near);badR=R.Carrier.raw_owned('C',(2,1),(R.PZ,R.MAX));ok=R.Carrier.raw_owned('B',(2,1),(R.num(2),eps+1))
 yield bad('second_solve_failure',factor('F','A')+solve('X','A','F','B')+solve('out','A','F','C'),inputs(near,ok,badR),failure_ref(R.solve(st,badR),'solve',1,1),stream=True)
 ins=inputs(A,B,C)+[('A2','equal.dense',dense(A))]
 yield bad('wrong_original_equal_bytes',factor('F','A')+solve('out','A2','F','B'),ins,dict(kind='source',operation='solve',fc=1,sc=0),stream=True)
 yield bad('wrong_original_after_solve',factor('F','A')+solve('X','A','F','B')+solve('out','A2','F','C'),ins,dict(kind='source',operation='solve',fc=1,sc=1),stream=True)
 for label,source,ins_,selected in [
  ('nonsquare',factor('F','A')+solve('out','A','F','B'),inputs(R.Carrier.owned('A',[[1,2,3],[3,2,1]]),B),'out'),
  ('zero_axes',factor('F','A')+solve('out','A','F','B'),[('A','A.array',arr((0,0),[])),('B','B.array',arr((0,1),[]))],'out'),
  ('rhs_wrong_shape',factor('F','A')+solve('out','A','F','B'),inputs(A,cols('B',[[1,2,3]])),'out'),
  ('rhs_zero_cols',factor('F','A')+solve('out','A','F','B'),inputs(A)+[('B','B.array',arr((2,0),[]))],'out'),
  ('factor_selected',factor('F','A'),inputs(A),'F'),
  ('factor_add',factor('F','A')+'out=F+F;',inputs(A),'out'),
  ('factor_index',factor('F','A')+'out=F(:,1);',inputs(A),'out'),
  ('factor_nonfactor',solve('out','A','A','B'),inputs(A,B),'out'),
  ('noncanonical_rhs',factor('F','A')+'V=nd_slice(B,1,2,2,-1);'+solve('out','A','F','V'),inputs(A,B),'out'),
  ('structured_scope','if lt(0,1);'+factor('F','A')+'out=B;else;'+factor('F','A')+'out=B;end',inputs(A,B),'out'),
 ]:
  yield bad(label,source,ins_,dict(kind='scope'),selected=selected,stream=label=='factor_selected')
 yield bad('fast_scope',factor('F','A')+solve('out','A','F','B'),inputs(A,B),dict(kind='scope'),flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'])
 # Explicitly deferred dense LU + CSC ops in same primary script.
 csc=b'NVCSC001'+U(2)+U(2)+U(2)+b''.join(map(U,[0,1,2,0,1]))+R.raww([R.ONE,R.ONE])
 v=cols('v',[[1,2]])
 yield bad('mixed_dense_sparse_scope',factor('F','A')+solve('X','A','F','B')+'out=spmv(S,v);',inputs(A,B,v)+[('S','S.csc',csc)],dict(kind='scope'))
 repl=bad('persistent_factor_scope',factor('F','A'),inputs(A),dict(kind='scope'));repl['repl']=True;yield repl
 if scale:
  for n in (512,1024):yield scale_case(n)

def scale_case(n):
 # Upper triangular with EVERY strict-upper entry nonzero 2^-12, hence
 # n(n-1)/2 real off-diagonal coefficients, strict row dominance. Actual
 # dense A04 algorithm still visits every packed row/suffix and all n^3 terms.
 # Scale=1, all pivots +1, eliminated multipliers +0, raw packed U=A.
 off=R.num(Q(1,4096));words=tuple(R.ONE if i==j else off if i<j else R.PZ for j in range(n)for i in range(n))
 A=R.Carrier.raw_owned('A',(n,n),words);pack=tuple(R.ONE if i==j else off if i<j else R.PZ for i in range(n)for j in range(n))
 src=R.identity_source(n,A);facdg=R.identity_factor(n,R.ONE,src,list(range(n)),pack);q=n*(n-1)//2;t=n*(n-1)*(2*n-1)//6
 fc=dict(full_source_scan_words=n*n,source_visible_scale_words=n*n,normalization_attempts=n*n,normalized_coefficients=n*n,pivot_search_comparisons=q,pivots_completed=n,pivot_active_growth_checks=q+n,pivot_suffix_swaps=0,multiplier_divisions=q,coefficient_products=t,coefficient_subtractions=t,coefficient_growth_checks=t)
 g=dict(status='computed',source_digest=src.hex(),factor_digest=facdg,scale_raw=bits(R.ONE),eps_raw=bits(R.num(Q(n,1<<48))),counts=fc,pivots=list(range(n)),source_hash_bytes=24+8*n*n,factor_hash_bytes=68+8*n+8*n*n)
 def rhs_and_ref(name,xs):
  b=[];xw=[]
  for x in xs:
   tail=0;line=[]
   for i in range(n-1,-1,-1):
    line.append(Q(x[i])+Q(tail,4096));tail+=x[i]
   line.reverse()
   # Different formula from the suffix recurrence confirms representative
   # positions (all values later checked as exact residual after actual solve).
   for i in (0,1,n//2,n-1):assert line[i]==Q(x[i])+sum(map(Q,x[i+1:]))/4096
   b.extend(line);xw.extend(R.num(v)for v in x)
  p=len(xs);B=R.Carrier.raw_owned(name,(n,p),tuple(R.num(v)for v in b))
  np=n*p;qp=q*p
  c=dict(full_rhs_scan_words=np,rhs_normalization_attempts=np,normalized_rhs_words=np,forward_pivots_completed=np,forward_row_swaps=0,forward_products=qp,forward_subtractions=qp,back_products=qp,back_adds=qp,back_numerator_subtractions=np,back_divisions=np,back_rows_completed=np)
  s=dict(status='computed',shape=[n,p],x_column_major=[bits(w)for w in xw],counts=c,rhs_owner_shared_with_retained_a=False,exact_residual={'residual_inf':['0','1'],'forward_error_inf':['0','1']})
  return B,s,xw
 B,x,xw=rhs_and_ref('B',[[i%17-8 for i in range(n)],[(i*3)%13-6 for i in range(n)]])
 C,y,yw=rhs_and_ref('C',[[i%11-5 for i in range(n)],[4-(i*5)%9 for i in range(n)]])
 w=[R.add(a,b)for a,b in zip(xw,yw)]
 result=good(f'true_dense_{n}',factor('F','A')+'G=F;A2=A;'+solve('X','A2','G','B')+solve('Y','A','F','C')+'out=X+Y;',inputs(A,B,C),'out',(n,2),w,[opf(A,g),ops(0,B,x),ops(0,C,y)],add=2*n,stream=True)
 result['scale']=n
 # Exact original residual of each independent actual numerical solution
 # is zero if every returned value matches independent reference, plus
 # independent combined original residual checked directly on actual output.
 return result

def oid(x):
 assert set(x)=={'slot','generation'} and all(type(v)==int and v>=0 for v in x.values()),x
 return tuple(x[k]for k in ('slot','generation'))
def check_factor(op,w):
 g=w['expected'];n=w['n'];desc=op['descriptor']
 assert desc['algorithm']=='dense-lu-pp-suffix-v1' and desc['profile']=='ordinary-f64-v1' and desc['shape']==[n,n],desc
 for k in ('source_digest','factor_digest'):assert desc[k]==g[k],(k,desc,g)
 assert desc['scale_bits']==g['scale_raw'] and desc['eps_bits']==g['eps_raw'],desc
 assert desc['source_capacity_bytes']>=8*n*n and desc['source_capacity_bytes']%8==0,desc
 req=[8*n*n,8*n];actual=op['actual_capacity_bytes']
 assert op['requested_bytes']==req and len(actual)==2 and all(type(v)==int and v>=a and v%8==0 for v,a in zip(actual,req)),op
 assert desc['factor_capacity_bytes']==actual and len(desc['factor_owner_ids'])==2,desc
 ids=[oid(i)for i in desc['factor_owner_ids']];orig=oid(desc['source_owner_id'])
 assert len({*ids,orig})==3,desc
 work,polls=fp(n);assert op['reserved_work']==work,op
 exp=dict(g['counts'],affine_reads=2*n*n,polls=polls,source_hash_bytes=g['source_hash_bytes'],factor_hash_bytes=g['factor_hash_bytes'],packed_capacity_bytes=actual[0],pivot_capacity_bytes=actual[1])
 assert op['counts']==exp,(op['counts'],exp)
 return desc,ids,orig
def check_solve(op,desc,w):
 g=w['expected'];n,p=w['shape'];np=n*p
 assert op['factor']==desc and op['rhs_shape']==[n,p],op
 outcap=op['output_capacity_bytes'];rhscap=op['rhs_capacity_bytes']
 assert op['requested_bytes']==[8*np] and op['actual_capacity_bytes']==[outcap] and outcap>=8*np and rhscap>=8*np,op
 rhs,out=oid(op['rhs_owner_id']),oid(op['output_owner_id']);orig=oid(desc['source_owner_id'])
 assert op['rhs_owner_shared_with_retained_a']==g['rhs_owner_shared_with_retained_a']==(rhs==orig),op
 assert out not in {rhs,orig,*map(oid,desc['factor_owner_ids'])},op
 expect=desc['source_capacity_bytes']+sum(desc['factor_capacity_bytes'])+(0 if rhs==orig else rhscap)
 assert op['distinct_input_bytes']==expect,op
 work,polls=sp(n,p);assert op['reserved_work']==work,op
 exp=dict(g['counts'],affine_reads=np,polls=polls,output_capacity_bytes=outcap,output_adopt_finite_scan=np,output_adoptions=1)
 assert op['counts']==exp,(op['counts'],exp)
 return rhs,out
def success(g,c,data,raw):
 assert g['status']=='computed' and g['plan']=='native-dense-lu-v1' and g['profile']=='ordinary-f64-v1' and g['layout']=='column-major',g
 rec=g['receipt'];assert not any(k in rec for k in ('factor_calls','solve_calls','lu_operations','csc_sources')),rec
 ins={p:x for _,p,x in c['inputs']};words=sum((len(x)-24)//8 for x in ins.values());owners=len(ins)
 assert rec['input_owners']==owners,rec
 ds=[];soids={};fids=set();rids=set();fcount=scount=paid=0
 assert len(rec['dense_lu_operations'])==len(c['ops'])
 for o,w in zip(rec['dense_lu_operations'],c['ops']):
  assert o['kind']==w['kind'];paid+=o['reserved_work']
  if w['kind']=='factor':
   fcount+=1;desc,ids,orig=check_factor(o,w);assert not set(ids)&fids
   if w['source'] in soids:assert soids[w['source']]==orig
   soids[w['source']]=orig;fids.update(ids);ds.append(desc)
  else:
   scount+=1;rhs,out=check_solve(o,ds[w['factor_index']],w)
   if w['rhs_name'] in soids:assert rhs==soids[w['rhs_name']],o
   else:soids[w['rhs_name']]=rhs
   assert out not in fids|rids|set(soids.values()),o;rids.add(out)
 assert (rec['dense_factor_calls'],rec['dense_solve_calls'])==(fcount,scount),rec
 scale=int(bool(c.get('computed_source')));add=int(bool(c['add']))
 assert rec['kernels_started']==fcount+scount+scale+add and rec['scale_calls']==scale,rec
 assert rec['accepted_allocations']==owners+2*fcount+scount+scale+add,rec
 shape=list(c['shape']);want=c['words'];np=len(want);expect=dict(kind='dense',dtype='f64',shape=shape)
 if c['stream']:
  expected=b'NVDENSE1'+U(shape[0])+U(shape[1])+R.raww(want);assert data==expected,'actual output entire raw words mismatch'
  expect.update(encoding='nvdense1-le-f64',bytes=len(expected),sha256=H(expected))
  assert rec['output_bytes']==rec['disk_reserved_bytes']==len(expected) and rec['temporary_cleanup_pending'] is False
 else:expect.update(encoding='ieee754-binary64-hex-word',bits=[bits(w)for w in want])
 assert g['variables']=={c['selected']:expect},(g['variables'],expect)
 total=3*words+paid+9*c['add']+4*c.get('computed_source',0)+(3*np+3 if c['stream'] else np)
 assert rec['work_spent']==total,(rec,total)
 assert rec['payload_spent']==8*words+(len(data)if c['stream'] else 0),rec
 assert rec['resident_peak_bytes']<=512<<20 and len(raw)<=rec['response_bound_bytes']+1,rec
 if c.get('scale'):
  n=c['scale'];raw=struct.unpack('<'+'Q'*(2*n),data[24:])
  b,c_rhs=[struct.unpack('<'+'Q'*(2*n),x[24:])for name,p,x in c['inputs'] if name in ('B','C')]
  for j in range(2):
   tail=Q(0)
   for i in range(n-1,-1,-1):
    v=R.value(raw[j*n+i]);rhs=R.value(b[j*n+i])+R.value(c_rhs[j*n+i])
    assert v+tail/4096==rhs,(i,j,v,tail,rhs)
    tail+=v
def fail(g,c):
 e=c['err'];assert g['status']=='error' and 'variables' not in g and 'receipt' not in g,g
 if e['kind']=='scope':
  assert g['code'] in ('R_NATIVE_DENSE_LU_SCOPE','R_NATIVE_DENSE_LU_SHAPE','R_NATIVE_GEMM_BACKEND_UNAVAILABLE'),g
  assert g['kernels_started']==0,g
  return
 assert g['code']=='R_NATIVE_DENSE_LU' and g['stage']=='execute',g
 d=g['dense_lu_detail']
 assert (d['operation'],d['stage'],d['dense_factor_calls'],d['dense_solve_calls'])==(e['operation'],e['kind'],e['fc'],e['sc']),g
 assert g['kernels_started']==1+e['fc']+e['sc'],g
 if e['kind']=='source':
  assert isinstance(d['code'],str) and ('SOURCE' in d['code'] or 'source' in d['code']),g
  return
 w=e['g'];phase={'SourceColumn':'source_column','Pivot':'pivot','PackRow':'pack_row','NormalizeColumn':'normalize_column','BackRow':'back_row','ForwardPivot':'forward_pivot'}[w['phase']]
 assert (d['code'],d['phase'],d['lower_stage'],d['lower_operation'],d['raw_word_bits'])==(e['code'],phase,e['operation'],w['operation'],w['raw_word']),g
 if w['row'] is not None:assert d['row']==w['row'],g
 if w['column'] is not None:assert d['col' if e['operation']=='factor' else 'rhs_col']==w['column'],g
 if w['pivot_step'] is not None:assert d['pivot']==w['pivot_step'],g
 for k,v in w['counts_prefix'].items():assert d['counts_prefix'][k]==v,(k,d,w)
def main():
 a=argparse.ArgumentParser();a.add_argument('exe',type=Path);a.add_argument('out',type=Path);a.add_argument('--scale',action='store_true');args=a.parse_args()
 root=args.out.resolve();root.mkdir(parents=True,exist_ok=False);exe=args.exe.resolve();rows=[]
 for c in cases(args.scale):
  d=root/c['label'];d.mkdir();src=d/'source.rscript';src.write_text(c['source'],encoding='ascii');out=d/'result.nvdense';paths={}
  cmd=[str(exe),'calc',str(src),'--result',c['selected'],'--resident-bytes',str(512<<20),'--work-credits','4000000000','--payload-bytes',str(64<<20),'--metadata-bytes',str(64<<20)]
  if c.get('repl'):cmd=[str(exe),'repl','--native-session','--resident-bytes',str(512<<20),'--work-credits','4000000000','--payload-bytes',str(64<<20),'--metadata-bytes',str(64<<20),'--disk-bytes','0','--owner-slots','32']
  if c['stream']:cmd+=['--output',str(out),'--disk-bytes',str(16<<20)]
  cmd+=c.get('flags',[])
  for n,p,x in c['inputs']:
   if p in paths:assert paths[p]==x
   else:paths[p]=x;(d/p).write_bytes(x)
   cmd+=['--native-input',n+'='+str(d/p)]
  before=set(d.iterdir());t=time.monotonic();r=subprocess.run(cmd,input=(c['source']+'\n:quit\n').encode('ascii')if c.get('repl')else None,capture_output=True,timeout=240);elapsed=time.monotonic()-t
  raw=r.stdout;data=out.read_bytes()if out.exists()else None;line=dict(label=c['label'],exit=r.returncode,seconds=elapsed,source_sha256=H(src.read_bytes()),input_sha256={p:H(v)for p,v in paths.items()},stdout_sha256=H(raw),output_sha256=H(data)if data is not None else None)
  try:
   assert not r.stderr,r.stderr[:500]
   assert raw.endswith(b'\n') and len(raw.splitlines())==1,raw[:500]
   g=json.loads(raw,object_pairs_hook=unique,parse_constant=invalid);assert g['schema']==3 and g['scope']=='typed-calc-v1',g
   assert all((d/p).read_bytes()==x for p,x in paths.items()) and src.read_text(encoding='ascii')==c['source'],'immutable source/input'
   if 'err'in c:assert r.returncode==(0 if c.get('repl')else 2) and data is None and set(d.iterdir())==before;fail(g,c)
   else:assert r.returncode==0 and set(d.iterdir())==before|({out}if c['stream']else set());success(g,c,data,raw)
   line.update(passed=True,response=g)
  except Exception as e:line.update(passed=False,failure=str(e),stderr=r.stderr[:1000].decode('utf-8','replace'))
  (d/'stdout.json').write_bytes(raw);(d/'stderr.txt').write_bytes(r.stderr);rows.append(line)
  print(json.dumps({k:v for k,v in line.items()if k!='response'},sort_keys=True),flush=True)
 result=dict(total=len(rows),passed=sum(x['passed']for x in rows),failed=sum(not x['passed']for x in rows),cases=rows)
 (root/'actual-score.json').write_text(json.dumps(result,sort_keys=True,indent=2)+'\n');print(json.dumps({k:v for k,v in result.items()if k!='cases'}),flush=True)
 return bool(result['failed'])
if __name__=='__main__':raise SystemExit(main())
