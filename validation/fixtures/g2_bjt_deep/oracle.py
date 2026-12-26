import mpmath as mp,json,hashlib
from pathlib import Path
def evaluate(dps):
 mp.mp.dps=dps
 # Match authored binary64s. No RUAT waveform input.
 Is,vt,af,ar,V,R,I=map(mp.mpf,map(float,['1e-18','.026','.99','.5','5.7','100000','1e-8']))
 def pins(b,c):
  f=Is*mp.expm1(b/vt);r=Is*mp.expm1((b-c)/vt)
  return f-r/ar,(1/af-1)*f+(1/ar-1)*r,r-f/af
 def eq(b,c):
  ic,ib,ie=pins(b,c);return ib-I,ic-(V-c)/R
 vb,vc=mp.findroot(eq,(mp.mpf('.72'),mp.mpf('5.6')),tol=mp.mpf(10)**(-dps+12),maxsteps=1000)
 ic,ib,ie=pins(vb,vc)
 return [vb,vc,ic,ib,ie,vc*ic+vb*ib,(vb-vc)/vt]
a=evaluate(90);b=evaluate(160)
assert max(abs(x-y) for x,y in zip(a,b))<=mp.mpf('1e-70')
assert -200<=b[-1]<=-180
print(json.dumps(dict(zip(['vb','vc','ic','ib','ie','power','reverse_bias_over_vt'],map(lambda x:mp.nstr(x,85),b))),indent=2))
