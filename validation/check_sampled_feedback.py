"""Independent drives of the actual CLI: snapshot+relocation, numerical and scope checks.
Usage: python3 -B validation/check_sampled_feedback.py NEW_RUAT OLD_RUAT EVIDENCE_NEW_DIR"""
import csv, hashlib, importlib.util, io, json, math, shutil, subprocess, sys, tempfile
from pathlib import Path

F = Path(__file__).resolve().parent / 'fixtures/g3_sampled_feedback'
R = F.parents[2]
hashb = lambda b: hashlib.sha256(b).hexdigest()
for line in (F/'frozen.sha256').read_text().splitlines():
    digest, name = line.split()
    assert hashb((F/name).read_bytes()) == digest
spec = importlib.util.spec_from_file_location('oracle', F/'oracle.py')
oracle = importlib.util.module_from_spec(spec); spec.loader.exec_module(oracle)
new, old, evidence = map(lambda x: Path(x).resolve(),sys.argv[1:])
evidence.mkdir()
cases, refusals, legacy = {}, [], {}
def invoke(cli, args, code):
    p = subprocess.run([cli,*args],capture_output=True,timeout=90)
    assert p.returncode==code,(args,p.returncode,p.stderr[:700])
    if code==2:
        if args[1].startswith('physical-project-feedback-'):
            assert not p.stdout and p.stderr,(args,p.stdout[:150])
        else: assert not p.stdout or json.loads(p.stdout)['status']=='error'
    return p.stdout
def wb(cmd, *args):
    return ['workbench','physical-project-'+cmd,*args]
def mut(s,old,new):
    assert old in s,old
    return s.replace(old,new)
def sources(case,sub):
    dt=str(0.0625/sub)
    d,b,m,g,l=[(F/x).read_text() for x in ['plant.physics','plant.tsv','plant.lock','controller.graph','feedback.lock']]
    d=mut(d,'0.001953125',dt);b=mut(b,'0.001953125',dt)
    if case in ('opposed','reversed'):
        d=mut(d,'capacitor Ct X G','capacitor Ct G X');l=mut(l,'Ct X G','Ct G X')
        m=mut(m,'Ct:X:G:','Ct:G:X:')
    if case=='opposed':
        g=mut(g,'gain V 1.5','gain V -1.5');l=mut(l,'\t1.5\t','\t-1.5\t')
    if case=='reversed':
        d=mut(d,'Vsrc U G','Vsrc G U');l=mut(l,'Vsrc U G','Vsrc G U');m=mut(m,'Vsrc:U:G','Vsrc:G:U')
    if case=='shunt':
        d+='resistor Shunt X G 512 ohm\n'
        b+='shunt\t1\t512\tohm\tdemo\tSynthetic\tParallel resistance\n';m+='Shunt:X:G:resistance shunt@1\n'
    return d,b,m,g,l

with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    def write(name,data):
        p=root/name;p.write_text(data);return p
    def pack(d,b,m,g,l,n):
        plant=root/(n+'.ruap'); out=root/(n+'.ruaf')
        invoke(new,wb('pack-mixed',write('b',b),write('d',d),write('m',m),plant),0)
        invoke(new,wb('feedback-pack',plant,write('g',g),write('l',l),out),0)
        return plant,out
    for case in ('basic','shunt','opposed','reversed'):
        last=None
        for sub in (8,32,128):
            refs=oracle.reference(case,sub)
            args=sources(case,sub)
            name=f'{case}-{sub}'
            plant,out=pack(*args,name)
            # Keep only the byte-framed asset: no paths/externally injected observations.
            move=root/(name+' 已搬移');move.mkdir()
            saved=move/'project.ruaf';shutil.move(out,saved)
            invoke(old,wb('inspect',saved),2)
            for f in ('d','b','m','g','l'): (root/f).unlink()
            plant.unlink()
            actual=invoke(new,wb('feedback-run',saved),3)
            assert actual==invoke(new,wb('feedback-run',saved),3)
            (evidence/(name+'.csv')).write_bytes(actual)
            raw=list(csv.reader(io.StringIO(actual.decode())))
            assert raw.pop(0)==['time_s','tick','capacitor_V','command_V','applied_V','capacitor_A','before_update_V','before_update_drive_V']
            assert len(raw)==len(refs)
            exact=[0.]*4;discrete=[0.]*4; continuity=0.;prev_drive=-.5
            for vals,(ex,be) in zip(raw,refs,strict=True):
                t,tick,x,u,src,i,pre,pre_src=map(float,vals)
                assert all(math.isfinite(q) for q in (t,x,u,src,i,pre,pre_src))
                assert (t,tick)==(float(ex[0]),ex[1])
                continuity=max(continuity,abs(pre-x))
                assert abs(pre_src-prev_drive)<1e-12
                if not tick: assert u==prev_u
                prev_drive,prev_u=src,u
                for j,z in enumerate((x,u,src,i)):
                    exact[j]=max(exact[j],abs(z-float(ex[j+2])))
                    discrete[j]=max(discrete[j],abs(z-float(be[j+2])))
            assert max(discrete)<=1e-10 and continuity<=1e-12 and (sub<128 or exact[0]<=.004),(case,sub,exact,discrete)
            if last is not None: assert last>3*exact[0] or max(last,exact[0])<1e-11
            last=exact[0]
            cases[name]=dict(rows=len(refs),ticks=sum(float(r[1]) for r in raw),max_BE=discrete,max_closed_form=exact,continuity_V=continuity,csv_sha=hashb(actual),project_sha=hashb(saved.read_bytes()))
    d,b,m,g,l=sources('basic',32)
    p,good=pack(d,b,m,g,l,'ref')
    for i,(a,z) in enumerate([('Ct X G','Ct G X'),('Vsrc U G','Ct X G'),('gain@1','gain@9'),('period@1','setpoint@1'),('read-only','drive'),('dense-be-zoh-1','sparse-free-experimental'),('0.0625\ts','0.06\ts'),('1.5\t1','1.5\trad'),('1.25\tV','1.25\tA'),('sense storage-to-graph','sense graph-to-storage')]):
        dest=root/f'no-lock{i}';invoke(new,wb('feedback-pack',p,write('g',g),write('bad',mut(l,a,z)),dest),2);assert not dest.exists();refusals.append(f'lock:{i}')
    for i,(a,z) in enumerate([('error.0','error.1'),('+-','++'),('discrete','rk4'),('sense constant V 0','sense constant V 1'),('scope V','scope mV'),('gain V 1.5','gain V 2'),('p command','reference command'),('time 0.0625','time 0.125'),('sense error.1','p error.1')]):
        dest=root/f'no-graph{i}';invoke(new,wb('feedback-pack',p,write('g',mut(g,a,z)),write('l',l),dest),2);assert not dest.exists();refusals.append(f'graph:{i}')
    for i,dat in enumerate([good.read_bytes()+b'record CSV\n',good.read_bytes().replace(b'read-only',b'bad-value'),good.read_bytes().replace(b'native-controller',b'observation')]):
        bad=root/f'bad{i}';bad.write_bytes(dat);invoke(new,wb('feedback-run',bad),2);refusals.append(f'bytes:{i}')
    # Clamp the capacitor by an ideal voltage source: explicitly NO zero-delay sensor/driver loop.
    cp=root/'clamp.ruap';dc=mut(d,'Vsrc U G','Vsrc X G');mc=mut(m,'Vsrc:U:G','Vsrc:X:G');lc=mut(l,'Vsrc U G','Vsrc X G')
    invoke(new,wb('pack-mixed',write('b',b),write('d',dc),write('m',mc),cp),0)
    dest=root/'clamp-bad';invoke(new,wb('feedback-pack',cp,write('g',g),write('l',lc),dest),2);assert not dest.exists();refusals.append('C7_LOOP:ideal-clamp')
    checks=[('graph', [ 'graph', R/'projects/minimal.graph']),('multi-rate',['graph',R/'tests/v05_session_multirate.graph']),('raw-physics',['physics',F/'plant.physics']),('nested-v2',wb('run',p))]
    for prefix in ('g3_meter_control/meter','g3_bjt_sources/bias','g3_vcvs_transient/load','g3_sine_sources/mixed'):
        f=F.parent/prefix;q=root/(f.name+'.ruap')
        invoke(old,wb('pack-mixed',f.with_suffix('.tsv'),f.with_suffix('.physics'),f.with_suffix('.lock'),q),0)
        checks.append((prefix,wb('run',q)))
    f=F.parent/'locked_native_rc';v1=root/'v1.ruap';src=(R/'projects/rc-locked.ruat').read_bytes()
    rw=root/'model.ruaw';rw.write_bytes(b'ruat-workbench 1\nmodel '+str(len(src)).encode()+b'\n'+src+b'\nend\n')
    invoke(old,wb('migrate',rw,f/'circuit.physics',f/'branches.lock',v1),0);checks.append(('workspace-v1',wb('run',v1)))
    for k,(name,cmd) in enumerate(checks):
        q1,q2=root/f'old{k}',root/f'new{k}';a=invoke(old,[*cmd,q1],3);c=invoke(new,[*cmd,q2],3)
        inventory=lambda p:{s.name:hashb(s.read_bytes()) for s in p.iterdir() if s.is_file()}
        assert a==c and inventory(q1)==inventory(q2),name
        legacy[name]=dict(stdout=hashb(a),outputs=inventory(q1))
summary=dict(cases=cases,legacy=legacy,negative=refusals)
(evidence/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({'cases':len(cases),'total_rows':sum(v['rows'] for v in cases.values()),'max_BE':max(max(v['max_BE']) for v in cases.values()),'finest_V':max(v['max_closed_form'][0] for k,v in cases.items() if k.endswith('-128')),'old_identical':len(legacy),'refused':len(refusals)}))
