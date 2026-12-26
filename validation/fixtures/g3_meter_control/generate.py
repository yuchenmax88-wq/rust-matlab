"""Independent closed-form reference; reuse the earlier precision arithmetic, not its circuit or runtime."""
from pathlib import Path
import csv,io,gzip,hashlib,importlib.util
R=Path(__file__).resolve().parent
arithmetic=R.parent/'g3_sine_sources/generate.py'
assert hashlib.sha256(arithmetic.read_bytes()).hexdigest()=='fbb30f2770e446b6d114135b8d26958030564b69b406be9977872492d8bf8f94'
s=importlib.util.spec_from_file_location('finite_sums',arithmetic);x=importlib.util.module_from_spec(s);s.loader.exec_module(x)
D,m,terms,mul,add,prod,sine=x.D,x.m,x.terms,x.mul,x.add,x.prod,x.sine
from inputs import CASES
def raw(c):
    active=c!='standalone';sm=-1 if c=='reverse-meter' else 1;so=-1 if c=='reverse-output' else 1
    vs=sine(D('.5'),D('.75'),250*m.pi,-m.pi/2);flow=mul(vs,D(1)/200);meter=mul(flow,sm);second=terms(D('.002'))
    ictrl=mul(second if c=='split-reference' else meter,D('-1.25')) if active else terms()
    vh=mul(meter,-300) if active else terms();w=mul(vh,so);yr=400;cv=D('.000025');a=1/(yr*cv);forcing=mul(ictrl,so/cv)
    y={k:v/(a+k) for k,v in forcing.items()};y[-a]=D('.09')-sum(y.values())
    ib=add(mul(ictrl,so),mul(y,D(-1)/yr));ih=mul(w,D(-so)/600)
    br={'VS':(vs,mul(flow,-1)),'Feed':(vs,flow),'M':(terms(),meter),'Pump':(terms(),second),'M2':(terms(),second),'Ry':(y,mul(y,D(1)/400)),'Rw':(w,mul(w,D(1)/600)),'Cy':(y,ib)}
    if active:br.update({'F':(mul(y,-so),ictrl),'H':(vh,ih)})
    loss=add(*(prod(*br[v]) for v in ['Feed','Ry','Rw']));ctrl=add(*(prod(*br[v]) for v in ['F','H'])) if active else terms()
    delivered=mul(add(*(prod(*br[v]) for v in ['VS','Pump'])),-1)
    po={'loss':loss,'ctrl':ctrl,'delivered':delivered};keys=set(y)|set(w)|set(vs)
    for u,v in br.values():keys|=set(u)|set(v)
    for v in po.values():keys|=set(v)
    buff=io.StringIO();writer=csv.writer(buff,lineterminator='\n')
    writer.writerow(['time','S','X','K','W','Y']+[name+suffix for name in br for suffix in ['_V','_A']]+['stored','loss','ctrl','delivered'])
    for i in range(1025):
        t=D(i)/262144;ex={k:m.exp(k*t) for k in keys};integ={k:(ex[k]-1)/k if k else t for k in keys}
        def val(term,table=ex):
            z=sum(v*table[k] for k,v in term.items());assert abs(z.imag)<D('1e-46');return z.real
        st=cv*val(y)**2/2;energy=[val(v,integ) for v in po.values()]
        assert abs(st-cv*D('.09')**2/2+energy[0]+energy[1]-energy[2])<D('1e-47')
        vals=[t,val(vs),0,0,val(w),val(y)]+[val(v) for b in br.values() for v in b]+[st]+energy
        writer.writerow([format(float(v),'.17g') for v in vals])
    return buff.getvalue().encode()
if __name__=='__main__':
    H=lambda s:hashlib.sha256(s).hexdigest()
    dig=[H((R/p).read_bytes())+'  '+p for p in ['inputs.py','generate.py','CONTRACT.md','meter.tsv','meter.physics','meter.lock']]
    for case in CASES:
        b=raw(case);(R/(case+'.csv.gz')).write_bytes(gzip.compress(b,compresslevel=9,mtime=0));dig.append(H(b)+'  '+case+'.csv')
    (R/'SHA256SUMS').write_text('\n'.join(dig)+'\n');print(H((R/'SHA256SUMS').read_bytes()))
