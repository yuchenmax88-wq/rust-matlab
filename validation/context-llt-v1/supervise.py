#!/usr/bin/env python3
"""Linux supervisor for one explicit finite-budget child; no global OS changes."""
from pathlib import Path
import resource,subprocess,time,sys,json
binary=Path(sys.argv[1]); test=sys.argv[2]; mem=0
for line in Path('/proc/meminfo').read_text().splitlines():
    if line.startswith('MemAvailable:'):mem=int(line.split()[1])
# 1.8 GiB child address space is a separate guard, not OS availability proof.
limit=1843*1024*1024
if mem*1024 < 2*limit:
    print(json.dumps({'skipped':'insufficient observed host headroom','mem_available_kib':mem}));sys.exit(3)
def preexec():resource.setrlimit(resource.RLIMIT_AS,(limit,limit))
t=time.monotonic()
try:p=subprocess.run([str(binary),test,'--ignored','--exact','--nocapture'],capture_output=True,timeout=240,preexec_fn=preexec)
except subprocess.TimeoutExpired as e:
    print(json.dumps({'error':'timeout','mem_available_kib':mem,'child_address_limit_bytes':limit,'wall_seconds':time.monotonic()-t}));sys.exit(2)
print(p.stdout.decode('utf-8','replace'),end='')
print(p.stderr.decode('utf-8','replace'),end='')
print(json.dumps({'test':test,'returncode':p.returncode,'wall_seconds':time.monotonic()-t,'child_maxrss_kib':resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,'mem_available_kib':mem,'child_address_limit_bytes':limit,'cgroup_limit':'unknown','numeric_budget_bytes':1024*1024*1024,'work_budget':2000000000},sort_keys=True))
sys.exit(p.returncode if p.returncode>=0 else 1)
