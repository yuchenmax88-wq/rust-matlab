"""Separate closed sampled-data models. Decimal(80), no RUAT inputs/results."""
from decimal import Decimal as D,localcontext
# Plant, graph, R, C/L, initial signed state, initial source, target, k0, k1 or alpha, previous error/cmd, Ki, I0, signs
P={
 'rc-fir':('RC','fir','4.25','.0625','-.21875','-.3125','.4125','1.375','-.40625','.15','0','0',1,1),
 'rl-fir':('RL','fir','3.25','.4375','-.0875','-.3125','.2125','2.625','.8125','-.1','0','0',1,1),
 'rc-rec':('RC','rec','3.625','.09375','.1875','.275','-.29375','1.125','.75','.825','0','0',1,1),
 'rl-rec':('RL','rec','2.75','.3125','.09375','-.3125','-.1625','-3.125','.5','-.75','0','0',-1,1),
 'dual-memory':('RC','two','4.125','.109375','.09375','.3375','-.3125','-1.625','.55','.24','-2.875','.2125',-1,1),
}
# asymmetrical limits in V. Nonlinear fixtures deliberately cross a limit.
LIM={'rc-rec':('-.45','.65'),'rl-rec':('-.325','.61')}
def reference(name,sub):
 with localcontext() as ctx:
  ctx.prec=80
  plant,mode,*pp=P[name];r,storage,x0,u0,ref,k0,k1,m0,ki,bias,sc,sd=map(D,pp)
  T=D(1)/32;h=T/sub;tau=r*storage if plant=='RC' else storage/r
  def trace(decay):
   x,u,mem,integ=x0,u0,m0,bias
   for j in range(8*sub+1):
    eq=sc*sd*u*(1 if plant=='RC' else 1/r)
    if j:x=eq+(x-eq)*decay
    old=u;tick=int(j%sub==0);clip=None
    if tick:
     e=ref-x;raw=k0*e+k1*mem
     if mode=='rec':
      lo,hi=map(D,LIM[name]);u=min(hi,max(lo,raw));clip=(raw!=u);mem=u
     elif mode=='fir':u=raw;mem=e
     else:u=raw+integ;mem=e;integ+=T*ki*e
    yield [j*h,tick,x,u,old,clip]
  return list(zip(trace((-h/tau).exp()),trace(1/(1+h/tau))))
