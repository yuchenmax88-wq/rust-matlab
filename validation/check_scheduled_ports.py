"""Actual CLI shared hardware-event/graph calendar; NEW V9 GOLDENS NEW_DIRECTORY."""
from pathlib import Path
import csv,hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_scheduled_bank';sys.path.insert(0,str(F));import circuits
bin,old,ref,out=[Path(i).resolve() for i in sys.argv[1:]];out.mkdir();(out/'packages').mkdir();sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha((F/'frozen.sha256').read_bytes())=='1cb441e0babb78340187aa4c7aabb41ecf98e399f368c18b768a2afb9ee02965'
for ln in (F/'frozen.sha256').read_text().splitlines():
 s,n=ln.split();assert sha((F/n).read_bytes())==s
meta=json.loads((ref/'summary.json').read_text());cases={};neg={};guards={}
def call(cli,op,args,rc):
 r=subprocess.run([cli,'workbench','physical-project-'+op,*args],capture_output=True,timeout=60)
 assert r.returncode==rc,(op,r.returncode,rc,r.stderr[:500],r.stdout[:400])
 if rc==2:
  if op=='pack-mixed':assert (r.stderr or r.stdout) and b'time_s,tick' not in r.stdout
  else:assert r.stderr and not r.stdout
 return r
def prepare(d,v):
 d.mkdir()
 for f,s in zip(('net','db','map','g','b'),v): (d/f).write_text(s)
def pack(d,v,path):
 prepare(d,v);call(bin,'pack-mixed',[d/'db',d/'net',d/'map',d/'p'],0);call(bin,'feedback-pack',[d/'p',d/'g',d/'b',path],0)
def parse(x):return [{k:float(v) for k,v in z.items()} for z in csv.DictReader(io.StringIO(x.decode()))]
def check(k,n,raw):
 p=ref/(k+'.csv');assert sha(p.read_bytes())==meta[k]['sha'];g=parse(p.read_bytes());got=parse(raw)
 err={z:0. for z in ('BE_V','BE_A','switch_V','switch_A','switch_W','storage_jump','held','drive','memory','power','energy','work_defect')};ex=[0.,0.];prev=None;events=[];drives={};non_tick_changes=0
 def track(z,x):err[z]=max(err[z],abs(x))
 for a,b in zip(got,g,strict=True):
  assert all(map(math.isfinite,a.values()))
  assert [a[z] for z in ('time_s','tick','switch_transitions','graph_updates','event_solves')]==[b[z] for z in ('t','tick','changes','graph','solve')]
  if a['switch_transitions']:
   events.append([a['time_s'],int(a['switch_transitions']),int(a['tick'])])
   if not a['tick'] and any(abs(a['right_'+j+'_A']-a['left_'+j+'_A'])>1e-8 for j in ('W1','W2')):non_tick_changes+=1
  for j,z in enumerate(('C1_V','L1_A')):
   actual=a['state_'+z];track(('BE_V','BE_A')[j],actual-b['state_'+z]);track('storage_jump',a['before_'+z]-actual);ex[j]=max(ex[j],abs(actual-b['continuous_'+z]))
   track('held',a['input_'+z]-b['input_'+z]);s=f'S{j+1}_V'
   for col in ('command_','applied_'):track('drive',a[col+s]-b['command_'+s])
   track('drive',a['before_'+s]-b['before_'+s])
  if a['tick']:drives[a['time_s']]=sum(abs(a['applied_S'+str(j)+'_V']-a['before_S'+str(j)+'_V'])>1e-8 for j in (1,2))
  track('memory',a['mem_previous_V']-b['mem_previous_V']);e=a['capacitor_J']+a['inductor_J'];track('energy',e-b['energy'])
  for side in ('left_','right_'):
   for z in ('W1_','W2_'):
    assert a[side+z+'closed']==b[side+z+'closed']
    for u in ('V','A'):track('switch_'+u,a[side+z+u]-b[side+z+u])
    track('switch_W',a[side+z+'W']);track('switch_W',a[side+z+'V']*a[side+z+'A']-a[side+z+'W'])
   for z in ('source_W','resistor_W'):track('power',a[side+z]-b[side+z])
   track('power',a[side+'source_W']-sum(a[side+z] for z in ('resistor_W','ideal_W','capacitor_W','inductor_W')))
  if prev:
   pa,pe=prev;d=a['time_s']-pa['time_s'];diss=(.1875*(a['state_C1_V']-pa['state_C1_V'])**2+.4375*(a['state_L1_A']-pa['state_L1_A'])**2)/2
   track('work_defect',d*(a['left_source_W']-a['left_resistor_W']-a['left_ideal_W'])-(e-pe)-diss)
   if not a['tick']:
    assert all(a[z]==pa[z] for z in ('command_S1_V','command_S2_V','mem_previous_V','graph_updates','input_C1_V','input_L1_A'))
  prev=(a,e)
 assert all(v<=2e-9 for v in err.values()) and err['storage_jump']<=2e-11 and err['work_defect']<=3e-11
 assert len(events)==7 and sum(q for _,q,_ in events)==10 and sum(t and q==2 for _,q,t in events)==3
 assert all(q==2 for q in drives.values()) and non_tick_changes==4 and runsizes(n)==len(got)
 return dict(rows=len(got),events=events,coincident_drive_updates=drives,non_tick_branch_changes=non_tick_changes,graph_updates=got[-1]['graph_updates'],right_solves=got[-1]['event_solves'],absolute=err,continuous_error=ex,sha=sha(raw))
def runsizes(n):return 8*n+4
with tempfile.TemporaryDirectory() as temp:
 root=Path(temp)
 for c in circuits.NAMES:
  earlier=None
  for n in (8,32,128):
   key=f'{c}_{n}';tr=[];pk=[]
   for suf in ('','order','renamed'):
    d=root/(key+suf);f=out/'packages'/(key+suf+'.ruaf');pack(d,circuits.make(c,n,suf),f);shutil.rmtree(d);call(old,'feedback-run',[f],2);data=call(bin,'feedback-run',[f],3).stdout;assert call(bin,'feedback-run',[f],3).stdout==data;tr.append(data);pk.append(sha(f.read_bytes()))
   assert len(set(tr))==1 and len(set(pk))==3
   v=check(key,n,tr[0]);ex=v['continuous_error']
   if earlier:assert all(a>2.8*b for a,b in zip(earlier,ex))
   if n==128:assert max(ex)<.003
   earlier=ex;cases[key]=dict(**v,packages=pk);(out/(key+'.csv')).write_bytes(tr[0])
 def reject(name,v,stage,expect=None):
  d=root/('no'+str(len(neg)));prepare(d,v);f=d/'f';p=d/'p'
  if stage=='physical':r=call(bin,'pack-mixed',[d/'db',d/'net',d/'map',p],2);assert not p.exists()
  else:
   call(bin,'pack-mixed',[d/'db',d/'net',d/'map',p],0)
   if stage=='pack':r=call(bin,'feedback-pack',[p,d/'g',d/'b',f],2);assert not f.exists()
   else:call(bin,'feedback-pack',[p,d/'g',d/'b',f],0);r=call(bin,'feedback-run',[f],2)
  diag=(r.stderr or r.stdout).decode().strip();assert expect is None or expect in diag,(name,diag);neg[name]=[stage,diag]
 for part in ('eight','prefix','no-clamp'):
  f=out/'packages'/(part+'.ruaf');pack(root/part,circuits.make(n=8 if part=='eight' else 32,fault=part),f);raw=call(bin,'feedback-run',[f],3).stdout;rows=parse(raw);(out/(part+'.csv')).write_bytes(raw)
  guards[part]={'rows':len(rows),'total_changes':sum(int(r['switch_transitions']) for r in rows),'last_t':rows[-1]['time_s'],'last_state_V':rows[-1]['state_C1_V']}
  if part=='eight':assert sum(int(r['switch_transitions']) for r in rows)==16 and max(r['switch_transitions'] for r in rows)==8
  else:assert abs(rows[-1]['state_C1_V'])>0.05 and rows[-1]['time_s']==(1/32 if part=='prefix' else 2/32)
 prefix=parse((out/'prefix.csv').read_bytes());whole=parse((out/'no-clamp.csv').read_bytes());assert whole[:len(prefix)]==prefix
 traces=[]
 for sf in ('','order'):
  f=out/'packages'/('transfer'+sf+'.ruaf');pack(root/('transfer'+sf),circuits.make(variant=sf,fault='transfer'),f);raw=call(bin,'feedback-run',[f],3).stdout;traces.append(raw)
 assert traces[0]==traces[1];(out/'transfer.csv').write_bytes(traces[0]);rr=parse(traces[0]);exchanges=0
 for r in rr:
  for side in ['left','right']:
   u,w=r[side+'_SelU_closed'],r[side+'_SelW_closed'];assert u+w==1
   rail1,rail2=[r[k+'_S'+str(i)+'_V'] for i in (1,2) for k in [('before' if side=='left' else 'applied')]]
   sense=r['state_C1_V'];sel=rail1 if u else rail2
   assert abs(r[side+'_SelU_V']-(sel-rail1))<1e-11 and abs(r[side+'_SelW_V']-(sel-rail2))<1e-11
   assert abs(r[side+'_SelU_A']+r[side+'_SelW_A']+(sel-sense)/3.625)<1e-11
  if r['left_SelU_closed']!=r['right_SelU_closed']:exchanges+=1;assert r['tick'] and r['switch_transitions']==4
 assert exchanges==2;guards['transfer']={'swaps':exchanges,'both_orders_identical':True}
 reject('overlapping-source-selector',circuits.make(fault='overlap'),'run','P_SOLVE_')
 for fault,stage,expect in [('late-clamp','run','P_SOLVE_'),('ic','run','P_SOLVE_'),('source-conflict','pack','C14_CONSTRAINT'),('clamp','pack','C13_CLAMP'),('resource','pack','LIMIT'),('none','pack','C16_SCOPE'),('many-switches','pack','C16_SCOPE'),('fixed','pack','C16_SCOPE'),('diode','pack','C16_SCOPE'),('calendar-budget','pack','C16_CLOCK'),('too-close','pack','C16_CLOCK'),('outside','physical','P_SWITCH_SCHEDULE'),('unordered','physical','P_SWITCH_SCHEDULE'),('same-switch-same-time','physical','P_SWITCH_SCHEDULE'),('too-many-events','physical','expected bounded')]:reject(fault,circuits.make(fault=fault),stage,expect)
 physical=root/'native129';physical.write_text(circuits.make(fault='too-many-events')[0]);r=subprocess.run([bin,'physics',physical],capture_output=True,timeout=30);diag=(r.stderr or r.stdout).decode().strip();assert r.returncode==2 and 'line exceeds 1024 bytes' in diag,diag;neg['native129']=['physics',diag]
 for c in circuits.NAMES:
  p,db,m,g,b=circuits.make(c);row=next(x for x in m.splitlines() if x.startswith('W1:') and 'event:1:time' in x)
  for oldk,newk in [(row,row+'2'),(row,row.replace('event:1:time','event:1:closed')),(row,row.replace('W1:','W8:'))]:
   reject(c+'_'+newk,(p,db,m.replace(oldk,newk),g,b),'physical')
  for a,z in [('bindings 10','bindings 9'),('read-only','drive'),('plant scheduled-switches','plant linear'),('merged-calendar-read-left-commit-right','sequential'),('period tick@1','period tick@2'),(' -> cap',' -> coil'),('native-unified-dense-be-zoh-1','sparse-experiment')]:reject(c+a,(p,db,m,g,b.replace(a,z)),'pack')
  reject(c+'v8',(p,db,m,g,b.replace('bindings 10','bindings 8').replace('sampled-scheduled','sampled-linear').replace('merged-calendar-read-left-commit-right','coincident-read-all-then-commit-all').replace('plant scheduled-switches','plant linear')),'pack','C14_SCOPE')
  reject(c+'control-switch',(p,db,m,g,b.replace('period tick@1','drive beta -> W1 A G\nperiod tick@1')),'pack')
(out/'summary.json').write_text(json.dumps(dict(cases=cases,refusals=neg,guards=guards),indent=2)+'\n');data=list(cases.values())
print(json.dumps(dict(physics_grids=len(cases),actual_packages=3*len(cases),rows=sum(z['rows'] for z in data),switch_boundaries=7*len(data),individual_changes=10*len(data),merged_tick_switch=3*len(data),nontick_transitions=4*len(data),ticks=9*len(data),event_solves=13*len(data),every_boundary_storage_pairs=13*len(data)*2,worst={k:max(v['absolute'][k] for v in data) for k in data[0]['absolute']},max_fine_vs_expm=[max(q['continuous_error'][j] for k,q in cases.items() if k.endswith('_128')) for j in (0,1)],refusals=len(neg),guards=guards)))
