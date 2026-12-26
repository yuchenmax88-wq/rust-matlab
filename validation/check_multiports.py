"""Replay v8 MIMO on real CLI; arguments: current CLI, v7 CLI, new output directory."""
from pathlib import Path
import csv,hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_multiport';sys.path.insert(0,str(F))
sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha((F/'frozen.sha256').read_bytes())=='527763cc7db04d93a8f36848c3ef77428cdb072cac3ca685f8235a79a5b475e6'
for line in (F/'frozen.sha256').read_text().splitlines():
 h,name=line.split();assert sha((F/name).read_bytes())==h
import circuits,oracle
exe,old,out=map(lambda p:Path(p).resolve(),sys.argv[1:]);out.mkdir();(out/'packages').mkdir()
def call(bin,op,*args,code=0):
 r=subprocess.run([bin,'workbench','physical-project-'+op,*args],capture_output=True,timeout=75);assert r.returncode==code,(op,r.returncode,r.stderr[:450])
 if code==2:assert r.stderr and not r.stdout
 return r
def assets(d,v):
 d.mkdir();names=['net','db','map','graph','link'];fs=[d/m for m in names]
 for f,s in zip(fs,v,strict=True):f.write_text(s)
 p=d/'plant';call(exe,'pack-mixed',fs[1],fs[0],fs[2],p);return p,*fs[-2:]
def assess(case,ref,raw):
 k=oracle.P[case][0];ids=(['C1','L1'] if k==2 else ['C1','C2','L1']);si=lambda lab:'V' if lab[0]=='C' else 'A';S=list(map(float,oracle.parameters(case)[4]))
 mx=dict(discrete=0.,drive=0.,measured=0.,mem=0.,jump=0.,power=0.,balance=0.,energy=0.,work_defect=0.);ex=[0.]*k;last=None;boundary=0;both=0
 for row,(exact,b) in zip(csv.DictReader(io.StringIO(raw.decode())),ref,strict=True):
  q={z:float(x) for z,x in row.items()};t=q['time_s'];tick=q['tick'];assert (t,tick)==(float(b[0]),b[1]) and all(map(math.isfinite,q.values()));boundary+=int(tick)
  state=[q['state_'+v+'_'+si(v)] for v in ids];before=[q['before_'+v+'_'+si(v)] for v in ids]
  srow=[q['input_'+v+'_'+si(v)] for v in ids];cmd=[q['command_S'+str(j+1)+'_V'] for j in range(k)];a=[q['applied_S'+str(j+1)+'_V'] for j in range(k)];p=[q['before_S'+str(j+1)+'_V'] for j in range(k)]
  def diff(key,x,y):
   mx[key]=max(mx[key],max(abs(i-float(j)) for i,j in zip(x,y,strict=True)))
  diff('discrete',state,b[2]);diff('discrete',before,b[2]);diff('jump',state,before)
  if tick:held_sample=list(b[2]);both+=int(all(abs(v-w)>1e-8 for v,w in zip(cmd,p)))
  diff('measured',srow,held_sample);diff('drive',cmd,b[3]);diff('drive',a,b[3]);diff('drive',p,b[4]);diff('mem',[q['mem_previous_V']],[b[5]])
  for j,v in enumerate(state):ex[j]=max(ex[j],abs(v-float(exact[2][j])))
  e=q['capacitor_J']+q['inductor_J'];diff('energy',[e],[b[6]])
  for h,typ in enumerate(('left','right')):
   w=[q[typ+'_'+s+'_W'] for s in ('source','resistor','capacitor','inductor')];diff('power',w[:2],b[7+h]);diff('balance',[w[0]],[sum(w[1:])])
  if last:
   ot,os,oe,ou,oy=last;diff('work_defect',[(t-ot)*(q['left_source_W']-q['left_resistor_W'])],[e-oe+sum(c*(a-b)**2/2 for c,a,b in zip(S,state,os))]);diff('drive',p,ou)
   if not tick:assert srow==oy and cmd==ou
  last=t,state,e,cmd,srow
 assert boundary==9 and both>=6,(case,both)
 assert all(mx[k]<=2e-10 for k in ('discrete','drive','measured','mem','power','balance')) and mx['energy']<=3e-12 and mx['work_defect']<=3e-12 and mx['jump']<=2e-11,(case,mx)
 return dict(mx=mx,exact=ex,state_ids=ids,rows=len(ref),ticks=boundary,joint_changes=both,csv_sha=sha(raw))
cases={};refused={}
with tempfile.TemporaryDirectory() as temp:
 root=Path(temp)
 for case in oracle.P:
  prev=None
  for n in (8,32,128):
   name=f'{case}-{n}';rr=oracle.reference(case,n);digests=[];traces=[]
   for suffix in ('','order','renamed'):
    d=root/(name+suffix);ps=assets(d,circuits.fixture(case,n,suffix));p=out/'packages'/(name+suffix+'.ruaf');call(exe,'feedback-pack',*ps,p);shutil.rmtree(d)
    call(old,'feedback-run',p,code=2);r=call(exe,'feedback-run',p,code=3).stdout;assert r==call(exe,'feedback-run',p,code=3).stdout
    traces.append(r);digests.append(sha(p.read_bytes()))
   assert len(set(digests))==3 and len(set(traces))==1,name
   m=assess(case,rr,traces[0]);e=m['exact']
   if prev:assert all(x>=3*y or max(x,y)<=1e-11 for x,y in zip(prev,e)),(name,prev,e)
   if n==128:assert max(e)<=2e-3
   m['package_sha']=digests;cases[name]=m;prev=e;(out/(name+'.csv')).write_bytes(traces[0])
 def reject(name,vals,stage='pack',expected=None):
  d=root/('f'+str(len(refused)));p=assets(d,vals);obj=d/'bad.ruaf'
  if stage=='run':call(exe,'feedback-pack',*p,obj);r=call(exe,'feedback-run',obj,code=2)
  else:r=call(exe,'feedback-pack',*p,obj,code=2);assert not obj.exists()
  text=r.stderr.decode().strip();assert expected is None or expected in text,(name,text);refused[name]=dict(stage=stage,diagnostic=text)
 for fault,stage,code in [('source-conflict','pack','C14_CONSTRAINT'),('clamp','pack','C13_CLAMP'),('ic','run','P_SOLVE_RANK'),('extra','pack','SCOPE'),('resource','pack','P_LIMIT')]:
  reject(fault,circuits.fixture('independent',128,fault=fault),stage,code)
 for case in oracle.P:
  vals=circuits.fixture(case);g,b=vals[-2:];se=[x for x in b.splitlines() if x.startswith('sense ')];dr=[x for x in b.splitlines() if x.startswith('drive ')];sense0=se[0].split();src0=dr[0].split()
  changes=[(se[0],se[0]+'\n'+se[0]),(dr[0],dr[0]+'\n'+dr[0]),(se[0],' '.join(sense0[:3]+[sense0[4],sense0[3]]+sense0[5:])),(dr[0],' '.join(src0[:4]+[src0[5],src0[4]])),(se[0],se[0].replace(' -> cap',' -> coil')),(dr[0],dr[0].replace('alpha','view0')),(dr[0],dr[0].replace('alpha','beta')),(se[-1],se[-1].replace('inductor-current','capacitor-voltage')),(se[0],(se[0]+'\n')*5+se[0]),(dr[0],(dr[0]+'\n')*5+dr[0]),('read-only','drive'),('coincident-read-all-then-commit-all','per-source-sequential'),('native-unified-dense-be-zoh-1','experimental'),('bindings 8','bindings 7'),('role=tick','role=wrong') if 'role=tick' in b else ('role=clock.period;','role=wrong;'),('period tick@1','period tick@0'),('observe previous lag','observe previous alpha')]
  if len(se)==2:changes.extend([(se[0]+'\n',''),(dr[0]+'\n','')])
  for j,(a,z) in enumerate(changes):
   assert a!=z and a in b,(case,j);reject(f'{case}-{j}',(*vals[:-1],b.replace(a,z)))
  # Remove both real input dependencies from one drive, retaining another one with both.
  # All original gains remain live through this output but are now driven by constants.
  bad=g.replace('wire cap gain3','wire ref0 gain3').replace('wire coil gain4','wire filler gain4').replace('solver discrete','solver discrete\nblock filler constant A 0.5')
  nb=b.replace('[controller-database]','parameter filler.value filler@1\n[controller-database]')+'filler\t1\t0.5\tA\tdemo\tSynthetic\trole=filler.value; Fixed test value\n'
  reject(case+'-independent-drive',(*vals[:-2],bad,nb),expected='C12_DEPENDENCY')
(out/'summary.json').write_text(json.dumps(dict(cases=cases,refusals=refused),indent=2)+'\n')
ms=list(cases.values());print(json.dumps(dict(cases=len(ms),reordered=len(ms),renamed=len(ms),rows=sum(v['rows'] for v in ms),ticks=sum(v['ticks'] for v in ms),storage_pairs=sum(len(v['state_ids'])*v['ticks'] for v in ms),all_sources_changed_together=sum(v['joint_changes'] for v in ms),worst={key:max(v['mx'][key] for v in ms) for key in ms[0]['mx']},finest_V=max(x for n,v in cases.items() if n.endswith('-128') for id,x in zip(v['state_ids'],v['exact']) if id.startswith('C')),finest_A=max(v['exact'][-1] for n,v in cases.items() if n.endswith('-128')),refusals=len(refused))))
