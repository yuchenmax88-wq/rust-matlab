"""Switch-bank schematics reduced by KCL/KVL; no RUAT, no deck code."""
from decimal import Decimal as D,localcontext
from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
sp=spec_from_file_location('matrix_math',Path(__file__).resolve().parents[1]/'g3_linear_port/oracle.py');math=module_from_spec(sp);sp.loader.exec_module(math)
CASES=('two-rails','stacked-reverse')
def reference(case,n):
 with localcontext() as ctx:
  ctx.prec=80;stack=case=='stacked-reverse';hs=512//n;T=D(1)/32;base=D(1)/16384
  changes=({385,512,1536,2721,4096},{512,934,1536,1792,4096});grid=sorted(set(range(0,4097,hs))|changes[0]|changes[1])
  r0,r1,r2,r3,r4,c,l=map(D,['3.125','2.375','4.25','2.75','1.625','.1875','.4375']);cache={}
  def transform(h,one,two):
   ky=(h,one,two)
   if ky not in cache:
    rr=1/(1/r1+two/r4);u=D(-1 if stack else 1);w0=u if stack else 0
    mat=[[-(1/r0+1/r2+one/r3)/c,-1/c,u/r0/c,0],[1/l,-rr/l,-w0/l,-1/l],[0]*4,[0]*4];A=[[h*v for v in row] for row in mat];I=math.ident(4)
    cache[ky]=[math.inv([[i-a for i,a in zip(b,row)] for b,row in zip(I,A)]),math.expm(A)]
   return cache[ky]
  def ledger(x,i,uk,wk,one,two):
   v=-uk if stack else uk;w=wk+(v if stack else 0);rr=1/(1/r1+two/r4);a_b=rr*i;sg=D(-1 if stack else 1)
   return {'source_W':v*(v-x)/r0-w*i,'resistor_W':(v-x)**2/r0+x*x*(1/r2+one/r3)+rr*i*i,
           'W1_closed':int(one),'W1_V':sg*(not one)*x,'W1_A':sg*one*x/r3,'W2_closed':int(two),'W2_V':-sg*(not two)*a_b,'W2_A':-sg*two*a_b/r4}
  def trace(continuous):
   x,i,uk,wk,mem=map(D,['-.225','.0875','-.3125','.375','-.1625']);observed=mem;op=(stack,not stack);gc=ev=0;last=0
   for v in grid:
    if v:
     A=transform((v-last)*base,*op)[continuous];old=[x,i,uk,wk];x,i=[sum(a*b for a,b in zip(r,old)) for r in A[:2]]
    left=ledger(x,i,uk,wk,*op);prev=[uk,wk];s=-x if stack else x;tick=v%512==0;ch=sum(v in z for z in changes)
    if tick:
     sc,si=s,i;observed=mem;mem=s;gc+=1
     uk=D('.3375')-D('.625')*s+D('1.125')*i+D('.375')*observed;wk=D('-.21875')+D('.3125')*s-D('.875')*i
    op=tuple(not q if v in z else q for q,z in zip(op,changes));right=ledger(x,i,uk,wk,*op);ev+=int(tick or ch>0)
    d=dict(t=v*base,tick=int(tick),changes=ch,graph=gc,solve=ev,state_C1_V=s,state_L1_A=i,input_C1_V=sc,input_L1_A=si,command_S1_V=uk,command_S2_V=wk,before_S1_V=prev[0],before_S2_V=prev[1],mem_previous_V=observed,energy=(c*x*x+l*i*i)/2)
    for side,p in [('left',left),('right',right)]:d.update({side+'_'+k:w for k,w in p.items()})
    yield d;last=v
  return list(zip(trace(0),trace(1)))
