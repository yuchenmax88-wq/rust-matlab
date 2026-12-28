#!/usr/bin/env python3
"""Independent black-box current native multi-input calc; no product imports."""
from pathlib import Path
import hashlib,importlib.util,json,subprocess,sys,tempfile
P=Path(__file__).resolve().parent
sp=importlib.util.spec_from_file_location('ref',P/'reference.py');ref=importlib.util.module_from_spec(sp);sp.loader.exec_module(ref)
def check(x,msg):assert x,msg
def unique(pairs):
 d={}
 for k,v in pairs:check(k not in d,('duplicate key',k));d[k]=v
 return d
def invalid(x):raise AssertionError(('invalid JSON',x))
def decode(a):return (a['shape'],[ref.dbl(w)for w in a['words']])
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def main():
 exe=Path(sys.argv[1]).resolve();cs=json.loads((P/'reference.json').read_text());fails=0
 with tempfile.TemporaryDirectory(prefix='nv-native-multi-gemm-V-')as tmp:
  root=Path(tmp)
  for c in cs:
   d=root/c['label'];d.mkdir();src=d/'source.rscript';src.write_bytes(c['source'].encode());out=d/'output.nvdense'
   want_file=None
   if c.get('recipe')=='large':
    a,b,y=ref.large_arrays(c);inputs=[dict(name='A',path='a',**ref.store(a)),dict(name='B',path='b',**ref.store(b))];want_file=ref.carrier(y)
   else:
    inputs=c['inputs']
    if c.get('file'):want_file=ref.carrier(decode(c['file']))
   flags=['calc',str(src)];unique_paths={}
   for item in inputs:
    p=d/(item['path']+'.nvdense');raw=ref.carrier(decode(item))
    if p in unique_paths:check(unique_paths[p]==hashlib.sha256(raw).hexdigest(),'same path fixture')
    else:p.write_bytes(raw);unique_paths[p]=sha(p)
    flags+=['--native-input',item['name']+'='+str(p)]
   if c.get('duplicate'):flags+=['--native-input',inputs[0]['name']+'='+str(d/(inputs[0]['path']+'.nvdense'))]
   if c['result']is not None:flags+=['--result',c['result']]
   if c['stream']:flags+=['--output',str(out),'--disk-bytes',str(c['caps'][3])]
   for k,v in zip(('resident','work','payload'),c['caps']):flags+=['--'+k+('-credits'if k=='work'else'-bytes'),str(v)]
   before=set(d.iterdir());r=subprocess.run([str(exe),*flags],capture_output=True,timeout=90)
   try:
    good='error'not in c
    check(r.returncode==(0 if good else 2),('exit',r.returncode,r.stdout[:500],r.stderr[:500]));check(not r.stderr,'stderr')
    check(r.stdout.endswith(b'\n')and len(r.stdout.splitlines())==1,'single JSON response')
    got=json.loads(r.stdout,object_pairs_hook=unique,parse_constant=invalid)
    check(got['schema']==3 and got['scope']=='typed-calc-v1','schema')
    check(all(sha(p)==v for p,v in unique_paths.items()),'input immutable')
    check(src.read_bytes()==c['source'].encode(),'source immutable')
    if good:
     check(got['status']=='computed'and got['plan']=='native-dense-v1'and got['profile']=='ordinary-f64-v1'and got['layout']=='column-major','success header')
     expected = {name: dict(value) for name, value in c['expected'].items()}
     if not c['stream']:
      for value in expected.values():value['encoding']='ieee754-binary64-hex-word'
     check(got['variables']==expected,('raw variables',got['variables'],expected))
     receipt=got['receipt'];check(receipt['metadata_bytes']>=8192,'metadata separately accounted')
     for k,v in c['receipt'].items():check(type(receipt[k])is type(v)and receipt[k]==v,('receipt',k,receipt[k],v))
     check(len(r.stdout)<=c['receipt']['response_bound_bytes']+1,'response bound')
     if c['stream']:check(out.read_bytes()==want_file,'all output bytes exact');check(set(d.iterdir())==before|{out},'no temp output')
     else:check(set(d.iterdir())==before,'no file or fallback')
    else:
     check(got['status']=='error','structured refusal');check('variables'not in got and 'receipt'not in got,'no partial')
     for k,v in c['error'].items():check(got.get(k)==v,('diagnostic',k,got,v))
     check(set(d.iterdir())==before,'no partial/temp output')
    print(json.dumps(dict(label=c['label'],pass_=True,response_sha256=hashlib.sha256(r.stdout).hexdigest(),response=got),sort_keys=True,separators=(',',':')),flush=True)
   except Exception as e:
    fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),exit=r.returncode,stdout=r.stdout[:2000].decode('utf-8','replace'),stderr=r.stderr[:1000].decode('utf-8','replace')),sort_keys=True),flush=True)
 print(json.dumps(dict(total=len(cs),passed=len(cs)-fails,failed=fails),sort_keys=True),flush=True)
 return bool(fails)
if __name__=='__main__':sys.exit(main())
