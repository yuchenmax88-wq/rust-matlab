"""Exact Fraction reference, independent of production solver or outputs."""
from fractions import Fraction as F
import json
h=F(1,16)
def vl(t):return 1+8*t
def state(v,i):return [v,-v-i,i]
def be(old,t,dt,v):
    return state(v(t),old[2]+dt*v(t))
initial=state(F(1),F(1))
mid=be(initial,h,h,vl)
fine=be(mid,2*h,h,vl)
coarse=be(initial,2*h,2*h,vl)
ev=state(F(3),fine[2])
b1=be(ev,F(1,4),F(1,8),lambda _:F(3))
# (3*i2-4*i1+i0)/(2*h)=v
b2=state(F(3),(2*F(1,8)*3+4*b1[2]-ev[2])/3)
def physics(x):
    v,iv,il=x
    return [-v*iv,v*v,v*il,il*il/2]
assert physics(ev)[0]==physics(ev)[1]+physics(ev)[2]
assert ev[2]==fine[2]
assert b1==[3,-F(147,32),F(51,32)] and b2==[3,-F(159,32),F(63,32)]
# Separate-node guard makes the contradiction baseline exact and sparse.
# Rows a: a+iV+iC=0, b: b-I(t)=0, V: a=1,
# C: iC=(a-old_a)/h. Only b changes at each actual trial.
def conflict_left(t):return [F(1),vl(t),F(-1),F(0)]
assert conflict_left(2*h)==[1,2,-1,0]
# Right V=2 conflicts with Event C continuity a=1; right good V=1.
# Exact KCL good x equals fine. Resistor powers a²+b²=5; source delivery=5.
data=dict(initial=initial,mid=mid,fine=fine,coarse=coarse,event=ev,be_restart=b1,bdf2_restart=b2,
          event_physical=physics(ev),fine_physical=physics(fine),be_physical=physics(b1),bdf_physical=physics(b2),
          contradiction=dict(initial=conflict_left(0),mid=conflict_left(h),fine=conflict_left(2*h),
                             right_voltage_bad=2,retained_capacitor_voltage=1,good_event=conflict_left(2*h),
                             good_power=5,good_storage=F(1,2)))
def enc(x):
    if isinstance(x,F):return str(x)
    if isinstance(x,list):return [enc(y) for y in x]
    if isinstance(x,dict):return {k:enc(y) for k,y in x.items()}
    return x
print(json.dumps(enc(data),indent=2,sort_keys=True))
