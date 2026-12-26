"""Compare relocated VCVS workspaces against a preceding executable and frozen analytical trajectories."""
import csv, hashlib, json, math, shutil, subprocess, sys, tempfile
from pathlib import Path
F=Path(__file__).resolve().parent/'fixtures/g3_vcvs_transient'
NEW,OLD=(Path(v).resolve() for v in sys.argv[1:3])
def H(b):return hashlib.sha256(b).hexdigest()
def call(cli,args,code):
    r=subprocess.run([cli,*args],capture_output=True,timeout=65)
    assert r.returncode==code,(args,r.returncode,r.stdout[:400],r.stderr[:400])
    return r.stdout
def wb(cli,op,*args,code=0):return call(cli,['workbench','physical-project-'+op,*args],code)
def inv(p):return {f.name:H(f.read_bytes()) for f in sorted(p.iterdir())}
def files(case,n,reverse_order):
    deck=(F/'load.physics').read_text();db=(F/'load.tsv').read_text();mapping=(F/'load.lock').read_text()
    initialdt='0.0000019073486328125'
    dt={256:'0.00000762939453125',512:'0.000003814697265625',1024:initialdt}[n]
    if n!=1024:
        rev=3 if n==256 else 2
        deck=deck.replace(initialdt+' s',dt+' s')
        db=db.replace('step\t1\t'+initialdt,'step\t'+str(rev)+'\t'+dt);mapping=mapping.replace(' step@1',' step@'+str(rev))
    if case=='open':
        deck=''.join(v for v in deck.splitlines(True) if not v.startswith('resistor Load '))
        db=''.join(v for v in db.splitlines(True) if not v.startswith('loadR\t'))
        mapping=''.join(v for v in mapping.splitlines(True) if not v.startswith('Load:'))
    if case=='reverse':
        deck=deck.replace('Eamp U Z S Z','Eamp U Z Z S')
        mapping=mapping.replace('Eamp:U:Z:sense:S:Z:','Eamp:U:Z:sense:Z:S:')
    if reverse_order:
        lines=deck.splitlines(True);deck=''.join(lines[:6]+list(reversed(lines[6:])))
    return deck,db,mapping
def check(folder,raw,n,case):
    ref=list(csv.DictReader(raw.decode().splitlines()))
    audit=list(csv.DictReader((folder/'audit.csv').read_text().splitlines()))
    wave=list(csv.DictReader((folder/'waveforms.csv').read_text().splitlines()))
    assert len(ref)==len(wave)==n+1 and len({r['time_s'] for r in wave})==n+1
    names=['Cs','Leak','Eamp','Feed','Ct']+(['Load'] if case!='open' else [])
    ends={'Cs':('S','Z'),'Leak':('S','Z'),'Eamp':('U','Z'),'Feed':('U','T'),'Ct':('T','Z'),'Load':('T','Z')}
    seen={}
    for r in audit:
        t=float(r['time_s']); key=(r['kind'],r['label']);frame=seen.setdefault(t,{})
        assert key not in frame;frame[key]=r
    assert len(seen)==n+1
    worst={k:0. for k in ['state_V','V','A','KCL_A','P_W','energy_change_J','defect_J','loss_J','signed_control_J']}
    def note(k,v):
        assert math.isfinite(v);worst[k]=max(worst[k],abs(v))
    pcint=0.;pt=0.;pc=0.;e0=float(ref[0]['stored'])
    for rv,w in zip(ref,wave,strict=True):
        t=float(w['time_s']); f=seen[t]
        assert abs(t-float(rv['t']))<=8*math.ulp(t)
        assert len(f)==3+len(names)
        for v in ['S','U','T']:
            value=float(f['node',v]['voltage_V']); dv=value-float(rv[v]);note('V',dv)
            if v in ('S','T'):note('state_V',dv)
        currents={};powers={}
        for nm in names:
            a=f['branch',nm]; assert (a['a'],a['b'])==ends[nm]
            v,i,p=(float(a[k]) for k in ['voltage_V','current_a_A','power_absorbed_W']);currents[nm]=i;powers[nm]=p
            note('V',v-float(rv[nm+'_V']));note('A',i-float(rv[nm+'_A']));note('P_W',p-v*i)
        note('KCL_A',currents['Cs']+currents['Leak']);note('KCL_A',currents['Eamp']+currents['Feed'])
        note('KCL_A',currents['Ct']+currents.get('Load',0)-currents['Feed'])
        note('P_W',sum(powers.values()))
        note('energy_change_J',float(w['E_storage_J'])-(float(rv['stored'])-e0));note('loss_J',float(w['E_resistor_J'])-float(rv['loss']))
        now=powers['Eamp']
        if t:pcint+=(t-pt)*(pc+now)/2
        note('signed_control_J',pcint-float(rv['source']))
        note('defect_J',float(w['E_balance_J']));note('defect_J',float(w['E_storage_J'])+float(w['E_resistor_J'])+pcint)
        pt=t;pc=now
    assert worst['KCL_A']<=5e-11 and worst['P_W']<=5e-10
    assert worst['V']<={256:.006,512:.0015,1024:.00038}[n] and worst['A']<={256:45e-6,512:12e-6,1024:3.2e-6}[n],worst
    if n==1024:assert max(worst[k] for k in ['energy_change_J','defect_J','loss_J','signed_control_J'])<=1e-9,worst
    return worst
def main():
    hashes={p.split()[1]:p.split()[0] for p in (F/'SHA256SUMS').read_text().splitlines()};assert H((F/'SHA256SUMS').read_bytes())=='4253a0a86fd5df1f21785206dd62ed691d2fa589eaadbfe3d182829e8d01179f'
    for f in ['generate.py','CONTRACT.md']:assert H((F/f).read_bytes())==hashes[f]
    payload={};rejects=0
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        for case in ['open','load','reverse']:
            prev=None;fine=None
            for n,perm in [(256,False),(512,False),(1024,False),(1024,True)]:
                ref=subprocess.check_output([sys.executable,'-B',F/'generate.py',case,str(n)]);assert H(ref)==hashes[f'{case}-{n}.csv']
                deck,db,mp=files(case,n,perm);parent=tmp/f'{case}-{n}-{int(perm)}';parent.mkdir()
                src=parent/'inputs';src.mkdir();destination=parent/'isolated';destination.mkdir()
                for fn,txt in [('deck',deck),('db',db),('map',mp)]: (src/fn).write_text(txt)
                old=call(OLD,['physics',src/'deck',parent/'old'],3)
                wb(NEW,'pack-mixed',src/'db',src/'deck',src/'map',src/'source.ruap')
                wb(NEW,'save-as',src/'source.ruap',destination/'saved.ruap')
                assert (src/'source.ruap').read_bytes()==(destination/'saved.ruap').read_bytes()
                shutil.rmtree(src);(destination/'unrelated-record').write_text('Does not enter the model.')
                wb(OLD,'inspect',destination/'saved.ruap',code=2);rejects+=1
                info=json.loads(wb(NEW,'inspect',destination/'saved.ruap'))
                assert info['executed'] is False and info['external_record_input'] is False and info['checked_scalar_locks']==len(db.splitlines())-1
                run=wb(NEW,'run',destination/'saved.ruap',destination/'run',code=3)
                assert run==old and json.loads(run)['status']=='unchecked'
                inv_new=inv(destination/'run'); assert inv_new==inv(parent/'old') and len(inv_new)==3
                met=check(destination/'run',ref,n,case)
                if perm:assert inv_new==fine
                else:
                    if prev is not None:assert prev>=2.4*met['state_V'],(prev,met)
                    prev=met['state_V'];fine=inv_new
                payload[f'{case}-{n}-{int(perm)}']={'samples':n+1,'sha256':inv_new,'max':met}
    print(json.dumps({'kind':'analytical VCVS RC synthetic','cases':payload,'older_reader_rejected':rejects},indent=2,sort_keys=True))
if __name__=='__main__':main()
