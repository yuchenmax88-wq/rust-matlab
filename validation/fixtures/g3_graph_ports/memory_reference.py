"""Frozen observation extension; predicted memory from independent step references only."""
from decimal import Decimal as D,localcontext
def references(refs,params,index):
 with localcontext() as ctx:
  ctx.prec=80
  plant,mode,_,_,_,_,ref,_,_,memory,ki,bias,*_=params
  ref,memory,ki,bias=map(D,(ref,memory,ki,bias))
  queue=memory;iq=bias
  for pair in refs:
   _,tick,x,u,_,_=pair[index]
   if tick:
    past=queue;integ=iq
    err=ref-x;queue=u if mode=='rec' else err
    if mode=='two':iq=integ+D('0.03125')*ki*err
   yield [integ,past] if mode=='two' else [past]
