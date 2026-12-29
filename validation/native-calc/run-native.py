#!/usr/bin/env python3
"""Independent actual native calc checker; no private files; full bits hash."""
from pathlib import Path
import hashlib,json,re,subprocess,sys,tempfile,importlib.util
p=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('ref',p/'reference.py')
ref=importlib.util.module_from_spec(spec);spec.loader.exec_module(ref)
BIT=re.compile(r'[0-9a-f]{16}\Z')
def pairs(xs):
 d={}
 for k,v in xs:
  assert k not in d,('duplicate key',k);d[k]=v
 return d
def invalid(x):raise AssertionError(('nonstandard JSON constant',x))
def check(x,msg):assert x,msg
def verify(c,p):
 good='expected'in c
 check(p.returncode==(0 if good else 2),('exit',p.returncode,p.stderr[:100],p.stdout[:500]))
 check(not p.stderr,('stderr',p.stderr[:200]))
 check(0<len(p.stdout)<=2*1024*1024+1 and p.stdout.endswith(b'\n') and len(p.stdout.splitlines())==1,'one bounded JSON')
 d=json.loads(p.stdout,object_pairs_hook=pairs,parse_constant=invalid)
 check(type(d)is dict,'object')
 for k,v in [('schema',3),('scope','typed-calc-v1'),('status','computed'if good else'error')]:
  check(type(d.get(k))is type(v)and d[k]==v,('header',k,d.get(k),v))
 if good:
  for k,v in [('profile','ordinary-f64-v1'),('plan',c['expected'].get('plan','native-dense-v1')),('layout','column-major')]:check(d.get(k)==v,('header',k,d.get(k),v))
  e=c['expected'];vars=d.get('variables');check(type(vars)is dict and vars.keys()==e['variables'].keys(),('bindings',vars.keys(),e['variables'].keys()))
  for k,want in e['variables'].items():
   v=vars[k]
   check(v.get('kind')=='dense'and v.get('dtype')=='f64'and v.get('shape')==want['shape'],('shape',k))
   b=v.get('bits');check(type(b)is list and len(b)==want['length']and all(type(x)is str and BIT.fullmatch(x)for x in b),('bits',k))
   h=hashlib.sha256()
   for x in b:h.update(bytes.fromhex(x)[::-1])
   check(h.hexdigest()==want['sha256'],('raw digest',k,h.hexdigest(),want['sha256']))
   for i,x in want['samples'].items():check(b[int(i)]==x,('sample',k,i))
   if 'bits'in want:check(b==want['bits'],('exact tiny',k))
  r=d.get('receipt');check(type(r)is dict,'receipt')
  check(r.get('gemm_calls')==e.get('gemm_calls',0) and r.get('input_owners')==1 and r.get('view_calls')==e.get('view_calls',0) and r.get('materialize_calls')==e.get('materialize_calls',0),('current native calls',r,e.get('gemm_calls',0)))
  for k in ('kernels_started','scale_calls','accepted_allocations','work_spent','payload_spent','response_bound_bytes'):
   check(type(r.get(k))is int and r[k]==e[k],('receipt',k,r.get(k),e[k]))
  check(type(r.get('resident_peak_bytes'))is int and r['resident_peak_bytes']==e['resident_upper'],('actual peak',r.get('resident_peak_bytes'),e['resident_upper']))
  check(type(r.get('metadata_bytes'))is int and r['metadata_bytes']>=8192,'metadata separate quote')
  return dict(receipt=r,variables={k:dict(shape=v['shape'],words=len(v['bits']),sha256=e['variables'][k]['sha256'])for k,v in vars.items()})
 else:
  check('variables'not in d and 'result'not in d and 'receipt'not in d,'no partial response')
  for k in ('code','stage','kernels_started'):
   check(type(d.get(k))is type(c[k])and d[k]==c[k],('diagnostic',k,d.get(k),c[k]))
  start,end=d.get('start'),d.get('end')
  check(type(start)is int and type(end)is int and 0<=start<=end<=len(c['source'].encode()),'span')
  if 'span'in c:check([start,end]==c['span'],('span',[start,end],c['span']))
  check(d.get('input_offset')==c.get('input_offset'),('input offset',d.get('input_offset'),c.get('input_offset')))
  if 'element_index'in c:
   for k in ('element_index','raw_bits'):check(type(d.get(k))is type(c[k])and d[k]==c[k],('element diagnostic',k,d.get(k),c[k]))
  else:check('element_index'not in d and 'raw_bits'not in d,'element fields absent')
  return d
def main():
 exe=Path(sys.argv[1]).resolve();cases=json.load(open(p/'reference.json'))['cases'];fails=0
 for c in cases:
  with tempfile.TemporaryDirectory(prefix='nv-native-calc-')as td:
   root=Path(td);src=root/'source.rscript';f=root/'input.nvdense';s=c['source'].encode();raw=ref.carrier(c)
   check(hashlib.sha256(s).hexdigest()==c['source_sha256'] and hashlib.sha256(raw).hexdigest()==c['carrier_sha256'] and len(raw)==c['carrier_length'],'fixture identity')
   src.write_bytes(s);f.write_bytes(raw)
   native_flags=['--native-input',str(f),'--resident-bytes',str(c['caps'][0]),'--work-credits',str(c['caps'][1]),'--payload-bytes',str(c['caps'][2])]
   if 'omit_work'in c.get('flags',[]):del native_flags[4:6]
   if 'bad_work'in c.get('flags',[]):native_flags[5]='01'
   if 'also_sparse'in c.get('flags',[]):native_flags+=['--input',str(f)]
   args=['calc',str(src),*native_flags]
   if c['selected']is not None:args+=['--result',c['selected']]
   r=subprocess.run([str(exe),*args],capture_output=True,timeout=60)
   try:
    check(src.read_bytes()==s and f.read_bytes()==raw,'immutable input files')
    d=verify(c,r)
    print(json.dumps(dict(label=c['label'],pass_=True,stdout_sha256=hashlib.sha256(r.stdout).hexdigest(),observed=d),sort_keys=True,separators=(',',':')),flush=True)
   except Exception as e:
    fails+=1
    print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),exit=r.returncode,stdout_prefix=r.stdout[:2000].decode('utf-8','replace'),stderr=r.stderr[:1000].decode('utf-8','replace')),sort_keys=True,separators=(',',':')),flush=True)
 print(json.dumps(dict(total=len(cases),passed=len(cases)-fails,failed=fails),sort_keys=True),flush=True)
 return bool(fails)
if __name__=='__main__':sys.exit(main())
