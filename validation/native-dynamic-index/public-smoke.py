#!/usr/bin/env python3
"""Public dynamic-index arithmetic/loop/lexical smoke, not the independent gate."""
import json,struct,subprocess,sys,tempfile
from pathlib import Path
exe=Path(sys.argv[1]).resolve()
def bits(x):return struct.pack('>d',x).hex()
with tempfile.TemporaryDirectory() as td:
 p=Path(td)/'s'
 def calc(source,result='Y',want=0):
  p.write_bytes(source.encode('ascii'))
  r=subprocess.run([str(exe),'calc',str(p),'--result',result],capture_output=True)
  assert r.returncode==want and not r.stderr,(r.returncode,r.stdout,r.stderr)
  return json.loads(r.stdout)
 j=calc('A=[1,2;3,4];i=1;N=4;S=0;repeat(N,4);S=S+A(i);i=i+1;end','S')
 assert j['variables']['S']['bits']==[bits(10)] and j['receipt']['dynamic_index_calls']==4,j
 assert j['receipt']['dynamic_selector_reads']==4,j
 j=calc('function R=f(X,I);R=X(I);end;A=[8;5;2];i=2;Y=call(f,A,i);')
 assert j['variables']['Y']['shape']==[1,1] and j['variables']['Y']['bits']==[bits(5)],j
 j=calc('A=[1,2;3,4];i=1;Y=A(i+1);')
 assert j['variables']['Y']['bits']==[bits(3)],j
 j=calc('Y=1;')
 assert (j['receipt']['dynamic_index_calls'],j['receipt']['dynamic_selector_reads'])==(0,0),j
 j=calc('A=[1;2];i=1./2;Y=A(i);',want=2)
 assert j['code']=='R_NATIVE_INDEX_DYNAMIC_VALUE' and j['raw_bits']==bits(.5),j
print('C3d1 public smoke GO')
