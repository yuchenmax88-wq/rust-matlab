#!/usr/bin/env python3
"""Optional external comparator; independent SciPy, not product dependency or timing test."""
import argparse,hashlib,json,math,pathlib,struct,subprocess,sys
import numpy as np
import scipy
from scipy import fft as sf
EPS=2.0**-52
ROOT_CONTRACT='6442487158722fb5501bfccff9ad7aafe0e8cf033df3f8869e1eeedab66cd991'
WIRE_CONTRACT='0b7b6428a3136e4e2b56dfc298be5e4cfd56c527ca2a549e06034f5ba3489340'

def sha(b):return hashlib.sha256(b).hexdigest()
def exact_json_pairs(xs):
 out={}
 for k,v in xs:assert k not in out,k;out[k]=v
 return out

def header(shape,complex_):return(b'NVCOMPL1'if complex_ else b'NVARRAY1')+bytes([len(shape)])+bytes(7)+struct.pack('<'+'Q'*len(shape),*shape)
def carrier(x,shape,complex_):return header(shape,complex_)+np.asarray(x.real,dtype='<f8').tobytes()+(np.asarray(x.imag,dtype='<f8').tobytes()if complex_ else b'')
def quote(n,c,inv):
 L=n.bit_length()-1;B=n*L//2;T=n-1;Q=n if inv and n>1 else 0
 return (5 if c else 4)*n+4*T+22*B+8*Q+2*n

def datasets():
 # Uniform binary64 mantissas and independently sampled signs/exponents instead of platform-dependent normal RNG transforms.
 recipes=[('complex_uniform_8192',8192,True,0,0,0x3B74E9A5,(8192,)),('real_dynamic_65536',65536,False,-20,20,0xBA82CE31,(1,65536)),('complex_dynamic_65536',65536,True,-20,20,0x6A537D11,(65536,1)),('complex_wide_dynamic_8192',8192,True,-300,300,0x19C5F047,(8192,1))]
 for label,n,c,elo,ehi,seed,shape in recipes:
  rng=np.random.Generator(np.random.PCG64(seed))
  def plane():
   # mantissa exactly integer * 2^-52 in [0.5,1), arbitrary exponent, independent random sign.
   m=rng.integers(1<<51,1<<52,size=n,dtype=np.int64).astype(np.float64)*2.0**-52
   e=rng.integers(elo,ehi+1,size=n,dtype=np.int32) if elo!=ehi else np.full(n,elo,dtype=np.int32)
   sign=rng.integers(0,2,size=n,dtype=np.int32);return np.ldexp(m,e)*np.where(sign==0,1.,-1.)
  re=plane();im=plane()if c else np.zeros(n,dtype=np.float64);x=re+1j*im if c else re
  assert x.shape==(n,)and np.all(np.isfinite(x))and np.all(x!=0)
  yield dict(label=label,n=n,complex_=c,seed=seed,shape=shape,emin=elo,emax=ehi,x=x)

def evaluate(got,expected,original,mode):
 n=len(got);L=max(1,math.log2(n));xmax=float(np.max(np.abs(original)));err=np.abs(got-expected);assert np.all(np.isfinite(got))and np.all(np.isfinite(err))
 if mode=='roundtrip':tol=np.full(n,256*EPS*L*max(1.,xmax));limit=256*EPS*L
 else:
  tol=128*EPS*L*np.maximum(1.,np.abs(expected))+128*EPS*L*math.sqrt(n)*xmax/(n if mode=='inverse'else 1);limit=128*EPS*L
 ratio=err/tol;assert np.all(ratio<=1),('component bound max',float(np.max(ratio)),int(np.argmax(ratio)))
 relative=float(np.linalg.norm(err))/max(float(np.linalg.norm(expected)),1.);assert relative<=limit,('relative L2',relative,limit)
 e0=float(np.vdot(original,original).real);e1=float(np.vdot(got,got).real);target=e0 if mode=='roundtrip'else e0/n if mode=='inverse'else e0*n
 parseval=abs(e1-target)/max(1.,target);assert parseval<=256*EPS*L,('Parseval',parseval)
 return dict(max_abs=float(np.max(err)),max_bound_fraction=float(np.max(ratio)),max_error_index=int(np.argmax(err)),relative_l2=relative,l2_limit=limit,parseval_relative=parseval,parseval_limit=256*EPS*L,all_frequency_components=len(err)*2)

def main():
 ap=argparse.ArgumentParser();ap.add_argument('exe',type=pathlib.Path,nargs='?');ap.add_argument('actual',type=pathlib.Path,nargs='?');ap.add_argument('--recipe-only',action='store_true');a=ap.parse_args()
 version=dict(python=sys.version,numpy=np.__version__,scipy=scipy.__version__,reference='scipy.fft (workers=1,norm=backward); no product dependency',root_contract_sha256=ROOT_CONTRACT,wire_contract_sha256=WIRE_CONTRACT)
 recipes=[];rows=[];frozen=None
 if not a.recipe_only:frozen={x['label']:x for x in json.loads((pathlib.Path(__file__).resolve().parent/'recipes.json').read_text())['recipes']}
 if not a.recipe_only:
  assert a.exe and a.actual;exe=a.exe.resolve();root=a.actual.resolve();root.mkdir(parents=True,exist_ok=True)
 for r in datasets():
  q=r.copy();x=q.pop('x');n=r['n'];c=r['complex_'];shape=r['shape'];inp=carrier(x,shape,c);q['input_sha256']=sha(inp);q['input_bytes']=len(inp);recipes.append(q)
  if a.recipe_only:continue
  assert json.loads(json.dumps(q))==frozen[q['label']],('input recipe hash mismatch',q,frozen[q['label']])
  for mode in ('forward','inverse','roundtrip'):
   label=r['label']+'_'+mode;d=root/label;d.mkdir();src=d/'source.rscript';f=d/'input.nv';out=d/'output.nv';f.write_bytes(inp)
   text='Z=fft(A);'if mode=='forward'else'Z=ifft(A);'if mode=='inverse'else'F=fft(A);Z=ifft(F);';src.write_text(text)
   # Same externally sampled immutable input, full native carrier output. All fees exact from frozen contract.
   nv=2 if mode=='roundtrip'else 1;s=n*(2 if c else 1);hout=16+8*len(shape);disk=hout+16*n;work=3*s+quote(n,c,mode=='inverse')+(quote(n,True,True)if nv==2 else 0)+6*n+hout//8;payload=8*s+disk;peak=8*(s+2*n*nv)
   cmd=[str(exe),'calc',str(src),'--native-input','A='+str(f),'--result','Z','--output',str(out),'--native-output-format','nvcompl1','--resident-bytes',str(peak),'--work-credits',str(work),'--payload-bytes',str(payload),'--disk-bytes',str(disk)]
   proc=subprocess.run(cmd,capture_output=True,timeout=180);(d/'stdout.json').write_bytes(proc.stdout);(d/'stderr.txt').write_bytes(proc.stderr)
   assert proc.returncode==0 and not proc.stderr,(label,proc.returncode,proc.stdout[:1000],proc.stderr[:1000]);assert proc.stdout.endswith(b'\n')and len(proc.stdout.splitlines())==1
   g=json.loads(proc.stdout,object_pairs_hook=exact_json_pairs);assert (g['schema'],g['status'],g['plan'],g['profile'],g['layout'])==(3,'computed','native-complex-fft-radix2-v1','ordinary-f64-v1','column-major');b=out.read_bytes();assert f.read_bytes()==inp and src.read_text()==text
   h=header(shape,True);assert b.startswith(h)and len(b)==disk;arr=np.frombuffer(b,dtype='<f8',offset=len(h));got=arr[:n]+1j*arr[n:];assert got.shape==(n,)
   assert g['variables']=={'Z':dict(kind='dense',dtype='complex128',shape=list(shape),encoding='nvcompl1-le-complex128-planar',bytes=disk,sha256=sha(b))}
   rec=g['receipt'];assert (rec['fft_calls'],rec['ifft_calls'],rec['input_owners'],rec['accepted_allocations'],rec['kernels_started'],rec['work_spent'],rec['payload_spent'],rec['resident_peak_bytes'])==((0 if mode=='inverse'else 1),(0 if mode=='forward'else 1),2 if c else 1,(2 if c else 1)+2*nv,nv,work,payload,peak)
   assert len(rec['fft_operations'])==nv and rec['output_bytes']==rec['disk_reserved_bytes']==disk and not rec['temporary_cleanup_pending'];assert {p.name for p in d.iterdir()}=={'input.nv','output.nv','source.rscript','stderr.txt','stdout.json'}
   expected=sf.fft(x,norm='backward',workers=1)if mode=='forward'else sf.ifft(x,norm='backward',workers=1)if mode=='inverse'else np.asarray(x,dtype=np.complex128)
   # Roundtrip additionally compare SciPy's own actual forward+inverse result against original; no timing comparison.
   scipy_self=None
   if mode=='roundtrip':scipy_self=float(np.linalg.norm(sf.ifft(sf.fft(x,norm='backward',workers=1),norm='backward',workers=1)-x))/max(1.,float(np.linalg.norm(x)))
   metrics=evaluate(got,expected,x,mode);result=dict(label=label,mode=mode,n=n,input_sha256=sha(inp),output_sha256=sha(b),external_reference_sha256=sha(carrier(expected,shape,True)),metrics=metrics,scipy_roundtrip_relative_l2=scipy_self);rows.append(result);print(json.dumps(result,sort_keys=True),flush=True)
 if a.recipe_only:print(json.dumps(dict(version=version,recipes=recipes),sort_keys=True,indent=2));return 0
 assert len(rows)==12
 report=dict(version=version,recipes=recipes,passed=len(rows),total=12,rows=rows);(root/'external-score.json').write_text(json.dumps(report,indent=2));return 0
if __name__=='__main__':sys.exit(main())
