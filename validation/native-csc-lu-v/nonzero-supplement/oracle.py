"""Exact independent rational reference for the new one-state nonzero-residual regression."""
from fractions import Fraction as Q
import json, struct
x = Q(6004799503160661,2**54)
xword = struct.unpack(">Q",struct.pack(">d",float(Q(1,3))))[0]
assert xword == 0x3fd5555555555555 and Q(float(Q(1,3))) == x
ax=3*x
assert ax == 1-Q(1,2**54)
assert float(ax)==1
d=1-ax
den=1+abs(ax)
ratio=d/den
assert ratio==Q(1,2**55-1)
lower=Q(1,2**55)
upper=Q(1,2**54)
assert 0<lower<ratio<upper
print(json.dumps({"A":3,"b":1,"xword":hex(xword),"x":str(x),"exact_ax":str(ax),"exact_defect":str(d),"exact_denominator":str(den),"ratio":str(ratio),"rounded_ax":1,"rounded_ratio":0,"exact_refuses":[0,str(lower)],"exact_accepts":str(upper)},indent=2))
