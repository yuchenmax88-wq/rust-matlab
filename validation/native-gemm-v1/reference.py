#!/usr/bin/env python3
"""Independent column-major GEMM oracle: exact rational finite operations, RNE via Python."""
from fractions import Fraction as F
from pathlib import Path
import json,math,struct
P=Path(__file__).resolve().parent
def bits(x): return struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def word(x):return '%016x'%bits(x)
def rnd(v):
 try:return float(v)
 except OverflowError:return -math.inf if v<0 else math.inf
def mul(a,b):
 if not math.isfinite(a) or not math.isfinite(b):return a*b
 if a==0 or b==0:return a*b # IEEE sign
 return rnd(F(a)*F(b))
def add(a,b):
 if not math.isfinite(a) or not math.isfinite(b):return a+b
 if a==0 and b==0:return a+b
 return rnd(F(a)+F(b))
def oracle(m,k,n,a,b):
 out=[]
 for j in range(n):
  for i in range(m):
   s=0.
   for l in range(k):s=add(s,mul(a[l*m+i],b[j*k+l]))
   out.append(0. if s==0 else s)
 return out
MAX=float.fromhex('0x1.fffffffffffffp+1023')
MIN=float.fromhex('0x0.0000000000001p-1022')
E=2.**-52
cases=[]
def push(label,m,k,n,a,b):
 assert len(a)==m*k and len(b)==k*n
 a=list(map(float,a));b=list(map(float,b))
 out=oracle(m,k,n,a,b);fail=next((i for i,x in enumerate(out)if not math.isfinite(x)),None)
 assert fail is None or not math.isnan(out[fail])
 q=dict(label=label,m=m,k=k,n=n,a=list(map(word,a)),b=list(map(word,b)),w=len(a)+len(b)+2*m*n+2*m*n*k)
 if fail is None:q['out']=list(map(word,out))
 else:q['failure']=[fail,fail%m,fail//m,word(out[fail])]
 cases.append(q)
push('scalar',1,1,1,[1.25],[-2.5])
push('rectangular',3,2,4,[1,2,3,-4,5,-6],[2,3,-4,1,0,2,5,-3])
push('row_col',1,5,1,[1,3,-7,9,2],[8,-6,4,0,1])
push('outer',4,1,3,[-3,2,0,5],[2,-1,0])
push('nonfused',1,2,1,[-1,1+E],[1,1-E])
push('ascending_k',1,3,1,[2**53,1,-2**53],[1,1,1])
push('ascending_k_nonzero',1,3,1,[2**53,-2**53,1],[1,1,1])
push('signedzero_minsub',2,2,3,[-0.,-MIN,MIN,MIN],[.5,.5,-.5,-.5,2,-1])
push('near_max',2,2,1,[MAX,MAX,-MAX,-MAX],[.5,.25])
push('negative_product_overflow',2,1,2,[1,-MAX],[2,1])
push('positive_accum_overflow',2,2,1,[1,MAX,1,MAX],[1,1])
push('first_nonfinite_colmajor',65,1,2,[1]*64+[MAX],[2,4])
push('tile_boundaries',65,33,33,[(i*17+j*7)%19-9 for j in range(33)for i in range(65)],[(i*11+j*13)%17-8 for j in range(33)for i in range(33)])
for m,k,n in [(2,7,5),(9,1,2),(7,11,3),(3,31,34),(64,32,32),(63,31,31)]:
 push(f'grid_{m}_{k}_{n}',m,k,n,[((i*7+j*11)%23-11)/8 for j in range(k)for i in range(m)],[((i*13+j*5)%19-9)/4 for j in range(n)for i in range(k)])
def arr(xs):return '&['+','.join('0x'+x for x in xs)+']'
def render():
 out=['&[']
 for c in cases:
  v='Case {label:"%s", m:%d,k:%d,n:%d,a:%s,b:%s,w:%d,'%(c['label'],c['m'],c['k'],c['n'],arr(c['a']),arr(c['b']),c['w'])
  if 'out'in c:v+='expected: Expected::Good('+arr(c['out'])+')'
  else:
   idx,row,col,b=c['failure'];v+='expected: Expected::NonFinite(%d,%d,%d,0x%s)'%(idx,row,col,b)
  out.append(v+'},')
 return '\n'.join(out+ [']',''])
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n').encode())
 (P/'table.rs').write_bytes(render().encode())
 print(len(cases),sum('out'in c for c in cases),sum(len(c.get('out',[]))for c in cases))
