"""Run new sampled graph manifests and real predecessor packages. Args: BIN PRE_C12_BIN FRESH_DIRECTORY."""
from pathlib import Path
import csv, hashlib,io,json,math,shutil,subprocess,sys,tempfile
F=Path(__file__).resolve().parent/'fixtures/g3_graph_ports';sys.path.insert(0,str(F))
digest=lambda s:hashlib.sha256(s).hexdigest()
assert digest((F/'frozen.sha256').read_bytes())=='0b974c775175c89cff57cc92474de0a989661a53d73c86650eca6252b3525dee'
for line in (F/'frozen.sha256').read_text().splitlines():
 h,n=line.split();assert digest((F/n).read_bytes())==h
assert digest((F/'frozen-memory.sha256').read_bytes())=='0be669fc533661b075e5d8d035e546077b9006d95b20e1c8b5f5fe536c78db3e'
for line in (F/'frozen-memory.sha256').read_text().splitlines():
 h,n=line.split();assert digest((F/n).read_bytes())==h
import oracle,decks,memory_reference
new,prev,out=map(lambda s:Path(s).resolve(),sys.argv[1:]);out.mkdir();cases={};failures={};legacy={}
def call(exe,op,*args,ret):
 r=subprocess.run([exe,'workbench','physical-project-'+op,*args],capture_output=True,timeout=90)
 assert r.returncode==ret,(op,r.returncode,r.stderr[:250])
 if ret==2:assert not r.stdout and r.stderr
 return r
def put(path,vals):
 path.mkdir()
 for n,x in zip(['plant','db','map','graph','link'],vals,strict=True):(path/n).write_text(x)
 f=path/'base.ruap';call(new,'pack-mixed',path/'db',path/'plant',path/'map',f,ret=0);return f
def replaced(s,a,b):
 assert a in s,a
 return s.replace(a,b)
def assess(raw,refs,name):
 v=list(csv.reader(io.StringIO(raw.decode())));hdr=v.pop(0); assert (hdr[2],hdr[3])==('capacitor_V' if oracle.P[name][0]=='RC' else 'inductor_A','command_V')
 observed=['mem_accum_V','mem_delayed_V'] if name=='dual-memory' else ['mem_delayed_A' if name=='rl-fir' else 'mem_delayed_V']
 assert hdr[-len(observed):]==observed
 ds=du=es=eu=jump=me=mc=0.;ticks=clips=0;last=None
 for row,(exact,be),mb,mx in zip(v,refs,memory_reference.references(refs,oracle.P[name],1),memory_reference.references(refs,oracle.P[name],0),strict=True):
  x=list(map(float,row));assert len(row)==len(hdr) and all(map(math.isfinite,x))
  mem=x[-len(observed):];me=max(me,max(abs(n-float(t)) for n,t in zip(mem,mb,strict=True)));mc=max(mc,max(abs(n-float(t)) for n,t in zip(mem,mx,strict=True)))
  if last is not None and not x[1]:assert mem==last[-len(observed):]
  assert x[:2]==list(map(float,be[:2]));ticks+=int(x[1]);clips+=int(be[5] is True)
  ds=max(ds,abs(x[2]-float(be[2])));es=max(es,abs(x[2]-float(exact[2])))
  du=max(du,abs(x[3]-float(be[3])),abs(x[4]-float(be[3])),abs(x[7]-float(be[4])));eu=max(eu,abs(x[3]-float(exact[3])));jump=max(jump,abs(x[2]-x[6]))
  if last:
   assert abs(x[7]-last[4])<=2e-10
   if not x[1]:assert x[3]==last[3]
  last=x
 assert ticks==9 and ds<=2e-11 and du<=2e-10 and jump<=2e-11 and me<=2e-10
 if oracle.P[name][1]=='rec':assert 0<clips<ticks
 return dict(rows=len(refs),ticks=ticks,memory_BE_error=me,memory_continuous_error=mc,clipped_ticks_BE=clips,state_BE_error=ds,drive_BE_error_V=du,exact_state_error=es,exact_command_error_V=eu,state_jump=jump,csv_sha=digest(raw))
with tempfile.TemporaryDirectory() as temp:
 root=Path(temp)
 for name in oracle.P:
  prev_err=None
  for n in (8,32,128):
   code=f'{name}-{n}';outputs=[];shas=[]
   for j in (0,1):
    base=root/(code+'-'+str(j));p=put(base,decks.fixture(name,n,renamed=bool(j)));f=base/'graph.ruaf';call(new,'feedback-pack',p,base/'graph',base/'link',f,ret=0)
    moved=root/(code+str(j)+' 独立.ruaf');shutil.move(f,moved);shutil.rmtree(base)
    call(prev,'feedback-run',moved,ret=2);data=call(new,'feedback-run',moved,ret=3).stdout
    assert data==call(new,'feedback-run',moved,ret=3).stdout
    outputs.append(data);shas.append(digest(moved.read_bytes()))
   assert outputs[0]==outputs[1] and shas[0]!=shas[1]
   (out/(code+'.csv')).write_bytes(outputs[0]);m=assess(outputs[0],oracle.reference(name,n),name);e=m['exact_state_error']
   if prev_err is not None:assert prev_err>=3*e or max(e,prev_err)<=1e-11,(code,prev_err,e)
   if n==128:assert e<=(2e-3 if oracle.P[name][0]=='RC' else 1e-3)
   prev_err=e;cases[code]=dict(**m,manifest_sha=shas)
 # Enroll the five preexisting synthetic graph/plant assets under structural v6. PI had optional extra display ports; compare all original physical columns.
 for folder,st,dr in [('g3_sampled_feedback','RC','p'),('g3_sampled_rl','RL','p'),('g3_sampled_rlc','RLC','p'),('g3_sampled_pi','RC','drive'),('g3_sampled_rl_pi','RL','drive')]:
  f=F.parent/folder;vals=[(f/n).read_text() for n in ['plant.physics','plant.tsv','plant.lock','controller.graph','feedback.lock']]
  path=root/folder;p=put(path,vals);old=path/'legacy.ruaf';fresh=path/'composition.ruaf';call(new,'feedback-pack',p,path/'graph',path/'link',old,ret=0)
  lock=vals[4].splitlines();sp=next(x.removeprefix('sense storage-to-graph ') for x in lock if x.startswith('sense '));dp=next(x.removeprefix('drive graph-to-source ') for x in lock if x.startswith('drive '))
  link=decks.bindings('legacy cross-enrollment',st,sp,'sense',dp,dr,vals[3]);(path/'port-lock').write_text(link)
  call(new,'feedback-pack',p,path/'graph',path/'port-lock',fresh,ret=0)
  a=call(prev,'feedback-run',old,ret=3).stdout;b=call(new,'feedback-run',fresh,ret=3).stdout
  if folder in ('g3_sampled_pi','g3_sampled_rl_pi'):a=b''.join(x.rsplit(b',',3)[0]+b'\n' for x in a.splitlines())
  assert a==b,folder;legacy[folder]=digest(b)
 vals=decks.fixture();path=root/'bad';p=put(path,vals);g,b=vals[-2:]
 def no(name,graph=g,link=b):
  (path/'mod.graph').write_text(graph);(path/'mod.lock').write_text(link);dst=path/('bad'+str(len(failures))+'.ruaf')
  r=call(new,'feedback-pack',p,path/'mod.graph',path/'mod.lock',dst,ret=2);assert not dst.exists()
  failures[name]=r.stderr.decode().strip()
 for a,z in [('bindings 6','bindings 5'),('sampled-graph-ports','sampled-fixed-graph-ports'),('clock coincident','clock asynchronous'),('dense-be-zoh-1','sparse-certified-experimental'),
   ('read-only','override'),('plant RC','plant RLC'),('capacitor-voltage','inductor-current'),('Cmain X G','Cmain G X'),('Vsrc U G','Vsrc G U'),
   ('-> pickup','-> missing'),('-> pickup','-> err'),('-> pickup','-> target'),('drive mixer','drive unknown'),('drive mixer','drive scopeOut'),('drive mixer','drive err'),
   ('period clock@1','period clock@2'),('period clock@1','period param0@1'),('parameter lag.initial','parameter lag.value'),('lag.initial param2','tap.gain param2'),
   ('param0@1','param0@3'),('fast.gain param1','fast.gain param0'),('0.03125\ts','0.03\ts'),('0.03125\ts','0.03125\tV'),('0.4125\tV','0.4125\tA'),('1.375\t1','1.375\tHz'),
   ('role=lag.initial; ','role=lag.value; '),('role=clock.period; ','role=clock; '),('role=fast.gain; Fixed','role=fast.gain;Fixed'),('Synthetic rc-fir\trole=target.value','\trole=target.value'),
   ('\t0.15\tV','\t0.175\tV'),('parameter fast.gain param1@1\n',''),('role=tap.gain','role=fast.gain')]:
  no(a+'→'+z,link=replaced(b,a,z))
 for a,z in [('constant V 0\n','constant V 1\n'),('block pickup constant V','block pickup constant A'),('scopeOut scope','scopeOut log'),
   ('delay V 0.03125','delay V 0.0625'),('delay V 0.03125 0.15','delay V 0.03125 -0.15'),('gain V 1.375','gain V 1.4'),
   ('gain V -0.40625','gain V 0.40625'),('err sum V +-','err sum V +'),('wire err lag','wire missing lag'),('wire fast mixer.0','wire fast mixer.1'),
   ('wire lag tap','wire mixer tap'),('wire pickup err.1','wire target err.1'),('block lag delay','block lag hold'),('solver discrete','solver rk4'),
   ('time 0.03125 0.25','time 0.03125 0.5'),('wire mixer scopeOut','block dead constant V 2\nwire mixer scopeOut')]:
  no(a+'→'+z,graph=replaced(g,a,z))
 for a,z in [('observe delayed lag','observe delayed fast'),('observe delayed lag','observe delayed pickup'),('observe delayed lag','observe delayed missing'),
             ('observe delayed lag','observe delayed lag\nobserve again lag'),('observe delayed lag','observe delayed lag\nobserve delayed lag'),('observe delayed lag','observe unsafe,alias lag')]:
  no(a+'→'+z,link=replaced(b,a,z))
 # Even equal-valued, identically dimensioned gain records cannot be exchanged across source roles.
 equal=g.replace('gain V -0.40625','gain V 1.375');eb=decks.bindings('distinct roles','RC','Cmain X G','pickup','Vsrc U G','mixer',equal)
 eb=eb.replace('fast.gain param1@1','fast.gain param3@1').replace('tap.gain param3@1','tap.gain param1@1')
 no('equal nominal same dimension but mismatched applicability role',graph=equal,link=eb)
 # A legal graph with an inactive observer branch, fully re-locked, must still be refused.
 orphan=g.replace('wire mixer scopeOut','block orphan constant V 2\nblock extra scope V\nwire orphan extra\nwire mixer scopeOut')
 no('fully locked disconnected false subcone',graph=orphan,link=decks.bindings('orphan','RC','Cmain X G','pickup','Vsrc U G','mixer',orphan))
 # Intentional zero transfer is permitted; structurally live does not promise response.
 zero=g.replace('gain V 1.375','gain V 0').replace('gain V -0.40625','gain V 0');zb=decks.bindings('intentional zero','RC','Cmain X G','pickup','Vsrc U G','mixer',zero)
 (path/'zero.graph').write_text(zero);(path/'zero.lock').write_text(zb);zf=path/'zero.ruaf';call(new,'feedback-pack',p,path/'zero.graph',path/'zero.lock',zf,ret=0)
 zerows=call(new,'feedback-run',zf,ret=3).stdout;assert all(float(l.split(b',')[3])==0 for l in zerows.splitlines()[1:])
(out/'summary.json').write_text(json.dumps(dict(cases=cases,refusals=failures,legacy_same_native_csv=legacy,structural_zero_transfer_accepted=digest(zerows)),indent=2)+'\n')
print(json.dumps(dict(distinct_cases=len(cases),renamed_permuted_twins=len(cases),rows=sum(v['rows'] for v in cases.values()),ticks=sum(v['ticks'] for v in cases.values()),max_state_BE=max(v['state_BE_error'] for v in cases.values()),max_command_BE_V=max(v['drive_BE_error_V'] for v in cases.values()),max_memory_BE=max(v['memory_BE_error'] for v in cases.values()),max_jump=max(v['state_jump'] for v in cases.values()),finest_state_V=max(v['exact_state_error'] for k,v in cases.items() if k.endswith('-128') and not k.startswith('rl')),finest_state_A=max(v['exact_state_error'] for k,v in cases.items() if k.endswith('-128') and k.startswith('rl')),refusals=len(failures),old_graphs_enrolled_as_compositions=len(legacy))))
