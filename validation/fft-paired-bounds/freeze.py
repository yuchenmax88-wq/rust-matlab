"""Frozen exact integer floor/ceil pair oracle before Rust compile."""
from pathlib import Path
from random import Random
S=1<<80;M=(1<<2240)-1
rng=Random(793276)
cases=[]
v=[0,1,-1,S-1,-S+1,S,-S,((1<<53)-1)<<2125,-(((1<<53)-1)<<2125),M,-M]
for a in v:
 for c in [-S-1,-S,-S+1,-S//3,-1,0,1,S//3,S-1,S,S+1,-(1<<127),(1<<127)-1]:cases.append((a,c))
# Deliberately construct exact remainder residues, including values either
# side of bit79, near full-grid upper magnitude, and both signs.
for c in [1,3,S-3,S-1]:
 for rem in [0,1,(1<<79)-1,1<<79,(1<<79)+1,S-1]:
  low=(rem*pow(c,-1,S))%S
  a=((M-low)//S)*S+low
  for x in [low,a,-low,-a]:
   cases.extend([(x,c),(x,-c)])
for _ in range(128):
 a=rng.getrandbits(rng.choice([1,63,64,65,79,80,81,1154,2178,2212,2240]));c=rng.randrange(-S,S+1)
 cases.append((a if rng.randrange(2) else -a,c))
with Path('pairs.tsv').open('x') as f:
 for a,c in cases:
  lo=a*c//S;hi=-((-a*c)//S)
  expect='ERR' if not -S<=c<=S or abs(lo)>M or abs(hi)>M else f'{lo:x},{hi:x}'
  f.write(f'{a:x}\t{c}\t{expect}\n')
print('pairs',len(cases),'valid',sum(-S<=c<=S for a,c in cases))
