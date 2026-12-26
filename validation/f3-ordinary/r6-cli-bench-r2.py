#!/usr/bin/env python3
"""Frozen R5 versus R6 ordinary-f64-v1 CLI process-to-JSON benchmark.

Requires independent release correctness GO first. This script does not build,
pin affinity, or measure RSS; run on an otherwise idle identical host/affinity.
All inputs synthetic. No MATLAB/whole-program claim. Report JSONL is exclusive,
durable as emitted, contains exact source/binary hashes and every timing.
"""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import statistics
import struct
import subprocess
import sys
import tempfile
import time

# Frozen pre-measurement definitions.
CASES = (
    ("tiny",2,2,2),("tile-tail",17,33,35),("square32",32,32,32),
    ("square48",48,48,48),("square60",60,60,60),
    ("skinny",8,256,8),("output-cap",250,1,400),
)
COMPUTE = ("square32","square48","square60")
PAIRS = 20
WARMUP_PAIRS = 5
MIN_COMPUTE_GEOMEAN = 1.05
MAX_MEDIAN_REGRESSION = 1.10
SMALL_OLD_NS = 1_000_000
MAX_SMALL_DELTA_NS = 100_000
TOKEN_LIMIT = 8192
SOURCE_LIMIT = 128*1024
HEX = re.compile(r"[0-9a-f]{16}\Z")
TOKEN = re.compile(r"(?:[A-Za-z][A-Za-z0-9_]*|[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?|[=\[\](),;]|\n)")
ENV = {"OMP_NUM_THREADS":"1","RAYON_NUM_THREADS":"1","OPENBLAS_NUM_THREADS":"1","MKL_NUM_THREADS":"1"}


class Hold(Exception):
    pass


def check(condition,message):
    if not condition:
        raise Hold(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    h=hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda:f.read(1024*1024),b""):
            h.update(block)
    return h.hexdigest()


def literal(rows,cols,entry):
    return "["+";".join(
        " ".join(repr(entry(i,j)) for j in range(cols)) for i in range(rows)
    )+"]"


def make_source(name,m,k,n):
    # Frozen mixed sign non-binary decimals, same inputs for both binaries.
    # The outer product is the existing analytic all-ones cap case.
    if name=="output-cap":
        a=lambda i,j:1.0
        b=lambda i,j:1.0
    else:
        a=lambda i,j:((i*39+j*13)%71-35)/7.0
        b=lambda i,j:((i*23+j*7)%67-33)/11.0
    text=f"A={literal(m,k,a)}; B={literal(k,n,b)}; Y=gemm_f64(A,B);\n"
    encoded=text.encode("ascii")
    # Count grammar tokens exactly for this restricted generator; reject gaps
    # except horizontal spaces. R5 lexer emits one token for trailing LF.
    cursor=0
    tokens=0
    for match in TOKEN.finditer(text):
        check(all(c in " \t\r" for c in text[cursor:match.start()]),f"{name}: token gap")
        cursor=match.end()
        tokens+=1
    check(all(c in " \t\r" for c in text[cursor:]),f"{name}: trailing token gap")
    check(tokens<=TOKEN_LIMIT and len(encoded)<=SOURCE_LIMIT,
          f"{name}: preregistered source/token cap exceeded; HOLD without resizing")
    return encoded,tokens


def unique(pairs):
    out={}
    for key,value in pairs:
        check(key not in out,f"duplicate JSON key {key}")
        out[key]=value
    return out


def bad_constant(x):
    raise Hold(f"nonstandard JSON constant {x}")


def validate_record(raw,status,stderr,source,m,k,n,name):
    check(status==0 and not stderr,f"{name}: exit={status}, nonempty stderr={bool(stderr)}")
    check(raw.endswith(b"\n") and raw.count(b"\n")==1,f"{name}: not a complete single record")
    obj=json.loads(raw.decode("utf-8","strict"),object_pairs_hook=unique,parse_constant=bad_constant)
    check(type(obj) is dict and obj.get("schema")==1 and obj.get("status")=="computed"
          and obj.get("profile")=="ordinary-f64-v1"
          and obj.get("scope")=="dense-runtime-experimental" and obj.get("plan_version")==4
          and obj.get("source_sha256")==sha(source),f"{name}: result schema/profile/source")
    r=obj["result"]
    check(r.get("name")=="Y" and r.get("dtype")=="f64" and r.get("shape")==[m,n]
          and r.get("order")=="column-major" and r.get("encoding")=="ieee754-binary64-hex-word",
          f"{name}: result metadata")
    bits=r["bits"]
    check(type(bits) is list and len(bits)==m*n and all(type(x) is str and HEX.fullmatch(x)
          and math.isfinite(struct.unpack(">d",bytes.fromhex(x))[0]) for x in bits),
          f"{name}: bits/finite/cardinality")
    raw_sha=sha(b"".join(bytes.fromhex(x)[::-1] for x in bits))
    check(r["raw_le_sha256"]==raw_sha,f"{name}: raw digest")
    if name=="output-cap":
        check(all(x=="3ff0000000000000" for x in bits),"output-cap: analytic one bits")
    q=obj["receipt"]
    # The VM counts two literal constructors plus one GEMM as started kernels.
    # gemm_calls remains one; this is not a change to arithmetic or timing gates.
    expected={"kernels_started":3,"gemm_calls":1,"gemm_work":2*m*k*n+m*k+k*n+m*n,
              "gemm_borrowed_bytes":8*(m*k+k*n),"gemm_input_copy_bytes":0,
              "gemm_scratch_heap_peak":0,"gemm_output_bytes":8*m*n,"gemm_adopted_buffers":1}
    for field,value in expected.items():
        check(type(q.get(field)) is int and q[field]==value,f"{name}: receipt {field}")
    return raw_sha


def measure(exe,path,env):
    command=[str(exe),"runtime-experimental","--profile","ordinary-f64-v1",str(path),"--result","Y"]
    start=time.perf_counter_ns()
    p=subprocess.run(command,stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                     env=env,timeout=60,check=False)
    elapsed=time.perf_counter_ns()-start
    return elapsed,p.returncode,p.stdout,p.stderr


def emit(f,record):
    f.write(json.dumps(record,sort_keys=True,separators=(",",":"))+"\n")
    f.flush()


def percentile(values,p):
    ordered=sorted(values)
    # Fixed nearest-rank percentile.
    return ordered[max(0,math.ceil(p*len(ordered))-1)]


def run(old,new,report):
    env=dict(os.environ)
    env.update(ENV)
    with report.open("x",encoding="utf-8",newline="\n") as f:
        emit(f,{"type":"prereg","benchmark_sha256":file_sha(Path(__file__).resolve()),
                "old_sha256":file_sha(old),"new_sha256":file_sha(new),
                "old_binary":str(old),"new_binary":str(new),
                "python":sys.version,"platform":platform.platform(),"machine":platform.machine(),
                "processor":platform.processor(),"thread_environment":ENV,
                "affinity":sorted(os.sched_getaffinity(0)) if hasattr(os,"sched_getaffinity") else None,
                "cases":CASES,"compute_cohort":COMPUTE,"warmup_pairs":WARMUP_PAIRS,
                "timed_pairs":PAIRS,"pair_order":"AB,BA repeated (ABBA)",
                "min_compute_geomean":MIN_COMPUTE_GEOMEAN,
                "max_median_regression":MAX_MEDIAN_REGRESSION,
                "small_old_ns":SMALL_OLD_NS,"max_small_delta_ns":MAX_SMALL_DELTA_NS,
                "scope":"single-process-launch-to-complete-JSON, not disk-cold or kernel-only"})
        try:
            sources={}
            # Freeze every case and preflight source/token bounds before any subprocess.
            for name,m,k,n in CASES:
                source,tokens=make_source(name,m,k,n)
                sources[name]=source
                emit(f,{"type":"input","name":name,"shape":[m,k,n],"source_sha256":sha(source),
                        "source_bytes":len(source),"tokens":tokens,
                        "logical_work":2*m*k*n+m*k+k*n+m*n})
            exe={"old":old,"new":new}
            summaries={}
            with tempfile.TemporaryDirectory(prefix="ruat-r6-cli-bench-") as d:
                paths={}
                baseline={}
                # Full corpus correctness before any warmup/timed sample. Require
                # entire successful stdout bytes identical, not just result bits.
                for name,m,k,n in CASES:
                    source=sources[name]
                    path=Path(d)/(name+".rvs")
                    path.write_bytes(source)
                    paths[name]=path
                    for route in ("old","new"):
                        ns,status,out,stderr=measure(exe[route],path,env)
                        record={"type":"preflight","name":name,"route":route,"ns":ns,
                                "exit":status,"stdout_sha256":sha(out),"stderr_sha256":sha(stderr)}
                        emit(f,record)
                        validate_record(out,status,stderr,source,m,k,n,name)
                        check(path.read_bytes()==source,f"{name}: source mutation")
                        if route=="old":
                            baseline[name]=out
                        else:
                            check(out==baseline[name],f"{name}: exact stdout bytes differ; HOLD")
                for name,m,k,n in CASES:
                    source=sources[name]
                    path=paths[name]
                    paired=[]
                    for phase,count in (("warmup",WARMUP_PAIRS),("timed",PAIRS)):
                        for pair in range(count):
                            order=("old","new") if pair%2==0 else ("new","old")
                            times={}
                            for route in order:
                                ns,status,out,stderr=measure(exe[route],path,env)
                                emit(f,{"type":"sample","phase":phase,"name":name,"pair":pair,
                                        "route":route,"ns":ns,"exit":status,
                                        "stdout_sha256":sha(out),"stderr_sha256":sha(stderr)})
                                check(status==0 and not stderr and out==baseline[name],
                                      f"{name}/{route}: changed status/output on {phase} pair {pair}")
                                check(path.read_bytes()==source,f"{name}: source mutation")
                                times[route]=ns
                            if phase=="timed":
                                paired.append(times)
                    old_ns=[p["old"] for p in paired]
                    new_ns=[p["new"] for p in paired]
                    ratios=[a/b for a,b in zip(old_ns,new_ns)]
                    om,nm=statistics.median(old_ns),statistics.median(new_ns)
                    nonregression=(nm<=MAX_MEDIAN_REGRESSION*om if om>=SMALL_OLD_NS
                                   else nm-om<=MAX_SMALL_DELTA_NS)
                    summary={"type":"summary","name":name,"old_median_ns":om,"new_median_ns":nm,
                             "paired_median_ratio":statistics.median(ratios),
                             "paired_p10":percentile(ratios,0.1),"paired_p90":percentile(ratios,0.9),
                             "nonregression":nonregression}
                    summaries[name]=summary
                    emit(f,summary)
            geo=math.exp(sum(math.log(summaries[x]["paired_median_ratio"])
                             for x in COMPUTE)/len(COMPUTE))
            good=geo>=MIN_COMPUTE_GEOMEAN and all(x["nonregression"] for x in summaries.values())
            emit(f,{"type":"decision","status":"PASS" if good else "HOLD",
                    "compute_geomean_paired_median_ratio":geo,
                    "all_nonregression":all(x["nonregression"] for x in summaries.values()),
                    "scope":"CLI elapsed only; RSS and kernel performance are separate gates"})
            print(f"{'PASS' if good else 'HOLD'} R6 CLI: compute cohort geomean={geo:.6f}; report={report}")
            return 0 if good else 1
        except (Hold,OSError,UnicodeError,ValueError,TypeError,KeyError,subprocess.SubprocessError) as exc:
            emit(f,{"type":"decision","status":"HOLD","reason":str(exc)})
            print(f"HOLD R6 CLI: {exc}",file=sys.stderr)
            return 1


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("old",type=Path,help="pinned R5 release executable")
    parser.add_argument("new",type=Path,help="pinned R6 release executable")
    parser.add_argument("report",type=Path,help="new exclusive JSONL evidence path")
    args=parser.parse_args()
    try:
        old=args.old.resolve(strict=True); new=args.new.resolve(strict=True)
        check(old!=new and old.is_file() and new.is_file(),"distinct actual executable paths required")
        check(file_sha(old)!=file_sha(new),"binary identity identical; comparison invalid")
        return run(old,new,args.report)
    except (Hold,OSError) as exc:
        print(f"HOLD R6 CLI: {exc}",file=sys.stderr)
        return 1

if __name__=="__main__":
    sys.exit(main())
