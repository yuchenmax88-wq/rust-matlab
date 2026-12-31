"""Independent exact-stream aggregation reference; not a product implementation.
Original R1 failure retained, physics/tolerance/fixture unchanged. Integer Fraction
sums of explicitly rounded measured powers define aggregate center targets."""
from decimal import Decimal as D, getcontext
from fractions import Fraction as F
import json, math, struct
from pathlib import Path
getcontext().prec=120
D0=Path(__file__).resolve().parent
V=.25
I=float(((D(1)/4).exp()-1)/16)
BRANCH=float(-D(1)/4-((D(1)/4).exp()-1)/16)
INJECT=.5
ABS_BRANCH=float(D(1)/2-D(1)/4-((D(1)/4).exp()-1)/16)
P=[-V*BRANCH,V*V,V*I]
P_INJECT=[-V*ABS_BRANCH,V*INJECT]
def raw(x):return struct.pack('>d',x).hex()
def f(x):return F.from_float(x)
def upper(a,b):
 s=a+b;z=s-a;r=(a-(s-z))+(b-z)
 return math.nextafter(s,math.inf) if r>0 else s
def fast(a,b):
 hi,lo=(a,b) if abs(a)>=abs(b) else (b,a)
 s=hi+lo;return s,lo-(s-hi)
def naive(s,b):
 a,e=s;y,rem=fast(a,b)
 return (y,math.nextafter(e+abs(rem),math.inf) if rem else e)
def twolayer(s,b):
 a,t,e=s;y,r=fast(a,b);t,r2=fast(t,r)
 return (y,t,math.nextafter(e+abs(r2),math.inf) if r2 else e)
def finish(s):
 h,t,b=s;y,r=fast(h,t)
 return y,upper(b,abs(r))
def repeated(n,terms):
 # exact ideal measured category totals, central RN values and real category
 # rounding bound derived without accumulating the old primary loss.
 ss=[n*f(x) for x in terms]
 b=ss[0]-ss[1]-ss[2];scale=sum(map(abs,ss))
 ce=list(map(float,ss));ce_b=f(ce[0])-f(ce[1])-f(ce[2])
 ideal_bound=abs(ce_b)+sum(abs(f(c)-s) for c,s in zip(ce,ss))
 states=[(0.,0.,0.) for _ in terms];old=[(0.,0.)for _ in terms];old_scale=0.
 for _ in range(n):
  for j,x in enumerate(terms):
   states[j]=twolayer(states[j],x);old[j]=naive(old[j],x);old_scale=upper(old_scale,abs(x))
 results=list(map(finish,states))
 assert [r[0] for r in results]==ce
 for (c,e),s in zip(results,ss):assert abs(f(c)-s)<=f(e)
 old_balance=naive(naive(naive((0.,0.),old[0][0]),-old[1][0]),-old[2][0])
 old_bound=upper(upper(abs(old_balance[0]),old_balance[1]),upper(upper(old[0][1],old[1][1]),old[2][1]))
 threshold=64*2**-52*old_scale
 return {"n":n,"measured_powers_hex":[raw(t) for t in terms],"exact_totals":[str(x) for x in ss],"center_hex":[raw(x) for x in ce],
 "center_values":ce,"exact_signed_balance":str(b),"exact_signed_balance_float":float(b),"exact_scale":str(scale),"relative_64eps_exact_threshold":float(scale*F(64,2**52)),
 "rounded_category_balance_bound":float(ideal_bound),"two_level_center_tail_bound":[[c,e]for c,e in results],"old_category_values_and_loss":old,"old_global_bound":old_bound,"old_threshold":threshold}
def mixed(n):
 assert n%2==0
 # Half the clamps sink current from independent injected source. Both source
 # signs appear in each overall category, while voltage and diode power remain.
 total=n//2*(f(P[0])+f(P_INJECT[0])+f(P_INJECT[1]))
 r=n*f(P[1]);di=n*f(P[2])
 for order in (False,True):
  s=(0.,0.,0.)
  for j in (range(n-1,-1,-1) if order else range(n)):
   for x in (P_INJECT if j%2 else [P[0]]):s=twolayer(s,x)
  c,e=finish(s)
  assert c==float(total) and abs(f(c)-total)<=f(e)
 return dict(n=n,branch_hex=raw(BRANCH),absorbing_branch_hex=raw(ABS_BRANCH),literal_measured_source_terms_hex=[raw(P[0]),raw(P_INJECT[0]),raw(P_INJECT[1])],source_center_hex=raw(float(total)),source_center=float(total),resistor_center=float(r),diode_center=float(di),exact_signed_balance=str(total-r-di))
def main():
 report={"independent_law_current_hex":raw(I),"wide_reference":repeated(100000,P),"signed_mixed_4096":mixed(4096)}
 # Actual library approximations may round the independent law to adjacent
 # f64; unchanged frozen ideal remains authoritative. For the diagnostic,
 # even full existing 256EPS numerical reference envelope leaves true
 # represented aggregate power balance far below unchanged strict 64EPS.
 power=f(P[2]);margin=abs(f(P[0])-f(P[1])-power)+F(256,2**52)*abs(power)
 threshold=F(64,2**52)*(abs(f(P[0]))+abs(f(P[1]))+abs(power)*(1-F(256,2**52)))
 assert margin<threshold
 report["worst_reference_law_envelope_ratio"] = float(margin/threshold)
 (D0/'aggregate_reference.json').write_text(json.dumps(report,indent=2)+'\n')
 print(json.dumps(report,indent=2))
if __name__=='__main__':main()
