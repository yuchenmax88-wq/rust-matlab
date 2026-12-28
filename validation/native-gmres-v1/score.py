#!/usr/bin/env python3
from pathlib import Path
import json,sys,math,importlib.util
P=Path(__file__).resolve().parent
s=importlib.util.spec_from_file_location('mathref',P/'math-reference.py')
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
cs={c['label']:c for c in json.loads((P/'math-reference.json').read_text())}
seen=set();ok=bad=0;max_rel=0.
for line in Path(sys.argv[1]).read_text().splitlines():
 if line.startswith('GMRES SOLUTION '):
  _,_,label,words=line.split();assert label not in seen;seen.add(label);c=cs[label]
  assert c['outcome']=='converged'
  xs=words.split(',');assert len(xs)==c['n']
  r,b=m.residual_sq(c,xs)
  if b:
   ratio=math.sqrt(float(r/b));assert ratio<=c['rtol']*1.01,(label,ratio);max_rel=max(max_rel,ratio)
  else:assert r==0
  ok+=1
 elif line.startswith('GMRES REFUSAL '):
  _,_,label,code=line.split();assert label not in seen;seen.add(label);assert cs[label]['outcome']!='converged';assert code in ('NoConvergence','Breakdown','Pivot');bad+=1
assert seen==set(cs),(seen,set(cs))
print(json.dumps(dict(success=ok,refusal=bad,max_exact_rational_relative_residual=max_rel),sort_keys=True))
