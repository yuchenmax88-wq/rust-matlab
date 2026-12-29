#!/usr/bin/env python3
"""Native zero-input scalar owner cap controls; independent exact 8-byte word."""
import importlib.util,json,subprocess,sys,tempfile
from pathlib import Path
p=Path(__file__).parent
sp=importlib.util.spec_from_file_location('verify',p/'run-calc.py')
m=importlib.util.module_from_spec(sp);sp.loader.exec_module(m)
source='Y=1;\n'
with tempfile.TemporaryDirectory() as td:
    f=Path(td)/'source.rscript';f.write_bytes(source.encode('ascii'))
    for n in (0,7,8):
        case=dict(source=source,profile='native-dense',result='Y')
        if n<8:case.update(code='R_NATIVE_RESIDENT_LIMIT',stage='admission',kernels_started=0)
        else:case.update(expected_variables={'Y':dict(kind='dense',dtype='f64',shape=[1,1],bits=['3ff0000000000000'])})
        p=subprocess.run([str(Path(sys.argv[1]).resolve()),'calc',str(f),'--result','Y','--resident-bytes',str(n)],capture_output=True,timeout=30)
        d=m.verify(case,p)
        if n==8:
            receipt=d['receipt']
            assert (receipt['kernels_started'],receipt['input_owners'],receipt['accepted_allocations'],receipt['resident_peak_bytes'],receipt['work_spent'],receipt['payload_spent'])==(1,0,1,8,4,0),receipt
        print(json.dumps(dict(cap=n,response=d),sort_keys=True,separators=(',',':')))
