"""Independent Text6 carrier generator and exact Fraction expected value references."""
from pathlib import Path
from fractions import Fraction as Q
import json
D=Path(__file__).parent/'fixtures'
def fmt(v):
 v=Q(v)
 return str(v.numerator) if v.denominator==1 else str(float(v))
def carrier(n,multi):
 top=[];param=[];ord=[];units=[];l=[];b=[];row2=[]
 def put(t,value,unit,driven=False):
  k=len(top);top.append(t);param.append(f'{k} {fmt(value)} {unit}')
  if driven:ord.append(k);units.append(unit)
 for r in range(0,n,2):
  put(f'G {r} gnd',1,'S');put(f'G {r+1} gnd',1,'S')
  put(f'VCCS {r} gnd {r+1} gnd',2,'S');put(f'VCCS {r+1} gnd {r} gnd',1,'S')
  if r+2<n:put(f'VCCS {r} gnd {r+2} gnd',Q(1,4),'S')
  for i in [r,r+1]:
   put(f'G {i} gnd',0,'S',True);l.append('1 S');b.append('-0 S' if i%2==0 else '0 S');row2.append(b[-1])
  for i,v in [(r,Q(3)+Q(1,4)*(r+2<n)),(r+1,Q(2))]:
   put(f'I gnd {i}',0,'A',True);l.append('0 A');b.append('0 A');row2.append(f'{fmt(2*v)} A')
 def prog(i,ts,rows):
  return [f'{i} {len(ord)} {len(ts)}','[driven]',' '.join(map(str,ord)),'[knots]',' '.join(f'{fmt(t)} s' for t in ts),'[amplitudes]']+[' '.join(row) for row in rows]
 targets=[0,1,1,2,2,3,4] if multi else [0,1,1,2]
 methods='Initial BE Event BE Event BE BDF2' if multi else 'Initial BE Event BE'
 transitions=['2 1','4 2'] if multi else ['2 1']
 programs=prog(0,[0,4],[l,l])+prog(1,[0,Q(3,2),2,4],[b,b,row2,row2])
 if multi:
  c=[]
  for val in row2:
   num,unit=val.split()
   c.append(f'{fmt(Q(num)*Q(3,2))} A' if unit=='A' else val)
  programs+=prog(2,[0,4],[c,c])
 return '\n'.join([f'NVMNATEXT6 {n} {len(top)} {len(param)} {3 if multi else 2} {len(targets)} {len(transitions)} {n} 0','[topology]',*top,'[parameters]',*param,'[programs]',*programs,'[targets]',' '.join(f'{t} s' for t in targets),'[methods]',methods,'[transitions]',*transitions,'[guess]',' '.join(['0 V']*n),'[end]'])+'\n'
small=carrier(2,True)
(D/'coupled.txt').write_text(small)
(D/'scale_100k.txt').write_text(carrier(100000,False))
(D/'fill4.txt').write_text(carrier(4,False))
for marker in [4,5]:(D/f'marker{marker}.txt').write_text(small.replace('NVMNATEXT6',f'NVMNATEXT{marker}',1))
(D/'extra_eof.txt').write_text(small+'trailing\n')
(D/'missing_end.txt').write_text(small.replace('[end]\n',''))
(D/'wrong_unit.txt').write_text(small.replace('0 1 S','0 1 V',1))
(D/'negative_drive.txt').write_text(small.replace('-0 S','-1 S',1))
(D/'wrong_row.txt').write_text(small.replace('2 1\n4 2\n[guess]','3 1\n4 2\n[guess]'))
m=50000;n=2*m
states=[]
for k,(t,tag,p,x) in enumerate(zip([0,1,1,2,2,3,4],[0,1,3,1,3,1,2],[0,0,1,1,2,2,2],[0,0,0,2,3,3,3])):
 G=1 if p==0 else 0
 A=[[Q(1+G),Q(2)],[Q(1),Q(1+G)]]
 b=[sum(a*x for a in row)for row in A]
 assert (A[0][0]*A[1][1]-A[0][1]*A[1][0])==(2 if p==0 else -1)
 states.append(dict(k=k,time=t,tag=tag,program=p,x=[x,x],b=b,G_W=2*x*x,controlled_W=3*x*x,net_W=2*x*x))
ref={'small':states,'scale':{'nodes':n,'devices':9*m-1,'selected':2*n,'J_nnz':5*m-1,'fill':m-1,'cap':6*m-2,'states':[0,0,0,2],'BE_injection_W':4*(5*m+Q(m-1,4)),'BE_controlled_W':4*(3*m+Q(m-1,4)),'BE_net_W':4*n}}
assert ref['scale']['BE_injection_W']-ref['scale']['BE_controlled_W']==4*n
(Path(__file__).parent/'reference.json').write_text(json.dumps(ref,default=str,indent=2)+'\n')
