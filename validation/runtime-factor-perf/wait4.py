#!/usr/bin/env python3
"""Linux direct child CPU/RSS fallback when /usr/bin/time is absent.
Measures entire child process including initialization, actual jobs, validation
and teardown. Does not infer operation CPU time from separate wall timers.
"""
import argparse, hashlib, json, os, platform, sys, time
from pathlib import Path
def sha(path):
    h=hashlib.sha256()
    with path.open('rb')as f:
        for block in iter(lambda:f.read(1<<20),b''):h.update(block)
    return h.hexdigest()
def main():
    p=argparse.ArgumentParser()
    p.add_argument('--out',type=Path,required=True)
    p.add_argument('--stdout',type=Path,required=True)
    p.add_argument('--stderr',type=Path,required=True)
    p.add_argument('command',nargs=argparse.REMAINDER)
    o=p.parse_args()
    cmd=o.command[1:]if o.command[:1]==['--']else o.command
    if not cmd or not hasattr(os,'wait4')or not hasattr(os,'fork')or sys.platform!='linux':
        raise SystemExit('Linux direct-child wait4 unavailable/command missing; CPU/RSS unknown')
    for x in (o.out,o.stdout,o.stderr):
        if x.exists():raise SystemExit(f'refuse overwrite {x}')
    flags=os.O_WRONLY|os.O_CREAT|os.O_EXCL
    stdout=os.open(o.stdout,flags,0o600)
    stderr=os.open(o.stderr,flags,0o600)
    started=time.monotonic_ns()
    child=os.fork()
    if child==0:
        try:
            os.dup2(stdout,1);os.dup2(stderr,2);os.close(stdout);os.close(stderr)
            os.execvp(cmd[0],cmd)
        except BaseException as e:
            os.write(2,(f'exec failure: {type(e).__name__}: {e}\n').encode())
            os._exit(127)
    os.close(stdout);os.close(stderr)
    while True:
        try:
            pid,status,u=os.wait4(child,0);break
        except InterruptedError:continue
    elapsed=time.monotonic_ns()-started
    if os.WIFEXITED(status):code=os.WEXITSTATUS(status);signal=None
    elif os.WIFSIGNALED(status):signal=os.WTERMSIG(status);code=128+signal
    else:raise RuntimeError('unexpected wait4 status')
    record={'schema':1,'source':'Linux os.wait4 direct child','command':cmd,'pid':pid,'exit_code':code,'signal':signal,
            'process_elapsed_wall_ns':elapsed,'user_cpu_seconds':u.ru_utime,'system_cpu_seconds':u.ru_stime,
            'max_rss_kib':u.ru_maxrss,'minor_faults':u.ru_minflt,'major_faults':u.ru_majflt,
            'voluntary_context_switches':u.ru_nvcsw,'involuntary_context_switches':u.ru_nivcsw,
            'block_input_ops':u.ru_inblock,'block_output_ops':u.ru_oublock,
            'stdout_sha256':sha(o.stdout),'stderr_sha256':sha(o.stderr),
            'kernel':platform.release(),'note':'Includes startup, actual benchmark setup/validation and teardown; RSS is process high-water KiB on Linux, not logical numeric backing.'}
    with o.out.open('x') as f:json.dump(record,f,sort_keys=True,indent=2);f.write('\n')
    print(json.dumps(record,sort_keys=True))
    raise SystemExit(code)
if __name__=='__main__':main()
