#!/usr/bin/env python3
"""Render compact frozen public R2 test table. No retained cases or engine outputs."""
import json,sys
# Explicit LF for byte-exact table regeneration on Windows.
sys.stdout.reconfigure(newline="\n")
d=json.load(sys.stdin)
def sl(x):return '&['+','.join(map(str,x))+']'
def opt(x):return 'None' if x is None else 'Some('+str(x)+')'
def st(x):return json.dumps(x)
def hx(x):return '&['+','.join(map(str,bytes.fromhex(x)))+']'
def src(s):
 p=s['ptr'];r=s['row'];v=s['raw'];n=s['n'];m=s['m']
 if 'words' in p:recipe='Recipe::Literal';pp=p['words'];rr=r['words'];vv=v['words']
 else:
  pp=rr=vv=[]
  sample=dict(v['sample'])
  if s['recipe']=='diagonal':recipe=f'Recipe::Diagonal({sample[0]})'
  elif s['recipe']=='star':recipe=f'Recipe::Star({sample[0]},{sample[1]},{sample[v["length"]-1]})'
  else:raise ValueError(s)
 return f'Input{{m:{m},n:{n},recipe:{recipe},ptr:{sl(pp)},rows:{sl(rr)},raw:{sl(vv)}}}'
def err(e,stage):
 p=e.get('phase','Admission')
 code=e['code']
 op=e.get('operation')
 if op=='normalize_divide':op='normalize_erasure'
 op=op or {'R_A04_SPLLT_EXPLICIT_ZERO':'source_explicit_zero','R_A04_SPLLT_NONFINITE':'source_nonfinite','R_A04_SPLLT_DIAGONAL_NONPOSITIVE':'original_diagonal_nonpositive','R_A04_SPLLT_NOT_SYMMETRIC':'original_pair_not_symmetric'}.get(code)
 coords={k:e.get(k) for k in ('original_col','original_row','original_slot','mirror_slot','col','row','prior_col','prior_slot','target_slot','word')}
 if 'index' in e:coords['original_slot' if p=='RebindRows' else 'word']=e['index']
 fields=','.join(k+':'+opt(v) for k,v in coords.items())
 r=e.get('resource');res='None' if not r else 'Some(LltResourceV1::'+r.capitalize()+')'
 return 'ErrorExpected{code:'+st(code)+',phase:LltPhaseV1::'+p+',coords:LltCoordsV1{'+fields+'},operation:'+('None' if op is None else 'Some('+st(op)+')')+',resource:'+res+','+','.join(k+':'+opt(e.get(n)) for k,n in [('raw','raw'),('mirror_raw','mirror_raw'),('original_raw','source_raw'),('expected','expected'),('actual','actual'),('need','need'),('cap','cap')])+',delta:'+opt(e['need'] if code=='R_A04_SPLLT_WORK_LIMIT' and p=='Admission' else None)+'}'
keys='ptr rows raw original_entries positive_diags mirrors mirror_steps prepared source_maps normalize_attempts normalized incidents product_attempts products add_attempts adds subtract_attempts subtracts diag_attempts ratio_attempts ratios sqrt_attempts diags divide_attempts divides writes cols'.split()
for c in d['cases']:
 p=c['plan'];q=c['quote_expected'];qr=c['quote_arithmetic'];e=c['expected'];caps=c['limits'];provided=c['provided']
 order='Order::Natural' if provided is None else ('Order::Literal('+sl(provided['words'])+')' if 'words' in provided else 'Order::Rotate('+str(provided['sample'][0][1])+')')
 maker={'canonical':'Maker::Canonical','legacy-wire':'Maker::Legacy','dense':'Maker::Dense','forged-only':'Maker::RejectIngress'}[c['ingress']]
 quote='QuoteExpected::Valid('+sl([qr[k] for k in ('n','m','f','u','S','P','B','payload','retained','floor','upper')])+')' if q['status']=='valid' else 'QuoteExpected::Error(&'+err(q,'Quote')+')'
 progress=sl([e['progress'][k] for k in keys])
 if e['status']=='success':
  exp='Expected::Success{scale:'+str(c['scale_bits'])+',threshold:'+str(c['threshold_bits'])+',source_digest:'+hx(c['source_digest'])+',factor_digest:'+hx(e['factor_digest'])+',words_sha:'+hx(e['factor_words']['sha256'])+'}'
 else:exp='Expected::Error(&'+err(e,'Factor')+')'
 print('Case{label:'+st(c['label'])+',base:'+src(c['plan_source'])+',source:'+src(c['source'])+',maker:'+maker+',order:'+order+',limits:SparseLltLimitsV1{resident_bytes:'+str(caps['resident'])+',work:'+str(caps['work'])+',payload_bytes:'+str(caps['payload'])+'},plan_counts:'+sl([p[k] for k in ('n','M','F','U')])+',pattern_digest:'+hx(p['pattern_digest'])+',plan_digest:'+hx(p['plan_digest'])+',quote:'+quote+',expected:'+exp+',progress:'+progress+',scale:'+opt(c.get('scale_bits'))+',threshold:'+opt(c.get('threshold_bits'))+'},')
