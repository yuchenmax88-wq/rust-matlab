"""Independent piecewise continuous + BE two-class predictions, Decimal 80; no RUAT outputs."""
from decimal import Decimal as D,localcontext
# R, parallel R, L, initial current, source at t=0-, setpoint, Kp, Ki, I0[V], coilSign, driveSign
P={
 'signed-pi':('3.75',None,'0.4375','-0.0875','-0.3125','0.2125','2.625','4.75','-0.145',1,1),
 'pure-i':('2.875',None,'0.3125','0.13125','0.45','-0.1875','0','5.125','0.1625',1,1),
 'reversed-coil':('2.75','7.625','0.3125','0.09375','-0.3125','-0.1625','-3.125','-4.125','0.18125',-1,1),
 'reversed-drive':('4.125','8.375','0.28125','-0.14375','0.45','0.23125','-2.875','0','-0.2125',1,-1),
}
COL='time_s,tick,inductor_A,command_V,applied_V,inductor_V,before_update_A,before_update_drive_V,before_update_inductor_V,inductor_stored_J,sampled_error_A,sampled_p_V,sampled_integral_V'
def reference(name,n):
 with localcontext() as ctx:
  ctx.prec=80
  r,rp,l,i0,u0,target,kp,ki,bias,sc,sd=P[name]
  r,l,i0,u0,target,kp,ki,bias,sc,sd=map(D,(r,l,i0,u0,target,kp,ki,bias,sc,sd))
  re=r if not rp else 1/(1/r+1/D(rp));a=re/r*sc*sd;T=D(1)/32;h=T/n
  def trace(decay):
   i,u,queued=i0,u0,bias
   for j in range(8*n+1):
    if j:
     eq=u*sc*sd/r;i=eq+(i-eq)*decay
    old_u=u;left_voltage=a*u-re*i;tick=int(j%n==0)
    if tick:
     integ=queued;e=target-i;prop=kp*e;u=prop+integ;queued=integ+T*ki*e
    yield [j*h,tick,i,u,u,a*u-re*i,i,old_u,left_voltage,l*i*i/2,e,prop,integ]
  return list(zip(trace((-h*re/l).exp()),trace(1/(1+h*re/l))))
