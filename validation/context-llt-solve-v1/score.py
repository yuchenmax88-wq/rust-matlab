#!/usr/bin/env python3
"""Independent exact rational original-coordinate residual and energy scorer."""
from fractions import Fraction as Q
import sys,json,struct,hashlib
from pathlib import Path
def f(x):return struct.unpack('<d',struct.pack('<Q',x))[0]
cases={c['label']:c for c in json.load(open(Path(__file__).parent/'reference.json'))['cases']}
expected={(label,width)for label,c in cases.items()if "output"in c["expected"]for width in ("0","1")}
assert len(expected)==22,len(expected)
seen=set()
count=0;exact=0
for line in open(sys.argv[1]):
 if not line.startswith('SOLUTION '):continue
 _,label,width,raw=line.strip().split(' ');words=[int(z,16)for z in raw.split(',')]
 identity=(label,width);assert identity in expected and identity not in seen,identity
 seen.add(identity)
 c=cases[label];n,p=c['rhs_shape'];assert len(words)==n*p
 a=c['source'];A=[[Q(0)for _ in range(n)]for _ in range(n)]
 for j in range(n):
  for s in range(a['ptr'][j],a['ptr'][j+1]):A[a['rows'][s]][j]=Q.from_float(f(a['raw'][s]))
 all_exact=words==c['expected']['output']['words'];exact+=all_exact;count+=1
 metrics=[]
 for j in range(p):
  x=[Q.from_float(f(v))for v in words[j*n:(j+1)*n]];b=[Q.from_float(f(v))for v in c['rhs_words'][j*n:(j+1)*n]]
  worst=Q(0);worst_abs=Q(0)
  for i in range(n):
   terms=[A[i][k]*x[k]for k in range(n)];r=abs(sum(terms,Q(0))-b[i]);bound=abs(b[i])+sum(map(abs,terms),Q(0))
   worst=max(worst,r/bound if bound else Q(0));worst_abs=max(worst_abs,r)
  ea=sum((x[i]*sum((A[i][k]*x[k]for k in range(n)),Q(0))for i in range(n)),Q(0));eb=sum((x[i]*b[i]for i in range(n)),Q(0))
  if c.get('metrics'):
   ref=c['metrics'][j];r0=Q(ref['max_componentwise_scaled']);a0=Q(ref['max_abs'])
   assert worst<=r0+Q(64*n,2**52),(label,'scaled residual')
   # Scale-dependent absolute residual tolerance, not an arbitrary universal floor.
   scale=max([abs(t)for row in A for t in row]+list(map(abs,b))+[Q(0)])
   assert worst_abs<=a0+Q(64*n,2**52)*scale*max([abs(t)for t in x]+[Q(1)]),(label,'absolute residual')
  metrics.append(dict(max_abs=str(worst_abs),max_componentwise_scaled=str(worst),energy_A=str(ea),energy_B=str(eb)))
 print(json.dumps(dict(label=label,width=width,raw_exact=all_exact,raw_sha256=hashlib.sha256(struct.pack('<'+str(len(words))+'Q',*words)).hexdigest(),metrics=metrics),sort_keys=True))
assert count==22,count
assert seen==expected,sorted(expected-seen)
print(json.dumps(dict(total=count,raw_exact=exact),sort_keys=True))
