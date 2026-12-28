import sys,json
sys.stdout.reconfigure(newline="\n")
x=json.load(sys.stdin)
def sl(a):return '&'+str(a)
def opt(v):return 'None'if v is None else'Some('+str(v)+')'
print('&[')
for c in x['cases']:
 a=c['source'];p=c['provided'];e=c['expected'];pr=e['progress']
 s='Case{label:'+json.dumps(c['label'])+',group:'+json.dumps(c['group'])+',n:'+str(a['n'])+',ptr:'+sl(a['ptr'])+',rows:'+sl(a['rows'])+',raw:'+sl(a['raw'])+',provided:'+('None'if p is None else'Some('+sl(p)+')')+',f:'+str(c['f'])+',u:'+str(c['u'])+',scale:'+str(c['scale'])+',factor:'+sl(c['factor_words'])+',shape:'+str(c['rhs_shape'])+',rhs:'+sl(c['rhs_words'])+',progress:'+str([pr[k]for k in ('normalize_attempts','normalized','forward_setups','forward_terms','forward_rows','backward_setups','backward_terms','backward_rows','columns')])+','
 if e['status']=='success':s+='expected:Expected::Success('+sl(e['output']['words'])+')'
 else:
  fields=('rhs','original_row','permuted_row','prior_row','term_slot','csc_slot')
  s+='expected:Expected::Error{code:'+json.dumps(e['code'])+',phase:'+json.dumps(e['phase'])+',op:'+json.dumps(e['operation'])+',coords:Coords{'+','.join(k+':'+opt(e.get(k))for k in fields)+'},raw:'+opt(e.get('raw'))+',original_raw:'+opt(e.get('original_raw'))+'}'
 print(s+'},')
print(']')
