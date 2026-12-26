"""Actual native capture -> move -> replay -> ordinary workspace, report and XY points.
Usage: python3 -B validation/check_feedback_workspace.py RUAT DIODE_ORACLE.csv SWITCH_ORACLE.csv NEW_OUT
References are fixed existing g3_diode_bank and g3_multirate outputs, not feedback CSV.
"""
import binascii,csv,hashlib,io,json,shutil,struct,subprocess,sys,tempfile
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
F=Path(__file__).resolve().parent/'fixtures/g3_result_workspace'
exe,r1,r2,out=map(lambda v:Path(v).resolve(),sys.argv[1:]);out.mkdir()
sha=lambda b:hashlib.sha256(b).hexdigest()
assert [sha(x.read_bytes()) for x in (r1,r2)]==['ab5a350e32df7549571b4e451111f88535cdbafea1d6fce8f1598fd5b4855b3e','36fc9a6bceec15d2a9fe4de7a7a5be44a7132529218a34163b93e006e51f20e8']
def call(args,code):
 r=subprocess.run([exe,*args],capture_output=True,timeout=60)
 assert r.returncode==code,(args[0:2],r.returncode,code,r.stderr[:400],r.stdout[:260]);return r
def phys(op,args,code):return call(['workbench','physical-project-'+op,*args],code)
def fb(op,args,code):return phys('feedback-'+op,args,code)
def records(raw):return [{k:float(v) for k,v in r.items()} for r in csv.DictReader(io.StringIO(raw.decode()))]
def fields(raw):
 h,raw=raw.split(b'\n',1);src=[]
 while raw!=b'end\n':
  hdr,raw=raw.split(b'\n',1);kind,n,crc=hdr.split();n=int(n);v=raw[:n];assert f'{binascii.crc32(v):08x}'.encode()==crc and raw[n]==10;raw=raw[n+1:];src.append((kind,v))
 return h,dict(src)
def frame(h,f):
 return h+b'\n'+b''.join(k+b' '+str(len(v)).encode()+b' '+f'{binascii.crc32(v):08x}'.encode()+b'\n'+v+b'\n' for k,v in f.items())+b'end\n'
def load_module(name):
 sp=spec_from_file_location(name,F.parent/name/'circuits.py');m=module_from_spec(sp);sp.loader.exec_module(m);return m
def pack(d,v):
 d.mkdir()
 for k,s in zip(('net','db','map','g','b'),v,strict=True):(d/k).write_text(s)
 phys('pack-mixed',[d/'db',d/'net',d/'map',d/'locked'],0);fb('pack',[d/'locked',d/'g',d/'b',d/'raw'],0)
 return d/'raw'
models={};negative={};positive={}
def nope(label,op,args,dest,diag):
 before=set(dest.parent.iterdir());r=fb(op,args,2);assert r.stderr and not r.stdout and diag.encode() in r.stderr,(label,r.stderr)
 assert set(dest.parent.iterdir())==before and not dest.exists();negative[label]=r.stderr.decode().strip()
with tempfile.TemporaryDirectory() as tmp:
 d=Path(tmp)
 for name,oracle in [('diode',r1),('switched',r2)]:
  moved=out/name;moved.mkdir();f=d/(name+'.ruaf');v=d/(name+'.view');z=d/(name+'.result')
  shutil.copyfile(F/(name+'.ruaf'),f);shutil.copyfile(F/(name+'.view'),v)
  legacy=fb('run',[f],3).stdout
  old=records(legacy)
  expected={'diode':'e2b8b11cb8c5ea0497d674d5fd02f4c6fa3a0e56a5c9142ee5478e3dcc79ae53','switched':'d18483124870fc5193864ae8b38b42fabd5c4738dc9fec25f40c24ac648fadee'}[name];assert sha(legacy)==expected
  assert fb('capture',[f,v,z],3).stdout==b''
  duplicate=d/'deterministic';fb('capture',[f,v,duplicate],3);assert duplicate.read_bytes()==z.read_bytes();duplicate.unlink()
  # Move only the result, discard dependencies from this session.
  f.unlink();v.unlink();result=moved/'result.ruaf';z.rename(result)
  rr=fb('report',[result],3);report=json.loads(rr.stdout);(moved/'report.json').write_bytes(rr.stdout)
  assert report['status']==report['point_checks']==report['reference']['status']=='unchecked'
  engine=report['engine'];meta=engine['channels'];assert engine['time_unit']=='s' and engine['solver']=='native-unified-dense-be-zoh-1'
  assert engine['source_crc32']==f'{binascii.crc32((F/(name+".ruaf")).read_bytes()):08x}' and engine['selection_crc32']==f'{binascii.crc32((F/(name+".view")).read_bytes()):08x}'
  base=['cap','coil','applied','prior','input','command','supply','capEnergy','coilEnergy'];order=base+(['swAmp'] if name=='switched' else ['junction'])
  assert [q['name'] for q in meta]==order and [q['unit'] for q in meta]==['V','A','V','V','A','V','W','J','J',('A' if name=='switched' else 'W')]
  assert (meta[0]['from'],meta[0]['to'])==('A','G') and (meta[1]['from'],meta[1]['to'])==('B','W') and meta[2]['side']=='after' and meta[3]['side']=='before'
  db=engine['physics_lock']['database']['records'];assert all(z['source'] and z['review']=='demo' and z['conditions'] and '@' in z['record'] for z in db)
  assert 'field7@1' in engine['physics_lock']['manifest'] and 'controller-database' in engine['bindings'] and 'ruat-graph' in engine['graph']
  w=moved/'data.ruws';wave=moved/'waves.csv';fb('workspace',[result,w],3);fb('waves',[result,wave],3)
  (moved/'energy.m').write_text('stored = capEnergy + coilEnergy;\n');native=json.loads(call(['resume',w,moved/'energy.m'],0).stdout)['variables']
  ref=records(oracle.read_bytes());actual=records(wave.read_bytes());saved=native['stored']['data'];preview=report['preview'];pc=preview['channels']
  assert len(actual)==len(ref)==len(old)==len(saved)==engine['knots']==preview['samples']
  assert set(native)==set(order)|{'time_s','stored'} and len(pc)==10
  vals=list(actual[0]);assert vals==['time_s']+[v['name']+'_'+v['unit'] for v in meta]
  raw_cols=['state_C1_V','state_L1_A','applied_S1_V','before_S1_V','input_L1_A','command_S2_V','right_source_W','capacitor_J','inductor_J',('left_W1_A' if name=='switched' else 'right_D1_W')]
  maxi={q:0. for q in vals};e=0.;held=0.;jumps=0;knots=[]
  for j,(r,a,b) in enumerate(zip(actual,old,ref,strict=True)):
   assert r['time_s']==a['time_s']==b['t']==native['time_s']['data'][j]
   if a['tick']:held=b.get('x_L1_A',0)
   if name=='diode':x,i=b['x_C1_V'],b['x_L1_A'];checks=[x,i,b['u_0'],b['prior_0'],held,b['u_1'],b['right_source_W'],.1875*x*x/2,.4375*i*i/2,b['right_D1_W']]
   else:x,i=b['state_C1_V'],b['state_L1_A'];checks=[x,i,b['command_S1_V'],b['before_S1_V'],b['input_L1_A'],b['command_S2_V'],b['right_source_W'],.1875*x*x/2,.4375*i*i/2,b['left_W1_A']]
   for key,col,alias,y in zip(vals[1:],raw_cols,order,checks,strict=True):
    assert r[key]==a[col]==native[alias]['data'][j];maxi[key]=max(maxi[key],abs(r[key]-y))
   if abs(r['prior_V']-r['applied_V'])>1e-12:jumps+=1
   if not (r['time_s']*1024).is_integer():knots.append(r['time_s'])
   e=max(e,abs(saved[j]-b['energy']))
  assert max(maxi.values())<2e-9 and e<2e-10 and jumps>0 and len(knots)==(3 if name=='switched' else 0)
  # Existing general native engineering computation preview subsamples actual knots.
  ix=[k*(len(actual)-1)//240 for k in range(241)];assert preview['time_s']==[actual[k]['time_s'] for k in ix]
  for tr in pc:assert tr['values']==[actual[k][tr['name']+'_'+tr['unit']] for k in ix]
  sr=call(['scatter',wave,'comma','header','1','2','s','V'],0);xy=json.loads(sr.stdout);(moved/'scatter.json').write_bytes(sr.stdout)
  assert xy['schema']=='ruat-scatter/1' and len(xy['points'])==len(actual) and xy['sampled'] is False and xy['axes'][1]['unit']=='V'
  for (j,hx,hy),a in zip(xy['points'],actual,strict=True):assert hx==struct.pack('>d',a['time_s']).hex() and hy==struct.pack('>d',a['cap_V']).hex()
  for j in (0,len(actual)//3,len(actual)-1):
   sig=json.loads(call(['sample',wave,'cap','hold',str(actual[j]['time_s'])],0).stdout);assert sig['value']==actual[j]['cap_V']
  models[name]=dict(knots=len(actual),automatic_status=3,actual_values=len(actual)*len(meta),xy_points=len(xy['points']),explicit_off_grid=knots,voltage_jumps=jumps,legacy_sha=expected,source_sha=sha((F/(name+'.ruaf')).read_bytes()),result_sha=sha(result.read_bytes()),rows_scalar_bound=max(maxi.values()),max_abs_by_column=maxi,native_recomputed_stored_J_vs_independent=e)
 # Hostile or accidental re-framing with a new CRC is not adequate semantic evidence.
 raw=(out/'switched/result.ruaf').read_bytes();h,fields0=fields(raw);dest=d/'forbidden';bad=d/'bad.ruaf'
 def equivalent_source(s):
  h1,f1=fields(s);h2,f2=fields(f1[b'locked-plant']);new=f2[b'locked-database'].replace(b'0.0009765625',b'0.00097656250',1);assert new!=f2[b'locked-database'];return frame(h1,{**f1,b'locked-plant':frame(h2,{**f2,b'locked-database':new})})
 for label,k,edit,code in [
  ('source-reformatted',b'source-project',equivalent_source,'C18_METADATA'),
  ('wrong-meta-unit',b'native-run',lambda b:b.replace(b'"unit":"V"',b'"unit":"A"',1),'C18_METADATA'),
  ('false-pass',b'native-run',lambda b:b.replace(b'"numerical_status":"unchecked"',b'"numerical_status":"pass"'),'C18_METADATA'),
  ('injected-history',b'result-workspace',lambda b:b+b'history\tfoo=0\n','C18_WORKSPACE'),
  ('extra-variable',b'result-workspace',lambda b:b+b'var\tghost\t1\t1\t0.0\n','C18_WORKSPACE'),
  ('changed-number',b'result-workspace',lambda b:b.replace(b'0.515625',b'0.615625',1),'C18_WORKSPACE'),
  ('missing-endpoint',b'result-workspace',lambda b:b.replace(b',0.25\n',b'\n',1),'C18_WORKSPACE'),
  ('source-substitution',b'source-project',lambda b:(F/'diode.ruaf').read_bytes(),'C18_BRANCH')]:
  v=edit(fields0[k]);assert v!=fields0[k];bad.write_bytes(frame(h,{**fields0,k:v}));nope(label,'workspace',[bad,dest],dest,code)
 bad.write_bytes(raw.replace(b'0.515625',b'0.615625',1));nope('transport-crc','waves',[bad,dest],dest,'CRC32')
 bad.write_bytes(raw[:-14]);nope('truncated','waves',[bad,dest],dest,'truncated')
 source=F/'switched.ruaf';v=d/'bad.view';vw=(F/'switched.view').read_text()
 for label,alternate,code in [
  ('swapped',vw.replace('C1 A G V','C1 G A V'),'C18_DIRECTION'),('bad-unit',vw.replace('C1 A G V','C1 A G A'),'C18_UNIT'),
  ('not-input',vw.replace('sampled-input L1 B W A','sampled-input S1 U G V'),'C18_PORT'),('no-before-command',vw.replace('after command','before command'),'C18_ROLE'),
  ('dup',vw.replace('coil after','cap after'),'C18_SELECTION'),('independent-time-shadow',vw.replace('coil after','time_s after'),'C18_SELECTION'),
  ('13-channels',vw+'w1 after voltage C1 A G V\nw2 after voltage C1 A G V\nw3 after voltage C1 A G V\n','C18_SELECTION')]:
  v.write_text(alternate);nope(label,'capture',[source,v,dest],dest,code)
 for end,success in [('0.03125',True),('0.0625',False)]:
  g=pack(d/('bad-run'+end),load_module('g3_diode_bank').delayed_domain_fault(end))
  v.write_text('ruat-wave-selection 1\np after source-delivered - - - W\n')
  if success:pk=d/'prefix';fb('capture',[g,v,pk],3);positive['valid-prefix']=json.loads(fb('report',[pk],3).stdout)['preview']['samples']
  else:nope('later-diode-domain','capture',[g,v,dest],dest,'P_SOLVE_')
 g=pack(d/'bad-switch',load_module('g3_multirate').make(fault='late-clamp'));nope('later-switch-constraint','capture',[g,v,dest],dest,'P_SOLVE_')
 dest.write_text('keep');r=fb('workspace',[out/'switched/result.ruaf',dest],2);assert dest.read_text()=='keep' and not r.stdout and b'destination exists' in r.stderr;negative['existing-destination']='preserved'
result=dict(cases=models,rejections=negative,guards=positive);(out/'summary.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
