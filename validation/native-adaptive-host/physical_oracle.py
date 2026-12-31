"""Independent exact state physical and interval energy, separate diode W/J.
Source-free; no solver output imported."""
from fractions import Fraction as F
from decimal import Decimal as D,getcontext
from pathlib import Path
import json
getcontext().prec=120
P=Path(__file__).resolve().parent
def physical(x,old,h,diode=False):
 V,source,i=map(F,x) if not diode else (D(x[0]),D(x[1]),D(x[2]))
 d=V*(V.exp()-1)/16 if diode else F(0)
 p={'source_delivered_w':-V*source,'resistor_absorbed_w':V*V,'capacitor_absorbed_w':0,'inductor_absorbed_w':V*i,'capacitor_stored_j':0,'inductor_stored_j':i*i/2}
 assert abs(p['source_delivered_w']-p['resistor_absorbed_w']-p['inductor_absorbed_w']-d)<=(D('1e-110') if diode else F(0))
 if diode:p['diode']={'device_count':1,'absorbed_w':d,'interval_work_j':None if old is None else h*d}
 if old is None:p['energy']=None
 else:
  pi=(D(old[2]) if diode else F(old[2]));assert abs((i-pi)/h-V)<=(D('1e-110') if diode else F(0))
  change=(i*i-pi*pi)/2;defect=h*V*i-change
  p['energy']={'kind':'be','source_work_j':h*p['source_delivered_w'],'resistor_work_j':h*p['resistor_absorbed_w'],'capacitor_change_j':0,'inductor_change_j':change,'capacitor_be_damping_j':0,'inductor_be_damping_j':defect}
  assert abs(h*p['source_delivered_w']-h*p['resistor_absorbed_w']-h*d-change-defect)<=(D('1e-110') if diode else F(0))
 return p
def small_diode():
 def v(t):return F(1,4)+t/2 if t<=F(1,2) else (F(3,4)-t/2 if t<=1 else F(1,4))
 def state(t,i):
  vv=D(v(t).numerator)/D(v(t).denominator);ii=D(i.numerator)/D(i.denominator)
  return [str(vv),str(-vv-ii-(vv.exp()-1)/16),str(ii)]
 t=F(0);i=F(1);events=[dict(kind='initial',ordinal=0,time=t,values=state(t,i),lineage=1,step_index=0)]
 for k in range(4):
  h=F(1,2);target=t+h;mid=t+h/2;c=i+h*v(target);m=i+h/2*v(mid);f=m+h/2*v(target);line=1+3*(k+1);prev=1+3*k
  events.append(dict(kind='attempt',attempt=k+1,start=t,target=target,cap=(F(1,2) if k==0 else (F(1) if k==1 else F(2))),mid=mid,h=h,coarse=state(target,c),midpoint=state(mid,m),final=state(target,f),difference=[0,abs(f-c),abs(f-c)],ratio=abs(f-c)/F(1,16),accepted=True,coarse_lineage=line-2,mid_lineage=line-1,fine_lineage=line,prior=prev,status='Finished' if k==3 else 'Ready',next_h=F(1,2) if k<2 else F(1)))
  events.extend([dict(kind='state',macro=k+1,role='midpoint',ordinal=2*k+1,time=mid,values=state(mid,m),lineage=line-1,predecessor=prev,step_index=2*k+1),dict(kind='state',macro=k+1,role='final',ordinal=2*k+2,time=target,values=state(target,f),lineage=line,predecessor=line-1,step_index=2*k+2)])
  t=target;i=f
 return dict(events=events,status='Finished',issued=4,accepted=4,rejected=0,states=9,final_time=t,final_values=state(t,i))
def main():
 data=json.loads((P/'reference.json').read_text());data['diode_pulse']=small_diode()
 for name,r in data.items():
  old=None;oldtime=None;diode=name=='diode_pulse'
  cv=lambda x:D(F(x).numerator)/D(F(x).denominator) if diode else F(x)
  for q in r['events']:
   if q['kind'] in ('initial','state'):
    now=cv(q['time']);q['physical']=physical(q['values'],old,None if old is None else now-oldtime,diode);old=q['values'];oldtime=now
   elif q['kind']=='attempt':
    h=cv(q['h']);q['trial_physical']=[physical(q['coarse'],old,h,diode),physical(q['midpoint'],old,h/2,diode),physical(q['final'],q['midpoint'],h/2,diode)]
 (P/'physical_reference.json').write_text(json.dumps(data,default=str,indent=2)+'\n')
 for n,r in data.items():print(n,r['states'],r['final_values'])
if __name__=='__main__':main()
