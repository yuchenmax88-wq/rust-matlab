from fractions import Fraction as Q
import json
n=100000
G=[1,1,0,0,1,1]
v=Q(2)
fixed=[[v,-x*v] for x in G]
J=[[[x,1],[1,0]] for x in G]
for a in J: assert a[0][0]*a[1][1]-a[0][1]*a[1][0]==-1
sing=[[Q(1)-1+0]]
up=[[1,2],[1,1]]
assert sing==[[0]] and up[0][0]*up[1][1]-up[0][1]*up[1][0]==-1
print(json.dumps({'fixed_two_v':{'times':[0,1,1,2,2,3],'states':fixed,'power':[x*v*v for x in G],'J':J,'nnz':[3,3,2,2,3,3]},'pure_g':{'states':[[0]]*6},'floating':{'accepted':2,'failed_ordinal':2,'gauge':'floating'},'singular':{'accepted':2,'J':sing,'rank':'singular_witness'},'unproven':{'accepted':2,'J':up,'det':-1,'rank':'unproven'},'scale':{'nodes':n,'devices':2*n,'nnz':3*n-2,'states':4,'accepted_values':4*n,'chunks':4*((n+31)//32),'frames':2+4*(2+(n+31)//32),'ranges':[[31,65],[99999,1]]}},indent=2,default=str))
