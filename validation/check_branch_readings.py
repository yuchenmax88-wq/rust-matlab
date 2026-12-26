"""Independent Decimal80 BE oracle for the v13 synthetic sampled branch-reading circuit.

No production matrix stamps, Newton iterations, graph runtime or output values
enter the reference calculation. This qualifies the discrete equation and
event contract only, not continuous convergence or general mixed simulation.
"""
from decimal import Decimal as D, localcontext
from pathlib import Path
import csv
import hashlib
import importlib.util
import io
import json
import subprocess
import sys

if len(sys.argv)!=4:
    raise SystemExit("usage: check_branch_readings.py NEW_CLI BASELINE_CLI NEW_OUT")
cli, baseline, out=(Path(x).resolve() for x in sys.argv[1:])
out.mkdir(exist_ok=False)
fixture=Path(__file__).resolve().parent/"fixtures/g3_multirate"
spec=importlib.util.spec_from_file_location("old_fixture",fixture/"circuits.py")
generator=importlib.util.module_from_spec(spec)
spec.loader.exec_module(generator)
old="ruat-feedback-bindings 11\nprofile sampled-native-multirate\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\nplant timed-holds multiport\n"
prior="ruat-feedback-bindings 12\nprofile sampled-native-hybrid-multirate\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\nplant hybrid-timed-holds multiport\n"
new="ruat-feedback-bindings 13\nprofile sampled-native-hybrid-branch-readings\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\nplant hybrid-timed-branch-readings multiport\n"
def sha(b):return hashlib.sha256(b).hexdigest()
def run(binary,op,args,exit):
    r=subprocess.run([binary,"workbench","physical-project-"+op,*args],capture_output=True,timeout=60)
    assert r.returncode==exit,(op,exit,r.returncode,r.stderr[:600],r.stdout[:200])
    if exit==2: assert r.stderr and not r.stdout
    return r

def source(n,variant,sign):
    net,db,lock,graph,binding=generator.make(n=n,variant=variant,fault="diode")
    assert binding.startswith(old)
    if sign==-1:
        assert "diode D1 A G " in net and "D1:A:G:" in db and "D1:A:G:" in lock
        net=net.replace("diode D1 A G ","diode D1 G A ")
        db=db.replace("D1:A:G:","D1:G:A:")
        lock=lock.replace("D1:A:G:","D1:G:A:")
    alpha=next(line.split()[1] for line in graph.splitlines() if line.startswith("block ") and line.endswith(" sum V ++++"))
    graph=graph.replace(f"block {alpha} sum V ++++\n",f"block {alpha} sum V +++++\n")
    at=graph.index("wire ")
    graph=graph[:at]+"block feedI constant A 0\nblock feedHold hold A 0.0625\nblock feedGain gain V -0.5 V/A A\n"+graph[at:]
    graph+=f"wire feedI feedHold\nwire feedHold feedGain\nwire feedGain {alpha}.4\n"
    binding=new+binding[len(old):]
    at=binding.index("drive ")
    binding=binding[:at]+"sense resistor-current R0 U A -> feedI\n"+binding[at:]
    binding=binding.replace("[controller-database]\n","parameter feedHold.period branchClock@1\nparameter feedGain.gain branchGain@1\n[controller-database]\n")
    binding+="branchClock\t1\t0.0625\ts\tdemo\tSynthetic branch reading\trole=feedHold.period; Shared clock\nbranchGain\t1\t-0.5\tV/A\tdemo\tSynthetic branch reading\trole=feedGain.gain; Signed conversion\n"
    return net,db,lock,graph,binding

def prepare(path, values):
    path.mkdir()
    for name,data in zip(("net","db","lock","graph","binding"),values,strict=True):
        (path/name).write_text(data)
    pack=path/"p.ruap"
    run(cli,"pack-mixed",[path/"db",path/"net",path/"lock",pack],0)
    return pack

def references(n,sign):
    z=D(0);C=D("0.1875");L=D("0.4375")
    R0,R1,R2,Rsh,Rpar=map(D,("3.125","2.375","4.25","2.75","1.625"))
    Is,VT=D(".00018"),D(".045")
    s=D(sign);a=D("-.225");i=D(".0875");u1=D("-.3125");u2=D(".375")
    w1=False;w2=True;cap=coil=feed=z;lag=pending=D("-.1625")
    updates=solves=0;prev=0
    W1={385:True,512:False,1536:True,2721:False,3072:True,4096:False}
    W2={512:False,934:True,1536:False,1792:True,3072:False,4096:True}
    grid=sorted(set(range(0,4097,512//n))|W1.keys()|W2.keys())
    def g(): return 1/R1+(1/Rpar if w2 else 0)
    def diode(x):return Is*((s*x/VT).exp()-1)
    def values():
        b=a-i/g()
        ic=(u1-a)/R0-a/R2-(a/Rsh if w1 else 0)-i-s*diode(a)
        vD=s*a; iD=diode(a)
        return {
            "source_W":u1*(u1-a)/R0-u2*i,
            "resistor_W":(u1-a)**2/R0+(a-b)**2*g()+a*a/R2+(a*a/Rsh if w1 else 0),
            "capacitor_W":a*ic, "inductor_W":i*(b-u2), "ideal_W":z,
            "junction_W":vD*iD,"D1_V":vD,"D1_A":iD,"D1_W":vD*iD,
            "W1_closed":D(w1),"W1_V":z if w1 else a,"W1_A":a/Rsh if w1 else z,"W1_W":z,
            "W2_closed":D(w2),"W2_V":z if w2 else b-a,"W2_A":(b-a)/Rpar if w2 else z,"W2_W":z,
        }
    for k in grid:
        if k:
            h=D(k-prev)/16384
            def current(x):return (i+h/L*(x-u2))/(1+h/(L*g()))
            def F(x):
                kcl=(u1-x)/R0-x/R2-(x/Rsh if w1 else 0)-current(x)-s*diode(x)
                return C*(x-a)/h-kcl
            lo,hi=sorted((-D(200)*VT*s,D(40)*VT*s))
            assert F(lo)<0<F(hi)
            for _ in range(300):
                mid=(lo+hi)/2
                f=F(mid)
                if abs(f)<=D("1e-35"):break
                if f<0:lo=mid
                else:hi=mid
            else:raise AssertionError("reference bisection")
            ai=current(mid)
            a,i=mid,ai
        left=values();prior_u1,prior_u2=u1,u2
        tick=(k%512==0)
        count=k//512
        flags=[tick and count%rate==0 for rate in (2,3,3,2,3)]
        if tick:updates+=1
        if flags[0]:cap=a
        if flags[1]:coil=i
        if flags[4]:lag,pending=pending,cap
        if flags[0]:feed=(prior_u1-a)/R0
        if flags[2]:u1=D(".3375")-D(".625")*cap+D("1.125")*coil+D(".375")*lag-D(".5")*feed
        if flags[3]:u2=-D(".21875")+D(".3125")*cap-D(".875")*coil
        old1,old2=w1,w2
        w1=W1.get(k,w1);w2=W2.get(k,w2)
        changes=int(old1!=w1)+int(old2!=w2)
        if flags[2] or flags[3] or changes:solves+=1
        row={"time_s":D(k)/16384,"tick":D(tick),"graph_updates":D(updates),"event_solves":D(solves),
             "switch_transitions":D(changes),"state_C1_V":a,"before_C1_V":a,"state_L1_A":i,"before_L1_A":i,
             "capacitor_J":C*a*a/2,"inductor_J":L*i*i/2,"input_C1_V":cap,"input_L1_A":coil,"input_R0_A":feed,"sample_R0":D(flags[0]),
             "command_S1_V":u1,"applied_S1_V":u1,"before_S1_V":prior_u1,
             "command_S2_V":u2,"applied_S2_V":u2,"before_S2_V":prior_u2,"mem_previous_V":lag}
        row.update(zip(("sample_C1","sample_L1","update_S1","update_S2","update_mem_previous_V"),map(D,flags)))
        row.update({"left_"+k:v for k,v in left.items()})
        row.update({"right_"+k:v for k,v in values().items()})
        yield row
        prev=k

def compare(raw,n,sign):
    reader=csv.DictReader(io.StringIO(raw.decode()))
    assert reader.fieldnames and len(reader.fieldnames)==len(set(reader.fieldnames))
    worst=D(0);energy_worst=D(0);rows=0;prior=None
    exact={"time_s","tick","graph_updates","event_solves","switch_transitions","sample_C1","sample_L1","sample_R0","update_S1","update_S2","update_mem_previous_V","left_W1_closed","right_W1_closed","left_W2_closed","right_W2_closed"}
    with localcontext() as ctx:
        ctx.prec=80
        for actual,expected in zip(reader,references(n,sign),strict=True):
            assert None not in actual and all(v is not None for v in actual.values())
            q={k:D(v) for k,v in actual.items()}
            assert all(v.is_finite() for v in q.values())
            for field,v in expected.items():
                e=abs(q[field]-v)
                if field in exact:
                    # Production 17-digit scientific decimal is the same
                    # represented binary64 time, compare in binary64 for times.
                    if field=="time_s": assert float(q[field])==float(v)
                    else: assert e==0,(field,q[field],v)
                else:
                    worst=max(worst,e)
                    assert e<D("2e-9"),(n,sign,rows,field,q[field],v,e)
            a,i=q["state_C1_V"],q["state_L1_A"]
            assert abs(a-q["before_C1_V"])<D("2e-11") and abs(i-q["before_L1_A"])<D("2e-11")
            for side in ("left_","right_"):
                balance=q[side+"source_W"]-sum(q[side+f] for f in ("resistor_W","junction_W","ideal_W","capacitor_W","inductor_W"))
                assert abs(balance)<D("2e-9")
            e=q["capacitor_J"]+q["inductor_J"]
            if prior:
                t0,a0,i0,e0,n0=prior
                dt=q["time_s"]-t0
                assert dt>0 and q["newton_iterations"]>=n0
                defect=abs(dt*(q["left_source_W"]-q["left_resistor_W"]-q["left_junction_W"]-q["left_ideal_W"])-(e-e0)-(D(".1875")*(a-a0)**2+D(".4375")*(i-i0)**2)/2)
                energy_worst=max(energy_worst,defect)
                assert defect<D("3e-11"),(n,sign,rows,defect)
            prior=(q["time_s"],a,i,e,q["newton_iterations"])
            rows+=1
        assert q["graph_updates"]==9 and q["event_solves"]==11
    return {"rows":rows,"max_abs_SI":str(worst),"max_energy_defect_J":str(energy_worst),"sha256":sha(raw)}

summary={}
for sign in (1,-1):
    for n in (8,32,128):
        prefix=f'orientation{sign:+d}-n{n}'
        traces=[];packages=[]
        for variant in ("","order","renamed"):
            p=out/(prefix+"-"+(variant or "original"))
            values=source(n,variant,sign)
            pack=prepare(p,values)
            f=p/"f.ruaf"
            if variant=="" and n==32:
                oldbind=p/"legacy.lock";oldbind.write_text(prior+values[-1][len(new):])
                for binary,label in ((baseline,"baseline"),(cli,"candidate")):
                    r=run(binary,"feedback-pack",[pack,p/"graph",oldbind,p/(label+"-legacy.ruaf")],2)
                    assert b"C14_PORT" in r.stderr
                r=run(baseline,"feedback-pack",[pack,p/"graph",p/"binding",p/"baseline-v13.ruaf"],2)
                assert b"C7_PROFILE" in r.stderr
            run(cli,"feedback-pack",[pack,p/"graph",p/"binding",f],0)
            raw=run(cli,"feedback-run",[f],3).stdout
            (p/"run.csv").write_bytes(raw)
            traces.append(raw);packages.append(sha(f.read_bytes()))
        assert len(set(packages))==3 and len(set(traces))==1
        result=compare(traces[0],n,sign)
        summary[prefix]=dict(result,packages=packages)
        print(prefix,result,flush=True)
(out/"RESULT.json").write_text(json.dumps(summary,indent=2)+"\n")
print("Branch-reading cases",len(summary),"actual package variants",len(summary)*3,"rows",sum(x["rows"] for x in summary.values()),flush=True)
