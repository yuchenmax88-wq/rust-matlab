#!/usr/bin/env python3
"""Independent dynamic-ordinal exact rational MNA solve and original physical balances."""
from pathlib import Path
from fractions import Fraction as Q
import json,struct
P=Path(__file__).resolve().parent
S=(1<<64)-1
def R(a,b,x):return (0,a,b,S,S,Q(x))
def V(a,b,x):return (1,a,b,S,S,Q(x))
def I(a,b,x):return (2,a,b,S,S,Q(x))
def G(a,b,p,q,x):return (3,a,b,p,q,Q(x))
def bits(v):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(v)))[0]
def assemble(n,es):
 d=n+sum(k==1 for k,*_ in es);rows=[[Q(0)]*d for _ in range(d)];rhs=[Q(0)]*d;v=n
 def write(i,j,x):
  if i>=0 and j>=0:rows[i][j]+=x
 def add(i,x):
  if i>=0:rhs[i]+=x
 def node(i):return -1 if i==n else i
 for k,a,b,p,q,x in es:
  a=node(a);b=node(b)
  if k==0:
   den=1/x
   for i,s in ((a,1),(b,-1)):
    for j,t in ((a,1),(b,-1)):write(i,j,s*t*den)
  elif k==1:
   z=v;v+=1
   for i,s in ((a,1),(b,-1)):write(i,z,s);write(z,i,s)
   add(z,x)
  elif k==2:add(a,-x);add(b,x)
  else:
   p=node(p);q=node(q)
   for i,s in ((a,1),(b,-1)):
    for j,t in ((p,1),(q,-1)):write(i,j,s*t*x)
 return rows,rhs
def solve(A,b):
 n=len(b);M=[row.copy()+[v]for row,v in zip(A,b)]
 for j in range(n):
  p=next((i for i in range(j,n)if M[i][j]),None)
  if p is None:return None
  M[j],M[p]=M[p],M[j];q=M[j][j];M[j]=[v/q for v in M[j]]
  for i in range(n):
   if i!=j:
    q=M[i][j];M[i]=[a-q*b for a,b in zip(M[i],M[j])]
 return [row[-1]for row in M]
def physical(n,es,x):
 v=list(x[:n])+[Q(0)];ib=iter(x[n:]);source=resistor=controlled=Q(0);kcl=[Q(0)]*(n+1)
 for k,a,b,p,q,t in es:
  d=v[a]-v[b]
  if k==0:i=d/t;resistor+=d*i
  elif k==1:i=next(ib);source-=d*i;assert d==t
  elif k==2:i=t;source-=d*i
  else:i=t*(v[p]-v[q]);controlled+=d*i
  kcl[a]+=i;kcl[b]-=i
 assert source-resistor-controlled==0 and all(v==0 for v in kcl)
 return [source,resistor,controlled]
cases=[]
def case(label,n,es,reject=None,abs_tol=0.):
 A,b=assemble(n,es);x=solve(A,b)
 c=dict(label=label,n=n,records=[w for e in es for w in e[:5]],parameters=list(bits(e[-1])for e in es),A=[[str(v)for v in row]for row in A],rhs=list(map(str,b)),unknowns=len(b),abs_tol=abs_tol)
 if reject:c['error']=reject;c['exact_singular']=x is None
 else:
  assert x is not None;assert all(sum(a*y for a,y in zip(row,x))==q for row,q in zip(A,b))
  c['solution']=list(map(str,x));c['powers']=list(map(str,physical(n,es,x)))
 cases.append(c)
case('tiny',1,[R(0,1,'1e15'),I(1,0,'1e-15')])
case('ordinal_divider',2,[V(0,2,12),R(0,1,2),R(1,2,2)])
case('floating_and_grounded_ordinal',3,[V(0,1,2),V(3,2,3),R(0,3,2),R(1,3,1),R(2,3,4),I(3,1,1)])
case('floating_voltage',2,[V(0,1,5),R(0,2,4),R(1,2,2),I(2,0,1)])
case('nonsym_positive_gm',2,[R(0,2,1),R(1,2,1),G(0,2,1,2,'0.125'),I(2,0,2),I(2,1,3)])
case('nonsym_negative_gm',2,[R(0,2,'0.5'),R(1,2,'0.5'),G(1,2,0,2,'-0.25'),I(2,0,3),I(2,1,-2)])
case('positive_self_gm',1,[R(0,1,2),G(0,1,0,1,'0.5'),I(1,0,3)])
case('grounded_chain_zero_current',2,[V(2,0,5),V(0,1,3)])
case('current_only',2,[I(2,0,1)],'Unanchored')
case('parallel_zero_loop',1,[V(0,1,0),V(0,1,0)],'VoltageLoop')
case('parallel_inconsistent_loop',1,[V(0,1,1),V(0,1,2)],'VoltageLoop')
case('floating_resistor',2,[R(0,1,1)],'Unanchored')
case('cancel_conductance',1,[R(0,1,1),G(0,1,0,1,-1)],'Unanchored')
case('unknown_proof_crossed',2,[R(0,2,1),R(1,2,1),G(0,2,1,2,2),I(2,0,1)],'NodalDominance')
case('loose_candidate_physical_reject',1,[R(0,1,1),I(1,0,3)],'Audit',abs_tol=1e6)
if __name__=='__main__':
 (P/'math-reference.json').write_bytes((json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n').encode());print(len(cases),sum('solution'in c for c in cases))
