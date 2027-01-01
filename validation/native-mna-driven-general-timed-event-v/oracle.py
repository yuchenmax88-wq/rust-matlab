from fractions import Fraction as Q
import json
# Independent BE and fixed BDF2 capacitor laws, actual same-time state.
Gleft=Q(2);Gright=Q(3,2);v0=Q(1)
v1=v0/(1+Q(1,2)*Gleft);ve=v1
v3=ve/(1+2*Gright);v4=(2*v3-Q(1,2)*ve)/(Q(3,2)+2*Gright)
assert [v0,v1,ve,v3,v4]==[1,Q(1,2),Q(1,2),Q(1,8),0]
rc=[]
for k,(t,tag,g,v) in enumerate(zip([0,Q(1,2),Q(1,2),Q(5,2),Q(9,2)],[0,1,3,1,2],[Gleft,Gleft,Gright,Gright,Gright],[v0,v1,ve,v3,v4])):
 rc.append({'ordinal':k,'lineage':k+1,'time':t,'tag':tag,'state':[v,-g*v],'resistor_W':g*v*v,'capacitor_W':-g*v*v,'stored_J':v*v/2})
m=50000;n=2*m
scale={'n':n,'devices':9*m-1,'selected':4*m,'authored_per_program':8*m,'nnz':5*m-1,'fill':m-1,'cap':6*m-2,'left_G_extra':2,'right_G_extra':0,'right_current_at_event_except_last':[Q(13,4),2],'right_current_last':[3,2],'left_block_det':7,'right_block_det':-1,'event_x':1,'restart_x':2,'event_injection_W':5*m+Q(m-1,4),'event_controlled_W':3*m+Q(m-1,4),'event_net_W':n,'restart_net_W':4*n}
assert scale['event_injection_W']-scale['event_controlled_W']==n
print(json.dumps({'rc':rc,'scale':scale,'small_non_wcdd_states':[[0,0],[0,0],[1,1],[2,2],[2,2]],'retired_ordinals':{'BE1':None,'Event':{'previous':1,'retired':0},'restart':None,'BDF2':2}},default=str,indent=2))
