#!/usr/bin/env python3
"""Opt-in supervised 10M-element native stream roundtrip; Linux only."""
from pathlib import Path
from fractions import Fraction
import hashlib,json,math,os,resource,shutil,struct,subprocess,sys,tempfile,time
N=10_000_000
B=24+8*N
CAPS=[160_000_000,100_000_003,160_000_024,80_000_024]
AS=512<<20
FS=128<<20
PATTERN=(1.25,-2.5,0.,-0.,float.fromhex('0x0.0000000000001p-1022'),3.5,-4.75,2.**500,-2.**-500)
def rounded(x,scale):return x*scale if x==0. else float(Fraction(x)*Fraction(scale))
def chunks(scale):
 yield b'NVDENSE1'+struct.pack('<QQ',N,1)
 vals=tuple(rounded(x,scale)for x in PATTERN)
 raw=struct.pack('<'+'d'*len(vals),*vals);q,r=divmod(N,len(vals));batch=4096
 while q:
  k=min(batch,q);yield raw*k;q-=k
 yield raw[:8*r]
def expected(scale):
 h=hashlib.sha256()
 for c in chunks(scale):h.update(c)
 return h.hexdigest()
def verify(path,scale):
 h=hashlib.sha256()
 with path.open('rb')as f:
  for c in chunks(scale):
   got=f.read(len(c));assert got==c,('raw mismatch',path.name);h.update(got)
  assert not f.read(1)
 assert path.stat().st_size==B
 return h.hexdigest()
def mem():
 return next(int(x.split()[1])for x in Path('/proc/meminfo').read_text().splitlines()if x.startswith('MemAvailable:'))
def child(args):
 def limit():
  resource.setrlimit(resource.RLIMIT_AS,(AS,AS));resource.setrlimit(resource.RLIMIT_FSIZE,(FS,FS))
 t=time.monotonic();r=subprocess.run(args,capture_output=True,timeout=180,preexec_fn=limit)
 print(json.dumps(dict(exit=r.returncode,stdout=r.stdout.decode(),stderr=r.stderr.decode(),wall_s=time.monotonic()-t,maxrss_kib=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)))
def main():
 if sys.argv[1]=='--child':return child(sys.argv[2:])
 exe=Path(sys.argv[1]).resolve();root=Path(sys.argv[2]).resolve();assert root.is_dir()
 assert shutil.disk_usage(root).free>=1<<30,'disk below 1GiB'
 assert mem()*1024>=2*AS,'insufficient physical headroom'
 with tempfile.TemporaryDirectory(prefix='nv-stream-10m-',dir=root) as tmp:
  d=Path(tmp);inp=d/'original.nvdense'
  with inp.open('wb')as f:
   for c in chunks(1):f.write(c)
  orig_hash=verify(inp,1);assert orig_hash==expected(1)
  for j,(alpha,total)in enumerate([(2,2),(.5,1)]):
   assert mem()*1024>=2*AS,'insufficient physical headroom'
   assert shutil.disk_usage(d).free>=512<<20,'disk headroom below 512MiB'
   ma=mem();src=d/f'source{j}.rscript';src.write_text(f'Y=scale_f64(A,{alpha});\n',encoding='ascii')
   out=d/f'output{j}.nvdense';before=set(d.iterdir())
   args=[str(exe),'calc',str(src),'--native-input',str(inp),'--result','Y','--output',str(out),'--resident-bytes',str(CAPS[0]),'--work-credits',str(CAPS[1]),'--payload-bytes',str(CAPS[2]),'--disk-bytes',str(CAPS[3])]
   p=subprocess.run([sys.executable,str(Path(__file__).resolve()),'--child',*args],capture_output=True,check=True,timeout=200)
   actual=json.loads(p.stdout);assert actual['exit']==0 and not actual['stderr'],actual
   stdout=actual['stdout'];assert len(stdout.encode())<=2049 and stdout.endswith('\n') and len(stdout.splitlines())==1
   result=json.loads(stdout);assert result['schema']==3 and result['scope']=='typed-calc-v1' and result['status']=='computed' and result['profile']=='ordinary-f64-v1' and result['layout']=='column-major' and result['plan']=='native-dense-v1'
   hash_=verify(out,total);assert hash_==expected(total)
   assert result['variables']=={'Y':dict(kind='dense',dtype='f64',shape=[N,1],encoding='nvdense1-le-f64',bytes=B,sha256=hash_)}
   want=dict(kernels_started=1,scale_calls=1,accepted_allocations=2,resident_peak_bytes=CAPS[0],work_spent=CAPS[1],payload_spent=CAPS[2],response_bound_bytes=2048,output_bytes=B,disk_reserved_bytes=B,temporary_cleanup_pending=False)
   for k,v in want.items():assert result['receipt'][k]==v,(k,result['receipt'][k],v)
   assert result['receipt']['metadata_bytes']>=8192
   assert verify(inp,1 if j==0 else 2)==expected(1 if j==0 else 2)
   assert set(d.iterdir())==before|{out},'leftover temp/other file'
   print(json.dumps(dict(run=j,shape=[N,1],alpha=alpha,output_hash=hash_,response_bytes=len(stdout.encode()),mem_available_kib=ma,child_as=AS,child_fsize=FS,cgroup_visibility='not-established',wall_s=actual['wall_s'],maxrss_kib=actual['maxrss_kib'],receipt=result['receipt']),sort_keys=True),flush=True)
   inp=out
  assert hash_==orig_hash,'roundtrip digest'
 print(json.dumps(dict(roundtrip='PASS',n=N,original_sha256=orig_hash,intermediate_sha256=expected(2),final_sha256=hash_,all_words_exact=True)),flush=True)
if __name__=='__main__':main()
