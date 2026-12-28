#!/usr/bin/env python3
"""Render frozen graph-clique results to Rust, not candidate output."""
import json,sys
sys.stdout.reconfigure(newline="\n")
x=json.load(sys.stdin)
def sl(a):return '&'+str(a)
def hx(s):return str(list(bytes.fromhex(s)))
def opt(x):return 'None' if x is None else 'Some('+str(x)+')'
def arr(z,w):
    a=z[str(w)]['arrays']; e=z[str(w)]
    return 'WidthExpected{f:'+str(e['F'])+',u:'+str(e['U'])+',plan:'+hx(e['plan_sha256'])+','+','.join(k+':'+sl(a[j]['words']) for k,j in [('p','p'),('q','q'),('lp','Lptr'),('lr','Lrows'),('ip','incptr'),('pairs','pairs')])+'}'
print('&[')
for c in x['small']:
 s=c['source'];q=s['provided']
 a='Case{label:'+json.dumps(c['label'])+',n:'+str(s['n'])+',m:'+str(s['M'])+',ptr:'+sl(s['ptr'])+',rows:'+sl(s['rows'])+',raw:'+sl(s['values_raw'])+',provided:'+('None' if q is None else 'Some('+sl(q)+')')+',pattern:'+hx(c['pattern_sha256'])+','
 if 'expected'in c:
    z=c['expected'];a+='expected:Expected::Valid(['+arr(z,4)+','+arr(z,8)+'])'
 else:
    e=c['semantic_refusal'];kind=e['kind']
    if kind in ('Shape','PermutationLength'):a+='expected:Expected::'+kind
    else:
        a+='expected:Expected::Core{kind:'+json.dumps(kind)+',col:'+opt(e.get('column'))+',row:'+opt(e.get('row',e.get('old')))+',slot:'+opt(e.get('slot'))+',word:'+opt(e.get('index'))+'}'
 print(a+'},')
print(']')
