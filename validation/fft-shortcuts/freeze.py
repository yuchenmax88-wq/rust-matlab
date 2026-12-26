"""Independent signed endpoint axis/zero fixtures. Frozen before Rust compilation."""
from pathlib import Path
import random
S=1<<80;MAX=(1<<2240)-1
rng=random.Random(7528556)
intervals=[(0,0),(-1,1),(1,1),(-1,-1),(-MAX,MAX),(MAX,MAX),(-MAX,-MAX),(-1<<1154,1<<2125)]
for _ in range(24):
 a=rng.getrandbits(rng.choice([1,80,1154,2178,2240]));b=rng.getrandbits(rng.choice([1,80,1154,2178,2240]))
 if rng.randrange(2):a=-a
 if rng.randrange(2):b=-b
 intervals.append(tuple(sorted((a,b))))
def neg(a):return (-a[1],-a[0])
with Path('axis.tsv').open('x') as f:
 for j,a in enumerate(intervals):
  for b in (intervals[j],(0,0),intervals[-j-1]):
   for p,(r,i) in enumerate(((a,b),(neg(b),a),(neg(a),neg(b)),(b,neg(a)))):
    f.write('\t'.join([str(p),*[f'{x:x}' for v in (a,b,r,i) for x in v]])+'\n')
print('axis fixtures',len(intervals)*3*4)
