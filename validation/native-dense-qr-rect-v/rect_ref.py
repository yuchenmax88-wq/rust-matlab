"""Preliminary independent rectangular ranked CPQR numeric core.
Wire/digest/tau storage follow the final frozen contract later."""
from fractions import Fraction as Q
import hashlib,json
import strict_ref as S
R=S.R
num=S.num;bits=S.bits;U=S.U;raww=S.raww;H=S.H;PZ=S.PZ;NZ=S.NZ;ONE=S.ONE;AType=S.AType;Bcols=S.Bcols;C=S.C
inc=R['inc'];chk=R['checked'];norm=R['norm'];normalize=R['nz_norm'];apply=R['apply'];zero=R['zero'];value=R['value'];rawlist=R['raw_list'];SIGN=R['SIGN'];Refusal=R['Refusal']
def factor(A):
 m,n=A.shape;assert m>0 and n>0;d=min(m,n);c={};trace=[];F=[];tau=[];perm=list(range(n));scale=None;th=None;initial=None;original=None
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
  reason='full-column-rank' if m>=n else 'full-row-rank';stopping=None
  for k in range(d):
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
  reason_code={'full-column-rank':0,'threshold':1,'zero-scale':2,'full-row-rank':3}[reason]
  header=b'NV-A04-QR-CP-Rank-v2\0'+U(m)+U(n)+U(scale)+U(th)+sd+U(rank)+U(reason_code)+U(original)+U(PZ if stopping is None else stopping)+U(initial)
  assert len(header)==125
  fd=header+raww(perm)+raww(tau)+raww(pack)
  g=dict(status='computed',shape=[m,n],rank_policy='cpqr-basic-truncation-v2',numerical_rank=rank,rank_reason=reason,original_scale_bits=bits(original),stopping_pivot_norm_bits=None if stopping is None else bits(stopping),scale=bits(scale),initial_max_norm=bits(initial),rank_threshold=bits(th),source_digest=sd.hex(),factor_digest=H(fd),source_hash_bytes=len(src),factor_hash_bytes=len(fd),permutation=perm,tau=rawlist(tau),counts=c,pivot_trace=trace,packed_sha256=H(raww(pack)))
  return g,(A,scale,F,tau,perm,rank)
 except Refusal as e:
  g=e.data;g.update(count_prefix=c,scale=bits(scale)if scale is not None else None,initial_max_norm=bits(initial)if initial is not None else None,rank_threshold=bits(th)if th is not None else None,pivot_trace_prefix=trace);return g,None
