"""Source-independent exact BE full versus two half steps and nonlinear RC Decimal reference."""
from fractions import Fraction as F
from decimal import Decimal as D,getcontext
from pathlib import Path
import struct,json,math
getcontext().prec=120
def bits(v):return f'0x{struct.unpack(">Q",struct.pack(">d",float(v)))[0]:016x}'
def rc(y0,d0,dm,d1):
 def step(y,drive,h):
  v=(y+h*drive)/(1+h);i=(v-y)/h
  return [v,i]
 c=step(y0,d1,F(1));m=step(y0,dm,F(1,2));f=step(m[0],d1,F(1,2))
 return [[y0,d0-y0],c,m,f]
def rl(y0,d0,dm,d1):
 # Series V source drives R and L; node 0=rail, node 1=inductor voltage;
 # branch 0 source current=-i, branch 1 L current=i.
 out=[]
 for drive,(i,vl) in zip([d0,d1,dm,d1],rc(y0,d0,dm,d1)):
  out.append([drive,drive-i,-i,i]); assert drive-i==vl
 return out
def rcl():
 # One voltage-clamped node; R,C,L all unity. V(t)=2t.
 # Current of capacitor =2 both coarse and fine, inductor full=2,
 # half=0.5, fine=1.5. V source current negative sum.
 return [[F(0)]*4,[F(2),F(-6),F(2),F(2)],[F(1),F(-7,2),F(2),F(1,2)],[F(2),F(-11,2),F(2),F(3,2)]]
def nonlinear():
 # C=R=1, Is=1/16, nVT=1. Drive I(t)=t/4, PWL exact midpoint.
 def step(y,drive,h):
  def residual(v):return v+(v.exp()-1)/16+(v-y)/h-drive
  lo,hi=D(-1),D(1);assert residual(lo)<0<residual(hi)
  for _ in range(440):
   mid=(lo+hi)/2
   if mid in (lo,hi):break
   if residual(mid)>0:hi=mid
   else:lo=mid
  v=(lo+hi)/2
  return [v,(v-y)/h]
 c=step(0,D(1)/4,D(1));m=step(0,D(1)/8,D(1)/2);f=step(m[0],D(1)/4,D(1)/2)
 return [[D(0),D(0)],c,m,f]
def main():
 cases={'rc':rc(F(0),F(5),F(3),F(1)),'rl':rl(F(0),F(5),F(3),F(1)),'rcl':rcl(),'diode_rc':nonlinear()}
 nodes={'rc':1,'rl':2,'rcl':1,'diode_rc':1}
 data={}
 lines=[]
 for k,a in cases.items():
  diff=[abs(x-y) for x,y in zip(a[1],a[3])]
  data[k]={'nodes':nodes[k],'states':a,'difference':diff,'bits':[[bits(x) for x in v] for v in a]}
  lines.append('const '+k.upper()+': [&[u64];4] = ['+', '.join('&['+', '.join(bits(x) for x in v)+']' for v in a)+'];')
 # exact equality and one-ULP below, product+sum rounding witness where
 # naive IEEE threshold rounds upward and must not accept a true larger diff.
 a=F(1,2);r=F(1,16);m=F(1);eq=F(7,16)
 assert eq+r*m==a
 data['threshold']={'absolute_equal':str(eq),'relative':str(r),'max':str(m),'diff':str(a),'absolute_below_bits':bits(math.nextafter(float(eq),0)),'exact_below':str(F.from_float(math.nextafter(float(eq),0))+r*m)}
 assert F(data['threshold']['exact_below'])<a
 p=Path(__file__).resolve().parent
 (p/'reference.json').write_text(json.dumps(data,default=str,indent=2)+'\n')
 (p/'reference.rs').write_text('\n'.join(lines)+'\n')
 for k,v in data.items():print(k,str(v)[:160])
if __name__=='__main__':main()
