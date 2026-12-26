from fractions import Fraction as F
import math, random, struct
def bits(x):return struct.pack('>d',x).hex()
M=float.fromhex('0x1.fffffffffffffp1023');tiny=float.fromhex('0x0.0000000000001p-1022')
cases=[
('ordinary',0.,2.,1.,1.,3.),
('near_right',-2.**53,1.,0.,1.,0.),
('near_left',-1.,2.**53,0.,0.,1.),
('tiny_mid',0.,2.,1.,tiny,tiny),
('tiny_half',0.,2.,1.,0.,tiny),
('neg_tiny_half',0.,2.,1.,-0.,-tiny),
('max_cancel',0.,2.,1.,M,-M),
('max_same',0.,3.,1.,M,M),
('negative_zero',0.,2.,1.,-0.,-0.),
('mixed_zero',0.,2.,1.,0.,-0.),
('adjacent_bias',0.,2.,1.,1.,math.nextafter(1.,math.inf)),
('odd_tie',0.,2.,1.,math.nextafter(1.,math.inf), math.nextafter(math.nextafter(1.,math.inf),math.inf)),
('subnormal_quarter',0.,4.,1.,tiny,5*tiny),
('opposite_time',-M/2,M/2,tiny,1.,-1.),
('tiny_time',0.,4*tiny,tiny,1.,-1.),
('large_neg',-2.**800,1.,0.,-M,1.),
('last_sample',0.,1.,1.,M,-0.),
('first_sample',0.,1.,0.,-0.,M),
]
rng=random.Random(150026)
for i in range(240):
    exp=rng.randint(-1000,900)
    # Exact representable interior dyadic point, bounded dt.
    a=rng.randint(-200,0)*2.**exp;b=rng.randint(1,200)*2.**exp
    t=(rng.randint(-int(-a/2.**exp),int(b/2.**exp)-1))*2.**exp
    if t==a:t+=2.**(exp-1)
    y0=rng.randint(-2**20,2**20)*2.**rng.randint(-1072,990)
    y1=rng.randint(-2**20,2**20)*2.**rng.randint(-1072,990)
    if all(map(math.isfinite,[a,b,t,y0,y1])) and a<t<b and math.isfinite(b-a):
        cases.append((f'random-{i:03}',a,b,t,y0,y1))
for name,a,b,t,u,v in cases:
    assert a<=t<=b and math.isfinite(b-a)
    if t==a: result=bits(u)
    elif t==b: result=bits(v)
    else:
        f=(t-a)/(b-a); old=(1.-f)*u+f*v
        q=((F(b)-F(t))*F(u)+(F(t)-F(a))*F(v))/(F(b)-F(a))
        if not math.isfinite(old):result='overflow'
        elif q==0 and bits(u)==bits(v)=='8000000000000000':result=bits(-0.)
        elif q!=0 and float(q)==0:result='underflow'
        else:result=bits(float(q))
    print('|'.join([name,*map(bits,[a,b,t,u,v]),result]))
