"""Source-free represented-sample guard references (not continuous root proofs)."""
from fractions import Fraction as F
import json
from pathlib import Path
def step(t0,h,v0,vm,vf,i0):
 v0,vm,vf,i0,h,t0=map(F,[v0,vm,vf,i0,h,t0])
 m=i0+h/2*vm;f=m+h/2*vf;c=i0+h*vf
 x=lambda v,i:[v,-v-i,i]
 return dict(times=[t0,t0+h/2,t0+h],states=[x(v0,i0),x(vm,m),x(vf,f)],coarse=x(vf,c),error=abs(f-c))
def crossing(trial,index,threshold,rising):
 threshold=F(threshold)
 xs=[s[index] for s in trial['states']]
 for i,(a,b) in enumerate(zip(xs,xs[1:])):
  if (a<threshold<=b) if rising else (a>threshold>=b):
   return dict(half=i,lower_time=trial['times'][i],upper_time=trial['times'][i+1],lower_value=a,upper_value=b)
 return None
def main():
 cases={
 'pulse_up':step(0,F(1,2),1,3,5,1),
 'pulse_down':step(F(1,2),F(1,2),5,3,1,3),
 'interior_branch':step(0,1,F(7,2),F(5,2),F(3,2),1),
 'manual_hit':step(0,F(1,4),1,2,3,1),
 'rejected_ramp':step(0,1,1,3,5,1)
 }
 checks={
 'pulse_up':[(0,2,True),(0,4,True),(0,3,True),(0,5,True),(0,1,True),(0,4,False)],
 'pulse_down':[(0,4,False),(0,2,False),(0,1,False),(0,5,False),(0,2,True)],
 'interior_branch':[(1,F(-37,8),False),(1,F(-37,8),True),(1,F(-19,4),False),(1,F(-19,4),True),(1,F(-9,2),False),(1,F(-9,2),True)],
 'manual_hit':[(0,3,True)],
 'rejected_ramp':[(0,3,True)]
 }
 out={}
 for name,t in cases.items():
  out[name]=dict(trial=t,checks=[dict(index=i,threshold=F(v),rising=r,bracket=crossing(t,i,v,r)) for i,v,r in checks[name]])
 assert out['interior_branch']['trial']['states'][0][1]==out['interior_branch']['trial']['states'][-1][1]==F(-9,2)
 assert out['interior_branch']['checks'][0]['bracket']['half']==0 and out['interior_branch']['checks'][1]['bracket']['half']==1
 assert out['manual_hit']['checks'][0]['bracket']['upper_value']==3
 assert out['rejected_ramp']['trial']['error']==1 # tolerance .5 -> no guard query
 p=Path(__file__).with_name('reference.json');p.write_text(json.dumps(out,default=str,indent=2)+'\n')
 for k,r in out.items():print(k,r['trial']['states'],[(q['threshold'],q['rising'],q['bracket']) for q in r['checks']])
if __name__=='__main__':main()
