"""Synthetic exact rational trapezoids, with the separately retained legacy finite guard.
Run from repository root and compare stdout to tests/fixtures/signal-integral-fraction-v1.txt.
The near-MAX boundary is finite nearest-even rounding, not strict mathematical MAX.
The original 204 frozen fixture rows are byte-identical after clarifying that domain.
"""
from fractions import Fraction as F
from math import isfinite
import struct
def bits(v):return struct.pack('>d',v).hex()
def f(b):return struct.unpack('>d',bytes.fromhex(b))[0]
M=f('7fefffffffffffff')
s=f('0000000000000001')
cases=[
("ordinary", [0.,.5,2.], [0.,1.,4.]),
("singleton",[1.],[M]),
("subnormal midpoint",[0.,2.],[s,s]),
("subnormal exact half",[0.,1.],[0.,s]),
("cancellation",[0.,1.,2.,3.],[2.**53,2.**53,-2.**53,-2.**53+2.]),
("time tail",[-2.**53,1.],[1.5,1.5]),
("prefix cancellation tail",[0.,1.,2.,3.,4.],[2.**53,2.**53,2.,-2.**53,-2.**53]),
("strict interval overflow",[0.,2.],[M,M]),
("strict prefix overflow",[0.,1.,2.,3.],[M,M,M,-M]),
("ordinary negative",[-1.,0.,2.],[-1.,-1.,-2.]),
("signed zero",[0.,1.],[-0.,-0.]),
("normal boundary",[0.,1.],[2.**-1022,2.**-1022]),
]
import random
rng=random.Random(4261430)
for i in range(192):
    n=rng.randrange(2,12)
    start=rng.randrange(-20,5)
    t=[float(start)]
    for j in range(n-1):
        t.append(t[-1] + rng.choice([.125,.25,.5,1,2,4]))
    y=[rng.randrange(-2**20,2**20)*2.**rng.randrange(-80,80) for j in range(n)]
    cases.append((f"seeded-{i:03d}", t, y))
for name,t,y in cases:
    a=F(0); reason=None; legacy=0.0
    for t0,t1,y0,y1 in zip(t,t[1:],y,y[1:]):
        area=(F(t1)-F(t0))*(F(y0)+F(y1))/2
        a+=area
        legacy+=(t1-t0)*(0.5*y0+0.5*y1)
        # A rounded finite exact interval and prefix, and the prior guard,
        # are required; a temporary exact nonzero that rounds to zero is OK.
        try:
            finite=isfinite(float(area)) and isfinite(float(a))
        except OverflowError:
            finite=False
        if not finite or not isfinite(legacy): reason='range';break
    if not reason:
        result=float(a)
        reason='underflow' if a!=0 and result==0 else bits(result)
    print(name, ' '.join(bits(x) for x in t), ' '.join(bits(x) for x in y), reason, sep='|')
