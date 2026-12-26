from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
from decimal import Decimal as D,localcontext
sp=spec_from_file_location('standalone_math',Path(__file__).resolve().parents[1]/'g3_linear_port/oracle.py');alg=module_from_spec(sp);sp.loader.exec_module(alg)
P={'independent':(2,[1,1],[1,1]),'stacked':(2,[-1,1],[-1,1]),'three':(3,[1,-1,1],[1,1,-1]),'three-reverse':(3,[-1,1,-1],[-1,-1,1])}
def parameters(name):
 n,ss,ds=P[name];return n,list(map(D,ss)),list(map(D,ds)),list(map(D,['3.125','2.375','4.25','1.875'])),list(map(D,['.1875','.25','.4375'] if n==3 else ['.1875','.4375'])),list(map(D,['-.225','.13125','.0875'] if n==3 else ['-.225','.0875']))
def reference(name,n):
 with localcontext() as ctx:
  ctx.prec=80;k,ss,ds,rs,S,initial=parameters(name);r0,r1,r2,r3=rs;h=D(1)/32/n
  cmds=list(map(D,['-.3125','.375','.125'][:k]));b=list(map(D,['.3375','-.21875','.15625'][:k]));ks=list(map(D,['-.625','1.125','.375','.3125','-.875','-.4375','.6875']));mem0=D('-.1625')
  def powers(x,u):
   p=[a*b for a,b in zip(u,ds)];a=x[0];i=x[-1]
   if k==2:
    v,w=p;w+=v if name=='stacked' else 0
    return v*(v-a)/r0-w*i,(v-a)**2/r0+a*a/r2+r1*i*i
   v,q,w=p;bb=x[1];return v*(v-a)/r0+q*(q-bb)/r3-w*i,(v-a)**2/r0+(a-bb)**2/r1+(bb-q)**2/r3+r2*i*i
  def derivative(x,commands):
   p=[a*b for a,b in zip(commands,ds)];a=x[0];i=x[-1]
   if k==2:
    v,w=p;w+=v if name=='stacked' else 0
    return [((v-a)/r0-a/r2-i)/S[0],(a-r1*i-w)/S[1]]
   v,q,w=p;bb=x[1];return [((v-a)/r0-(a-bb)/r1)/S[0],((a-bb)/r1-(bb-q)/r3-i)/S[1],(bb-r2*i-w)/S[2]]
  I=alg.ident(2*k);hm=[list(col) for col in zip(*[[h*z for z in derivative(row[:k],row[k:])]+[D(0)]*k for row in I])];E=alg.expm(hm);B=alg.inv([[a-b for a,b in zip(t,v)] for t,v in zip(I,hm)])
  def trace(Q):
   u=cmds[:];x=initial[:];mem=mem0;observed=mem0
   for j in range(8*n+1):
    if j:
     v=x+u;x=[sum(a*b for a,b in zip(row,v)) for row in Q[:k]]
    old=u[:];tick=int(j%n==0);s=[a*b for a,b in zip(ss,x)]
    if tick:
     observed=mem;mem=s[0]
     u=[b[0]+ks[0]*s[0]+ks[1]*s[-1]+ks[2]*observed,b[1]+ks[3]*s[0]+ks[4]*s[-1]]
     if k==3:u.append(b[2]+ks[5]*s[1]+ks[6]*s[-1])
    yield j*h,tick,s,u[:],old,observed,sum(z*y*y/2 for z,y in zip(S,x)),powers(x,old),powers(x,u)
  return list(zip(trace(E),trace(B)))
