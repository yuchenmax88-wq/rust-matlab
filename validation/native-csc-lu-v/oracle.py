"""Independent algebraic exact Fraction LU / residual reference, no product imports."""
from fractions import Fraction as Q
import json, math
def fact(matrix,shifts=None):
 a=[[Q(x)for x in row]for row in matrix];n=len(a)
 if shifts is None:shifts=[0]*n
 a=[[v*Q(2)**shifts[i]for v in row]for i,row in enumerate(a)]
 orig=sum(v!=0 for row in a for v in row)
 used={(i,j)for i,r in enumerate(a)for j,v in enumerate(r)if v}
 perm=[];fill=[]
 for k in range(n):
  active=[i for i in range(n)if i not in perm and a[i][k]!=0]
  if not active:return {'rank_upper':k,'singular_zero_column':k,'perm':perm}
  p=min(active,key=lambda i:(-abs(a[i][k]),i));perm.append(p)
  for i in active:
   if i==p:continue
   a[i][k]/=a[p][k]
   for j in range(k+1,n):
    d=a[i][k]*a[p][j]
    if not d:continue
    a[i][j]-=d
    if (i,j)not in used and a[i][j]:
     fill.append([i,j,a[i][j]]);used.add((i,j))
 factors=[[i,j,a[i][j]]for i,j in sorted(used)]
 for i in range(n):
  for j in range(n):
   lhs=Q(matrix[perm[i]][j])*Q(2)**shifts[perm[i]]
   rhs=sum((Q(1)if i==k else a[perm[i]][k]if i>k else Q(0))* (a[perm[k]][j]if j>=k else Q(0))for k in range(n))
   assert lhs==rhs,(i,j,lhs,rhs)
 return {'rank':n,'perm':perm,'placements':orig+len(fill),'fill':fill,'factors':factors}
def b(A,x):return [sum(Q(a)*Q(v)for a,v in zip(row,x))for row in A]
def case(A,xs,shift=None):
 return {'A':A,'factor':fact(A,shift),'shifts':shift,'rhs':[b(A,x)for x in xs],'x':xs}
t=Q(2)**-600
cases={
 'non_wcdd':case([[1,2],[1,1]],[[1,1],[2,-1]]),
 'swap':case([[0,2],[1,1]],[[1,1]]),
 'fill':case([[1,2,Q(1,4),0],[1,1,0,0],[0,0,1,2],[0,0,1,1]],[[1,1,1,1],[2,-1,2,-1]]),
 'singular_point':fact([[1,2],[1,2]]),
 'singular_ambiguous':fact([[3,3],[1,1]]),
 'near_ambiguous':case([[3,3],[1,Q.from_float(math.nextafter(1,math.inf))]],[[1,1]]),
 'scaled':case([[Q(2)**600,Q(2)**601],[Q(2)**-600,Q(2)**-600]],[[1,1]],[-601,600]),
 'center_zero_fill':case([[1,0,t],[t,1,0],[0,0,1]],[[0,0,0]])
}
assert cases['fill']['factor']['fill']==[[1,2,Q(-1,4)]]
assert cases['center_zero_fill']['factor']['fill']==[[1,2,-t*t]]
assert float(t*t)==0
# Ambiguous division interval: actual 1/3 lies between nearest adjacent endpoints.
q=1/3;lo=math.nextafter(q,-math.inf);hi=math.nextafter(q,math.inf)
assert Q(lo)<Q(1,3)<Q(hi)
mul_lo=math.nextafter(lo*3,-math.inf);mul_hi=math.nextafter(hi*3,math.inf)
assert Q(mul_lo)<1<Q(mul_hi)
diff_lo=math.nextafter(1-mul_hi,-math.inf);diff_hi=math.nextafter(1-mul_lo,math.inf)
assert diff_lo<0<diff_hi
cases['singular_ambiguous']['independent_interval']=[diff_lo,diff_hi]
m=50_000;n=2*m;z=5*m-1;cap=6*m-2
cases['scaled_chain']={'n':n,'z':z,'fill':m-1,'placements':cap,'factor_lengths':[4*n+4*cap,cap,4*n,2*cap],'solve_plan':2*n+1+2*z,'determinant':(-1)**m,'rhs1_except_last':[Q(13,4),2],'rhs1_last':[3,2],'x1':[1,1],'rhs2_except_last':[Q(1,2),1],'rhs2_last':[0,1],'x2':[2,-1],'true_fill_value':Q(-1,4)}
assert (n,z,cap)==(100000,249999,299998)
print(json.dumps(cases,default=str,indent=2))
