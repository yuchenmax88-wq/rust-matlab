"""Exact scalar RC solution; separate branch laws and exact energy integrals. No RUAT."""
from decimal import Decimal as D, localcontext
import csv,io,sys
CASES=('rail','floating','reversed','current-only','voltage-only')
def trajectory(case,n):
    if case not in CASES or n not in (256,512,1024):raise ValueError('unknown input')
    with localcontext() as ctx:
        ctx.prec=64
        vf=case!='current-only';ii=case!='voltage-only';sh=case not in ('reversed','voltage-only')
        rb=D(100) if case=='floating' else D(0);rf=D(200);rg=D(1000);cap=D('5e-6')
        # e is U minus the return-node potential. iout is defined T→Z.
        e=D('-1.25') if case in ('floating','reversed') else D('1.25')
        iout=D('0') if not ii else (D('.002') if case=='rail' else D('-.002'))
        y0=D('.65') if case in ('floating','reversed') else D('-.4')
        gs=1/(rb+rf) if vf else D(0);gl=1/rg if sh else D(0);a=(gs+gl)/cap
        mean=(gs*e-iout)/(gs+gl);dc=y0-mean
        names=['Ct']+(['Vsrc','Feed'] if vf else [])+(['Return'] if rb else [])+(['Load'] if sh else [])+(['Isrc'] if ii else [])
        nodes=['T']+(['U'] if vf else [])+(['B'] if rb else [])
        buf=io.StringIO();w=csv.writer(buf,lineterminator='\n');w.writerow(['t',*nodes,*[k+s for k in names for s in ('_V','_A')],'stored','loss','delivered'])
        def fmt(v):return f'{v:.21e}' if v else '0'
        for j in range(n+1):
            t=D(j)/(256*n);h=(-a*t).exp();z1=(1-h)/a;z2=(1-h*h)/(2*a)
            def integ(c,d):return c*t+d*z1
            def sq(c,d):return c*c*t+2*c*d*z1+d*d*z2
            y=mean+dc*h;f0=gs*(e-mean);f1=-gs*dc;feed=f0+f1*h
            base=-rb*feed;u=e+base;ir=gl*y;ic=feed-ir-iout
            branch={'Ct':(y,ic),'Feed':(u-y,feed),'Return':(base,-feed),'Load':(y,ir)}
            branch['Vsrc']=(e,-feed) if case!='reversed' else (-e,feed)
            branch['Isrc']=(-y,-iout) if case=='floating' else (y,iout)
            loss=(rb+rf)*sq(f0,f1)+gl*sq(mean,dc)
            delivered=e*integ(f0,f1)-iout*integ(mean,dc)
            assert abs(cap*(y*y-y0*y0)/2+loss-delivered)<D('1e-55')
            values={'T':y,'U':u,'B':base}
            w.writerow([fmt(z) for z in [t,*[values[k] for k in nodes],*[z for k in names for z in branch[k]],cap*y*y/2,loss,delivered]])
        return buf.getvalue().encode()
if __name__=='__main__':sys.stdout.buffer.write(trajectory(sys.argv[1],int(sys.argv[2])))
