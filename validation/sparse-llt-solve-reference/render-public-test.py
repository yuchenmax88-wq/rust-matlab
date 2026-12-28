#!/usr/bin/env python3
"""Compact public 01c table from frozen reference; no private data or engine output."""
import json,sys
sys.stdout.reconfigure(newline="\n")
d=json.load(sys.stdin)
def sl(x):return '&['+','.join(map(str,x))+']'
def opt(x):return 'None' if x is None else 'Some('+str(x)+')'
def st(x):return json.dumps(x)
def hx(x):return '&['+','.join(map(str,bytes.fromhex(x)))+']'
def src(s):
 p=s['ptr'];r=s['row'];v=s['raw'];n=s['n']
 if 'words'in p:recipe='Recipe::Literal';pp=p['words'];rr=r['words'];vv=v['words']
 else:
  pp=rr=vv=[];sample=dict(v['sample'])
  if s['recipe']=='diagonal':recipe=f'Recipe::Diagonal({sample[0]})'
  elif s['recipe']=='star':recipe=f'Recipe::Star({sample[0]},{sample[1]},{sample[v["length"]-1]})'
  else:raise ValueError(s)
 return f'Source{{n:{n},recipe:{recipe},ptr:{sl(pp)},rows:{sl(rr)},raw:{sl(vv)}}}'
def rhs(b):
 w=b['owner']
 if 'words' in w: pat=w['words'];repeat=False
 else:pat=b['recipe']['pattern'];repeat=True
 maker={'canonical':'Dense','rank1':'Dense','view':'View','sparse':'Sparse','forged-hidden-nonfinite':'RejectOwner','forged-nonnative-type':'OldWireInert','forged-shape-overcap':'RejectShape','forged-zero-shape':'RejectShape','forged-layout':'RejectCapacity'}[b['ingress']]
 return 'Rhs{axes:'+sl(b['axes'])+',parent:'+sl(b['parent_axes'])+',strides:'+sl(b['strides'])+',offset:'+str(b['offset'])+',raw:'+sl(pat)+',len:'+str(w['length'])+',repeat:'+str(repeat).lower()+',maker:Maker::'+maker+'}'
def err(e):
 phase=e.get('phase','Admission');code=e['code'];r=e.get('resource')
 coords={k:e.get(k) for k in ('rhs','physical_word','original_row','permuted_row','prior_row','term_slot','csc_slot','output_word')}
 return 'ErrorExpected{code:'+st(code)+',phase:LltSolvePhaseV1::'+phase+',coords:LltSolveCoordsV1{'+','.join(k+':'+opt(v)for k,v in coords.items())+'},operation:'+('None' if 'operation'not in e else 'Some('+st(e['operation'])+')')+',resource:'+('None' if r is None else 'Some(LltSolveResourceV1::'+r.capitalize()+')')+','+','.join(k+':'+opt(e.get(k))for k in ('raw','original_raw','need','cap'))+',delta:'+opt(e['need'] if code=='R_A04_SPLLTS_WORK_LIMIT' else None)+'}'
keys='physical_checked normalize_attempts normalized initialized columns adoption_attempts adopted forward_setups forward_product_attempts forward_products forward_add_attempts forward_adds forward_terms forward_subtract_attempts forward_subtracts forward_divide_attempts forward_divides forward_stores forward_rows backward_setups backward_product_attempts backward_products backward_add_attempts backward_adds backward_terms backward_subtract_attempts backward_subtracts backward_divide_attempts backward_divides backward_stores backward_rows'.split()
for c in d['cases']:
 f=c['factor'];p=c['provided'];q=c['quote_expected'];qr=c['quote_arithmetic'];e=c['expected'];limits=c['limits']
 order='Order::Natural' if p is None else ('Order::Literal('+sl(p['words'])+')' if 'words'in p else 'Order::Rotate('+str(p['sample'][0][1])+')')
 quote='QuoteExpected::Valid('+sl([qr[k]for k in ('n','p','F','d','Q','H','BF','rhs_owner','output','B','payload','floor','upper')])+')' if q['status']=='valid' else 'QuoteExpected::Error(&'+err(q)+')'
 exp='Expected::Success('+hx(e['output']['sha256'])+')' if e['status']=='success' else 'Expected::Error(&'+err(e)+')'
 print('Case{label:'+st(c['label'])+',group:'+st(c['reuse_group'])+',source:'+src(c['factor_source'])+',order:'+order+',rhs:'+rhs(c['rhs'])+',limits:SparseLltSolveLimitsV1{resident_bytes:'+str(limits['resident'])+',work:'+str(limits['work'])+',payload_bytes:'+str(limits['payload'])+'},factor_counts:'+sl([f[k]for k in ('n','M','F','U','scale_bits','threshold_bits','retained')])+',pattern:'+hx(f['pattern_digest'])+',plan:'+hx(f['plan_digest'])+',source_digest:'+hx(f['source_digest'])+',factor_digest:'+hx(f['factor_digest'])+',factor_raw:'+hx(f['packed']['sha256'])+',quote:'+quote+',expected:'+exp+',progress:'+sl([e['progress'][k]for k in keys])+'},')
