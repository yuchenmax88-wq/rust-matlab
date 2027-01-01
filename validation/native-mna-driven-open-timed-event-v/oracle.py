"""Independent Fraction oracle, no product import."""
from fractions import Fraction as Q
import json
gleft=Q(2);gright=Q(3,2);v0=Q(1);h=Q(1,2);v1=v0/(1+h*gleft)
v2=v1
v3=v2/(1+2*gright)
v4=(4*v3-v2)/(3+4*gright)
states=[[v0,-2*v0],[v1,-2*v1],[v2,-gright*v2],[v3,-gright*v3],[v4,-gright*v4]]
assert states==[[1,-2],[Q(1,2),-1],[Q(1,2),Q(-3,4)],[Q(1,8),Q(-3,16)],[0,0]]
n=100000
ref={'states':states,'times':[0,Q(1,2),Q(1,2),Q(5,2),Q(9,2)],'tags':[0,1,3,1,2],'lineage':[1,2,3,4,5],'event_power':[0,Q(3,8),Q(-3,8),0,Q(1,8),0],'retired_by_event':[2,1],'retired_by_bdf2':3,'scale':{'nodes':n,'records':2*n,'nnz':3*n-2,'rank_reached':n,'interpolation_work':512*n}}
print(json.dumps(ref,default=str,indent=2))
