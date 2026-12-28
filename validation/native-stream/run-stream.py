#!/usr/bin/env python3
"""Independent native streaming file black-box checker. Fresh temporary paths only."""
import hashlib,importlib.util,json,subprocess,sys,tempfile
from pathlib import Path
P=Path(__file__).resolve().parent
sp=importlib.util.spec_from_file_location('oracle',P/'reference.py');ref=importlib.util.module_from_spec(sp);sp.loader.exec_module(ref)
def obj(xs):
 d={}
 for k,v in xs:assert k not in d;d[k]=v
 return d
def fail(x):raise AssertionError(('invalid JSON',x))
def sha(path):
 h=hashlib.sha256()
 with open(path,'rb')as f:
  while b:=f.read(65536):h.update(b)
 return h.hexdigest()
def entries(root):return sorted(str(p.relative_to(root))for p in root.rglob('*'))
def check(x,msg):assert x,msg
def command(exe,c,src,inp,out):
 r,w,p,d=c['caps'];flags=['calc',str(src),'--native-input',str(inp),'--result',c['selected'],'--output',str(out),'--resident-bytes',str(r),'--work-credits',str(w),'--payload-bytes',str(p),'--disk-bytes',str(d)]
 mode=c.get('flags')
 if mode=='missing_disk':flags=flags[:-2]
 elif mode=='missing_output':del flags[6:8]
 elif mode=='missing_result':del flags[4:6]
 elif mode=='duplicate_output':flags+=['--output',str(out)]
 elif mode=='sparse':flags+=['--input',str(inp)]
 return [str(exe),*flags]
def parse(r,code):
 check(r.returncode==code,('exit',r.returncode,r.stdout[:500],r.stderr[:500]))
 check(not r.stderr,('stderr',r.stderr[:500]))
 check(0<len(r.stdout)<=2049 and r.stdout.endswith(b'\n') and len(r.stdout.splitlines())==1,'bounded one JSON')
 d=json.loads(r.stdout,object_pairs_hook=obj,parse_constant=fail)
 check(d.get('schema')==3 and d.get('scope')=='typed-calc-v1','schema/scope')
 return d
def verify_ok(c,r,out):
 d=parse(r,0);n=c['rows']*c['cols'];B=24+8*n;k=c['k']
 for key,x in [('status','computed'),('profile','ordinary-f64-v1'),('plan','native-dense-v1'),('layout','column-major')]:check(d.get(key)==x,('header',key,d))
 v=dict(kind='dense',dtype='f64',shape=[c['rows'],c['cols']],encoding='nvdense1-le-f64',bytes=B,sha256=c['expected_file_sha'])
 check(d.get('variables')=={c['selected']:v},('selected file descriptor',d))
 check(out.is_file()and out.stat().st_size==B and sha(out)==c['expected_file_sha'],'file size/hash actual')
 with out.open('rb')as f:
  for expected in ref.chunks(c,c['alphas'] if c.get('input_from')is None else [2,.5]):
   check(f.read(len(expected))==expected,'raw streaming mismatch')
  check(not f.read(1),'trailing byte')
 want=dict(kernels_started=k,scale_calls=k,gemm_calls=0,input_owners=1,view_calls=0,materialize_calls=0,accepted_allocations=k+1,resident_peak_bytes=8*n*(1+k),work_spent=3*n+4*n*k+3*n+3,payload_spent=16*n+24,response_bound_bytes=2048,output_bytes=B,disk_reserved_bytes=B,temporary_cleanup_pending=False)
 rr=d.get('receipt');check(type(rr)is dict,'receipt')
 for key,x in want.items():check(type(rr.get(key))is type(x)and rr[key]==x,('receipt',key,rr.get(key),x))
 check(type(rr.get('metadata_bytes'))is int and rr['metadata_bytes']>=8192,'separate metadata')
 return d
def verify_err(c,r):
 d=parse(r,2)
 for k,v in [('status','error'),('code',c['error']),('stage',c['stage']),('kernels_started',c['kernels_expected'])]:check(type(d.get(k))is type(v)and d[k]==v,('error',k,d,v))
 check('variables'not in d and 'receipt'not in d,'no partial response')
 if c['stage']in ('admission','output','cli'):check(d.get('start')==0 and d.get('end')==0,'root span')
 if 'element_index'in c:
  check(d.get('element_index')==c['element_index']and d.get('raw_bits')==c['raw_bits'],'element fault')
 return d
def main():
 exe=Path(sys.argv[1]).resolve();cases=json.load(open(P/'reference.json'));fails=0;retained={}
 with tempfile.TemporaryDirectory(prefix='nv-stream-V-')as tmp:
  root=Path(tmp)
  for c in cases:
   base=root/c['label'];base.mkdir();src=base/'source.rscript';src.write_bytes(c['source'].encode())
   inp=base/'input.nvdense'
   if 'input_from'in c:
    # Genuine previous result, not regenerated or copied: read directly.
    if c['input_from']not in retained:
     fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error='prior actual file not produced')));continue
    inp=retained[c['input_from']]
   else:
    with inp.open('wb')as f:
     for b in ref.chunks(c):f.write(b)
   check(sha(inp)==c['input_sha'],'input fixture digest')
   output=base/'out.nvdense';mode=c.get('path_mode')
   if mode=='existing':output.write_bytes(b'preserve sentinel')
   if mode=='directory':output.mkdir()
   if mode=='input':output=inp
   if mode=='missing_parent':output=base/'no-parent'/'out.nvdense'
   if mode=='file_parent':q=base/'file-parent';q.write_bytes(b'parent sentinel');output=q/'out.nvdense'
   before=entries(base);old=sha(output)if output.is_file()else None
   r=subprocess.run(command(exe,c,src,inp,output),capture_output=True,timeout=90)
   try:
    check(src.read_bytes()==c['source'].encode()and sha(inp)==c['input_sha'],'immutable source/carrier')
    if 'error'in c:
     d=verify_err(c,r);check(entries(base)==before,'temporary/final path left after refusal')
     if old is not None:check(sha(output)==old,'pre-existing output overwritten')
    else:
     d=verify_ok(c,r,output);check(entries(base)==sorted(before+['out.nvdense']),'unexpected temporary path');retained[c['label']]=output
    print(json.dumps(dict(label=c['label'],pass_=True,stdout_sha256=hashlib.sha256(r.stdout).hexdigest(),response=d),sort_keys=True,separators=(',',':')),flush=True)
   except Exception as e:
    fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),stdout=r.stdout[:2000].decode('utf-8','replace'),stderr=r.stderr[:1000].decode('utf-8','replace')),sort_keys=True,separators=(',',':')),flush=True)
  # Concurrent genuine publication race: same fresh destination, at most one winner.
  c=cases[0];base=root/'race';base.mkdir();src=base/'source.rscript';src.write_bytes(c['source'].encode());inp=base/'input.nvdense';out=base/'out.nvdense'
  with inp.open('wb')as f:
   for b in ref.chunks(c):f.write(b)
  procs=[subprocess.Popen(command(exe,c,src,inp,out),stdout=subprocess.PIPE,stderr=subprocess.PIPE)for _ in range(2)]
  results=[]
  for p in procs:
   stdout,stderr=p.communicate(timeout=90)
   results.append(subprocess.CompletedProcess([],p.returncode,stdout,stderr))
  try:
   check(sorted(r.returncode for r in results)==[0,2],'one race winner')
   ok=next(r for r in results if r.returncode==0);bad=next(r for r in results if r.returncode==2);verify_ok(c,ok,out)
   d=parse(bad,2);check(d.get('code')=='R_NATIVE_OUTPUT_EXISTS'and d.get('stage')=='output'and d.get('kernels_started')in (0,c['k']),'race loser outcome')
   check(entries(base)==['input.nvdense','out.nvdense','source.rscript'],'race temporary cleanup')
   print(json.dumps(dict(label='no_replace_race',pass_=True,loser=d,output_sha256=sha(out)),sort_keys=True,separators=(',',':')),flush=True)
  except Exception as e:
   fails+=1;print(json.dumps(dict(label='no_replace_race',pass_=False,error=str(e)),sort_keys=True),flush=True)
 print(json.dumps(dict(total=len(cases)+1,passed=len(cases)+1-fails,failed=fails),sort_keys=True),flush=True)
 return bool(fails)
if __name__=='__main__':sys.exit(main())
