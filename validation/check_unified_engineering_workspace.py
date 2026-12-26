"""End-to-end native locked engineering/session chain against preregistered analytic RC data."""
from pathlib import Path
import csv,hashlib,io,json,os,shutil,struct,subprocess,sys,tempfile
# With C32 the format and provenance stay fixed but equation numbers may differ
# at round-off scale. Keep the old exact-byte C22 gate available unchanged.
changed_solver=sys.argv[5:]==['--compensated-rk4'];assert len(sys.argv)==5 or changed_solver
exe,prior,oracle,out=map(lambda x:Path(x).resolve(),sys.argv[1:5]);out.mkdir();gold=json.loads(oracle.read_text());source=Path(__file__).resolve().parent/'fixtures/g3_unified_engineering';base=source.parent.parent.parent
digest=lambda b:hashlib.sha256(b).hexdigest()
def run(exe,d,*args,code=0,input=None):
 v=subprocess.run([exe,*args],cwd=d,input=input,capture_output=True,timeout=25)
 assert v.returncode==code,([str(x)[:50] for x in args],v.returncode,code,(v.stdout+v.stderr)[:230]);return v.stdout
def envelope(fields):return b'ruat-workbench 1\n'+b''.join(k.encode()+b' '+str(len(v)).encode()+b'\n'+v+b'\n' for k,v in fields)+b'end\n'
def channels(g):return {i['name']:i['value'] for i in g['final']}
def units(c):return [(i['name'],i['unit']) for i in c['final']]
summ={};negative={}
with tempfile.TemporaryDirectory() as t:
 t=Path(t);w=t/'construct';w.mkdir()
 for f in ['database.tsv','model.ruat','prepare.m','grid.csv','resume.m']:shutil.copyfile(source/f,w/f)
 run(exe,w,'calc','prepare.m','script-derived','grid.csv');snap=(w/'script-derived/workspace.ruws').read_bytes()+b'history\told_only=33;\n';(w/'frozen.ruws').write_bytes(snap)
 run(exe,w,'pack','database.tsv','model.ruat','bare-input','input=Supply@2','board=Filter@7')
 run(exe,w,'pack','database.tsv','model.ruat','embedded-input','input=Supply@2','board=Filter@7','--workspace','frozen.ruws')
 raw=(w/'bare-input').read_bytes();nested=(w/'embedded-input').read_bytes();g=(base/'projects/minimal.graph').read_bytes()
 # The clock is the model's documented binary64 i*step; values are a separately evaluated 70-digit continuous oracle.
 reference='time_s,Vc_V,I_A\n'+''.join(f'{i*1e-5!r},{r[1]},{r[2]}\n' for i,r in enumerate(gold['rows']))
 evidence='ruat-reference 1\nsource independent Decimal linear RC ODE\nrevision C22-RC-1\nconditions 5 V ideal DC step at t=0; constant R and C\ntolerance Vc 3e-8 0\ntolerance I 1e-10 0\n'
 (w/'reference').write_text(reference);(w/'tolerances').write_text(evidence)
 for mode,model,extra in [('embedded','embedded-input',[]),('attached','bare-input',['--workspace','frozen.ruws'])]:
  item=out/mode;item.mkdir();p=w/(mode+'.ruaw');run(exe,w,'workbench','pack',model,p,*extra,'--reference','reference','--evidence','tolerances');shutil.copyfile(p,item/'handed.ruaw')
 oldresume=run(prior,w,'resume','embedded-input');assert oldresume==run(exe,w,'resume','embedded-input')==run(exe,w,'resume','frozen.ruws')==run(prior,w,'resume','frozen.ruws')
 axes=['board.R:ohm=@Raxis','board.C:F=@Caxis']
 oldgrid=run(prior,w,'grid','embedded-input',*axes);grid_now=run(exe,w,'grid','embedded-input',*axes)
 if changed_solver:
  structure=[]
  for encoded in [oldgrid,grid_now]:
   obj=json.loads(encoded)
   for row,truth in zip(obj['cases'],gold['grid'],strict=True):
    for value,expect,bound in zip(row['final'],truth[2:],[gold['bound_V'],gold['bound_A']],strict=True):
     assert abs(value.pop('value')-float(expect))<float(bound)
   structure.append(obj)
  assert structure[0]==structure[1]
 else:assert oldgrid==grid_now
 shutil.rmtree(w)
 for mode in ['embedded','attached']:
  item=out/mode;d=t/mode;d.mkdir();p=d/'only-file.x';shutil.copyfile(item/'handed.ruaw',p);assert len(list(d.iterdir()))==1;h=digest(p.read_bytes())
  assert run(exe,d,'resume',p)==oldresume and 'old_only' not in json.loads(oldresume)['variables']
  (d/'explicit.m').write_bytes((source/'resume.m').read_bytes());(d/'axis.csv').write_text('625.5,975.25,1888.75\n')
  after=run(exe,d,'resume',p,'explicit.m','resumed');v=json.loads(after)['variables'];assert 'old_only' not in v and (v['taus']['rows'],v['taus']['cols'])==(3,2)
  assert all(abs(float(y)-x)<1e-17 for x,y in zip(v['taus']['data'],gold['script_outer_product'],strict=True));assert v['result']['data']==[v['taus']['data'][3]]
  assert run(exe,d,'resume','resumed/workspace.ruws')==after
  q=run(exe,d,'grid',p,*axes);assert q==grid_now;analysis=json.loads(q);assert analysis['status']=='unchecked' and len(analysis['cases'])==6 and analysis['axes']==[{'slot':'board.R','unit':'ohm'},{'slot':'board.C','unit':'F'}]
  mv=ma=0.
  for c,src in zip(analysis['cases'],gold['grid'],strict=True):
   r,cap,vv,aa=map(float,src);assert abs(c['inputs'][0]-r)<1e-12 and abs(c['inputs'][1]-cap)<1e-20 and units(c)==[('Vc','V'),('I','A')];y=channels(c);mv=max(mv,abs(y['Vc']-vv));ma=max(ma,abs(y['I']-aa))
  assert mv<float(gold['bound_V']) and ma<float(gold['bound_A'])
  sweep=json.loads(run(exe,d,'sweep',p,'board.R','ohm','axis.csv'));assert sweep['status']=='unchecked' and [r['value'] for r in sweep['cases']]==[625.5,975.25,1888.75]
  ins=json.loads(run(exe,d,'workbench','session-bindings','0',input=p.read_bytes()));assert ins['origin']=='locked'; rec=next(c for c in ins['items'] if c['input']=='board.R');assert (rec['source'],rec['record'],rec['review'],rec['reviewer'],rec['evidence'],rec['identity_verified'])==('Synthetic RC identity lab','Filter@7','reviewed','Example Reviewer','analytic derivation Rev7',False)
  run(exe,d,'workbench','save-as',p,'reopened.ruaw');assert (d/'reopened.ruaw').read_bytes()==p.read_bytes()
  r=json.loads(run(exe,d,'workbench','run','reopened.ruaw','model-run'));assert r['point_checks']=='pass' and r['reference']['status']=='pass' and r['reference']['evidence']['audit']=='not_verified'
  wave=(d/'model-run/waveforms.csv').read_bytes();rows=list(csv.DictReader(io.StringIO(wave.decode())));assert len(rows)==501
  xy=json.loads(run(exe,d,'scatter',d/'model-run/waveforms.csv','comma','header','1','2','s','V'));assert len(xy['points'])==501
  xv=xi=0.
  for s,obs,(_,tx,vx) in zip(gold['rows'],rows,xy['points'],strict=True):
   tt,vv,ii=map(float,s);tv=float(obs['time_s']);vc=float(obs['Vc_V']);current=float(obs['I_A']);assert abs(tt-tv)<float(gold['clock_bound_s']) and tx==struct.pack('>d',tv).hex() and vx==struct.pack('>d',vc).hex();xv=max(xv,abs(vv-vc));xi=max(xi,abs(ii-current))
  assert xv<float(gold['bound_V']) and xi<float(gold['bound_A'])
  assert h==digest(p.read_bytes()) and q==run(exe,d,'grid','reopened.ruaw',*axes)
  (item/'sweep.json').write_text(json.dumps(sweep)+'\n');(item/'grid.json').write_bytes(q);(item/'run.json').write_text(json.dumps(r)+'\n');(item/'workspace.json').write_bytes(after);(item/'waveforms.csv').write_bytes(wave);(item/'xy.json').write_text(json.dumps(xy)+'\n');(item/'locked-bindings.json').write_text(json.dumps(ins)+'\n')
  summ[mode]={'original_archive_sha':h,'model_values':len(rows)*2,'truth_error_V':xv,'truth_error_A':xi,'grid_values':12,'grid_error_V':mv,'grid_error_A':ma,'graph_xy_points':501,'old_history_ran':False,'grid_status':analysis['status']}
  if mode=='attached':
   def refuses(n,args,txt):
    rr=json.loads(run(exe,d,*args,code=2));assert txt in rr['message'],(n,rr,txt);assert not (d/'forbidden').exists();negative[n]=rr['message']
   (d/'bad.m').write_text('first=11; second=absentvar;');refuses('failed-explicit-script-no-output',['resume',p,'bad.m','forbidden'],'unknown variable')
   refuses('missing-vector',['grid',p,'board.R:ohm=@missing'],'unknown variable')
   refuses('unit',['grid',p,'board.R:V=@Raxis'],'unit mismatch')
   refuses('duplicate',['grid',p,axes[0],axes[0]],'duplicate axis')
   (d/'double').write_bytes(envelope([('model',nested),('workspace',snap)]));refuses('duplicate-workspaces',['resume','double','explicit.m','forbidden'],'already embedded')
   (d/'empty').write_bytes(envelope([('model',raw)]));refuses('absent-workspace',['resume','empty','explicit.m','forbidden'],'no saved workspace')
   (d/'graph').write_bytes(envelope([('model',g),('workspace',snap)]));assert run(exe,d,'resume','graph')==oldresume;refuses('graph-has-no-DB-lock',['grid','graph',axes[0]],'version-locked equation')
   (d/'oldmodel').write_bytes(envelope([('model',(source/'model.ruat').read_bytes()),('workspace',snap)]));refuses('missing-old-catalog',['resume','oldmodel','explicit.m','forbidden'],'requires a pinned catalog')
   (d/'bad-ref').write_bytes(envelope([('model',raw),('workspace',snap),('reference',reference.encode())]));refuses('invalid-reference-envelope',['resume','bad-ref','explicit.m','forbidden'],'provided together')
   (d/'stale-id').write_bytes(envelope([('model',raw.replace(b'board=Filter@7',b'board=Filter@9')),('workspace',snap)]));refuses('wrong-record-revision',['grid','stale-id',axes[0]],'missing record Filter@9')
   (d/'bad-hierarchy').write_bytes(envelope([('model',g),('workspace',snap),('canvas',b'ruat-graph-document 2\ninvalid\n')]));refuses('invalid-typed-canvas',['resume','bad-hierarchy','explicit.m','forbidden'],'P_CANVAS_HIERARCHY')
   altered=reference.replace('0.0,0,0.005','0.0,0.1,0.005',1);assert altered!=reference
   (d/'numeric-fail').write_bytes(envelope([('model',raw),('workspace',snap),('reference',altered.encode()),('evidence',evidence.encode())]))
   qr=json.loads(run(exe,d,'workbench','run','numeric-fail',code=1));assert qr['reference']['status']=='fail'
   assert run(exe,d,'grid','numeric-fail',*axes)==grid_now
   summ[mode]['failure_at_original_operating_point_does_not_claim_grid_verdict']=True
   (d/'held').mkdir();(d/'held/marker').write_bytes(b'unchanged');refuses('existing-output',['resume',p,'explicit.m','held'],'new output directory');assert list((d/'held').iterdir())==[d/'held/marker'] and (d/'held/marker').read_bytes()==b'unchanged'
   assert digest(p.read_bytes())==h
(out/'summary.json').write_text(json.dumps({'cases':summ,'rejections':negative},indent=2)+'\n');print(json.dumps(summ))
