#!/usr/bin/env python3
"""Independent A04-02 quote/probe contract arithmetic, no product import."""
from math import ceil
C=lambda v:(v+255)//256
H=lambda b:b+64*((b+72)//64)
def sums(m,n):
 assert m>=n>0 and m*n<=100000
 h=[m-k for k in range(n)];t=[a-1 for a in h];c=[n-k for k in range(n)];s=[a-1 for a in c]
 return dict(h=h,t=t,c=c,s=s,Q=sum(c),V=sum(a*b for a,b in zip(h,c)),T=sum(t),U=sum(s),D=sum(a*b for a,b in zip(t,s)))
def factor_quote(m,n,rA):
 d=sums(m,n);h,t,c,s=(d[k]for k in ("h","t","c","s"));L=m*n
 assert rA>=L
 pf=8+C(rA)+3*n*C(m)+3*C(n)+2*sum(b*C(a)for a,b in zip(h,c))+(n-1)*C(m)+2*n+2*sum(map(C,t))+2*sum(b*C(a)for a,b in zip(h,s))
 w=dict(full_scan=rA,visible_scale=2*L,pack_norm=5*L,affine=16*L,candidate_norm=8*d["V"]+4*d["Q"],candidate_select=3*d["Q"],perm_init=n,swap_max=3*(m+1)*(n-1),reflector_tail_zero=2*d["T"],tail_pack=5*d["T"],scalar=20*n,trailing_apply=6*d["U"]+9*d["D"],source_hash=H(35+8*L),factor_hash=H(84+16*n+8*L),metadata=1536+64*n,poll=pf)
 B=8*rA+8*L+16*n
 return dict(m=m,n=n,rA=rA,resident_bytes=B,payload_bytes=B+2048,response_bytes=0,work=sum(w.values()),poll_max=pf,charges=w)
def solve_quote(m,n,p,rA,rB,shared):
 d=sums(m,n);h,t,c,s=(d[k]for k in ("h","t","c","s"));assert p>0 and m*p<=100000 and n*p<=100000 and rA>=m*n and rB>=m*p
 ps=8+C(rB)+p*(C(m)+2*n+2*sum(map(C,h))+2*C(m-n)+1+sum(map(C,s))+2*C(n))
 w=dict(scan=rB,normalization=5*m*p,affine=8*m*p,reflector_decisions=n*p,apply=p*(6*n+9*d["T"]),residual_norm=p*(8*(m-n)+4),residual_rescale=5*p,back_terms=4*d["U"]*p,back_cell=5*n*p,output_init=n*p,scatter=5*n*p,adoption=n*p+p,metadata=1536+64*n,poll=ps)
 B=8*rA+8*m*n+16*n+(0 if shared else 8*rB)+8*m+8*n*p+8*p
 return dict(m=m,n=n,p=p,rA=rA,rB=rB,shared=bool(shared),resident_bytes=B,payload_bytes=B+2048,response_bytes=0,work=sum(w.values()),poll_max=ps,charges=w)
def qv(d):return tuple(d[k]for k in ("resident_bytes","work","payload_bytes","response_bytes","poll_max"))
def chunks(b,e):return range(b,e,256)
def iszero(w):return (int(w,16)&((1<<63)-1))==0
def factor_poll_schedule(m,n,rA,perm,tau,norms=None):
 """All successful factor polls. Norms is optional actual per-step independent
 oracle norm raw list; nonzero active candidates proven for full-rank success.
 Permutation unique suffix-swap replay from final permutation. No quote>actual."""
 P=list(range(n));out=[]
 def emit(phase,**coord):out.append(dict(phase=phase,coords=coord))
 emit("Entry");emit("Admitted")
 for i in chunks(0,rA):emit("ScanChunk",physical_word=i)
 emit("SourceHeader")
 for j in range(n):
  for i in chunks(0,m):emit("SourceColumnChunk",row=i,col=j)
 emit("SourceFinalize");emit("BeforeAlloc")
 for j in chunks(0,n):emit("PermInit",col=j)
 for j in range(n):
  for i in chunks(0,m):emit("PackColumnChunk",row=i,col=j)
 for k in range(n):
  winner=P.index(perm[k]);assert winner>=k
  for j in range(k,n):
   for i in chunks(k,m):emit("CandidateMaxChunk",row=i,col=j,pivot=k)
   if norms is None or not iszero(norms[k][j-k]):
    for i in chunks(k,m):emit("CandidateSumChunk",row=i,col=j,pivot=k)
  emit("PivotDecision",col=winner,pivot=k)
  if winner!=k:
   for i in chunks(0,m):emit("FullSwapChunk",row=i,col=winner,pivot=k)
   P[k],P[winner]=P[winner],P[k]
  emit("ReflectorPrepare",row=k,col=k,pivot=k)
  for i in chunks(k+1,m):emit("TailZeroChunk",row=i,col=k,pivot=k)
  if not iszero(tau[k]):
   for i in chunks(k+1,m):emit("TailPackChunk",row=i,col=k,pivot=k)
   for j in range(k+1,n):
    for i in chunks(k,m):emit("TrailingDotChunk",row=i,col=j,pivot=k)
    for i in chunks(k,m):emit("TrailingUpdateChunk",row=i,col=j,pivot=k)
 assert P==list(perm)
 emit("FactorHeader")
 for i in chunks(0,n):emit("PermDigest",col=i)
 for i in chunks(0,n):emit("TauDigest",col=i)
 for j in range(n):
  for i in chunks(0,m):emit("PackedDigestColumnChunk",row=i,col=j)
 emit("FactorFinalize");emit("Commit")
 assert len(out)<=factor_quote(m,n,rA)["poll_max"]
 return out
def solve_poll_schedule(m,n,p,rB,tau,residual_norm):
 out=[]
 def emit(phase,**coord):out.append(dict(phase=phase,coords=coord))
 emit("Entry");emit("Admitted")
 for i in chunks(0,rB):emit("ScanChunk",physical_word=i)
 emit("BeforeAlloc")
 for j in range(p):
  for i in chunks(0,m):emit("NormalizeChunk",row=i,rhs_col=j)
  for k in range(n):
   emit("ReflectorDecision",row=k,pivot=k,rhs_col=j)
   if not iszero(tau[k]):
    for i in chunks(k,m):emit("ApplyDotChunk",row=i,pivot=k,rhs_col=j)
    for i in chunks(k,m):emit("ApplyUpdateChunk",row=i,pivot=k,rhs_col=j)
  for i in chunks(n,m):emit("ResidualMaxChunk",row=i,rhs_col=j)
  if not iszero(residual_norm[j]):
   for i in chunks(n,m):emit("ResidualSumChunk",row=i,rhs_col=j)
  emit("ResidualFinalize",rhs_col=j)
  for i in range(n-1,-1,-1):
   emit("BackRow",row=i,rhs_col=j)
   for k in chunks(i+1,n):emit("BackTermChunk",row=i,rhs_col=j,term=k)
  for i in chunks(0,n):emit("OutputInitChunk",row=i,rhs_col=j)
  for i in chunks(0,n):emit("ScatterChunk",row=i,rhs_col=j)
 for phase in ("BeforeAdoptX","AfterAdoptX","BeforeAdoptResidual","AfterAdoptResidual","Commit"):emit(phase)
 return out
def selfcheck():
 assert qv(factor_quote(4,3,12))==(240,3303,2288,0,53)
 assert qv(solve_quote(4,3,2,12,8,False))==(400,2171,2448,0,49)
 assert qv(factor_quote(100000,1,100000))==(1600016,7105089,1602064,0,3141)
 assert qv(solve_quote(100000,1,1,100000,100000,False))==(3200032,3103971,3202080,0,2359)
 assert factor_quote(1,1,1)["work"]==2022
 assert solve_quote(1,1,100000,1,100000,False)["work"]==5101999
 assert factor_quote(256,256,65536)["work"]==99725244
selfcheck()
