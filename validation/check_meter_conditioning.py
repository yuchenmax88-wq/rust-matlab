"""Signed, crossing-binade, variable-rate and coupled scale checks on real CLI."""
import csv,io,json,math,subprocess,sys
from decimal import Decimal as D, localcontext
from fractions import Fraction as F
from pathlib import Path
x,old,o=map(lambda a:Path(a).resolve(),sys.argv[1:]);o.mkdir()
H='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'
def run(exe,*args):
    z=subprocess.run([exe,*args],capture_output=True,cwd=o);return z.returncode,json.loads(z.stdout)
def pack(n,db,m):
    (o/(n+'.db')).write_text(H+''.join(f'{k}\t1\t{v}\t{u}\tpending\tformula {n}\tsynthetic only\n' for k,(v,u) in db.items()))
    (o/(n+'.model')).write_text(m)
    rc,d=run(x,'pack',n+'.db',n+'.model',n+'.ruat',*[f'{k}={k}@1' for k in db]);assert rc==0,(n,d)
def waves(z,n,out):
    rc,d=run(z,'project',n+'.ruat',out);assert rc==3,(n,d)
    with open(o/out/'waveforms.csv') as f:return [{k:float(v) for k,v in q.items()} for q in csv.DictReader(f)]
count=wrong=oldwrong=total=0;extra={}
for base in [2**30,-2**30,2**30-2**-10]:
    for n in [64,256,1024]:
        for m in [F(1,4),-F(3,4),F(9,4),F(4*n-1,4),F(4*n+1,4),F(8*n+1,4),F(0)]:
            # Two independent states in one common power source with opposite
            # signs, values near a large positive or negative recorded counter.
            name='e'+str(count);count+=1;B=F(base);p=m*n*F(1,2**22)
            pack(name,{'drive':(float(p),'W')},f'ruat 1\nstep {1/n} {n}\nuse P drive\nstate E {float(B)} J\nstate F {float(-B)} J\nrate E = P\nrate F = -P\ntrace E J\ntrace F J\n')
            for z,lab in [(x,'new'),(old,'old')]:
                a=waves(z,name,name+lab)
                for i,s in enumerate(a):
                    expected=float(B+p*F(i,n));assert s['time_s']==i/n
                    bad=(s['E_J'].hex()!=expected.hex())+(s['F_J'].hex()!=(-expected).hex())
                    if lab=='new':wrong+=bad;total+=2
                    else:oldwrong+=bad
assert wrong==0 and oldwrong>0
# Independent coupled continuous polynomial. k(t)=P*(1-2t) reverses at t=.5;
# F'= (E-B)/tau. Classical RK4 is exact for this polynomial before roundoff.
# A rounded high E in each derivative has <=0.5 largest ULP of E perturbation.
for sign in [1,-1]:
 for n in [64,256,1024]:
    name=f'coupled{sign}_{n}';B=F(sign*2**28);p=F(sign,2**16);tau=F(1,4)
    pack(name,{'power':(float(p),'W'),'accel':(float(-2*p),'W/s'),'zero':(float(B),'J'),'tau':(.25,'s')},
      f'ruat 1\nstep {1/n} {n}\nuse P power\nuse A accel\nuse B zero\nuse T tau\nstate E {float(B)} J\nstate F 0 J\nrate E = P+A*t\nrate F = (E-B)/T\ntrace E J\ntrace F J\n')
    stats={}
    for z,lab in [(x,'new'),(old,'old')]:
      a=waves(z,name,name+lab);ee=ff=0
      for i,s in enumerate(a):
        t=F(i,n);te=B+p*(t-t*t);tf=p*(t*t/2-t*t*t/3)/tau
        ee=max(ee,abs(F(s['E_J'])-te));ff=max(ff,abs(F(s['F_J'])-tf))
        if lab=='new':
          assert s['E_J']==float(te),(name,i,s['E_J'],float(te))
          assert abs(F(s['F_J'])-tf)<=F(math.ulp(float(B)))*t/(2*tau)+F(1,2**65),(name,i,float(ff))
      stats[lab]={'E_abs_J':float(ee),'F_abs_J':float(ff),'end_F_J':a[-1]['F_J']}
    extra[name]=stats
# A varying state-dependent right side, not an exactly integrated polynomial.
# A centred companion (same physical increment, no large baseline) measures
# discretization separately. No bit-exactness claim for the nonlinear/general case.
for n in [64,256,1024]:
    name='decay'+str(n);B=2**30;p=F(1,2**14);tau=F(1,4)
    pack(name,{'power':(float(p),'W'),'zero':(B,'J'),'tau':(.25,'s')},f'ruat 1\nstep {1/n} {n}\nuse P power\nuse B zero\nuse T tau\nstate E {B} J\nstate D 0 J\nrate E = P-(E-B)/T\nrate D = P-D/T\ntrace E J\ntrace D J\n')
    a=waves(x,name,name+'new');b=waves(old,name,name+'old');errs=[]
    with localcontext() as c:
      c.prec=85
      for j,s in enumerate(a):
        t=D(j)/D(n);ref=(D(1)-(D(-4)*t).exp())/D(2**16);e=D.from_float(s['E_J'])-D(B);dd=D.from_float(s['D_J']);eo=D.from_float(b[j]['E_J'])-D(B)
        errs.append((abs(e-ref),abs(dd-ref),abs(eo-ref)))
    vals=list(map(float,map(max,zip(*errs))))
    assert vals[0]<2*math.ulp(B) and vals[1]<1e-11
    extra[name]={'large_baseline_max_J':vals[0],'centred_max_J':vals[1],'old_large_max_J':vals[2]}
# Underflow and ordinary finite/nonfinite cases. Do not silently collect
# unrepresentable subnormal product tails into false zero.
tiny={}
for name,p,h,expected in [('zeroP','0','.75',3),('tinyExact','5e-324','1',3),('tinyHalf','5e-324','.5',2),('tinyThreeQuarter','5e-324','.75',2),('big','1e308','.125',3),('overflow','1e308','2',2)]:
    pack(name,{'power':(p,'W')},f'ruat 1\nstep {h} 2\nuse P power\nstate E 0 J\nrate E = P\ntrace E J\n')
    code,info=run(x,'project',name+'.ruat',name+'new');assert code==expected,(name,code,info)
    assert (o/(name+'new')).exists()==(expected==3)
    tiny[name]=code
print(json.dumps({'constant_cases':count,'constant_observations':total,'old_wrong':oldwrong,'new_wrong':wrong,'coupled':extra,'edge_exit':tiny},indent=2))
