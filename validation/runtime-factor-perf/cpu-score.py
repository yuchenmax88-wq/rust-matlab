#!/usr/bin/env python3
"""Reconfirm complete child CPU/RSS evidence and actual factor/solve counters."""
import json, sys, importlib.util, hashlib
from pathlib import Path
from fractions import Fraction
P,R,T,O=map(Path,sys.argv[1:5])
ss=importlib.util.spec_from_file_location("score",Path(__file__).with_name("score.py"));score=importlib.util.module_from_spec(ss);ss.loader.exec_module(score)
timing=json.loads(T.read_text());idx=json.loads((P/'index.json').read_text());report={"schema":1,"scope":"Linux wait4 whole-child CPU and process RSS; includes setup/validation/teardown, not per-operation timers","workloads":{}}
for item in idx['workloads']:
    label=item['label'];m,files=score.data_check(P/label,item);K=timing['workloads'][label]['cpu_group_rule']['groups'];raw=files['x-ordinary.f64le'];res={}
    for arm in score.ARMS:
        folder=R/label/'cpu';w=json.loads((folder/(arm+'.json')).read_text());cmd=w['command']
        assert w['source']=='Linux os.wait4 direct child' and w['exit_code']==0 and w['signal'] is None
        assert cmd[:3]==['taskset','-c','0'] and cmd[-2:]==['--groups',str(K)] and cmd[-4:-2]==['--arm',arm]
        out=folder/(arm+'.stdout');err=folder/(arm+'.stderr')
        assert w['stdout_sha256']==score.sha(out.read_bytes()) and w['stderr_sha256']==score.sha(err.read_bytes()) and not err.read_bytes()
        rows=score.readrows(out);warm=arm in ('W','WM');assert len(rows)==(2 if warm else 1)
        if warm:
            x=rows[0];assert x['phase']=='warm_setup';score.check_row(m,raw,x,'W',1,'warm_setup')
        x=rows[-1];assert x['phase']=='cpu-rss' and x['comparison']=='cpu-rss';score.check_row(m,raw,x,arm,K,'cpu-rss')
        cpu=w['user_cpu_seconds']+w['system_cpu_seconds'];assert cpu>=0 and w['max_rss_kib']>0
        res[arm]={'user_cpu_seconds':w['user_cpu_seconds'],'system_cpu_seconds':w['system_cpu_seconds'],
                  'cpu_seconds':cpu,'max_rss_kib':w['max_rss_kib'],'child_elapsed_wall_ns':w['process_elapsed_wall_ns'],
                  'raw_output_sha256':w['stdout_sha256'],'factor_calls':x['factors'],'solve_calls':x['solves'],
                  'context_switches':{'voluntary':w['voluntary_context_switches'],'involuntary':w['involuntary_context_switches']}}
    report['workloads'][label]={'groups':K,'arms':res,'process_cpu_refactor_over_reuse':res['R']['cpu_seconds']/res['F']['cpu_seconds']}
assert not O.exists()
O.write_text(json.dumps(report,sort_keys=True,indent=2)+'\n')
print(json.dumps({k:{'groups':v['groups'],'R/F CPU':v['process_cpu_refactor_over_reuse']}for k,v in report['workloads'].items()}))
