#!/usr/bin/env python3
import json,re,sys
from pathlib import Path
P=Path(__file__).resolve().parent
rows=json.load(open(P/'cancel-prefix-table.json'))
pat=re.compile(r'ND_CANCEL n=(\d+) cut=(\d+) stage=(\d+) prepaid=(\d+) authorized=(\d+) completed=(\d+) success=(true|false)')
actual=[]
for m in pat.finditer(Path(sys.argv[1]).read_text()):
    n,cut,stage,prepaid,authorized,completed=map(int,m.groups()[:6]);actual.append(dict(n=n,cut=cut,stage=stage,prepaid=prepaid,authorized=authorized,completed=completed,success=m[7]=='true'))
assert len(actual)==len(rows)==26,(len(actual),len(rows))
for a,e in zip(actual,rows):
    for k in ['n','cut','stage','prepaid','authorized','success']:assert a[k]==e[k],(k,a,e)
    assert e['completed_min']<=a['completed']<=e['completed_max'],(a,e)
print(json.dumps({'actual_cuts':len(actual),'exact_work_prefix':len(actual),'completed_within_bounded_contract':len(actual),'postcommit_success':sum(a['success']for a in actual),'completed_exact_span':sum(a['completed']==e['completed_max']for a,e in zip(actual,rows))},sort_keys=True))
