"""Independent exact Fraction model, not a product parser or receipt author."""
import json
from fractions import Fraction as Q
n=100000;m=n//2
left=[[Q(2),Q(2)],[Q(1),Q(2)]]
right=[[Q(1),Q(2)],[Q(1),Q(1)]]
def det(a):return a[0][0]*a[1][1]-a[0][1]*a[1][0]
assert det(left)==2 and det(right)==-1
small=[dict(time=t,tag=tag,program=p,x=x,rhs=[sum(v*x for v in row) for row in (left if p==0 else right)]) for t,tag,p,x in zip([0,1,1,2,2,3,4],[0,1,3,1,3,1,2],[0,0,1,1,2,2,2],[0,0,0,2,3,3,3])]
uncertified_left=[[Q(4),Q(3)],[Q(1),Q(1)]];uncertified_right=[[Q(3),Q(3)],[Q(1),Q(1)]]
assert det(uncertified_left)==1 and det(uncertified_right)==0
assert uncertified_right[1][1]-uncertified_right[0][1]*Q(1,3)==0
f=Q(float(Q(1,3)))
assert f==Q(6004799503160661,2**54)
ratio=abs(1-3*f)/(1+3*f)
assert ratio==Q(1,2**55-1)
print(json.dumps(dict(small=small,scale=dict(nodes=n,devices=9*m-1,nnz=5*m-1,fill=m-1,capacity=6*m-2,x=[0,0,0,2],obs=4*n,frames=2+4*(3+(n+31)//32),range31_65_frames=2+4*(3+3),last_index_frames=18),uncertified=dict(left=uncertified_left,right=uncertified_right,det_left=det(uncertified_left),det_right=det(uncertified_right)),exact_solve_refusal=dict(delta=f,defect=1-3*f,componentwise=ratio),event_fill=dict(n=4,nnz=9,fill=1,need=10,budget=9,rejected_ordinal=2,prior_states=2)),indent=2,default=str))
