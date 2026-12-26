"""Actual CLI+WASM project/ref/workspace replay; no measured or private inputs."""
import csv,json,math,subprocess,sys,struct
from fractions import Fraction as Q
from pathlib import Path
exe,page,o=[Path(a).resolve() for a in sys.argv[1:]];v=Path(__file__).resolve().parent
o.mkdir();src=o/'source';subprocess.run([sys.executable,v/'fixtures/g3_locked_meter/oracle.py',src],check=True)
def call(*args,code=0,inp=None):
    r=subprocess.run([exe,*args],cwd=o,input=inp,capture_output=True,timeout=20)
    assert r.returncode==code,(args,r.returncode,code,r.stdout[:500],r.stderr[:180])
    return r.stdout
def read(name):return (o/name).read_bytes()
def save(name,b):(o/name).write_bytes(b)
def jr(*args,**kw):return json.loads(call(*args,**kw))
def checkrows(path,ref):
    with path.open() as a,ref.open() as b:
        aa=csv.reader(a);bb=csv.reader(b);assert next(aa)==next(bb)
        for idx,(u,w) in enumerate(zip(aa,bb,strict=True)):
            assert [struct.pack(">d",float(x)) for x in u]==[struct.pack(">d",float(x)) for x in w],(idx,u,w)
for r in [7,8]:
    for t in ['','.false']:
        k=f'rev{r}{t}';call('pack',src/'db',src/(k+'.model'),k+'.ruat','base=Meter@4',f'drive=Drive@{r}')
        d=jr('project',k+'.ruat','raw'+k,code=int(bool(t)));assert d['checks'][0]['pass']!=bool(t)
        call('workbench','pack',k+'.ruat',k+'.ruaw','--reference',src/f'rev{r}.ref','--evidence',src/'evidence')
        a=jr('workbench','run',k+'.ruaw','eng'+k,code=int(bool(t)));assert a['point_checks']==('fail' if t else 'pass') and a['reference']['status']=='pass'
        assert read('eng'+k+'/waveforms.csv')==read('raw'+k+'/waveforms.csv')
        checkrows(o/('raw'+k)/'waveforms.csv',src/f'rev{r}.ref')
        prm=next(x for x in d['parameters'] if x['name']=='P');assert (prm['record'],prm['review'],prm['source'],prm['unit'])==(f'Drive@{r}','pending',f'Synthetic revision {r}','W' if r==7 else 'mW')
# One genuinely moved measurement trajectory as explicitly selected columns in
# an ordinary workspace. Do not invent per-variable unit/provenance fields.
wave=read('engrev7/waveforms.csv');header,floats=wave.split(b'\n',1);assert header==b'time_s,E_J,change_J,P_W'
save('points.csv',floats);save('capture.m',b'rev7_last_J=data(1025,3); rev7_power_W=data(1,4); axis_W=[0.00006103515625,0.00018310546875];')
w=jr('calc','capture.m','saved','points.csv')
s='saved/workspace.ruws';call('workbench','pack','rev7.ruat','handed.ruaw','--workspace',s,'--reference',src/'rev7.ref','--evidence',src/'evidence')
assert jr('resume','handed.ruaw')==jr('resume',s)==w
call('workbench','save-edit','handed.ruaw','bad.ruaw',inp=read('rev8.ruat'),code=2);assert not (o/'bad.ruaw').exists()
sav=read('handed.ruaw')
call('workbench','save-edit','handed.ruaw','iterated.ruaw','--detach-reference',inp=read('rev8.ruat'))
ins=jr('workbench','run','iterated.ruaw','iteration');assert ins['reference']['status']=='unchecked' and ins['point_checks']=='pass'
assert jr('resume','iterated.ruaw')==w and read('handed.ruaw')==sav
assert call('workbench','source','iterated.ruaw')==read('rev8.ruat')
call('workbench','save-as','iterated.ruaw','moved.ruaw');assert read('moved.ruaw')==read('iterated.ruaw')
grid=jr('grid','moved.ruaw','drive:W=@axis_W');assert grid['status']=='unchecked'
for k,case in enumerate(grid['cases']):
    assert next(x['value'] for x in case['final'] if x['name']=='change')==w['variables']['axis_W']['data'][k]
for rr,expected in [(7,1),(8,0)]:
    name=f'new-ref{rr}';call('workbench','pack','rev8.ruat',name,'--workspace',s,'--reference',src/f'rev{rr}.ref','--evidence',src/'evidence')
    d=jr('workbench','run',name,name+'-result',code=expected);assert d['reference']['status']==('fail' if expected else 'pass') and d['point_checks']=='pass'
bad=read('rev8.ruat').replace(b'Drive@8',b'Drive@7').replace(b'Drive\t8\t',b'Drive\t7\t')
d=jr('workbench','save-edit','handed.ruaw','bad.ruaw','--detach-reference',inp=bad,code=2);assert 'LOCKED_REVISION' in d['message'] and not (o/'bad.ruaw').exists()
# Wrong unit is structurally invalid (2), distinct from numerical failure (1).
save('wrongref',(src/'rev8.ref').read_bytes().replace(b'change_J',b'change_V'))
call('workbench','pack','rev8.ruat','wrong.ruaw','--reference','wrongref','--evidence',src/'evidence')
assert jr('workbench','run','wrong.ruaw','never',code=2)['reference']['status']=='error' and not (o/'never').exists()
wa=subprocess.run(['node',v/'check_locked_meter_wasm.mjs',page,o,o],capture_output=True,check=True)
wasm=json.loads(wa.stdout)
for r in [7,8]:
    for t in ['','.false']:
        k=f'{r}{t}';assert wasm[k]['status']==('fail' if t else 'pass')
        assert read('wasm'+k+'.csv')==read('engrev'+k+'/waveforms.csv')
        assert jr('resume','wasm'+k+'.ruws')['variables']['lastJ']['data']==[wasm[k]['lastJ']]
print(json.dumps({'project_revs':[7,8],'per_rev_samples':1025,'reference_values':6150,'truth_errors':0,'reopened_prior_result_J':w['variables']['rev7_last_J']['data'][0],'old_reference_on_new_revision':'fail','wrong_unit':'error/no file','carried_review':'pending','wasm':wasm}))
