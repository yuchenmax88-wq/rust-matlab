"""Independently authored actual connected ladder binary decks; no product imports."""
import hashlib,json,struct
from pathlib import Path
D=Path(__file__).resolve().parent/'scale';D.mkdir(exist_ok=True)
out={}
def deck(n):
 p=D/f'ladder{n}.nvmna';ground=n;devices=n+2;params=n+3
 # actual native topology: n R records, 1 I, 1 C. One current drive, 3 exact targets.
 with p.open('wb') as f:
  f.write(b'NVMNA001'+struct.pack('<7Q',n,devices,params,1,2,3,n+1))
  for i in range(n):f.write(struct.pack('<5Q',0,i,ground if i==0 else i-1,2**64-1,2**64-1))
  f.write(struct.pack('<5Q',2,ground,n-1,2**64-1,2**64-1))
  f.write(struct.pack('<5Q',4,n-1,ground,2**64-1,2**64-1))
  for i in range(n):f.write(struct.pack('<d',1.))
  f.write(struct.pack('<3d',1.,1.,float(n)))
  f.write(struct.pack('<Q',n))
  f.write(struct.pack('<2d',0.,2.));f.write(struct.pack('<2d',1.,1.))
  f.write(struct.pack('<3d',0.,1.,2.));f.write(struct.pack('<3Q',0,1,2))
  for i in range(n):f.write(struct.pack('<d',float(i+1)))
  f.write(struct.pack('<d',0.))
 out[str(n)]={'file':p.name,'size':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'nodes':n,'devices':devices,'unknowns':n+1,'targets':3,'reference':'linear ladder x[i]=i+1 V, branch zero A; source/resistor n W; capacitor n^2/2 J, exact equilibrium'}
for n in (33,65,10000,100000):deck(n)
(D/'expected.json').write_text(json.dumps(out,indent=2)+'\n')
