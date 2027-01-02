"""Independent mathematical reference, no radix-2 or product implementation."""
from decimal import Decimal as D, localcontext
import math,itertools,struct
PI=D('3.1415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170679');EPS=2.0**-52
Z=(D(0),D(0));O=(D(1),D(0))
def add(x,y):return(x[0]+y[0],x[1]+y[1])
def mul(x,y):return(x[0]*y[0]-x[1]*y[1],x[0]*y[1]+x[1]*y[0])
def scale(x,k):return(x[0]*k,x[1]*k)
def roots(k,n,inv=False):
 # Integer exact reduction; cardinal values explicit, Taylor series at |theta|<=pi.
 k=(k if inv else -k)%n
 if k==0:return O
 if k*4==n:return(D(0),D(1))
 if k*2==n:return(D(-1),D(0))
 if k*4==3*n:return(D(0),D(-1))
 if k>n//2:k-=n
 t=D(2)*PI*D(k)/D(n);tt=-t*t;s=t;c=D(1);ps=t;pc=D(1)
 for j in range(1,256):
  ps*=tt/D((2*j)*(2*j+1));pc*=tt/D((2*j-1)*(2*j));s+=ps;c+=pc
  if max(abs(ps),abs(pc))<D('1e-90'):break
 else:raise AssertionError('Taylor did not converge')
 return(c,s)
def direct(vals,inv=False):
 n=len(vals)
 if n==0:return []
 with localcontext()as ctx:
  ctx.prec=90;xs=[(D.from_float(x.real),D.from_float(x.imag))for x in vals];rs=[roots(k,n,inv)for k in range(n)];out=[]
  for k in range(n):
   a=Z
   for j,x in enumerate(xs):a=add(a,mul(x,rs[k*j%n]))
   if inv:a=scale(a,D(1)/D(n))
   out.append(complex(float(a[0]),float(a[1])))
  return out
# exact dyadic analytic nonzero multitone plus shifted impulse.
A=(D(1)/2,D(1)/4);B=(-D(1)/4,D(1)/2);C=(D(1)/8,-D(1)/4);IMP=(D(3)/4,-D(3)/8);SHIFT=1937

def analytic_input(n):
 cyc=[O,(D(0),D(1)),(D(-1),D(0)),(D(0),D(-1))];pat=[add(add(A,scale(B,D((-1)**j))),mul(C,cyc[j]))for j in range(4)]
 vals=[pat[j%4]for j in range(n)];vals[SHIFT]=add(vals[SHIFT],IMP);assert all(x!=Z for x in vals)
 return [complex(float(x[0]),float(x[1]))for x in vals]
def analytic_spectrum(n,inv=False):
 # Independent closed form of three exact harmonics plus one shifted impulse at all bins.
 with localcontext()as ctx:
  ctx.prec=90;step=roots(SHIFT,n,inv);q=O;out=[];peaks={0:A,n//2:B,(3*n//4 if inv else n//4):C}
  for k in range(n):
   t=mul(IMP,q)
   if k in peaks:t=add(t,scale(peaks[k],D(n)))
   if inv:t=scale(t,D(1)/D(n))
   out.append(complex(float(t[0]),float(t[1])));q=mul(q,step)
  assert max(abs(q[0]-1),abs(q[1]))<D('1e-78'),q
  return out

def compare(got,expected,source,inv=False,scale_case=False,roundtrip=False):
 assert len(got)==len(expected)==len(source);n=len(got)
 if not n:return dict(max_error=0.,relative_l2=0.,parseval=0.)
 assert all(math.isfinite(x.real)and math.isfinite(x.imag)for x in got)
 L=max(1,math.log2(n));m=max(1.,max(map(abs,source)));e=[abs(x-y)for x,y in zip(got,expected)]
 if roundtrip:
  bound=256*EPS*L*m;assert max(e)<=bound,('roundtrip max',max(e),bound)
 elif scale_case:
  floor=128*EPS*L*math.sqrt(n)*max(map(abs,source))/(n if inv else 1)
  for j,(error,v)in enumerate(zip(e,expected)):
   bound=128*EPS*L*max(1.,abs(v))+floor;assert error<=bound,('bin',j,error,bound,got[j],v)
 else:
  bound=128*EPS*L*max(1.,math.fsum(map(abs,source)))/(n if inv else 1);assert max(e)<=bound,('small max',max(e),bound)
 l2=math.sqrt(math.fsum(v*v for v in e));norm=math.sqrt(math.fsum(abs(x)**2 for x in expected));relative=l2/max(norm,1.)
 assert relative<=(256 if roundtrip else 128)*EPS*L,('relative L2',relative)
 a=math.fsum(abs(x)**2 for x in source);b=math.fsum(abs(x)**2 for x in got);expected_energy=a if roundtrip else a/n if inv else a*n
 energy=abs(b-expected_energy)/max(expected_energy,1.);assert energy<=256*EPS*L,('Parseval',energy)
 return dict(max_error=max(e),relative_l2=relative,parseval=energy)
