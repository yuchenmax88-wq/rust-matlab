"""CLI replay of sampled RL, independent dimensional / ZOH / magnetic energy checks.
Usage: python3 -B validation/check_sampled_rl.py NEW_RUAT PREVIOUS_C7_RUAT NEW_DIRECTORY"""
import csv
import hashlib
import importlib.util
import io
import json
import math
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

F = Path(__file__).resolve().parent/'fixtures/g3_sampled_rl'
dig = lambda v: hashlib.sha256(v).hexdigest()
frozen = (F/'frozen.sha256').read_bytes()
assert dig(frozen)=='98e8b5a39ab343dad012f3beb69bc43d4c699c6e3489c771575f7691217017db'
for line in frozen.decode().splitlines():
    h,n=line.split()
    assert dig((F/n).read_bytes())==h
spec=importlib.util.spec_from_file_location('rl_oracle',F/'oracle.py')
o=importlib.util.module_from_spec(spec);spec.loader.exec_module(o)
new,prior,dest=map(lambda s:Path(s).resolve(),sys.argv[1:])
dest.mkdir()
cases={}; failures=[]

def replace(s,a,b):
    assert a in s,a
    return s.replace(a,b)
def fixtures(case,sub):
    # Authored inputs deliberately kept separate from the oracle parameters and formulas.
    d,b,m,g,l=[(F/x).read_text() for x in ['plant.physics','plant.tsv','plant.lock','controller.graph','feedback.lock']]
    h=str(0.03125/sub);d=replace(d,'0.0009765625',h);b=replace(b,'0.0009765625',h)
    if sub!=32:
        b=replace(b,'dt\t1\t','dt\t'+('2' if sub==8 else '3')+'\t');m=replace(m,' dt@1',' dt@'+('2' if sub==8 else '3'))
    if case=='series':return d,b,m,g,l
    R,L,ini,ref,K,initial,extra = {
        'parallel-loss':('3.75','0.4375','0.13125','-0.1875','3.375','0.45','6.25'),
        'reverse-coil':('2.75','0.3125','0.09375','-0.1625','-3.125','-0.3125',None),
        'reverse-drive':('4.125','0.28125','-0.14375','0.23125','-2.875','0.45','8.375'),
    }[case]
    # Change exact fields, not free-floating decimal substrings.
    vals=[('res','3.75',R,'ohm'),('coil','0.4375',L,'H'),('initial','-0.0875',ini,'A'),('startup','-0.3125',initial,'V')]
    for id0,a,n,unit in vals:
        d=replace(d,f' {a} {unit}',f' {n} {unit}')
        if a!=n:
            b=replace(b,f'{id0}\t1\t{a}\t',f'{id0}\t2\t{n}\t')
            m=replace(m,' '+id0+'@1\n',' '+id0+'@2\n')
    if extra:
        d+=f'resistor Shunt X G {extra} ohm\n'
        b+=f'load\t1\t{extra}\tohm\tdemo\tSynthetic RL\tParallel loss resistance\n'
        m+='Shunt:X:G:resistance load@1\n'
    if case=='reverse-coil':
        d=replace(d,'Lc X G','Lc G X');m=replace(m,'Lc:X:G','Lc:G:X');l=replace(l,'Lc X G','Lc G X')
    if case=='reverse-drive':
        d=replace(d,'Vsrc U G','Vsrc G U');m=replace(m,'Vsrc:U:G','Vsrc:G:U');l=replace(l,'Vsrc U G','Vsrc G U')
    g=replace(replace(g,' V 2.625 ',' V '+K+' '),' A 0.2125',' A '+ref)
    l=replace(replace(l,'gain\t1\t2.625','gain\t2\t'+K),'setpoint\t1\t0.2125','setpoint\t2\t'+ref)
    l=replace(l,'setpoint@1 gain@1','setpoint@2 gain@2')
    return d,b,m,g,l

def invoke(exe,cmd,code):
    r=subprocess.run([exe,'workbench','physical-project-'+cmd[0],*cmd[1:]],capture_output=True,timeout=90)
    assert r.returncode==code,(cmd,r.returncode,r.stdout[:120],r.stderr[:300])
    if code==2: assert not r.stdout and r.stderr,(cmd,r.stdout)
    return r.stdout
def fw(exe,cmd,*args,code):return invoke(exe,[cmd,*args],code)

def state_test(actual,refs,L):
    got=list(csv.reader(io.StringIO(actual.decode('ascii'))))
    assert got.pop(0)==['time_s','tick','inductor_A','command_V','applied_V','inductor_V','before_update_A','before_update_drive_V','before_update_inductor_V','inductor_stored_J']
    assert len(got)==len(refs)
    err_be=[0.]*10;err_exp=[0.]*10;cont=0.;balance=0.;last=None;nt=0
    for row,(cont_ref,be_ref) in zip(got,refs,strict=True):
        w=list(map(float,row));assert len(w)==10 and all(map(math.isfinite,w))
        assert (w[0],w[1])==(float(cont_ref[0]),float(cont_ref[1]));nt+=int(w[1])
        cont=max(cont,abs(w[2]-w[6]))
        if last:
            h=w[0]-last[0];assert h>0
            assert abs(w[7]-last[4])<=2e-10
            if not w[1]:assert w[3]==last[3]
            balance=max(balance,abs(h*w[8]*w[2]-(w[9]-last[9])-0.5*L*(w[2]-last[2])**2))
        for j,z in enumerate(w):
            err_be[j]=max(err_be[j],abs(z-float(be_ref[j])))
            err_exp[j]=max(err_exp[j],abs(z-float(cont_ref[j])))
        last=w
    assert nt==9 and cont<=2e-12 and balance<=1e-12
    assert all(err_be[i]<=(2e-12 if i==9 else 2e-11 if i in {2,6} else 2e-10) for i in range(10)),err_be
    return dict(rows=len(got),control_ticks=nt,max_BE=err_be,max_continuous=err_exp,continuity_A=cont,energy_identity_J=balance)
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    def make_inputs(path,vals):
        path.mkdir()
        for n,s in zip(['net','db','map','graph','link'],vals,strict=True):(path/n).write_text(s)
        p=path/'plant.ruap'
        fw(new,'pack-mixed',path/'db',path/'net',path/'map',p,code=0)
        return p
    for c in ['series','parallel-loss','reverse-coil','reverse-drive']:
        prev_error=None
        for sub in (8,32,128):
            refs=o.reference(c,sub)
            name=f'{c}-{sub}'
            src=root/name; p=make_inputs(src,fixtures(c,sub))
            own=src/'case.ruaf';fw(new,'feedback-pack',p,src/'graph',src/'link',own,code=0)
            moved=root/(name+' 独立搬移');moved.mkdir()
            plant_bytes=own.read_bytes();final=moved/'case.ruaf';shutil.move(own,final);shutil.rmtree(src)
            fw(prior,'feedback-run',final,code=2)
            actual=fw(new,'feedback-run',final,code=3);assert actual==fw(new,'feedback-run',final,code=3)
            (dest/(name+'.csv')).write_bytes(actual)
            metric=state_test(actual,refs,float(o.PARAM[c][2]));e=metric['max_continuous'][2]
            if sub==128:assert e<=1e-3,(name,e)
            if prev_error is not None:assert prev_error>=3*e or max(prev_error,e)<1e-12
            prev_error=e;cases[name]=dict(**metric,csv_sha=dig(actual),ruaf_sha=dig(plant_bytes))
    src=root/'ref';d,b,m,g,l=fixtures('series',32);p=make_inputs(src,(d,b,m,g,l))
    def refuse(name,graph,link,plant=p):
        (src/'bad-graph').write_text(graph);(src/'bad-lock').write_text(link);out=src/'no.ruaf'
        fw(new,'feedback-pack',plant,src/'bad-graph',src/'bad-lock',out,code=2);assert not out.exists()
        failures.append(name)
    for a,z in [('sampled-current-RL-P','sampled-voltage-RC-P'),('bindings 2','bindings 1'),
                ('current-to-voltage','voltage-to-current'),('dense-be-zoh-1','sparse-free-experimental'),
                ('Lc X G','Lc G X'),('Vsrc U G','Lc X G'),
                ('setpoint@1','setpoint@2'),('setpoint@1','gain@1'),('\t0.2125\tA','\t0.2125\tV'),
                ('\t2.625\tV/A','\t2.625\tohm'),('\t2.625\tV/A','\t2.625\t1'),
                ('\t0.03125\ts','\t0.03\ts'),('external-observation read-only','external-observation input')]:
        refuse('lock:'+a+'→'+z,g,replace(l,a,z))
    for a,z in [('gain V 2.625 V/A A','gain V 2.625 ohm A'),(' V/A A',' A/V A'),('sense constant A','sense constant V'),
                ('error sum A','error sum V'),('reference constant A','reference constant rad'),('scope V','scope A'),
                (' V/A A',' V/A V'),('+-','++'),('gain V 2.625','gain V 1'),('error.0','error.1'),
                ('wire sense error.1','wire p error.1'),('solver discrete','solver bdf2')]:
        refuse('graph:'+a+'→'+z,replace(g,a,z),l)
    # Fully valid standalone v2 decks cannot cross enroll generic/RL or RC modes.
    f7=F.parent/'g3_sampled_feedback'
    p7=src/'plant7.ruap';fw(new,'pack-mixed',f7/'plant.tsv',f7/'plant.physics',f7/'plant.lock',p7,code=0)
    refuse('RL on RC plant',g,replace(l,'Lc X G','Ct X G'),p7)
    refuse('RC on RL plant',(f7/'controller.graph').read_text(),replace((f7/'feedback.lock').read_text(),'Ct X G','Lc X G'),p)
    # Valid forward signed coefficient can be negative, but a passive-ohm
    # declaration must not silently be treated as signed transfer.
    for t in ['series','reverse-coil']:
        f=root/('signed'+t);vals=fixtures(t,32);plant=make_inputs(f,vals)
        refuse('passive gain instead of signed transfer '+t,vals[3],replace(vals[4],'\tV/A\t','\tohm\t'),plant)
result=dict(cases=cases,refusals=failures)
(dest/'summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(dict(cases=len(cases),rows=sum(x['rows'] for x in cases.values()),ticks=sum(x['control_ticks'] for x in cases.values()),max_discrete_A=max(x['max_BE'][2] for x in cases.values()),max_discrete_V=max(max(x['max_BE'][k] for k in [3,4,5,7,8]) for x in cases.values()),max_discrete_J=max(x['max_BE'][9] for x in cases.values()),fine_continuous_A=max(x['max_continuous'][2] for k,x in cases.items() if k.endswith('-128')),max_continuity_A=max(x['continuity_A'] for x in cases.values()),max_magnetic_energy_defect_J=max(x['energy_identity_J'] for x in cases.values()),refusals=len(failures))))
