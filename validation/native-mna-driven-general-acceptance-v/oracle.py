"""Independent exact Fraction piecewise-affine drive / physical equations."""
from fractions import Fraction as Q
import json
def interp(a,b,t,lo,hi):
 return [Q(x)+(Q(y)-Q(x))*(Q(t)-lo)/(hi-lo) for x,y in zip(a,b)]
def solve2(A,b):
 a,c=A[0];d,e=A[1];det=a*e-c*d
 return [(e*b[0]-c*b[1])/det,(a*b[1]-d*b[0])/det]
A=[[Q(1),Q(2)],[Q(1),Q(1)]]
rows=[]
for t in [0,1,2]:
 s=interp([0,0,0],[6,4,0],t,0,2)
 x=solve2(A,s[:2])
 assert x==[Q(t),Q(t)]
 g=sum(v*v for v in x);controlled=3*x[0]*x[1];inj=sum(a*b for a,b in zip(x,s))
 assert inj-controlled==g
 rows.append({'t':t,'sample':s,'state':x,'G_w':g,'controlled_absorbed_w':controlled,'injected_w':inj,'net_source_w':inj-controlled})
rc=[]
for method,t,h,coef in [('Initial',0,None,Q(1)),('BE',1,1,Q(1)),('BE',2,1,Q(1)),('BDF2',3,1,Q(3,2))]:
 a=[[Q(1),Q(1)],[coef,Q(0)if method=='Initial'else Q(-1)]]
 b=[Q(1),coef];x=solve2(a,b)
 assert x==[1,0]
 rc.append({'method':method,'t':t,'h':h,'A':a,'b':b,'state':x,'sample_G':0,'net_source_w':1,'stored_j':Q(1,2)})
m=50000;n=2*m;z=5*m-1;fill=m-1
assert Q(1,4)*(m-1)+5*m-(Q(1,4)*(m-1)+3*m)==n
scale={'n':n,'devices':7*m,'sources':n+1,'z':z,'fill':fill,'cap':z+fill,'initial_state':0,'sample_b_per_block_except_last':interp([0,0],[Q(13,2),4],1,0,2),'sample_b_last':interp([0,0],[6,4],1,0,2),'state_at1':1,'injection_w':5*m+Q(fill,4),'controlled_absorption_w':3*m+Q(fill,4),'net_w':n}
out={'pairs':rows,'rc':rc,'floating_sample_t2':interp([0],[0],2,1,3),'floating_retry_sample_t4':[1],'scale':scale}
print(json.dumps(out,default=str,indent=2))
