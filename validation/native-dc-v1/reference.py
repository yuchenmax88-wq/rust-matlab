#!/usr/bin/env python3
"""Independent exact rational MNA and original-component KCL/power oracle."""
from fractions import Fraction as Q
from pathlib import Path
import json,struct
P=Path(__file__).resolve().parent
G='G'
def R(label,a,b,q):return ('R',label,a,b,str(q))
def V(label,a,b,q):return ('V',label,a,b,str(q))
def I(label,a,b,q):return ('I',label,a,b,str(q))
def VC(label,a,b,p,n,q):return ('C',label,a,b,p,n,str(q))
def make_deck(nodes,es):
 lines=['ruat-physics 2','time 0.1 s 0.1 s','ground G']+['node '+n for n in nodes]
 for e in es:
  k,l,a,b,*v=e
  if k=='R':lines.append(f'resistor {l} {a} {b} {v[0]} ohm')
  elif k=='V':lines.append(f'voltage {l} {a} {b} {v[0]} V')
  elif k=='I':lines.append(f'current {l} {a} {b} {v[0]} A')
  else:p,n,q=v;lines.append(f'voltage-controlled-current {l} {a} {b} {p} {n} {q} S')
 return '\n'.join(lines)+'\n'
def stamp(nodes,es):
 names=sorted(nodes);ix={n:i for i,n in enumerate(names)}
 volts=sorted(e[1]for e in es if e[0]=='V');vi={l:len(names)+i for i,l in enumerate(volts)}
 n=len(names)+len(volts);A=[[Q(0)]*n for _ in range(n)];rhs=[Q(0)]*n
 def a(i,j,x):
  if i is not None and j is not None:A[i][j]+=x
 def b(i,x):
  if i is not None:rhs[i]+=x
 for k,l,s,t,*v in es:
  i=ix.get(s);j=ix.get(t)
  if k=='R':
   g=1/Q(v[0]);a(i,i,g);a(i,j,-g);a(j,i,-g);a(j,j,g)
  elif k=='V':
   z=vi[l];a(i,z,1);a(j,z,-1);a(z,i,1);a(z,j,-1);b(z,Q(v[0]))
  elif k=='I':
   q=Q(v[0]);b(i,-q);b(j,q)
  else:
   p,m,g=v;p=ix.get(p);m=ix.get(m);g=Q(g);a(i,p,g);a(i,m,-g);a(j,p,-g);a(j,m,g)
 return names,volts,A,rhs
def solve(A,b):
 n=len(b);x=[list(map(Q,row))+[Q(y)]for row,y in zip(A,b)]
 for i in range(n):
  p=next((j for j in range(i,n)if x[j][i]),None)
  if p is None:return None
  x[p],x[i]=x[i],x[p];q=x[i][i];x[i]=[v/q for v in x[i]]
  for j in range(n):
   if j!=i:
    q=x[j][i];x[j]=[v-q*w for v,w in zip(x[j],x[i])]
 return [row[-1]for row in x]
def qstr(x):return str(x)
def pow_truth(names,volts,es,x):
 vn=dict(zip(names,x));vn[G]=Q(0);ib=dict(zip(volts,x[len(names):]));r=s=c=Q(0);kcl={n:Q(0)for n in names+[G]}
 for k,l,a,b,*v in es:
  d=vn[a]-vn[b]
  if k=='R':i=d/Q(v[0]);r+=d*i
  elif k=='V':i=ib[l];s-=d*i
  elif k=='I':i=Q(v[0]);s-=d*i
  else:p,n,g=v;i=Q(g)*(vn[p]-vn[n]);c+=d*i
  kcl[a]+=i;kcl[b]-=i
 assert all(v==0 for v in kcl.values());assert s-r-c==0
 return (s,r,c)
cases=[]
def case(label,nodes,e,expect=None,abs_tol=0.):
 names,volts,A,b=stamp(nodes,e);x=solve(A,b)
 c=dict(label=label,deck=make_deck(nodes,e),nodes=names,volts=volts,unknowns=len(b),nnz=sum(v!=0 for row in A for v in row),A=[[qstr(v)for v in row]for row in A],rhs=list(map(qstr,b)),abs_tol=abs_tol)
 if expect is None:
  assert x is not None
  assert all(sum(a*y for a,y in zip(row,x))==q for row,q in zip(A,b))
  c['solution']=list(map(qstr,x));c['powers']=list(map(qstr,pow_truth(names,volts,e,x)))
 else:c['error']=expect;c['exact_singular']=x is None
 cases.append(c)
case('tiny_current_r',['A'],[R('R','A',G,'1e15'),I('I',G,'A','1e-15')])
case('divider',['S','A'],[V('Drive','S',G,12),R('Up','S','A',2),R('Down','A',G,2)])
case('grounded_chain_orientation',['B','A'],[V('ZSource',G,'A',3),V('ASource','A','B',2),R('Bload','B',G,2),R('Aload','A',G,4)])
case('floating_voltage',['P','N'],[V('Bias','P','N',5),R('Pload','P',G,4),R('Nload','N',G,2),I('Inj',G,'P',1)])
case('nonsymmetric_vccs',['B','A'],[R('RA','A',G,1),R('RB','B',G,1),VC('Cross','A',G,'B',G,'0.125'),I('IA',G,'A',2),I('IB',G,'B',3)])
case('negative_vccs',['B','A'],[R('RA','A',G,'0.5'),R('RB','B',G,'0.5'),VC('Cross','B',G,'A',G,'-0.25'),I('IA',G,'A',3),I('IB',G,'B',-2)])
case('self_conductance',['A'],[R('RA','A',G,2),VC('Self','A',G,'A',G,'0.5'),I('IA',G,'A',3)])
case('two_sources_load',['B','A','C'],[V('Z1','A',G,5),V('A2','C','B',3),R('R1','A','B',2),R('R2','B',G,4),R('R3','C',G,1),VC('Gm','B',G,'A',G,'0.03125')])
case('floating_pair',['A','B'],[R('R','A','B',1)],'Unanchored')
case('zero_parallel_v',['A'],[V('V1','A',G,0),V('V2','A',G,0)],'VoltageLoop')
case('conductance_cancellation',['A'],[R('R','A',G,1),VC('Self','A',G,'A',G,-1)],'Unanchored')
case('cross_guard_invertible',['A','B'],[R('RA','A',G,1),R('RB','B',G,1),VC('Cross','A',G,'B',G,2),I('I',G,'A',1)],'NodalDominance')
case('rounded_unanchored',['A','B'],[R('R','A','B',1),R('Weak','A',G,'1e30')],'Unanchored')
case('high_tolerance_reject',['A'],[R('R','A',G,1),I('Inj',G,'A',3)],'Audit',abs_tol=1e6)
def render():
 out=['&[']
 for c in cases:
  deck=json.dumps(c['deck'])
  base='Case {label:"%s",deck:%s,nodes:%d,unknowns:%d,nnz:%d,abs_tol:%s,'%(c['label'],deck,len(c['nodes']),c['unknowns'],c['nnz'],repr(c['abs_tol']))
  if 'error'in c:base+='expected:Expected::Reject("'+c['error']+'")'
  else:
   # Rust expression uses pre-rounded binary64 values from exact fractions.
   def w(x):return '0x%016x'%struct.unpack('<Q',struct.pack('<d',float(Q(x))))[0]
   base+='expected:Expected::Good(&['+','.join(w(x)for x in c['solution'])+'],['+','.join(w(x)for x in c['powers'])+'])'
  out.append(base+'},')
 out.append(']')
 return '\n'.join(out)+'\n'
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n').encode())
 (P/'table.rs').write_bytes(render().encode())
 print(len(cases),sum('solution'in c for c in cases))
