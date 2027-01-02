from fractions import Fraction as F
import json
def v(t):return 1+8*t if t<=F(1,2) else 9-8*t
def trial(t,i,h):
 m=t+h/2;e=t+h;coarse=i+h*v(e);mid=i+h/2*v(m);fine=mid+h/2*v(e)
 out=[]
 for a,b,dt,t1 in [(i,coarse,h,e),(i,mid,h/2,m),(mid,fine,h/2,e)]:
  p=dt*v(t1)*b;de=(b*b-a*a)/2;be=(b-a)**2/2
  assert p==de+be
  out.append([t1,dt,v(t1),-v(t1)-b,b,p,de,be])
 return out,abs(coarse-fine)
steps=[(F(0),F(1),F(1,2)),(F(0),F(1),F(1,4)),(F(1,4),F(13,8),F(1,4)),(F(1,2),F(11,4),F(1,2))]
data=[trial(*s) for s in steps]
assert [e[1] for e in data]==[F(1,2),F(1,8),F(1,8),F(1,2)]
print(json.dumps({'steps':[[list(map(str,r))for r in a]for a,b in data],'diff':[str(b)for a,b in data],'rejection_sequence':[0,1,2],'growth_sequence':[1,2,3],'scale':{'m':49999,'nodes':99999,'unknowns':100001,'devices':299997,'compare_per_pull':6400064,'pulls':3,'lower_count':9}},indent=2))
