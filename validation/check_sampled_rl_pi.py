"""Full synthetic sampled current PI CLI regression. Inputs: current executable, pre-C11 executable, fresh output."""
from pathlib import Path
import csv,hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_sampled_rl_pi';sys.path.insert(0,str(F))
digest=lambda b:hashlib.sha256(b).hexdigest()
assert digest((F/'frozen.sha256').read_bytes())=='c6168fd1fd9820a713b02e2c7f167761295acd3735564ef1376100ed93e1bdb2'
for line in (F/'frozen.sha256').read_text().splitlines():
 h,n=line.split();assert digest((F/n).read_bytes())==h
import oracle,decks
new,prev,out=map(lambda s:Path(s).resolve(),sys.argv[1:]);out.mkdir()
def cli(binary,label,*args,status):
 r=subprocess.run([binary,'workbench','physical-project-'+label,*args],capture_output=True,timeout=90)
 assert r.returncode==status,(label,r.returncode,r.stderr[:300])
 if status==2:assert not r.stdout and r.stderr
 return r
def inputs(path,values):
 path.mkdir()
 for f,s in zip(['net','db','mapping','graph','lock'],values,strict=True):(path/f).write_text(s)
 plant=path/'plant.ruap';cli(new,'pack-mixed',path/'db',path/'net',path/'mapping',plant,status=0);return plant
def assess(data,refs,ki,L):
 rows=csv.reader(io.StringIO(data.decode()));assert next(rows)==oracle.COL.split(',')
 mbe=[0.]*13;mex=[0.]*13;energy=jump=rec=sum_err=0.;ticks=0;last=ticked=None
 for row,(exact,be) in zip(rows,refs,strict=True):
  v=list(map(float,row));assert len(v)==13 and all(map(math.isfinite,v))
  assert v[:2]==[float(n) for n in be[:2]]
  for metric,expected in [(mbe,be),(mex,exact)]:
   for i in range(13):metric[i]=max(metric[i],abs(v[i]-float(expected[i])))
  jump=max(jump,abs(v[2]-v[6]));sum_err=max(sum_err,abs(v[3]-v[11]-v[12]))
  if last:
   assert abs(v[7]-last[4])<2e-10
   h=v[0]-last[0];energy=max(energy,abs(h*v[8]*v[2]-(v[9]-last[9])-L/2*(v[2]-last[2])**2))
  if v[1]:
   if ticked:
    dt=v[0]-ticked[0];assert dt==0.03125
    rec=max(rec,abs(v[12]-ticked[12]-dt*ki*ticked[10]))
   ticks+=1;ticked=v
  else:assert (v[3],v[10:13])==(last[3],last[10:13])
  last=v
 assert ticks==9 and jump<=2e-11 and rec<=2e-12 and sum_err<=2e-12
 assert max(mbe)<=2e-10 and max(mbe[2],mbe[6],mbe[10])<=2e-11 and mbe[9]<=2e-12 and energy<=1e-12,mbe
 return dict(rows=len(refs),ticks=ticks,max_BE=mbe,max_exact=mex,energy_defect_J=energy,jump_A=jump,integral_update_defect_V=rec,PI_sum_defect_V=sum_err)
cases={};neg={}
with tempfile.TemporaryDirectory() as tmp:
 root=Path(tmp)
 for name in oracle.P:
  before=None
  for n in (8,32,128):
   code=f'{name}-{n}';path=root/code;plant=inputs(path,decks.fixture(name,n));f=path/'feedback.ruaf'
   cli(new,'feedback-pack',plant,path/'graph',path/'lock',f,status=0)
   moved=root/(code+' 搬移.ruaf');shutil.move(f,moved);shutil.rmtree(path)
   cli(prev,'feedback-run',moved,status=2)
   data=cli(new,'feedback-run',moved,status=3).stdout;assert data==cli(new,'feedback-run',moved,status=3).stdout
   (out/(code+'.csv')).write_bytes(data)
   m=assess(data,oracle.reference(name,n),float(oracle.P[name][7]),float(oracle.P[name][2]))
   e=[m['max_exact'][k] for k in (2,3)]
   if before:assert all(p>=3*v or max(p,v)<=1e-11 for p,v in zip(before,e)),(code,before,e)
   if n==128:assert e[0]<=1e-3 and e[1]<=3e-3,(code,e)
   before=e;cases[code]=dict(**m,csv_sha=digest(data),ruaf_sha=digest(moved.read_bytes()))
 vals=decks.fixture();d,db,m,g,b=vals
 path=root/'bad';p=inputs(path,vals)
 def no(name,graph=g,binding=b,plant=p,stage='pack'):
  (path/'variant-graph').write_text(graph);(path/'variant-bind').write_text(binding)
  dst=path/('bad'+str(len(neg))+'.ruaf')
  args=[plant,path/'variant-graph',path/'variant-bind',dst]
  if stage=='run':
   cli(new,'feedback-pack',*args,status=0);r=cli(new,'feedback-run',dst,status=2)
  else:
   r=cli(new,'feedback-pack',*args,status=2);assert not dst.exists()
  neg[name]=dict(stage=stage,diagnostic=r.stderr.decode().strip())
 for a,z in [('bindings 5','bindings 4'),('sampled-current-RL-PI','sampled-voltage-RC-PI'),('native-discrete-delayed-rectangle','same-tick-sum'),
              ('external-observation read-only','external-observation override'),('dense-be-zoh-1','sparse-free-experimental'),('Lc X G','Lc G X'),
              ('Vsrc U G','Vsrc G U'),('kp@1','ki@1'),('bias@1','bias@9'),('integral0','initial-error'),
              ('4.75\tV/A/s','4.75\tohm/s'),('4.75\tV/A/s','4.75\tV/A'),('4.75\tV/A/s','4.75\t1/s'),
              ('-0.145\tV','-0.145\tV/s'),('2.625\tV/A','2.625\tohm'),('2.625\tV/A','2.625\t1'),
              ('0.2125\tA','0.2125\tV'),('0.03125\ts','0.03\ts')]:
  assert a in b;no(a+'→'+z,binding=b.replace(a,z))
 for a,z in [('4.75 V/A/s A','4.75 ohm/s A'),('4.75 V/A/s A','4.75 V/A A'),('4.75 V/A/s A','4.75 V/A/s V'),
   ('2.625 V/A A','2.625 ohm A'),('2.625 V/A A','2.625'),('block sense constant A','block sense constant V'),
   ('discrete_integrator','integrator'),('discrete_integrator V 0.03125 -0.145','delay V 0.03125 -0.145'),
   (' 0.03125 -0.145',' 0.0625 -0.145'),(' -0.145',' 0.0'),('V 2.625','V 0.0'),('V/s 4.75','V/s 1.2345'),
   ('drive sum V ++','drive sum V +-'),('error sum A +-','error sum A ++'),('wire ki integral','wire p integral'),
   ('wire integral drive.1','wire p drive.1'),('wire drive command','wire integral command'),('command scope V','command log V'),
   ('discrete_integrator V 0.03125','sampled_integrator V 0.03125 none'),('solver discrete','solver rk4')]:
  assert a in g;no(a+'→'+z,graph=g.replace(a,z))
 # Saturation and reset are not this controller. Even correctly typed clipping is rejected.
 no('state feedback clipped',g.replace('wire drive command','block clip saturation V -0.2 0.2\nwire drive clip\nwire clip command'))
 # Large finite locked parameters must never leak partial CSV after arithmetic failure.
 no('overflow in graph',g.replace('4.75 V/A/s A','1e308 V/A/s A').replace('A 0.2125','A 10.0'),
    b.replace('4.75\tV/A/s','1e308\tV/A/s').replace('0.2125\tA','10.0\tA'),stage='run')
 fd=F.parent/'g3_sampled_rlc';rp=root/'rlc.ruap';cli(new,'pack-mixed',fd/'plant.tsv',fd/'plant.physics',fd/'plant.lock',rp,status=0)
 no('RLC not enrolled',plant=rp)
(out/'summary.json').write_text(json.dumps(dict(cases=cases,refusals=neg),indent=2)+'\n')
print(json.dumps(dict(cases=len(cases),rows=sum(k['rows'] for k in cases.values()),ticks=sum(k['ticks'] for k in cases.values()),max_BE_A=max(max(v['max_BE'][i] for i in (2,6,10)) for v in cases.values()),max_BE_V=max(max(v['max_BE'][i] for i in (3,4,5,7,8,11,12)) for v in cases.values()),fine_continuous_state_A=max(v['max_exact'][2] for k,v in cases.items() if k.endswith('-128')),fine_continuous_command_V=max(v['max_exact'][3] for k,v in cases.items() if k.endswith('-128')),max_integral_update_defect_V=max(v['integral_update_defect_V'] for v in cases.values()),max_PI_sum_defect_V=max(v['PI_sum_defect_V'] for v in cases.values()),max_energy_defect_J=max(v['energy_defect_J'] for v in cases.values()),jump_A=max(v['jump_A'] for v in cases.values()),refusals=len(neg))))
