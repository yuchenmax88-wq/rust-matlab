"""Freeze serial IEEE witness bits and independently verify exact Fraction error bound.
Inputs and output order: column-major raw binary64. No product invocation.
"""
from fractions import Fraction as Q
import math, struct
from pathlib import Path

def bits(x): return struct.pack('>d', x).hex()
def vector(xs): return ','.join(map(bits,xs))
u=Q(1,2**53); eta=Q(1,2**1075)
z=math.ldexp(1.,-1074); maxf=float.fromhex('0x1.fffffffffffffp1023')
cases=[
('decimal',1,2,1,[.1,.2],[.3,.4],True),
('lost_one',1,3,1,[1e16,1.,-1e16],[1.,1.,1.],True),
('exact_cancel',1,2,1,[1.,-1.],[1.,1.],True),
('non_fma',1,2,1,[-1.,1.+2**-27],[1.,1.-2**-27],True),
('broad',2,1,2,[2.**400,2.**-400],[2.**200,2.**-200],True),
('underflow_half',1,1,1,[z],[.5],True),
('underflow_tie',1,1,1,[z],[1.5],True),
('underflow_075',1,1,1,[z],[.75],True),
('negative_half',1,1,1,[-z],[.5],True),
('minimum_normal_edge',1,2,1,[2.**-1022,-z],[1.,1.],True),
('negative_zero',1,1,1,[-0.],[1.],True),
('max',1,1,1,[maxf],[1.],True),
('finite_not_exact_range',1,2,1,[maxf,2.**969],[1.,1.],True),
('overflow_product',1,1,1,[maxf],[2.],False),
('overflow_sum',1,2,1,[maxf,maxf],[1.,1.],False),
('overflow_then_cancel',1,4,1,[maxf,maxf,-maxf,-maxf],[1.,1.,1.,1.],False),
('late_failure',2,1,2,[1.,maxf],[1.,2.],False),
]
# Deterministic all-tile tails; column-major, non-dyadic decimals in real binary64.
m,k,n=17,33,35
a=[((i*39+j*13)%71-35)/7. for j in range(k) for i in range(m)]
b=[((i*23+j*7)%67-33)/11. for j in range(n) for i in range(k)]
cases.append(('tile_tail',m,k,n,a,b,True))
lines=[]; accepted=lanes=0
for name,m,k,n,a,b,accept in cases:
    output=[]
    for j in range(n):
        for i in range(m):
            acc=0.; exact=Q(0); scale=Q(0)
            for t in range(k):
                x,y=a[t*m+i],b[j*k+t]
                term=Q.from_float(x)*Q.from_float(y)
                exact+=term; scale+=abs(term)
                product=x*y
                acc=acc+product
            if math.isfinite(acc):
                err=abs(Q.from_float(acc)-exact)
                assert err<=4*k*u*scale+4*k*eta,(name,i,j,err)
                output.append(0. if acc==0 else acc)
            else: output.append(acc)
    assert all(map(math.isfinite,output))==accept,name
    if accept: accepted+=1; lanes+=len(output)
    lines.append('\t'.join((name,str(m),str(k),str(n),vector(a),vector(b),vector(output) if accept else 'NONFINITE')))
Path(__file__).with_name('ordinary.tsv').write_text('\n'.join(lines)+'\n')
print(f'frozen cases={len(cases)} accepted={accepted} exact-bound lanes={lanes}')
