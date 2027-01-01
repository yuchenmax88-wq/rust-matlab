"""Independent exact rational reference; no RUAT calls or source imports."""
from fractions import Fraction as Q
import json
def det2(a): return a[0][0]*a[1][1]-a[0][1]*a[1][0]
g0=Q(3,2); c=Q(1); hold=Q(1); gl=Q(1,2); gr=Q(0)
initial=[hold,-(g0+gl)*hold]
event=[hold,-(g0+gr)*hold]
h=Q(2)
be_v=c*event[0]/(c+h*g0)
be=[be_v,-g0*be_v]
bdf_v=c*(4*be_v-event[0])/(3*c+2*h*g0)
bdf=[bdf_v,-g0*bdf_v]
assert be==[Q(1,4),Q(-3,8)] and bdf==[0,0]
jrc=[[g0,1],[1,0]]
assert det2(jrc)==-1
jl=[[1,1],[0,1]]
assert det2(jl)==1
sing_left=[[Q(1)-1+2]]; sing_right=[[Q(1)-1+0]]
assert sing_left==[[2]] and sing_right==[[0]]
unproven_left=[[3,2],[1,3]]; unproven_right=[[1,2],[1,1]]
assert det2(unproven_left)==7 and det2(unproven_right)==-1
assert abs(unproven_right[0][0])<abs(unproven_right[0][1])
n=100_000; nnz=3*n-2
ref={
 'rc':{'initial':initial,'event':event,'be':be,'bdf2':bdf,'jacobian':jrc,'event_power':[0,g0,-g0,0,Q(1,2),0]},
 'inductor':{'left':[Q(-1,2),1],'right':[-1,1],'jacobian':jl,'right_power':[0,1,0,-1,0,Q(1,2)]},
 'singular':{'left':sing_left,'right':sing_right},
 'unproven':{'left':unproven_left,'right':unproven_right,'left_det':det2(unproven_left),'right_det':det2(unproven_right)},
 'physical_refusal':{'guess':1,'actual_residual':1,'true_solution':0},
 'scale':{'nodes':n,'devices':2*n,'open':n,'nnz':nnz,'rank_reached':n,'rank_strict':1,'canonical':2*(n+1)+n+4*nnz,'rank_work':64+38*n+16*nnz,'interpolation_work':512*n}}
print(json.dumps(ref,indent=2,default=str))
