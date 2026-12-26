"""Independent exact zero and Euclidean map fixtures, freeze before Rust tests."""
from math import gcd
from pathlib import Path
from random import Random
S=1<<63
def units(raw):
 e=(raw>>52)&0x7ff;m=raw&((1<<52)-1)
 assert e!=0x7ff
 if e:m=(m+(1<<52))<<(e-1)
 return -m if raw&S else m
with Path('map.tsv').open('x') as f:
 for i in range(12):
  n=1<<i
  for k in range(n):
   g=gcd(n,k);q=n//g;h=k//g
   f.write(f'{n}\t{k}\t{q.bit_length()-1}\t{(h%4-1)//2 if q>=4 else 0}\n')
r=Random(7_932_760)
maxf=0x7fefffffffffffff
markers=[0,S,1,S|1,0x000fffffffffffff,0x800fffffffffffff,0x0010000000000000,0x8010000000000000,0x3ff0000000000000,0xbff0000000000000,maxf,S|maxf]
cases=[[],[0],[S],[0,S],[maxf,maxf,S|maxf,S|maxf],[maxf,1,S|maxf],[1,S|1],[(S|1),1]]
for v in markers:
 cases.extend([[v],[v,v^S],[v,v^S,1],[v,v^S,S|1]])
for _ in range(128):
 a=[]
 for j in range(r.randint(1,64)):
  x=r.getrandbits(64)
  if (x>>52)&2047==2047:x^=1<<52
  a.append(x)
 b=a+[x^S for x in a];r.shuffle(b)
 cases.extend([a,b,b+[1],b+[S|1]])
with Path('zeros.tsv').open('x') as f:
 for a in cases:
  f.write(','.join(f'{x:016x}' for x in a)+'\t'+str(int(sum(map(units,a))==0))+'\n')
print('maps',sum(1<<i for i in range(12)),'zero cases',len(cases),'zero true',sum(sum(map(units,a))==0 for a in cases))
