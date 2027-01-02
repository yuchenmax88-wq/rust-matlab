"""Independent explicit selected-column ranked CPQR. Uses published IEEE math
primitives; rank-stop semantics newly authored against frozen contract."""
from fractions import Fraction as Q
import hashlib,json
import strict_ref as S
R=S.R
num=S.num;bits=S.bits;U=S.U;raww=S.raww;H=S.H;PZ=S.PZ;NZ=S.NZ;ONE=S.ONE;AType=S.AType;Bcols=S.Bcols;C=S.C
inc=R['inc'];chk=R['checked'];norm=R['norm'];normalize=R['nz_norm'];apply=R['apply'];zero=R['zero'];value=R['value'];rawlist=R['raw_list'];SIGN=R['SIGN'];Refusal=R['Refusal']
def factor(A):
 m,n=A.shape;assert m>=n>0;c={};trace=[];F=[];tau=[];perm=list(range(n));scale=None;th=None;initial=None;original=None
 try:
  for i,w in enumerate(A.physical):
   inc(c,'owner_scan_words')
   if not R['finite'](w):raise Refusal('ScanChunk','scan','nonfinite_input',row=i,word=w)
  original=PZ
  for j in range(n):
   for i in range(m):
    inc(c,'visible_scale_words');original=max(original,R['absw'](A.at(i,j)))
  scale=ONE if zero(original) else original
  for j in range(n):
   col=[]
   for i in range(m):
    inc(c,'normalization_attempts');col.append(normalize(A.at(i,j),scale,c,'PackColumn',i,j));inc(c,'normalized_words')
   F.append(col)
  reason='full-column-rank';stopping=None
  for k in range(n):
   norms=[];best=k;chosen=PZ
   for j in range(k,n):
    x=norm(F[j][k:],c,'PivotNorm',j,k,k);norms.append(x);inc(c,'candidate_norms')
    if j==k:chosen=x
    else:
     inc(c,'pivot_comparisons')
     if x>chosen:chosen=x;best=j
   if k==0:
    initial=chosen;th=chk(R['mul'](num(Q(max(m,n),1<<48)),initial),c,'PivotNorm','rank_threshold',k,best,k)
   if chosen<=th:
    assert zero(original) or not zero(initial),('nonzero source erased initial norm',A.owner)
    stopping=chosen;reason='zero-scale'if zero(original)else'threshold'
    trace.append(dict(k=k,selected_position=best,original_column=perm[best],norms=rawlist(norms),chosen=bits(chosen),accepted=False))
    break
   p=perm[best]
   if best!=k:
    F[best],F[k]=F[k],F[best];perm[best],perm[k]=perm[k],perm[best];inc(c,'full_column_swap_pairs',m);inc(c,'permutation_swaps')
   x0=F[k][k]
   if all(zero(x)for x in F[k][k+1:]):
    t=PZ;inc(c,'identity_reflectors')
   else:
    inc(c,'nontrivial_reflectors');beta=chosen if x0&SIGN else R['neg'](chosen)
    v0=chk(R['sub'](x0,beta),c,'Reflector','reflector_v0',k,k,k);assert not zero(v0)
    for i in range(k+1,m):F[k][i]=chk(R['div'](F[k][i],v0),c,'Reflector','reflector_tail_divide',i,k,k)
    quotient=chk(R['div'](x0,beta),c,'Reflector','reflector_tau_ratio',k,k,k)
    t=chk(R['sub'](ONE,quotient),c,'Reflector','reflector_tau_subtract',k,k,k);F[k][k]=beta
   tau.append(t);inc(c,'pivots_completed')
   trace.append(dict(k=k,selected_position=best,original_column=p,norms=rawlist(norms),chosen=bits(chosen),alpha=bits(x0),diagonal=bits(F[k][k]),tau=bits(t),perm=list(perm),accepted=True))
   for j in range(k+1,n):apply(F[k],t,F[j],c,'TrailingColumn',k,j)
  rank=len(tau);tau.extend([PZ]*(n-rank));pack=[w for col in F for w in col]
  src=b'NV-A04-QR-A-F64-v1\0'+U(m)+U(n)+raww(A.visible());sd=hashlib.sha256(src).digest()
  reason_code={'full-column-rank':0,'threshold':1,'zero-scale':2}[reason]
  header=b'NV-A04-QR-CP-Rank-v2\0'+U(m)+U(n)+U(scale)+U(th)+sd+U(rank)+U(reason_code)+U(original)+U(PZ if stopping is None else stopping)+U(initial)
  assert len(header)==125
  fd=header+raww(perm)+raww(tau)+raww(pack)
  g=dict(status='computed',shape=[m,n],rank_policy='cpqr-basic-truncation-v2',numerical_rank=rank,rank_reason=reason,original_scale_bits=bits(original),stopping_pivot_norm_bits=None if stopping is None else bits(stopping),scale=bits(scale),initial_max_norm=bits(initial),rank_threshold=bits(th),source_digest=sd.hex(),factor_digest=H(fd),source_hash_bytes=len(src),factor_hash_bytes=len(fd),permutation=perm,tau=rawlist(tau),counts=c,pivot_trace=trace,packed_sha256=H(raww(pack)))
  return g,(A,scale,F,tau,perm,rank)
 except Refusal as e:
  g=e.data;g.update(count_prefix=c,scale=bits(scale)if scale is not None else None,initial_max_norm=bits(initial)if initial is not None else None,rank_threshold=bits(th)if th is not None else None,pivot_trace_prefix=trace);return g,None
def solve(st,B,compact=False,known=None):
 A,scale,F,tau,perm,r=st;m,n=A.shape;assert B.shape[0]==m;p=B.shape[1];c={};out=[];nr=[]
 try:
  for i,w in enumerate(B.physical):
   inc(c,'owner_scan_words')
   if not R['finite'](w):raise Refusal('ScanChunk','scan','nonfinite_input',row=i,word=w)
  for j in range(p):
   x=[]
   for i in range(m):
    inc(c,'normalization_attempts');x.append(normalize(B.at(i,j),scale,c,'NormalizeColumn',i,j));inc(c,'normalized_words')
   for k in range(r):apply(F[k],tau[k],x,c,'ApplyReflector',k,j)
   local=norm(x[r:],c,'ResidualNorm',j,None,r)
   residual=chk(R['mul'](local,scale),c,'ResidualNorm','residual_rescale',r,j)
   if not zero(local)and zero(residual):raise Refusal('ResidualNorm','residual_rescale','residual_erasure',r,j,None,residual)
   for i in range(r-1,-1,-1):
    z=NZ
    for k in range(i+1,r):
     term=chk(R['mul'](F[k][i],x[k]),c,'BackRow','back_product',i,j,k)
     z=chk(R['add'](z,term),c,'BackRow','back_add',i,j,k)
    v=chk(R['sub'](x[i],z),c,'BackRow','back_numerator',i,j)
    x[i]=chk(R['div'](v,F[i][i]),c,'BackRow','back_divide',i,j);inc(c,'back_rows_completed')
   orig=[PZ]*n
   for k in range(r):orig[perm[k]]=x[k];inc(c,'scatter_words')
   out.extend(orig);nr.append(residual);inc(c,'staged_columns')
  g=dict(status='computed',shape=[n,p],residual_norm_shape=[1,p],x_column_major=rawlist(out),residual_norm=rawlist(nr),counts=c)
  # Independent exact least-squares mathematics uses selected original
  # columns, not the factor or transformed coordinates. Exact dependent
  # columns are a basic solution; numerically discarded ones are not
  # claimed stationary.
  sel=perm[:r]
  for j in range(p):
   assert all(out[j*n+i]==PZ for i in perm[r:])
  if r:
   a=AType.raw_owned('selected',(m,r),tuple(A.at(i,k)for k in sel for i in range(m)))
   selected=[out[j*n+k]for j in range(p)for k in sel]
   selected_known=None if known is None else [known[j*n+k]for j in range(p)for k in sel]
   g['exact_math']=R['math_metrics'](a,B,selected,nr,scale,selected_known,compact)
   g['selected_columns']=sel
  else:
   rss=[];errs=[]
   for j in range(p):
    ss=sum(value(B.at(i,j))**2 for i in range(m));diff=abs(value(nr[j])**2-ss);err=diff/(2*ss)if ss else Q(0)
    assert err<=Q(256*m,1<<53);rss.append(R['rat'](ss));errs.append(R['rat'](err))
   g['exact_math']=dict(exact_rss=rss,actual_rss=rss,objective_excess=[['0','1']]*p,normalized_stationarity=[['0','1']]*p,residual_norm_square_relative_error=errs)
   g['selected_columns']=[]
  return g
 except Refusal as e:
  g=e.data;g.update(count_prefix=c,staged_column_prefix=len(nr),refused_no_result=True);return g
def tall_inputs():
 m=100000;n=3
 signs=((1,1,1),(1,-1,-1),(-1,1,-1),(-1,-1,1))
 rows=[(u,2*v,4*u)for u,v,e in signs]
 a=AType.raw_owned('A',(m,n),tuple(num(rows[i%4][j])for j in range(n)for i in range(m)))
 def rhs(name,x,amps):
  b=[]
  for j in range(2):
   block=[sum(Q(v)*x[j][k]for k,v in enumerate(row))+amps[j]*signs[i][2]for i,row in enumerate(rows)]
   assert all(sum(Q(rows[i][k])*(block[i]-sum(Q(v)*x[j][l]for l,v in enumerate(rows[i])))for i in range(4))==0 for k in range(n))
   b.extend(num(block[i%4])for i in range(m))
  return AType.raw_owned(name,(m,2),tuple(b)),[num(v)for xj in x for v in xj]
 B,kb=rhs('B',[[0,-2,Q(1,2)],[0,Q(1,4),2]],[Q(1,4),Q(3,4)])
 D,kd=rhs('C',[[0,1,-1],[0,-Q(1,2),Q(3,4)]],[Q(1,2),-Q(5,4)])
 return a,B,D,kb,kd
def regenerate(path):
 a,b,d,kb,kd=tall_inputs();f,st=factor(a)
 assert f['numerical_rank']==2 and f['permutation']==[2,1,0] and f['rank_reason']=='threshold',f
 print('tall ranked factor',f['factor_digest'],f['stopping_pivot_norm_bits'],flush=True)
 x=solve(st,b,True,kb);print('tall first',x['x_column_major'],x['residual_norm'],flush=True)
 y=solve(st,d,True,kd);print('tall second',y['x_column_major'],y['residual_norm'],flush=True)
 assert x['exact_math']['exact_rss']==[['6250','1'],['56250','1']]
 assert y['exact_math']['exact_rss']==[['25000','1'],['156250','1']]
 r=dict(factor=f,first=x,second=y,inputs={v.owner:H(S.dense(v))for v in (a,b,d)})
 path.write_text(json.dumps(r,sort_keys=True,separators=(',',':'))+'\n');print('ranked reference SHA',H(path.read_bytes()),flush=True)
