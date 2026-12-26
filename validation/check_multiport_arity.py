"""Validate rectangular and maximum port banks with separate exact/BE reference; BIN PREV_BIN NEW_DIR."""
from pathlib import Path
import csv,hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_multiport';sys.path.insert(0,str(F));h=lambda b:hashlib.sha256(b).hexdigest()
assert h((F/'rect.sha256').read_bytes())=='90fe280c32a275f954d27f1ea2d99d70e1bf82aaf73065c5e394efcbe4b45f18'
for line in (F/'rect.sha256').read_text().splitlines():
 wanted,name=line.split();assert h((F/name).read_bytes())==wanted
from rect_decks import make
from rect_reference import reference
bin,old,out=map(lambda x:Path(x).resolve(),sys.argv[1:]);out.mkdir();data={}
def run(exe,op,*args,code=0):
 r=subprocess.run([exe,'workbench','physical-project-'+op,*args],capture_output=True,timeout=40);assert r.returncode==code,(op,r.returncode,r.stderr[:400]);return r.stdout
for mode in ('2x3','3x2','4x4'):
 traces=[];packages=[]
 for suff in ('','order','renamed'):
  with tempfile.TemporaryDirectory() as d:
   d=Path(d)
   for k,v in zip(['net','db','map','graph','link'],make(mode,suff)):(d/k).write_text(v)
   run(bin,'pack-mixed',d/'db',d/'net',d/'map',d/'plant');f=out/(mode+suff+'.ruaf');run(bin,'feedback-pack',d/'plant',d/'graph',d/'link',f)
   packages.append(h(f.read_bytes()))
  run(old,'feedback-run',f,code=2);traces.append(run(bin,'feedback-run',f,code=3))
 assert len(set(traces))==1 and len(set(packages))==3
 raw=traces[0];(out/(mode+'.csv')).write_bytes(raw);mx=ex=jmp=drive=memory=0.;ids=['C1_V','C2_V','L1_A']+(['C3_V'] if mode=='4x4' else []);reader=csv.DictReader(io.StringIO(raw.decode()));ns,nu=map(int,mode.split('x'))
 assert sum(n.startswith('input_') for n in reader.fieldnames)==ns and sum(n.startswith('command_') for n in reader.fieldnames)==nu
 oracle=reference(mode)
 for row,(exact,be) in zip(reader,oracle,strict=True):
  r={k:float(v) for k,v in row.items()};assert all(map(math.isfinite,r.values()))
  for j,col in enumerate(ids):
   x=r['state_'+col];p=r['before_'+col];mx=max(mx,abs(x-float(be[0][j])),abs(p-float(be[0][j])));jmp=max(jmp,abs(x-p));ex=max(ex,abs(x-float(exact[0][j])))
  for j,(u,l) in enumerate(zip(be[1],be[2])):
   rid='S'+str(j+1)+'_V';drive=max(drive,abs(r['command_'+rid]-float(u)),abs(r['applied_'+rid]-float(u)),abs(r['before_'+rid]-float(l)))
  memory=max(memory,abs(r['mem_previous_V']-float(be[3])))
 assert mx<2e-10 and drive<2e-10 and jmp<2e-11 and memory<2e-10,(mode,mx,drive,jmp,memory)
 data[mode]=dict(rows=len(oracle),ticks=9,max_BE=mx,jump=jmp,drive=drive,memory=memory,max_exact_SI=ex,sha=h(raw),packages=packages)
(out/'summary.json').write_text(json.dumps(data,indent=2)+'\n');print(json.dumps(data))
