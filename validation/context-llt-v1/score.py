#!/usr/bin/env python3
"""Independent actual factor digest and exact rational residual reconstruction."""
import sys,json,struct,hashlib
from fractions import Fraction as Q
from pathlib import Path
def f(w):return struct.unpack('<d',struct.pack('<Q',w))[0]
x={c['label']:c for c in json.load(open(Path(__file__).parent/'reference.json'))['cases']}
count=0;exact=0;maxerr=Q(0);maxabs=Q(0)
for line in open(sys.argv[1]):
 if not line.startswith('FACTOR '):continue
 _,label,w,digest,raw=line.strip().split(' ')
 w=int(w);words=[int(z,16)for z in raw.split(',')]
 c=x[label];assert len(words)==c['f'];assert c['status']=='success'
 plan=bytes.fromhex(c['widths'][str(w)]['plan_digest']);src=bytes.fromhex(c['widths'][str(w)]['source_digest'])
 h=hashlib.sha256(b'nv-context-sparse-llt-factor-v1\0'+plan+src+struct.pack('<QQQ',c['n'],c['m'],c['f'])+c['u'].to_bytes(16,'little')+struct.pack('<QQ',c['scale_bits'],c['threshold_bits']))
 h.update(struct.pack('<'+str(len(words))+'Q',*words));assert h.hexdigest()==digest,(label,'factor digest actual raw')
 n=c['n'];L=[[Q(0)for _ in range(n)]for _ in range(n)]
 for j in range(n):
  for s in range(c['lp'][j],c['lp'][j+1]):L[c['lr'][s]][j]=Q.from_float(f(words[s]))
 A=[[Q(0)for _ in range(n)]for _ in range(n)];a=c['source'];p=c['p'];q=c['q'];scale=Q.from_float(f(c['scale_bits']))
 for j in range(n):
  for s in range(a['ptr'][p[j]],a['ptr'][p[j]+1]):
   i=q[a['rows'][s]]
   # Binary64 normalization is intentional; original-scale truth separately.
   A[i][j]=Q.from_float(float(Q.from_float(f(a['raw'][s]))/scale))
 worst=Q(0);ab=Q(0)
 for i in range(n):
  for j in range(n):
   terms=[L[i][k]*L[j][k]for k in range(min(i,j)+1)]
   er=abs(A[i][j]-sum(terms,Q(0)));den=abs(A[i][j])+sum(map(abs,terms),Q(0))
   ab=max(ab,er);worst=max(worst,er/den if den else Q(0))
 # Tiny erased products can dominate relative scale at underflow; preserve
 # independent exact raw oracle and permit only the independently predicted
 # residual plus a conservative 64 n epsilon bound for ordinary differences.
 if c.get('residual'):
  refworst=Q(c['residual']['max_componentwise_scaled']);refabs=Q(c['residual']['max_abs'])
 else:
  refworst=Q(0);refabs=Q(0)
 assert worst<=refworst+Q(64*n,2**52),(label,'componentwise residual',str(worst),str(refworst))
 assert ab<=refabs+Q(64*n,2**52),(label,'absolute residual',str(ab),str(refabs))
 match=words==c['factor_words'];exact+=match;count+=1;maxerr=max(maxerr,worst);maxabs=max(maxabs,ab)
 print(json.dumps(dict(label=label,width=w,raw_exact=match,max_componentwise_scaled=str(worst),max_abs=str(ab),digest=digest),sort_keys=True))
assert count==35,count
print(json.dumps(dict(total=count,raw_exact=exact,max_componentwise_scaled=str(maxerr),max_abs=str(maxabs)),sort_keys=True))
