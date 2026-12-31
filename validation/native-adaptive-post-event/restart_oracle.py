"""Exact Fraction reference for explicit fresh adaptive segment after Event."""
from fractions import Fraction as Q
import json
def state(v,i):return [Q(v),-Q(v)-Q(i),Q(i)]
def be(x,h,v):return state(v,x[2]+h*v)
def phys(old,new,h):
    v,iv,i=new
    return dict(source_w=-v*iv,resistor_w=v*v,inductor_w=v*i,stored=i*i/2,
        source_work=h*(-v*iv),resistor_work=h*v*v,delta=(i*i-old[2]**2)/2,damping=(i-old[2])**2/2)
def trial(old,t,h,v):
    mid=be(old,h/2,v(t+h/2)); fine=be(mid,h/2,v(t+h)); coarse=be(old,h,v(t+h))
    return dict(times=[t,t+h/2,t+h],states=[coarse,mid,fine],physical=[phys(old,coarse,h),phys(old,mid,h/2),phys(mid,fine,h/2)],difference=abs(coarse[2]-fine[2]))
event=state(3,Q(39,32)); t=Q(1,8)
first=trial(event,t,Q(1,8),lambda t:Q(3))
second=trial(first['states'][2],Q(1,4),Q(1,8),lambda t:Q(3))
ramp=lambda t:1+16*t
bad=trial(event,t,Q(1,8),ramp)
retry=trial(event,t,Q(1,16),ramp)
assert bad['difference']==Q(1,16)
assert retry['difference']==Q(1,64)
assert first['states'][1][2] < Q(3,2) <= first['states'][2][2]
assert second['states'][1][2] < Q(15,8) <= second['states'][2][2]
assert retry['states'][1][2] < Q(23,16) <= retry['states'][2][2]
event2=state(4,second['states'][2][2]); be2=be(event2,Q(1,8),Q(4))
bdf2=state(4,(2*Q(1,8)*4+4*be2[2]-event2[2])/3)
assert event2==[4,-Q(191,32),Q(63,32)]
assert be2==[4,-Q(207,32),Q(79,32)] and bdf2==[4,-Q(223,32),Q(95,32)]
data=dict(event=event,clear_first=first,clear_second=second,rejected=bad,retry=retry,event2=event2,be2=be2,bdf2=bdf2)
def enc(x):
 if isinstance(x,Q):return str(x)
 if isinstance(x,list):return [enc(y) for y in x]
 if isinstance(x,dict):return {k:enc(y) for k,y in x.items()}
 return x
print(json.dumps(enc(data),indent=2,sort_keys=True))
