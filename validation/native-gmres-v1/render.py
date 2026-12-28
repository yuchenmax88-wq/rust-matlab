#!/usr/bin/env python3
from pathlib import Path
import json
P=Path(__file__).resolve().parent
cs=json.loads((P/'math-reference.json').read_text())
def vals(xs):return '&['+','.join('0x'+x for x in xs)+']'
def ints(xs):return '&['+','.join(map(str,xs))+']'
out=['&[']
for c in cs:
 out.append('Case {label:"%s",n:%d,ptr:%s,rows:%s,values:%s,rhs:%s,restart:%d,iterations:%d,success:%s},'%(c['label'],c['n'],ints(c['ptr']),ints(c['rows']),vals(c['values']),vals(c['rhs']),c['restart'],c['max_iterations'],'true'if c['outcome']=='converged'else'false'))
out.append(']')
(P/'table.rs').write_bytes(('\n'.join(out)+'\n').encode())
