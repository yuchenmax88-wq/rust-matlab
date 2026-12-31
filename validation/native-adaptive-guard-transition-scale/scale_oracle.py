"""Independent integer/Fraction design of the connected 100k-node circuit."""
from fractions import Fraction as F
import json
N=100_000
HIGH=54_048
q=[2 if i<HIGH else 1 for i in range(N)]
offset=[1 if i%2==0 else 0 for i in range(N)]
# Conductances expressed in units of 1/8 S. Parallel real resistor
# records realize every set bit as a power-of-two physical resistor.
g=[2 if i in (HIGH-1,N-1) else (7 if i%2==0 else 1) if i<HIGH-1 else 4 for i in range(N)]
sh=[16-g[i-1]-g[i] for i in range(N)]
assert all(0<x<=16 for x in sh)
assert sum(a*a for a in q)==512**2
assert all(16*q[i]-g[i-1]*q[i-1]-g[i]*q[(i+1)%N]==8*q[i] for i in range(N))
assert all(q[i]==q[i+1] for i in range(0,N,2))
nr=sum(x.bit_count() for x in g)+sum(x.bit_count() for x in sh)
def case(s2):
    # x2=twice actual voltage; drive16=16 times actual current.
    x2=[2*a+s2*b for a,b in zip(offset,q)]
    drive16=[16*x2[i]-g[i-1]*x2[i-1]-g[i]*x2[(i+1)%N] for i in range(N)]
    r32=sum(sh[i]*x2[i]**2+g[i]*(x2[i]-x2[(i+1)%N])**2 for i in range(N))
    p32=sum(a*b for a,b in zip(x2,drive16))
    assert r32==p32
    return dict(scale=str(F(s2,2)),resistor_w=str(F(r32,32)),source_w=str(F(p32,32)),capacitor_j=str(F(N,4)),guard_v=str(F(x2[-1],2)))
base=dict(nodes=N,resistors=nr,capacitors=N//2,independent_sources=N,devices=nr+N//2+N,unknowns=3*N//2,case=[case(i) for i in [2,3,4,6,10]])

# Actual right is constant S3, so Event and every independent fresh
# BE endpoint have the same x, exactly zero C current and delta energy.
assert case(6)['source_w']=='2921440'
transition=dict(event_time='1/8',event=case(6),fresh_mid_time='3/16',fresh_end_time='1/4',
                fresh_mid=case(6),fresh_end=case(6),
                source_work_half_j=str(F(2921440,16)),source_work_coarse_j=str(F(2921440,8)),
                resistor_work_half_j=str(F(2921440,16)),resistor_work_coarse_j=str(F(2921440,8)),
                capacitor_change_j='0',capacitor_damping_j='0')

base["transition"]=transition
print(json.dumps(base,indent=2))
