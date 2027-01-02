#!/usr/bin/env python3
"""N7d1 independent actual primary CPQR result-pair verifier."""
import argparse,hashlib,json,struct,subprocess,time,runpy,re
from pathlib import Path
from fractions import Fraction as Q
P=Path(__file__).resolve().parent
R=runpy.run_path(str(P/'runtime-qr-v1-oracle.py'),run_name='independent_qr')
R['load_ieee'](P/'runtime-factor-v1-oracle.py');R['sqrt_selfcheck']();R=R['factor'].__globals__
U=R['u64'];H=R['hexd'];bits=R['hexword'];raww=R['raww'];num=R['num'];AType=R['Carrier'];Bcols=R['Bcols'];PZ=R['PZ'];NZ=R['NZ'];ONE=R['ONE'];MIN=R['MIN'];MAX=R['MAX'];C=lambda x:(x+255)//256
def dense(c):return b'NVDENSE1'+U(c.shape[0])+U(c.shape[1])+raww(c.visible())
def arr(shape,words):return b'NVARRAY1'+bytes([len(shape)])+bytes(7)+b''.join(map(U,shape))+raww(words)
def unique(pairs):
 d={}
 for k,v in pairs:assert k not in d,('duplicate JSON',k);d[k]=v
 return d
def invalid(x):raise AssertionError(('nonfinite JSON',x))
def CJ(x):
 if x<0:return 0,0
 q,r=divmod(x,256)
 c=256*q*(q+1)//2+r*(q+1)
 j=65536*q*(q+1)*(q-1)//3+32896*q*(q+1)//2+(q+1)*(256*q*r+r*(r+1)//2) if q else r*(r+1)//2
 return c,j
def stats(m,n):
 assert m>=n>=1
 a=m-n+1;s1=n*(n-1)//2;s2=n*(n-1)*(2*n-1)//6
 q=n*(n+1)//2;v=a*(s1+n)+s2+s1;t=n*(a-1)+s1;u=s1;d=(a-1)*s1+s2
 ch=CJ(m)[0]-CJ(a-1)[0];ct=CJ(m-1)[0]-CJ(a-2)[0];cs=CJ(n-1)[0]
 sch=CJ(m)[1]-CJ(a-1)[1]-a*ch;cch=sch+ch
 return q,v,t,u,d,cch,ch,ct,sch,cs
def brute(m,n):
 h=[m-k for k in range(n)];t=[i-1 for i in h];c=[n-k for k in range(n)];s=[i-1 for i in c]
 return sum(c),sum(x*y for x,y in zip(h,c)),sum(t),sum(s),sum(x*y for x,y in zip(t,s)),sum(y*C(x)for x,y in zip(h,c)),sum(map(C,h)),sum(map(C,t)),sum(y*C(x)for x,y in zip(h,s)),sum(map(C,s))
for m,n in [(1,1),(2,1),(3,2),(255,1),(255,255),(256,255),(256,256),(257,256),(257,257),(512,257),(512,512),(513,512),(513,513),(1024,1024),(1025,513),(100000,3)]:
 assert stats(m,n)==brute(m,n)
def fp(m,n):
 q,v,t,u,d,cch,ch,ct,sch,cs=stats(m,n);l=m*n;hp=lambda x:x+64*((x+72)//64)
 poll=8+C(l)+3*n*C(m)+3*C(n)+2*cch+(n-1)*C(m)+2*n+2*ct+2*sch
 work=l+2*l+5*l+16*l+8*v+4*q+3*q+n+3*(m+1)*(n-1)+2*t+5*t+20*n+6*u+9*d+hp(35+8*l)+hp(84+16*n+8*l)+1536+64*n+poll
 return work,poll
def sp(m,n,p):
 q,v,t,u,d,cch,ch,ct,sch,cs=stats(m,n);mp=m*p;np=n*p
 poll=8+C(mp)+p*(C(m)+2*n+2*ch+2*C(m-n)+1+cs+2*C(n))
 work=mp+5*mp+8*mp+np+p*(6*n+9*t)+p*(8*(m-n)+4)+5*p+4*u*p+5*np+np+5*np+np+p+1536+64*n+poll
 return work,poll
def factor_polls(m,n,g):
 # Full-column-rank success: each remaining candidate tail has nonzero norm.
 # Old quote allows all swaps/reflectors, actual schedule only real ones.
 tau=g['tau'];perm=g['permutation'];seq=list(range(n));s=8+C(m*n)+3*n*C(m)+3*C(n)
 for k in range(n):
  s+=2*(n-k)*C(m-k)+2+C(m-k-1)
  j=seq.index(perm[k]);assert j>=k
  if j!=k:s+=C(m);seq[k],seq[j]=seq[j],seq[k]
  if int(tau[k],16)&((1<<63)-1):s+=C(m-k-1)+2*(n-k-1)*C(m-k)
 assert seq==perm;assert s<=fp(m,n)[1]
 return s
def solve_polls(m,n,p,f,g):
 tau=f['tau'];z=g['residual_norm'];s=8+C(m*p)
 for j in range(p):
  s+=C(m)+n+sum(2*C(m-k)for k in range(n)if int(tau[k],16)&((1<<63)-1))+C(m-n)
  if int(z[j],16)&((1<<63)-1):s+=C(m-n)
  s+=1+n+sum(C(k)for k in range(n))+2*C(n)
 assert s<=sp(m,n,p)[1]
 return s
def ftext(F,A='A'):return f'{F}=dense_qr({A});'
def stext(P,F,B,A='A'):return f'{P}=dense_qr_solve({A},{F},{B});'
def proj(X,R,P,Q=None):return f'{X}=qr_solution({P});{R}=qr_residual({Q or P});'
def inp(*a):return [(x.owner,x.owner+'.dense',dense(x))for x in a]
def opf(A,g):return dict(kind='factor',source=A.owner,shape=A.shape,expected=g)
def ops(i,B,g):return dict(kind='solve',factor_index=i,rhs_name=B.owner,shape=B.shape,expected=g)
def good(label,source,ins,selected,shape,words,operations,px,pr,add=0,stream=False):
 return dict(label=label,source=source,inputs=ins,selected=selected,shape=shape,words=words,ops=operations,px=px,pr=pr,add=add,stream=stream)
def bad(label,source,ins,e,selected='out',stream=False,flags=None):return dict(label=label,source=source,inputs=ins,selected=selected,err=e,stream=stream,flags=flags or [])
def xwords(g):return [int(w,16)for w in g['x_column_major']]if 'x_column_major'in g else [int(g['x_sample'][str(k)],16)for k in range(g['shape'][0]*g['shape'][1])]
def rwords(g):return [int(x,16)for x in g['residual_norm']]
def fref(A,compact=False):
 g,st=R['factor'](A,compact)
 return g,st
def sref(st,B,compact=False,known=None):return R['solve'](st,B,compact,known)
def one(label,A,B,result='X',stream=False):
 f,st=fref(A);x=sref(st,B)
 script=ftext('F')+'G=F;'+stext('P','G','B')+'Q=P;'+proj('X','R','P','Q')
 return good(label,script,inp(A,B),result,tuple(x['shape']if result=='X'else x['residual_norm_shape']),xwords(x)if result=='X'else rwords(x),[opf(A,f),ops(0,B,x)],1,1,stream=stream)
def pair(label,A,B,D,result='X',stream=False,same_path=False,refs=None):
 if refs:f,x,y=refs
 else:f,st=fref(A);x=sref(st,B);y=sref(st,D)
 src=ftext('F')+'G=F;'+(''if same_path else'A2=A;')+stext('P','G','B','A2')+'Q=P;'+proj('X','R','P','Q')+stext('T','F','C')+proj('Y','S','T')
 ins=inp(A,B,D)
 if same_path:ins.append(('A2','A.dense',dense(A)))
 m,n=A.shape;p=B.shape[1]
 vals={'X':((n,p),xwords(x)),'R':((1,p),rwords(x)),'Y':((n,p),xwords(y)),'S':((1,p),rwords(y))}
 add=0;px=pr=2
 if result=='sumX':
  z=[R['add'](a,b)for a,b in zip(xwords(x),xwords(y))];vals[result]=((n,p),z);src+='sumX=X+Y;';add=n*p
 if result=='sumR':
  z=[R['add'](a,b)for a,b in zip(rwords(x),rwords(y))];vals[result]=((1,p),z);src+='sumR=R+S;';add=p
 if result=='mix':
  z=[R['add'](a,rwords(x)[i//n])for i,a in enumerate(xwords(x))];vals[result]=((n,p),z);src+='mix=X+R;';add=n*p
 if result=='repeat':
  # Same two owners, no new solve or allocation (two more projections).
  src+=proj('X2','R2','Q','P')+'repeat_out=X2+R2;'
  vals[result]=((n,p),[R['add'](a,rwords(x)[i//n])for i,a in enumerate(xwords(x))]);add=n*p;px+=1;pr+=1
 return good(label,src,ins,'repeat_out' if result=='repeat' else result,*vals[result],[opf(A,f),ops(0,B,x),ops(0,D,y)],px,pr,add,stream)

def tall_inputs():
 # Four-row Hadamard repetition gives exact full-column-rank orthogonal
 # nonzero dense A and a fourth orthogonal residual. All 300000 A and
 # 400000 RHS words real. Distinct column norms 1,2,4 force true CPQR pivot.
 m=100000;n=3
 signs=((1,1,1,1),(1,-1,1,-1),(1,1,-1,-1),(1,-1,-1,1))
 rows=[(r[0],2*r[1],4*r[2])for r in signs]
 a=AType.raw_owned('A',(m,n),tuple(num(rows[i%4][j])for j in range(n)for i in range(m)))
 def rhs(name,x,amp):
  b=[]
  for j in range(2):
   block=[sum(Q(v)*x[j][k]for k,v in enumerate(row))+amp[j]*signs[i][3]for i,row in enumerate(rows)]
   assert all(sum(Q(rows[i][k])*(block[i]-sum(Q(v)*x[j][l]for l,v in enumerate(rows[i])))for i in range(4))==0 for k in range(n))
   b.extend(num(block[i%4])for i in range(m))
  known=[num(v)for xj in x for v in xj]
  return AType.raw_owned(name,(m,2),tuple(b)),known
 B,kb=rhs('B',[[1,-2,Q(1,2)],[-3,Q(1,4),2]],[Q(1,4),Q(3,4)])
 D,kd=rhs('C',[[Q(3,2),1,-1],[2,-Q(1,2),Q(3,4)]],[Q(1,2),-Q(5,4)])
 return a,B,D,kb,kd
def regenerate():
 a,b,d,kb,kd=tall_inputs()
 f,st=fref(a,True);assert f['status']=='computed',f
 print('tall factor oracle',f['factor_digest'],flush=True)
 x=sref(st,b,True,kb);assert x['status']=='computed',x
 print('tall first oracle',x['x_sample'],x['residual_norm'],flush=True)
 y=sref(st,d,True,kd);assert y['status']=='computed',y
 print('tall second oracle',y['x_sample'],y['residual_norm'],flush=True)
 assert f['permutation']==[2,1,0]
 assert x['exact_math']['exact_rss']==[['6250','1'],['56250','1']]
 assert y['exact_math']['exact_rss']==[['25000','1'],['156250','1']]
 r=dict(factor=f,first=x,second=y,inputs={v.owner:H(dense(v))for v in (a,b,d)})
 (P/'tall-reference.json').write_text(json.dumps(r,sort_keys=True,separators=(',',':'))+'\n')
 print('tall reference SHA',H((P/'tall-reference.json').read_bytes()),flush=True)
def lower(g,op,fc=0,sc=0):
 assert g['status']=='refused',g
 reason=g['reason'];phase=g['phase'];operation=g['operation']
 code={'zero_matrix':'R_A04_QR_ZERO_SCALE','rank_threshold':'R_A04_QR_RANK_DEFICIENT','residual_erasure':'R_A04_QR_RESIDUAL_ERASURE'}.get(reason)
 if reason=='normalization_erasure':code='R_A04_QR_'+('A'if op=='factor'else'B')+'_NORMALIZATION_ERASURE'
 if reason=='nonfinite_arithmetic':
  code='R_A04_QR_'+(('A'if op=='factor'else'B')+'_NORMALIZATION_NONFINITE'if operation=='normalize_divide'else 'RESIDUAL_NONFINITE'if phase=='ResidualNorm'else ('FACTOR'if op=='factor'else'SOLVE')+'_NONFINITE')
 assert code,g
 return dict(kind='lower',operation=op,code=code,g=g,fc=fc,sc=sc)
def cases(scale):
 calibration=AType.owned('A',[[1,0],[1,1],[1,2],[1,3]])
 cb=Bcols('B',[[4,3,8,9],[-1,Q(1,2),-2,Q(3,2)]])
 _,cst=fref(calibration);cg=sref(cst,cb)
 assert cg['exact_math']['beta']==[[['3','1'],['-1','1']],[['2','1'],['1','2']]] and cg['exact_math']['exact_rss']==[['6','1'],['6','1']]
 for v in ('X','R'):yield one('affine_calibration_'+v,calibration,cb,v)
 A=AType.owned('A',[[1,0],[1,1],[1,2]]);B=Bcols('B',[[1,2,2],[2,2,5]]);D=Bcols('C',[[2,-1,4],[3,1,0]])
 f,st=fref(A);x=sref(st,B);assert x['exact_math']['beta']==[[['7','6'],['3','2']],[['1','2'],['3','2']]] and x['exact_math']['exact_rss']==[['1','6'],['3','2']]
 for v in ('X','R'):yield one('one_pair_'+v,A,B,v)
 # A single genuine solve produces both numerical components; broadcast
 # composition requires both, plus independent selection in prior runs.
 single=one('one_pair_broadcast',A,B);single['source']+='out=X+R;';single['selected']='out';single['words']=[R['add'](v,rwords(x)[i//2])for i,v in enumerate(xwords(x))];single['add']=4;yield single
 for v in ('X','R','Y','S','sumX','sumR','repeat'):
  yield pair('two_rhs_'+v,A,B,D,v,stream=v in ('sumX','sumR'))
 yield pair('same_path_alias',A,B,D,'mix',same_path=True)
 legacy=R['baseA']('A');lb=R['baseB']('B')
 for v in ('X','R'):yield one('legacy_cpqr_'+v,legacy,lb,v)
 for e in (900,-1000):
  aa=R['powerscaled'](legacy,'A',e);bb=R['powerscaled'](lb,'B',e);yield one('power2_'+str(e),aa,bb,'X')
 for sign in ('0','-0'):
  aa=AType.owned('A',[[sign,1],[2,0],[1,1]]);bb=Bcols('B',[[Q(-1,2),Q(17,4),Q(1,2)]])
  yield one('signed_head_'+sign,aa,bb,'R')
 aa=AType.owned('A',[[-2,'0'],['-0',-1],['0','-0'],['-0','0']]);bb=Bcols('B',[[-2,2,3,-4]])
 yield one('identity_reflectors',aa,bb,'X');yield one('identity_residual',aa,bb,'R')
 aa=AType.owned('A',[[-3,'-0'],['0',2]]);bb=Bcols('B',[['-0','-0'],[6,2]])
 yield one('square_empty_residual',aa,bb,'R');yield one('square_signed_solution',aa,bb,'X')
 aa=AType.owned('A',[[1,1],[1,-1],[0,0]])
 yield one('strict_norm_tie',aa,Bcols('B',[[1,3,Q(1,2)]]),'X')
 # Same original A physically shared with RHS, versus equal values alone.
 f,st=fref(A);x=sref(st,A)
 yield good('source_as_rhs',ftext('F')+stext('P','F','A')+proj('X','R','P'),inp(A),'X',x['shape'],xwords(x),[opf(A,f),ops(0,A,x)],1,1)
 # Explicit genuine two factors on same source, both still live at solves.
 x=sref(st,B);y=sref(st,D);z=[R['add'](a,b)for a,b in zip(xwords(x),xwords(y))]
 yield good('two_factors',ftext('F')+ftext('G')+stext('P','G','B')+proj('X','R','P')+stext('T','F','C')+proj('Y','S','T')+'out=X+Y;',inp(A,B,D),'out',x['shape'],z,[opf(A,f),opf(A,f),ops(1,B,x),ops(0,D,y)],2,2,add=4)
 c=one('computed_source',A,B);c['source']='A=scale_f64(A0,1);'+c['source'];c['inputs']=[('A0','A0.dense',dense(A)),('B','B.dense',dense(B))];c['computed_source']=6;yield c
 for step in (-1,0,1):
  delta=R['threshold_delta'](3,2,step);aa=R['diagonal']('A',delta);bb=Bcols('B',[[1,delta,1]])
  if step==1:yield one('rank_next_up',aa,bb,'X')
  else:
   e,_=fref(aa);yield bad('rank_threshold_'+str(step),ftext('F')+stext('P','F','B')+proj('out','R','P'),inp(aa,bb),lower(e,'factor'),stream=True)
 for tag,aa in [('identical_columns',[[1,1],[2,2],[3,3]]),('zero_matrix',[['0','-0'],['-0','0'],['0','0']]),('source_normalization_erasure',[[bits(MAX),0],[0,bits(MIN)],[0,0]])]:
  aa=AType.owned('A',aa);g,_=fref(aa);yield bad(tag,ftext('F')+stext('P','F','B')+proj('out','R','P'),inp(aa,B),lower(g,'factor'),stream=True)
 tiny=Q(1,1<<1000);huge=Q(1<<900)
 for label,aa,bb in [
 ('rhs_normalize_overflow',[[tiny,0],[0,tiny],[0,0]],[[tiny,tiny,0],[bits(MAX),0,0]]),
 ('rhs_normalize_erasure',[[huge,0],[0,huge],[0,0]],[[huge,huge,0],[bits(MIN),0,0]]),
 ('reflector_dot_overflow',[[0],[1]],[[1,2],[bits(MAX),bits(MAX)]]),
 ('residual_norm_overflow',[[1],[0],[0]],[[2,3,4],[0,bits(MAX),bits(MAX)]]),
 ('residual_rescale_overflow',[[2],[0],[0]],[[4,3,4],[0,bits(MAX),bits(MAX)]]),
 ('residual_rescale_erasure',[[bits(MIN)],[bits(2*MIN)]],[['0','-0'],[bits(MIN),bits(2*MIN)]]),
 ]:
  aa=AType.owned('A',aa);bb=Bcols('B',bb);_,st=fref(aa);g=sref(st,bb)
  yield bad(label,ftext('F')+stext('P','F','B')+proj('out','R','P'),inp(aa,bb),lower(g,'solve',1),stream=True)
 aa=R['diagonal']('A',R['threshold_delta'](3,2,1));bb=Bcols('B',[[1,R['threshold_delta'](3,2,1),1],[0,bits(MAX),0]])
 _,st=fref(aa);e=sref(st,bb);yield bad('actual_back_overflow',ftext('F')+stext('P','F','B')+proj('out','R','P'),inp(aa,bb),lower(e,'solve',1),stream=True)
 aa=AType.owned('A',[[tiny,0],[0,tiny],[0,0]]);bb=Bcols('B',[[tiny,tiny,0]]);dd=Bcols('C',[[bits(MAX),0,0]])
 _,st=fref(aa);e=sref(st,dd)
 yield bad('second_solve_failure',ftext('F')+stext('P','F','B')+proj('X','R','P')+stext('T','F','C')+proj('out','S','T'),inp(aa,bb,dd),lower(e,'solve',1,1),stream=True)
 ins=inp(A,B,D)+[('A2','equal.dense',dense(A))]
 yield bad('wrong_original_equal_bytes',ftext('F')+stext('P','F','B','A2')+proj('out','R','P'),ins,dict(kind='source',operation='solve',fc=1,sc=0),stream=True)
 yield bad('wrong_original_after_solve',ftext('F')+stext('P','F','B')+proj('X','R','P')+stext('T','F','C','A2')+proj('out','S','T'),ins,dict(kind='source',operation='solve',fc=1,sc=1),stream=True)
 def plain():return ftext('F')+stext('P','F','B')+proj('out','R','P')
 for label,src,inputs,selected in [
 ('underdetermined',plain(),inp(AType.owned('A',[[1,2,3],[3,2,1]]),B),'out'),
 ('zero_axes',plain(),[('A','A.array',arr((0,0),[])),('B','B.array',arr((0,1),[]))],'out'),
 ('wrong_rhs_rows',plain(),inp(A,Bcols('B',[[1,2]])),'out'),
 ('zero_rhs_cols',plain(),inp(A)+[('B','B.array',arr((3,0),[]))],'out'),
 ('factor_selected',ftext('F'),inp(A),'F'),
 ('pair_selected',ftext('F')+stext('P','F','B'),inp(A,B),'P'),
 ('factor_arithmetic',ftext('F')+'out=F+F;',inp(A),'out'),
 ('pair_arithmetic',ftext('F')+stext('P','F','B')+'out=P+P;',inp(A,B),'out'),
 ('pair_index',ftext('F')+stext('P','F','B')+'out=P(:,1);',inp(A,B),'out'),
 ('factor_projection',ftext('F')+'out=qr_solution(F);',inp(A),'out'),
 ('dense_projection','out=qr_residual(A);',inp(A),'out'),
 ('nonfactor',stext('P','A','B')+proj('out','R','P'),inp(A,B),'out'),
 ('noncanonical_rhs',ftext('F')+'V=nd_slice(B,1,3,3,-1);'+stext('P','F','V')+proj('out','R','P'),inp(A,B),'out'),
 ('structured_scope','if lt(0,1);'+ftext('F')+'out=B;else;'+ftext('F')+'out=B;end',inp(A,B),'out'),
 ('mixed_lu',plain()+'G=dense_lu(L);',inp(A,B,AType.owned('L',[[1,0],[0,1]])),'out'),
 ('mixed_chol',plain()+'G=dense_chol(L);',inp(A,B,AType.owned('L',[[1,0],[0,1]])),'out'),
 ]:yield bad(label,src,inputs,dict(kind='scope'),selected=selected,stream=label in ('pair_selected','factor_selected'))
 yield bad('fast_scope',plain(),inp(A,B),dict(kind='scope'),flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'])
 csc=b'NVCSC001'+U(2)+U(2)+U(2)+b''.join(map(U,[0,1,2,0,1]))+raww([ONE,ONE])
 yield bad('mixed_sparse',plain()+'Z=spmv(S,v);',inp(A,B,Bcols('v',[[1,2]]))+[('S','S.csc',csc)],dict(kind='scope'))
 repl=bad('persistent_factor_scope',ftext('F'),inp(A),dict(kind='scope'));repl['repl']=True;yield repl
 if scale:
  a,b,d,kb,kd=tall_inputs();ref=json.loads((P/'tall-reference.json').read_text())
  assert {v.owner:H(dense(v))for v in (a,b,d)}==ref['inputs']
  for result in ('X','R','Y','S'):
   yield pair('true_tall_100000_'+result,a,b,d,result,stream=True,refs=(ref['factor'],ref['first'],ref['second']))

TOP='owner_scan_words visible_scale_words normalization_attempts normalized_words norm_calls norm_max_words norm_scaled_words norm_zero_returns candidate_norms pivot_comparisons full_column_swap_pairs permutation_swaps identity_reflectors nontrivial_reflectors pivots_completed identity_applications_skipped reflector_applications back_rows_completed scatter_words staged_columns polls affine_reads tail_zero_words output_init_words source_hash_bytes factor_hash_bytes packed_capacity_bytes tau_capacity_bytes perm_capacity_bytes scratch_capacity_bytes x_capacity_bytes residual_capacity_bytes output_adopt_scan_words residual_adopt_scan_words output_adoptions residual_adoptions'.split()
ARITH='normalize_divide norm_divide norm_square norm_add norm_sqrt norm_rescale rank_threshold reflector_v0 reflector_tail_divide reflector_tau_ratio reflector_tau_subtract reflector_dot_product reflector_dot_add reflector_gamma reflector_head_subtract reflector_tail_product reflector_tail_subtract residual_rescale back_product back_add back_numerator back_divide'.split()
def counts(g,extras):
 c={k:0 for k in TOP};a={k:0 for k in ARITH}
 for k,v in g.items():
  if k.startswith('arithmetic.'):a[k.split('.')[1]]=v
  else:assert k in c,k;c[k]=v
 for k,v in extras.items():assert k in c,k;c[k]=v
 c['arithmetic']=a;return c
def oid(x):
 assert set(x)=={'slot','generation'} and all(type(v)==int and v>=0 for v in x.values()),x
 return (x['slot'],x['generation'])
def caps(o,request):
 ac=o['actual_capacity_bytes'];assert o['requested_bytes']==request and len(ac)==len(request) and all(type(a)==int and a>=r and a%8==0 for a,r in zip(ac,request)),o
 return ac
def factor_check(o,w):
 g=w['expected'];m,n=w['shape'];l=m*n;desc=o['descriptor']
 assert desc['algorithm']=='dense-qr-cp-householder-v1' and desc['profile']=='ordinary-f64-v1' and desc['shape']==[m,n],desc
 for k in ('source_digest','factor_digest'):assert desc[k]==g[k],(k,desc,g)
 for k,v in [('scale_bits','scale'),('initial_max_norm_bits','initial_max_norm'),('rank_threshold_bits','rank_threshold')]:assert desc[k]==g[v],desc
 ac=caps(o,[8*l,8*n,8*n]);assert desc['factor_capacity_bytes']==ac and len(desc['factor_owner_ids'])==3,desc
 orig=oid(desc['source_owner_id']);ids=list(map(oid,desc['factor_owner_ids']));assert len({orig,*ids})==4 and desc['source_capacity_bytes']>=8*l,desc
 work,_=fp(m,n);assert o['reserved_work']==work,o
 poll=factor_polls(m,n,g)
 e=counts(g['counts'],dict(polls=poll,affine_reads=2*l,tail_zero_words=stats(m,n)[2],source_hash_bytes=g['source_hash_bytes'],factor_hash_bytes=g['factor_hash_bytes'],packed_capacity_bytes=ac[0],tau_capacity_bytes=ac[1],perm_capacity_bytes=ac[2]))
 assert o['counts']==e,(o['counts'],e)
 return desc,orig,ids
def solve_check(o,desc,w,f,source_name):
 g=w['expected'];m,p=w['shape'];n=desc['shape'][1];np=n*p
 assert o['factor']==desc and o['rhs_shape']==[m,p] and o['output_shape']==[n,p] and o['residual_shape']==[1,p],o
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
 assert g['status']=='computed' and g['plan']=='native-dense-qr-v1' and g['profile']=='ordinary-f64-v1' and g['layout']=='column-major',g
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
def fail(g,c):
 e=c['err'];assert g['status']=='error' and 'variables'not in g and 'receipt'not in g,g
 if e['kind']=='scope':
  assert g['code'] in ('R_NATIVE_DENSE_QR_SCOPE','R_NATIVE_DENSE_QR_SHAPE','R_NATIVE_GEMM_BACKEND_UNAVAILABLE'),g
  assert g['kernels_started']==0,g;return
 assert g['code']=='R_NATIVE_DENSE_QR' and g['stage']=='execute',g
 d=g['qr_detail']
 assert (d['operation'],d['stage'],d['qr_factor_calls'],d['qr_solve_calls'])==(e['operation'],e['kind'],e['fc'],e['sc']),g
 # Prior successful QR solve may have both projections before next error.
 assert g['kernels_started']==1+e['fc']+e['sc']+2*e['sc'],g
 if e['kind']=='source':
  assert isinstance(d['code'],str) and 'source'in d['code'].lower(),g;return
 w=e['g'];phase=w['phase'];op=w['operation'];row=w['row'];col=w['column'];k=w['pivot_step']
 if phase=='SourceColumn':phase='source_column_chunk'
 elif phase=='Pivot':phase='pivot_decision';op='pivot_norm_le_threshold';row=None
 elif phase=='PackColumn':phase='pack_column_chunk'
 elif phase=='NormalizeColumn':phase='normalize_chunk'
 elif phase=='ApplyReflector':phase='apply_dot_chunk'if op in ('reflector_dot_product','reflector_dot_add')else'apply_update_chunk'
 elif phase=='ResidualNorm':
  if op=='residual_rescale':phase='residual_finalize';row=None
  else:phase='residual_sum_chunk'
 elif phase=='BackRow':phase='back_term_chunk'if op in ('back_product','back_add')else'back_row'
 else:raise AssertionError(w)
 assert (d['code'],d['phase'],d['lower_stage'],d['lower_operation'],d['raw_word_bits'])==(e['code'],phase,e['operation'],op,w['raw_word']),g
 assert d['row']==row and d['col'if e['operation']=='factor'else'rhs_col']==col,g
 if k is not None:assert d['term'if phase=='back_term_chunk'else'pivot']==k,g
 pref=d['counts_prefix']
 for key,v in w['count_prefix'].items():
  got=pref['arithmetic'][key.split('.')[1]]if key.startswith('arithmetic.')else pref[key];assert got==v,(key,pref,w)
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
