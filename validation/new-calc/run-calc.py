#!/usr/bin/env python3
"""Independent black-box acceptance. No E source or implementation imports."""
from pathlib import Path
from hashlib import sha256
import json,re,subprocess,sys,tempfile
BIT=re.compile(r'[0-9a-f]{16}\Z')
CODE=re.compile(r'R[A-Z0-9_]+\Z')
def unique_pairs(pairs):
    d={}
    for k,v in pairs:
        assert k not in d,('duplicate key',k)
        d[k]=v
    return d
def invalid(x):raise AssertionError(('invalid JSON constant',x))
def need(x,msg):assert x,msg
def check_value(got,want):
    need(type(got)is dict,'variable object')
    # These fields are exact; optional metadata must never obscure the raw
    # declared numerical data. Extra fields permitted until root freezes them.
    for k,v in want.items():
        need(k in got and type(got[k])is type(v) and got[k]==v,('value',k,got,want))
    if 'bits' in got:need(all(type(x)is str and BIT.fullmatch(x)for x in got['bits']),'raw bit format')
    if 'triples' in got:need(all(type(t)is list and len(t)==3 and type(t[0])is int and type(t[1])is int and BIT.fullmatch(t[2])for t in got['triples']),'COO word schema')
def verify(case,p):
    ok='expected_variables'in case
    need(p.returncode==(0 if ok else 2),('exit',p.returncode,p.stdout[:1024],p.stderr[:1024]))
    need(not p.stderr,('stderr',p.stderr[:1024]))
    need(0<len(p.stdout)<=16*1024*1024+1 and p.stdout.endswith(b'\n') and len(p.stdout.splitlines())==1,'single bounded JSON line')
    d=json.loads(p.stdout,object_pairs_hook=unique_pairs,parse_constant=invalid)
    need(type(d)is dict,'JSON object')
    for k,v in [('schema',3),('scope','typed-calc-v1'),('status','computed' if ok else 'error')]:
        need(type(d.get(k))is type(v) and d[k]==v,('header',k,d))
    if ok:
        for k,v in [('profile','ordinary-f64-v1'),('plan',case['profile']+'-v1'),('layout','column-major')]:need(d.get(k)==v,('success schema',k,d))
        got=d.get('variables');want=case['expected_variables']
        need(type(got)is dict and got.keys()==want.keys(),('binding set',list(got or []),list(want)))
        for k in want:check_value(got[k],want[k])
        need(type(d.get('receipt'))is dict,'success receipt')
        need('code' not in d,'no error on success')
    else:
        need('variables'not in d and 'result'not in d and 'receipt'not in d,'no partial output on refusal')
        need(type(d.get('code'))is str and CODE.fullmatch(d['code']) and d['code']==case['code'],('diagnostic code',d,case['code']))
        s,e=d.get('start'),d.get('end')
        need(type(s)is int and type(e)is int and 0<=s<=e<=len(case['source'].encode('utf-8')),('source span',s,e))
        if 'span' in case:need([s,e]==case['span'],('exact span',s,e,case['span']))
        k=d.get('kernels_started')
        need(type(k)is int and k>=0,'kernel counter')
        if 'kernels_started' in case:need(k==case['kernels_started'],('kernel counter',k,case['kernels_started']))
        if 'kernels_started_min'in case:need(k>=case['kernels_started_min'],('kernel minimum',k))
        if 'stage'in case:need(d.get('stage')==case['stage'],('diagnostic stage',d,case['stage']))
        if 'input_offset'in case:need('input_offset'in d and d['input_offset']==case['input_offset'],('input offset',d,case['input_offset']))
    return d
def main():
    if len(sys.argv)!=3 or sys.argv[2]!='--sparse-quarantine-only':
        raise SystemExit('usage: run-calc.py RUAT --sparse-quarantine-only (bounded dense default retired; C3a uses separate native acceptance)')
    exe=Path(sys.argv[1]).resolve()
    historical=json.load(open(Path(__file__).parent/'calc-cases.json'))['cases']
    cases=[c for c in historical if c.get('profile')=='sparse' and 'carrier' in c]
    need(len(cases)==13 and len(historical)==53 and all(c.get('profile')=='dense' and 'carrier' not in c for c in historical if c not in cases),'exact 13 explicit sparse + 40 historical dense cases')
    failures=0;count=0
    for c in cases:
        with tempfile.TemporaryDirectory(prefix='nv-typed-calc-') as td:
            root=Path(td);path=root/'source.rscript';b=c['source'].encode('utf-8');path.write_bytes(b)
            need(sha256(b).hexdigest()==c['source_sha256'],'source fixture identity')
            inp=root/'input.nvcoo';car=None
            if 'carrier'in c:
                car=bytes.fromhex(c['carrier']);need(sha256(car).hexdigest()==c['carrier_sha256'],'carrier fixture identity');inp.write_bytes(car)
            legacy=root/'legacy-output'
            args=['calc',str(path)]
            if c.get('result')is not None:args+=['--result',c['result']]
            if car is not None:args+=['--input',str(inp)]
            args += [str(legacy)if x=='@legacy-dir'else x for x in c.get('flags',[])]
            stdin=None
            if c.get('gui'):args=['workbench','session-script-run'];stdin=b
            p=subprocess.run([str(exe),*args],input=stdin,capture_output=True,timeout=60)
            try:
                need(path.read_bytes()==b,'source mutated')
                if car is not None:need(inp.read_bytes()==car,'carrier mutated')
                need(not legacy.exists(),'legacy output path created (fallback)')
                d=verify(c,p);count+=1
                print(json.dumps(dict(label=c['label'],pass_=True,stdout_sha256=sha256(p.stdout).hexdigest(),response=d),sort_keys=True,separators=(',',':')),flush=True)
            except Exception as e:
                failures+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),exit=p.returncode,stdout=p.stdout.decode('utf-8','replace'),stderr=p.stderr.decode('utf-8','replace')),sort_keys=True,separators=(',',':')),flush=True)
    print(json.dumps(dict(scope='explicit NVCOO sparse quarantine',total=len(cases),passed=count,failed=failures,retired_dense_default_cases=40),sort_keys=True),flush=True)
    return bool(failures)
if __name__=='__main__':sys.exit(main())
