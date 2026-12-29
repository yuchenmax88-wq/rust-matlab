#!/usr/bin/env python3
"""Public C3c1 small independently derived values/resource smoke."""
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
 def calc(s,*flags,want=0):
  p.write_bytes(s.encode('ascii'));return call(['calc',str(p),'--result','Y',*flags],want=want)[0]
 def good(s,shape,values,work,res,alloc,k,v,m):
  j=calc(s,'--work-credits',str(work),'--resident-bytes',str(res),'--payload-bytes','0');r=j['receipt'];y=j['variables']['Y']
  assert j['plan']=='native-array-v1' and y['shape']==shape and y['bits']==list(map(bits,values)),j
  assert (r['work_spent'],r['resident_peak_bytes'],r['accepted_allocations'],r['kernels_started'],r['view_calls'],r['materialize_calls'],r['payload_spent'])==(work,res,alloc,k,v,m,0),j
 a='A=[1,2,3;4,5,6];'
 good(a+'Y=A(:,2);',[2,1],[2,5],24,48,1,2,1,0)
 good(a+'Y=A(:);',[6,1],[1,4,2,5,3,6],24,48,1,2,1,0)
 good(a+'T=nd_permute(A,2,1);Y=T(:);',[6,1],[1,2,3,4,5,6],54,96,2,3,1,1)
 good('A=[1,2,3];Y=A(end:-2:1);',[2,1],[3,1],15,24,1,2,1,0)
 good('A=zeros_f64(2,0);Y=A(1:end);',[0,1],[],0,0,1,2,1,0)
 # Full rank3/rank8 index records exceeded the former fixed seal scratch.
 for rank in (3,8):
  axes=','.join(['1']*rank)
  good(f'A=ones_f64({axes});Y=A({axes});',[1]*rank,[1],2,8,1,2,1,0)
 for s,c in [(a+'Y=A(-1);','R_NATIVE_INDEX_LITERAL'),(a+'Y=A(0);','R_ND_INDEX'),(a+'Y=A(1:0:3);','R_NATIVE_INDEX_STEP'),(a+'Y=A(1,1,1);','R_NATIVE_INDEX_ARITY')]:
  j=calc(s,want=2);assert j['code']==c and j['kernels_started']==0,j
 out=root/'out.nvdense'
 j=calc(a+'Y=A(:,2);','--output',str(out),'--disk-bytes','1024','--payload-bytes','1024',want=2)
 assert j['code']=='R_ND_MATERIALIZE_REQUIRED' and j['stage']=='compile' and not out.exists(),j
 rows=call(['repl'],(a+'\nY=A(:,2);\n:describe A\n:describe Y\n:get Y\n:quit\n').encode())
 assert rows[2]['variables']['A']['owner']==rows[3]['variables']['Y']['owner']
 assert rows[3]['variables']['Y']['kind']=='dense-view' and rows[4]['variables']['Y']['bits']==[bits(2),bits(5)] and rows[4]['receipt']['operation_work_spent']==6,rows
 print('C3c1 public smoke GO')
