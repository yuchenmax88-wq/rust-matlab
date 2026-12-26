"""Independent small linear systems derived from four schematics, Decimal(80). Never imports RUAT."""
from decimal import Decimal as D,localcontext
P={
 # network; R0,R1,R2,R3; C1,C2,L1,L2 (present quantities only);
 # initial physical states, orientation, sensor index, source polarity, old u/ref/K0/K1/previous-error.
 'two-cap':('2C',['3.75','2.25','5.125'],['.1875','.09375'],['-.21875','.10625'],[1,-1],1,1,['-.3125','-.2625','-1.125','.35','.15']),
 'two-coil':('2L',['2.125','3.75','5.25'],['.4375','.3125'],['.11875','-.0875'],[-1,1],0,1,['.375','.2125','-2.625','-.65','-.075']),
 'bridge-voltage':('bridge',['3.25','2.625','6.125','2.375'],['.125','.21875','.34375','.28125'],['-.21875','.14375','.10625','-.13125'],[1,-1,-1,1],0,1,['-.3125','.3375','1.75','-.4','.1125']),
 'bridge-current':('bridge',['2.875','3.5','6.75','1.875'],['.15625','.1875','.40625','.3125'],['.13125','-.19375','.08125','.14375'],[-1,1,1,-1],3,-1,['.3375','.2375','2.375','.625','-.0625']),
}
def ident(n):return [[D(i==j) for j in range(n)] for i in range(n)]
def mult(a,b):return [[sum(x*y for x,y in zip(row,col)) for col in zip(*b)] for row in a]
def expm(a):
 n=len(a);res=term=ident(n);assert max(sum(map(abs,row)) for row in a)<1
 for k in range(1,200):
  term=[[t/k for t in row] for row in mult(term,a)];res=[[x+y for x,y in zip(s,t)] for s,t in zip(res,term)]
  if max(abs(x) for row in term for x in row)<D('1e-83'):return res
 raise ArithmeticError
def inv(a):
 n=len(a);m=[list(row)+eye for row,eye in zip(a,ident(n))]
 for i in range(n):
  k=max(range(i,n),key=lambda j:abs(m[j][i]));m[i],m[k]=m[k],m[i];pivot=m[i][i];assert pivot
  m[i]=[q/pivot for q in m[i]]
  for j in range(n):
   if j!=i:
    k=m[j][i];m[j]=[v-k*w for v,w in zip(m[j],m[i])]
 return [r[n:] for r in m]
def sys(case):
 typ,rr,s,x,sg,sense,sd,vals=P[case];r=list(map(D,rr));stores=list(map(D,s));x=list(map(D,x));sg=list(map(D,sg));v=tuple(map(D,vals))
 if typ=='2C':
  f,a,b=[1/g for g in r];c,d=stores;mat=[[-(f+a)/c,a/c,f/c],[a/d,-(a+b)/d,0]];labels=['C1','C2']
  def power(x,w):
   a,b=x;i=(w-a)/r[0];return w*i,(w-a)**2/r[0]+(a-b)**2/r[1]+b*b/r[2]
 elif typ=='2L':
  f,a,b=r;l,m=stores;mat=[[-(f+a)/l,-f/l,1/l],[-f/m,-(f+b)/m,1/m]];labels=['L1','L2']
  def power(x,w):
   i,j=x;return w*(i+j),r[0]*(i+j)**2+r[1]*i*i+r[2]*j*j
 else:
  f,a,b=[1/g for g in r[:3]];c,d,l,m=stores
  mat=[[-(f+a)/c,a/c,-1/c,0,f/c],[a/d,-(a+b)/d,1/d,-1/d,0],[1/l,-1/l,0,0,0],[0,1/m,0,-r[3]/m,0]];labels=['C1','C2','L1','L2']
  def power(x,w):
   a,b,i,j=x;return w*(w-a)/r[0],(w-a)**2/r[0]+(a-b)**2/r[1]+b*b/r[2]+r[3]*j*j
 return labels,mat+[[0]*(len(x)+1)],x,sg,sense,D(sd),v,stores,power
def reference(case,n):
 with localcontext() as ctx:
  ctx.prec=80;labels,m,ini,sign,sense,sd,(u0,ref,k0,k1,prior),S,power=sys(case)
  h=D(1)/32/n;hm=[[h*x for x in row] for row in m];I=ident(len(m))
  be=inv([[x-y for x,y in zip(p,q)] for p,q in zip(I,hm)])
  def trace(matrix):
   x=ini[:];u=u0;mem=prior
   for j in range(8*n+1):
    if j:
     z=x+[sd*u];x=[sum(a*b for a,b in zip(row,z)) for row in matrix[:-1]]
    old=u;pp=power(x,sd*u);tick=int(j%n==0);states=[x[k]*sign[k] for k in range(len(x))]
    if tick:e=ref-states[sense];u=k0*e+k1*mem;mem=e
    cap=sum(p*q*q/2 for t,p,q in zip(labels,S,x) if t.startswith('C'));coil=sum(p*q*q/2 for t,p,q in zip(labels,S,x) if t.startswith('L'))
    yield dict(t=j*h,tick=tick,x=states,meas=states[sense],drive=u,prior=old,energy=[cap,coil],left=pp,right=power(x,sd*u))
  return list(zip(trace(expm(hm)),trace(be)))
