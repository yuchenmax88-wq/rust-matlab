"""Cross-engineering content/provenance transfer, offline real CLI + WASM with independent digest and numerical witnesses."""
import base64,csv,hashlib,io,json,math,os,resource,shutil,signal,struct,subprocess,sys
from pathlib import Path
X,H,O=map(lambda p:Path(p).resolve(),sys.argv[1:]);VAL=Path(__file__).resolve().parent
O.mkdir();NA=[]
def run(*a,code=0,stdin=None):
 r=subprocess.run([X,*a],cwd=O,input=stdin,capture_output=True,timeout=60);assert r.returncode==code,(a,r.returncode,code,r.stdout[:420],r.stderr[:120]);return r.stdout
def js(*a,**kw):return json.loads(run(*a,**kw))
def sha(b):return hashlib.sha256(b).hexdigest()
def addressed(k,p):
 if isinstance(p,str):p=p.encode()
 k=k.encode();return sha(b'RUAT-CONTENT-FIELD\0v1\0'+struct.pack('>Q',len(k))+k+struct.pack('>Q',len(p))+p)
def vec(xs):return addressed('c33-binary64-vector',b''.join(struct.pack('>d',v)for v in xs))
def compact(v):return json.dumps(v,ensure_ascii=False,separators=(',',':'))
header='id\trevision\tvalue\tunit\treview\tsource\tconditions\treviewer\tevidence\n'
def case(name,unit='Hz',revision=7,value='1.25',tree='',n=8,reference=None,db=None,model=None):
 d=O/name;d.mkdir()
 (d/'database.tsv').write_text(db if db is not None else header+f'Generator\t{revision}\t{value}\t{unit}\tpending\t{name} synthetic origin\t{name} declared conditions\t\t\n')
 model=model or f'ruat 1\nstep .125 {n}\nuse reading drive\nstate elapsed 0 s\nrate elapsed = 1\nlet twin = reading\ntrace reading {unit}\ntrace twin {unit}\n'+tree
 (d/'model.ruat').write_text(model)
 args=['pack',d/'database.tsv',d/'model.ruat',d/'model-locked.ruat',f'drive=Generator@{revision}'];run(*args)
 opt=[]
 if reference is not None:
  field=reference[0];text='time_s,reading_'+field+',twin_'+field+'\n'+''.join(f'{i/8},{reference[1] if i==8 else value},{value}\n'for i in range(n+1));(d/'reference.csv').write_text(text)
  (d/'evidence').write_text('ruat-reference 1\nsource independent flat function\nrevision synthetic-A\nconditions source constant over full interval\ntolerance reading 0 0\ntolerance twin 0 0\n')
  opt+=['--reference',d/'reference.csv','--evidence',d/'evidence']
 run('workbench','pack',d/'model-locked.ruat',d/'source.ruaw',*opt);return d
def verify(d,r,field,unit,code,detach=None):
 a=['workbench','trace-workspace-check',d,r,field,unit]
 if detach:a+=['--values-only',detach]
 return js(*a,code=code)
def export(d,unit='Hz',field='reading',code=0,name='carried'):
 out=d/name
 b=run('workbench','trace-workspace',d/'source.ruaw',field,unit,out,code=code)
 j=json.loads(b)
 assert b==(out/'receipt.json').read_bytes() and (out/'source.ruaw').read_bytes()==(d/'source.ruaw').read_bytes()
 assert set(x.name for x in out.iterdir())=={'source.ruaw','receipt.json','values-only.ruws'}
 assert verify(out,j['result_id'],field,unit,code)==j
 assert j['source_id']==addressed('source-project',(d/'source.ruaw').read_bytes())
 assert j['workspace_id']==addressed('workspace',(out/'values-only.ruws').read_bytes())
 NA.append((str(d/'source.ruaw'),field,unit,str(out/'receipt.json')))
 return j
def independent_run(r,u,src):
 t=[i/8 for i in range(9)];vv=[1.25]*9
 m=f'time_s\t9\t{vec(t)}\nreading\t{u}\t{vec(vv)}\ntwin\t{u}\t{vec(vv)}\n'
 wid=addressed('c33-complete-wave-manifest',m);assert r['full_wave_id']==wid
 assert r['engine']['parameters'][0]['record']==src
 engine_id=addressed('c33-engine',compact(r['engine']))
 cmp_id=addressed('c33-reference',compact(r['reference']))
 runid=addressed('c33-run',f"{r['contract']}\n{r['source_id']}\n{wid}\n{engine_id}\n{cmp_id}\n{r['run_exit']}\n")
 assert runid==r['run_id']
 sel=r['selection'];pid=addressed('c33-projection',f"{runid}\n{sel['field']}\n{u}\n{sel['si_kg_m_s_A_K_mol_cd']}\n{sel['angle_cycle_exponents']}\n{sel['temperature']}\n{r['workspace_id']}\n");assert pid==r['result_id']
cases=[('hz7','Hz',7,[0,1]),('angular','rad/s',3,[1,0]),('hz8','Hz',8,[0,1])];refs={};ws=[];rejections={};pids=[]
for name,u,rev,factors in cases:
 d=case(name,u,rev,tree='check reading 8 1.25 0\n')
 j=export(d,u);refs[name]=j
 pids+=[j['result_id']];a=j['engine']['parameters'][0];assert (a['source'],a['conditions'],a['review'],a['record'],a['identity_verified'])==(name+' synthetic origin',name+' declared conditions','pending',f'Generator@{rev}',False)
 assert j['selection']['si_kg_m_s_A_K_mol_cd']==[0,0,-1,0,0,0,0] and j['selection']['angle_cycle_exponents']==factors
 assert j['carried_review'] is None;independent_run(j,u,f'Generator@{rev}')
 # Attribute-free numeric file deliberately identical. Detach explicitly.
 z=verify(d/'carried',j['result_id'],'reading',u,0,d/'detached.ruws');assert z==j
 s=(d/'detached.ruws').read_bytes();ws+=[s];v=js('resume',d/'detached.ruws')['variables'];assert set(v)=={'time_s','value'} and v['value']['data']==[1.25]*9 and v['time_s']['data']==[i/8 for i in range(9)] and 'unit' not in v['value']
 (d/'explicit.m').write_text('last=value(9); span=time_s(9)-time_s(1);');v=js('resume',d/'detached.ruws',d/'explicit.m')['variables'];assert v['last']['data']==[1.25] and v['span']['data']==[1]
 assert (d/'carried/source.ruaw').read_bytes()==(d/'source.ruaw').read_bytes()
assert len(set(ws))==1 and len(set(pids))==3
B=O/'hz7';unit='Hz';r=refs['hz7'];extra=export(B,'Hz','twin',name='other-field')
assert extra['run_id']==r['run_id'] and extra['result_id']!=r['result_id'] and extra['workspace_id']==r['workspace_id']
independent_run(extra,'Hz','Generator@7')
def no(n,d,pin,field,u,msg):
 out=O/('forbidden-'+n);j=verify(d,pin,field,u,2,out);assert not out.exists() and msg in j['message'],(n,j);rejections[n]=j['message']
no('pin-revision',O/'hz8/carried',r['result_id'],'reading','Hz','C33_PIN')
no('pin-quantity',O/'angular/carried',r['result_id'],'reading','rad/s','C33_PIN')
no('foreign-selected-field',B/'other-field',r['result_id'],'twin','Hz','C33_PIN')
no('expected-wrong-field',B/'carried',r['result_id'],'twin','Hz','C33_PIN')
no('wrong-unit',B/'carried',r['result_id'],'reading','rad/s','C33_UNIT')
no('unknown-field',B/'carried',r['result_id'],'absent','Hz','C33_FIELD')
no('pin-shape',B/'carried','0','reading','Hz','C33_PIN')
for k,role,bad,msg in [
 ('changed-value','values-only.ruws',lambda s:s.replace(b'1.25',b'1.26',1),'C33_WORKSPACE'),
 ('same-number-spelling','values-only.ruws',lambda s:s.replace(b'1.25',b'1.250',1),'C33_WORKSPACE'),
 ('forged-review','receipt.json',lambda s:s.replace(b'pending',b'reviewed',1),'C33_RECEIPT'),
 ('changed-condition','source.ruaw',lambda s:s.replace(b'hz7 declared conditions',b'hz7 Declared conditions'),'C33_PIN'),
 ('valid-reframed-same-source','source.ruaw',lambda s:s.replace(b'\nmodel ',b'\nmodel 0',1),'C33_PIN')]:
 d=O/k;shutil.copytree(B/'carried',d);p=d/role;raw=p.read_bytes();new=bad(raw);assert raw!=new;p.write_bytes(new);no(k,d,r['result_id'],'reading','Hz',msg)
# A legitimately reauthored package can be self-consistent but cannot satisfy
# a different held pin. Content hashing does not identify who authored it.
mod=O/'reauthored';mod.mkdir();(mod/'source.ruaw').write_bytes((O/'changed-condition/source.ruaw').read_bytes())
new=export(mod);assert new['result_id']!=r['result_id'] and new['source_identity_verified'] is False
# Honesty: swapping two identical raw values-only files is not detectable and
# is not an asserted change. The protected source/receipt still cannot be swapped.
same=O/'same-values';shutil.copytree(B/'carried',same);shutil.copyfile(O/'angular/carried/values-only.ruws',same/'values-only.ruws');assert verify(same,r['result_id'],'reading','Hz',0)==r
# Matched / mismatched / absent reference identity remain distinct, and failed
# numerical comparisons retain a complete transportable diagnostic.
states={}
for name,ref,check,code in [('unjudged',None,'',3),('point-fail',None,'check reading 8 0 0\n',1),('ref-match',('Hz',1.25),'',0),('ref-fail',('Hz',1.3),'',1)]:
 d=case(name,tree=check,reference=ref);j=export(d,code=code)
 states[name]=(j['run_exit'],j['point_checks'],j['reference']['status']);assert j['run_exit']==code
 assert verify(d/'carried',j['result_id'],'reading','Hz',code,d/'detached.ruws')==j
d=case('ref-unit-error',reference=('rad/s',1.25));err=js('workbench','trace-workspace',d/'source.ruaw','reading','Hz',d/'bad',code=2);assert 'C33_REFERENCE' in err['message'] and not (d/'bad').exists();NA.append((str(d/'source.ruaw'),'reading','Hz','ERR:C33_REFERENCE'))
# Same declared output K and same number, but compiled temperature semantics
# are different. Source syntax rather than presentation unit determines this.
tempws=[]
for name,u,decl,expect in [('legacyK','K','trace reading K','legacy-K-point-or-interval'),('point','degC','trace reading degC','absolute-point'),('interval','device','let reading = hi-lo\ntrace reading K','linear')]:
 display='K' if name!='point' else 'degC'
 use='use hi drive.hi\nuse lo drive.lo' if u=='device' else 'use reading drive'
 db=header+'Generator\t7\thi=21.25:degC;lo=20:degC\tdevice\tpending\tSynthetic thermometry\trelative to local bath\t\t\n' if u=='device' else None
 model=f'ruat 1\nstep .125 8\n{use}\nstate t0 0 s\nrate t0 = 1\n{decl}\n'
 d=case(name,u,db=db,model=model);j=export(d,display,code=3);assert j['selection']['temperature']==expect
 vals=js('resume',d/'carried/values-only.ruws')['variables']['value']['data'];assert vals==[1.25]*9
 tempws.append((d/'carried/values-only.ruws').read_bytes())
assert len(set(tempws))==1
# A real time-varying state, external mathematical law (theta = omega*t),
# author-selected deg display and compound angle/cycle quantity support.
model='ruat 1\nstep .125 8\nuse rate0 drive\nstate theta 0 rad\nrate theta = rate0\ntrace theta deg\n'
d=case('phase','rad/s',model=model);j=export(d,'deg','theta',3)
assert j['selection']['angle_cycle_exponents']==[1,0]
values=js('resume',d/'carried/values-only.ruws')['variables']['value']['data']
phase_error=max(abs(x-math.degrees(i/8*1.25)) for i,x in enumerate(values));assert phase_error<1e-13
d=case('angular-transducer','mV/deg',tree='check reading 8 1.25 1e-12\n');j=export(d,'mV/deg')
assert j['selection']['angle_cycle_exponents']==[-1,0]
no('no-implicit-unit-conversion',d/'carried',j['result_id'],'reading','V/rad','C33_UNIT')
# Workspace history is not executed by projection, and prior variables do not
# silently become recorded channels or acquire a unit.
h=O/'inert';h.mkdir();(h/'ws').write_text('ruat-workspace 1\nvar\tnote\t1\t1\t12.0\nhistory\tnever=wrong_symbol;\n')
run('workbench','pack',B/'model-locked.ruat',h/'source.ruaw','--workspace',h/'ws');jj=export(h);assert set(js('resume',h/'carried/values-only.ruws')['variables'])=={'time_s','value'}
# Previous v2 verified-carriage fixture: do not upgrade the unreviewed record,
# and never execute the attached workspace history on open.
d=O/'review-v2';d.mkdir();(d/'source.ruaw').write_bytes(base64.b64decode((VAL/'fixtures/g3_offline_review/c25-verified-envelope.b64').read_bytes()))
j=export(d,'V','Vc');assert j['carried_review']=={'covered':1,'selected':2,'external_receipt':'not-held-here','reviewer_identity_verified':False}
assert {p['review']for p in j['engine']['parameters']}=={'reviewed','demo'}
rc=js('resume',d/'carried/values-only.ruws')['variables']['value']['data'];assert max(abs(z-5*(1-math.exp(-(i*.01))))for i,z in enumerate(rc))<1e-8
# Envelopes remain original exact bytes (no making old projects into a new
# version). Model syntax/format/old input errors are distinct from checksum.
bad=O/'unsupported';bad.mkdir();(bad/'source.ruaw').write_bytes((B/'model-locked.ruat').read_bytes())
js('workbench','trace-workspace',bad/'source.ruaw','reading','Hz',bad/'out',code=2);assert not(bad/'out').exists()
NA.append((str(B/'source.ruaw'),'reading','rad/s','ERR:C33_UNIT'));NA.append((str(B/'source.ruaw'),'no','Hz','ERR:C33_FIELD'))
# Exact matrix bound: old equation allows 100001 points but a single
# existing workspace vector allows 100000. Not a change to the source runner.
lo=case('bound-ok',n=99999);jp=export(lo,code=3);assert jp['samples']==100000
hi=case('bound-no',n=100000);b=js('workbench','trace-workspace',hi/'source.ruaw','reading','Hz',hi/'never',code=2);assert 'C33_LIMIT' in b['message'] and not (hi/'never').exists()
NA.append((str(hi/'source.ruaw'),'reading','Hz','ERR:C33_LIMIT'))
# CLI I/O errors: ordinary staged publication only cleans its own new members.
keep=O/'held.ruws';keep.write_text('retained');b=js('workbench','trace-workspace-check',B/'carried',r['result_id'],'reading','Hz','--values-only',keep,code=2);assert keep.read_text()=='retained'
if sys.platform.startswith('linux'):
 def limit():
  signal.signal(signal.SIGXFSZ,signal.SIG_IGN);resource.setrlimit(resource.RLIMIT_FSIZE,(128,128))
 d=O/'shortwrite';rr=subprocess.run([X,'workbench','trace-workspace',B/'source.ruaw','reading','Hz',d],capture_output=True,preexec_fn=limit)
 assert rr.returncode==2 and not d.exists() and not list(O.glob('.ruat-physics-stage-*'))
 assert js('workbench','trace-workspace',B/'source.ruaw','reading','Hz',d)==r
(O/'wasm-cases.json').write_text(json.dumps(NA));w=subprocess.run(['node',VAL/'check_trace_lineage_wasm.mjs',H,O/'wasm-cases.json'],capture_output=True,check=True)
print(json.dumps({'equal_native_values_different_quantities_or_versions':pids,'values_only_sha':sha(ws[0]),'same_run_renamed_selection_id':extra['result_id'],'refs':states,'review_coverage':[1,2],'temperature_categories':['absolute-point','linear','legacy-K-point-or-interval'],'negative_checks':rejections,'phase_error_deg':phase_error,'bounds':[100000,100001],'matched_wasm_receipts_and_refused':json.loads(w.stdout)},indent=2))
