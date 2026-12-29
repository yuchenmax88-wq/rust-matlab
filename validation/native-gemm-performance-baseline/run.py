#!/usr/bin/env python3
"""One-host one-thread exact-grid GEMM comparison. Run only with CPU clearance."""
import os
# BLAS thread setting before NumPy import. Pin only this child/descendants.
for key in ('OPENBLAS_NUM_THREADS','OPENBLAS_DEFAULT_NUM_THREADS','OMP_NUM_THREADS','MKL_NUM_THREADS','BLIS_NUM_THREADS'):os.environ[key]='1'
import argparse,hashlib,json,math,pathlib,statistics,subprocess,time,platform
import numpy as np
from threadpoolctl import threadpool_info
P=pathlib.Path(__file__).resolve().parent
A=argparse.ArgumentParser();A.add_argument('--repeats',type=int,default=7);A.add_argument('--binary',default=str(P/'bench-s'));A.add_argument('--portable-o3-binary',default=None);args=A.parse_args()
# Use one allowed CPU; if sandbox blocks affinity fail visibly rather than invent fairness.
cpus=os.sched_getaffinity(0);cpu=min(cpus);os.sched_setaffinity(0,{cpu});assert os.sched_getaffinity(0)=={cpu};assert all(p['num_threads']==1 for p in threadpool_info() if p.get('user_api')=='blas')
print(json.dumps({'host':platform.machine(),'cpu':cpu,'numpy':np.__version__,'blas':threadpool_info(),'core_sha':hashlib.sha256((P/'core.rs').read_bytes()).hexdigest(),'profile':'official release s/fat-LTO, one-CPU pinned; exact dyadic grid'},sort_keys=True),flush=True)
shapes=[(257,193,129),(512,512,512),(513,257,385),(1024,1024,1024),(100003,3,2)]
for m,k,n in shapes:
 a=(((np.arange(m*k,dtype=np.int64)*17+13)%63)-31).astype(np.float64).reshape((m,k),order='F')/16
 b=(((np.arange(k*n,dtype=np.int64)*29+7)%59)-29).astype(np.float64).reshape((k,n),order='F')/32
 c=np.empty((m,n),dtype=np.float64,order='F'); assert a.flags.f_contiguous and b.flags.f_contiguous and c.flags.f_contiguous
 def np_run(r):
  ts=[]
  for i in range(r+2):
   t=time.perf_counter_ns();np.matmul(a,b,out=c);dt=(time.perf_counter_ns()-t)/1e9
   if i>=2:ts.append(dt)
  return ts
 def rust_run(binary,mode,r):
  path=P/'check.raw';j=json.loads(subprocess.check_output([binary,str(m),str(k),str(n),str(r),str(path),mode],text=True));f=np.fromfile(path,dtype='<f8');path.unlink();return j,f
 # Alternating two in-memory timing blocks around same BLAS run; no I/O within measurement.
 npt=np_run(args.repeats//2+1);r1,f=rust_run(args.binary,'full',args.repeats);npt+=np_run(args.repeats//2+1)
 assert np.array_equal(f.view('u8'),c.ravel(order='F').view('u8'))
 rmath,ff=rust_run(args.binary,'math',args.repeats);assert np.array_equal(f.view('u8'),ff.view('u8'))
 med=lambda x:statistics.median(x)
 j={'m':m,'k':k,'n':n,'all_exact':bool(np.array_equal(f.view('u8'),c.ravel(order='F').view('u8'))),'compared_words':len(f),'numpy_s':med(npt),'rust_full_s':med(r1['times_s']),'rust_math_s':med(rmath['times_s']),'ratio_full_rust_over_numpy':med(r1['times_s'])/med(npt),'ratio_math_rust_over_numpy':med(rmath['times_s'])/med(npt),'raw_times':{'numpy':npt,'rust_full':r1['times_s'],'rust_math':rmath['times_s']},'rust_integer_sample_count':r1['checked_exact']}
 if args.portable_o3_binary:
  rn,rf=rust_run(args.portable_o3_binary,'full',args.repeats);assert np.array_equal(f.view('u8'),rf.view('u8'));j['diagnostic_portable_O3_full_s']=med(rn['times_s']);j['diagnostic_portable_O3_raw']=rn['times_s']
 print(json.dumps(j,sort_keys=True),flush=True)
