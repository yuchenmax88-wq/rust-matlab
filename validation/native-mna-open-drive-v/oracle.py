"""Independent represented binary64/Fraction fixture math, no product imports."""
from fractions import Fraction as F
from struct import pack,unpack
import json

def bits(x): return unpack(">Q",pack(">d",float(x)))[0]
def mid(a,b):
    q=(F(a)+F(b))/2
    if q==0: return -0.0 if bits(a)==bits(-0.0)==bits(b) else 0.0
    return float(q)
rows=[[-2.,2.,-0.],[0.,0.,-0.],[2.,-2.,0.],[4.,-4.,2.]]
mids=[[mid(a,b) for a,b in zip(x,y)] for x,y in zip(rows,rows[1:])]
assert [list(map(bits,r)) for r in mids]==[list(map(bits,r)) for r in [[-1.,1.,-0.],[1.,-1.,0.],[3.,-3.,1.]]]
m=F(1,2**1074)
assert m/2>0 and float(m/2)==0
assert float((2*m)/2)==float(m)
scale=[[-0.,-0.,0.,2.],[-0.,0.,2.,4.],[-0.,0.,4.,6.]]
sm=[[mid(a,b) for a,b in zip(x,y)] for x,y in zip(scale,scale[1:])]
assert [list(map(bits,r)) for r in sm]==[list(map(bits,r)) for r in [[-0.,0.,1.,3.],[-0.,0.,3.,5.]]]
# Genuine old scalar G=1, injected I=2 at every old V2 row, then right G=2.
# No storage: F=G*v-I, J=G, Psrc=I*v, Pr=G*v^2. Event has no elapsed energy.
state=[]
for t,h,g in [(0,None,F(1)),(1,1,F(1)),(2,1,F(1)),(2,None,F(2))]:
    v=F(2)/g; assert g*v-2==0
    assert 2*v==g*v*v
    state.append(dict(t=t,h=h,G=str(g),V=str(v),source=str(2*v),resistor=str(g*v*v)))
# Genuine diagnostic R fixture: effective G0 bypasses subtraction and
# current arithmetic even when represented Vdiff would overflow; no voltage
# dependence, no stamp, both disconnected nodes floating. Positive override
# at grounded x0 gives J=2, referenced, current/power=0, base raw signed zero.
report=dict(exact_rows_bits=[list(map(bits,r)) for r in rows],midpoint_rows_bits=[list(map(bits,r)) for r in mids],positive_half_minsub=str(m/2),half_minsub_rounds_zero=True,scale_size=100000,scale_period=4,scale_midpoint_bits=[list(map(bits,r)) for r in sm],old_v2_lineages=state,diagnostic=dict(open_zero={'F':[0,0],'J_nnz':0,'floating':True,'open_devices':1,'power':0},positive_override={'F':[0],'J':[2],'floating':False,'open_devices':0,'power':0}))
print(json.dumps(report,ensure_ascii=False,indent=2))
