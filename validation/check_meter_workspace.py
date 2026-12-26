"""Check actual native-through-current metadata and dynamics, including archived unknown fields."""
from pathlib import Path
import csv,gzip,hashlib,importlib.util,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_meter_control'
sp=importlib.util.spec_from_file_location('authored_demo',F/'inputs.py');g=importlib.util.module_from_spec(sp);sp.loader.exec_module(g)
NEW,OLD=map(lambda p:Path(p).resolve(),sys.argv[1:3]);H=lambda b:hashlib.sha256(b).hexdigest()
def run(cli,args,rc):
    p=subprocess.run([cli,*args],capture_output=True,timeout=90)
    assert p.returncode==rc,(cli,args,p.returncode,p.stdout[:400],p.stderr[:300])
    return p.stdout+p.stderr
def wb(cli,op,*args,rc=0):return run(cli,['workbench','physical-project-'+op,*args],rc)
def inv(d):return {p.name:H(p.read_bytes()) for p in d.iterdir()}
def put(d,data):
    a=[d/n for n in ['locked.tsv','net.physics','bindings.lock']]
    for p,v in zip(a,data,strict=True):p.write_text(v)
    return a
def check(out,ref,case,n,deck):
    j=json.loads((out/'result.json').read_text());assert j['solver']['method']=='unified_mna' and j['status']=='unchecked' and j['samples']==n+1
    frames={};ledger={'res':0.,'ctrl':0.,'source':0.};er=dict.fromkeys(['V','A','energy_J','meter_V','KCL_A'],0.);prev=None;last=0.;mins={};maxs={}
    nodes={s.split()[1] for s in deck.splitlines() if s.startswith('node ')};ends={s.split()[1]:tuple(s.split()[2:4]) for s in deck.splitlines() if len(s.split())>=4 and not s.startswith('time ')}
    for r in csv.DictReader((out/'audit.csv').read_text().splitlines()):
        frame=frames.setdefault(float(r['time_s']),{});k=r['kind'],r['label'];assert k not in frame;frame[k]=r
    def observe(k,v):assert math.isfinite(v);er[k]=max(er[k],abs(v))
    waves=list(csv.DictReader((out/'waveforms.csv').read_text().splitlines()));rr=list(csv.DictReader(ref.decode().splitlines()))[::1024//n];assert len(rr)==len(waves)==len(frames)==n+1
    E0=float(rr[0]['stored'])
    for w,row in zip(waves,rr,strict=True):
        r={k:float(v) for k,v in row.items()};t=r['time'];assert t==float(w['time_s']);fr=frames[t]
        assert set(fr)=={('node',k) for k in nodes}|{('branch',k) for k in ends}
        active=loss=controlled=0.;bal={k:0. for k in nodes|{'Z'}}
        for node in nodes:observe('V',float(fr['node',node]['voltage_V'])-r[node])
        for k,(a,b) in ends.items():
            q=fr['branch',k];assert (q['a'],q['b'],q['c'])==(a,b,'')
            v,i,p=map(float,[q['voltage_V'],q['current_a_A'],q['power_absorbed_W']]);observe('V',v-r[k+'_V']);observe('A',i-r[k+'_A']);bal[a]+=i;bal[b]-=i
            assert abs(v*i-p)<1e-13
            if k in ['M','M2']:observe('meter_V',v);assert abs(p)<1e-13
            if k in ['VS','Pump']:active-=p
            if k in ['Feed','Ry','Rw']:loss+=p
            if k in ['F','H']:controlled+=p
            mins[k]=min(i,mins.get(k,math.inf));maxs[k]=max(i,maxs.get(k,-math.inf))
        observe('KCL_A',max(abs(x) for x in bal.values()))
        for key,val in [('source',active),('resistor',loss),('controlled',controlled)]:assert abs(float(w['P_'+key+'_W'])-val)<1e-13
        if prev is not None:ledger['ctrl']+=(prev+controlled)*(t-last)/2
        prev=controlled;last=t
        for value,expected in [(float(w['E_source_J']),r['delivered']),(float(w['E_resistor_J']),r['loss']),(float(w['E_storage_J']),r['stored']-E0),(float(w['E_balance_J']),0),(ledger['ctrl'],r['ctrl'])]:
            observe('energy_J',value-expected)
    observe('energy_J',j['energy_ledger_j']['controlled_absorbed']-rr_as_float(rr[-1],'ctrl'))
    assert mins['M']<0<maxs['M'] and mins['M2']>0
    factor=(1024/n)**2
    assert er['V']<30e-6*factor and er['A']<.25e-6*factor and er['energy_J']<2e-9*factor and er['meter_V']<1e-11 and er['KCL_A']<1e-10,(case,n,er)
    return er
def rr_as_float(row,key):return float(row[key])
def check_feedback(root):
    # A nontrivial change of topology: the metered current itself contains the
    # feedback injection at A. Closed form for m is 1/(1-g), not an open-loop gain.
    from fractions import Fraction
    rows=[('clock:step','step','0.1','s'),('clock:end','end','0.3','s'),
          ('Feed:G:S:dc-current','ii','1','A'),('Up:S:A:resistance','r1','4','ohm'),
          ('Down:A:X:resistance','r2','2','ohm')]
    output={}
    for i,gain in enumerate(['0.5','-0.5','0','1']):
        d=root/f'feedback{i}';d.mkdir()
        rs=rows+[('F:G:A:meter:M:X:G:current-gain','g',gain,'1')]
        db='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'+''.join(f'{k}\t1\t{x}\t{u}\tdemo\tfeedback-KCL\tsynthetic\n' for _,k,x,u in rs)
        mp='ruat-mixed-bindings 3\nprofile native-oriented-with-meters\nsolver native-unified-default\nground G\nnodes A S X\ncurrent-meter M X G\n'+''.join(f'{field} {k}@1\n' for field,k,_,_ in rs)
        net='ruat-physics 2\ntime 0.1 s 0.3 s\nground G\nnode S\nnode A\nnode X\ncurrent Feed G S 1 A\nresistor Up S A 4 ohm\nresistor Down A X 2 ohm\ncurrent-sensor M X G\n'+f'current-controlled-current F G A M {gain} 1\n'
        a=put(d,(db,net,mp));dst=d/'feedback.ruap';wb(NEW,'pack-mixed',*a,dst)
        if gain=='1':
            e=wb(NEW,'run',dst,d/'project',rc=2);od=run(OLD,['physics',a[1],d/'direct'],2);assert e==od and not (d/'project').exists() and not (d/'direct').exists()
            output['singular']=e.decode().strip()
            continue
        wb(NEW,'run',dst,d/'project',rc=3);run(OLD,['physics',a[1],d/'direct'],3);assert inv(d/'project')==inv(d/'direct')
        m=1/(1-Fraction(gain));v={'X':0,'A':2*m,'S':4+2*m};i={'M':m,'F':Fraction(gain)*m,'Feed':1,'Up':1,'Down':m}
        rs=list(csv.DictReader((d/'project/audit.csv').read_text().splitlines()))
        assert len(rs)==4*(len(v)+len(i))
        for row in rs:
            if row['kind']=='node':assert abs(float(row['voltage_V'])-v[row['label']])<1e-12
            else:assert abs(float(row['current_a_A'])-i[row['label']])<1e-12
        output[gain]={'measured_A':str(m),'sha256':inv(d/'project')}
    return output
def main():
    frozen=F/'SHA256SUMS';assert H(frozen.read_bytes())=='8318f41b73fe24f0f4469e33b73d546f67beb3e2e4e91aaccb44e620f4c0773c'
    h={s.split()[1]:s.split()[0] for s in frozen.read_text().splitlines()}
    for name in ['inputs.py','generate.py','CONTRACT.md','meter.tsv','meter.physics','meter.lock']:assert H((F/name).read_bytes())==h[name]
    cases={};rej={};oldre=0
    with tempfile.TemporaryDirectory() as tmp:
        t=Path(tmp)
        for c in g.CASES:
            raw=gzip.decompress((F/(c+'.csv.gz')).read_bytes());assert H(raw)==h[c+'.csv'];prior=None
            for n,perm in [(256,False),(512,False),(1024,False),(1024,True)]:
                d=t/f'{c}-{n}-{int(perm)}';d.mkdir();src=d/'source';src.mkdir();data=g.files(c,n,perm);a=put(src,data);orig=d/'out.ruap';wb(NEW,'pack-mixed',*a,orig);m=d/'moved';m.mkdir();saved=m/'saved.ruap';wb(NEW,'save-as',orig,saved)
                assert H(saved.read_bytes())==H(orig.read_bytes());run(OLD,['physics',a[1],d/'old-result'],3);shutil.rmtree(src);orig.unlink()
                wb(OLD,'inspect',saved,rc=2);oldre+=1;info=json.loads(wb(NEW,'inspect',saved));assert info['profile']=='native-oriented-with-meters' and not info['executed'] and not info['external_record_input']
                wb(NEW,'run',saved,d/'native-result',rc=3);assert inv(d/'old-result')==inv(d/'native-result')
                err=check(d/'native-result',raw,c,n,data[1]);cases[d.name]={'samples':n+1,'max':err,'sha256':inv(d/'native-result')}
                if prior is not None and not perm:assert prior>2.5*err['V'],(c,n,prior,err['V'])
                if not perm:prior=err['V']
        feedback=check_feedback(t)
        db,deck,mp=g.files('shared'); m2='current-meter M2 K Z'
        mut=[('missing standalone declaration',deck,mp.replace(m2+'\n','')),('duplicate declared meter',deck,mp.replace(m2,m2+'\n'+m2)),('stale meter direction',deck.replace('current-sensor M X Z','current-sensor M Z X'),mp),('dangling reference',deck.replace('Y M -1.25','Y Lost -1.25'),mp),('independent source as meter',deck.replace('Y M -1.25','Y VS -1.25'),mp),('other existing same-unit meter',deck.replace('Y M -1.25','Y M2 -1.25'),mp),('meter replaced by voltage probe',deck.replace('current-sensor M X Z','voltage-sensor M X Z'),mp),('unsupported standalone voltage probe',deck+'voltage-sensor Vobs S Z\n',mp),('no silent old format',deck,mp.replace('bindings 3','bindings 2').replace('with-meters','scalars')),('relabel consumer gain',deck,mp.replace('current-gain','voltage-gain')),('wrong transresistance unit',deck.replace('-300 ohm','-300 S'),mp)]
        for i,(key,net,mapping) in enumerate(mut):
            d=t/('reject'+str(i));d.mkdir();a=put(d,(db,net,mapping));dst=d/'bad.ruap';rej[key]=wb(NEW,'pack-mixed',*a,dst,rc=2).decode().strip();assert not dst.exists() and not list(d.glob('.ruat-stage-*'))
        # Database policies for active transfer and passive named Ohms differ.
        # Rows are demo, exact id@revision, and never promoted by execution.
        for i,(name,database,mapping) in enumerate([
                ('negative named ohm',db.replace('-300\tV/A','-300\tohm'),mp),
                ('unexpected same-dimension spelling',db.replace('-300\tV/A','-300\tV*A^-1'),mp),
                ('wrong transfer dimension',db.replace('-300\tV/A','-300\tS'),mp),
                ('angle used as current ratio',db.replace('-1.25\t1','-1.25\trad'),mp),
                ('unavailable transfer revision',db.replace('trans\t1\t-300','trans\t2\t-300'),mp),
                ('changed database transfer',db.replace('trans\t1\t-300','trans\t1\t-299'),mp),
            ]):
            d=t/('dbreject'+str(i));d.mkdir();a=put(d,(database,deck,mapping));dst=d/'bad.ruap'
            rej[name]=wb(NEW,'pack-mixed',*a,dst,rc=2).decode().strip()
            if name=='negative named ohm':assert 'ohm must be positive' in rej[name]
            assert not dst.exists() and not list(d.glob('.ruat-stage-*'))
        equivalents={}
        for i,(value,unit) in enumerate([(300,'ohm'),(300,'V/A'),(0,'V/A')]):
            d=t/('unit'+str(i));d.mkdir()
            revised=db.replace('trans\t1\t-300\tV/A',f'trans\t2\t{value}\t{unit}')
            net=deck.replace('H W Z M -300 ohm',f'H W Z M {value} ohm')
            mapping=mp.replace('trans@1','trans@2')
            a=put(d,(revised,net,mapping));dst=d/'accepted.ruap';wb(NEW,'pack-mixed',*a,dst);ins=json.loads(wb(NEW,'inspect',dst));assert 'trans@2' in ins['manifest'] and not ins['executed'] and 'demo' in str(ins['database'])
            wb(NEW,'unpack-data',dst,d/'restored.tsv');assert (d/'restored.tsv').read_text()==revised
            wb(NEW,'run',dst,d/'project',rc=3);run(OLD,['physics',a[1],d/'direct'],3);assert inv(d/'project')==inv(d/'direct')
            equivalents[str(value)+unit]=inv(d/'project')
        assert equivalents['300ohm']==equivalents['300V/A'] and equivalents['0V/A']!=equivalents['300ohm']
    print(json.dumps({'cases':cases,'old_workbench_rejections':oldre,'negative':rej,'closed_loop_feedback':feedback,'role_unit_gates':equivalents,'reference_manifest':H(frozen.read_bytes())},indent=2,sort_keys=True))
if __name__=='__main__':main()
