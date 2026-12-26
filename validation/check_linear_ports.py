"""Run v7 linear-registry cases against independent multi-state matrix exponentials. BIN OLD_BIN FRESH_OUTPUT."""
from pathlib import Path
import csv,hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_linear_port';sys.path.insert(0,str(F))
dig=lambda v:hashlib.sha256(v).hexdigest()
assert dig((F/'frozen.sha256').read_bytes())=='ee7441f6ed33098524c8a5dbf34c7022fd8286d6798e7f7956a0980155dccfea'
for row in (F/'frozen.sha256').read_text().splitlines():
 h,n=row.split();assert dig((F/n).read_bytes())==h
import oracle,circuits
new,prev,dest=map(lambda x:Path(x).resolve(),sys.argv[1:]);dest.mkdir();cases={};refusals={}
def call(bin,op,*args,code):
 r=subprocess.run([bin,'workbench','physical-project-'+op,*args],capture_output=True,timeout=90)
 assert r.returncode==code,(op,r.returncode,r.stderr[:350])
 if code==2:assert not r.stdout and r.stderr
 return r
def physical(path,vals):
 path.mkdir()
 for key,s in zip(['net','db','map','graph','link'],vals,strict=True):(path/key).write_text(s)
 p=path/'plant.ruap';call(new,'pack-mixed',path/'db',path/'net',path/'map',p,code=0);return p
def assess(raw,name,ref):
 labels,_,_,_,sel,_,_,stores,_=oracle.sys(name);r=csv.DictReader(io.StringIO(raw.decode()));S=list(map(float,stores));typ=lambda label:('V' if label.startswith('C') else 'A')
 keys=['state_'+a+'_'+typ(a) for a in labels];before=[x.replace('state_','before_') for x in keys]
 assert r.fieldnames[17:]==[v for ab in zip(keys,before) for v in ab]
 ds=[0.]*len(S);ex=[0.]*len(S);jump=[0.]*len(S);pbal=pwork=eerr=drv=predpow=0.;tick=0;old=None
 for row,(exact,be) in zip(r,ref,strict=True):
  q={k:float(x) for k,x in row.items()};assert all(map(math.isfinite,q.values()))
  t=q['time_s'];assert (t,q['tick'])==(float(be['t']),be['tick']);tick+=int(q['tick'])
  state=[q[k] for k in keys];prior=[q[k] for k in before]
  for j,x in enumerate(state):
   jump[j]=max(jump[j],abs(x-prior[j]));ds[j]=max(ds[j],abs(x-float(be['x'][j])),abs(prior[j]-float(be['x'][j])));ex[j]=max(ex[j],abs(x-float(exact['x'][j])))
  assert abs(state[sel]-q['measurement_'+typ(labels[sel])])<2e-11
  assert abs(prior[sel]-q['before_measurement_'+typ(labels[sel])])<2e-11
  drv=max(drv,abs(q['command_V']-float(be['drive'])),abs(q['applied_V']-float(be['drive'])),abs(q['before_drive_V']-float(be['prior'])))
  cap=q['capacitor_J'];coil=q['inductor_J'];eerr=max(eerr,abs(cap-float(be['energy'][0])),abs(coil-float(be['energy'][1])))
  for side in ('left','right'):
   w=[q[side+'_'+z+'_W'] for z in ('source','resistor','capacitor','inductor')]
   pbal=max(pbal,abs(w[0]-sum(w[1:])));predpow=max(predpow,abs(w[0]-float(be[side][0])),abs(w[1]-float(be[side][1])))
  if old:
   oldt,oldx,oldec,oldel,oldu=old;h=t-oldt
   pwork=max(pwork,abs(h*(q['left_source_W']-q['left_resistor_W'])-(cap-oldec)-(coil-oldel)-sum(s*(a-b)**2/2 for s,a,b in zip(S,state,oldx))))
   assert abs(q['before_drive_V']-oldu)<=2e-10
   if not q['tick']:assert q['command_V']==oldu
  old=t,state,cap,coil,q['command_V']
 assert tick==9 and max(ds)<=2e-10 and max(jump)<=2e-11 and drv<=2e-10
 assert eerr<=3e-12 and pbal<=2e-10 and pwork<=3e-12 and predpow<=2e-10
 return dict(rows=len(ref),ticks=tick,state_cols=keys,selected_state=keys[sel],max_state_BE=ds,max_state_exact=ex,max_state_jump=jump,max_drive_BE_V=drv,max_energy_BE_J=eerr,max_power_balance_W=pbal,max_BE_source_ohmic_W=predpow,max_BE_energy_defect_J=pwork,csv_sha=dig(raw))
with tempfile.TemporaryDirectory() as tdir:
 root=Path(tdir)
 for name in oracle.P:
  previous=None
  for n in (8,32,128):
   label=f'{name}-{n}';rr=oracle.reference(name,n)
   metrics=[]
   for reverse in (0,1):
    path=root/(label+str(reverse));p=physical(path,circuits.fixture(name,n,permute=bool(reverse)));f=path/'model.ruaf';call(new,'feedback-pack',p,path/'graph',path/'link',f,code=0)
    moved=root/(label+str(reverse)+' 搬移.ruaf');shutil.move(f,moved);shutil.rmtree(path)
    call(prev,'feedback-run',moved,code=2)
    raw=call(new,'feedback-run',moved,code=3).stdout;assert raw==call(new,'feedback-run',moved,code=3).stdout
    suf='-permuted' if reverse else '';(dest/(label+suf+'.csv')).write_bytes(raw)
    metrics.append(dict(**assess(raw,name,rr),ruaf_sha=dig(moved.read_bytes())))
   assert metrics[0]['state_cols']==metrics[1]['state_cols']
   e=metrics[0]['max_state_exact']
   if previous:assert all(p>=3*x or max(p,x)<=1e-11 for p,x in zip(previous,e)),(label,previous,e)
   if n==128:assert max(e)<=2e-3
   previous=e;cases[label]=dict(nominal=metrics[0],permuted=metrics[1])
 def fail(name,plant,graph,link,stage):
  folder=root/('reject'+str(len(refusals)));folder.mkdir();(folder/'graph').write_text(graph);(folder/'link').write_text(link);f=folder/'bad.ruaf'
  if stage=='pack':
   a=call(new,'feedback-pack',plant,folder/'graph',folder/'link',f,code=2);assert not f.exists()
  else:
   call(new,'feedback-pack',plant,folder/'graph',folder/'link',f,code=0);a=call(new,'feedback-run',f,code=2)
  refusals[name]=dict(stage=stage,message=a.stderr.decode().strip())
 for fault,case,n,stage in [('clamp','two-cap',32,'pack'),('parallel-conflict','two-cap',32,'run'),('cutset','two-coil',32,'run'),('second-source','two-cap',32,'pack'),('current-source','two-cap',32,'pack'),('resource','two-cap',128,'pack')]:
  vals=circuits.fixture(case,n,fault=fault);p=physical(root/fault,vals);fail(fault,p,*vals[-2:],stage)
 assert 'P_LIMIT' in refusals['resource']['message'] and 'work' in refusals['resource']['message']
 for k in ['parallel-conflict','cutset']:assert 'P_SOLVE_RANK' in refusals[k]['message']
 assert 'C13_CLAMP' in refusals['clamp']['message']
 for case in ('two-cap','two-coil','bridge-voltage','bridge-current'):
  vals=circuits.fixture(case);p=physical(root/('fail-'+case),vals);g,b=vals[-2:]
  sense=next(x for x in b.splitlines() if x.startswith('sense ')).split();rev=' '.join([sense[0],sense[1],sense[3],sense[2],*sense[4:]])
  for a,z in [('bindings 7','bindings 6'),('sampled-linear-graph-ports','sampled-graph-ports'),('plant linear','plant RC'),('dense-be-zoh-1','sparse-free-experimental'),
              ('coincident-read-state-then-hold-right','asynchronous-input-first'),('read-only','drive'),(' '.join(sense),rev),(' -> sensor',' -> ref'),('drive command','drive view'),
              ('clock@1','clock@9'),('role=clock.period;','role=unknown;')]:
   assert a in b;fail(case+':'+a+'→'+z,p,g,b.replace(a,z),'pack')
(out:=dest/'summary.json').write_text(json.dumps(dict(cases=cases,refusals=refusals),indent=2)+'\n')
vs=[v for d in cases.values() for v in d.values()]
print(json.dumps(dict(cases=len(cases),permuted=len(cases),rows=sum(v['rows'] for v in vs)//2,samples=sum(v['ticks'] for v in vs)//2,state_pairs=sum(v['ticks']*len(v['state_cols']) for v in vs)//2,all_state_BE=max(max(v['max_state_BE']) for v in vs),all_state_jump=max(max(v['max_state_jump']) for v in vs),finest_state_V=max(e for name,d in cases.items() if name.endswith('-128') for v in d.values() for col,e in zip(v['state_cols'],v['max_state_exact']) if col.endswith('_V')),finest_state_A=max(e for name,d in cases.items() if name.endswith('-128') for v in d.values() for col,e in zip(v['state_cols'],v['max_state_exact']) if col.endswith('_A')),power_balance=max(v['max_power_balance_W'] for v in vs),energy_defect=max(v['max_BE_energy_defect_J'] for v in vs),refusals=len(refusals))))
