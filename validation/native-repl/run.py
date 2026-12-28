#!/usr/bin/env python3
"""Independent black-box persistent REPL state/rollback/framing."""
from pathlib import Path
import hashlib,json,subprocess,sys
P=Path(__file__).resolve().parent
def check(x,msg):assert x,msg
def obj(xs):
 d={}
 for k,v in xs:check(k not in d,('duplicate key',k));d[k]=v
 return d
def invalid(x):raise AssertionError(('invalid JSON',x))
def verify(got,w):
 check(got['schema']==3 and got['scope']=='typed-calc-v1','schema')
 if 'error'in w:
  check(got['status']=='error' and 'variables'not in got and 'receipt'not in got,'no partial result')
  for k,v in w['error'].items():check(type(got.get(k))is type(v)and got[k]==v,('diag',k,got,v))
 else:
  for k,v in [('status','computed'),('profile','ordinary-f64-v1'),('plan','dense-repl-v1'),('layout','column-major'),('source_sha256',w['source_sha256'])]:check(got.get(k)==v,('header',k,got,v))
  check(got['variables']==w['expected'],('variables',got['variables'],w['expected']))
  rr=got['receipt'];check(rr['response_bound_bytes']==w['response_bound'],('response bound',rr,w['response_bound']))
  if w['control']:
   for k in ('cow_detaches','csr_adapter_builds','estimated_payload','estimated_work','gemm_calls','kernels_started','view_ops'):check(rr[k]==0,('control receipt',k,rr))
def main():
 exe=Path(sys.argv[1]).resolve();cs=json.loads((P/'reference.json').read_text());fails=0;records=0
 for c in cs:
  p=subprocess.run([str(exe),'repl',*c['args']],input=bytes.fromhex(c['input']),capture_output=True,timeout=45)
  try:
   check(p.returncode==c['exit'],('exit',p.returncode,c['exit']));check(not p.stderr,('stderr',p.stderr[:500]))
   lines=p.stdout.splitlines();check(len(lines)==len(c['records']),('record count',len(lines),len(c['records']),p.stdout[:500]))
   check(not p.stdout or p.stdout.endswith(b'\n'),'line framing')
   out=[]
   for i,(line,w) in enumerate(zip(lines,c['records'])):
    g=json.loads(line,object_pairs_hook=obj,parse_constant=invalid)
    try:verify(g,w)
    except Exception as e:raise AssertionError(('record',i,str(e)))from e
    if 'expected'in w:check(len(line)+1<=w['response_bound']+1,'physical response bound')
    out.append(g);records+=1
   print(json.dumps(dict(label=c['label'],pass_=True,stdout_sha256=hashlib.sha256(p.stdout).hexdigest(),responses=out),sort_keys=True,separators=(',',':')),flush=True)
  except Exception as e:
   fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),exit=p.returncode,stdout=p.stdout.decode('utf-8','replace')[:5000],stderr=p.stderr.decode('utf-8','replace')[:1000]),sort_keys=True),flush=True)
 print(json.dumps(dict(total=len(cs),passed=len(cs)-fails,failed=fails,records=records),sort_keys=True),flush=True)
 return bool(fails)
if __name__=='__main__':sys.exit(main())
