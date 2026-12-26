"""Actual native 2:3 multi-rate closed feedback. NEW PREVIOUS(v10) ORACLES NEW_OUT."""
from pathlib import Path
import csv,hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_multirate';sys.path.insert(0,str(F));import circuits
bin,prior,ref,out=[Path(i).resolve() for i in sys.argv[1:]];out.mkdir();(out/'packages').mkdir();sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha((F/'frozen.sha256').read_bytes())=='ba67e33ff3636d9129e2dd74720889301b07df66a2a946bf3173b32ca087d176'
for line in (F/'frozen.sha256').read_text().splitlines():h,q=line.split();assert sha((F/q).read_bytes())==h
meta=json.loads((ref/'summary.json').read_text());cases={};neg={};guards={}
def call(cli,op,args,code):
 r=subprocess.run([cli,'workbench','physical-project-'+op,*args],capture_output=True,timeout=60);assert r.returncode==code,(op,r.returncode,code,r.stderr[:400],r.stdout[:170])
 if code==2:
  if op=='pack-mixed':assert (r.stderr or r.stdout) and b'time_s,tick' not in r.stdout
  else:assert r.stderr and not r.stdout
 return r
def write(d,v):
 d.mkdir()
 for name,data in zip(('net','db','map','g','b'),v):(d/name).write_text(data)
def pack(d,v,f):
 write(d,v);call(bin,'pack-mixed',[d/'db',d/'net',d/'map',d/'p'],0);call(bin,'feedback-pack',[d/'p',d/'g',d/'b',f],0)
def parse(b):return [{k:float(v) for k,v in r.items()} for r in csv.DictReader(io.StringIO(b.decode()))]
flags=('sample_C1','sample_L1','update_S1','update_S2','update_mem_previous_V')
def compare(name,n,raw):
 k=f'{name}_{n}';f=ref/(k+'.csv');assert sha(f.read_bytes())==meta[k]['sha'];gold=parse(f.read_bytes());actual=parse(raw);sw=name==circuits.NAMES[0];old=None
 mx={z:0. for z in ['BE_V','BE_A','commands','held_measurements','memory','storage_jump','switch_V','switch_A','switch_W','power','energy','energy_defect']};cerror=[0.,0.];n0=n1=ns=0;window=[]
 def add(k,x):mx[k]=max(mx[k],abs(x))
 for a,b in zip(actual,gold,strict=True):
  assert all(map(math.isfinite,a.values())) and all(a[z]==b[k] for z,k in [('time_s','t'),('tick','tick'),('graph_updates','graph'),('event_solves','solve'),('switch_transitions','changes')]+[(z,z) for z in flags])
  for j,s in enumerate(('C1_V','L1_A')):
   x=a['state_'+s];add(('BE_V','BE_A')[j],x-b['state_'+s]);add('storage_jump',x-a['before_'+s]);cerror[j]=max(cerror[j],abs(x-b['continuous_'+s]));add('held_measurements',a['input_'+s]-b['input_'+s]);u='S'+str(j+1)+'_V'
   for cl in ('command_','applied_'):add('commands',a[cl+u]-b['command_'+u])
   add('commands',a['before_'+u]-b['before_'+u])
  add('memory',a['mem_previous_V']-b['mem_previous_V']);e=a['capacitor_J']+a['inductor_J'];add('energy',e-b['energy'])
  for side in ('left_','right_'):
   for z in ('source_W','resistor_W'):add('power',a[side+z]-b[side+z])
   add('power',a[side+'source_W']-sum(a[side+j] for j in ('capacitor_W','inductor_W','resistor_W','ideal_W')))
   if sw:
    for lab in ('W1_','W2_'):
     assert a[side+lab+'closed']==b[side+lab+'closed']
     for unit in ('V','A'):add('switch_'+unit,a[side+lab+unit]-b[side+lab+unit])
     add('switch_W',a[side+lab+'V']*a[side+lab+'A']-a[side+lab+'W'])
  if old:
   p,pe=old
   for j,header in enumerate(('input_C1_V','input_L1_A','command_S1_V','command_S2_V','mem_previous_V')):
    if not a[flags[j]]:assert a[header]==p[header],(name,k,a['time_s'],header)
   dt=a['time_s']-p['time_s'];dv=a['state_C1_V']-p['state_C1_V'];di=a['state_L1_A']-p['state_L1_A'];add('energy_defect',dt*(a['left_source_W']-a['left_resistor_W']-a['left_ideal_W'])-(e-pe)-(.1875*dv*dv+.4375*di*di)/2)
  if a['tick']:
   du=int(a['update_S1']+a['update_S2']);n0+=du==0;n1+=du==1;ns+=du==2;window.append([a['time_s'],*(int(a[z]) for z in flags),int(a['switch_transitions']),int(a['event_solves'])])
  old=(a,e)
 assert all(v<2e-9 for v in mx.values()) and mx['storage_jump']<2e-11 and mx['energy_defect']<3e-11 and len(window)==9 and n0>0 and n1>0 and ns>0
 if sw:assert window[6][1:6]==[1]*5 and window[6][6]==2 and window[-1][1:6]==[1,0,0,1,0]
 else:assert window[-1][1:6]==[0,1,1,0,1]
 return dict(rows=len(actual),calendar=window,no_source_due=n0,one_source_due=n1,two_sources_due=ns,native_graph_updates=int(actual[-1]['graph_updates']),native_right_solves=int(actual[-1]['event_solves']),switch_instants=sum(z['switch_transitions']>0 for z in actual),absolute=mx,continuous_error=cerror,csv_sha=sha(raw))
with tempfile.TemporaryDirectory() as tmp:
 td=Path(tmp)
 for name in circuits.NAMES:
  prev=None
  for n in (8,32,128):
   k=f'{name}_{n}';pk=[];tr=[]
   for suf in ('','order','renamed'):
    d=td/(k+suf);f=out/'packages'/(k+suf+'.ruaf');pack(d,circuits.make(name,n,suf),f);shutil.rmtree(d);call(prior,'feedback-run',[f],2);data=call(bin,'feedback-run',[f],3).stdout;assert call(bin,'feedback-run',[f],3).stdout==data;pk.append(sha(f.read_bytes()));tr.append(data)
   assert len(set(pk))==3 and len(set(tr))==1
   r=compare(name,n,tr[0]);e=r['continuous_error']
   if prev:assert all(a>2.8*b for a,b in zip(prev,e)),(name,prev,e)
   if n==128:assert max(e)<.003
   prev=e;cases[k]=dict(**r,packages=pk);(out/(k+'.csv')).write_bytes(tr[0])
 for kind in ('limit64','second-memory'):
  f=out/'packages'/(kind+'.ruaf');pack(td/kind,circuits.make(fault=kind),f);raw=call(bin,'feedback-run',[f],3).stdout;rr=parse(raw);(out/(kind+'.csv')).write_bytes(raw)
  if kind=='limit64':
   first=rr[0];assert first['update_S1']==first['update_mem_previous_V']==1 and all(r['update_S1']==r['update_mem_previous_V']==0 and r['command_S1_V']==first['command_S1_V'] and r['mem_previous_V']==first['mem_previous_V'] for r in rr[1:])
   guards[kind]=dict(rows=len(rr),only_at_t0=True,final_command=rr[-1]['command_S1_V'])
  else:
   acc=pending=-.1875;lag=prev=-.1625;observed_cur=None;observed_cap=None;u=None;errs=[0.]*3
   for r in rr:
    if r['sample_C1']:observed_cap=r['state_C1_V']
    if r['sample_L1']:observed_cur=r['state_L1_A']
    a=int(r['tick'] and int(r['time_s']*32)%2==0);d=int(r['tick'] and int(r['time_s']*32)%3==0)
    assert r['update_mem_integ_V']==a and r['update_mem_previous_V']==d
    if a:acc=pending;pending=acc+0.0625*0.625*observed_cur
    if d:lag=prev;prev=observed_cap
    if r['update_S1']:u=.3375-.625*observed_cap+1.125*observed_cur+.375*lag+acc
    for i,(name,v) in enumerate([('mem_integ_V',acc),('mem_previous_V',lag),('command_S1_V',u)]):errs[i]=max(errs[i],abs(r[name]-v))
   assert max(errs)<1e-12
   guards[kind]=dict(rows=len(rr),delayed_local_recurrence_error=errs,integrator_updates=sum(z['update_mem_integ_V'] for z in rr),delay_updates=sum(z['update_mem_previous_V'] for z in rr))
 def refuse(name,v,stage,diag=None):
  d=td/('refuse'+str(len(neg)));write(d,v);p=d/'p';f=d/'f'
  if stage=='physical':r=call(bin,'pack-mixed',[d/'db',d/'net',d/'map',p],2);assert not p.exists()
  else:
   call(bin,'pack-mixed',[d/'db',d/'net',d/'map',p],0)
   if stage=='pack':r=call(bin,'feedback-pack',[p,d/'g',d/'b',f],2);assert not f.exists()
   else:call(bin,'feedback-pack',[p,d/'g',d/'b',f],0);r=call(bin,'feedback-run',[f],2)
  msg=(r.stderr or r.stdout).decode().strip();assert not diag or diag in msg,(name,msg);neg[name]=[stage,msg]
 for fault,stage,di in [('near-period','pack','C17_RATE'),('phase','pack','invalid hold configuration'),('cycle','pack','G_LOOP'),('noninteger','pack','C17_RATE'),('excess','pack','C17_RATE'),('same','pack','C17_RATE'),('skip-input','pack','C17_PORT'),('skip-output','pack','C17_PORT'),('too-close','pack','C16_CLOCK'),('resource','pack','LIMIT'),('ic','run','P_SOLVE_'),('overlap','run','P_SOLVE_'),('late-clamp','run','P_SOLVE_'),('many-switches','pack','C17_SCOPE'),('diode','pack','C16_SCOPE')]:refuse(fault,circuits.make(fault=fault),stage,di)
 for name in circuits.NAMES:
  p,d,m,g,l=circuits.make(name)
  for what,a,b,err in [('stale-clock','period tick@1','period tick@2','C12_LOCK'),('stale-rate','capHold.period clock0@1','capHold.period clock0@2','C12_LOCK'),('phase-contract','phase-zero','phase-offset','C7_PROFILE'),('solver','native-unified-dense-be-zoh-1','alternate','C7_PROFILE'),('external-drive','read-only','write','C7_PROFILE'),('reused-rate','coilHold.period clock1@1','coilHold.period clock0@1','C12_LOCK'),('wrong-role','role=lag.period','role=capHold.period','C12_LOCK'),('source-schema','plant timed-holds','plant linear','C17_PLANT'),('bad-time-unit','s\tdemo\tSynthetic per-port','V\tdemo\tSynthetic per-port','C12_PARAMETER'),('bad-num','clock0\t1\t','clock0\t1\t1','C12_PARAMETER')]:
   assert a in l;refuse(name+what,(p,d,m,g,l.replace(a,b)),'pack',err)
  v10=l.replace('bindings 11','bindings 10').replace('sampled-native-multirate','sampled-scheduled-multiport').replace('phase-zero-native-holds-merged-events','merged-calendar-read-left-commit-right').replace('plant timed-holds','plant scheduled-switches')
  refuse(name+'old-v10',(p,d,m,g,v10),'pack')
(out/'summary.json').write_text(json.dumps(dict(cases=cases,refusals=neg,guards=guards),indent=2)+'\n')
data=list(cases.values());print(json.dumps(dict(runs=len(cases),packed_runs=len(cases)*3,rows=sum(z['rows'] for z in data),ticks=sum(z['native_graph_updates'] for z in data),right_solves=sum(z['native_right_solves'] for z in data),no_source_due=sum(z['no_source_due'] for z in data),one_source_due=sum(z['one_source_due'] for z in data),two_sources_due=sum(z['two_sources_due'] for z in data),full_coincident_switch_and_two_sources=sum(v[3:5]==[1,1] and v[6]>0 for e in data for v in e['calendar']),worst={k:max(z['absolute'][k] for z in data) for k in data[0]['absolute']},finest_v_a=[max(v['continuous_error'][i] for k,v in cases.items() if k.endswith('_128')) for i in (0,1)],refusals=len(neg),guards=guards)))
