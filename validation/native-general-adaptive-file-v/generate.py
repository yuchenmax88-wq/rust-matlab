"""Deterministic editable Text7 RL carrier. Streams sections, no large array."""
from pathlib import Path
import argparse,hashlib
def generate(path,m):
 assert m>=1
 rail=2*m; n=rail+1; dev=6*m+3
 with path.open('w',encoding='ascii',newline='\n') as f:
  f.write(f'NVMNATEXT7 {n} {dev} {dev+1} 1 4 {n+2}\n[topology]\n')
  for i in range(m):
   b=2*i;c=b+1
   f.write(f'G {b} gnd\nG {c} gnd\nVCCS {b} gnd {c} gnd\nVCCS {c} gnd {b} gnd\nVCCS {b} gnd {rail} gnd\nVCCS {c} gnd {rail} gnd\n')
  f.write(f'V {rail} gnd\nR {rail} gnd\nL {rail} gnd\n[parameters]\n')
  for i in range(m):
   for k,v in enumerate([1,1,2,1,-3,-2]):f.write(f'{6*i+k} {v} S\n')
  f.write(f'{6*m} 1 V\n{6*m+1} 1 ohm\n{6*m+2} 1 H 1 A\n[driven]\n{6*m}\n[knots]\n0 s 0.5 s 1 s 2 s\n[amplitudes]\n1 V 5 V 1 V 1 V\n[guess]\n')
  for _ in range(n):f.write('1 V\n')
  f.write('-2 A\n1 A\n[end]\n')
 h=hashlib.sha256()
 with path.open('rb') as f:
  for b in iter(lambda:f.read(65536),b''):h.update(b)
 return dict(m=m,nodes=n,unknowns=n+2,devices=dev,params=dev+1,bytes=path.stat().st_size,sha256=h.hexdigest())
if __name__=='__main__':
 a=argparse.ArgumentParser();a.add_argument('path',type=Path);a.add_argument('--m',type=int,default=1);x=a.parse_args();print(generate(x.path,x.m))
