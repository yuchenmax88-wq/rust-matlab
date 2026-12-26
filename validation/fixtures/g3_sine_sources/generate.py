"""Independent exp-polynomial RC solution. Generation ONLY: mpmath; the CLI gate reads gzipped frozen CSV with stdlib."""
from pathlib import Path
import csv,gzip,hashlib,io
import mpmath as m
m.mp.dps=55
D=m.mpf;Z=m.mpc(0);j=m.j
R=Path(__file__).resolve().parent
def terms(p=0): return {Z:m.mpc(p)}
def add(*args):
    r={}
    for t in args:
        for k,v in t.items():r[k]=r.get(k,0)+v
    return r
def mul(t,s):return {k:v*s for k,v in t.items()}
def prod(t,u):
    v={}
    for a,b in t.items():
        for c,d in u.items():v[a+c]=v.get(a+c,0)+b*d
    return v
def sine(offset,peak,omega,phase):
    h=peak*m.exp(j*phase)/(2*j)
    return {Z:m.mpc(offset),j*omega:h,-j*omega:m.conj(h)}
def make(c):
    voltage=c!='current-only'; cur=c!='voltage-only'; shunt=c in ['mixed','current-only']
    cv=D('0.000020'); g=D('0.004') if voltage else D(0); gl=D('0.001') if shunt else D(0); a=(g+gl)/cv
    vs=sine(D('.2'),D('1.3'),2*m.pi*47,m.pi/6) if voltage else terms()
    ii=sine(D('-.0004'),D('.0012'),D(240),D('-.75')) if cur else terms()
    p=-1 if c=='reversed' else 1
    u=mul(vs,p);out=mul(ii,p)
    forcing=mul(add(mul(u,g),mul(out,-1)),1/cv);y={k:v/(a+k) for k,v in forcing.items()};y[-a]=D('-.25')-sum(y.values())
    vr=add(u,mul(y,-1));feed=mul(vr,g);load=mul(y,gl);ic=add(feed,mul(load,-1),mul(out,-1))
    b={'Ct':(y,ic)}
    if voltage:b.update({'Vdrive':(vs,mul(feed,-p)),'Feed':(vr,feed)})
    if shunt:b['Load']=(y,load)
    if cur:b['Idrive']=(mul(y,p),ii)
    loss=add(mul(prod(vr,vr),g),mul(prod(y,y),gl))
    power=mul(add(*[prod(v,i) for k,(v,i) in b.items() if k in ['Vdrive','Idrive']]),-1)
    expkeys=set(loss)|set(power)|set(y)|set(u)
    for v,i in b.values():expkeys|=set(v)|set(i)
    buf=io.StringIO();w=csv.writer(buf,lineterminator='\n');w.writerow(['t','T']+(['U'] if voltage else [])+[k+s for k in b for s in ('_V','_A')]+['stored','loss','delivered'])
    for idx in range(1025):
        t=D(idx)/32768;ex={k:m.exp(k*t) for k in expkeys};it={k:(ex[k]-1)/k if k else t for k in set(loss)|set(power)}
        def sample(term,lookup=ex):
            v=sum(co*lookup[k] for k,co in term.items());assert abs(v.imag)<D('1e-45');return v.real
        yt=sample(y);diss=sample(loss,it);energy=cv*yt**2/2;src=sample(power,it)
        assert abs(energy-cv*D('-.25')**2/2+diss-src)<D('1e-47')
        vals=[t,yt]+([sample(u)] if voltage else [])+[sample(p) for vi in b.values() for p in vi]+[energy,diss,src]
        w.writerow([format(float(v),'.17g') for v in vals])
    return buf.getvalue().encode()
if __name__=='__main__':
    h=lambda b:hashlib.sha256(b).hexdigest()
    ls=[h((R/p).read_bytes())+'  '+p for p in ['CONTRACT.md','generate.py']]
    for c in ('mixed','reversed','current-only','voltage-only'):
        b=make(c);(R/(c+'.csv.gz')).write_bytes(gzip.compress(b,compresslevel=9,mtime=0));ls.append(h(b)+'  '+c+'.csv')
    (R/'SHA256SUMS').write_text('\n'.join(ls)+'\n');print('mpmath',m.__version__,h((R/'SHA256SUMS').read_bytes()))
