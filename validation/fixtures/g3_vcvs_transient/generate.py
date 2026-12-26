"""Independent closed-form VCVS transient and energy integral. Python 3, stdlib only."""
import csv, io, sys
from decimal import Decimal as D, localcontext
NAMES=["Cs","Leak","Eamp","Feed","Ct","Load"]
def trajectory(case, n):
    if case not in {"open","load","reverse"} or n not in {256,512,1024}:raise ValueError("fixture")
    with localcontext() as ctx:
        ctx.prec=64
        rs=D(250);r1=D(1000);load=D(0) if case=="open" else D(1)/D(500)
        cap=D("1e-6"); x0=D(".8"); y0=D(".25")
        k=D("-1.75") if case!="reverse" else D("1.75")
        a=1/(r1*cap);b=(1/rs+load)/cap;q=k*x0/(rs*cap*(b-a));p=y0-q
        # x=x0 h, u=k*x0 h, y=q h+p j; h=exp(-at), j=exp(-bt).
        # For u*(u-y)/R, the source absorbed power carries the opposite sign.
        def integral_square(v,w,hh,hj,jj):return v*v*hh+2*v*w*hj+w*w*jj
        names=NAMES if load else NAMES[:-1]
        output=io.StringIO();w=csv.writer(output,lineterminator="\n")
        w.writerow(["t","S","U","T"]+[n+v for n in names for v in ("_V","_A")]+["stored","loss","source"])
        def fmt(v):return f"{v:.21e}" if v else "0"
        for i in range(n+1):
            t=D(i)/(D(n)*512);h=(-a*t).exp();j=(-b*t).exp()
            hh=(1-h*h)/(2*a);hj=(1-h*j)/(a+b);jj=(1-j*j)/(2*b)
            x=x0*h;u=k*x;y=q*h+p*j;feed=(u-y)/rs
            sens=x/r1;drain=load*y;vals=[(x,-sens),(x,sens),(u,-feed),(u-y,feed),(y,feed-drain)]
            if load:vals.append((y,drain))
            ef=(cap*x*x+cap*y*y)/2
            diss=x0*x0/r1*hh+integral_square(k*x0-q,-p,hh,hj,jj)/rs+load*integral_square(q,p,hh,hj,jj)
            source=-(k*x0)/rs*((k*x0-q)*hh-p*hj)
            assert abs(ef-(cap*x0*x0+cap*y0*y0)/2+diss+source)<D("1e-58")
            w.writerow([fmt(z) for z in [t,x,u,y,*[v for pair in vals for v in pair],ef,diss,source]])
        return output.getvalue().encode()
if __name__=="__main__":sys.stdout.buffer.write(trajectory(sys.argv[1],int(sys.argv[2])))
