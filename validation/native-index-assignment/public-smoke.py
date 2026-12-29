#!/usr/bin/env python3
"""Small public independently derived COW numerical and resource checks."""
import json,struct,subprocess,sys,tempfile
from pathlib import Path
exe=Path(sys.argv[1]).resolve()
def bits(v):return struct.pack('>d',v).hex()
def call(args,stdin=None,want=0):
 p=subprocess.run([str(exe),*args],input=stdin,capture_output=True)
 assert p.returncode==want and not p.stderr,(args,p.returncode,p.stdout,p.stderr)
 return [json.loads(x) for x in p.stdout.splitlines()]
with tempfile.TemporaryDirectory() as td:
 root=Path(td);p=root/'s'
 def calc(s,*flags,result='A',want=0):
  p.write_bytes(s.encode('ascii'));return call(['calc',str(p),'--result',result,*flags],want=want)[0]
 def good(s,shape,values,work,res,alloc,k,v=0,m=0,result='A',plan='native-array-v1'):
  j=calc(s,'--work-credits',str(work),'--resident-bytes',str(res),'--payload-bytes','0',result=result);r=j['receipt'];y=j['variables'][result]
  assert j['plan']==plan and y['shape']==shape and y['bits']==list(map(bits,values)),j
  assert (r['work_spent'],r['resident_peak_bytes'],r['accepted_allocations'],r['kernels_started'],r['view_calls'],r['materialize_calls'],r['payload_spent'])==(work,res,alloc,k,v,m,0),j
 good('A=[1,2;3,4];B=A;A(2)=9;',[2,2],[1,9,2,4],59,72,3,3)
 good('A=[1;2;3;4];A(2:4)=A(1:3);',[4,1],[1,1,2,3],56,64,2,3,v=1)
 good('A=[1,2;3,4];A(:,2)=[9;8];',[2,2],[1,3,9,8],62,80,3,3)
 good('X=[1;2;3];A=nd_slice(X,1,3,3,-1);A(2)=8;',[3,1],[3,8,1],45,56,3,4,v=1)
 good('A=[1;2;3];A(3:1)=9;',[3,1],[1,2,3],15,32,2,3)
 good('function R=f(X,T);R=X;R(2:3)=T;end;A=[1;2;3];B=[9;8];Y=call(f,A,B);',[3,1],[1,9,8],50,64,3,3,result='Y',plan='native-control-v1')
 bad=calc('A=[1;2;3];A(3:1)=[1;2];',want=2);assert bad['code']=='R_NATIVE_ASSIGN_SHAPE' and bad['kernels_started']==0,bad
 bad=calc('A(1)=2;',want=2);assert bad['code']=='R_UNKNOWN_NAME' and [bad['start'],bad['end']]==[0,1],bad
 rows=call(['repl'],b'A=[1;2;3];B=A;\nA(2)=9;\n:describe A\n:describe B\n:get A\n:get B\nA(2)=8;X=1./0;\n:get A\n:quit\n')
 assert rows[2]['variables']['A']['owner']!=rows[3]['variables']['B']['owner'],rows
 assert rows[4]['variables']['A']['bits']==list(map(bits,[1,9,3])) and rows[5]['variables']['B']['bits']==list(map(bits,[1,2,3])),rows
 assert rows[6]['code']=='R_NATIVE_BINARY_NONFINITE' and rows[7]['variables']['A']['bits']==list(map(bits,[1,9,3])),rows
 print('C3c2 public smoke GO')
