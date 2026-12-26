"""Independent subprocess oracle for the two synthetic observation declarations; no solver invocation."""
from pathlib import Path
from tempfile import TemporaryDirectory
import csv, hashlib, io, json, shutil, subprocess
base = Path(__file__).resolve().parent
exe = base/'view/target/release/ruat-inspect-port-link'
catalog,rc,rlc=base/'authority/catalog-v2.tsv',base/'studied/g305multi/rc',base/'studied/g305multi/rlc'
d = base/'view/tests/links'
project=d/'matched-rc.ruaw'
h=lambda b:hashlib.sha256(b).hexdigest()
def inventory(p):
 return {str(f.relative_to(p)):(f.lstat().st_mode,f.lstat().st_mtime_ns,h(f.read_bytes()) if f.is_file() else None) for f in [p,*p.rglob('*')]}
def run(link,mode='inspect',target=project,root=rc,cat=catalog,version='--v1',extra=()):
 return subprocess.run([exe,version,cat,root,target,link,mode,*extra],capture_output=True,timeout=8)
def valid():
 before=(inventory(d),inventory(rc))
 for q,u,col,driver,sink in [('voltage','V','Vc_V','vc_state','cap_voltage'),('current','A','IC_A','ic_state','cap_current')]:
  link=d/(q+'.link')
  r=run(link,'frame');assert (r.returncode,r.stderr)==(0,b''),r.stderr
  head,rows=r.stdout.split(b'\n',1); s=json.loads(head)
  inspect=run(link);assert (inspect.returncode,inspect.stdout,inspect.stderr)==(0,head+b'\n',b'')
  assert rows==(rc/(q+'.csv')).read_bytes()
  orig=rc/'target.ruaw'; deck=rc/'source.physics'
  axis=[line.split(b',')[0] for line in rows.splitlines()[1:]]
  a=h(b'\n'.join(axis)+b'\n'); assert len(axis)==201 and all(float(x)==min(i*.00002,.004) for i,x in enumerate(axis))
  assert s==dict(schema='ruat-observation-link-inspection/1',relation='read-only-observation',binding_revision=1,binding_sha256=h(link.read_bytes()),
    capture_catalog=dict(issuer='RUAT-synthetic-maintainer',revision=2,sha256=h(catalog.read_bytes())),
    capture_case='rc',capture_project_sha256=h(orig.read_bytes()),
    source=dict(sha256=h(deck.read_bytes()),kind='capacitor',id='C',**{'from':'N2'},to='G',column=col,quantity=q,unit=u,shape='real-scalar'),
    observer=dict(project_sha256=h(project.read_bytes()),driver=driver,driver_direction='output',driver_port=0,scope=sink,scope_direction='input',scope_port=0,width=1,unit=u),
    row_stream=dict(format='original-csv',sha256=h(rows),bytes=len(rows),samples=201,axis_sha256=a,axis_unit='s',nominal_step_s='0.00002',horizon_s='0.004',recorded_axis_matches_declared_grid=True),
    injects_signal=False,executed=False,aligned=False,compared=False,review='pending',numerical_status='unchecked')
  assert s['capture_project_sha256']!=s['observer']['project_sha256']
  audit=[line.split(b',') for line in (rc/'raw/audit.csv').read_bytes().splitlines()[1:] if line.split(b',')[1:5]==[b'branch',b'C',b'N2',b'G']]
  raw=[line.split(b',') for line in (rc/'raw/waveforms.csv').read_bytes().splitlines()[1:]]
  actual=[line.split(b',') for line in rows.splitlines()[1:]]
  assert actual==[[row[0],row[5 if q=='voltage' else 6]] for row in audit]==[[row[0],row[1 if q=='voltage' else 3]] for row in raw]
  print(q, json.dumps(s,sort_keys=True,ensure_ascii=True))
 assert before==(inventory(d),inventory(rc))
 print('2 observed ports, each 201 original pairs; 402 frame rows exact vs waveform AND physical branch audit; no input modified.')
def invalid():
 ct=0
 def no(r):
  nonlocal ct
  assert (r.returncode,r.stdout)==(2,b''),(r.args,r.returncode,r.stdout)
  ct+=1
 good=d/'voltage.link'
 for mode in ['run','inject','align','compare','save','approve','unknown']:no(run(good,mode))
 for opts in [dict(version='--v2'),dict(extra=('extra',)),dict(root=rlc),dict(target=rc/'target.ruaw'),dict(target=good),dict(cat=good),dict(link=project),dict(link=rlc/'target.ruaw')]: no(run(**({'link':good}|opts)))
 with TemporaryDirectory() as tmp:
  tmp=Path(tmp);side=tmp/'changed.link';raw=good.read_bytes().splitlines(keepends=True)
  for i in range(1,len(raw)):
   k=raw[i].split(b'\t')[0];side.write_bytes(b''.join(raw[:i]+[k+b'\tdifferent\n']+raw[i+1:]));no(run(side))
  for forged in [b'',b'x'*2049,b'\xff',good.read_bytes()[:-1],b''.join(raw[1:]),b''.join(raw[:3]+[raw[2]]+raw[3:]),good.read_bytes().replace(b'sink\tcap_voltage:in:0',b'sink\tsupply_voltage:in:0'),good.read_bytes().replace(b'capacitor:C:N2:G',b'capacitor:C:G:N2'),good.read_bytes().replace(b'voltage',b'current'),good.read_bytes()+b'approved\ttrue\n']:
   side.write_bytes(forged);no(run(side))
  f=tmp/'observer.ruaw'
  for altered in [project.read_bytes().replace(b'1000 1000 1 0 0.5',b'1001 1000 1 0 0.5'),project.read_bytes().replace(b'0.00002 0.004',b'0.00003 0.004'),b'x'*4097,b'',project.read_bytes().replace(b'block cap_voltage scope V',b'block cap_voltage scope A')]:
   f.write_bytes(altered);no(run(good,target=f))
  f.unlink();f.symlink_to(project);no(run(good,target=f))
  side.unlink();side.symlink_to(good);no(run(side))
  badroot=tmp/'capture';shutil.copytree(rc,badroot)
  for rel in ['source.physics','record.json','voltage.csv','current.csv','raw/audit.csv','raw/waveforms.csv','raw/result.json','target.ruaw']:
   p=badroot/rel;old=p.read_bytes();p.write_bytes(old[:-1]+bytes([old[-1]^1]));no(run(good,root=badroot));p.write_bytes(old)
  fake=tmp/'catalog';fake.write_bytes(catalog.read_bytes().replace(b'revision\t2',b'revision\t3'));no(run(good,cat=fake))
 print(f'{ct} invalid CLI calls: all exit 2 and emit zero stdout.')
if __name__=='__main__':valid();invalid()
