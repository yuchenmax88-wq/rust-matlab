#!/usr/bin/env python3
from pathlib import Path
from fractions import Fraction
import json,struct,math
P=Path(__file__).resolve().parent
cases=json.loads((P/'math-reference.json').read_text())
def qbits(x):return '0x%016x'%struct.unpack('<Q',struct.pack('<d',float(Fraction(x))))[0]
def inverse(A):
 n=len(A);a=[list(map(Fraction,row))+[Fraction(i==j)for j in range(n)]for i,row in enumerate(A)]
 for i in range(n):
  k=next(j for j in range(i,n)if a[j][i]);a[k],a[i]=a[i],a[k];v=a[i][i];a[i]=[x/v for x in a[i]]
  for j in range(n):
   if j!=i:
    v=a[j][i];a[j]=[x-v*y for x,y in zip(a[j],a[i])]
 return [row[n:]for row in a]
def bound(c):
 A=[list(map(Fraction,row))for row in c['A']];b=list(map(Fraction,c['rhs']));x=list(map(Fraction,c['solution']));ai=inverse(A)
 row_scale=[abs(rhs)+sum(abs(a*v)for a,v in zip(row,x))for row,rhs in zip(A,b)]
 delta=Fraction(128,2**52)
 # Independently derive a bound including residual row-scale feedback.
 # |e| <= δ|A^-1|s + B|e|, B=δ|A^-1||A|.
 n=len(A)
 first=[delta*sum(abs(v)*s for v,s in zip(row,row_scale))for row in ai]
 B=[[delta*sum(abs(ai[i][k])*abs(A[k][j])for k in range(n))for j in range(n)]for i in range(n)]
 beta=max(sum(row)for row in B);assert beta<1
 L=max(first)/(1-beta)
 return [(first[i]+sum(B[i])*L) if value==0 else Fraction(0) for i,value in enumerate(x)]
def outward_bits(q):
 v=float(q)
 if Fraction(v)<q:v=math.nextafter(v,math.inf)
 return '0x%016x'%struct.unpack('<Q',struct.pack('<d',v))[0]
def ints(x):return '&['+','.join(map(str,x))+']'
def vals(x):return '&['+','.join('0x'+v for v in x)+']'
out=['&['];zero_bounds={}
for c in cases:
 s='Case {label:"%s",n:%d,records:%s,parameters:%s,unknowns:%d,abs_tol:%s,'%(c['label'],c['n'],ints(c['records']),vals(c['parameters']),c['unknowns'],repr(c['abs_tol']))
 if 'error'in c:s+='zero_bounds:&[],expected:Expected::Reject("'+c['error']+'")'
 else:
  b=bound(c);zero_bounds[c['label']]=list(map(str,b))
  s+='zero_bounds:&['+','.join(outward_bits(q)for q in b)+'],expected:Expected::Good(&['+','.join(qbits(x)for x in c['solution'])+'],['+','.join(qbits(x)for x in c['powers'])+'])'
 out.append(s+'},')
out.append(']')
(P/'zero-bounds.json').write_bytes((json.dumps(zero_bounds,sort_keys=True,separators=(',',':'))+'\n').encode())
(P/'table.rs').write_bytes(('\n'.join(out)+'\n').encode())
