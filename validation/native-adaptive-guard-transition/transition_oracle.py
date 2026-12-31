"""Exact Fraction independent V/R/L and V||C transition references."""
from fractions import Fraction as F
import json
def state(v,i):return [F(v),-F(v)-F(i),F(i)]
def be(x,h,v):return state(v,x[2]+h*v)
def power(x):
    v,iv,i=x
    return dict(source=-v*iv,resistor=v*v,inductor=v*i,storage=i*i/2)
initial=state(1,1)
mid=be(initial,F(1,16),F(3,2))
fine=be(mid,F(1,16),2)
event=state(3,fine[2])
m1=be(event,F(1,16),3)
f1=be(m1,F(1,16),3)
event2=state(4,f1[2])
assert fine==[2,-F(103,32),F(39,32)]
assert event==[3,-F(135,32),F(39,32)]
assert m1==[3,-F(141,32),F(45,32)] and f1==[3,-F(147,32),F(51,32)]
assert event2==[4,-F(179,32),F(51,32)]
assert power(event2)['source']==F(179,8)
assert event[2]==fine[2] and event2[2]==f1[2]
# Independent b guard changes; grounded ideal V and C in parallel on a.
# Left a=1, C current=0; new ideal voltage 2 contradicts a_previous=1.
conflict=dict(initial=[1,1,-1,0],mid=[1,F(3,2),-1,0],fine=[1,2,-1,0],
              right_bad_v=2,retained_c_v=1,good_event=[1,2,-1,0],good_power=5,good_storage=F(1,2))
d=dict(initial=initial,mid=mid,fine=fine,event=event,event_physical=power(event),fresh_mid=m1,
       fresh_fine=f1,second_event=event2,second_event_physical=power(event2),conflict=conflict)
def enc(x):
 if isinstance(x,F):return str(x)
 if isinstance(x,list):return [enc(y) for y in x]
 if isinstance(x,dict):return {k:enc(y) for k,y in x.items()}
 return x
print(json.dumps(enc(d),indent=2,sort_keys=True))
