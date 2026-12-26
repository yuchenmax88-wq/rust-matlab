"""Independent full four-corner integer interval oracle, fixed before compile."""
from random import Random
from pathlib import Path
S=1<<80;M=(1<<2240)-1
rng=Random(430630)
a=[(-M,M),(-M,-M),(-M,-1),(-M,0),(-1,1),(0,0),(0,1),(0,M),(1,1),(1,M),(M,M),(-1<<80,1<<80),(-1<<1154,1<<2125)]
for _ in range(32):
 x=rng.getrandbits(rng.choice([1,63,64,80,1154,2178,2212,2240]));y=rng.getrandbits(rng.choice([1,63,64,80,1154,2178,2212,2240]))
 a.append(tuple(sorted((x if rng.randrange(2) else -x,y if rng.randrange(2) else -y))))
b=[(-S,-S),(-S,-1),(-S,-S+1),(-S//2,-1),(-1,-1),(-1,0),(-S,0),(-S,S),(-1,1),(0,0),(0,1),(1,1),(1,S//2),(1,S),(S-1,S),(S,S),(-S-1,0),(0,S+1),(S,-S),(2,1),(-1,-2)]
for _ in range(16):
 b.append(tuple(sorted((rng.randint(-S,S),rng.randint(-S,S)))))
with Path('extrema.tsv').open('x') as f:
 for l,h in a:
  for c,d in b:
   vals=[x*y for x in (l,h) for y in (c,d)]
   lo=min(vals)//S;hi=-((-max(vals))//S)
   expect='ERR' if not all(-S<=v<=S for v in (c,d)) or abs(lo)>M or abs(hi)>M else f'{lo:x},{hi:x}'
   f.write(f'{l:x}\t{h:x}\t{c}\t{d}\t{expect}\n')
print('cases',len(a)*len(b),'endpoints',len(a),'coefficients',len(b))
