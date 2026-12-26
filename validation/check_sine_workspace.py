"""Frozen analytic RC comparisons for signed independent harmonic sources; no candidate output determines a reference value."""
import csv,gzip,hashlib,json,math,shutil,subprocess,sys,tempfile
from pathlib import Path
F=Path(__file__).resolve().parent/'fixtures/g3_sine_sources';new,old=(Path(x).resolve() for x in sys.argv[1:3])
def H(v):return hashlib.sha256(v).hexdigest()
def run(cli,args,status):
    z=subprocess.run([cli,*args],capture_output=True,timeout=90)
    assert z.returncode==status,(args,z.returncode,z.stdout[:160],z.stderr[:120])
    return z.stdout
def wb(cli,op,*args,status=0):return run(cli,['workbench','physical-project-'+op,*args],status)
def inv(p):return {s.name:H(s.read_bytes()) for s in sorted(p.iterdir())}
def case_files(c,n,perm):
    deck=(F/'mixed.physics').read_text().splitlines()
    db=(F/'mixed.tsv').read_text().splitlines()
    mp=(F/'mixed.lock').read_text().splitlines()
    def change(lines,a,b):
        ids=[i for i,x in enumerate(lines) if a in x];assert len(ids)==1
        i=ids[0];lines[i]=lines[i].replace(a,b)
    def drop(name,keys):
        deck[:]=[s for s in deck if not (len(s.split())>=4 and s.split()[1]==name)]
        mp[:]=[s for s in mp if not s.startswith(name+':')]
        db[:]=[s for s in db if s.split('\t')[0] not in keys]
    if n<1024:
        dt={256:'0.0001220703125',512:'0.00006103515625'}[n];rev=3 if n==256 else 2
        change(deck,'time 0.000030517578125','time '+dt)
        change(db,'step\t1\t0.000030517578125','step\t'+str(rev)+'\t'+dt);change(mp,' step@1',' step@'+str(rev))
    if c in ['reversed','voltage-only']:drop('Load',['load'])
    if c=='reversed':
        change(deck,'Vdrive U Z','Vdrive Z U');change(deck,'Idrive T Z','Idrive Z T')
        mp[:]=[s.replace('Vdrive:U:Z:','Vdrive:Z:U:').replace('Idrive:T:Z:','Idrive:Z:T:') for s in mp]
    if c=='current-only':
        drop('Vdrive',['vOffset','vPeak','vRate','vPhase']);drop('Feed',['feed']);deck.remove('node U');change(mp,'nodes T U','nodes T')
    if c=='voltage-only':drop('Idrive',['iOffset','iPeak','iRate','iPhase'])
    if perm:
        idx=next(i for i,s in enumerate(deck) if s.split()[0] in {'voltage-sine','current-sine','resistor','capacitor'})
        deck=deck[:idx]+list(reversed(deck[idx:]))
    return tuple('\n'.join(x)+'\n' for x in (deck,db,mp))
def screen(out,raw,c,n):
    rr=list(csv.DictReader(raw.decode().splitlines()))[::1024//n];waves=list(csv.DictReader((out/'waveforms.csv').read_text().splitlines()))
    assert len(rr)==len(waves)==n+1
    frames={}
    for r in csv.DictReader((out/'audit.csv').read_text().splitlines()):
        f=frames.setdefault(float(r['time_s']),{});k=(r['kind'],r['label']);assert k not in f;f[k]=r
    ends={'Ct':('T','Z')}
    if c!='current-only':
        ends['Vdrive']=('Z','U') if c=='reversed' else ('U','Z');ends['Feed']=('U','T')
    if c in ['mixed','current-only']:ends['Load']=('T','Z')
    if c!='voltage-only':ends['Idrive']=('Z','T') if c=='reversed' else ('T','Z')
    nodes=sorted({x for pair in ends.values() for x in pair}-{'Z'});e0=float(rr[0]['stored'])
    worst={k:0. for k in ['state_V','voltage_V','current_A','KCL_A','power_W','source_energy_J','heat_J','state_energy_J','balance_J']};minp=float('inf');maxp=-minp
    def see(k,z):
        assert math.isfinite(z);worst[k]=max(worst[k],abs(z))
    for t,(r,w) in enumerate(zip(rr,waves,strict=True)):
        expect=float(r['t']);actual=float(w['time_s']);assert abs(actual-expect)<=8*math.ulp(actual)
        f=frames[actual];assert len(f)==len(ends)+len(nodes)
        for key in nodes:
            dz=float(f['node',key]['voltage_V'])-float(r[key]);see('voltage_V',dz)
            if key=='T':see('state_V',dz)
        kcl={k:0. for k in [*nodes,'Z']};pw=0.;active=0.;res=0.
        for key,(a,b) in ends.items():
            e=f['branch',key];assert (e['a'],e['b'])==(a,b)
            v,i,p=(float(e[x]) for x in ['voltage_V','current_a_A','power_absorbed_W'])
            kcl[a]+=i;kcl[b]-=i;pw+=p;see('power_W',p-v*i);see('voltage_V',v-float(r[key+'_V']));see('current_A',i-float(r[key+'_A']))
            if key=='Vdrive':assert abs(v-float(r[key+'_V']))<=5e-12
            if key=='Idrive':assert abs(i-float(r[key+'_A']))<=2e-14
            if key in ['Vdrive','Idrive']:minp=min(minp,p);maxp=max(maxp,p);active-=p
            if key in ['Feed','Load','Return']:res+=p
        see('KCL_A',max(abs(v) for v in kcl.values()));see('power_W',pw);see('power_W',float(w['P_source_W'])-active);see('power_W',float(w['P_resistor_W'])-res)
        es=float(w['E_source_J']);loss=float(w['E_resistor_J']);de=float(w['E_storage_J'])
        see('source_energy_J',es-float(r['delivered']));see('heat_J',loss-float(r['loss']))
        see('state_energy_J',de-(float(r['stored'])-e0));see('balance_J',de+loss-es);see('balance_J',float(w['E_balance_J']))
    assert len(frames)==n+1 and worst['KCL_A']<=5e-11 and worst['power_W']<=5e-10,worst
    assert worst['voltage_V']<={256:.009,512:.0024,1024:.0007}[n] and worst['current_A']<={256:80e-6,512:22e-6,1024:6e-6}[n],worst
    if n==1024:assert max(worst[k] for k in ['source_energy_J','heat_J','state_energy_J','balance_J'])<=15e-9,worst
    return worst,[minp,maxp]
def main():
    frozen=F/'SHA256SUMS';assert H(frozen.read_bytes())=='6810f1105b2691f30b98da040bc9ecd0f9c8966b34206658a8f4ee3975c7c400'
    hh={s.split()[1]:s.split()[0] for s in frozen.read_text().splitlines()};assert all(H((F/x).read_bytes())==hh[x] for x in ['generate.py','CONTRACT.md'])
    results={};source_bounds=[]
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        for c in ['mixed','reversed','current-only','voltage-only']:
            last=None;fine=None
            for n,perm in [(256,False),(512,False),(1024,False),(1024,True)]:
                ref=gzip.decompress((F/(c+'.csv.gz')).read_bytes());assert H(ref)==hh[f'{c}.csv']
                s,db,mp=case_files(c,n,perm);d=tmp/f'{c}-{n}-{int(perm)}';d.mkdir();src=d/'authored';src.mkdir();dest=d/'moved';dest.mkdir()
                for nm,txt in [('deck',s),('db',db),('map',mp)]:(src/nm).write_text(txt)
                direct=run(old,['physics',src/'deck',d/'old'],3);wb(new,'pack-mixed',src/'db',src/'deck',src/'map',src/'original.ruap')
                re=dest/'saved.ruap';wb(new,'save-as',src/'original.ruap',re);assert re.read_bytes()==(src/'original.ruap').read_bytes();shutil.rmtree(src)
                wb(old,'inspect',re,status=2);ins=json.loads(wb(new,'inspect',re));assert not ins['executed'] and not ins['external_record_input']
                z=wb(new,'run',re,dest/'results',status=3);assert z==direct and json.loads(z)['status']=='unchecked' and ins['checked_scalar_locks']==len(db.splitlines())-1
                sig=inv(dest/'results');assert sig==inv(d/'old') and len(sig)==3;met,br=screen(dest/'results',ref,c,n)
                if perm:assert sig==fine
                else:
                    if last is not None:assert last>=2.4*met['state_V'] or max(last,met['state_V'])<1e-12
                    last=met['state_V'];fine=sig
                source_bounds.extend(br);results[d.name]={'max':met,'sha256':sig,'source_power_range_W':br,'samples':n+1}
        # Isolate the parser's phase-increment rule by changing BOTH authored step
        # and lock: this must fail P_AC_STEP, not merely mismatch the snapshot.
        bad=tmp/'bad';bad.mkdir()
        s,db,mp=case_files('mixed',1024,False)
        def rejects(case_s,case_d,case_m,reason=None):
            for nm,tx in [('deck',case_s),('db',case_d),('map',case_m)]: (bad/nm).write_text(tx)
            out=bad/'must-not-exist'; msg=wb(new,'pack-mixed',bad/'db',bad/'deck',bad/'map',out,status=2)
            assert not out.exists() and not list(bad.glob('.ruat-stage-*'))
            if reason:assert reason in json.loads(msg)['message'],msg
        rejects(s.replace('0.000030517578125 s','0.001 s'),db.replace('0.000030517578125','0.001'),mp,'P_AC_STEP')
        rejects(s.replace('30 deg','361 deg'),db.replace('30\tdeg','361\tdeg'),mp,'P_AC_RANGE')
        rejects(s.replace('1.3 V','-1.3 V'),db.replace('1.3\tV','-1.3\tV'),mp,'P_AC_RANGE')
        rejects(s.replace('47 Hz','1001 kHz'),db.replace('47\tHz','1001\tkHz'),mp,'P_AC_RANGE')
        # The first pair aliases in Hertz after division; the second in angular
        # rate after multiplication. Both must still reject a wrong authored lock.
        for x,y in [('240\trad/s','240.00000000000003\trad/s'),('47\tHz','47.00000000000001\tHz'),('240\trad/s','240\tHz'),('47\tHz','47\t1/s'),('30\tdeg','30\t1'),('-0.75\trad','-0.75\t1')]:
            rejects(s,db.replace(x,y),mp)
    assert min(source_bounds)<0<max(source_bounds)
    print(json.dumps({'cases':results,'family_specific_refusals':10,'older_reader_refused':len(results),'source_power_range_W':[min(source_bounds),max(source_bounds)]},indent=2,sort_keys=True))
if __name__=='__main__':main()
