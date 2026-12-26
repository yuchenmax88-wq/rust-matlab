"""Analytic values independent of RUAT, for the original and pending-source RC steps."""
from decimal import Decimal as D,localcontext
from pathlib import Path
import sys,json
with localcontext() as ctx:
 ctx.prec=70;out={}
 for r in [1000,1500]:
  a=[];q=D(r)
  for i in range(501):
   t=D(i)/100000;x=(-t/(q*D('0.000001'))).exp();a.append([str(t),str(5*(1-x)),str(5*x/q)])
  out[str(r)]=a
 Path(sys.argv[1]).write_text(json.dumps({'reference':'independent analytic RC solution, synthetic','cases':out,'absV':'3e-8','absA':'1e-10'},indent=2)+'\n')
