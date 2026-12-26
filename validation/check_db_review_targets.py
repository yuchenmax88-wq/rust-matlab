"""Offline replay against actual db + workbench commands. All data are synthetic."""
from pathlib import Path
import csv,hashlib,json,subprocess,sys,tempfile
exe,base,gold,out=map(lambda x:Path(x).resolve(),sys.argv[1:]); out.mkdir(); oracle=json.loads(gold.read_text())
text_header='id\trevision\tvalue\tunit\treview\tsource\tconditions'
legacy='record\tdecision\treviewer\tevidence\n';strict='record\ttarget_sha256_v1\tdecision\treviewer\tevidence\n'
def call(d,args,code=0):
 p=subprocess.run([exe,*args],cwd=d,capture_output=True,timeout=30);assert p.returncode==code,(args,code,p.returncode,p.stderr[:240],p.stdout[:240]);return p.stdout
def pin(row):
 vals=row.split('\t');assert len(vals)==7 and vals[4]=='pending'
 return hashlib.sha256(b'ruat.database.pending-record.v1\0'+b''.join(len(i).to_bytes(8,'big')+i for i in (v.encode() for v in vals))).hexdigest()
def subject(d,p,k):return json.loads(call(d,['db','inspect',p,k,'--review-target']))
refusals={};actual={};pinned={}
with tempfile.TemporaryDirectory() as tmp:
 d=Path(tmp);a=(base/'intended/pending.tsv').read_text();b=(base/'other/pending.tsv').read_text();h,supply,row=a.splitlines();new=b.splitlines()[2];assert h==text_header
 (d/'A').write_text(a);(d/'B').write_text(b);assert (base/'intended/pending.tsv').read_text()==a
 def write(n,v):p=d/n;p.write_bytes(v) if isinstance(v,bytes) else p.write_text(v);return n
 def output(db,decision,dest):return json.loads(call(d,['db','review',db,decision,dest,'--require-pin']))
 def fail(name,db,dec,tag):
  orig=(d/db).read_bytes();res=subprocess.run([exe,'db','review',db,dec,'no-output','--require-pin'],cwd=d,capture_output=True)
  assert res.returncode==2 and not (d/'no-output').exists() and (d/db).read_bytes()==orig,(name,res);t=(res.stderr+res.stdout).decode();assert tag in t,(name,t,tag);refusals[name]=tag
 for label,db,R in [('intended','A',1000),('other','B',1500)]:
  r=(row if db=='A' else new); ticket=subject(d,db,'Filter@8');p=ticket['target_sha256_v1'];assert p==pin(r) and ticket['authored_value']==r.split('\t')[2] and ticket['subject']['conditions']==r.split('\t')[6] and ticket['reviewer_identity_verified'] is False
  reviewer,evidence='Synthetic test role','Actual subject '+label;dec=f'Filter@8\t{p}\treviewed\t{reviewer}\t{evidence}\n';decision=write('dec-'+db,strict+dec);result=output(db,decision,db+'-reviewed')
  assert result['review_target']=='matched-v1' and not result['reviewer_identity_verified'] and result['targets']==[{'record':'Filter@8','target_sha256_v1':p,'decision':'reviewed','reviewer':reviewer,'evidence':evidence}]
  run=call(d,['db','inspect',db+'-reviewed','Filter@8']);assert json.loads(run)['records'][0]['evidence']==evidence
  # The database format stays the same; the separate strict receipt records the method used, not an authenticated identity.
  ld=write('legacy-'+db,legacy+f'Filter@8\treviewed\t{reviewer}\t{evidence}\n');local=json.loads(call(d,['db','review',db,ld,db+'-unbound']));assert local=={'schema':1,'status':'ok','changed':1} and (d/(db+'-unbound')).read_bytes()==(d/(db+'-reviewed')).read_bytes()
  model=Path(__file__).resolve().parent/'fixtures/g3_unified_engineering/model.ruat'
  call(d,['pack',db+'-reviewed',model,db+'-model','input=Supply@2','board=Filter@8']);call(d,['workbench','pack',db+'-model',db+'-project'])
  q=json.loads(call(d,['workbench','run',db+'-project',db+'-run'],code=(0 if db=='A' else 1))); y=list(csv.DictReader((d/(db+'-run')/'waveforms.csv').open()));mx=[0.,0.]
  for z,(t,v,i) in zip(y,oracle['cases'][str(R)],strict=True):
   assert abs(float(t)-float(z['time_s']))<1e-18;mx=[max(mx[0],abs(float(v)-float(z['Vc_V']))),max(mx[1],abs(float(i)-float(z['I_A'])))]
  assert mx[0]<float(oracle['absV']) and mx[1]<float(oracle['absA'])
  dest=out/label;dest.mkdir();(dest/'inspection.json').write_text(json.dumps(ticket,ensure_ascii=False,indent=2)+'\n');(dest/'receipt.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
  for f,name in [(db,'pending.tsv'),(decision,'decision.tsv'),(db+'-reviewed','reviewed.tsv'),(db+'-project','project.ruaw'),(db+'-run/waveforms.csv','waveforms.csv')]: (dest/name).write_bytes((d/f).read_bytes())
  actual[label]={'target':p,'max_V_A':mx,'samples':len(y),'reference':q['reference']['status'],'point_checks':q['point_checks']};pinned[db]=(p,dec)
 pa,decA=pinned['A'];pb,decB=pinned['B'];assert pa!=pb
 fail('cross-project-key', 'B','dec-A','C24_REVIEW_TARGET');fail('reverse-cross-project-key','A','dec-B','C24_REVIEW_TARGET')
 for ix,chg in [('value','R=1001:ohm;C=1e-6:F'),('units','R=1:kohm;C=1e-6:F'),('unused','R=1000:ohm;C=1e-6:F;U=7:V'),('spelling','R=1000.0:ohm;C=1e-6:F'),('order','C=1e-6:F;R=1000:ohm')]:
  db=write('altered-'+ix,a.replace(row.split('\t')[2],chg));fail(ix,db,'dec-A','C24_REVIEW_TARGET')
 for key,old,val in [('source','Dataset A','Dataset B'),('conditions','Lab A at 20 C','Lab A at 25 C'),('unicode','Dataset A','合成 α'),('separator-placement','Dataset A\tLab A at 20 C','Dataset ALab\t A at 20 C')]:
  db=write('altered-'+key,a.replace(old,val));fail(key,db,'dec-A','C24_REVIEW_TARGET');rr=(d/db).read_text().splitlines()[2];assert subject(d,db,'Filter@8')['target_sha256_v1']==pin(rr)
 for key,old,val in [('id','Filter','PartX'),('revision','\t8\t','\t9\t')]:
  repl=row.replace(old,val);k=repl.split('\t')[0]+'@'+repl.split('\t')[1];db=write('changed-'+key,a.replace(row,repl));ds=write('decision-'+key,(strict+decA).replace('Filter@8',k));fail(key,db,ds,'C24_REVIEW_TARGET')
 fail('already-decided','A-reviewed','dec-A','not pending')
 fail('legacy-no-fallback','A','legacy-A','expected record');fail('duplicate-row','A',write('duplicate',strict+decA*2),'not pending')
 for label,wrong in [('empty',''),('short',pa[:-1]),('upper',pa.upper()),('nearby',pa[:-1]+'0'),('nonhex','x'*64)]:
  fail('pin-'+label,'A',write('pin-'+label,strict+decA.replace(pa,wrong)),'C24_REVIEW_TARGET')
 extra='Probe\t1\t2.50\tA\tpending\t备选 μ\t室温 20°C';ep=pin(extra);er=f'Probe@1\t{ep}\trejected\tRole 2\tNot for use\n';batch=write('batch',a+extra+'\n')
 mixed=write('mixed',strict+decA+'Probe@1\trejected\tRole 2\tWrong column count\n');fail('mixed-last-downgrade',batch,mixed,'five columns');fail('last-wrong-pin',batch,write('wrong-end',strict+decA+er.replace(ep,pa)),'C24_REVIEW_TARGET')
 fail('invalid-second-decision',batch,write('bad-choice',strict+decA+er.replace('rejected','unknown')),'invalid decision')
 both=output(batch,write('batch-dec',strict+decA+er),'batch-output');assert both['changed']==2 and [r['decision'] for r in both['targets']]==['reviewed','rejected']
 stored=json.loads(call(d,['db','inspect','batch-output','Probe@1']))['records'][0];assert stored['review']=='rejected' and stored['evidence']=='Not for use'
 call(d,['db','inspect','batch-output','Probe@1','--review-target'],2)
 # An unrelated row, row order, BOM, CRLF and optional empty audit fields are framing, not target identity.
 orig=subject(d,batch,'Filter@8');variant=write('frame',('\ufeff'+h+'\treviewer\tevidence\r\n'+extra+'\t\t\r\n'+row+'\t\t\r\n'+supply+'\t\t\r\n').encode());assert subject(d,variant,'Filter@8')==orig
 assert output(variant,'dec-A','frame-reviewed')['targets'][0]['target_sha256_v1']==pa
 # Recomputed correct B fingerprint intentionally accepts B. It demonstrates subject matching, not proof that a person authorized the action.
 forged=output('B',write('self-written',(strict+decA).replace(pa,pb)),'self-written-db');assert not forged['reviewer_identity_verified']
 (out/'batch-receipt.json').write_text(json.dumps(both,ensure_ascii=False,indent=2)+'\n')
sum0={'physical':actual,'strict_refusals':refusals,'independent_hash':'Python hashlib; length-framed exact UTF-8 bytes','batch_targets':len(both['targets']),'recomputed_target_authenticates_person':False};(out/'summary.json').write_text(json.dumps(sum0,indent=2)+'\n');print(json.dumps({'positive':actual,'refused':len(refusals),'batch':2}))
