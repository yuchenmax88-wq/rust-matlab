#!/usr/bin/env python3
"""Public C3b independently simple integer arithmetic checks; not V/R oracle."""
import json,struct,subprocess,sys,tempfile
from pathlib import Path
exe=Path(sys.argv[1]).resolve()
def bits(v):return struct.pack('>d',v).hex()
def run(args,stdin=None,want=0):
 p=subprocess.run([str(exe),*args],input=stdin,capture_output=True)
 assert p.returncode==want and not p.stderr,(args,p.returncode,p.stdout,p.stderr)
 return [json.loads(x) for x in p.stdout.splitlines()]
with tempfile.TemporaryDirectory() as td:
 path=Path(td)/'source.rscript'
 def calc(s,*flags,want=0):
  path.write_text(s,encoding='ascii');return run(['calc',str(path),'--result','Y',*flags],want=want)[0]
 def good(s,shape,values,work,resident,alloc):
  d=calc(s,'--work-credits',str(work),'--resident-bytes',str(resident),'--payload-bytes','0')
  x=d['variables']['Y'];r=d['receipt']
  assert x['shape']==shape and x['bits']==list(map(bits,values)),d
  assert (r['work_spent'],r['resident_peak_bytes'],r['accepted_allocations'],r['kernels_started'])==(work,resident,alloc,alloc),d
  assert r['payload_spent']==0,d
  return d
 good('A=[1,2;3,4];B=[10;20];Y=A+B;',[2,2],[11,23,12,24],58,80,3)
 good('Y=2.*3+4;',[1,1],[10],28,40,5)
 good('A=fill_f64(2,2,1,3);B=fill_f64(3,1,4);Y=A.*B;',[2,4,3],[6]*24,298,272,3)
 good('Y=ones_f64(2,0)+ones_f64(1,1);',[2,0],[],1,8,3)
 bad=calc('Y=[1-2];',want=2);assert bad['code']=='R_MATRIX_SEPARATOR' and [bad['start'],bad['end']]==[3,4],bad
 bad=calc('Y=(1+2;',want=2);assert bad['code']=='R_PARSE' and [bad['start'],bad['end']]==[6,7],bad
 bad=calc('Y=1./0;',want=2);assert bad['code']=='R_NATIVE_BINARY_NONFINITE' and [bad['start'],bad['end']]==[3,5] and bad['element_index']==0 and bad['raw_bits']=='7ff0000000000000',bad
 rows=run(['repl'],b'A=3;\nA=A+2;Y=A./0;\n:get A\n:quit\n')
 assert rows[1]['code']=='R_NATIVE_BINARY_NONFINITE' and rows[2]['variables']['A']['bits']==[bits(3)],rows
 print('C3b public smoke GO')
