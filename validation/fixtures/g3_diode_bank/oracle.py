"""Schematic state equations and high-precision reference integrators; no runtime or native fit data."""
from decimal import Decimal as D,localcontext
P={
'shunt':('two',[1,1],[1,1],[('G','A','.00018','.045')]),
'rail':('stack',[-1,1],[-1,1],[('A','U','.00011','.06875'),('A','G','.0002','.0625')]),
'bridge':('three',[1,-1,1],[1,1,-1],[('A','B','.00012','.05625'),('B','Q','.000015625','.06875')]),
'bridge-reverse':('three',[-1,1,-1],[-1,-1,1],[('B','A','.00009375','.0625'),('Q','B','.00003125','.075')])}
def runtime(name):
 typ,ss,ds,params=P[name];k=len(ss);ss=list(map(D,ss));ds=list(map(D,ds))
 cases=[(a,b,D(s),D(v)) for a,b,s,v in params]
 R=list(map(D,['3.125','2.375','4.25','1.875']));c1,c2,l=map(D,['.1875','.25','.4375']);r0,r1,r2,r3=R
 ini=list(map(D,['-.225','.13125','.0875'] if k==3 else ['-.225','.0875']));u0=list(map(D,['-.3125','.375','.125'][:k]));Ks=list(map(D,['.3375','-.625','1.125','.375','-.21875','.3125','-.875','.15625','-.4375','.6875']))
 def evaluate(x,u,details=False):
  a=x[0];i=x[-1];v=u[0]*ds[0];q=u[1]*ds[1];n={'A':a,'U':v,'G':D(0)};out={}
  if k==2:
   w=q+(v if typ=='stack' else 0);n['W']=w
   deriv=[(v-a)/r0-a/r2-i,a-r1*i-w]
   if details:src=v*(v-a)/r0-w*i;res=(v-a)**2/r0+a*a/r2+r1*i*i
  else:
   bb=x[1];w=ds[2]*u[2];n.update(B=bb,Q=q,W=w)
   deriv=[(v-a)/r0-(a-bb)/r1,(a-bb)/r1-(bb-q)/r3-i,bb-r2*i-w]
   if details:src=v*(v-a)/r0+q*(q-bb)/r3-w*i;res=(v-a)**2/r0+(a-bb)**2/r1+(bb-q)**2/r3+r2*i*i
  sem=[]
  for an,ca,is_,vt in cases:
   vd=n[an]-n[ca];di=is_*((vd/vt).exp()-1);out[an]=out.get(an,D(0))+di;out[ca]=out.get(ca,D(0))-di
   if details:sem.append((vd,di,vd*di))
  if details:
   for id in ('U','Q','W'):
    if id in n:src+=n[id]*out.get(id,D(0))
   return src,res,tuple(sem)
  deriv[0]-=out.get('A',0)
  if k==3:deriv[1]-=out.get('B',0)
  return [d/s for d,s in zip(deriv,[c1,c2,l] if k==3 else [c1,l])]
 def control(x,prev):
  s=[a*b for a,b in zip(ss,x)];u=[Ks[0]+Ks[1]*s[0]+Ks[2]*s[-1]+Ks[3]*prev,Ks[4]+Ks[5]*s[0]+Ks[6]*s[-1]]
  if k==3:u.append(Ks[7]+Ks[8]*s[1]+Ks[9]*s[-1])
  return u,s[0]
 return evaluate,control,ini,u0,ss,([c1,c2,l] if k==3 else [c1,l])
def reference(name,n,method):
 with localcontext() as ctx:
  ctx.prec=54;f,control,x,u,ss,stores=runtime(name);h=D(1)/32/n;mem=lastmem=D('-.1625');all_=[]
  def add(x,d,h):return [a+h*b for a,b in zip(x,d)]
  for j in range(8*n+1):
   if j:
    if method=='be':
     y=x
     for _ in range(200):
      z=add(x,f(y,u),h)
      if max(abs(a-b) for a,b in zip(y,z))<=D('1e-38'):break
      y=z
     else:raise ArithmeticError('independent BE iteration did not converge')
     assert max(abs(a-b) for a,b in zip(z,add(x,f(z,u),h)))<=D('1e-35');x=z
    else:
     a=f(x,u);b=f(add(x,a,h/2),u);c=f(add(x,b,h/2),u);d=f(add(x,c,h),u)
     x=add(x,[(q+2*r+2*s+t)/6 for q,r,s,t in zip(a,b,c,d)],h)
   old=u[:];tick=int(j%n==0)
   if tick:lastmem=mem;u,mem=control(x,mem)
   if method=='be' or j%(n//128)==0:
    state=tuple(a*b for a,b in zip(x,ss));all_.append(dict(t=j*h,tick=tick,x=state,u=tuple(u),old=tuple(old),mem=lastmem,energy=sum(s*v*v/2 for s,v in zip(stores,x)),left=f(x,old,True),right=f(x,u,True)))
  return all_
