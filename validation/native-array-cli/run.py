#!/usr/bin/env python3
"""Independent black-box native N-D layout proof, materialization and carrier semantics."""
from pathlib import Path
import hashlib,importlib.util,json,subprocess,sys,tempfile
P=Path(__file__).resolve().parent
sp=importlib.util.spec_from_file_location('ref',P/'reference.py');ref=importlib.util.module_from_spec(sp);sp.loader.exec_module(ref)
def check(x,msg):assert x,msg
def obj(xs):
 d={}
 for k,v in xs:check(k not in d,('duplicate key',k));d[k]=v
 return d
def invalid(x):raise AssertionError(('invalid JSON',x))
def sha(raw):return hashlib.sha256(raw).hexdigest()
def main():
 exe=Path(sys.argv[1]).resolve();cs=json.loads((P/'reference.json').read_text());fails=0
 with tempfile.TemporaryDirectory(prefix='nv-array-cli-V-')as tmp:
  for c in cs:
   d=Path(tmp)/c['label'];d.mkdir();src=d/'source.rscript';src.write_bytes(c['source'].encode());out=d/'output.nv';flags=['calc',str(src)]
   output=None
   if c.get('recipe')=='large':
    a,y=ref.large_arrays(c['n']);inputs=[dict(name='A',path='a',fmt='nvarray1',array=a)];output=ref.carrier(y,c['fmt'])
   else:
    inputs=c['inputs']
    if 'output'in c:output=ref.carrier(c['output'],c['fmt'])
   immutable={}
   for a in inputs:
    p=d/(a['path']+'.nv');raw=bytes.fromhex(a['raw_override'])if 'raw_override'in a else ref.carrier(a['array'],a['fmt'])
    if p in immutable:check(immutable[p]==sha(raw),'same path fixture')
    else:p.write_bytes(raw);immutable[p]=sha(raw)
    flags+=['--native-input',a['name']+'='+str(p)]
   if c['result']is not None:flags+=['--result',c['result']]
   if c['fmt']:
    flags+=['--output',str(out),'--disk-bytes',str(c['caps'][3])]
    if not c.get('omit_format'):flags+=['--native-output-format',c['fmt']]
   if c.get('selector_only'):flags+=['--native-output-format','nvarray1']
   for k,v in zip(('resident','work','payload'),c['caps']):flags+=['--'+k+('-credits'if k=='work'else'-bytes'),str(v)]
   before=set(d.iterdir());r=subprocess.run([str(exe),*flags],capture_output=True,timeout=90)
   try:
    good='error'not in c;check(r.returncode==(0 if good else 2),('exit',r.returncode,r.stdout[:500],r.stderr[:500]));check(not r.stderr,'stderr');check(r.stdout.endswith(b'\n')and len(r.stdout.splitlines())==1,'single JSON record')
    got=json.loads(r.stdout,object_pairs_hook=obj,parse_constant=invalid);check(got['schema']==3 and got['scope']=='typed-calc-v1','schema')
    check(all(sha(p.read_bytes())==v for p,v in immutable.items()),'immutable source file')
    check(src.read_bytes()==c['source'].encode(),'immutable script')
    if good:
     for k,v in [('status','computed'),('plan','native-array-v1'),('profile','ordinary-f64-v1'),('layout','column-major')]:check(got.get(k)==v,('header',k,got,v))
     check(got['variables']==c['expected'],('variables',got['variables'],c['expected']))
     rr=got['receipt'];check(rr['metadata_bytes']>=8192,'metadata separately accounted')
     for k,v in c['receipt'].items():check(type(rr[k])is type(v)and rr[k]==v,('receipt',k,rr[k],v))
     check(len(r.stdout)<=c['receipt']['response_bound_bytes']+1,'response bound')
     if c['fmt']:check(out.read_bytes()==output,'raw file output mismatch');check(set(d.iterdir())==before|{out},'temporary output residue')
     else:check(set(d.iterdir())==before,'unexpected file/fallback')
    else:
     check(got['status']=='error'and 'variables'not in got and 'receipt'not in got,'structured atomic refusal')
     for k,v in c['error'].items():check(got.get(k)==v,('diagnostic',k,got,v))
     check(set(d.iterdir())==before,'partial output or temporary residue')
    print(json.dumps(dict(label=c['label'],pass_=True,response_sha256=sha(r.stdout),response=got),sort_keys=True,separators=(',',':')),flush=True)
   except Exception as e:
    fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),exit=r.returncode,stdout=r.stdout[:2000].decode('utf-8','replace'),stderr=r.stderr[:1000].decode('utf-8','replace')),sort_keys=True),flush=True)
 print(json.dumps(dict(total=len(cs),passed=len(cs)-fails,failed=fails),sort_keys=True),flush=True)
 return bool(fails)
if __name__=='__main__':sys.exit(main())
