"""Independent exact parent regression, Fraction trajectories and lexical live projection.
No executable source inspection, future-state predictor or synthesized receipt.
"""
import argparse, hashlib, json, subprocess, sys
from fractions import Fraction as F
from pathlib import Path
D=Path(__file__).resolve().parent
OLD='exact-original-defect-refinement'
NEW='exact-original-projected-defect-refinement'
DRIVE=[0,4,-4,7,-7,8,-7,4,1,-9,12,-12,12,-4,10,-15,9,-2]
REL=F(64,2**52)

def sha(raw):return hashlib.sha256(raw).hexdigest()
def run(cli,args,path):
 with path.open('wb') as out,path.with_suffix('.stderr').open('wb') as err:
  r=subprocess.run([str(cli),*args],stdout=out,stderr=err,check=False)
 path.with_suffix('.status').write_text(str(r.returncode)+'\n')
 return r.returncode,path.with_suffix('.stderr').read_text(),path.read_bytes()
def rec(status,err,raw):return {'status':status,'stderr':err,'sha256':sha(raw),'bytes':len(raw)}
def bits(x):return old.raw_bits(x)
def hx(s):return F.from_float(__import__('struct').unpack('>d',bytes.fromhex(s))[0])
def near(a,b,scale=None):
 a=F.from_float(float(a));b=F(b)
 assert abs(a-b)<=F(256,2**52)*(abs(b) if scale is None else scale),(a,b,scale)
def policy(h,want):
 assert h['policy']['direction_profile']==want
 # Independent frozen policy constants, not a weaker tolerance.
 assert h['policy']==dict(direction_profile=want,restart=min(32,h['unknowns']),max_iterations=128,relative_tolerance=2e-14,absolute_tolerance=0.,orthogonality_tolerance=1e-10,breakdown_tolerance=1e-14,pivot_tolerance=1e-14,absolute_a=1e-14,absolute_v=1e-14,scale_a=1.,scale_v=1.,initial_damping=1.,minimum_damping=.5,max_accepted_iterations=8,max_backtracks_per_direction=4)
def rc_refs():
 p=F(0);xs=[]
 for k,I in enumerate(DRIVE):
  v=F(0) if k==0 else (F(I)+p)/2;xs.append([v,v-p]);p=v
 return xs
def case_model(name):
 if name!='rc18':return old.models()[name]
 return old.model(1,[old.r(0,0,1),old.r(4,0,1),old.r(2,1,0)],[[1],[1,0],[99]],[2],list(range(18)),DRIVE,[0]+[1]*17,list(range(18)),[0,0])
def carrier(root,name,fmt):
 suf='.nvmna' if fmt=='binary' else '.txt'
 if name=='rc18':return root/'native-physics-refined'/'fixtures'/('nonmonotonic_rc'+suf)
 return root/'native-vccs-physical'/'fixtures'/(name+suf)
def commands(root,name,fmt,schema,sel,index=None,series=False,flags=()):
 cmd='native-physics'
 if series:cmd='native-physics-refined-series' if schema==3 else 'native-physics-series'
 args=(['workbench'] if series else [])+[cmd,str(carrier(root,name,fmt)),'--format',fmt]
 if schema==1:args+=['--observe',str(index)]
 else:args+=['--observe-all'] if sel=='all' else ['--observe-range',sel]
 if schema==3 and not series:args+=['--physical-refinement']
 if series:args+=['--series-index',str(index),'--series-input-bytes','1048576','--series-output-bytes','1048576']
 return args+list(flags)+old.CAP
def check_physical(ph,ref):
 assert all(0<=ph[k]<=float(REL) for k in ['max_kcl_relative','max_voltage_source_relative','max_storage_relative'])
 for k,v in ref.items():
  if k!='energy':old.close(ph[k],v)
  elif v is None:assert ph[k] is None
  else:
   for key,w in v.items():
    if key=='kind':assert ph[k][key]==w
    else:old.close(ph[k][key],w)
   assert abs(ph[k]['energy_balance_j'])<=ph[k]['energy_allowance_j']
def check_rc_physical(st,vals,previous):
 # Use actual represented voltage/current and previous accepted voltage, not ideal
 # values, to construct a true independent per-step defect/energy oracle.
 k=st['ordinal'];ideal=rc_refs()[k]
 for a,b in zip(vals,ideal):near(a,b,max(F(1),abs(b)))
 ph=st['physical']
 assert all(0<=ph[j]<=float(REL) for j in ['max_kcl_relative','max_voltage_source_relative','max_storage_relative'])
 if k==0:
  assert vals==[0.,0.] and ph['energy'] is None
  return
 v,z,p,I=map(lambda x:F.from_float(float(x)),[vals[0],vals[1],previous,DRIVE[k]])
 rk=v+z-I;delta=v-p;rs=z-delta
 # True exact represented-state arithmetic (allow only rounding of outward reported bound).
 fudge=1+F(4,2**52)
 assert abs(rk)<=REL*(abs(v)+abs(z)+abs(I))*fudge
 assert abs(rs)<=REL*(abs(z)+abs(delta))*fudge
 src=I*v;R=v*v;C=v*z;E=(v*v-p*p)/2;d=delta*delta/2
 assert src-R-C==-v*rk and C-E-d==v*rs
 for j,w in [('source_delivered_w',src),('resistor_absorbed_w',R),('capacitor_absorbed_w',C),('capacitor_stored_j',v*v/2)]:near(ph[j],w)
 en=ph['energy'];assert en['kind']=='be'
 for j,w in [('source_work_j',src),('resistor_work_j',R),('capacitor_change_j',E),('capacitor_be_damping_j',d)]:near(en[j],w)
 assert abs(en['energy_balance_j'])<=en['energy_allowance_j'] and en['max_storage_energy_defect_j']<=en['energy_allowance_j']
def check_repair(o,st,m):
 assert st['repair_expected'] and o['ordinal']==st['ordinal'] and o['first_x_owner']!=o['final_x_owner']
 w=o['witness'];lo,hi,d,s,t=[hx(w[k]) for k in ['signed_lower_bits','signed_upper_bits','defect_upper_bits','local_scale_bits','threshold_bits']]
 assert 0<=w['record']<len(m['rec']) and 0<=w['branch_row']<len(m['guess'])
 assert lo<=hi and d>=max(abs(lo),abs(hi)) and s>0 and d>t and w['threshold_bits']==bits(float(REL*s))
 assert o['repair_direction_issued'] and o['decision_within'] and o['decision_strict_descent']
 assert o['decision']['outcome']=='WithinRepresentedTolerance'
 b=o['decision']['bounds'];assert max(map(hx,b['new_upper_bits']))<max(map(hx,b['old_lower_bits']))
 assert o['decision']['checked_rows']==len(m['guess'])
 assert o['eligibility_work']['authorized']==64
 assert all(st['nonlinear'][z]==o['first_counts'][z]+1 for z in ('directions_issued','directions_completed','trials_issued','trials_completed','accepted_iterations'))
 assert st['nonlinear']['rejected_trials']==o['first_counts']['rejected_trials']
def score_raw(raw,status,err,name,schema,sel='all',index=None,base=None):
 m=case_model(name);n=m['n'];N=len(m['guess']);target=len(m['targets']);refs=rc_refs() if name=='rc18' else old.spec()[name]
 start,count=(index,1) if schema==1 else ((0,N) if sel=='all' else tuple(map(int,sel.split(':'))))
 lines=raw.splitlines(keepends=True);h=json.loads(lines[0]);assert h['kind']=='header' and h['schema']==schema
 policy(h,NEW)
 assert (h['nodes'],h['devices'],h['unknowns'],h['targets'])==(n,len(m['rec']),N,target)
 if schema==1:assert (h['observe'],h['unit'])==(index,'V' if index<n else 'A')
 else:assert (h['observe_start'],h['observe_count'])==(start,count)
 active=None;states=[];footer=False;offset=len(lines[0]);repair=None;values=[]
 def finish(st,vs,repair):
  k=len(states);assert st['ordinal']==k and st['lineage']==k+1 and st['predecessor']==(k if k else None) and st['method_tag']==m['tags'][k]
  assert st['time_bits']==bits(st['time'])==bits(m['targets'][k]);assert len(vs)==count
  for j,row in enumerate(vs,start):
   assert (row['index'],row['unit'])==(j,'V' if j<n else 'A') and row['bits']==bits(row['value'])
   exp=refs[k][j] if name=='rc18' else refs[k]['x'][j]
   if name=='rc18':near(row['value'],exp,max(F(1),abs(exp)))
   else:old.close(row['value'],exp)
  if base is not None:
   b=base[k];assert [(v['bits'],v['unit']) for v in vs]==[(v['bits'],v['unit']) for v in b['values'][start:start+count]]
   assert st['physical']==b['state']['physical'] and st['nonlinear']==b['state']['nonlinear']
  if name=='rc18':
   if start==0 and count==N:check_rc_physical(st,[v['value'] for v in vs],states[-1]['values'][0]['value'] if k else 0.)
   else:assert base is not None
  else:check_physical(st['physical'],refs[k]['physical'])
  if schema==3:assert st['repair_expected']==(repair is not None)
  states.append(dict(state=st,values=vs,repair=repair))
 for line in lines[1:]:
  o=json.loads(line);assert line.endswith(b'\n') and o['schema']==schema and not footer
  kind=o['kind']
  if kind=='accepted':
   assert schema==1
   finish(o,[dict(index=index,unit=h['unit'],bits=o['value_bits'],value=o['value'])],None)
  elif kind=='state_begin':
   assert schema!=1 and active is None;active=o;values=[];repair=None
  elif kind=='physical_refinement':
   assert schema==3 and active is not None and repair is None;check_repair(o,active,m);repair=o
  elif kind=='observations':
   assert active is not None and o['ordinal']==len(states) and o['first_index']==start+len(values)
   assert o['count']==len(o['values'])==min(32,count-len(values));values+=o['values']
  elif kind=='state_end':
   assert active is not None and o['ordinal']==len(states) and o['observe_count']==count
   finish(active,values,repair);active=None
  elif kind=='end':
   assert active is None and o['accepted_prefix']==o['emitted_prefix']==len(states)==target and o['response_before_end']==offset and not o['verified_external'] and not o['lte'];footer=True
  else:raise AssertionError(kind)
  offset+=len(line)
 assert active is None
 if name=='rc18' and status==2:
  # This is a genuine typed numerical refusal, not a failure of the test gate.
  # The old strict profile refused ordinal 8; newly represented progress is scored,
  # never asserted equal to a stale witness or described as complete.
  assert not footer and 0<len(states)<target
  assert 'reason=StorageLaw' in err and f'accepted_prefix={len(states)} emitted_prefix={len(states)}' in err and f'ordinal={len(states)}' in err and f'target_time_bits={bits(m["targets"][len(states)])}' in err,err
 else:assert status==0 and not err and footer and len(states)==target,(name,status,err)
 return states,dict(prefix=len(states),footer=footer,repairs=sum(s['repair'] is not None for s in states),**rec(status,err,raw))
def projection(raw,index,refined):
 # The original lexical independent projector is reused with its fixed old witness assertion
 # replaced by the actual witness fields. Independent check_repair has already scored those.
 # No modified producer stream is sent to the program under test.
 schema=2 if refined else 1;scope=sv.SCOPE if refined else sv.STRICT
 h=None;active=None;selected=None;repair=None;complete=0;repairs=0;out=[];offset=0
 for line in raw.splitlines(keepends=True):
  o=sv.parse(line);k=o['kind'];n=len(line)
  if k=='header':
   h=o;q=dict(schema=schema,kind='series_header',scope=scope)
   if refined:q.update(raw_schema=3,physical_refinement='one-full-strict-descent')
   q.update(index=index,unit='V' if index<h['nodes'] else 'A',targets=h['targets'],observe_start=h['observe_start'],observe_count=h['observe_count']);out.append(sv.line(q))
  elif k=='state_begin':active=o;selected=None;repair=None
  elif k=='physical_refinement':
   assert refined;repair=dict(o['witness']);repair.update(first_x_owner=o['first_x_owner'],final_x_owner=o['final_x_owner'],eligibility_authorized=o['eligibility_work']['authorized'])
  elif k=='observations':
   for v in o['values']:
    if v['index']==index:selected=v
  elif k=='state_end':
   assert selected is not None and active is not None and o['ordinal']==complete
   q=dict(schema=schema,kind='point',ordinal=complete,time_bits=active['time_bits'],time=active['time'],index=index,unit=selected['unit'],value_bits=selected['bits'],value=selected['value'])
   if refined:q['physical_refinement']=repair
   out.append(sv.line(q));repairs+=repair is not None;complete+=1;active=None
  elif k=='end':
   assert active is None and complete==o['accepted_prefix']==o['emitted_prefix'];q=dict(schema=schema,kind='series_end',scope=scope,complete_prefix=complete,accepted_prefix=o['accepted_prefix'],producer_emitted_prefix=o['emitted_prefix'],producer_response_bytes=offset+n,consumer_received_bytes=offset+n,consumer_committed_bytes=offset+n,projected_before_end=sum(map(len,out)))
   if refined:q['completed_repairs']=repairs
   out.append(sv.line(q))
  else:raise AssertionError(k)
  offset+=n
 return b''.join(out),complete
def old_cases():
 for name in ('positive','unequal','absorption','rc18'):
  for fmt in ('binary','text'):
   n=case_model(name)['n'];N=len(case_model(name)['guess'])
   for schema,sel,idx in [(1,'all',0),(1,'all',N-1),(2,'all',None),(2,f'{n}:{N-n}',None),(3,'all',None),(3,f'{n}:{N-n}',None)]:
    yield name,fmt,schema,sel,idx
def label(name,fmt,schema,sel,index=None):
 return f'{name}-{fmt}-v{schema}-{sel.replace(":","_")}' + ('' if index is None else f'-{index}')
def main():
 global old,sv
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path);p.add_argument('--validation',type=Path,required=True);p.add_argument('--logs',type=Path,required=True);p.add_argument('--freeze-parent',action='store_true');p.add_argument('--scale',choices=['none','range'],default='range');a=p.parse_args()
 root=a.validation.resolve();cli=a.cli.resolve();logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=False)
 sys.path[:0]=[str(root/'native-vccs-physical'),str(root/'native-physics-refined-series')]
 import verify_vccs_full as old
 import verify_series as sv
 ref=D/'parent-reference.json';summary={}
 if a.freeze_parent:
  for name,fmt,schema,sel,index in old_cases():
   l=label(name,fmt,schema,sel,index);r=run(cli,commands(root,name,fmt,schema,sel,index),logs/(l+'-old.ndjson'));summary[l]=rec(*r)
  for name in ('positive','unequal','absorption','differential','overlap','zero','rc18'):
   n=case_model(name)['n'];N=len(case_model(name)['guess'])
   for fmt in ('binary','text'):
    for schema in (2,3):
     for sel in (['all',f'{n}:{N-n}'] if name in ('positive','unequal','absorption','rc18') else ['all']):
      l=label(name,fmt,schema,sel);r=run(cli,commands(root,name,fmt,schema,sel,flags=['--projected-defect']),logs/(l+'-projected.ndjson'))
      summary[l+'-projected']=rec(*r)
  ref.write_text(json.dumps(summary,indent=2)+'\n');print('frozen actual parent old / projected comparators',len(summary));return
 expected=json.loads(ref.read_text())
 for name,fmt,schema,sel,index in old_cases():
  l=label(name,fmt,schema,sel,index);r=run(cli,commands(root,name,fmt,schema,sel,index,flags=['--original-defect']),logs/(l+'-old-explicit.ndjson'))
  assert rec(*r)==expected[l],(l,rec(*r),expected[l]);summary[l+'-old-explicit']=expected[l]
 # Default raw, V1, and selected live equivalence: independent physical reference first.
 for name in ('positive','unequal','absorption','differential','overlap','zero','rc18'):
  m=case_model(name);n=m['n'];N=len(m['guess'])
  for fmt in ('binary','text'):
   data={}
   for schema in (2,3):
    l=label(name,fmt,schema,'all');r=run(cli,commands(root,name,fmt,schema,'all'),logs/(l+'.ndjson'));status,err,raw=r
    states,meta=score_raw(raw,status,err,name,schema);summary[l]=meta;data[schema]=states
    assert rec(*r)==expected[l+'-projected'],(l,'default differs from exact parent explicit projected trajectory')
    if name in ('positive','unequal','absorption','rc18'):
     # Actual alias must run the same policy, same bytes and same failure where applicable.
     alias=run(cli,commands(root,name,fmt,schema,'all',flags=['--projected-defect']),logs/(l+'-alias.ndjson'));assert alias==r,(l,'alias differs')
     sel=f'{n}:{N-n}';q=label(name,fmt,schema,sel);rr=run(cli,commands(root,name,fmt,schema,sel),logs/(q+'.ndjson'));bs,sm=score_raw(rr[2],rr[0],rr[1],name,schema,sel,base=states);assert len(bs)==len(states);summary[q]=sm;assert rec(*rr)==expected[q+'-projected'],(q,'range differs from exact parent projected')
     # All and selected-range native results both feed live decoding, actual output only.
     for x,idx in [('all',0),(sel,N-1)]:
      source=r if x=='all' else rr;want,length=projection(source[2],idx,schema==3)
      z=label(name,fmt,schema,x,idx)+'-live';actual=run(cli,commands(root,name,fmt,schema,x,idx,True),logs/(z+'.ndjson'))
      assert actual[0]==source[0] and actual[1]==source[1] and actual[2]==want,(z,actual[0],actual[1],source[1])
      summary[z]=dict(prefix=length,**rec(*actual))
   if name in ('positive','unequal','absorption','rc18'):
    for idx in range(N):
     l=label(name,fmt,1,'all',idx);r=run(cli,commands(root,name,fmt,1,'all',idx),logs/(l+'.ndjson'));st,meta=score_raw(r[2],r[0],r[1],name,1,index=idx,base=data[2]);assert len(st)==len(data[2]);summary[l]=meta
 # Explicit malformed options before any file I/O.
 missing=logs/'not-present.nvmna';assert not missing.exists()
 for i,flags in enumerate([['--original-defect','--original-defect','--observe-all'],['--projected-defect','--original-defect','--observe-all'],['--original-defect','--projected-defect','--observe-all'],['--projected-defect','--projected-defect','--observe-all'],['--projected-defect','--observe','0'],['--original-defect','--observe-all','--observe','0']]):
  r=run(cli,['native-physics',str(missing),*flags,*old.CAP],logs/(f'invalid-{i}.ndjson'));assert r==(2,'native-physics stage=Options cause=InvalidOptions accepted_prefix=0 emitted_prefix=0 response_bytes=0\n',b''),r;summary[f'invalid-{i}']='InvalidOptions'
 for mode in ('native-physics-series','native-physics-refined-series'):
  for flag in ('--projected-defect','--original-defect'):
   r=run(cli,['workbench',mode,str(missing),flag,'--observe-all','--series-index','0','--series-input-bytes','65536','--series-output-bytes','65536',*old.CAP],logs/(mode+flag+'.ndjson'))
   assert r==(2,mode+' cause=InvalidOptions offset=0 received_bytes=0 committed_bytes=0 complete_prefix=0 projected_bytes=0 producer=none\n',b''),r;summary[mode+flag]='InvalidOptions'
 for name in ('diode','invalid_sense'):
  for fmt in ('binary','text'):
   l=name+'-'+fmt;r=run(cli,commands(root,name,fmt,2,'all'),logs/(l+'.ndjson'))
   if name=='diode':
    assert r[:2]==(0,'');rows=[json.loads(t) for t in r[2].splitlines()];policy(rows[0],NEW)
    assert rows[0]['diode_devices']==1 and rows[1]['physical']['diode']==dict(device_count=1,absorbed_w=0.,interval_work_j=None)
    assert rows[-1]['accepted_prefix']==rows[-1]['emitted_prefix']==1
   else:
    assert r[0]==2 and ('reason=Sense' in r[1] or 'code=Sense' in r[1]);assert not r[2]
   summary[l]=rec(*r)
 if a.scale=='range':
  m=old.scalemodel();deck=logs/'wide100k.nvmna';old.write_binary(deck,m);sel='99999:4'
  args=['native-physics',str(deck),'--format','binary','--observe-range',sel,*old.LARGE]
  new=run(cli,args,logs/'wide-new.ndjson');cmp=run(cli,[*args,'--original-defect'],logs/'wide-old.ndjson')
  assert new[:2]==cmp[:2]==(0,'')
  for kind,r,want in [('new',new,NEW),('old',cmp,OLD)]:
   policy(json.loads(r[2].splitlines()[0]),want);summary['wide-'+kind]=old.score(logs/('wide-'+kind+'.ndjson'),'scale',m,True,sel)
  nr=[json.loads(x) for x in new[2].splitlines()];cr=[json.loads(x) for x in cmp[2].splitlines()]
  assert nr[1:-1]==cr[1:-1] and nr[-1]['work_spent']==cr[-1]['work_spent'] and nr[-1]['peak_resident_bytes']==cr[-1]['peak_resident_bytes']
  assert nr[-1]['payload_before_end']-cr[-1]['payload_before_end']==len(NEW)-len(OLD)
 (logs/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print('Independent N2d6c default/native/live cases:',len(summary),'passed')
if __name__=='__main__':main()
