"""Independent exact discrete one-action roster reference; no engine import."""
import json
from fractions import Fraction as F
def state(v,i):return [F(v),-F(v)-F(i),F(i)]
def be(prior,h,v):return state(v,prior[2]+h*v)
def physical(x):
 v,iv,il=x
 return dict(source=-v*iv,resistor=v*v,inductor=v*il,stored=il*il/2)
h=F(1,16)
init=state(1,1)
m0=be(init,h,F(3,2));f0=be(m0,h,2)
e1=state(3,f0[2]);m1=be(e1,h,3);f1=be(m1,h,3)
e2=state(4,f1[2]);m2=be(e2,h,4);f2=be(m2,h,4)
e3=state(5,f2[2])
assert e1==[3,-F(135,32),F(39,32)]
assert e2==[4,-F(179,32),F(51,32)]
assert e3==[5,-F(227,32),F(67,32)]
equal=state(3,f1[2]); assert equal==f1
events=[e1,e2,e3,equal]
d=dict(initial=init,first_mid=m0,first_fine=f0,event1=e1,mid1=m1,fine1=f1,event2=e2,mid2=m2,fine2=f2,event3=e3,equal_event2=equal,
       physical=[physical(e) for e in events],times=[F(1,8),F(1,4),F(3,8)],
       expected_ordinal_for_two=[0,1,1,2],expected_ordinal_for_three=[0,1,1,2,2,3],
       conflict=dict(initial=[1,1,-1,0],mid=[1,F(3,2),-1,0],fine=[1,2,-1,0],bad_right_v=2,retained_c_v=1))
def enc(x):
 if isinstance(x,F):return str(x)
 if isinstance(x,list):return [enc(y) for y in x]
 if isinstance(x,dict):return {k:enc(y) for k,y in x.items()}
 return x
print(json.dumps(enc(d),indent=2,sort_keys=True))
