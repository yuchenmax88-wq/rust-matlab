"""Black-box regression of the isolated, read-only, synthetic project view."""
from __future__ import annotations
from pathlib import Path
from hashlib import sha256
from tempfile import TemporaryDirectory
import json,shutil,subprocess,stat
base=Path(__file__).resolve().parent
exe=base/'view/target/release/ruat-authorized-project-view'
cat=base/'authority/catalog-v2.tsv'
snap=base/'studied/g305multi'
def h(b):return sha256(b).hexdigest()
def run(catalog,folder,case,kind,mode,*more,ver='--v1'):
    return subprocess.run([exe,ver,catalog,folder,case,kind,mode,*more],capture_output=True,timeout=15,check=False)
def inventory(folder):
    return {str(p.relative_to(folder)):(p.lstat().st_mode,p.lstat().st_mtime_ns, h(p.read_bytes()) if p.is_file() else None) for p in [folder,*folder.rglob('*')]}
def positive():
    total=0
    for case,n in [('rc',201),('rlc',3001)]:
        d=snap/case
        before=inventory(d)
        for kind,unit,col,wi,ai in [('voltage','V','Vc_V',1,5),('current','A','IC_A',3,6)]:
            f=run(cat,d,case,kind,'frame');assert (f.returncode,f.stderr)==(0,b''),(f.returncode,f.stderr)
            head,tail=f.stdout.split(b'\n',1)
            i=run(cat,d,case,kind,'inspect')
            assert (i.returncode,i.stdout,i.stderr)==(0,head+b'\n',b'')
            assert tail==(d/(kind+'.csv')).read_bytes()
            obj=json.loads(head)
            assert obj=={'schema':'ruat-project-recording-view/1','case':case,'role':'synthetic-external-display-only',
                'admission':{'issuer':'RUAT-synthetic-maintainer','revision':2,'catalog_sha256':h(cat.read_bytes())},
                'project':{'file':'target.ruaw','sha256':h((d/'target.ruaw').read_bytes()),'model':'ruat-graph 1','blocks':3,
                    'sink':{'id':'y','kind':'scope','direction':'input','index_zero_based':0,'width':1,'unit':'V'}},
                'source':{'file':'source.physics','sha256':h((d/'source.physics').read_bytes()),'format':'ruat-physics 1','branch':'C','from':'N2','to':'G','raw_column':col,'kind':kind,'unit':unit},
                'row_stream':{'format':'csv-original','axis':'time_s','samples':n,'bytes':len(tail),'sha256':h(tail)},
                'graph_binding':None,'aligned':False,'compared':False,'review':'pending','numerical_status':'unchecked'}
            raw=[r.split(b',') for r in (d/'raw/waveforms.csv').read_bytes().splitlines()[1:]]
            audit=[r.split(b',') for r in (d/'raw/audit.csv').read_bytes().splitlines()[1:] if r.split(b',')[1:5]==[b'branch',b'C',b'N2',b'G']]
            outs=[tuple(r.split(b',')) for r in tail.splitlines()[1:]]
            assert len(outs)==n
            assert outs==[(r[0],r[wi]) for r in raw]==[(r[0],r[ai]) for r in audit]
            total+=len(outs)
        assert inventory(d)==before
    print(f"4 projections / {total} exact original time/value rows; full receipt match; verified raw waveform and capacitor audit columns; fixture contents, modes and modification times unchanged")
def negative():
    checks=0
    def reject(r):
        nonlocal checks
        assert r.returncode==2 and r.stdout==b'',(r.args,r.returncode,r.stdout)
        checks+=1
    for kw in [dict(case='rlc'),dict(kind='C'),dict(mode='run'),dict(mode='stage'),dict(mode='save'),dict(mode='align'),dict(ver='--v2')]:
        opts=dict(catalog=cat,folder=snap/'rc',case='rc',kind='voltage',mode='frame');opts.update(kw)
        reject(run(**opts))
    reject(run(cat,snap/'rc','rc','voltage','frame','y'))
    with TemporaryDirectory() as tmp:
        t=Path(tmp); d=t/'copy';shutil.copytree(snap/'rc',d)
        for path in ['source.physics','target.ruaw','record.json','raw/audit.csv','raw/waveforms.csv','raw/result.json','voltage.csv','current.csv']:
            p=d/path;old=p.read_bytes()
            p.write_bytes(old[:-1]+bytes([old[-1]^1]))
            reject(run(cat,d,'rc','voltage','inspect'))
            p.write_bytes(old)
        added=d/'approved';added.write_bytes(b'review=passed');reject(run(cat,d,'rc','current','frame'));added.unlink()
        p=d/'target.ruaw';old=p.read_bytes();p.write_bytes(old.replace(b'triple gain V 3',b'triple gain V 4'))
        reject(run(cat,d,'rc','voltage','frame'))
        p.unlink();p.symlink_to(snap/'rc/target.ruaw');reject(run(cat,d,'rc','voltage','inspect'));p.unlink();p.write_bytes(old)
        fake=t/'catalog';fake.write_bytes(cat.read_bytes().replace(b'revision\t2',b'revision\t3'));reject(run(fake,d,'rc','current','frame'))
        p=d/'record.json';raw=json.loads(p.read_bytes());raw['review']='approved';raw['compared']=True;p.write_text(json.dumps(raw))
        reject(run(cat,d,'rc','voltage','frame'))
    print(f"{checks} CLI refusal cases: exit 2, zero stdout")
positive();negative()
