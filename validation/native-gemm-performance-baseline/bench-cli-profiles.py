#!/usr/bin/env python3
"""P0 end-to-end single-CPU native-file GEMM comparison, source-only preregistration."""
import hashlib, json, os, platform, random, statistics, struct, subprocess, sys, tempfile, time
from pathlib import Path
from fractions import Fraction

def check(ok, reason):
    if not ok:
        raise RuntimeError(reason)

def sha_bytes(raw):
    return hashlib.sha256(raw).hexdigest()

def sha(path):
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()

def val(which, i, j):
    # Dense exact dyadic grid. Independent integer numerator; every product/sum exact.
    if which == 'A':
        return (17*i+31*j+7*i*j+11)%127-63
    return (43*i+19*j+3*i*j+23)%131-65

def carrier(n, which):
    a = bytearray(b'NVDENSE1'+struct.pack('<QQ', n, n))
    for j in range(n):
        for i in range(n):
            a.extend(struct.pack('<d', val(which,i,j)/64))
    return a

def emit(obj):
    print(json.dumps(obj, sort_keys=True), flush=True)

def main():
    check(len(sys.argv)==3, 'usage: script C1_SIZE_BINARY P0_O3_BINARY')
    bins = {k: Path(v).resolve() for k,v in zip(('size','o3'),sys.argv[1:])}
    expected = {'size':'c8146cc4e6b069b286aa7d7297a7e054a05c99498ec5d00995af72d19d96f52a',
                'o3':'2e247b92be7e9aff17146b47eb41a2dcfbee84e214bf6f5f86a26373498dc1e1'}
    for k,p in bins.items():
        check(sha(p)==expected[k], ('binary identity',k))
    allowed=sorted(os.sched_getaffinity(0)); cpu=allowed[0]
    os.sched_setaffinity(0,{cpu})
    env=dict(os.environ)
    for k in ('OPENBLAS_NUM_THREADS','OMP_NUM_THREADS','MKL_NUM_THREADS',
              'BLIS_NUM_THREADS','RAYON_NUM_THREADS','NUMEXPR_NUM_THREADS'):
        env[k]='1'
    host_cpu=next((line.split(':',1)[1].strip() for line in Path('/proc/cpuinfo').read_text().splitlines() if line.startswith('model name')),None)
    emit({'header':'P0 native CLI exact matched binary comparison', 'cpu':cpu,
          'allowed_cpus':allowed,'cpu_model':host_cpu,'platform':platform.platform(),
          'python':platform.python_version(),'binaries':{k:{'sha256':expected[k], 'bytes':p.stat().st_size} for k,p in bins.items()},
          'workload':'Y=gemm_f64(A,B); two real NVDENSE1 inputs, one selected streamed NVDENSE1 result',
          'timing_scope':'wall from subprocess.run before spawn through exit; includes startup, read, compile, ledger, execution, stream, metadata; excludes fixture generation and external validation; filesystem sync/durability not asserted',
          'warmups_per_binary':2,'observations_per_binary':5,'order':'paired, alternates per pair; warmups retained but excluded from medians',
          'thread_env':{k:env[k] for k in ('OPENBLAS_NUM_THREADS','OMP_NUM_THREADS','MKL_NUM_THREADS','BLIS_NUM_THREADS','RAYON_NUM_THREADS','NUMEXPR_NUM_THREADS')}})
    results=[]
    with tempfile.TemporaryDirectory(prefix='nv-p0-e2e-') as tmp:
        root=Path(tmp)
        for n in (256,512,1024):
            a,b,out,src=[root/x for x in ('A.nvdense','B.nvdense','Y.nvdense','source.rscript')]
            for p,name in ((a,'A'),(b,'B')):
                p.write_bytes(carrier(n,name))
            src.write_bytes(b'Y=gemm_f64(A,B);\n')
            inputs={p:sha(p) for p in (a,b,src)}
            # Explicit identical caps, not wall-time or RAM measurements.
            r=64*n*n+1048576; w=4*n**3+32*n*n+1024; pay=64*n*n+1048576; d=24+8*n*n
            flags=['calc',str(src),'--native-input','A='+str(a),'--native-input','B='+str(b),
                   '--result','Y','--output',str(out),'--resident-bytes',str(r),
                   '--work-credits',str(w),'--payload-bytes',str(pay),'--disk-bytes',str(d)]
            # Corners, diagonals, tile-boundary points and deterministic random points.
            q=[0,1,31,32,63,64,127,128,n-1]
            points={(i,j) for i in q for j in q if i<n and j<n}
            rng=random.Random(20261229+n)
            points.update((rng.randrange(n),rng.randrange(n)) for _ in range(256))
            reference={ (i,j):struct.pack('<d',float(Fraction(sum(val('A',i,t)*val('B',t,j) for t in range(n)),4096))) for i,j in points}
            raw_ref=None; resp_ref=None; timings={'size':[], 'o3':[]}
            for pair in range(7):
                order=('size','o3') if pair%2==0 else ('o3','size')
                for k in order:
                    check(not out.exists(),'stale output')
                    start=time.perf_counter_ns()
                    p=subprocess.run([str(bins[k]),*flags],capture_output=True,env=env,timeout=180)
                    elapsed=time.perf_counter_ns()-start
                    check(p.returncode==0 and not p.stderr, ('CLI failed',n,k,p.returncode,p.stdout[:1000],p.stderr[:1000]))
                    check(len(p.stdout.splitlines())==1 and p.stdout.endswith(b'\n'),'response format')
                    resp=json.loads(p.stdout)
                    check((resp.get('schema'),resp.get('status'),resp.get('profile'),resp.get('plan'),resp.get('layout'))==(3,'computed','ordinary-f64-v1','native-dense-v1','column-major'),'wrong calculation mode')
                    raw=out.read_bytes()
                    check(len(raw)==d and raw[:24]==b'NVDENSE1'+struct.pack('<QQ',n,n),'carrier shape')
                    actual_sha=sha_bytes(raw)
                    check(resp['variables']=={'Y':{'kind':'dense','dtype':'f64','shape':[n,n],'encoding':'nvdense1-le-f64','bytes':d,'sha256':actual_sha}},'output descriptor')
                    receipt=resp['receipt']
                    check(receipt['gemm_calls']==1 and receipt['kernels_started']==1 and receipt['input_owners']==2 and receipt['output_bytes']==d and receipt['temporary_cleanup_pending'] is False,'not actual selected stream path')
                    if raw_ref is None:
                        raw_ref,resp_ref=raw,p.stdout
                    check(raw==raw_ref and p.stdout==resp_ref,'full raw file or stdout mismatch, not merely sample mismatch')
                    for (i,j),want in reference.items():
                        offset=24+8*(j*n+i)
                        check(raw[offset:offset+8]==want,('dyadic independent reference',n,i,j))
                    check(all(sha(q)==v for q,v in inputs.items()),'input changed')
                    check(set(root.iterdir())=={a,b,out,src},'unexpected temporary path')
                    if pair>=2: timings[k].append(elapsed)
                    emit({'n':n,'mode':k,'pair':pair,'warmup':pair<2,'elapsed_ns':elapsed,
                          'output_sha256':actual_sha,'stdout_sha256':sha_bytes(p.stdout),
                          'full_raw_match':True,'independent_sample_positions':len(reference),
                          'receipt':receipt})
                    out.unlink()
            med={k:statistics.median(v) for k,v in timings.items()}
            results.append({'n':n,'observations_ns':timings,'median_ns':med,
                            'size_over_o3_median':med['size']/med['o3'],
                            'output_sha256':sha_bytes(raw_ref),'stdout_sha256':sha_bytes(resp_ref),
                            'inputs_sha256':{q.name:v for q,v in inputs.items()},
                            'output_words':n*n,'independent_sample_positions':len(reference),
                            'caps':{'resident':r,'work':w,'payload':pay,'disk':d}})
            for p in (a,b,src):p.unlink()
        check(not list(root.iterdir()),'temp folder not empty')
    check(all(sha(p)==expected[k] for k,p in bins.items()),'binary identity changed')
    emit({'summary':'GO measured workloads only','results':results,'matlab_claim':False})

if __name__=='__main__':
    main()

