#!/usr/bin/env python3
"""Separate approved contract cap controls; original53 freeze unchanged."""
import importlib.util,json,subprocess,sys,tempfile
from pathlib import Path
p=Path(__file__).parent
sp=importlib.util.spec_from_file_location('verify',p/'run-calc.py')
m=importlib.util.module_from_spec(sp);sp.loader.exec_module(m)
source='Y=1;\n'
with tempfile.TemporaryDirectory() as td:
    f=Path(td)/'source.rscript';f.write_bytes(source.encode('ascii'))
    for n in (0,7,8):
        case=dict(source=source,profile='dense',result='Y')
        if n<8:case.update(code='R3_RESIDENT_LIMIT',kernels_started=0)
        else:case.update(expected_variables={'Y':dict(kind='dense',dtype='f64',shape=[1,1],bits=['3ff0000000000000'])})
        p=subprocess.run([str(Path(sys.argv[1]).resolve()),'calc',str(f),'--result','Y','--resident-bytes',str(n)],capture_output=True,timeout=30)
        d=m.verify(case,p)
        print(json.dumps(dict(cap=n,response=d),sort_keys=True,separators=(',',':')))
