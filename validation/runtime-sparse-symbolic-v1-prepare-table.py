#!/usr/bin/env python3
"""Render a compact Rust table from the independent public graph oracle.
Strict ingress failure is a different boundary from symbolic failure; do not
forge malformed source authority in release tests. Two legacy-wire zero
controls are maintained separately in the test module.
"""
import contextlib,json,sys,pathlib
# Explicit LF: Windows text stdout otherwise translates each print newline to CRLF.
sys.stdout.reconfigure(newline="\n")
d=json.load(sys.stdin)
def sl(x):return '&['+','.join(map(str,x))+']'
def opt(x):return 'None' if x is None else f'Some({x})'
def quote(x):return json.dumps(x)
def hx(s):return '&'+str(list(bytes.fromhex(s)))
def enum(k):return {'star':'Recipe::Star','diagonal':'Recipe::Diagonal'}.get(k,'Recipe::Literal')
# These are exactly the independent source-invalid authorities, not labels
# copied from an engine trace. Strict constructor rejects before analyzer.
ingress_bad_kinds={'StructurePointerEndpoint','StructurePointer','StructureRow','StructureRaw','Layout'}
for c in d['cases']:
 s=c['source'];e=c['expected'];q=c['quote_expected'];l=c['limits'];p=c['provided'];recipe=s.get('recipe')
 # independently classify strict CSC ingress from shape + visible canonical finite nonzero structure; no engine outputs
 m,n=s['m'],s['n']; M=s['M']
 dense=s.get('kind')=='dense'
 if recipe:valid=True
 else:
  pp=s['ptr']['words'];rr=s['row']['words'];vv=s['raw']['words']
  valid=(m>0 and n>0 and len(pp)==n+1 and len(rr)==len(vv) and M==len(rr) and pp[0]==0 and pp[-1]==M and all(0<=a<=b<=M for a,b in zip(pp,pp[1:])) and all(all(0<=r<m for r in rr[a:b]) and all(x<y for x,y in zip(rr[a:b],rr[a+1:b])) for a,b in zip(pp,pp[1:])) and all(v&0x7fffffffffffffff and ((v>>52)&0x7ff)!=0x7ff for v in vv))
 inp='Input{m:'+str(m)+',n:'+str(n)+',recipe:'+enum(recipe)+',ptr:'+sl(s['ptr'].get('words',[]) if not recipe else [])+',rows:'+sl(s['row'].get('words',[]) if not recipe else [])+',raw:'+sl(s['raw'].get('words',[]) if not recipe else [])+'}'
 order='Order::Natural' if p is None else ('Order::Literal('+sl(p['words'])+')' if 'words' in p else 'Order::Rotate('+str(p['sample'][0][1])+')')
 caps='SparseSymbolicLimitsV1{resident_bytes:'+str(l['resident'])+',work:'+str(l['work'])+',payload_bytes:'+str(l['payload'])+',max_fill:'+str(l['fill'])+'}'
 qx='QuoteExpectation::Error('+quote(q['code'])+')' if q['status']=='refused' else 'QuoteExpectation::Success('+sl([q[k] for k in ['n','M','source','provided','R1','mathematical_fill_lower','mathematical_fill_upper','policy_max_fill']])+')'
 f=e.get('fill_only',{})
 if e['status']=='structurally_valid' and f['outcome']=='fits_fill_cap':
  b=e['exact_capacity_example'];h=e['hash_bytes']
  outputs=['p','q','Lptr','Lrow','incptr','incpairs']
  exp='Expected::Success{counts:'+sl([n,M,e['F'],e['U'],b['retained'],b['R2'],b['R3'],133,h['pattern']+h['plan'],h['pattern_blocks']+h['plan_blocks']])+',pattern:'+hx(e['pattern_digest'])+',plan:'+hx(e['plan_digest'])+',arrays:&['+','.join(hx(e[k]['sha256']) for k in outputs)+']}'
 else:
  if e['status']=='structurally_valid':e={'code':'R_A04_SPS_FILL_LIMIT','phase':'Count','column':f['row'],'need':f['requested'],'cap':f['cap'],'counted_fill':f['cap']}
  phase=e['phase'] if e['phase'] not in ('metadata','preflight') else 'Admission'
  exp='Expected::Error{code:'+quote(e['code'])+',phase:SymbolicPhaseV1::'+phase+',col:'+opt(e.get('column'))+',row:'+opt(None if e.get('kind')=='MissingDiagonal' else e.get('row'))+',slot:'+opt(e.get('slot'))+',word:'+opt(e.get('word',e.get('index')))+',raw:'+opt(int(e['raw_word'],16) if 'raw_word' in e else None)+',need:'+opt(e.get('need') if 'resource' in e or phase=='Count' else None)+',cap:'+opt(e.get('cap'))+'}'
 print('Case{label:'+quote(c['label'])+',input:'+inp+',maker:'+('Maker::Dense' if dense else 'Maker::Canonical' if valid else 'Maker::RejectIngress')+',order:'+order+',limits:'+caps+',quote:'+qx+',expected:'+exp+'},')
