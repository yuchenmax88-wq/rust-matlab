"""Separate process/bookkeeping oracle for the frozen synthetic M1 circuit. Never uses RUAT outputs as the independent reference."""
import csv,hashlib,json,math,shutil,struct,subprocess,sys,tempfile,zlib
from pathlib import Path
R=Path(__file__).resolve().parent.parent
base=R/'validation/fixtures/g2_mixed_m1'; lock=R/'validation/fixtures/native_m1_workspace'
CLI=Path(sys.argv[1]).resolve();OLD=Path(sys.argv[2]).resolve() if len(sys.argv)>2 else CLI
sha=lambda b:hashlib.sha256(b).hexdigest()
a=(lock/'locked.tsv').read_bytes();b=(base/'case.physics').read_bytes();c=(lock/'parameters.lock').read_bytes()
assert sha((base/'reference.csv').read_bytes())=='a0f49af302dd4ad9c5734c3617f8f9fbf28d8f2ce34095daa1218a00acc16f74'
assert sha((base/'CONTRACT.md').read_bytes())=='8e6751f6c121a4a3e54cbc90cedc1aa38001fad0268e8523f989789ecc442206'
ref=list(csv.DictReader((base/'reference.csv').read_text().splitlines()));assert len(ref)==2001
names=['L','Rs','C','D','R','F'];ends=[('X','G'),('X','G'),('Y','G'),('Y','G'),('X','Y'),('X','G')]
assert any(float(r['D_V'])<-.08 for r in ref) and max(float(r['D_A']) for r in ref)>.005 and min(float(r['F_A']) for r in ref)<0<max(float(r['F_A']) for r in ref)
def frame(a,b,c):
    return b'ruat-workbench-physics 2\n'+b''.join(k+b' '+str(len(v)).encode()+b' '+f'{zlib.crc32(v):08x}'.encode()+b'\n'+v+b'\n' for k,v in [(b'locked-database',a),(b'native-physics',b),(b'mixed-bindings',c)])+b'end\n'
def invoke(exe,args,code):
    p=subprocess.run([exe,*args],capture_output=True,timeout=60)
    assert p.returncode==code,(args,p.returncode,p.stdout[:500],p.stderr[:500]);return p.stdout
def wb(op,*args,code=0):return invoke(CLI,['workbench','physical-project-'+op,*args],code)
def inventory(folder):return {p.name:sha(p.read_bytes()) for p in folder.iterdir()}
def ulpdist(x,y):return abs(struct.unpack('>Q',struct.pack('>d',x))[0]-struct.unpack('>Q',struct.pack('>d',y))[0])
def checktrajectory(folder,n):
    with (folder/'audit.csv').open() as fp:
        samples={k:[] for k in names};powermax=0
        for row in csv.DictReader(fp):
            if row['kind']!='branch':continue
            k=row['label'];assert k in names and (row['a'],row['b'])==ends[names.index(k)]
            t,v,i,p=[float(row[f]) for f in ['time_s','voltage_V','current_a_A','power_absorbed_W']]
            assert all(math.isfinite(x) for x in [t,v,i,p]);powermax=max(powermax,abs(v*i-p));samples[k].append((t,v,i))
    assert all(len(v)==n+1 for v in samples.values()) and powermax<=2e-12
    maxnorm=0;maxv=maxi=0;kcl=0;energy=0;integral=0;last=0;states=[0,0];actual=[]
    for j in range(n+1):
        target=ref[j*(2000//n)];t=float(target['time_s'])
        rr=[samples[k][j] for k in names];assert all(ulpdist(t,v[0])<=8 and v[0]==rr[0][0] for v in rr)
        for k,(_,v,i) in zip(names,rr,strict=True):
            vr=float(target[k+'_V']);ir=float(target[k+'_A']);dv=abs(v-vr);di=abs(i-ir)
            maxv=max(maxv,dv);maxi=max(maxi,di)
            maxnorm=max(maxnorm,dv/(150e-6+.002*abs(vr)),di/(20e-6+.002*abs(ir)))
        v=[entry[1] for entry in rr];i=[entry[2] for entry in rr];il,irs,ic,id_,ir,iff=i
        kcl=max(kcl,abs(il+irs+ir+iff),abs(ic+id_-ir),abs(il+irs+ic+id_+iff))
        states=[max(states[0],abs(v[2]-float(target['C_V']))),max(states[1],abs(il-float(target['L_A'])))]
        p=3*ir*ir+1000*irs*irs+v[3]*id_+v[5]*iff
        if j:integral+=(p+last)*.5/(1000*n)
        last=p;E=.5e-5*v[2]**2+.5e-3*il**2;energy=max(energy,abs(E-2e-6+integral));actual.append((v,i))
    if n==2000:assert maxnorm<=1 and energy<=5e-10+.003*2e-6,(maxnorm,energy)
    assert kcl<=2e-11
    return actual,{'maximum_error_volts':maxv,'maximum_error_amps':maxi,'max_ratio_to_fine_budget':maxnorm,'max_node_kcl_A':kcl,'max_energy_defect_J':energy,'max_branch_power_error_W':powermax,'state_errors':states}
def main():
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp); report={};prior=[None,None]; allbad=0
        for n,dt,rev in [(500,b'2e-6',3),(1000,b'1e-6',2),(2000,b'5e-7',1)]:
            both=[]
            for reverse in [0,1]:
                sub=tmp/f'{n}-{reverse}';sub.mkdir();src=sub/'author';src.mkdir();away=sub/'isolated destination';away.mkdir()
                dd=a.replace(b'outputStep\t1\t5e-7',b'outputStep\t'+str(rev).encode()+b'\t'+dt)
                mm=c.replace(b'outputStep@1',b'outputStep@'+str(rev).encode());deck=b.replace(b'5e-7 s',dt+b' s');lines=deck.splitlines(keepends=True)
                if reverse:deck=b''.join(lines[:5]+list(reversed(lines[5:])))
                for f,v in [('data',dd),('model',deck),('map',mm)]: (src/f).write_bytes(v)
                package=src/'test.ruap';wb('pack-mixed',src/'data',src/'model',src/'map',package)
                assert package.read_bytes()==frame(dd,deck,mm)
                model=away/'model.ruap';wb('save-as',package,model);assert model.read_bytes()==package.read_bytes()
                info=json.loads(wb('inspect',model));assert info['checked_scalar_locks']==12 and info['executed'] is False and info['external_record_input'] is False and info['numerical_status']=='unchecked'
                assert len(info['database']['records'])==12 and all(row['review']=='demo' for row in info['database']['records'])
                wb('unpack-data',model,away/'recovered.tsv');assert (away/'recovered.tsv').read_bytes()==dd
                baseline=sub/'baseline';base_json=invoke(OLD,['physics',src/'model',baseline],3)
                shutil.rmtree(src);(away/'model.ruobs').write_bytes(b'RUAT-OBSERVATION-WORKSPACE\t999\ninject\ttrue\napproved\ttrue\n')
                dest=away/'native';out=wb('run',model,dest,code=3)
                assert out==base_json and inventory(baseline)==inventory(dest) and set(inventory(dest))=={'result.json','waveforms.csv','audit.csv'}
                result=json.loads(out);assert result['status']=='unchecked' and result['solver']['method']=='unified_mna' and result['solver']['backward_euler_steps']==1 and result['solver']['bdf2_steps']==n-1
                actual,metrics=checktrajectory(dest,n);both.append(actual)
                if prior[reverse]:assert all(first>=2.4*now or max(first,now)<1e-12 for first,now in zip(prior[reverse],metrics['state_errors']))
                prior[reverse]=metrics['state_errors']
                report[f'{n}-{reverse}']={'points':n+1,**metrics,'direct_output_sha256':inventory(dest)}
            for u,v in zip(*both,strict=True):
                assert max(abs(x-y) for x,y in zip(u[0],v[0]))<=1e-11
                assert max(abs(x-y) for x,y in zip(u[1],v[1]))<=1e-12
        d=tmp/'invalid';d.mkdir();src=d/'input';out=d/'forbidden'; dest=d/'valid.ruap';dest.write_bytes(frame(a,b,c));orig=dest.read_bytes()
        def bad(raw):
            nonlocal allbad
            src.write_bytes(raw);wb('run',src,out,code=2);assert not out.exists();allbad+=1
        for line in c.splitlines()[3:]:
            q,id_=line.split()
            for z in [c.replace(line,q+b' '+id_+b'9'),c.replace(line,b'wrong '+id_),c.replace(line+b'\n',b''),c+line+b'\n']:bad(frame(a,b,z))
        for old,new in [(b'5e-7 s',b'7e-7 s'),(b'0.001 s',b'0.002 s'),(b'1 mH',b'2 mH'),(b'0.02 A',b'-0.02 A'),(b'1000 ohm',b'999 ohm'),(b'10 uF',b'9 uF'),(b'0.6 V',b'0.5 V'),(b'1e-7 A',b'2e-7 A'),(b'0.05 V',b'0.06 V'),(b'0.05 V',b'0.05 V max-iterations 60'),(b'3 ohm',b'4 ohm'),(b'0.005 S',b'0.006 S'),(b'F X G Y G',b'F X G G Y'),(b'F X G Y G',b'F G X Y G'),(b'D Y G',b'D G Y'),(b'R X Y',b'R Y X'),(b'ruat-physics 2',b'ruat-physics 1'),(b'node X',b'node Extra\nnode X')]:
            assert old in b;bad(frame(a,b.replace(old,new),c))
        for z in [a.replace(b'1\tmH',b'1\tV'),a.replace(b'0.005\tS',b'0.005\tA'),a.replace(b'64\t1',b'64\trad'),a+a.splitlines(True)[1],a.replace(b'\tdemo\t',b'\trejected\t',1),b'not-a-database',a.replace(b'M1-synthetic-contract-r1',b'',1)]:bad(frame(z,b,c))
        for z in [b'',orig[:-1],orig+b'review approved\n',orig.replace(b'physics 2\n',b'physics 9\n',1),orig.replace(b'locked-database',b'locked-workbench'),orig.replace(b'5e-7',b'6e-7',1),frame(a,b,c.replace(b'native-unified-default',b'export-and-run')),frame(a,b'bogus',c),b'RUAT-OBSERVATION-WORKSPACE\t2\ninject\ttrue\n']:bad(z)
        wb('save-as',dest,dest,code=2);wb('unpack-lock',dest,out,code=2);allbad+=2
        wb('pack-mixed',lock/'locked.tsv',base/'case.physics',lock/'parameters.lock',dest,code=2);allbad+=1
        assert dest.read_bytes()==orig and not out.exists() and not list(tmp.rglob('.ruat-stage-*')) and not list(tmp.rglob('.ruat-physics-stage-*'))
        print(json.dumps({'profile':'M1-only','cases':report,'negative_calls':allbad,'frozen_independent_reference':'SciPy Radau/DOP853; prior fixed budgets','new_only':True},sort_keys=True,indent=2))
if __name__=='__main__':main()
