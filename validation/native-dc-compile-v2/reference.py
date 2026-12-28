#!/usr/bin/env python3
"""Independent exact rational unnormalized MNA CSC compiler fixtures."""
from fractions import Fraction as Q
from pathlib import Path
import json,struct
P=Path(__file__).resolve().parent
S=(1<<64)-1
def r(a,b,x):return [0,a,b,S,S,x]
def v(a,b,x):return [1,a,b,S,S,x]
def i(a,b,x):return [2,a,b,S,S,x]
def g(a,b,p,n,x):return [3,a,b,p,n,x]
def bits(x):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def signed_rhs_at_origin(n,es,d):
 # Contract: b is IEEE unary negation of represented F(0).
 # Derive zero sign independently from +0 initial state and original record order.
 f=[0.0]*d;z=n
 def add(i,v):
  if i!=n and i is not None:f[i]+=v
 for kind,a,b,p,q,x in es:
  value=float(x)
  if kind==0:
   current=(1.0/value)*(0.0-0.0)
   add(a,current);add(b,-current)
  elif kind==1:
   # At all-zero state, branch current is +0; constraint residual = 0−V.
   add(a,0.0);add(b,-0.0)
   f[z]+=(0.0-0.0)-value;z+=1
  elif kind==2:
   add(a,value);add(b,-value)
  else:
   current=value*(0.0-0.0)
   add(a,current);add(b,-current)
 return [-v for v in f]
def compile(n,es):
 d=n+sum(e[0]==1 for e in es);a={};b=[Q(0)]*d;voltage=0;count=0
 def jac(i,j,x):
  nonlocal count
  if i is not None and j is not None:
   count+=1;a[(i,j)]=a.get((i,j),Q(0))+x
 def rhs(i,x):
  if i is not None:b[i]+=x
 for kind,f,t,p,q,x in es:
  f=None if f==n else f;t=None if t==n else t;x=Q(x)
  if kind==0:
   val=1/x
   for row,si in [(f,1),(t,-1)]:
    for col,sj in [(f,1),(t,-1)]:jac(row,col,si*sj*val)
  elif kind==1:
   z=n+voltage;voltage+=1
   for row,sign in [(f,1),(t,-1)]:jac(row,z,sign);jac(z,row,sign)
   rhs(z,x)
  elif kind==2:rhs(f,-x);rhs(t,x)
  else:
   p=None if p==n else p;q=None if q==n else q
   for row,si in [(f,1),(t,-1)]:
    for col,sj in [(p,1),(q,-1)]:jac(row,col,si*sj*x)
 ptr=[0];rows=[];vals=[]
 for col in range(d):
  for row in range(d):
   x=a.get((row,col),0)
   if x:rows.append(row);vals.append(bits(x))
  ptr.append(len(rows))
 represented=signed_rhs_at_origin(n,es,d)
 # All chosen nonzero synthetic terms are exact dyadics in this fixture; 
 # retain the exact Fraction reference and assert represented equality.
 rhs_words=[]
 for q,v in zip(b,represented):
  assert float(q)==v
  rhs_words.append(bits(v) if q==0 else bits(q))
 return d,voltage,count,ptr,rows,vals,rhs_words
C=[]
def case(label,n,es):
 d,vn,count,ptr,rows,vals,b=compile(n,es)
 C.append(dict(label=label,n=n,records=[w for e in es for w in e[:5]],params=[bits(e[-1])for e in es],unknowns=d,voltage_sources=vn,terms=count,ptr=ptr,rows=rows,values=vals,rhs=b))
case('mixed_ordinal_voltage_nonsym',3,[r(0,3,2),r(1,2,4),v(2,3,1.25),v(0,1,-2),i(3,2,3),g(1,3,0,2,.25),g(0,2,1,3,-.5)])
case('duplicate_stamp_exact_cancel',2,[r(0,2,1),g(0,2,0,2,-1),r(0,1,2),r(0,1,2),g(0,1,0,1,-1),i(2,0,2),i(0,2,.5),i(2,1,3)])
case('floating_voltage_loop',3,[v(0,1,0),v(0,1,0),r(2,3,2)])
case('current_only_no_jacobian',3,[i(3,0,1.5),i(1,3,2.25),i(0,1,-.5)])
case('grounded_voltage_orientation',2,[v(2,1,3),v(1,0,-2),r(0,2,1),i(2,0,-.25)])
case('crossed_two_gm',2,[r(0,2,1),r(1,2,2),g(0,2,1,2,2),g(1,2,0,2,-4)])
case('exact_zero_rhs_and_g',1,[r(0,1,2),i(1,0,3),i(0,1,3),g(0,1,0,1,-.5)])
case('zero_gain_still_term_call',2,[r(0,2,1),g(0,1,1,2,0),i(2,1,.5)])
case('permuted_record_order',3,[i(3,1,1),v(3,2,6),g(2,0,1,3,.125),v(0,1,-2),r(1,3,.5),r(0,2,2)])
def ints(xs):return '&['+','.join(map(str,xs))+']'
def vals(xs):return '&['+','.join('0x'+x for x in xs)+']'
def render():
 out=['&[']
 for c in C:out.append('Case{label:"%s",n:%d,records:%s,params:%s,unknowns:%d,voltage_sources:%d,terms:%d,ptr:%s,rows:%s,values:%s,rhs:%s},'%(c['label'],c['n'],ints(c['records']),vals(c['params']),c['unknowns'],c['voltage_sources'],c['terms'],ints(c['ptr']),ints(c['rows']),vals(c['values']),vals(c['rhs'])))
 out.append(']')
 return '\n'.join(out)+'\n'
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(C,sort_keys=True,separators=(',',':'))+'\n').encode())
 (P/'table.rs').write_bytes(render().encode())
 print(len(C),sum(len(c['values'])for c in C),sum(len(c['rhs'])for c in C),sum(c['terms']for c in C))
