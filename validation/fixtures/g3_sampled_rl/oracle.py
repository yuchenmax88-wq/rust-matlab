"""Independent, Decimal(80) zero-order-hold RL interval solutions; no RUAT code, output or fitting."""
from decimal import Decimal as D, localcontext

# All values below are exact decimals. Cases differ in actual port directions and physical circuits.
# name -> R_series, R_shunt (None = absent), L, signed initial iL, desired iL, signed K [V/A],
# coil polarity wrt node, drive polarity wrt node, locked initial source [V].
PARAM = {
    'series': ('3.75',None,'0.4375','-0.0875','0.2125','2.625',1,1,'-0.3125'),
    'parallel-loss': ('3.75','6.25','0.4375','0.13125','-0.1875','3.375',1,1,'0.45'),
    'reverse-coil': ('2.75',None,'0.3125','0.09375','-0.1625','-3.125',-1,1,'-0.3125'),
    'reverse-drive': ('4.125','8.375','0.28125','-0.14375','0.23125','-2.875',1,-1,'0.45'),
}

def reference(case, sub):
    if sub not in (8,32,128):raise ValueError('grid')
    with localcontext() as ctx:
        ctx.prec=80
        r,p,l,init,ref,k,coil,drive,initial_source=PARAM[case]
        r,l,init,ref,k,initial_source=map(D,(r,l,init,ref,k,initial_source))
        req=r if p is None else r*D(p)/(r+D(p))
        a=req/r*D(coil*drive)
        h=D(1)/32/sub; rate=req/l
        def trace(decay):
            i,u=init,initial_source
            for n in range(8*sub+1):
                if n:
                    eq=a*u/req
                    i=eq+(i-eq)*decay
                left=a*u-req*i;old=u
                tick=int(n%sub==0)
                if tick:u=k*(ref-i)
                yield [n*h,tick,i,u,u,a*u-req*i,i,old,left,l*i*i/2]
        return list(zip(trace((-h*rate).exp()),trace(1/(1+h*rate))))
