"""Published C/B/E and nonlinearity reference evidence from full native processes, no mpmath needed."""
import csv,hashlib,importlib.util,itertools,json,math,shutil,subprocess,sys,tempfile
from pathlib import Path
F=Path(__file__).resolve().parent/'fixtures/g3_bjt_sources'
S=importlib.util.spec_from_file_location('g3_bjt_synthetic_inputs',F/'generate.py');g=importlib.util.module_from_spec(S);S.loader.exec_module(g)
new,old=(Path(x).resolve() for x in sys.argv[1:3]);H=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(cli,args,status):
    p=subprocess.run([cli,*args],capture_output=True,timeout=90)
    assert p.returncode==status,(args,p.returncode,p.stdout[:300],p.stderr[:300])
    return p.stdout+p.stderr
def wb(cli,op,*a,status=0):return cmd(cli,['workbench','physical-project-'+op,*a],status)
def inventory(d):return {p.name:H(p) for p in d.iterdir()}
def readcsv(p):
    with p.open() as f:return list(csv.DictReader(f))
def inputs(d,data):
    out=[d/n for n in ['db.tsv','input.physics','bind.lock']]
    for p,s in zip(out,data,strict=True):p.write_text(s)
    return out
def check(directory,r,case):
    _,ds=g.config(case);waves=readcsv(directory/'waveforms.csv');aud=readcsv(directory/'audit.csv')
    z=json.loads((directory/'result.json').read_text());assert z['solver']['method']=='unified_mna' and z['samples']==len(r)==len(waves)
    bounds={'V':2e-7,'A':2e-10,'W':2e-10,'J':1e-12};err=dict.fromkeys(bounds,0.0)
    def near(x,y,k):
        x,y=map(float,(x,y));e=abs(x-y);assert math.isfinite(e) and e<bounds[k],(case,k,x,y,e);err[k]=max(err[k],e)
    frames={}
    for row in aud:
        frame=frames.setdefault(float(row['time_s']),{});i=(row['kind'],row['label']);assert i not in frame;frame[i]=row
    assert len(frames)==len(r)
    assert z['status']=='unchecked'
    energy={k:0.0 for k in ['source','resistor','bjt']}
    oldp=None;last=0
    for w,rr in zip(waves,r,strict=True):
        v={k:float(x) for k,x in rr.items()};t=v['t'];assert t==float(w['time_s']);fr=frames[t]
        for n in 'BCES':near(fr['node',n]['voltage_V'],v['V'+n],'V')
        for d in ds:
            name,c,b,e=d[:4];q=fr['branch',name];assert (q['a'],q['b'],q['c'])==(c,b,e)
            for f,k,unit in [('voltage_V','VCE','V'),('voltage_b_V','VBE','V'),('current_a_A','IC','A'),('current_b_A','IB','A'),('current_c_A','IE','A'),('power_absorbed_W','P','W')]:
                near(q[f],v[name+'_'+k],unit)
            # Pin KCL from the actual three currents (independent of names).
            near(sum(float(q[x]) for x in ['current_a_A','current_b_A','current_c_A']),0.,'A')
        for n in 'CES':
            key='Bias' if n=='S' and case=='sweep' else 'V'+n
            s=fr['branch',key];assert (s['a'],s['b'])==(n,'Z')
            near(s['current_a_A'],v['I_rail'+n],'A');near(s['voltage_V'],v['V'+n],'V');near(s['power_absorbed_W'],v['I_rail'+n]*v['V'+n],'W')
        rb=fr['branch','RB'];near(rb['current_a_A'],v['I_RB'],'A');near(rb['power_absorbed_W'],v['P_resistor'],'W')
        powers={'resistor':v['P_resistor'],'bjt':v['P_bjt'],'source':v['P_source_delivered']}
        for k,p in powers.items():
            near(w['P_'+k+'_W'],p,'W')
            if oldp is not None:energy[k]+=(oldp[k]+p)*0.5*(t-last)
            near(w['E_'+k+'_J'],energy[k],'J')
        near(w['E_balance_J'],0,'J');oldp=powers;last=t
    return err
def main():
    mh=H(F/'SHA256SUMS');assert mh=='d5e406985a61679951e56e136f80a0ac0718896c80706c5d2d1c38fd8a9c3ea7'
    for line in (F/'SHA256SUMS').read_text().splitlines():
        h,n=line.split();assert H(F/n)==h
    refs=json.loads((F/'reference.json').read_text());cases={};refusals={};denied=0
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        for case,perm in itertools.product(g.CASES,[False,True]):
            d=tmp/(case+str(perm));d.mkdir();src=d/'original';src.mkdir();moved=d/'moved';moved.mkdir()
            a=inputs(src,g.files(case,perm));pack=d/'first.ruap';wb(new,'pack-mixed',*a,pack)
            blob=moved/'saved.ruap';wb(new,'save-as',pack,blob);assert H(blob)==H(pack)
            cmd(old,['physics',a[1],d/'direct'],3);shutil.rmtree(src);pack.unlink()
            wb(old,'inspect',blob,status=2);denied+=1;wb(new,'inspect',blob)
            wb(new,'run',blob,d/'project',status=3);assert inventory(d/'project')==inventory(d/'direct')
            e=check(d/'project',refs[case],case);cases[case+str(int(perm))]={'samples':len(refs[case]),'max':e,'sha256':inventory(d/'project')}
        db,deck,mp=g.files('forward')
        for index,(name,from_,to,why) in enumerate([
                ('IS small','1e-12 A','1e-20 A','P_BJT_RANGE'),('Vt high','.026 V','.6 V','P_BJT_RANGE'),
                ('alphaF invalid','.985 1','1 1','P_BJT_RANGE'),('alphaR invalid','.60 1','0.001 1','P_BJT_RANGE'),
                ('wrong TEMP','.026 V','300 K','P_UNIT'),('current orientation','Q C B E','Q C B B','P_PORT'),
                ('fractional iterations','.60 1','.60 1 max-iterations 12.1','P_BJT_RANGE'),
                ('budget out-of-bounds','.60 1','.60 1 max-iterations 65','P_BJT_RANGE'),
                ('duplicate model ID','bjt-npn Q','bjt-npn RB','P_ID')]):
            d=tmp/('reject'+str(index));d.mkdir();a=inputs(d,(db,deck.replace(from_,to),mp));dst=d/'bad.ruap'
            assert why.encode() in wb(new,'pack-mixed',*a,dst,status=2);assert not dst.exists();refusals[name]=why
        # A self-consistently pinned tighter calculation budget has valid metadata
        # but may not be solved. It must not be promoted or publish partial outputs.
        for j,(field,raw,mpedit) in enumerate([
                ('budget',deck.replace('.60 1','.60 1 max-iterations 1'),db.replace('Qbudget\t1\t64','Qbudget\t1\t1')),
                ('range',deck.replace('VC C Z .85 V','VC C Z 100 V'),db.replace('railC\t1\t.85','railC\t1\t100'))]):
            d=tmp/('runtime'+str(j));d.mkdir();a=inputs(d,(mpedit,raw,mp));asset=d/'in.ruap';wb(new,'pack-mixed',*a,asset)
            direct=cmd(old,['physics',a[1],d/'oldout'],2);e=wb(new,'run',asset,d/'newout',status=2)
            assert not (d/'oldout').exists() and not (d/'newout').exists() and not list(d.glob('.ruat-stage-*'))
            assert e==direct and (b'P_SOLVE_CONVERGENCE' in e or b'P_BJT_DOMAIN' in e),(e,direct)
            refusals['runtime-'+field]=e.decode().strip()
    print(json.dumps({'cases':cases,'old_workbench_refuses':denied,'invalid':refusals,'reference_manifest':mh},indent=2,sort_keys=True))
if __name__=='__main__':main()
