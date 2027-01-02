"""Independent rational reference, no project imports."""
from fractions import Fraction as F
import json
def rc_step(v,h):
 x=v/(1+h/2);return x,(-x),h*x*x,x*x-v*v,(x-v)**2
def rl_step(i,h,v):
 new=i+h*v;return v,-v-new,new,h*v*new,(new*new-i*i)/2,(new-i)**2/2
r=[rc_step(F(9),F(2)),rc_step(F(9),F(1)),rc_step(F(6),F(1))]
l=[rl_step(F(1),F(1,2),F(5)),rl_step(F(1),F(1,4),F(3)),rl_step(F(7,4),F(1,4),F(5))]
assert [x[0] for x in r]==[F(9,2),F(6),F(4)]
assert all(x[2]+x[3]+x[4]==0 for x in r)
assert all(x[3]==x[4]+x[5] for x in l)
assert abs(r[0][0]-r[2][0])==abs(l[0][2]-l[2][2])==F(1,2)
m=49999
assert 2*m+3==100001
print(json.dumps({'rc':[list(map(str,x)) for x in r],'rl':[list(map(str,x)) for x in l],'scale':{'m':m,'nodes':2*m+1,'unknowns':2*m+3,'records':6*m+3,'initial_nnz':6*m+5,'be_nnz':6*m+6}},indent=2))
