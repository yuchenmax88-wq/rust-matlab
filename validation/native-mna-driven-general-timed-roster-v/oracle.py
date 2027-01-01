from fractions import Fraction as Q
import json
# A old diag3 and no injection, then B/C diag1 and selected currents.
def solve(A,b):
 a,c=A[0];d,e=A[1];det=a*e-c*d
 return [(e*b[0]-c*b[1])/det,(a*b[1]-d*b[0])/det]
states=[]
for k,(t,tag,p,xwant) in enumerate(zip([0,1,1,2,2,3,4],[0,1,3,1,3,1,2],['A','A','B','B','C','C','C'],[0,0,1,2,3,3,3])):
 extra=2 if p=='A' else 0
 A=[[Q(1+extra),Q(2)],[Q(1),Q(1+extra)]]
 b=[Q(3*xwant),Q(2*xwant)]
 x=solve(A,b);assert x==[xwant,xwant]
 G=2*xwant*xwant;control=3*xwant*xwant;inj=sum(v*i for v,i in zip(x,b))
 states.append({'k':k,'time':t,'tag':tag,'program':p,'x':x,'b':b,'net_W':inj-control,'G_W':G,'lookup':{'row':0,'mids':[1,0],'work':128}if k==2 else {'row':1,'mids':[1],'work':64}if k==4 else None})
# Exact RC recurrence and continuity.
v0=Q(1);v1=v0/(1+Q(1,2)*2);ve=v1;v3=ve/(1+2*Q(3,2));v4=(2*v3-Q(1,2)*ve)/(Q(3,2)+2*Q(3,2))
assert [v0,v1,ve,v3,v4]==[1,Q(1,2),Q(1,2),Q(1,8),0]
rc=[{'state':[v,-g*v],'G_W':g*v*v,'stored_J':v*v/2}for v,g in zip([v0,v1,ve,v3,v4],[Q(2),Q(2),Q(3,2),Q(3,2),Q(3,2)])]
m=50000;n=2*m
s={'n':n,'devices':9*m-1,'selected':2*n,'values_per_program':4*n,'z':5*m-1,'fill':m-1,'cap':6*m-2,'right_current':[Q(13,4),2],'last_current':[3,2],'event_x':1,'restart_x':2,'event_net_W':n,'restart_net_W':4*n,'right_lookup_work':64}
print(json.dumps({'abc':states,'rc':rc,'scale':s},default=str,indent=2))
