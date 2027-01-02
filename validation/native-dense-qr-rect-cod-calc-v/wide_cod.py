"""Preliminary exact wide COD math, source-free independent oracle.
Digest/tau wire pending final frozen contract. Never import product."""
import json,hashlib
from pathlib import Path
import rect_ref as W
from cod_prelim import *
H=S.H
def second(primary):
 A,s,F,tau,perm,r=primary;m,n=A.shape
 if not r:return None,None
 t=AType.raw_owned('virtual_R_top_transpose',(n,r),tuple(F[j][i]if j>=i else PZ for i in range(r)for j in range(n)))
 sf,st=R['factor'](t,compact=n>1000)
 assert sf['status']=='computed',sf
 # Exact actual COD virtual source preimage and shared secondary strict digest.
 pf_bytes=b'NV-A04-QR-A-F64-v1\0'+S.U(m)+S.U(n)+S.raww(A.visible())
 pd=hashlib.sha256(pf_bytes).digest()
 primary_header=b'NV-A04-QR-CP-Rank-v2\0'+S.U(m)+S.U(n)+S.U(s)
 # Primary digest supplied externally once per case, here source and packed
 # secondary data are preserved compactly for final digest construction.
 T=st[0].visible();sf['virtual_words_sha256']=H(S.raww(T))
 sf['virtual_words']=P.rawlist(T) if n<=1000 else None
 if n>1000:
  Path(__file__).with_name('secondary-T.raw').write_bytes(S.raww(T))
  Path(__file__).with_name('secondary-packed.raw').write_bytes(S.raww(w for col in st[2]for w in col))
 return sf,st
def exact_model(primary,targets,out):
 A,s,F,tau,perm,r=primary;m,n=A.shape;p=len(targets)
 T=[[value(F[j][i])if j>=i else Q(0)for j in range(n)]for i in range(r)]
 # Reference-only exact rational row-space projector. O(n r²), not a
 # normal-equation floating algorithm; no dense n×n KKT allocation.
 if r:
  G=[[sum(T[i][k]*T[j][k]for k in range(n))for j in range(r)]for i in range(r)]
  rhs=[[value(targets[j][i])for j in range(p)]for i in range(r)]
  lam=R['gauss_exact'](G,rhs)
  ideal=[[sum(T[i][k]*lam[i][j]for i in range(r))for k in range(n)]for j in range(p)]
  assert all(sum(T[i][k]*ideal[j][k]for k in range(n))==rhs[i][j]for i in range(r)for j in range(p))
 else:ideal=[[Q(0)]*n for j in range(p)]
 # Check actual accepted-model minimum norm in pivot order at each
 # coefficient, norm deficit/excess, and exact rational constraint.
 q=[[value(out[j*n+perm[k]])for k in range(n)]for j in range(p)]
 rows=[]
 for j in range(p):
  maxerr=max(abs(q[j][k]-ideal[j][k])for k in range(n))
  maxideal=max(abs(v)for v in ideal[j])
  rel=maxerr/max(Q(1,1<<1022),maxideal) if maxideal else maxerr
  assert rel<=Q(512*max(m,n),1<<53),rel
  defect=[sum(T[i][k]*q[j][k]for k in range(n))-value(targets[j][i])for i in range(r)]
  denom=max([Q(1)]+[abs(value(x))for x in targets[j]])
  maxdef=max([Q(0)]+[abs(v)/denom for v in defect])
  assert maxdef<=Q(512*max(m,n),1<<53),maxdef
  rows.append(dict(max_scaled_coefficient_error=R['rat'](rel),max_normalized_model_constraint=R['rat'](maxdef),ideal_norm2=R['rat'](sum(v*v for v in ideal[j])),actual_norm2=R['rat'](sum(v*v for v in q[j]))))
 return rows
def exact_fullrow(A,B,out,rr):
 m,n=A.shape;p=B.shape[1]
 a=[[value(A.at(i,k))for k in range(n)]for i in range(m)]
 b=[[value(B.at(i,j))for j in range(p)]for i in range(m)]
 G=[[sum(a[i][k]*a[l][k]for k in range(n))for l in range(m)]for i in range(m)]
 lam=R['gauss_exact'](G,b)
 ideal=[[sum(a[i][k]*lam[i][j]for i in range(m))for k in range(n)]for j in range(p)]
 assert all(sum(a[i][k]*ideal[j][k]for k in range(n))==b[i][j]for i in range(m)for j in range(p))
 q=[[value(out[j*n+k])for k in range(n)]for j in range(p)]
 out=[]
 for j in range(p):
  er=max(abs(q[j][k]-ideal[j][k])for k in range(n));scale=max([Q(1)]+[abs(v)for v in ideal[j]])
  assert er<=scale*Q(512*max(m,n),1<<53)
  original_residual=[b[i][j]-sum(a[i][k]*q[j][k]for k in range(n))for i in range(m)]
  assert max(abs(v)for v in original_residual)<=max(Q(1),sum(abs(b[i][j])for i in range(m)))*Q(512*max(m,n),1<<53)
  out.append(dict(ideal=R['rat'](sum(x*x for x in ideal[j])),max_abs_err=R['rat'](er),actual_original_residual=[R['rat'](v)for v in original_residual]))
 return out
def exact_scale(A,B,out,rr):
 m,n=A.shape;assert m==3 and n==100000;p=B.shape[1]
 signs=((1,1),(1,-1),(-1,1),(-1,-1))
 u=[Q(signs[k%4][0])for k in range(n)];v=[Q(signs[k%4][1])for k in range(n)]
 assert sum(x*x for x in u)==sum(x*x for x in v)==n and sum(x*y for x,y in zip(u,v))==0
 metrics=[]
 for j in range(p):
  b=[value(B.at(i,j))for i in range(3)]
  alpha=(b[0]+4*b[2])/17;beta=b[1]/2
  ideal=[(alpha*u[k]+beta*v[k])/n for k in range(n)]
  q=[value(out[j*n+k])for k in range(n)]
  ua=sum(u[k]*q[k]for k in range(n));va=sum(v[k]*q[k]for k in range(n))
  r0=[b[0]-alpha,b[1]-2*beta,b[2]-4*alpha]
  r=[b[0]-ua,b[1]-2*va,b[2]-4*ua]
  assert r0[0]+4*r0[2]==0 and r0[1]==0
  rss0=sum(t*t for t in r0);rss=sum(t*t for t in r)
  assert rss0==(4*b[0]-b[2])**2/17 and rss-rss0==sum((r[i]-r0[i])**2 for i in range(3))>=0
  maxideal=max(abs(t)for t in ideal)
  coeff=max(abs(q[k]-ideal[k])for k in range(n))/maxideal if maxideal else max(abs(t)for t in q)
  # Distance from original row space captures all n-2 independent kernel
  # directions, without explicitly materializing n-2 nullspace vectors.
  null=max(abs(q[k]-(ua*u[k]+va*v[k])/n)for k in range(n))/maxideal if maxideal else max(abs(t)for t in q)
  resid=abs(value(rr[j])**2-rss)/(sum(x*x for x in b)+rss)
  station=max(abs(r[0]+4*r[2]),abs(2*r[1]))/max(Q(1),sum(abs(x)for x in b))
  assert max(coeff,null,resid,station)<=Q(512*n,1<<53),(coeff,null,resid,station)
  metrics.append(dict(exact_rss=R['rat'](rss0),actual_rss=R['rat'](rss),objective_excess=R['rat'](rss-rss0),coefficient_relative_error=R['rat'](coeff),nullspace_projection_error=R['rat'](null),residual_square_relative_error=R['rat'](resid),normalized_stationarity=R['rat'](station)))
 return metrics
def scale_case():
 n=100000;pat=[(1,1),(1,-1),(-1,1),(-1,-1)]
 A=AType.raw_owned('A',(3,n),tuple(num(x)for j in range(n)for x in (pat[j%4][0],2*pat[j%4][1],4*pat[j%4][0])))
 B=Bcols('B',[[1,2,4],[0,1,1]])
 D=Bcols('D',[[3,-4,0],[-2,1,-8]])
 f,st=W.factor(A);assert f['numerical_rank']==2 and f['rank_reason']=='threshold'
 print('primary rank',f['numerical_rank'],'perm first/last',f['permutation'][:8],f['permutation'][-8:],flush=True)
 sf,sec=second(st);print('secondary',sf['permutation'],'scale',sf['scale'],flush=True)
 result=[]
 for b in (B,D):
  g,o,rr,t=solve(st,sec,b);assert o is not None,g
  g['model_exact']=exact_model(st,t,o);g['original_exact']=exact_scale(A,b,o,rr)
  raw=S.raww(o);path=Path(__file__).with_name('scale-'+b.owner+'.x.raw')
  path.write_bytes(raw)
  g['x_sha256']=H(raw);g['x_unique_words']=len(set(o));g['x_samples']=g['x_column_major'][:8]+g['x_column_major'][-8:]
  del g['x_column_major'];result.append(g)
  print(b.owner,g['x_sha256'],g['x_unique_words'],g['residual_norm'],[m['exact_rss']for m in g['original_exact']],flush=True)
 Path(__file__).with_name('primary-packed.raw').write_bytes(S.raww(w for col in st[2]for w in col))
 f['permutation_sha256']=H(S.raww(f['permutation']));f['permutation_samples']=f['permutation'][:8]+f['permutation'][-8:];del f['permutation']
 f['tau_sha256']=H(S.raww(int(w,16)for w in f['tau']));f['tau_samples']=f['tau'][:8]+f['tau'][-8:];del f['tau']
 f['pivot_trace_sha256']=H(json.dumps(f['pivot_trace'],separators=(',',':'),sort_keys=True).encode());del f['pivot_trace']
 Path(__file__).with_name('scale-preliminary.json').write_text(json.dumps(dict(primary=f,secondary=sf,solves=result),sort_keys=True,separators=(',',':'))+'\n')
if __name__=='__main__':scale_case()
