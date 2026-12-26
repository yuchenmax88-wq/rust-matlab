"""Decimal(80) independent piecewise exact and BE RC plants with a sampled PI."""
from decimal import Decimal as D,localcontext
# R,Rshunt,C,initial signed VC,initial source,Utarget,Kp,Ki,signed I0 contribution [V],capSign,sourceSign
P={
 'basic':('4.25',None,'0.0625','-0.21875','-0.3125','0.4125','1.375','2.625','-0.10625',1,1),
 'integral-only':('3.625',None,'0.09375','0.1875','0.275','-0.29375','0','3.875','0.14375',1,1),
 'reverse-sensor':('4.125','7.625','0.109375','0.09375','0.3375','-0.3125','-1.625','-2.875','0.2125',-1,1),
 'reverse-drive':('3.75','8.375','0.125','-0.24375','-0.4125','0.3375','-1.25','0','-0.1875',1,-1),
}
COL='time_s,tick,capacitor_V,command_V,applied_V,capacitor_A,before_update_V,before_update_drive_V,sampled_error_V,sampled_p_V,sampled_integral_V'
def reference(name,n):
 with localcontext() as ctx:
  ctx.prec=80
  R,rp,C,x0,uinit,target,kp,ki,bias,sc,sd=P[name]
  R,C,x0,uinit,target,kp,ki,bias,sc,sd=map(D,(R,C,x0,uinit,target,kp,ki,bias,sc,sd))
  re=R if not rp else 1/(1/R+1/D(rp));b=sd*sc*re/R
  T=D(1)/32;h=T/n;tau=re*C
  def trace(k):
   v,u,next_i=x0,uinit,bias
   for j in range(8*n+1):
    if j:v=b*u+(v-b*u)*k
    old=u;tick=int(j%n==0)
    if tick:
     inte=next_i;error=target-v;p=kp*error;u=p+inte
     next_i=inte+T*ki*error
    yield [j*h,tick,v,u,u,(b*u-v)/re,v,old,error,p,inte]
  return list(zip(trace((-h/tau).exp()),trace(1/(1+h/tau))))
