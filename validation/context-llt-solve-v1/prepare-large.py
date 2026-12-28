import json,sys,hashlib,struct
from pathlib import Path
P=Path(__file__).parent
x=json.load(open(P/'factor-large-reference.json'))
# New independent RHS/output recipe expected raw hashes, no measured product.
def repeated_sha(n,p,a,b):
 h=hashlib.sha256()
 for k,v in ((p,a),(p,b),(n-2*p,a)):
  full,rem=divmod(k,8192);chunk=struct.pack('<d',v)*8192
  for _ in range(full):h.update(chunk)
  h.update(struct.pack('<d',v)*rem)
 return h.hexdigest()
for c in x:
 n=c['n']
 if not c['band']:
  p=n//3;c['patch']=p;c['rhs_sha']=repeated_sha(n,p,2.5,-5.);c['expected_x_sha']=repeated_sha(n,p,1.25,-2.5);c['energy16']=50*n+150*p
 else:
  c['patch']=0;c['energy16']=0
  # Two columns exact reference x; compute rational dyadic source b by formula.
  def v(j,i):return (1.25 if i%2==0 else -2.5)if j==0 else(0.5 if i<n//2 else -1.5)
  h=hashlib.sha256();g=hashlib.sha256()
  for j in range(2):
   for i in range(n):
    y=v(j,i);b=4*y-(v(j,i-1)if i else 0)-(v(j,i+1)if i+1<n else 0)
    h.update(struct.pack('<d',b));g.update(struct.pack('<d',y))
  c['rhs_sha']=h.hexdigest();c['expected_x_sha']=g.hexdigest()
sys.stdout.buffer.write((json.dumps(x,sort_keys=True,separators=(',',':'))+'\n').encode())
