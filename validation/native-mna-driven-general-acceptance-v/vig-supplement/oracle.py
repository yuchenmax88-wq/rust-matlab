from fractions import Fraction as Q
import json
rows=[]
for t in [0,1,2]:
 V,I,G=2*Q(t),Q(t),1-Q(t,2)
 x=[V,I-G*V]
 A=[[G,Q(1)],[Q(1),Q(0)]]
 b=[I,V]
 assert [sum(a*v for a,v in zip(row,x))for row in A]==b
 net=I*V-V*x[1];p=G*V*V
 assert net==p
 rows.append({'t':t,'sample':[V,I,G],'A':A,'state':x,'J_nnz':3 if G else 2,'row_perm':[0,1] if G==1 else [1,0],'fill':1 if G==1 else 0,'independent_injection_w':I*V,'voltage_source_absorption_w':V*x[1],'net_source_w':net,'G_w':p})
print(json.dumps(rows,default=str,indent=2))
