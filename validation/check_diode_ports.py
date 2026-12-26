"""Actual nonlinear feedback CLI; CURRENT PREV_V8 GOLDEN_DIR NEW_DIR."""
from pathlib import Path
from decimal import Decimal as D,localcontext
import csv,hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_diode_bank';sys.path.insert(0,str(F));import circuits
exe,old,ref,out=map(lambda p:Path(p).resolve(),sys.argv[1:]);out.mkdir();(out/'packages').mkdir();h=lambda b:hashlib.sha256(b).hexdigest()
reference=json.loads((ref/'summary.json').read_text())
def call(bin,op,*args,code):
 r=subprocess.run([bin,'workbench','physical-project-'+op,*args],capture_output=True,timeout=60)
 assert r.returncode==code,(op,r.returncode,r.stderr[:450])
 if code==2:
  if op=="pack-mixed":assert (r.stderr or r.stdout) and b"time_s,tick" not in r.stdout
  else:assert r.stderr and not r.stdout
 return r
def write(d,v):
 d.mkdir()
 for nm,s in zip(('net','db','map','graph','link'),v):(d/nm).write_text(s)
def build(d,v,dest):
 write(d,v);call(exe,'pack-mixed',d/'db',d/'net',d/'map',d/'plant',code=0);call(exe,'feedback-pack',d/'plant',d/'graph',d/'link',dest,code=0)
def parse(b):return [{k:float(v) for k,v in row.items()} for row in csv.DictReader(io.StringIO(b.decode()))]
def assess(case,tag,raw):
 p=ref/(tag+'.csv');assert h(p.read_bytes())==reference[tag]['sha'];gold=parse(p.read_bytes());actual=parse(raw);k=2 if case in ('shunt','rail') else 3;labels=['C1_V','L1_A'] if k==2 else ['C1_V','C2_V','L1_A'];stores=[.1875,.4375] if k==2 else [.1875,.25,.4375]
 nd=1 if case=='shunt' else 2
 mx={k:0. for k in ('BE_state','drive','held_input','memory','jump','diode_V','diode_A','diode_W','diode_tot','src_res','balance','energy','work_defect')};ex=[0.]*k;low=[math.inf]*nd;high=[-math.inf]*nd;old=None;ticks=0;side_switch=0;max_r=0.;last_counts=(0,0,0)
 def update(k,x):mx[k]=max(mx[k],abs(x))
 for q,b in zip(actual,gold,strict=True):
  assert all(map(math.isfinite,q.values())) and (q['time_s'],q['tick'])==(b['t'],b['tick']);t=b['t'];ticks+=int(b['tick'])
  if b['tick']:held=[b['x_'+d] for d in labels]
  x=[q['state_'+d] for d in labels]
  for j,d in enumerate(labels):
   update('BE_state',x[j]-b['x_'+d]);update('jump',x[j]-q['before_'+d]);update('held_input',q['input_'+d]-held[j]);ex[j]=max(ex[j],abs(x[j]-b['continuous_'+d]))
   z='S'+str(j+1)+'_V';update('drive',q['command_'+z]-b['u_'+str(j)]);update('drive',q['applied_'+z]-b['u_'+str(j)]);update('drive',q['before_'+z]-b['prior_'+str(j)])
  e=q['capacitor_J']+q['inductor_J'];update('energy',e-b['energy']);update('memory',q['mem_previous_V']-b['mem'])
  for side in ('left','right'):
   power=0.
   for j in range(nd):
    name=side+'_D'+str(j+1)+'_'
    for unit in ('V','A','W'):update('diode_'+unit,q[name+unit]-b[name+unit])
    power+=q[name+'W'];update('diode_W',q[name+'W']-q[name+'V']*q[name+'A']);assert q[name+'W']>=-1e-14
    low[j]=min(low[j],q[name+'A']);high[j]=max(high[j],q[name+'A'])
   update('diode_tot',q[side+'_junction_W']-power)
   for m in ('source_W','resistor_W'):update('src_res',q[side+'_'+m]-b[side+'_'+m])
   update('balance',q[side+'_source_W']-sum(q[side+'_'+u+'_W'] for u in ('resistor','junction','capacitor','inductor')))
  if b['tick']:side_switch+=int(any(abs(q[f'left_D{j+1}_A']-q[f'right_D{j+1}_A'])>1e-6 for j in range(nd)))
  cnt=tuple(q[z] for z in ('newton_iterations','newton_evaluations','newton_backtracks'));assert all(a>=b and a==int(a) for a,b in zip(cnt,last_counts)) and cnt[0]>0;last_counts=cnt
  if old:
   ot,ox,oe=old;work=(t-ot)*(q['left_source_W']-q['left_resistor_W']-q['left_junction_W']);update('work_defect',work-(e-oe)-sum(s*(a-b)**2/2 for s,a,b in zip(stores,x,ox)))
  old=t,x,e
 assert ticks==9 and all(x<=2e-9 for k,x in mx.items()) and mx['jump']<=2e-11 and mx['energy']<=3e-11 and mx['work_defect']<=3e-11,(tag,mx)
 return dict(rows=len(actual),ticks=ticks,cols=labels,maxima=mx,continuous_error=ex,diode_min_A=low,diode_max_A=high,diode_current_jump_ticks=side_switch,newton_final=last_counts,csv_sha=h(raw))
cases={};neg={};guards={}
with tempfile.TemporaryDirectory() as td:
 root=Path(td)
 for case in circuits.P:
  prev=None
  for n in (8,32,128):
   tag=f'{case}-{n}';traces=[];pk=[]
   for suffix in ('','order','renamed'):
    d=root/(tag+suffix);f=out/'packages'/(tag+suffix+'.ruaf');build(d,circuits.make(case,n,suffix),f);shutil.rmtree(d)
    call(old,'feedback-run',f,code=2);r=call(exe,'feedback-run',f,code=3).stdout;assert r==call(exe,'feedback-run',f,code=3).stdout
    traces.append(r);pk.append(h(f.read_bytes()))
   assert len(set(traces))==1 and len(set(pk))==3
   data=assess(case,tag,traces[0]);e=data['continuous_error']
   if prev is not None:assert all(x>=2.8*y or max(x,y)<=1e-10 for x,y in zip(prev,e)),(tag,prev,e)
   if n==128:assert max(e)<=.003
   cases[tag]=dict(**data,packages=pk);prev=e;(out/(tag+'.csv')).write_bytes(traces[0])
 for fault in ('near-forward','near-reverse','eight'):
  d=root/fault;f=out/'packages'/(fault+'.ruaf');build(d,circuits.make(fault=fault),f);r=call(exe,'feedback-run',f,code=3).stdout;(out/(fault+'.csv')).write_bytes(r);rows=parse(r);maxi=0.
  saturation=D('0.00002') if fault=='eight' else D('1e-18');vt=D('0.075') if fault=='eight' else D('0.05');nd=8 if fault=='eight' else 1
  with localcontext() as ctx:
   ctx.prec=60
   for row in rows:
    for side,drive in [('left','before'),('right','applied')]:
     for j in range(nd):
      name=side+'_D'+str(j+1)+'_';v=row[drive+'_S1_V'];assert abs(row[name+'V']-v)<=2e-12;refi=float(saturation*((D.from_float(v)/vt).exp()-1));err=abs(row[name+'A']-refi);maxi=max(maxi,err)
      assert err<=3e-12*max(abs(refi),float(saturation)),(fault,j,err,refi)
   guards[fault]=dict(start_ratio=rows[0]['left_D1_V']/float(vt),max_A_error=maxi,device_count=nd,rows=len(rows))
 assert abs(guards['near-forward']['start_ratio']-39.9)<1e-11 and abs(guards['near-reverse']['start_ratio']+199.5)<1e-11
 def reject(name,v,stage,diag=None):
  d=root/('no'+str(len(neg)));write(d,v);p=d/'p';f=d/'closed'
  if stage=='physical':r=call(exe,'pack-mixed',d/'db',d/'net',d/'map',p,code=2);assert not p.exists()
  else:
   call(exe,'pack-mixed',d/'db',d/'net',d/'map',p,code=0)
   if stage=='pack':r=call(exe,'feedback-pack',p,d/'graph',d/'link',f,code=2);assert not f.exists()
   else:call(exe,'feedback-pack',p,d/'graph',d/'link',f,code=0);r=call(exe,'feedback-run',f,code=2)
  msg=(r.stderr or r.stdout).decode().strip();assert diag is None or diag in msg,(name,msg);neg[name]=dict(stage=stage,diagnostic=msg)
 # Atomic rejection after an already verified prefix. D1 directly spans the
 # ideal source, so its current changes power but not the two storage equations.
 with localcontext() as ctx:
  ctx.prec=54;hstep=D(1)/1024;c=D('.1875');ind=D('.4375');r0,r1,r2=map(D,['3.125','2.375','4.25'])
  a,i,m1,m2=map(D,['-.225','.0875','-.1625','-.1625']);u=D('-.3125');v=D('.375');pred=[]
  for j in range(65):
   if j:
    aa=1+hstep*(1/r0+1/r2)/c;bb=hstep/c;cc=-hstep/ind;dd=1+hstep*r1/ind
    f=a+hstep*u/r0/c;g=i-hstep*v/ind;det=aa*dd-bb*cc;a,i=(dd*f-bb*g)/det,(aa*g-cc*f)/det
   if j%32==0:
    u=D('-.95')-D('.625')*a+D('1.125')*i-6*m2;v=D('-.21875')+D('.3125')*a-D('.875')*i;pred.append(float(u));m1,m2=a,m1
 assert all(-2<x<.4 for x in pred[:2]) and pred[2]>.4,pred
 prefix=out/'packages/atomic-prefix.ruaf';build(root/'prefix',circuits.delayed_domain_fault('0.03125'),prefix);rr=call(exe,'feedback-run',prefix,code=3).stdout;actual=parse(rr);assert len(actual)==33
 assert all(abs(r['command_S1_V']-pred[j])<1e-12 for j,r in enumerate([q for q in actual if q['tick']]))
 (out/'atomic-prefix.csv').write_bytes(rr);guards['late_domain']={'prefix_rows':33,'predicted_drive_V':pred,'upper_V':.4}
 reject('late-domain-on-third-tick',circuits.delayed_domain_fault('0.0625'),'run','P_SOLVE_CONVERGENCE')
 for fault,st,di in [('outside-forward','run','P_SOLVE_CONVERGENCE'),('outside-reverse','run','P_SOLVE_CONVERGENCE'),('iterations','run','budget 1'),('ic','run','P_SOLVE_'),('too-many','pack','C15_SCOPE'),('none','pack','C15_SCOPE'),('resource','pack','P_LIMIT'),('source-conflict','pack','C14_CONSTRAINT'),('clamp','pack','CLAMP'),('extra','pack','C15_SCOPE'),('bjt','pack','C15_SCOPE'),('switch','pack','C15_SCOPE')]:reject(fault,circuits.make(fault=fault),st,di)
 for case in circuits.P:
  p,db,m,g,l=circuits.make(case)
  key=next(x for x in m.splitlines() if x.startswith('D1:') and 'saturation-current' in x)
  for name,row in [('miss-rev',key+'9'),('bad-term',key.replace('D1:','X1:')),('wrong-quantity',key.replace('saturation-current','thermal-voltage'))]:reject(case+name,(p,db,m.replace(key,row),g,l),'physical')
  for a,z in [('bindings 9','bindings 8'),('plant shockley multiport','plant linear multiport'),('native-unified-dense-be-zoh-1','sparse-experiment'),('read-only','drive'),('coincident-read-all-then-commit-all','sequential'),('period tick@1','period tick@2'),(' -> cap',' -> coil')]:reject(case+a,(p,db,m,g,l.replace(a,z)),'pack')
 assert any(v['diode_current_jump_ticks']>0 for v in cases.values())
(out/'summary.json').write_text(json.dumps(dict(cases=cases,refusals=neg,limits=guards),indent=2)+'\n');M=list(cases.values())
print(json.dumps(dict(runs=len(M),permuted_and_renamed=len(M)*2,rows=sum(v['rows'] for v in M),samples=sum(v['ticks'] for v in M),pairs=sum(len(v['cols'])*v['ticks'] for v in M),worst={k:max(v['maxima'][k] for v in M) for k in M[0]['maxima']},finest_V=max(e for name,v in cases.items() if name.endswith('-128') for c,e in zip(v['cols'],v['continuous_error']) if c.endswith('_V')),finest_A=max(v['continuous_error'][-1] for name,v in cases.items() if name.endswith('-128')),limits=guards,refusals=len(neg))))
