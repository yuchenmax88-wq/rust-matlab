"""Independent exact Fraction matrix contraction oracle, frozen before Rust run."""
from fractions import Fraction as F
from random import Random
from pathlib import Path
import struct
def bits(v):return struct.pack('>d',v).hex()
r=Random(1800);cases=[]
def add(m,k,n,a,b):
 assert len(a)==m*k and len(b)==k*n
 out=[]
 for i in range(m):
  for j in range(n):
   v=sum((F.from_float(a[i*k+p])*F.from_float(b[p*n+j]) for p in range(k)),F(0))
   out.append(float(v) if v else 0.)
 cases.append((m,k,n,a,b,out))
add(2,3,4,[1.,2.,3.,-4.,5.,6.],[float(x) for x in [1,2,3,4,5,6,7,8,9,10,11,12]])
for m,k,n in [(17,19,33),(33,65,17),(3,33,31),(32,64,32),(1,7,1)]:
 a=[r.randint(-63,63)*2.**-8 for _ in range(m*k)]
 b=[r.randint(-127,127)*2.**-4 for _ in range(k*n)]
 add(m,k,n,a,b)
add(3,1,2,[-0.,2.,-3.],[-0.,4.])
add(2,2,3,[-0.,0.,0.,-0.],[1.,2.,3.,-4.,-5.,-6.])
add(1,3,1,[2.**50,1.,-2.**50],[1.,1.,1.])
M=float.fromhex('0x1.fffffffffffffp1023');T=float.fromhex('0x0.0000000000001p-1022')
add(1,1,1,[M],[1.])
add(1,2,1,[2.**1023,-2.**1023],[0.5,0.5])
add(1,2,1,[T,T],[1.,-1.])
add(1,2,2,[T,T],[1.,0.,0.,1.])
with Path('exact.tsv').open('x') as f:
 for m,k,n,a,b,out in cases:
  f.write('\t'.join([str(m),str(k),str(n),','.join(map(bits,a)),','.join(map(bits,b)),','.join(map(bits,out))])+'\n')
print('cases',len(cases),'output lanes',sum(x[0]*x[2] for x in cases))
