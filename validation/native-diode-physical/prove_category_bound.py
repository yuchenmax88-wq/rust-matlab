"""Independent exact represented stamp oracle against proposed compensation.
Not candidate execution; no replacement for actual Rust resource/physical gate.
"""
from fractions import Fraction as F
from struct import unpack
from math import nextafter, inf
def raw(n): return unpack('>d',n.to_bytes(8,'big'))[0]
def fast(a,b):
    if abs(a)<abs(b): a,b=b,a
    q=a+b
    return q,b-(q-a)
def up(a,b):
    q,r=fast(a,b)
    return nextafter(q,inf) if r>0 else q
def acc(xs,comp):
    hi=lo=bound=0.
    exact=F(0)
    for v in xs:
        exact+=F(v)
        hi,r=fast(hi,v)
        if comp: lo,r=fast(lo,r)
        bound=up(bound,abs(r))
        assert abs(exact-F(hi)-F(lo))<=F(bound)
    if comp:
        hi,r=fast(hi,lo)
        bound=up(bound,abs(r))
    assert abs(exact-F(hi))<=F(bound)
    return hi,bound,exact
N=100_000
words=[0x3fb122d78f0fa062,0x3fb0000000000000,0x3f722d78f0fa061a]
p=list(map(raw,words))
scale=sum(F(x)*N for x in p)
threshold=F(64,2**52)*scale
for comp in [False,True]:
    vals=[acc([v]*N,comp) for v in p]
    centers=[v[0] for v in vals]; errors=[v[1] for v in vals]
    balance=F(centers[0])-F(centers[1])-F(centers[2])
    bound=abs(balance)+sum(map(F,errors))
    assert (bound<=threshold)==comp
    print('compensated',comp,'bound',float(bound),'threshold',float(threshold),
          'actual represented defect',float(vals[0][2]-vals[1][2]-vals[2][2]))
# Reordered signs, difficult tail cancellation, extreme magnitudes and subnormal exact grid.
for xs in [[1.,2**-53,2**-106,-1.,-2**-53],
           [2.**900,2.**-900,-2.**900,2.**-900],
           [2.**-1074,-2.**-1074,2.**-1074],
           [1.,2**-54,-1.]*1000]:
    acc(xs,True)
