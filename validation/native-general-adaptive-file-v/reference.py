"""Exact Fraction discrete RL step-doubling; no product dependency."""
from fractions import Fraction as F
import json
def voltage(t): return 1+8*t if t<=F(1,2) else 9-8*t
def trial(t,i,h):
 m=t+h/2;e=t+h;ic=i+h*voltage(e);im=i+h/2*voltage(m);iff=im+h/2*voltage(e)
 result=[]
 for a,b,dt,tt in [(i,ic,h,e),(i,im,h/2,m),(im,iff,h/2,e)]:
  p=voltage(tt);w=dt*p*b;delta=(b*b-a*a)/2;defect=(b-a)**2/2
  assert w==delta+defect
  result.append(dict(time=tt,h=dt,v=p,iv=-p-b,il=b,storage_work=w,change=delta,defect=defect))
 return result,abs(ic-iff)
steps=[(F(0),F(1),F(1,2)),(F(0),F(1),F(1,4)),(F(1,4),F(13,8),F(1,4)),(F(1,2),F(11,4),F(1,2))]
REF=[trial(*s) for s in steps]
assert [d for _,d in REF]==[F(1,2),F(1,8),F(1,8),F(1,2)]
if __name__=='__main__':print(json.dumps(REF,default=str,indent=2))
