"""Frozen 70-digit analytical RC solution. Does not read or run RUAT."""
from decimal import Decimal as D, localcontext
from pathlib import Path
import json,sys
def at(t,r,c):
 k=(-t/(r*c)).exp();return [str(D(5)*(1-k)),str(D(5)*k/r)]
def table():
 with localcontext() as ctx:
  ctx.prec=70
  rr=list(map(D,('625.5','975.25','1888.75')));cc=list(map(D,('0.00000085','0.000001325')))
  return {'source':'analytic unit DC step; linear RC; lab-independent mathematical model','rows':[[str(D(i)/100000),*at(D(i)/100000,D(1000),D('0.000001'))] for i in range(501)],'grid':[[str(r),str(c),*at(D('.005'),r,c)] for r in rr for c in cc],'script_outer_product':[str(r*c) for r in rr for c in cc],'bound_V':'3e-8','bound_A':'1e-10','clock_bound_s':'1e-18'}
if __name__=='__main__':Path(sys.argv[1]).write_text(json.dumps(table(),indent=2)+'\n')
