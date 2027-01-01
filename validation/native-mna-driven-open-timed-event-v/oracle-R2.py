"""Independent Fraction oracle: revision after real rank refusal."""
from fractions import Fraction as Q
import json
gleft=Q(3);gright=Q(3,2);v0=Q(1);h=Q(1);v1=v0/(1+h*gleft)
v2=v1
v3=v2/(1+2*gright)
v4=(4*v3-v2)/(3+4*gright)
states=[[v0,-gleft*v0],[v1,-gleft*v1],[v2,-gright*v2],[v3,-gright*v3],[v4,-gright*v4]]
assert states==[[1,-3],[Q(1,4),Q(-3,4)],[Q(1,4),Q(-3,8)],[Q(1,16),Q(-3,32)],[0,0]]
j_left=[[gleft,1],[Q(1),-1]]
j_be=[[gright,1],[Q(1,2),-1]]
j_bdf2=[[gright,1],[Q(3,4),-1]]
j_original=[[2,1],[2,-1]]
assert abs(j_original[1][0])>abs(j_original[1][1])
for a in [j_left,j_be,j_bdf2]:
    assert abs(a[0][0])>abs(a[0][1]) and abs(a[1][1])>=abs(a[1][0])
n=100000
ref={'states':states,'times':[0,1,1,3,5],'knots':[0,2,6],'tags':[0,1,3,1,2],'lineage':[1,2,3,4,5],'event_power':[0,Q(3,32),Q(-3,32),0,Q(1,32),0],'jacobians':[j_left,j_be,j_bdf2],'original_unproven':{'jacobian':j_original,'row':1,'determinant':-4},'retired_by_event':[2,1],'retired_by_bdf2':3,'scale':{'nodes':n,'records':2*n,'nnz':3*n-2,'rank_reached':n,'interpolation_work':512*n}}
print(json.dumps(ref,default=str,indent=2))
