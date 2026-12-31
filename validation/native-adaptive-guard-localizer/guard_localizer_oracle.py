from fractions import Fraction as F
import json
from pathlib import Path

def trajectory(targets, coordinate, threshold):
 t=F(0); x=[F(1),F(-2),F(1)]; out=[]
 for T in map(F,targets):
  H=T-t; m=t+H/2; vm=1+8*m; vf=1+8*T
  im=x[2]+H/2*vm; fi=im+H/2*vf; ci=x[2]+H*vf
  states=[x,[vm,-vm-im,im],[vf,-vf-fi,fi]]
  j=next((j for j in range(2) if states[j][coordinate]<threshold<=states[j+1][coordinate]),None)
  out.append(dict(times=[t,m,T],states=states,coarse=[vf,-vf-ci,ci],error=abs(ci-fi),crossing=j,width=(H/2 if j is not None else None)))
  if j is None:t=T;x=states[-1]
 return out
v=trajectory(['1/2','1/4','1/8','1/16','1/8'],0,F(2))
a=trajectory(['1/2','1/4','1/2'],2,F(23,8))
assert [q['crossing'] for q in v]==[0,0,1,None,1]
assert [q['crossing'] for q in a]==[1,None,None]
assert v[-1]['width']==F(1,32) and a[-1]['states'][-1][2]==F(11,4)
Path(__file__).with_name('reference.json').write_text(json.dumps(dict(v=v,a=a),default=str,indent=2)+'\n')
