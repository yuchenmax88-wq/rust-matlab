#!/usr/bin/env python3
"""Independent A04-03a logical quote and poll sequence from frozen resource prereg."""
def C(x):return (x+255)//256
def H(x):return x+64*((x+9+63)//64)
def finish(b,ch):
 return dict(resident_bytes=b,work=sum(ch.values()),payload_bytes=b+2048,response_bytes=0,poll_max=ch["poll"],charges=ch)
def factor_quote(n,r):
 L=n*n;S=n*(n+1)//2;T=n*(n-1)//2;D=n*(n-1)*(n+1)//6
 p=8+C(r)+n*C(n)+2*sum(C(n-j)for j in range(n))+S+sum((n-j)*C(j)for j in range(n))
 return finish(8*(r+S),dict(physical_scan=r,visible_scale=2*L,original_diag_guard=2*n,mirror_compare=2*T,source_affine=8*(L+T),normalize_pack=5*S,pack_affine=8*S,factor_dot_arithmetic=4*D,packed_dot_cursor=6*D,packed_cell_cursor=8*S,packed_col_base=3*n,cell_arithmetic=4*S,diagonal=12*n,offdiag=2*T,source_hash=H(29+8*L),factor_hash=H(79+8*S),metadata=1536+64*n,poll=p))
def solve_quote(n,p,rA,rB,shared):
 T=n*(n-1)//2;S=n*(n+1)//2;np=n*p
 ps=6+C(rB)+p*(C(n)+2*n+2*sum(C(j)for j in range(n)))
 return finish(8*(rA+S+(0 if shared else rB)+np),dict(physical_scan=rB,normalization=5*np,affine=8*np,dot_arithmetic=8*T*p,packed_term_cursor=8*T*p,x_term_address=4*T*p,packed_row_setup=24*np,row_arithmetic=12*np,x_row_address=8*np,adoption=np,metadata=1536+64*n,poll=ps))
def qprobe(phase,**coords):return dict(phase=phase,coords=coords)
def factor_poll_schedule(n,r):
 f=qprobe
 yield f("Entry");yield f("Admitted")
 for t in range(0,r,256):yield f("ScanChunk",physical_word=t)
 yield f("SourceHeader")
 for j in range(n):
  for i in range(0,n,256):yield f("SourceColumnChunk",row=i,col=j)
 yield f("SourceFinalize");yield f("BeforeAlloc")
 for j in range(n):
  for i in range(j,n,256):yield f("PackLowerChunk",row=i,col=j)
 for j in range(n):
  for i in range(j,n):
   yield f("FactorCell",row=i,col=j,pivot=j)
   for k in range(0,j,256):yield f("FactorDotChunk",row=i,col=j,pivot=j,term=k)
 yield f("FactorHeader")
 for j in range(n):
  for i in range(j,n,256):yield f("PackedDigestColumnChunk",row=i,col=j)
 yield f("FactorFinalize");yield f("Commit")
def solve_poll_schedule(n,p,r):
 f=qprobe
 yield f("Entry");yield f("Admitted")
 for t in range(0,r,256):yield f("ScanChunk",physical_word=t)
 yield f("BeforeAlloc")
 for j in range(p):
  for i in range(0,n,256):yield f("NormalizeChunk",row=i,rhs_col=j)
  for i in range(n):
   yield f("ForwardRow",row=i,rhs_col=j)
   for k in range(0,i,256):yield f("ForwardDotChunk",row=i,rhs_col=j,term=k)
  for i in range(n-1,-1,-1):
   yield f("BackwardRow",row=i,rhs_col=j)
   for k in range(i+1,n,256):yield f("BackwardDotChunk",row=i,rhs_col=j,term=k)
 yield f("BeforeAdoptX");yield f("AfterAdoptX");yield f("Commit")
def failure_polls(n,r,e,stage,p=0):
 phase=e["phase"];i=e["row"];j=e["column"];k=e["term"]
 if phase=="ScanChunk":
  coord={"physical_word":e["physical_word"]//256*256}
 elif stage=="F":
  if phase=="SourceColumnChunk":coord=dict(row=i//256*256,col=j)
  elif phase=="PackLowerChunk":coord=dict(row=j+(i-j)//256*256,col=j)
  elif phase=="FactorCell":
   coord=dict(row=i,col=j,pivot=j);phase="FactorDotChunk"if j else phase
   if j:coord["term"]=(j-1)//256*256
  elif phase=="FactorDotChunk":coord=dict(row=i,col=j,pivot=j,term=k//256*256)
  else:raise AssertionError(e)
 else:
  coord=dict(row=i,rhs_col=j)
  if phase=="NormalizeChunk":coord["row"]=i//256*256
  elif phase=="ForwardRow"and i:phase="ForwardDotChunk";coord["term"]=(i-1)//256*256
  elif phase=="BackwardRow"and i<n-1:phase="BackwardDotChunk";coord["term"]=i+1+(n-i-2)//256*256
  elif phase=="ForwardDotChunk":coord["term"]=k//256*256
  elif phase=="BackwardDotChunk":coord["term"]=i+1+(k-i-1)//256*256
 target=qprobe(phase,**coord)
 for t,y in enumerate(factor_poll_schedule(n,r)if stage=="F"else solve_poll_schedule(n,p,r),1):
  if y==target:return t
 raise AssertionError((target,e))
if __name__=="__main__":
 for n,p in [(1,100000),(3,1),(3,2),(32,2),(128,4),(256,8),(260,2),(316,1)]:
  F=factor_quote(n,n*n);S=solve_quote(n,p,n*n,n*p,False)
  assert sum(1 for _ in factor_poll_schedule(n,n*n))==F["poll_max"];assert sum(1 for _ in solve_poll_schedule(n,p,n*p))==S["poll_max"]
  print(n,p,tuple((q["resident_bytes"],q["work"],q["payload_bytes"],q["poll_max"])for q in [F,S]))
