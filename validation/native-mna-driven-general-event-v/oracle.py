"""Independent exact same-time continuity and nonsymmetric event reference."""
from fractions import Fraction as Q
import json, math
def solve(A,b):
 a,c=A[0];d,e=A[1];det=a*e-c*d
 return [(e*b[0]-c*b[1])/det,(a*b[1]-d*b[0])/det]
rc=[]
for method,t,h,G,coef,rhs,d in [('Initial',0,None,Q(2),Q(1),Q(1),0),('Event',0,None,Q(3,2),Q(1),Q(1),0),('BE',2,2,Q(3,2),Q(1,2),Q(1,2),-1),('BDF2',4,2,Q(3,2),Q(3,4),Q(0),-1)]:
 A=[[G,Q(1)],[coef,Q(d)]];b=[Q(0),rhs];x=solve(A,b);assert G*x[0]+x[1]==0
 rc.append({'method':method,'time':t,'h':h,'A':A,'b':b,'state':x,'resistor_W':G*x[0]**2,'capacitor_W':x[0]*x[1],'stored_J':x[0]**2/2,'fill':1 if d==0 else 0})
assert [r['state'] for r in rc]==[[1,-2],[1,Q(-3,2)],[Q(1,4),Q(-3,8)],[0,0]]
lc=[]
for G in [Q(2),Q(1)]:
 A=[[G,Q(1)],[Q(0),Q(1)]];x=solve(A,[0,1]);lc.append({'G':G,'state':x,'stored_J':Q(1,2),'resistor_W':G*x[0]**2,'inductor_W':x[0]*x[1]})
assert [r['state'] for r in lc]==[[Q(-1,2),1],[-1,1]]
A=[[Q(1),Q(2)],[Q(1),Q(1)]];x=solve(A,[3,2]);assert x==[1,1]
q=1/3;lo=math.nextafter(q,-math.inf);hi=math.nextafter(q,math.inf);dlo=math.nextafter(1-math.nextafter(hi*3,math.inf),-math.inf);dhi=math.nextafter(1-math.nextafter(lo*3,-math.inf),math.inf);assert dlo<0<dhi
m=50000;n=2*m;z=5*m-1;fill=m-1
# Each two-node block determinant on the left is 3*3−2*1=7
# and on the right 1*1−2*1=−1; upper block coupling does not
# alter determinant. Each pivot induces one actual cross-block fill.
out=dict(rc=rc,inductor=lc,non_wcdd_event={'right_A':A,'right_b':[3,2],'left_extra_G':[2,2],'right_extra_G':[0,0],'state':x,'det':-1,'net_source_W':2},ambiguous={'right_A':[[3,3],[1,1]],'exact_det':0,'pivot_interval':[dlo,dhi]},singular={'right_A':[[0]],'exact_det':0},scale={'n':n,'devices':9*m-1,'selected':4*m,'table_values':8*m,'z':z,'fill':fill,'cap':z+fill,'left_diagonal':3,'left_block_det':7,'right_block_det':-1,'left_state':0,'right_state':1,'right_b_except_last':[Q(13,4),2],'right_b_last':[3,2],'injected_W':5*m+Q(fill,4),'controlled_W':3*m+Q(fill,4),'net_source_W':n,'G_W':n})
print(json.dumps(out,default=str,indent=2))
