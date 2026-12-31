"""Reference accepted state and attempt sequence from exact discrete BE only.
No product import, no output bytes asserted until wire schema is frozen."""
from fractions import Fraction as F
from pathlib import Path
import json
def sim(knots,values,hmin,h0,hmax,end,atol_a,atol_v=F(1,8),attempts=100,rejects=8):
 knots=list(map(F,knots));values=list(map(F,values));hmin,h,hmax,end,atol_a=map(F,[hmin,h0,hmax,end,atol_a])
 def v(t):
  for k in range(1,len(knots)):
   if knots[k-1]<=t<=knots[k]:return values[k-1]+(values[k]-values[k-1])*(t-knots[k-1])/(knots[k]-knots[k-1])
  raise ValueError(t)
 def x(t,i):return [v(t),-v(t)-i,i]
 t=knots[0];i=F(1);line=1;prev=1;state_index=0;accepted=0;rejected=0;consecutive=0;issued=0;status='Ready';events=[dict(kind='initial',ordinal=0,time=t,values=x(t,i),lineage=1,step_index=0)]
 while status=='Ready':
  cap=min(end,min(k for k in knots if k>t));target=min(cap,t+h);H=target-t
  if H<hmin:
   status='MinStep';events.append(dict(kind='terminal',status=status,time=t,cap=cap,issued=issued));break
  assert H>0;mid=t+H/2
  # Exact discrete step; no analytic future state supplied to solver.
  c=i+H*v(target);m=i+H/2*v(mid);f=m+H/2*v(target)
  delta=abs(f-c);ratio=delta/atol_a
  line+=3;issued+=1;ok=ratio<=1
  act=dict(kind='attempt',attempt=issued,start=t,target=target,cap=cap,mid=mid,h=H,coarse=x(target,c),midpoint=x(mid,m),final=x(target,f),difference=[0,delta,delta],ratio=ratio,accepted=ok,coarse_lineage=line-2,mid_lineage=line-1,fine_lineage=line,prior=prev)
  if ok:
   accepted+=1;consecutive=0
   h=min(hmax,H*2) if ratio<=F(1,4) else H
   status='Finished' if target==end else ('AttemptLimit' if issued>=attempts else 'Ready')
   act.update(status=status,next_h=h)
   events.append(act)
   events.extend([dict(kind='state',macro=accepted,role='midpoint',ordinal=state_index+1,time=mid,values=x(mid,m),lineage=line-1,predecessor=prev,step_index=state_index+1),dict(kind='state',macro=accepted,role='final',ordinal=state_index+2,time=target,values=x(target,f),lineage=line,predecessor=line-1,step_index=state_index+2)])
   state_index+=2;t=target;i=f;prev=line
  else:
   rejected+=1;consecutive+=1
   next_h=max(hmin,H/2)
   status='MinStep' if next_h>=H else ('RejectLimit' if consecutive>=rejects else ('AttemptLimit' if issued>=attempts else 'Ready'))
   h=next_h;act.update(status=status,next_h=h)
   events.append(act)
 return dict(events=events,status=status,issued=issued,accepted=accepted,rejected=rejected,states=state_index+1,final_time=t,final_values=x(t,i))
def main():
 out={}
 out['pulse']=sim([0,F(1,2),1,2],[1,5,1,1],F(1,8),2,2,2,F(3,4))
 out['ramp_reject']=sim([0,1,3],[1,5,F(11,2)],F(1,8),1,1,3,F(1,2))
 out['prefix_estimator_minstep']=sim([0,F(1,2),1],[1,1,5],F(1,2),F(1,2),F(1,2),1,F(1,4))
 out['prefix_short_knot']=sim([0,F(1,2),F(9,16),1],[1,1,1,1],F(1,8),F(1,2),1,1,F(1,4))
 assert out['pulse']['states']==9 and out['pulse']['final_values']==[F(1),F(-6),F(5)]
 assert out['ramp_reject']['states']==11 and out['ramp_reject']['rejected']==1 and out['ramp_reject']['final_values']==[F(11,2),F(-659,32),F(483,32)]
 for k in ('prefix_estimator_minstep','prefix_short_knot'):
  assert out[k]['states']==3 and out[k]['status']=='MinStep' and out[k]['final_values']==[F(1),F(-5,2),F(3,2)]
 assert out['prefix_estimator_minstep']['issued']==2 and out['prefix_estimator_minstep']['rejected']==1
 assert out['prefix_short_knot']['issued']==1 and out['prefix_short_knot']['rejected']==0
 p=Path(__file__).with_name('reference.json');p.write_text(json.dumps(out,default=str,indent=2)+'\n')
 for k,r in out.items():print(k,r['status'],r['issued'],r['accepted'],r['rejected'],r['states'],r['final_time'],r['final_values'])
if __name__=='__main__':main()
