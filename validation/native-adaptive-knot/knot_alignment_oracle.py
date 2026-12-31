"""Source-free discrete BE PWL kink reference; not continuum LTE proof."""
from fractions import Fraction as F
from decimal import Decimal as D,getcontext
import json
from pathlib import Path
getcontext().prec=120
TIMES=list(map(F,[0,F(1,2),1,2]))
def voltage(t,small=False):
 vs=[F(1),F(5),F(1),F(1)] if not small else [F(1,4),F(1,2),F(1,4),F(1,4)]
 for j in range(1,len(TIMES)):
  a,b=TIMES[j-1],TIMES[j]
  if a<=t<=b:return vs[j-1]+(vs[j]-vs[j-1])*(t-a)/(b-a)
 raise ValueError(t)
def to_decimal(q):return D(q.numerator)/D(q.denominator)
def current(v,il,small):
 if not small:return -v-il
 d=to_decimal(v);return -d-to_decimal(il)-(d.exp()-1)/16
def trial(t,il,target,small=False):
 h=target-t;mid=t+h/2
 vm=voltage(mid,small);ve=voltage(target,small)
 ic=il+h*ve;im=il+h/2*vm;iff=im+h/2*ve
 state=lambda v,i:[v,current(v,i,small),i]
 c,m,f=state(ve,ic),state(vm,im),state(ve,iff)
 diff=abs(iff-ic)
 # At common target, identical v and diode law -> only L history difference.
 assert abs(abs(current(ve,ic,small)-current(ve,iff,small))-(to_decimal(diff) if small else diff)) <= (D('1e-110') if small else F(0))
 return dict(t=t,target=target,h=h,mid=mid,coarse=c,midpoint=m,fine=f,difference=[0,diff,diff])
def controller(end,small=False,t0=F(0),initial_h=F(2),hmin=F(1,8)):
 t=t0;i=F(1);h=initial_h;rows=[];tol=F(1,16) if small else F(3,4)
 while t<end:
  k=min(k for k in TIMES if k>t)
  target=min(t+h,end,k)
  if target-t<hmin:
   rows.append(dict(t=t,knot=k,target=target,stop='MinStep'));break
  r=trial(t,i,target,small)
  err=r['difference'][1];r.update(knot=k,nominal=min(t+h,end),ratio=err/tol,accepted=err<=tol)
  rows.append(r)
  if err>tol:
   new=max(hmin,r['h']/2)
   if new>=r['h']:break
   h=new;continue
  t=target;i=r['fine'][2]
  h=min(initial_h,2*r['h']) if err/tol<=F(1,4) else r['h']
 return rows
def main():
 out={}
 out['unaligned_no_pulse_seen']=trial(F(0),F(1),F(2))
 assert out['unaligned_no_pulse_seen']['difference']==[0,0,0]
 out['aligned']=controller(F(2))
 assert [r['target'] for r in out['aligned']]==[F(1,2),F(1),F(3,2),F(2)]
 assert out['aligned'][-1]['fine']==[F(1),F(-6),F(5)]
 out['end_before_knot']=controller(F(3,8));assert out['end_before_knot'][-1]['fine'][0]==4
 out['end_exact_knot']=controller(F(1,2));assert len(out['end_exact_knot'])==1
 out['start_inside_segment']=controller(F(2),t0=F(1,8))
 out['diode_aligned']=controller(F(2),True)
 out['diode_unaligned']=trial(F(0),F(1),F(2),True)
 assert out['diode_unaligned']['difference']==[0,0,0]
 p=Path(__file__).with_name('reference.json');p.write_text(json.dumps(out,default=str,indent=2)+'\n')
 for name,rows in out.items():
  if not isinstance(rows,list):rows=[rows]
  print(name,[(r['target'],r.get('ratio'),r.get('fine'),r.get('stop')) for r in rows])
if __name__=='__main__':main()
