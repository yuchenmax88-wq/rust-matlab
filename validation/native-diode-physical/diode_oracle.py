"""Independent 120-digit Decimal Shockley and physical energy oracle (no product import).
Generate frozen Rust reference constants, exact model descriptions, and intentionally
unsupported CLI carriers. The direct accepted stage consumes only initial known guess."""
from decimal import Decimal as D, getcontext
import argparse,json,struct
from pathlib import Path
getcontext().prec=120
DU=Path(__file__).resolve().parent
ZERO=D(0);ONE=D(1);IS=ONE/16;NVT=ONE
def d(x):return x if isinstance(x,D) else D(x)
def shock(v,s=IS,n=NVT):return s*((v/n).exp()-ONE)
def bits(v):return f'0x{struct.unpack(">Q",struct.pack(">d",float(v)))[0]:016x}'
def p(v,src,res,diode,c=ZERO,l=ZERO,ec=ZERO,el=ZERO):
 assert diode>=0
 # Independent energy conservation at 120-digit precision; no product threshold.
 assert abs(src-res-diode-c-l)<=D('1e-110')*max(ONE,abs(src),abs(res),abs(diode),abs(c),abs(l))
 return [src,res,diode,c,l,ec,el]
def fixed(v,s=IS,n=NVT,reverse=False,inject=ZERO,second=False):
 v=d(v);drop=-v if reverse else v;i=shock(drop,s,n);i2=shock(-drop,s*2,n*2) if second else ZERO
 curr=(-i if reverse else i)+(i2 if reverse else -i2)
 branch=inject-v-curr
 wd=drop*i-drop*i2
 src=-v*branch+v*inject
 return dict(x=[v,branch],p=p(v,src,v*v,wd),kind=0,e=[])
def deriv(y,prev,older,h,hp):
 if older is None:return (y-prev)/h
 rho=h/hp
 return ((ONE+2*rho)/(ONE+rho)*(y-prev)-rho*rho/(ONE+rho)*(prev-older))/h
def energy(v,c,l,prev,older,h,hp,src,res,loss):
 V0,C0,L0=prev;V1,C1,L1=older if older else (None,None,None)
 ec=(v*v-V0*V0)/2;el=(l*l-L0*L0)/2
 dc=h*v*c-ec;dl=h*v*l-el
 assert abs(h*src-h*res-h*loss-ec-el-dc-dl)<=D('1e-110')*max(ONE,abs(src))
 kind=1 if older is None else (2 if h==hp else 3)
 g=lambda a,b:(a*a+(2*a-b)**2)/4
 gc=g(v,V0)-g(V0,V1) if kind==2 else ZERO
 gl=g(l,L0)-g(L0,L1) if kind==2 else ZERO
 gd=(v-2*V0+V1)**2/4 if kind==2 else ZERO
 ld=(l-2*L0+L1)**2/4 if kind==2 else ZERO
 return kind,[h*src,h*res,h*loss,ec,el,dc,dl,gc,gl,gd,ld]
def mixed_rcl(vs,ts):
 vs=list(map(d,vs));ts=list(map(d,ts));refs=[];storage=[]
 for k,v in enumerate(vs):
  if not k:c=l=ZERO;h=hp=None
  else:
   prev=storage[-1];old=storage[-2] if k>1 else None
   h=ts[k]-ts[k-1];hp=ts[k-1]-ts[k-2] if k>1 else None
   c=deriv(v,prev[0],old[0] if old else None,h,hp)
   if not old:l=prev[2]+h*v
   else:
    rho=h/hp
    l=prev[2]+(h*v+rho*rho/(ONE+rho)*(prev[2]-old[2]))/((ONE+2*rho)/(ONE+rho))
  i=shock(v);loss=v*i;res=v*v;branch=-(v+i+c+l);src=-v*branch
  kind,e=(0,[]) if not k else energy(v,c,l,storage[-1],storage[-2] if k>1 else None,h,hp,src,res,loss)
  refs.append(dict(x=[v,branch,c,l],p=p(v,src,res,loss,v*c,v*l,v*v/2,l*l/2),kind=kind,e=e));storage.append((v,c,l))
 return refs
def root_of_rc(current,prev,older,h,hp):
 # F(v)=v+Shockley(v)+C*dV/dt−I is strictly increasing for these
 # positive R,C,Is,nVT and BE/BDF2 leading coefficient.
 def f(v):return v+shock(v)+deriv(v,prev,older,h,hp)-current
 lo,hi=D(-2),D(2);assert f(lo)<0<f(hi)
 for _ in range(450):
  mid=(lo+hi)/2
  if mid==lo or mid==hi:return mid
  if f(mid)>0:hi=mid
  else:lo=mid
 return (lo+hi)/2
def mixed_rc(amps,ts):
 amps=list(map(d,amps));ts=list(map(d,ts));refs=[];storage=[]
 for k,current in enumerate(amps):
  if not k:v=c=ZERO;h=hp=None;assert current==0
  else:
   prev=storage[-1];old=storage[-2] if k>1 else None
   h=ts[k]-ts[k-1];hp=ts[k-1]-ts[k-2] if k>1 else None
   v=root_of_rc(current,prev[0],old[0] if old else None,h,hp);c=deriv(v,prev[0],old[0] if old else None,h,hp)
  loss=v*shock(v);r=v*v;src=v*current
  kind,e=(0,[]) if not k else energy(v,c,ZERO,storage[-1],storage[-2] if k>1 else None,h,hp,src,r,loss)
  refs.append(dict(x=[v,c],p=p(v,src,r,loss,v*c,ZERO,v*v/2,ZERO),kind=kind,e=e));storage.append((v,c,ZERO))
 return refs
def models():
 return {
 'forward':[fixed(ONE)],'reverse':[fixed(-ONE)],'zero':[fixed(ZERO)],
 'reverse_terminal':[fixed(ONE,reverse=True)],
 'source_absorbs':[fixed(ONE,inject=D(2))],
 'two_diodes':[fixed(ONE,second=True)],
 'mixed_rcl_fixed':mixed_rcl([0,ONE/4,D(5)/8,ONE/8],[0,1,2,3]),
 'mixed_rcl_unequal':mixed_rcl([0,ONE/4,D(3)/8],[0,1,D(3)/2]),
 'mixed_rc_current_fixed':mixed_rc([0,ONE/4,-ONE/8],[0,1,2]),
 'mixed_rc_current_unequal':mixed_rc([0,ONE/4,D(3)/8],[0,1,D(3)/2]),
 'wide': [fixed(ONE/4)],
 }
def rust(ref):
 lines=[]
 for name,states in ref.items():
  lines.append(f'const {name.upper()}: &[StateRef] = &[')
  for s in states:
   x=', '.join(map(bits,s['x']));p=', '.join(map(bits,s['p']));e=', '.join(map(bits,s['e']))
   lines.append('    StateRef { x: &['+x+'], p: ['+p+'], kind: '+str(s['kind'])+', e: &['+e+'] },')
  lines.append('];')
 # Direct extreme actual q=1, current is round-nearest from independent Decimal.
 for name,exp in [('SMALL',-600),('BIG',700)]:
  v=D(2)**exp;i=shock(v,v,v)
  lines.append(f'const {name}_V: f64 = f64::from_bits({bits(v)});')
  lines.append(f'const {name}_CURRENT: f64 = f64::from_bits({bits(i)});')
 return '\n'.join(lines)+'\n'
def carriers(out,ref):
 # A valid diode-bearing R + clamp + diode deck, both canonical carriers.
 # Intentionally unsupported in direct-only stage, not a request to solve.
 NA=2**64-1
 x=list(map(float,ref['forward'][0]['x']))
 with (out/'forward.nvmna').open('wb') as f:
  uq=lambda z:f.write(struct.pack('<%dQ'%len(z),*z));fq=lambda z:f.write(struct.pack('<%dd'%len(z),*z))
  f.write(b'NVMNA001');uq([1,3,4,1,2,1,2])
  uq([1,0,1,NA,NA,0,0,1,NA,NA,6,0,1,NA,NA]);fq([99,1,float(IS),float(NVT)])
  uq([0]);fq([0,1]);fq([1,1]);fq([0]);uq([0]);fq(x)
 (out/'forward.txt').write_text(f'NVMNATEXT1 1 3 4 1 2 1 2\n[topology]\nV 0 gnd\nR 0 gnd\nD 0 gnd\n[parameters]\n0 99 V\n1 1 ohm\n2 {IS} A {NVT} V\n[driven]\n0\n[knots]\n0 s\n1 s\n[amplitudes]\n1 V\n1 V\n[targets]\n0 s\n[methods]\nInitial\n[guess]\n{x[0]} V\n{x[1]} A\n[end]\n')
def main():
 p=argparse.ArgumentParser();p.add_argument('--prepare',type=Path,required=True);a=p.parse_args();out=a.prepare;out.mkdir(parents=True,exist_ok=True);ref=models()
 (out/'reference.json').write_text(json.dumps(ref,default=str,indent=2)+'\n');(out/'reference.rs').write_text(rust(ref));carriers(out,ref)
 for name,states in ref.items():print(name,len(states),[str(q)[:25] for q in states[-1]['x']])
if __name__=='__main__':main()
