#!/usr/bin/env python3
"""Explicitly unsupported native complex persistent startup and :load, no ingress."""
import json,pathlib,subprocess,sys
from n7e0_reference import arr,pair,words,sha,MS,NZ,obj

def main():
 exe=pathlib.Path(sys.argv[1]).resolve();root=pathlib.Path(sys.argv[2]).resolve();root.mkdir(parents=True,exist_ok=False)
 # Valid header and exact length, last imaginary word NaN. Scope must beat any payload/nonfinite check.
 z=pair(arr((2,1),(MS,NZ)),arr((2,1),(NZ,MS)));raw=z.full('nvcompl1')[:-8]+words((0x7ff8000000000042,));path=root/'complex.nv';path.write_bytes(raw)
 args=[str(exe),'repl','--native-session','--resident-bytes','32','--work-credits','12','--payload-bytes','32','--disk-bytes','0','--owner-slots','2','--metadata-bytes','1048576']
 def run(label,cmd,stdin,exitcode):
  a=subprocess.run(cmd,input=stdin,capture_output=True,timeout=30);(root/(label+'.stdout')).write_bytes(a.stdout);(root/(label+'.stderr')).write_bytes(a.stderr)
  assert a.returncode==exitcode and not a.stderr,(label,a.returncode,a.stdout,a.stderr)
  assert path.read_bytes()==raw
  return [json.loads(x,object_pairs_hook=obj)for x in a.stdout.splitlines()]
 def scope(d):assert d['status']=='error'and d['code']=='R_NATIVE_COMPLEX_SCOPE'and d['stage']=='compile'and d['kernels_started']==0 and 'variables'not in d and 'receipt'not in d,d
 a=run('startup',[*args,'--native-input','C='+str(path)],b':budget\n:quit\n',2);assert len(a)==1;a=a[0];scope(a)
 b=run('load',args,(':load C '+str(path)+'\n:budget\n:quit\n').encode(),0);assert len(b)==2,b;scope(b[0]);q=b[1]['budget'];assert all(q[k]==0 for k in ('accepted_allocations','committed_bytes','pending_bytes','live_owners','live_reservations','live_pin_slots','work_spent','payload_spent')),q
 assert q['health']=='ready',q
 print(json.dumps({'passed':2,'source_sha256':sha(raw),'startup':a,'load':b[0],'budget':q},sort_keys=True))
if __name__=='__main__':main()
