"""Independent exact rational MNA equations, no production import/solvers."""
import json
from fractions import Fraction as Q

# Five unknowns [a,b,iV,iC,iL]; KCL, voltage source, C and L constitutive rows.
def solve(rows, rhs):
    a = [[Q(v) for v in row] + [Q(b)] for row,b in zip(rows,rhs)]
    n = len(a)
    for c in range(n):
        p = next((i for i in range(c,n) if a[i][c]),None)
        if p is None:
            raise ValueError("inconsistent or nonunique system")
        a[p],a[c]=a[c],a[p]
        z=a[c][c]
        a[c]=[v/z for v in a[c]]
        for i in range(n):
            if i != c:
                z=a[i][c]
                a[i]=[v-z*w for v,w in zip(a[i],a[c])]
    return [row[-1] for row in a]

def matrix(c,l):
    return [[0,0,1,1,1],[0,1,0,-1,0],[1,0,0,0,0],c,l]
def storage(x):
    a,b,_,_,il=x
    return a-b,il
def physical(x,u,i):
    a,b,iv,ic,il=x
    c,l=storage(x)
    out=[-u*iv+b*i,b*b,c*ic,a*il,c*c/2,l*l/2]
    assert out[0]==sum(out[1:4])
    return out
je=matrix([1,-1,0,0,0],[0,0,0,0,1])
def event(old,u,i):
    return solve(je,[0,i,u,*storage(old)])
def be(old,u,i):
    c,l=storage(old)
    # iC = (a-b) - oldC; a = iL - oldL.
    return solve(matrix([1,-1,0,-1,0],[1,0,0,0,-1]),[0,i,u,c,-l])
def bdf(prev,older,u,i):
    c,l=storage(prev); co,lo=storage(older)
    # 3*y - 4*y_n + y_(n-1) = 2*rate, h=1
    return solve(matrix([3,-3,0,-2,0],[2,0,0,0,-3]),[0,i,u,4*c-co,-4*l+lo])

initial=solve(je,[0,0,2,0,0])
prior=be(initial,2,0)
right_u,right_i=(Q(2)+Q(4))/2,(Q(-1)+Q(3))/2
ev=event(prior,right_u,right_i)
be2=be(ev,4,3)
bdf3=bdf(be2,ev,4,3)
rhs=[0,right_i,right_u,*storage(prior)]
f=[sum(j*x for j,x in zip(row,prior))-r for row,r in zip(je,rhs)]
assert storage(prior)==storage(ev)
assert je[2]==[1,0,0,0,0] and je[3]==[1,-1,0,0,0]
assert prior==[2,1,-3,1,2] and ev==[3,2,-3,1,2]
assert be2==[4,3,-6,0,6] and bdf3==[4,3,-10,0,10]
assert f==[0,-1,-1,0,0]
# Incompatible parallel ideal V/C: v=2 AND v=1. Elimination yields 0=1.
assert Q(2)-Q(1)==1
data=dict(initial=initial,prior=prior,event=ev,be_restart=be2,bdf_restart=bdf3,
          event_j=je,event_f_at_prior=f,prior_physical=physical(prior,2,0),
          event_physical=physical(ev,right_u,right_i),
          be_physical=physical(be2,4,3),bdf_physical=physical(bdf3,4,3),
          incompatible=dict(authentic_prior=[1,-1,0],old_c=1,right_v=2,row_difference=1))
def encode(x):
    if isinstance(x,Q): return str(x)
    if isinstance(x,list): return [encode(y) for y in x]
    if isinstance(x,dict): return {k:encode(y) for k,y in x.items()}
    return x
print(json.dumps(encode(data),indent=2,sort_keys=True))
