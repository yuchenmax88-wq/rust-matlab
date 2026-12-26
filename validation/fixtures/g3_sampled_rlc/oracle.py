"""Independent two-state RLC exact/BE oracle; no runtime or outputs imported."""
from decimal import Decimal as D,localcontext

# topology,R,C,L,initial signed vc/iL,initial source,ref,K,cap/coil/source orientation
P={
 'series':('series','1.75','0.15625','0.375','-0.21875','0.11875','-0.3125','0.4125','1.625',1,1,1),
 'parallel':('parallel','3.25','0.1875','0.4125','0.1875','-0.1625','0.275','-0.21875','1.375',1,1,1),
 'reverse-storage':('series','2.125','0.21875','0.34375','0.09375','-0.10625','0.3375','-0.3625','-1.875',-1,-1,1),
 'reverse-source':('parallel','2.75','0.14375','0.53125','-0.24375','0.1125','-0.4125','0.2875','-1.25',1,1,-1),
}
COLUMNS='time_s,tick,capacitor_V,inductor_A,command_V,applied_V,before_update_capacitor_V,before_update_inductor_A,before_update_drive_V,capacitor_stored_J,inductor_stored_J,left_source_W,left_resistors_W,left_capacitor_W,left_inductor_W,right_source_W,right_resistors_W,right_capacitor_W,right_inductor_W'
def matmul(a,b):
    return [[sum(a[i][k]*b[k][j] for k in range(2)) for j in range(2)] for i in range(2)]
def exp2(a):
    ident=[[D(1),D(0)],[D(0),D(1)]]
    assert max(sum(abs(x) for x in row) for row in a)<1
    acc,term=ident,ident
    for n in range(1,150):
        term=[[x/n for x in row] for row in matmul(term,a)]
        acc=[[acc[i][j]+term[i][j] for j in range(2)] for i in range(2)]
        if max(abs(x) for row in term for x in row)<D('1e-84'):return acc
    raise ArithmeticError('Taylor failed')
def be2(a):
    a,b,c,d=1-a[0][0],-a[0][1],-a[1][0],1-a[1][1]
    det=a*d-b*c
    return [[d/det,-b/det],[-c/det,a/det]]
def reference(case,sub):
    with localcontext() as ctx:
        ctx.prec=80
        topo,*params=P[case]
        r,c,l,v0,i0,u0,ref,k,sc,sl,sd=map(D,params)
        h=D(1)/32/sub
        A=([[0,1/c],[-1/l,-r/l]] if topo=='series' else [[-1/(r*c),-1/c],[1/l,0]])
        Ah=[[h*a for a in row] for row in A]
        def powers(v,i,w):
            if topo=='series':
                return [w*i,r*i*i,v*i,(w-r*i-v)*i]
            isrc=(w-v)/r
            return [w*isrc,r*isrc**2,v*(isrc-i),v*i]
        def trace(matrix):
            v,i,u=v0*sc,i0*sl,u0
            for n in range(8*sub+1):
                w=sd*u
                if n:
                    vinf,iinf=(w,0) if topo=='series' else (0,w/r)
                    v,i=(base+row[0]*(v-vinf)+row[1]*(i-iinf) for base,row in zip((vinf,iinf),matrix))
                left=powers(v,i,w);old=u
                tick=int(n%sub==0)
                if tick:u=k*(ref-sc*v)
                yield [n*h,tick,sc*v,sl*i,u,u,sc*v,sl*i,old,c*v*v/2,l*i*i/2,*left,*powers(v,i,sd*u)]
        return list(zip(trace(exp2(Ah)),trace(be2(Ah))))
