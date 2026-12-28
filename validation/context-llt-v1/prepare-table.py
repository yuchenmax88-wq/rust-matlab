import sys,json
sys.stdout.reconfigure(newline="\n")
x=json.load(sys.stdin)
def sl(a):return '&'+str(a)
def hx(s):return str(list(bytes.fromhex(s)))
def opt(x):return 'None' if x is None else 'Some('+str(x)+')'
def sopt(x):return 'None' if x is None else 'Some('+json.dumps(x)+')'
def source(a):return 'Source{n:'+str(a['n'])+',m:'+str(a['m'])+',ptr:'+sl(a['ptr'])+',rows:'+sl(a['rows'])+',raw:'+sl(a['raw'])+'}'
print('&[')
for c in x['cases']:
 s='Case{label:'+json.dumps(c['label'])+',base:'+source(c['base'])+',source:'+source(c['source'])+',provided:'+('None'if c['provided']is None else'Some('+sl(c['provided'])+')')+',f:'+str(c['f'])+',u:'+str(c['u'])+',pattern:'+hx(c['pattern_digest'])+',plan:['+','.join(hx(c['widths'][str(w)]['plan_digest'])for w in (4,8))+'],'
 if c['status']=='success':
  # Exact raw bits for single/diagonal and zero/subnormal boundary. General
  # cases use fresh expected numerical values and rational residual scoring.
  simple=c['label'].startswith(('single-','diagonal-','exact-structural','product-underflow','signed-product'))
  s+='expected:Expected::Valid{scale:'+str(c['scale_bits'])+',threshold:'+str(c['threshold_bits'])+',words:'+sl(c['factor_words'])+',source_hash:['+','.join(hx(c['widths'][str(w)]['source_digest'])for w in (4,8))+'],factor_hash:['+','.join(hx(c['widths'][str(w)]['factor_digest'])for w in (4,8))+'],simple:'+str(simple).lower()+'}'
 else:
  e=c['error'];phase=e['phase']
  if phase=='Admission':s+='expected:Expected::Ingress('+json.dumps('ShapeMismatch'if e['code'].endswith('_SHAPE')else'CountMismatch')+')'
  else:
   coords={k:e.get(k)for k in ('original_col','original_row','original_slot','mirror_slot','col','row','prior_col','prior_slot','target_slot','word')}
   if phase=='RebindPointers':coords['word']=e['index']
   if phase=='RebindRows':coords['original_slot']=e['index']
   op=e.get('operation')
   if op=='normalize_divide':op='normalize_erasure'
   if e['code'].endswith('DIAGONAL_NONPOSITIVE'):op='original_diagonal_nonpositive'
   if e['code'].endswith('NOT_SYMMETRIC'):op='original_pair_not_symmetric'
   s+='expected:Expected::Core{code:'+json.dumps(e['code'])+',phase:'+json.dumps(phase)+',coords:ExpectedCoords{'+','.join(k+':'+opt(v)for k,v in coords.items())+'},op:'+sopt(op)+',raw:'+opt(e.get('raw'))+',mirror_raw:'+opt(e.get('mirror_raw'))+',original_raw:'+opt(e.get('source_raw'))+',expected:'+opt(e.get('expected'))+',actual:'+opt(e.get('actual'))+'}'
 print(s+'},')
print(']')
