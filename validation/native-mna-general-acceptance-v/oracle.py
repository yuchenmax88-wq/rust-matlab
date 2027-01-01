"""Independent exact synthetic physical equations, residual, LU and history reference."""
from fractions import Fraction as Q
import json, math
def lu(A):
 a=[[Q(x) for x in row]for row in A];n=len(a);p=[];fill=[]
 for k in range(n):
  candidates=[i for i in range(n) if i not in p and a[i][k]]
  if not candidates:return {'singular_column':k,'perm':p}
  r=min(candidates,key=lambda i:(-abs(a[i][k]),i));p.append(r)
  for i in candidates:
   if i==r:continue
   a[i][k]/=a[r][k]
   for j in range(k+1,n):
    v=a[i][j]-a[i][k]*a[r][j]
    if v and not a[i][j]:fill.append([i,j,v])
    a[i][j]=v
 for i in range(n):
  for j in range(n):
   assert Q(A[p[i]][j])==sum((Q(1)if i==k else a[p[i]][k]if i>k else Q(0))*(a[p[k]][j]if j>=k else 0)for k in range(n))
 return {'perm':p,'pivots':[a[r][k]for k,r in enumerate(p)],'fill':fill}
def circuit(n):
 A=[[Q(0)for _ in range(n)]for _ in range(n)]
 for r in range(0,n,2):
  A[r][r]=A[r+1][r+1]=A[r+1][r]=1;A[r][r+1]=2
  if r+2<n:A[r][r+2]=Q(1,4)
 b=[sum(row)for row in A];x=[1]*n
 assert [sum(a*y for a,y in zip(row,x))-b[i]for i,row in enumerate(A)]==[0]*n
 return {'A':A,'b':b,'F_zero':[-v for v in b],'x':x,'lu':lu(A),'injection_w':sum(b),'vccs_absorbed_w':sum(b)-n,'net_source_w':n,'passive_g_w':n}
rc=[]
# Unknowns v and physical capacitor branch current. Capacitor IC v=1.
# Initial KCL v+i=1 and v=1; BE i=(v-vold)/h;
# fixed BDF2 i=(3v-4vold+volder)/(2h).
for method,t,h,coeff,rhs in [('Initial',0,None,1,1),('BE',1,1,1,1),('BE',3,2,Q(1,2),Q(1,2)),('BDF2',5,2,Q(3,4),Q(3,4))]:
 A=[[1,1],[coeff,0 if method=='Initial' else -1]]
 b=[1,rhs];x=[1,0]
 assert [sum(a*v for a,v in zip(row,x))for row in A]==b
 rc.append({'method':method,'t':t,'h':h,'A':A,'b':b,'x':x,'F_zero':[-v for v in b],'lu':lu(A),'source_w':1,'resistor_w':1,'C_i':0,'C_energy':Q(1,2),'source_work_j':h,'resistor_work_j':h})
a=[[3,3],[1,1]];q=1/3;lo=math.nextafter(q,-math.inf);hi=math.nextafter(q,math.inf);pLo=math.nextafter(lo*3,-math.inf);pHi=math.nextafter(hi*3,math.inf);dLo=math.nextafter(1-pHi,-math.inf);dHi=math.nextafter(1-pLo,math.inf)
assert Q(lo)<Q(1,3)<Q(hi) and dLo<0<dHi
m=50000;n=2*m;z=5*m-1;fill=m-1
inj=5*m+Q(fill,4);vccs=3*m+Q(fill,4)
assert inj-vccs==n
ref={'pairs':{str(n):circuit(n)for n in [2,4]},'rc':rc,'singular':{'A':[[1,1],[1,1]],'lu':lu([[1,1],[1,1]])},'ambiguous_singular':{'A':a,'exact_lu':lu(a),'point_division_interval':[lo,hi],'zero_crossing_pivot_bounds':[dLo,dHi]},'strict_physical':{'A':[[1]],'guess':[1],'F':[1],'nonlinear_a_tolerance':2,'KCL_relative':1,'physical_refusal':True},'scale':{'n':n,'z':z,'fill':fill,'cap':z+fill,'devices':7*m,'determinant':(-1)**m,'injection_w':inj,'vccs_absorbed_w':vccs,'net_source_w':n,'passive_g_w':n,'b_per_block_except_last':[Q(13,4),2],'b_last':[3,2],'x_per_block':[1,1],'append_fill':[Q(-1,4), 'row 2k+1,column 2k+2']}}
print(json.dumps(ref,default=str,indent=2))
