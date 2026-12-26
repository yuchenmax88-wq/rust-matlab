from decimal import Decimal as D,localcontext
from oracle import alg
def reference(mode,n=32):
 with localcontext() as ctx:
  ctx.prec=80
  r0,r1,r2,r3=map(D,['3.125','2.375','4.25','1.875']);c1,c2,l=map(D,['.1875','.25','.4375'])
  xs=list(map(D,['-.225','.13125','.0875']));us=list(map(D,['-.3125','.375','.125']))
  if mode=='3x2':us.pop()
  if mode=='4x4':xs.append(D('.1875'));us.append(D('-.25'))
  h=D(1)/32/n;ns=len(xs);nu=len(us)
  def eq(x,u):
   a,b,i=x[:3];v,q=u[:2];w=-u[2] if nu>2 else D(0)
   d=[((v-a)/r0-(a-b)/r1)/c1,((a-b)/r1-(b-q)/r3-i)/c2,(b-r2*i-w)/l]
   if mode=='4x4':d.append((u[3]-x[3])/D('2.25')/D('.3125'))
   return d
  I=alg.ident(ns+nu);A=[list(row) for row in zip(*[[h*z for z in eq(v[:ns],v[ns:])]+[D(0)]*nu for v in I])]
  E=alg.expm(A);B=alg.inv([[a-b for a,b in zip(u,v)] for u,v in zip(I,A)])
  def rr(M):
   x=xs[:];u=us[:];mem=D('-.1625');d=mem
   for j in range(8*n+1):
    if j:
     q=x+u;x=[sum(i*k for i,k in zip(r,q)) for r in M[:ns]]
    old=u[:];states=[x[0],-x[1],x[2],*x[3:]]
    if j%n==0:
     a,b,i=states[:3];d=mem;mem=a
     alpha=D('.3375')-D('.625')*a+D('1.125')*i+D('.375')*d
     beta=D('-.21875')+D('.3125')*a-D('.875')*i
     gamma=D('.15625')-D('.4375')*(b if mode!='2x3' else 0)+D('.6875')*i
     u=[alpha,beta+gamma] if mode=='3x2' else [alpha,beta,gamma]
     if mode=='4x4':u.append(alpha-D('.75')*states[-1])
    yield tuple(states),tuple(u),tuple(old),d
  return list(zip(rr(E),rr(B)))
