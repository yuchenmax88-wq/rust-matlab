#!/usr/bin/env python3
"""Fresh independent synthetic original-coordinate sparse solve oracle (no old caps)."""
import importlib.util,json,sys,hashlib,struct
from pathlib import Path
P=Path(__file__).parent
sp=importlib.util.spec_from_file_location('oracle',P/'public/solve-reference.py');o=importlib.util.module_from_spec(sp);sp.loader.exec_module(o)
def matrix(s):return dict(n=s['n'],m=s['m'],ptr=s['ptr']['words'],rows=s['row']['words'],raw=s['raw']['words'])
out=[]
for c in json.load(open(P/'public/solve-reference.json'))['cases']:
 r=c['rhs'];fs=c['factor_source']
 if r.get('kind')!='dense' or r.get('ingress')!='canonical' or len(r['axes'])!=2 or r['axes'][0]!=fs['n'] or 'words'not in r['owner'] or 'words'not in fs['raw'] or c['label'].startswith('single-cap-'):continue
 a=matrix(fs);p=None if c['provided']is None else c['provided']['words'];b={k:v for k,v in r.items()if k!='owner'};b['owner']=r['owner']['words']
 e=o.ref(c['label'],a,b,order=p,group=c['reuse_group'])
 # Strip historical resource policy/receipts; only fresh math and exact numerical failure survive.
 out.append(dict(label=c['label'],group=c['reuse_group'],source=a,provided=p,f=e['factor']['F'],u=e['factor']['U'],scale=e['factor']['scale_bits'],threshold=e['factor']['threshold_bits'],factor_words=e['factor']['packed']['words'],rhs_shape=r['axes'],rhs_words=b['owner'],expected=e['expected'],metrics=e.get('metrics')))
sys.stdout.buffer.write((json.dumps(dict(scope='new context native solve mathematical reference, canonical native RHS only',cases=out),sort_keys=True,separators=(',',':'))+'\n').encode())
