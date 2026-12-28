#!/usr/bin/env python3
"""Independent rational linear-system truth and exact CSC fixtures for GMRES.
No production code imports. Numerical acceptance uses true residual, not internal estimate.
"""
from fractions import Fraction as Q
from pathlib import Path
import json,struct,math
P=Path(__file__).resolve().parent
def word(x):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def rat(v):return Q(v)
def matvec(a,x):return [sum((rat(v)*rat(y) for v,y in zip(r,x)),Q(0))for r in a]
def csc(a):
 n=len(a);p=[0];r=[];v=[]
 for j in range(n):
  for i in range(n):
   if a[i][j]:r.append(i);v.append(word(a[i][j]))
  p.append(len(r))
 return p,r,v
def cand(label,a,x,restart,steps,tol=2.**-35):
 n=len(a);b=matvec(a,x);p,r,v=csc(a)
 return dict(label=label,n=n,ptr=p,rows=r,values=v,rhs=list(map(word,b)),solution=list(map(word,x)),restart=restart,max_iterations=steps,rtol=tol,atol=0.,outcome='converged')
cases=[
 cand('negative_scalar',[[-3]],[2.5],1,2),
 cand('nonsym_2',[[3,1],[-2,4]],[1.25,-.5],2,4),
 cand('indefinite_sym',[[1,3],[3,-2]],[2.,-3.],2,4),
 cand('skew_plus',[[1,-5,0],[5,1,-2],[0,2,1]],[1,-2,3],3,6),
 cand('nonnormal_6',[[4 if i==j else -2 if j==i+1 else .25 if i==j+2 else 0 for j in range(6)]for i in range(6)],[1,-2,3,-1,.5,-.25],6,12),
 cand('restart_2_spd',[[5 if i==j else -1 if abs(i-j)==1 else 0 for j in range(7)]for i in range(7)],[1,-2,3,-1,.5,-.25,2.75],2,120),
 cand('restart_3_nonsym',[[6 if i==j else -1 if j==i+1 else .5 if i==j+1 else .125 if i==j+3 else 0 for j in range(9)]for i in range(9)],[(-1)**i*(i+1)/4 for i in range(9)],3,120),
 cand('singular_consistent',[[2,0,0],[0,0,0],[0,0,-3]],[1.25,0.,-2.5],3,6),
 cand('true_zero_rhs',[[1,2],[-4,3]],[0.,0.],2,4),
 cand('scale_small',[[2.**-500,2.**-501],[-2.**-502,2.**-500]],[1,-2],2,4),
 cand('scale_large',[[2.**500,2.**499],[-2.**498,2.**500]],[1,-2],2,4),
]
# Singular inconsistent: exact row 1 forces residual >=1, regardless of x.
q=cand('singular_inconsistent',[[1,0],[0,0]],[1.,0.],2,4)
q.update(rhs=[word(1.),word(1.)],outcome='no_convergence_or_breakdown',min_residual=1.)
cases.append(q)
# One Krylov step with diagonal unequal eigenvalues cannot solve non-eigenvector RHS.
q=cand('one_iteration_nonconvergence',[[2,0],[0,3]],[1.,1.],1,1)
q.update(outcome='no_convergence_or_breakdown',min_residual=0.5)
cases.append(q)
# Empty numerical storage: real zero matrix, nonzero RHS must refuse.
q=cand('zero_matrix_nonzero_rhs',[[0,0],[0,0]],[0.,0.],2,3)
q.update(rhs=[word(1.),word(-1.)],outcome='no_convergence_or_breakdown',min_residual=math.sqrt(2.))
cases.append(q)
# True residual independently exact rational using candidate binary64 x, evaluated in Python.
def residual_sq(case,words):
 x=[Q(struct.unpack('<d',int(w,16).to_bytes(8,'little'))[0]) for w in words]
 b=[Q(struct.unpack('<d',int(w,16).to_bytes(8,'little'))[0]) for w in case['rhs']]
 r=b.copy()
 for j in range(case['n']):
  for t in range(case['ptr'][j],case['ptr'][j+1]):
   a=Q(struct.unpack('<d',int(case['values'][t],16).to_bytes(8,'little'))[0])
   r[case['rows'][t]]-=a*x[j]
 return sum((v*v for v in r),Q(0)),sum((v*v for v in b),Q(0))
if __name__=='__main__':
 for c in cases:
  if c['outcome']=='converged':
   r,b=residual_sq(c,c['solution']);assert r==0,(c['label'],r)
 (P/'math-reference.json').write_bytes((json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n').encode())
 print(len(cases),sum(c['outcome']=='converged' for c in cases))
