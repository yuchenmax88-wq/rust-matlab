"""Replay v3 feedback only from closed, moved synthetic packages; no external runtime required.
Usage: python3 -B validation/check_sampled_rlc.py CANDIDATE_BIN PRE_C9_BIN FRESH_OUTPUT
"""
from pathlib import Path
import csv, hashlib, io, json, math, shutil, subprocess, sys, tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_sampled_rlc'
sys.path.insert(0,str(F))
dig=lambda b:hashlib.sha256(b).hexdigest()
assert dig((F/'frozen.sha256').read_bytes())=='abcbb8623ad9e535af1acd0f66a5ae0269cde23a341be8e2e27f90c35b6ff23a'
for line in (F/'frozen.sha256').read_text().splitlines():
    sha,name=line.split();assert sha==dig((F/name).read_bytes())
import decks,oracle
new,previous,out=map(lambda s:Path(s).resolve(),sys.argv[1:]);out.mkdir()
cases={};failures={}
def call(exe,args,expected):
    r=subprocess.run([exe,'workbench','physical-project-'+args[0],*args[1:]],capture_output=True,timeout=90)
    assert r.returncode==expected,(args,r.returncode,r.stdout[:150],r.stderr[:250])
    if expected==2:assert not r.stdout and r.stderr
    return r
def inputs(path,values):
    path.mkdir()
    for f,s in zip(['net','db','mapping','graph','lock'],values,strict=True):(path/f).write_text(s)
    p=path/'plant.ruap'
    call(new,['pack-mixed',path/'db',path/'net',path/'mapping',p],0)
    return p
def assess(data,refs,c,l):
    rows=csv.reader(io.StringIO(data.decode('ascii')));assert next(rows)==oracle.COLUMNS.split(',')
    mbe=[0.]*19;mexact=[0.]*19;jump=[0.,0.];power=0.;energy=0.;nt=0;last=None
    for row,(exact,discrete) in zip(rows,refs,strict=True):
        x=list(map(float,row));assert len(x)==19 and all(map(math.isfinite,x))
        assert x[:2]==[float(v) for v in exact[:2]];nt+=int(x[1])
        for m,r in [(mbe,discrete),(mexact,exact)]:
            for k in range(19):m[k]=max(m[k],abs(x[k]-float(r[k])))
        for k in range(2):jump[k]=max(jump[k],abs(x[2+k]-x[6+k]))
        power=max(power,*(abs(x[k]-sum(x[k+1:k+4])) for k in (11,15)))
        if last:
            h=x[0]-last[0]
            assert h>0 and abs(x[8]-last[5])<=2e-10
            if not x[1]:assert x[4]==last[4]
            work=h*(x[11]-x[12])
            de=(x[9]-last[9])+(x[10]-last[10])
            bediss=(c*(x[2]-last[2])**2+l*(x[3]-last[3])**2)/2
            energy=max(energy,abs(work-de-bediss))
        last=x
    assert nt==9 and max(jump)<=2e-11 and power<=2e-11 and energy<=2e-12,(jump,power,energy)
    assert max(mbe[k] for k in [2,3,6,7])<=2e-11 and max(mbe)<=2e-10 and max(mbe[9:11])<=2e-12,mbe
    return dict(rows=len(refs),ticks=nt,max_BE=mbe,max_exact=mexact,max_jump=jump,max_power_balance_W=power,BE_energy_residual_J=energy)
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    for case in oracle.P:
        older=None
        for n in (8,32,128):
            name=f'{case}-{n}';path=root/name;p=inputs(path,decks.fixtures(case,n))
            f=path/'feedback.ruaf';call(new,['feedback-pack',p,path/'graph',path/'lock',f],0)
            final=root/(name+' 搬移.ruaf');shutil.move(f,final);shutil.rmtree(path)
            call(previous,['feedback-run',final],2)
            actual=call(new,['feedback-run',final],3).stdout
            assert actual==call(new,['feedback-run',final],3).stdout
            (out/(name+'.csv')).write_bytes(actual)
            metric=assess(actual,oracle.reference(case,n),*map(float,oracle.P[case][2:4]))
            e=metric['max_exact'][2:4]
            if older is not None:assert all(p>=3*v or max(p,v)<=1e-11 for p,v in zip(older,e)),(name,older,e)
            if n==128:assert e[0]<=2e-3 and e[1]<=5e-4,(name,e)
            older=e
            cases[name]=dict(**metric,ruaf_sha=dig(final.read_bytes()),csv_sha=dig(actual))
    vals=decks.fixtures();path=root/'ref';p=inputs(path,vals);_,_,_,graph,lock=vals
    def reject(name,g=graph,b=lock,plant=p,stage='pack'):
        (path/'changed-graph').write_text(g);(path/'changed-bindings').write_text(b)
        dst=path/('case'+str(len(failures))+'.ruaf')
        args=['feedback-pack',plant,path/'changed-graph',path/'changed-bindings',dst]
        if stage=='run':call(new,args,0);r=call(new,['feedback-run',dst],2)
        else:r=call(new,args,2);assert not dst.exists()
        failures[name]=dict(stage=stage,diagnostic=r.stderr.decode().strip())
    for a,b in [('bindings 3','bindings 2'),('sampled-voltage-RLC-P','sampled-current-RL-P'),
        ('dense-be-zoh-1','dense-bdf2-1'),('dense-be-zoh-1','sparse-free-experimental'),('coincident-read-state-then-hold-right','input-before-state'),
        ('ordinary-SI-dual-storage-capacitor-feedback-directed','ordinary-SI-voltage-directed'),('read-only','read-write'),
        ('Ct X G','Ct G X'),('Ct X G','Lc B X'),('Vsrc U G','Vsrc G U'),('Vsrc U G','Feed U B'),
        ('\t0.4125\tV','\t0.4125\tA'),('\t1.625\t1','\t1.625\tV/A'),('setpoint@1','setpoint@2'),('\t0.03125\ts','\t0.03\ts')]:
        assert a in lock;reject(a+'→'+b,b=lock.replace(a,b))
    for a,b in [('+-','++'),(' V 1.625',' V 1.25'),('sense constant V','sense constant A'),('wire sense error.1','wire p error.1'),('scope V','scope A')]:
        reject(a+'→'+b,g=graph.replace(a,b))
    for f,stage in [('cutset','run'),('clamp','pack'),('extra-coil','pack')]:
        vals=decks.fixtures(fault=f);pp=inputs(root/f,vals);reject(f,vals[3],vals[4],pp,stage)
    for other,device in [('g3_sampled_feedback','Ct X G'),('g3_sampled_rl','Lc X G')]:
        pp=root/(other+'.ruap');fd=F.parent/other
        call(new,['pack-mixed',fd/'plant.tsv',fd/'plant.physics',fd/'plant.lock',pp],0)
        reject('one-storage-only '+other,b=lock.replace('Ct X G',device),plant=pp)
result=dict(cases=cases,refusals=failures)
(out/'summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(dict(cases=len(cases),rows=sum(v['rows'] for v in cases.values()),ticks=sum(v['ticks'] for v in cases.values()),max_discrete_V=max(v['max_BE'][2] for v in cases.values()),max_discrete_A=max(v['max_BE'][3] for v in cases.values()),fine_continuous_V=max(v['max_exact'][2] for k,v in cases.items() if k.endswith('-128')),fine_continuous_A=max(v['max_exact'][3] for k,v in cases.items() if k.endswith('-128')),max_VA_jump=[max(v['max_jump'][i] for v in cases.values()) for i in (0,1)],max_power_defect_W=max(v['max_power_balance_W'] for v in cases.values()),max_BE_energy_defect_J=max(v['BE_energy_residual_J'] for v in cases.values()),refusals=len(failures))))
