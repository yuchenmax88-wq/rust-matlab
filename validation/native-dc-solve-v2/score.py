#!/usr/bin/env python3
from pathlib import Path
from fractions import Fraction as Q
import json,struct,sys
P=Path(__file__).resolve().parent
cs={c['label']:c for c in json.loads((P/'math-reference.json').read_text())}
zero_bounds=json.loads((P/'zero-bounds.json').read_text())
def decode(w):return Q(struct.unpack('<d',int(w,16).to_bytes(8,'little'))[0])
seen={};maxratio=Q(0);maxerr=Q(0)
for l in Path(sys.argv[1]).read_text().splitlines():
 if l.startswith('D2 SOLUTION '):
  _,_,label,words=l.split();c=cs[label];assert 'solution'in c;assert label not in seen;seen[label]='success'
  x=list(map(decode,words.split(',')));assert len(x)==c['unknowns']
  for row,b in zip(c['A'],c['rhs']):
   ts=[Q(a)*v for a,v in zip(row,x)];b=Q(b);res=abs(sum(ts)-b);den=sum(map(abs,ts))+abs(b)
   if den:
    ratio=res/den;assert ratio<=Q('2e-12'),(label,ratio);maxratio=max(maxratio,ratio)
    if any(Q(v)==0 for v in c['solution']):assert ratio<=Q(128,2**52),(label,'zero-bound premise',ratio)
   else:assert res==0
  for i,(actual,exact) in enumerate(zip(x,map(Q,c['solution']))):
   err=abs(actual-exact);tol=Q(zero_bounds[label][i]) if exact==0 else Q('1e-11')*max(abs(exact),Q('1e-12'));assert err<=tol,(label,i,err,tol);maxerr=max(maxerr,err)
 elif l.startswith('D2 REFUSAL '):
  _,_,label,code=l.split();assert cs[label]['error']==code;assert label not in seen;seen[label]='refusal'
assert seen.keys()==cs.keys(),(seen.keys(),cs.keys())
print(json.dumps(dict(success=sum(v=='success'for v in seen.values()),refusal=sum(v=='refusal'for v in seen.values()),max_exact_componentwise_residual=float(maxratio),max_abs_solution_error=float(maxerr)),sort_keys=True))
