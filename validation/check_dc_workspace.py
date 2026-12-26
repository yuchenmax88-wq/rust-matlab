"""Frozen analytic RC comparisons for signed independent DC sources; no candidate output determines a reference value."""
import csv,hashlib,json,math,shutil,subprocess,sys,tempfile
from pathlib import Path
F=Path(__file__).resolve().parent/'fixtures/g3_dc_sources';new,old=(Path(x).resolve() for x in sys.argv[1:3])
def H(v):return hashlib.sha256(v).hexdigest()
def run(cli,args,status):
    z=subprocess.run([cli,*args],capture_output=True,timeout=90)
    assert z.returncode==status,(args,z.returncode,z.stdout[:160],z.stderr[:120])
    return z.stdout
def wb(cli,op,*args,status=0):return run(cli,['workbench','physical-project-'+op,*args],status)
def inv(p):return {s.name:H(s.read_bytes()) for s in sorted(p.iterdir())}
def case_files(c,n,perm):
    deck=(F/'rail.physics').read_text().splitlines();db=(F/'rail.tsv').read_text().splitlines();mp=(F/'rail.lock').read_text().splitlines()
    dt={256:'0.0000152587890625',512:'0.00000762939453125',1024:'0.000003814697265625'}[n]
    def change(lines,a,b):
        idx=[i for i,x in enumerate(lines) if a in x];assert len(idx)==1,(a,lines)
        lines[idx[0]]=lines[idx[0]].replace(a,b)
    def revise(id_,oldv,newv,rev):
        change(db,id_+'\t1\t'+oldv+'\t',id_+'\t'+str(rev)+'\t'+newv+'\t')
        change(mp,' '+id_+'@1',' '+id_+'@'+str(rev))
    def drop(key,id_):
        deck[:]=[s for s in deck if not (len(s.split())>=4 and s.split()[1]==key)]
        db[:]=[s for s in db if not s.startswith(id_+'\t')]
        mp[:]=[s for s in mp if not s.startswith(key+':')]
    if n!=1024:
        change(deck,'time 0.000003814697265625','time '+dt);revise('step','0.000003814697265625',dt,3 if n==256 else 2)
    if c in ['floating','reversed']:
        change(deck,'-0.4 V','0.65 V');revise('initial','-0.4','0.65',2)
    if c=='floating':
        change(deck,'Vsrc U Z 1.25','Vsrc U B -1.25');change(mp,'Vsrc:U:Z:','Vsrc:U:B:');revise('supply','1.25','-1.25',2)
        change(deck,'Isrc T Z','Isrc Z T');change(mp,'Isrc:T:Z:','Isrc:Z:T:')
        deck.insert(deck.index('node U')+1,'node B');deck.append('resistor Return B Z 100 ohm');change(mp,'nodes T U','nodes B T U')
        db.append('returnR\t1\t100\tohm\tdemo\tSigned-DC-synthetic\tFloating source return');mp.append('Return:B:Z:resistance returnR@1')
    if c=='reversed':
        change(deck,'Vsrc U Z','Vsrc Z U');change(mp,'Vsrc:U:Z:','Vsrc:Z:U:')
    if c in ['reversed','voltage-only']:drop('Load','load')
    if c in ['reversed','current-only']:
        change(deck,'2 mA','-2 mA');revise('bias','2','-2',2)
    if c=='current-only':
        drop('Vsrc','supply');drop('Feed','feed');deck.remove('node U');change(mp,'nodes T U','nodes T')
    if c=='voltage-only':drop('Isrc','bias')
    if perm:
        idx=next(i for i,s in enumerate(deck) if s.split()[0] in {'voltage','current','resistor','capacitor'});deck=deck[:idx]+list(reversed(deck[idx:]))
    return tuple('\n'.join(x)+'\n' for x in (deck,db,mp))
def screen(out,raw,c,n):
    rr=list(csv.DictReader(raw.decode().splitlines()));waves=list(csv.DictReader((out/'waveforms.csv').read_text().splitlines()))
    assert len(rr)==len(waves)==n+1
    frames={}
    for r in csv.DictReader((out/'audit.csv').read_text().splitlines()):
        f=frames.setdefault(float(r['time_s']),{});k=(r['kind'],r['label']);assert k not in f;f[k]=r
    ends={'Ct':('T','Z')}
    if c!='current-only':
        ends['Vsrc']=('Z','U') if c=='reversed' else (('U','B') if c=='floating' else ('U','Z'));ends['Feed']=('U','T')
    if c=='floating':ends['Return']=('B','Z')
    if c not in ['reversed','voltage-only']:ends['Load']=('T','Z')
    if c!='voltage-only':ends['Isrc']=('Z','T') if c=='floating' else ('T','Z')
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
            if key in ['Vsrc','Isrc']:minp=min(minp,p);maxp=max(maxp,p);active-=p
            if key in ['Feed','Load','Return']:res+=p
        see('KCL_A',max(abs(v) for v in kcl.values()));see('power_W',pw);see('power_W',float(w['P_source_W'])-active);see('power_W',float(w['P_resistor_W'])-res)
        es=float(w['E_source_J']);loss=float(w['E_resistor_J']);de=float(w['E_storage_J'])
        see('source_energy_J',es-float(r['delivered']));see('heat_J',loss-float(r['loss']))
        see('state_energy_J',de-(float(r['stored'])-e0));see('balance_J',de+loss-es);see('balance_J',float(w['E_balance_J']))
    assert len(frames)==n+1 and worst['KCL_A']<=5e-11 and worst['power_W']<=5e-10,worst
    assert worst['voltage_V']<={256:.004,512:.00095,1024:.00025}[n] and worst['current_A']<={256:30e-6,512:8e-6,1024:2e-6}[n],worst
    if n==1024:assert max(worst[k] for k in ['source_energy_J','heat_J','state_energy_J','balance_J'])<=5e-9,worst
    return worst,[minp,maxp]
def main():
    frozen=F/'SHA256SUMS';assert H(frozen.read_bytes())=='9c9125029b2fcb7c7e0f706fd3b415ba6c7a129af80e543bc5956b1b9044cd69'
    hh={s.split()[1]:s.split()[0] for s in frozen.read_text().splitlines()};assert all(H((F/x).read_bytes())==hh[x] for x in ['generate.py','CONTRACT.md'])
    results={};source_bounds=[]
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        for c in ['rail','floating','reversed','current-only','voltage-only']:
            last=None;fine=None
            for n,perm in [(256,False),(512,False),(1024,False),(1024,True)]:
                ref=subprocess.check_output([sys.executable,'-B',F/'generate.py',c,str(n)]);assert H(ref)==hh[f'{c}-{n}.csv']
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
    assert min(source_bounds)<0<max(source_bounds)
    print(json.dumps({'cases':results,'older_reader_refused':len(results),'source_power_range_W':[min(source_bounds),max(source_bounds)]},indent=2,sort_keys=True))
if __name__=='__main__':main()
