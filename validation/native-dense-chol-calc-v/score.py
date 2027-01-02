#!/usr/bin/env python3
"""N7c1 independent actual native dense SPD Cholesky verifier."""
import argparse,hashlib,json,struct,subprocess,time,runpy,re
from pathlib import Path
from fractions import Fraction as Q
P=Path(__file__).resolve().parent
R=runpy.run_path(str(P/'runtime-chol-v1-oracle.py'),run_name='independent_chol')
R['load_refs'](P/'runtime-qr-v1-oracle.py',P/'runtime-factor-v1-oracle.py')
# runpy returns a snapshot; imported globals populated by load_refs live in
# function global dictionary.
R=R['factor'].__globals__
O=runpy.run_path(str(P/'runtime-chol-v1-quote-polls.py'),run_name='independent_quote')
U=R['u64'];H=R['hexd'];bits=R['hexword'];raww=R['raww'];num=R['num'];C=R['Carrier'];Bcols=R['Bcols'];PZ=R['PZ'];NZ=R['NZ'];ONE=R['ONE'];MIN=R['MIN'];MAX=R['MAX']
def dense(c):return b'NVDENSE1'+U(c.shape[0])+U(c.shape[1])+raww(c.visible())
def arr(shape,words):return b'NVARRAY1'+bytes([len(shape)])+bytes(7)+b''.join(map(U,shape))+raww(words)
def unique(pairs):
 d={}
 for k,v in pairs:assert k not in d,(k,'duplicate JSON');d[k]=v
 return d
def invalid(x):raise AssertionError(('nonfinite JSON',x))
def ftext(name,A):return f'{name}=dense_chol({A});'
def stext(name,A,F,B):return f'{name}=dense_chol_solve({A},{F},{B});'
def stats(n):
 assert n>=1;q,r=divmod(n-1,256)
 row=256*q*(q+1)//2+r*(q+1)
 weighted=65536*q*(q+1)*(q-1)//3+32896*q*(q+1)//2+(q+1)*(256*q*r+r*(r+1)//2) if q else r*(r+1)//2
 return row+(n+255)//256,n*row-weighted,row
for n in (1,2,255,256,257,512,513,1024,1025):
 assert stats(n)==(sum((n-j+255)//256 for j in range(n)),sum((n-j)*((j+255)//256)for j in range(n)),sum((j+255)//256 for j in range(n)))
def fp(n):
 nn=n*n;s=n*(n+1)//2;t=n*(n-1)//2;d=n*(n-1)*(n+1)//6;pc,fc,rc=stats(n);hp=lambda x:x+64*((x+72)//64)
 poll=8+(nn+255)//256+n*((n+255)//256)+2*pc+s+fc
 v=nn+2*nn+2*n+2*t+8*(nn+t)+5*s+8*s+4*d+6*d+8*s+3*n+4*s+12*n+2*t+hp(29+8*nn)+hp(79+8*s)+1536+64*n+poll
 assert (v,poll)==(O['factor_quote'](n,nn)['work'],O['factor_quote'](n,nn)['poll_max'])
 return v,poll
def sp(n,p):
 np=n*p;t=n*(n-1)//2;_,_,rc=stats(n)
 poll=6+(np+255)//256+p*((n+255)//256+2*n+2*rc)
 v=np+5*np+8*np+8*t*p+8*t*p+4*t*p+24*np+12*np+8*np+np+1536+64*n+poll
 assert (v,poll)==(O['solve_quote'](n,p,n*n,np,False)['work'],O['solve_quote'](n,p,n*n,np,False)['poll_max'])
 return v,poll
def fref(A):
 g,state=R['factor'](A);truth,ldl=R['exact_ldl'](A)
 if state:assert truth['spd'];R['factor_math'](state)
 return g,state,ldl
def sref(st,B,truth):return R['solve'](st,B,truth)
def inp(*a):return [(x.owner,x.owner+'.dense',dense(x))for x in a]
def of(A,g):return dict(kind='factor',source=A.owner,n=A.shape[0],expected=g)
def os(i,B,g):return dict(kind='solve',factor_index=i,rhs_name=B.owner,shape=B.shape,expected=g)
def good(label,source,ins,selected,shape,words,ops,add=0,stream=False):return dict(label=label,source=source,inputs=ins,selected=selected,shape=shape,words=words,ops=ops,add=add,stream=stream)
def bad(label,source,ins,e,selected='out',stream=False,flags=None):return dict(label=label,source=source,inputs=ins,selected=selected,err=e,stream=stream,flags=flags or [])
def wordlist(g):return [int(x,16)for x in g['x_column_major']]
def pair(label,A,B,D,result='out',stream=False,same_path=False):
 f,st,t=fref(A);x=sref(st,B,t);y=sref(st,D,t)
 v=wordlist(x);w=wordlist(y);z=[R['add'](a,b)for a,b in zip(v,w)]
 script=ftext('F','A')+'G=F;'+('' if same_path else 'A2=A;')+stext('X','A2','G','B')+stext('Y','A','F','C')+'out=X+Y;'
 ins=inp(A,B,D)
 if same_path:ins.append(('A2','A.dense',dense(A)))
 return good(label,script,ins,result,B.shape,{'X':v,'Y':w,'out':z}[result],[of(A,f),os(0,B,x),os(0,D,y)],add=len(z),stream=stream)
def one(label,A,B):
 f,st,t=fref(A);x=sref(st,B,t)
 return good(label,ftext('F','A')+stext('out','A','F','B'),inp(A,B),'out',B.shape,wordlist(x),[of(A,f),os(0,B,x)])
def lower(g,op,fc=0,sc=0,shape=None):
 assert g['status']=='refused',g
 code={'source_nonpositive_diagonal':'R_A04_CHOL_DIAGONAL_NONPOSITIVE','source_asymmetric':'R_A04_CHOL_NOT_SYMMETRIC','nonpositive_schur_diagonal':'R_A04_CHOL_NOT_SPD','pivot_guard':'R_A04_CHOL_NEAR_PIVOT'}.get(g['reason'])
 if g['reason']=='normalization_erasure':code='R_A04_CHOL_'+('A'if op=='factor'else'B')+'_NORMALIZATION_ERASURE'
 if g['reason']=='nonfinite_arithmetic':code='R_A04_CHOL_'+(('A'if op=='factor'else'B')+'_NORMALIZATION_NONFINITE' if g['operation']=='normalize_divide'else('FACTOR'if op=='factor'else'SOLVE')+'_NONFINITE')
 assert code,g
 return dict(kind='lower',operation=op,code=code,g=g,fc=fc,sc=sc,shape=shape)
def cases(scale):
 A=C.owned('A',[[4,2],[2,10]]);B=Bcols('B',[[2,4],[6,-1]]);D=Bcols('C',[[3,5],[-4,2]])
 for r in ('X','Y','out'):yield pair('spd_multi_'+r,A,B,D,r)
 yield pair('spd_multi_stream',A,B,D,stream=True)
 yield pair('same_path_alias',A,B,D,same_path=True)
 legacy=R['baseA']('A');yield pair('legacy_exact_3x3',legacy,Bcols('B',[[-4,-3,12],[-8,18,20]]),Bcols('C',[[1,2,3],[8,-4,2]]))
 for tag,a in [('mirror_plus_minus',[[2,'0'],['-0',1]]),('mirror_minus_plus',[[2,'-0'],['0',1]])]:
  yield one(tag,C.owned('A',a),Bcols('B',[['-0','0'],['0','-0'],[4,-2]]))
 for e in (900,-1000):
  a=R['p2scale'](legacy,'A',e);b=R['p2scale'](R['baseB']('B'),'B',e);yield one('power2_scale_'+str(e),a,b)
 yield one('tiny_independent_diagonal',C.owned('A',[[1,0],[0,bits(MIN)]]),Bcols('B',[[1,bits(MIN)]]))
 yield one('ordinary_finite_underflow',C.owned('A',[[1,bits(MIN)],[bits(MIN),1]]),Bcols('B',[[bits(MIN),1]]))
 f,st,t=fref(A);x=sref(st,A,t)
 yield good('source_as_rhs',ftext('F','A')+stext('out','A','F','A'),inp(A),'out',A.shape,wordlist(x),[of(A,f),os(0,A,x)])
 x=sref(st,B,t);y=sref(st,D,t);z=[R['add'](a,b)for a,b in zip(wordlist(x),wordlist(y))]
 yield good('two_factors',ftext('F','A')+ftext('G','A')+stext('X','A','G','B')+stext('Y','A','F','C')+'out=X+Y;',inp(A,B,D),'out',B.shape,z,[of(A,f),of(A,f),os(1,B,x),os(0,D,y)],add=4)
 c=one('computed_source',A,B);c['source']='A=scale_f64(A0,1);'+c['source'];c['inputs']=[('A0','A0.dense',dense(A)),('B','B.dense',dense(B))];c['computed_source']=4;yield c
 edge=num(Q(1)-Q(1,1<<47))
 yield one('guard_next_down_accepted',C.owned('A',[[1,bits(edge-1)],[bits(edge-1),1]]),Bcols('B',[[1,1]]))
 for name,a in [
 ('asymmetry_erased_by_normalization',[[3,'3fe8000000000001'],['3fe8000000000002',2]]),
 ('mirror_precedence',[[2,1],['3ff0000000000001',0]]),('diag_precedence',[[0,1],[2,2]]),
 ('negative_zero_diag',[[2,0],[0,'-0']]),('negative_diag',[[2,0],[0,-1]]),
 ('semidefinite',[[1,1],[1,1]]),('indefinite_positive_diag',[[1,2],[2,1]]),
 ('near_guard',[[1,Q(1)-Q(1,1<<52)],[Q(1)-Q(1,1<<52),1]]),
 ('guard_equal',[[1,bits(edge)],[bits(edge),1]]),('guard_next_up',[[1,bits(edge+1)],[bits(edge+1),1]]),
 ('source_normalization_erasure',[[bits(MAX),0],[0,bits(MIN)]])
 ]:
  a=C.owned('A',a);g,_,_=fref(a);yield bad(name,ftext('F','A')+stext('out','A','F','B'),inp(a,B),lower(g,'factor',shape=a.shape),stream=True)
 tiny=Q(1,1<<1000);huge=Q(1<<900)
 for name,a,bb in [('rhs_normalize_overflow',[[tiny,0],[0,tiny]],[[tiny,tiny],[bits(MAX),0]]),('rhs_normalize_erasure',[[huge,0],[0,huge]],[[huge,huge],[bits(MIN),0]]),('forward_overflow',[[1,0],[0,tiny]],[[1,tiny],[0,bits(MAX)]]),('backward_overflow',[[1,0],[0,tiny]],[[1,tiny],[0,bits(R['rn'](R['value'](MAX)*Q(1,1<<500))) ]])]:
  a=C.owned('A',a);bb=Bcols('B',bb);_,st,t=fref(a);g=sref(st,bb,t)
  yield bad(name,ftext('F','A')+stext('out','A','F','B'),inp(a,bb),lower(g,'solve',1,shape=bb.shape),stream=True)
 a=C.owned('A',[[tiny,0],[0,tiny]]);b=Bcols('B',[[tiny,tiny]]);d=Bcols('C',[[bits(MAX),0]])
 _,st,t=fref(a);g=sref(st,d,t)
 yield bad('second_solve_failure',ftext('F','A')+stext('X','A','F','B')+stext('out','A','F','C'),inp(a,b,d),lower(g,'solve',1,1,shape=d.shape),stream=True)
 ins=inp(A,B,D)+[('A2','equal.dense',dense(A))]
 yield bad('wrong_original_equal_bytes',ftext('F','A')+stext('out','A2','F','B'),ins,dict(kind='source',operation='solve',fc=1,sc=0),stream=True)
 yield bad('wrong_original_after_solve',ftext('F','A')+stext('X','A','F','B')+stext('out','A2','F','C'),ins,dict(kind='source',operation='solve',fc=1,sc=1),stream=True)
 for label,source,ins_,selected in [
 ('nonsquare',ftext('F','A')+stext('out','A','F','B'),inp(C.owned('A',[[1,2,3],[3,2,1]]),B),'out'),
 ('zero_axes',ftext('F','A')+stext('out','A','F','B'),[('A','A.array',arr((0,0),[])),('B','B.array',arr((0,1),[]))],'out'),
 ('rhs_wrong_shape',ftext('F','A')+stext('out','A','F','B'),inp(A,Bcols('B',[[1,2,3]])),'out'),
 ('rhs_zero_cols',ftext('F','A')+stext('out','A','F','B'),inp(A)+[('B','B.array',arr((2,0),[]))],'out'),
 ('factor_selected',ftext('F','A'),inp(A),'F'),
 ('factor_add',ftext('F','A')+'out=F+F;',inp(A),'out'),
 ('factor_index',ftext('F','A')+'out=F(:,1);',inp(A),'out'),
 ('factor_nonfactor',stext('out','A','A','B'),inp(A,B),'out'),
 ('noncanonical_rhs',ftext('F','A')+'V=nd_slice(B,1,2,2,-1);'+stext('out','A','F','V'),inp(A,B),'out'),
 ('structured_scope','if lt(0,1);'+ftext('F','A')+'out=B;else;'+ftext('F','A')+'out=B;end',inp(A,B),'out'),
 ('mixed_lu',ftext('F','A')+'G=dense_lu(A);'+stext('out','A','F','B'),inp(A,B),'out')
 ]:yield bad(label,source,ins_,dict(kind='scope'),selected=selected,stream=label=='factor_selected')
 yield bad('fast_scope',ftext('F','A')+stext('out','A','F','B'),inp(A,B),dict(kind='scope'),flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'])
 csc=b'NVCSC001'+U(2)+U(2)+U(2)+b''.join(map(U,[0,1,2,0,1]))+raww([ONE,ONE])
 yield bad('mixed_sparse',ftext('F','A')+stext('X','A','F','B')+'out=spmv(S,v);',inp(A,B,Bcols('v',[[1,2]]))+[('S','S.csc',csc)],dict(kind='scope'))
 repl=bad('persistent_factor_scope',ftext('F','A'),inp(A),dict(kind='scope'));repl['repl']=True;yield repl
 if scale:
  for n in (512,1024):yield scale_case(n)

def scale_case(n):
 # Exact SPD by L*L^T: L00=1, L_i0=1/2, L_ii=1/2, i>0,
 # all other strict lower zero. Thus A fully nonzero (including every
 # offdiagonal), A00=1, Aii=.5, Ai0=.5, remaining Aij=.25.
 # All operations exact dyadics, scale=1; no condition certificate claimed.
 half=num(Q(1,2));quarter=num(Q(1,4))
 words=tuple(ONE if i==j==0 else half if i==j or i==0 or j==0 else quarter for j in range(n)for i in range(n))
 a=C.raw_owned('A',(n,n),words)
 pack=tuple(ONE if i==j==0 else half if j==0 or i==j else PZ for j in range(n)for i in range(j,n))
 threshold=num(Q(n,1<<47));sd=hashlib.sha256(b'NV-A04-CHOL-A-F64-v1\0'+U(n)+raww(words)).digest()
 fd=H(b'NV-A04-CHOL-LLT-Ord-v1\0'+U(n)+U(ONE)+U(threshold)+sd+raww(pack))
 s=n*(n+1)//2;t=n*(n-1)//2;d=n*(n-1)*(n+1)//6
 fc=dict(owner_scan_words=n*n,visible_scan_words=n*n,affine_reads=n*n+t+s,diagonal_checks=n,symmetry_checks=t,normalization_attempts=s,normalized_words=s,diagonal_pivots=n,pivots_completed=n,factor_cells_completed=s,**{'arithmetic.normalize_divide':s,'arithmetic.dot_product':d,'arithmetic.dot_add':d,'arithmetic.cell_subtract':s,'arithmetic.diag_ratio':n,'arithmetic.diag_sqrt':n,'arithmetic.offdiag_divide':t})
 g=dict(status='computed',shape=[n,n],scale=bits(ONE),threshold=bits(threshold),source_digest=sd.hex(),factor_digest=fd,source_hash_bytes=29+8*n*n,factor_hash_bytes=79+8*s,counts=fc)
 def rhs(name,xs):
  b=[];xw=[]
  for x in xs:
   rest=sum(x[1:]);v=[Q(x[0])+Q(rest,2)]+[Q(x[0],2)+Q(rest+x[i],4)for i in range(1,n)]
   for i in (0,1,n//2,n-1):assert v[i]==sum(R['value'](a.at(i,k))*x[k]for k in range(n))
   b.extend(map(num,v));xw.extend(map(num,x))
  p=len(xs);np=n*p;tp=t*p;B=C.raw_owned(name,(n,p),tuple(b))
  c=dict(owner_scan_words=np,affine_reads=np,normalization_attempts=np,normalized_words=np,forward_rows_completed=np,backward_rows_completed=np,staged_columns=p,**{'arithmetic.normalize_divide':np,'arithmetic.forward_product':tp,'arithmetic.forward_add':tp,'arithmetic.forward_numerator':np,'arithmetic.forward_divide':np,'arithmetic.backward_product':tp,'arithmetic.backward_add':tp,'arithmetic.backward_numerator':np,'arithmetic.backward_divide':np})
  return B,dict(status='computed',shape=[n,p],counts=c,x_column_major=list(map(bits,xw))),xw
 B,x,xw=rhs('B',[[i%17-8 for i in range(n)],[(i*3)%13-6 for i in range(n)]])
 D,y,yw=rhs('C',[[i%11-5 for i in range(n)],[4-(i*5)%9 for i in range(n)]])
 z=[R['add'](u,v)for u,v in zip(xw,yw)]
 result=good('true_dense_'+str(n),ftext('F','A')+'G=F;A2=A;'+stext('X','A2','G','B')+stext('Y','A','F','C')+'out=X+Y;',inp(a,B,D),'out',(n,2),z,[of(a,g),os(0,B,x),os(0,D,y)],add=2*n,stream=True)
 result['scale']=n;return result

TOP='owner_scan_words visible_scan_words affine_reads diagonal_checks symmetry_checks normalization_attempts normalized_words diagonal_pivots pivots_completed factor_cells_completed forward_rows_completed backward_rows_completed staged_columns polls source_hash_bytes factor_hash_bytes packed_capacity_bytes x_capacity_bytes output_adopt_scan_words output_adoptions mirror_reads packed_cell_reads packed_cell_writes packed_dot_reads factor_cursor_advances packed_col_advances forward_term_reads backward_term_reads forward_cursor_advances backward_cursor_advances forward_x_term_reads backward_x_term_reads forward_diagonal_reads backward_diagonal_reads backward_col_retreats'.split()
ARITH='normalize_divide dot_product dot_add cell_subtract diag_ratio diag_sqrt offdiag_divide forward_product forward_add forward_numerator forward_divide backward_product backward_add backward_numerator backward_divide'.split()
def counts(g,extras):
 c={k:0 for k in TOP};a={k:0 for k in ARITH}
 for k,v in g.items():
  if k.startswith('arithmetic.'):a[k.split('.')[1]]=v
  else:assert k in c,k;c[k]=v
 for k,v in extras.items():assert k in c,k;c[k]=v
 c['arithmetic']=a
 return c
def oid(x):
 assert set(x)=={'slot','generation'} and all(type(v)==int and v>=0 for v in x.values()),x
 return (x['slot'],x['generation'])
def factor_check(o,w):
 g=w['expected'];n=w['n'];s=n*(n+1)//2;t=n*(n-1)//2;d=n*(n-1)*(n+1)//6;desc=o['descriptor']
 assert desc['algorithm']=='dense-chol-llt-v1' and desc['profile']=='ordinary-f64-v1' and desc['shape']==[n,n],desc
 for k in ('source_digest','factor_digest'):assert desc[k]==g[k],(k,desc,g)
 assert desc['scale_bits']==g['scale'] and desc['threshold_bits']==g['threshold'],desc
 ac=o['actual_capacity_bytes'];assert o['requested_bytes']==[8*s] and len(ac)==1 and ac[0]>=8*s and ac[0]%8==0,o
 assert desc['factor_capacity_bytes']==ac and len(desc['factor_owner_ids'])==1,desc
 orig=oid(desc['source_owner_id']);fid=oid(desc['factor_owner_ids'][0])
 assert fid!=orig and desc['source_capacity_bytes']>=8*n*n,desc
 work,poll=fp(n);assert o['reserved_work']==work,o
 e=counts(g['counts'],dict(polls=poll,source_hash_bytes=g['source_hash_bytes'],factor_hash_bytes=g['factor_hash_bytes'],packed_capacity_bytes=ac[0],mirror_reads=t,packed_cell_reads=s,packed_cell_writes=s,packed_dot_reads=2*d,factor_cursor_advances=d,packed_col_advances=n))
 assert o['counts']==e,(o['counts'],e)
 return desc,orig,fid
def solve_check(o,desc,w,source_name):
 g=w['expected'];n,p=w['shape'];np=n*p;tp=n*(n-1)//2*p
 assert o['factor']==desc and o['rhs_shape']==[n,p],o
 ac=o['actual_capacity_bytes'];assert o['requested_bytes']==[8*np] and len(ac)==1 and ac[0]==o['output_capacity_bytes'] and ac[0]>=8*np and ac[0]%8==0,o
 rhs=oid(o['rhs_owner_id']);out=oid(o['output_owner_id']);orig=oid(desc['source_owner_id']);fid=oid(desc['factor_owner_ids'][0])
 assert out not in {rhs,orig,fid} and o['rhs_owner_shared_with_retained_a']==(rhs==orig)==(w['rhs_name']==source_name),o
 assert o['rhs_capacity_bytes']>=8*np and o['rhs_capacity_bytes']%8==0,o
 expect=desc['source_capacity_bytes']+sum(desc['factor_capacity_bytes'])+(0 if rhs==orig else o['rhs_capacity_bytes'])
 assert o['distinct_input_bytes']==expect,o
 work,poll=sp(n,p);assert o['reserved_work']==work,o
 e=counts(g['counts'],dict(polls=poll,x_capacity_bytes=ac[0],output_adopt_scan_words=np,output_adoptions=1,forward_term_reads=tp,backward_term_reads=tp,forward_cursor_advances=tp,backward_cursor_advances=tp,forward_x_term_reads=tp,backward_x_term_reads=tp,forward_diagonal_reads=np,backward_diagonal_reads=np,backward_col_retreats=(n-1)*p))
 assert o['counts']==e,(o['counts'],e)
 return rhs,out
def success(g,c,data,raw):
 assert g['status']=='computed' and g['plan']=='native-dense-chol-v1' and g['profile']=='ordinary-f64-v1' and g['layout']=='column-major',g
 rec=g['receipt'];assert not any(k in rec for k in ('factor_calls','solve_calls','lu_operations','csc_sources','dense_factor_calls','dense_solve_calls','dense_lu_operations')),rec
 ins={p:x for _,p,x in c['inputs']};words=sum((len(x)-24)//8 for x in ins.values());owners=len(ins);assert rec['input_owners']==owners,rec
 ds=[];soids={};fids=set();rids=set();fc=sc=paid=0
 assert len(rec['chol_operations'])==len(c['ops']),rec
 for o,w in zip(rec['chol_operations'],c['ops']):
  assert o['kind']==w['kind'];paid+=o['reserved_work']
  if w['kind']=='factor':
   fc+=1;desc,orig,fid=factor_check(o,w);assert fid not in fids|set(soids.values())
   if w['source']in soids:assert orig==soids[w['source']]
   else:soids[w['source']]=orig
   fids.add(fid);ds.append((desc,w['source']))
  else:
   sc+=1;desc,name=ds[w['factor_index']];rhs,out=solve_check(o,desc,w,name)
   if w['rhs_name']in soids:assert soids[w['rhs_name']]==rhs
   else:soids[w['rhs_name']]=rhs
   assert out not in fids|rids|set(soids.values());rids.add(out)
 assert (rec['chol_factor_calls'],rec['chol_solve_calls'])==(fc,sc),rec
 scale=int(bool(c.get('computed_source')));add=int(bool(c['add']))
 assert rec['kernels_started']==fc+sc+scale+add and rec['scale_calls']==scale and rec['accepted_allocations']==owners+fc+sc+scale+add,rec
 shape=list(c['shape']);want=c['words'];np=len(want);expect=dict(kind='dense',dtype='f64',shape=shape)
 if c['stream']:
  expected=b'NVDENSE1'+U(shape[0])+U(shape[1])+raww(want);assert data==expected,'actual entire raw output mismatch'
  expect.update(encoding='nvdense1-le-f64',bytes=len(expected),sha256=H(expected))
  assert rec['output_bytes']==rec['disk_reserved_bytes']==len(expected) and rec['temporary_cleanup_pending']is False,rec
 else:expect.update(encoding='ieee754-binary64-hex-word',bits=list(map(bits,want)))
 assert g['variables']=={c['selected']:expect},(g['variables'],expect)
 total=3*words+paid+9*c['add']+4*c.get('computed_source',0)+(3*np+3 if c['stream']else np)
 assert rec['work_spent']==total,(rec,total)
 assert rec['payload_spent']==8*words+(len(data)if c['stream']else 0),rec
 assert rec['resident_peak_bytes']<=512<<20 and len(raw)<=rec['response_bound_bytes']+1,rec
 if c.get('scale'):
  n=c['scale'];actual=struct.unpack('<'+'Q'*(2*n),data[24:]);b,cc=[struct.unpack('<'+'Q'*(2*n),x[24:])for name,p,x in c['inputs']if name in ('B','C')]
  for j in range(2):
   x=[R['value'](v)for v in actual[j*n:(j+1)*n]];rest=sum(x[1:])
   for i in range(n):
    left=x[0]+rest/2 if i==0 else x[0]/2+(rest+x[i])/4
    assert left==R['value'](b[j*n+i])+R['value'](cc[j*n+i]),(i,j,left)
def fail(g,c):
 e=c['err'];assert g['status']=='error' and 'variables'not in g and 'receipt'not in g,g
 if e['kind']=='scope':
  assert g['code'] in ('R_NATIVE_DENSE_CHOL_SCOPE','R_NATIVE_DENSE_CHOL_SHAPE','R_NATIVE_GEMM_BACKEND_UNAVAILABLE'),g
  assert g['kernels_started']==0,g;return
 assert g['code']=='R_NATIVE_DENSE_CHOL' and g['stage']=='execute',g
 d=g['chol_detail']
 assert (d['operation'],d['stage'],d['chol_factor_calls'],d['chol_solve_calls'])==(e['operation'],e['kind'],e['fc'],e['sc']),g
 assert g['kernels_started']==1+e['fc']+e['sc'],g
 if e['kind']=='source':
  assert isinstance(d['code'],str) and 'source'in d['code'].lower(),g;return
 w=e['g'];phase=re.sub(r'(?<!^)(?=[A-Z])','_',w['phase']).lower()
 assert (d['code'],d['phase'],d['lower_stage'],d['lower_operation'],d['raw_word_bits'],d['mirror_raw_word_bits'])==(e['code'],phase,e['operation'],w['operation'],w['raw_word'],w['mirror_raw_word']),g
 assert d['row']==w['row'] and d['term']==w['term'],g
 if w['column'] is not None:assert d['col'if e['operation']=='factor'else'rhs_col']==w['column'],g
 pref=d['counts_prefix']
 for k,v in w['counts_prefix'].items():
  got=pref['arithmetic'][k.split('.')[1]]if k.startswith('arithmetic.')else pref[k]
  assert got==v,(k,pref,w)
 n,p=e['shape']
 assert pref['polls']==O['failure_polls'](n,n*p,w,'F'if e['operation']=='factor'else'S',p),g
 if e['operation']=='factor':
  assert d['scale_so_far_bits']==w['scale_so_far'] and d['threshold_bits']==w['threshold'] and pref['source_hash_bytes']==w['source_hash_bytes_prefix'],g
 else:assert d['scale_so_far_bits'] is None and d['threshold_bits'] is None,g
def main():
 ap=argparse.ArgumentParser();ap.add_argument('exe',type=Path);ap.add_argument('out',type=Path);ap.add_argument('--scale',action='store_true');args=ap.parse_args()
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
  before=set(d.iterdir());start=time.monotonic();r=subprocess.run(cmd,input=(c['source']+'\n:quit\n').encode('ascii')if c.get('repl')else None,capture_output=True,timeout=240);elapsed=time.monotonic()-start
  raw=r.stdout;data=out.read_bytes()if out.exists()else None
  line=dict(label=c['label'],exit=r.returncode,seconds=elapsed,source_sha256=H(src.read_bytes()),input_sha256={p:H(v)for p,v in paths.items()},stdout_sha256=H(raw),output_sha256=H(data)if data is not None else None)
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
