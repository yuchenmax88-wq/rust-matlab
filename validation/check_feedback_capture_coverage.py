"""Verify native C18 v2 capture actually covers binding v8 and v10. RUAT V10_ORACLE NEW_DIR."""
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
from decimal import Decimal as D
import hashlib,subprocess,csv,io,json,sys
F=Path(__file__).resolve().parent/'fixtures/g3_result_identity'
def load(p):
 sp=spec_from_file_location('oracle_v8',p);m=module_from_spec(sp);sp.loader.exec_module(m);return m
cli,ref,out=(Path(p).resolve() for p in sys.argv[1:]);out.mkdir()
def go(cmd,code):
 p=subprocess.run([cli,*cmd],capture_output=True,timeout=40);assert p.returncode==code,(cmd[:2],p.returncode,p.stderr[:360]);return p.stdout
def fb(op,*args):return go(['workbench','physical-project-feedback-'+op,*args],3)
sha=lambda s:hashlib.sha256(s).hexdigest()
assert sha(ref.read_bytes())=='5f327d6397867d7443487861bccbbdc49efa02bec14799538a4d2a2d5218b973'
result={}
for name in ('linear','scheduled'):
 d=out/name;d.mkdir();new=d/'result.ruaf';ws=d/'data.ruws';w=d/'waves.csv';s=d/'combine.m';source=F/(name+'.ruaf');view=F/(name+'.view')
 fb('capture',source,view,new);fb('waves',new,w);fb('workspace',new,ws);raw=fb('report',new);(d/'report.json').write_bytes(raw);report=json.loads(raw)
 s.write_text('stored = capEnergy + coilEnergy;\n');native=json.loads(go(['resume',ws,s],0))['variables'];assert report['status']==report['reference']['status']=='unchecked'
 rr=list(csv.DictReader(io.StringIO(w.read_text())));e=0.;mx={};old=None
 if name=='linear':
  o=load(F.parent/'g3_multiport/oracle.py')
  vals=o.reference('three-reverse',32); assert len(rr)==len(vals)==257
  def vals8():
   held=None
   for _,data in vals:
    t,tick,state,u,prior,mem,en,left,right=data
    if tick:held=state[1]
    yield [t,*state,held,u[0],u[1],u[2],prior[0],right[0],(D('.1875')*state[0]**2+D('.25')*state[1]**2)/2,D('.4375')*state[2]**2/2],en
  expected=vals8()
 else:
  refrows=list(csv.DictReader(io.StringIO(ref.read_text())));assert len(rr)==len(refrows)==260
  def vals10():
   for b in refrows:
    q=lambda k:D(b[k]);x=q('state_C1_V');i=q('state_L1_A')
    yield [q('t'),x,i,q('command_S1_V'),q('before_S1_V'),q('input_L1_A'),q('command_S2_V'),q('right_source_W'),D('.1875')*x*x/2,D('.4375')*i*i/2,q('left_W1_A')],q('energy')
  expected=vals10()
 for idx,(row,(expect,total)) in enumerate(zip(rr,expected,strict=True)):
  for (key,actual),b in zip(row.items(),expect,strict=True):
   col='time_s' if key=='time_s' else key.rsplit('_',1)[0];a=float(actual);assert a==native[col]['data'][idx];mx[key]=max(mx.get(key,0.),abs(a-float(b)))
  e=max(e,abs(native['stored']['data'][idx]-float(total)))
 assert mx['time_s']==0. and max(mx.values())<2e-9 and e<2e-10
 result[name]={'rows':len(rr),'channels':len(rr[0])-1,'max_abs':mx,'native_stored_J_error':e,'result_sha256':sha(new.read_bytes())}
(out/'summary.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
