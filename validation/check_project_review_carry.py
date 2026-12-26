"""Portable C24 review handoff: real commands, original frozen files, a separate expected receipt."""
from pathlib import Path
import hashlib,json,csv,subprocess,sys,tempfile
exe,gold,legacy,out=map(lambda x:Path(x).resolve(),sys.argv[1:]);out.mkdir();oracle=json.loads(gold.read_text());base=Path(__file__).resolve().parent/'fixtures/g3_project_review_carry'
def frames(raw):
 hd,b=raw.split(b'\n',1);d={}
 while b!=b'end\n':
  l,b=b.split(b'\n',1);k,n=l.split();n=int(n);d[k.decode()]=b[:n];assert b[n:n+1]==b'\n'; b=b[n+1:]
 return hd.decode(),d
def pack(h,d):
 return (h+'\n').encode()+b''.join(f'{k} {len(v)}\n'.encode()+v+b'\n' for k,v in d.items())+b'end\n'
def run(d,args,rc=0,body=None):
 q=subprocess.run([exe,*args],cwd=d,input=body,capture_output=True,timeout=30);assert q.returncode==rc,(args,rc,q.returncode,q.stdout[:180],q.stderr[:180]);return q.stdout
def wb(d,*args,rc=0,body=None):return run(d,['workbench',*args],rc,body)
summary={};neg={}
with tempfile.TemporaryDirectory() as tmp:
 d=Path(tmp);unrelated=frames((legacy/'attached/handed.ruaw').read_bytes())[1]
 for k in ('workspace','reference','evidence'):(d/k).write_bytes(unrelated[k])
 models={}
 for tag in ['intended','other']:
  src=base/tag;final_db=d/(tag+'-approved.tsv');r=run(d,['db','review',src/'pending.tsv',src/'decisions.tsv',final_db,'--require-pin']);assert r==(src/'receipt.json').read_bytes()
  m=d/(tag+'-locked.ruat');run(d,['pack',final_db,base.parent/'g3_unified_engineering/model.ruat',m,'input=Supply@2','board=Filter@8']);models[tag]=m
 for case,R,other in [('intended','1000','other'),('other','1500','intended')]:
  t=base/case;op=['--review-decisions',t/'decisions.tsv','--review-receipt',t/'receipt.json'];original=models[case].read_bytes();p=d/(case+'.ruaw');old=d/(case+'-bare.ruaw')
  assert json.loads(wb(d,'pack',models[case],p,*op,'--workspace','workspace'))['format']=='ruat-workbench 2'; wb(d,'pack',models[case],old,'--workspace','workspace')
  raw=p.read_bytes();header,a=frames(raw);assert header=='ruat-workbench 2' and a['model']==original and a['review-decisions']==(t/'decisions.tsv').read_bytes() and a['review-receipt']==(t/'receipt.json').read_bytes()
  alone=d/('moved-'+case);alone.mkdir();q=alone/'copy.ruaw';q.write_bytes(raw);ins=json.loads(wb(alone,'inspect',q));assert ins['review_replay']=={'status':'content-matched','covered_records':1,'selected_records':2,'reviewer_identity_verified':False}
  want=alone/'independent.json';want.write_bytes((t/'receipt.json').read_bytes());matched=json.loads(wb(alone,'review-check',q,want));assert matched['covered_records']==1 and matched['receipt']==json.loads(want.read_text()) and not matched['reviewer_identity_verified']
  wb(alone,'review-check',q,base/other/'receipt.json',rc=2);wb(alone,'review-check',old,want,rc=2)
  wb(alone,'save-as',q,'exact.ruaw');assert raw==(alone/'exact.ruaw').read_bytes()
  assert run(alone,['resume',q])==run(alone,['resume',old]);assert run(alone,['grid',q,'board.R:ohm=@Raxis'])==run(alone,['grid',old,'board.R:ohm=@Raxis'])
  x=0 if case=='intended' else 1;report=json.loads(wb(alone,'run',q,'run',rc=x));oldreport=json.loads(wb(alone,'run',old,'legacy',rc=x));assert report==oldreport and (alone/'run/waveforms.csv').read_bytes()==(alone/'legacy/waveforms.csv').read_bytes()
  values=list(csv.DictReader((alone/'run/waveforms.csv').open()));mx=[0.,0.]
  for arow,(time,v,i) in zip(values,oracle['cases'][R],strict=True):
   assert abs(float(time)-float(arow['time_s']))<1e-18;mx=[max(mx[0],abs(float(v)-float(arow['Vc_V']))),max(mx[1],abs(float(i)-float(arow['I_A'])))]
  assert mx[0]<float(oracle['absV']) and mx[1]<float(oracle['absA'])
  # Explicit detachment changes evidence transport only; it removes none of the actual locked declarations.
  wb(alone,'detach-review',q,'separate.ruaw');assert (alone/'separate.ruaw').read_bytes()==old.read_bytes() and q.read_bytes()==raw;wb(alone,'review-check','separate.ruaw',want,rc=2)
  def refusal(name,hd,data,why):
   f=alone/('bad-'+name+'.ruaw');f.write_bytes(pack(hd,data));r=json.loads(wb(alone,'inspect',f,rc=2));assert why in r['message'],(name,why,r)
   wb(alone,'save-as',f,'never.ruaw',rc=2);assert not (alone/'never.ruaw').exists();wb(alone,'run',f,'never-results',rc=2);assert not (alone/'never-results').exists();neg[case+':'+name]=why
  for k in ('review-decisions','review-receipt'):refusal('missing-'+k,header,{i:j for i,j in a.items() if i!=k},'C25_REVIEW_FORMAT')
  refusal('both-removed',header,{i:j for i,j in a.items() if not i.startswith('review-')},'C25_REVIEW_FORMAT')
  refusal('v1-hidden-evidence','ruat-workbench 1',a,'C25_REVIEW_FORMAT')
  refusal('stale-audit',header,{**a,'model':original.replace(b'Synthetic test role',b'Imposter')},'C25_REVIEW_REPLAY')
  refusal('changed-stored-evidence',header,{**a,'model':original.replace(b'Actual subject ',b'Missing subject ')},'C25_REVIEW_REPLAY')
  refusal('cross-receipt',header,{**a,'review-receipt':(base/other/'receipt.json').read_bytes()},'C25_REVIEW_RECEIPT')
  refusal('cross-decisions',header,{**a,'review-decisions':(base/other/'decisions.tsv').read_bytes()},'C24_REVIEW_TARGET')
  refusal('cross-both',header,{**a,'review-decisions':(base/other/'decisions.tsv').read_bytes(),'review-receipt':(base/other/'receipt.json').read_bytes()},'C24_REVIEW_TARGET')
  rr=(t/'receipt.json').read_bytes();refusal('altered-receipt',header,{**a,'review-receipt':rr.replace(b'false',b'true')},'C25_REVIEW_RECEIPT')
  refusal('changed-source',header,{**a,'model':original.replace(b'Dataset ',b'Changed ')},'C24_REVIEW_TARGET')
  refusal('changed-conditions',header,{**a,'model':original.replace(b' at ',b' from ')},'C24_REVIEW_TARGET')
  mp=a['model'].replace(b'Filter@8',b'Filter@9').replace(b'Filter\t8',b'Filter\t9');refusal('target-not-selected',header,{**a,'model':mp},'C25_REVIEW_SCOPE')
  alt=models[other].read_bytes()
  refusal('replaced-model',header,{**a,'model':alt},'C24_REVIEW_TARGET')
  dec=a['review-decisions'];refusal('duplicate',header,{**a,'review-decisions':dec+dec.split(b'\n',1)[1]},'C25_REVIEW_STATE')
  refusal('v2-not-a-graph',header,{**a,'model':(base.parents[2]/'projects/minimal.graph').read_bytes()},'C25_REVIEW_SCOPE')
  body=original.replace(b'\treviewed\t',b'\tpending\t').replace(b'\tSynthetic test role\tActual subject '+case.encode(),b'\t\t')
  refusal('not-reviewed',header,{**a,'model':body},'C25_REVIEW_STATE')
  slim=dec.splitlines()[1].split(b'\t');loc=b'record\tdecision\treviewer\tevidence\n'+b'\t'.join((slim[0],*slim[2:]))+b'\n'
  refusal('unbound-decisions',header,{**a,'review-decisions':loc},'expected record')
  refusal('unaudited-missing-ref',header,{**a,'model':original.replace(b'\tSynthetic test role\tActual subject '+case.encode(),b'\t\t')},'C25_REVIEW_STATE')
  refusal('pretty-not-native',header,{**a,'review-receipt':json.dumps(json.loads(rr),indent=2).encode()},'C25_REVIEW_RECEIPT')
  # Reordering framed assets and one CRLF record separator in the JSON file does not change the meaning.
  reshaped=alone/'reframed.ruaw';reshaped.write_bytes(pack(header,{**dict(reversed(list(a.items()))),'review-receipt':rr.rstrip(b'\n')+b'\r\n'}));assert json.loads(wb(alone,'review-check',reshaped,want))==matched
  sentinel=alone/'keep';sentinel.write_bytes(b'do not overwrite'); wb(alone,'detach-review',q,sentinel,rc=2);assert sentinel.read_bytes()==b'do not overwrite' and q.read_bytes()==raw
  # A retained receipt pins its covered database subject, not every unreviewed engineering input.
  if case=='intended':
   changed_supply=original.replace(b'input=Supply@2',b'input=Supply@3').replace(b'Supply\t2\t5\tV',b'Supply\t3\t6\tV')
   u=alone/'different-supply.ruaw';u.write_bytes(pack(header,{**a,'model':changed_supply}));assert json.loads(wb(alone,'review-check',u,want))['covered_records']==1
   assert json.loads(wb(alone,'run',u,rc=1))['point_checks']=='fail'
  copy=alone/'comment.ruaw';wb(alone,'save-edit',q,copy,body=original+b'\n# author note\n');assert json.loads(wb(alone,'review-check',copy,want))['covered_records']==1
  wb(alone,'save-edit',q,'attempt.ruaw','--detach-reference',body=mp,rc=2);assert not (alone/'attempt.ruaw').exists()
  dest=out/case;dest.mkdir();(dest/'carried.ruaw').write_bytes(raw);(dest/'independent-native.json').write_bytes(want.read_bytes());(dest/'review-check.json').write_text(json.dumps(matched,indent=2)+'\n');(dest/'waveforms.csv').write_bytes((alone/'run/waveforms.csv').read_bytes())
  summary[case]={'coverage':[1,2],'sha256':hashlib.sha256(raw).hexdigest(),'samples':len(values),'max_V_A':mx,'point':report['point_checks'],'independent_wave_reference':report['reference']['status']}
 # A true two-row strict batch recreated from two pending subjects, both frozen into the selected, accepted engineering database.
 (d/'two-pending').write_bytes((base/'intended/pending.tsv').read_bytes().replace(b'V\tdemo\tIdeal source',b'V\tpending\tIdeal source'));ticket=json.loads(run(d,['db','inspect','two-pending','Supply@2','--review-target']));d2=(base/'intended/decisions.tsv').read_bytes()+f"Supply@2\t{ticket['target_sha256_v1']}\treviewed\tSeparate reviewer\tSecond synthetic source\n".encode();(d/'two-decisions').write_bytes(d2)
 rec=run(d,['db','review','two-pending','two-decisions','two-final','--require-pin']);(d/'two-receipt').write_bytes(rec);run(d,['pack','two-final',base.parent/'g3_unified_engineering/model.ruat','two-model','input=Supply@2','board=Filter@8']);wb(d,'pack','two-model','two.ruaw','--review-decisions','two-decisions','--review-receipt','two-receipt','--reference','reference','--evidence','evidence')
 cov=json.loads(wb(d,'review-check','two.ruaw','two-receipt'));assert cov['covered_records']==cov['selected_records']==2 and len(cov['receipt']['targets'])==2
 wb(d,'detach-review','two.ruaw','two-v1');r1=json.loads(wb(d,'run','two.ruaw'));r2=json.loads(wb(d,'run','two-v1'));assert r1==r2 and r1['reference']['status']=='pass'
 (d/'two-with-note').write_bytes((d/'two-model').read_bytes()+b'\n# no numerical change\n');wb(d,'save-edit','two.ruaw','two-edited','--detach-reference',body=(d/'two-with-note').read_bytes());assert json.loads(wb(d,'review-check','two-edited','two-receipt'))['covered_records']==2 and json.loads(wb(d,'run','two-edited'))['reference']['status']=='unchecked'
 (out/'two.ruaw').write_bytes((d/'two.ruaw').read_bytes());(out/'two-native.json').write_bytes(rec)
(out/'summary.json').write_text(json.dumps({'case':summary,'refusals':neg,'multi_selected_coverage':[2,2],'wave_reference_does_not_detach_review_coverage':True,'unchanged_covered_row_accepts_another_uncovered_supply_and_numeric_verdict_fails':True},indent=2)+'\n');print(json.dumps({'cases':summary,'refusals':len(neg),'multi_selected':[2,2]}))
