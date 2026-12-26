"""Independent raw-bit proof-domain classification, no threshold retune.
The original 13 Fraction fixtures remain unchanged, including conservative refusal.
"""
from pathlib import Path
def grid(s):
 ranges=[]
 for x in s.split(','):
  raw=int(x,16); e=(raw>>52)&2047;m=raw&((1<<52)-1)
  if e:m+=1<<52
  if m:ranges.append((max(e-1,0)+(m&-m).bit_length()-1,max(e-1,0)+m.bit_length()))
 return (min(x[0] for x in ranges),max(x[1] for x in ranges)) if ranges else None
with Path('admission.tsv').open('x') as f:
 for i,l in enumerate(Path('exact.tsv').read_text().splitlines()):
  m,k,n,a,b,_=l.split('\t');k=int(k);g,h=grid(a),grid(b)
  if not g or not h:f.write(f'{i}\tZERO\n');continue
  lo=g[0]+h[0];top=g[1]+h[1]+(k-1).bit_length()
  passproof=lo>=1074 and top-lo<=53 and top<=3172
  f.write(f'{i}\t{"PASS" if passproof else "REFUSE"}\t{lo}\t{top}\n')
