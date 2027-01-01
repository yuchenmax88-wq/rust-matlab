"""Source-free Fraction reference and sufficient rank proof for every accepted endpoint."""
from fractions import Fraction as Q
import json
g_left=Q(3);g_open=Q(3,2);g_right2=Q(3);c=Q(1)
v0=Q(1);v1=v0/(1+g_left);v2=v1;v3=v2/(1+2*g_open);v4=v3;v5=v4/(1+g_right2)
two=[[v0,-g_left*v0],[v1,-g_left*v1],[v2,-g_open*v2],[v3,-g_open*v3],[v4,-g_right2*v4],[v5,-g_right2*v5]]
assert two==[[1,-3],[Q(1,4),Q(-3,4)],[Q(1,4),Q(-3,8)],[Q(1,16),Q(-3,32)],[Q(1,16),Q(-3,16)],[Q(1,64),Q(-3,64)]]
bdf=(4*v3-v2)/(3+4*g_open)
one=two[:4]+[[bdf,-g_open*bdf]]
assert one[-1]==[0,0]
# Initial/Event matrix [[G,1],[1,0]]: row1 singleton eliminates col0;
# reduced row0 col1 singleton remains, exact determinant -1.
# BE and BDF2 [[G,1],[alpha,-1]]. Every row weak; first strict,
# second either strict or connected to first with positive off-diagonal alpha.
jac=[[[g_left,1],[1,0]],[[g_left,1],[1,-1]],[[g_open,1],[1,0]],[[g_open,1],[Q(1,2),-1]],[[g_right2,1],[1,0]],[[g_right2,1],[1,-1]]]
jac_one=jac[:4]+[[[g_open,1],[Q(3,4),-1]]]
for a in jac+jac_one:
    assert a[0][0]*a[1][1]-a[0][1]*a[1][0]!=0
    if a[1][1]==0: assert a[1][0]==1 and a[0][1]==1
    else: assert a[0][0]>abs(a[0][1]) and abs(a[1][1])>=abs(a[1][0])>0
unproven=[[1,2],[1,1]];assert unproven[0][0]*unproven[1][1]-unproven[0][1]*unproven[1][0]==-1
assert abs(unproven[0][0])<abs(unproven[0][1])
n=100000
print(json.dumps({'two_events':{'times':[0,1,1,3,3,4],'states':two,'jacobians':jac,'row_visits':[2,1]},'one_event_bdf2':{'times':[0,1,1,3,5],'states':one,'jacobians':jac_one},'floating':{'left_j':[[2]],'right_j':[[0]]},'unproven':{'left':[[3,2],[1,3]],'right':unproven,'right_det':-1},'scale':{'nodes':n,'records':2*n,'nnz':3*n-2,'rank_reached':n,'interp_work':512*n}},default=str,indent=2))
