"""File and desktop-session paths, old-numeric fixture, no external accounts or MATLAB."""
from pathlib import Path
import csv,hashlib,io,json,struct,subprocess,sys,tempfile
exe,inputs,gold,out=(Path(q).resolve() for q in sys.argv[1:]);oracle=json.loads(gold.read_text());out.mkdir()
fixtures=Path(__file__).resolve().parent/'fixtures';rc=fixtures/'g3_unified_engineering';h=lambda b:hashlib.sha256(b).hexdigest()
def fields(data):
 hdr,rest=data.split(b'\n',1);d={}
 while rest!=b'end\n':
  l,rest=rest.split(b'\n',1);k,n=l.split();n=int(n);v=rest[:n];assert rest[n:n+1]==b'\n';rest=rest[n+1:];d[k.decode()]=v
 return d
def fmt(f):return b'ruat-workbench 1\n'+b''.join(k.encode()+b' '+str(len(v)).encode()+b'\n'+v+b'\n' for k,v in f.items())+b'end\n'
def mutate(src,base,changes):
 lines=src.split(b'\n');ix=next(i for i,x in enumerate(lines) if x.startswith(base+b'\t'));cols=lines[ix].split(b'\t')
 for index,new in changes.items():cols[index]=new
 lines[ix]=b'\t'.join(cols);return b'\n'.join(lines)
def plain(d,*args,body=None,code=0):
 r=subprocess.run([exe,*args],cwd=d,input=body,capture_output=True,timeout=30); assert r.returncode==code,([str(x)[:50] for x in args],code,r.returncode,(r.stdout+r.stderr)[:300]);return r.stdout
def wb(d,*args,body=None,code=0):return plain(d,'workbench',*args,body=body,code=code)
def session(d,archive,source,verb,*args,code=0):
 return json.loads(wb(d,verb,*args,body=str(len(archive)).encode()+b'\n'+archive+source,code=code))
def dataset(src):
 b=src.split(b'\n[database]\n',1)[1];return b.split(b'\n[workspace]\n',1)[0].split(b'\n[model]\n',1)[0]+b'\n'
def checks(d,label,p,key,code):
 q=json.loads(wb(d,'run',p,label,code=code))
 y=list(csv.DictReader(io.StringIO((d/label/'waveforms.csv').read_text())))
 assert len(y)==501;mx=[0.,0.]
 for actual,(t,v,a) in zip(y,oracle['cases'][str(key)],strict=True):
  assert abs(float(t)-float(actual['time_s']))<1e-18
  mx=[max(mx[0],abs(float(v)-float(actual['Vc_V']))),max(mx[1],abs(float(a)-float(actual['I_A'])))]
 assert mx[0]<float(oracle['absV']) and mx[1]<float(oracle['absA'])
 return q,mx
summary={};bad={}
for mode in ['embedded','attached']:
 old=(inputs/mode/'handed.ruaw').read_bytes();roles=fields(old);model=roles['model'];pout=out/mode;pout.mkdir()
 with tempfile.TemporaryDirectory() as temp:
  d=Path(temp);p=d/'unchanged.ruaw';p.write_bytes(old)
  def deny(name,s,why,check=True,detach=True):
   flags=['--detach-reference'] if detach else []
   a=json.loads(wb(d,'save-edit',p,'no-output',*flags,body=s,code=2));assert why in a['message'],(name,a,why);assert not (d/'no-output').exists() and p.read_bytes()==old
   a=session(d,old,s,'session-edit','no-output',*flags,code=2);assert why in a['message'] and not (d/'no-output').exists()
   if check:
    diagnostic=session(d,old,s,'session-check',code=2);assert why in diagnostic['diagnostic']['message']
   bad[mode+':'+name]=why
  # Save As, identical edit with a detach flag, and source-only preview cannot remove old checks.
  wb(d,'save-as',p,'no-change');assert (d/'no-change').read_bytes()==old
  wb(d,'save-edit',p,'same-edit','--detach-reference',body=model);assert (d/'same-edit').read_bytes()==old
  for name,change in [('value',{2:b'R=1500:ohm;C=1e-6:F'}),('unit',{2:b'R=1:kohm;C=1e-6:F'}),('source',{5:b'different origin'}),('conditions',{6:b'different applicable environment'}),('reviewer',{7:b'another reviewer'}),('evidence',{8:b'unrelated check'}),('new-unused-field',{2:b'R=1000:ohm;C=1e-6:F;unused=12:V'}),('unchanged-float-different-authored-text',{2:b'R=1000.0:ohm;C=1e-6:F'}),('review',{4:b'pending',7:b'',8:b''})]:
   deny(name,mutate(model,b'Filter',change),'C23_LOCKED_REVISION')
  # New record is authored under a distinct version; generic source edit is not db review.
  moved=mutate(model,b'Filter',{1:b'8',2:b'R=1500:ohm;C=1e-6:F'}).replace(b'board=Filter@7',b'board=Filter@8')
  deny('copied-audit-new-key',moved,'C23_NEW_RECORD')
  changed=mutate(moved,b'Filter',{4:b'pending',5:b'Independent design run 8',6:b'ideal RC family, R=1500 ohm',7:b'',8:b''})
  junk=mutate(changed,b'Filter',{2:b'R=1500:ohm;C=1e-6:F;aux=5:V'})
  deny('same-device-id-incompatible-schema',junk,'C23_REVISION_SCHEMA')
  deny('do-not-implicitly-detach',changed,'explicitly detached',False,False)
  graph=(fixtures.parent.parent/'projects/minimal.graph').read_bytes()
  deny('locked-to-unversioned',graph,'C23_LOCKED_KIND')
  if mode=='embedded':
   part,tail=model.split(b'\n[workspace]\n');work,rest=tail.split(b'\n[model]\n')
   deny('remove-embedded-workspace',part+b'\n[model]\n'+rest,'C23_LOCKED_WORKSPACE')
   deny('change-embedded-history',model.replace(b'old_only=33;',b'old_only=34;'),'C23_LOCKED_WORKSPACE')
   deny('change-embedded-variable',model.replace(b'625.5',b'626.5'),'C23_LOCKED_WORKSPACE')
  else:
   snap=roles['workspace'];embedded=model.replace(b'\n[model]\n',b'\n[workspace]\n'+snap+b'[model]\n')
   deny('cannot-shadow-external-workspace',embedded,'already embedded')
  assert session(d,old,changed,'session-check')['status']=='ok'
  # Same saved records in reverse order and CRLF, same numerical and audit content.
  db=dataset(model);hdr,*rows=db.rstrip(b'\n').split(b'\n');reordered=model.replace(db,hdr+b'\n'+b'\n'.join(reversed(rows))+b'\n').replace(b'\n',b'\r\n')
  wb(d,'save-edit',p,'format-only','--detach-reference',body=reordered)
  wb(d,'save-edit',p,'revised.ruaw','--detach-reference',body=changed);session(d,old,changed,'session-edit','desktop.ruaw','--detach-reference');revised=(d/'revised.ruaw').read_bytes();assert revised==(d/'desktop.ruaw').read_bytes()
  revised_assets=fields(revised);assert 'reference' not in revised_assets and 'evidence' not in revised_assets
  if mode=='attached':assert revised_assets['workspace']==roles['workspace']
  assert plain(d,'resume',p)==plain(d,'resume','revised.ruaw');assert p.read_bytes()==old
  binding=json.loads(wb(d,'session-bindings','0',body=revised));fil=next(v for v in binding['items'] if v['input']=='board.R');supply=next(v for v in binding['items'] if v['input']=='input')
  assert fil['record']=='Filter@8' and fil['review']=='pending' and fil['reviewer'] is None and fil['review_evidence']=='not_reviewed' and supply['review']=='reviewed' and supply['record']=='Supply@2'
  o,m1=checks(d,'orig',p,1000,0);new,m2=checks(d,'new','revised.ruaw',1500,1);assert o['reference']['status']=='pass' and new['reference']['status']=='unchecked' and new['point_checks']=='fail'
  revised_no_point=b'\n'.join(line for line in changed.split(b'\n') if not line.startswith(b'check Vc 500 '));wb(d,'save-edit','revised.ruaw','unassessed.ruaw',body=revised_no_point)
  nn,_=checks(d,'unchecked','unassessed.ruaw',1500,3);assert nn['reference']['status']=='unchecked'
  # Already-held approved revs can be rebound, without rewriting their parsed data or their reviewer.
  shared=model.replace(b'board=Filter@7',b'board=Filter@7\nalternate=Filter@8')
  approved_row=next(line for line in moved.split(b'\n') if line.startswith(b'Filter\t8\t')).replace(b'analytic derivation Rev7',b'other synthetic Rev8 document')
  shared=shared.replace(hdr+b'\n',hdr+b'\n'+approved_row+b'\n').replace(b'use U input',b'use Alt alternate.R\nuse U input');mult=fmt({**roles,'model':shared})
  (d/'multiple').write_bytes(mult);swap=shared.replace(b'board=Filter@7\nalternate=Filter@8',b'board=Filter@8\nalternate=Filter@7')
  wb(d,'save-edit','multiple','rebound','--detach-reference',body=swap)
  bb=json.loads(wb(d,'session-bindings','0',body=(d/'rebound').read_bytes()));selected=next(v for v in bb['items'] if v['input']=='board.R');assert selected['review']=='reviewed' and selected['record']=='Filter@8'
  # Independently approved files remain valid; use explicit database decision/pack workflow.
  (d/'db').write_bytes(dataset(model));pending_row=next(x for x in changed.split(b'\n') if x.startswith(b'Filter\t8\t'));(d/'batch').write_bytes(hdr+b'\n'+pending_row+b'\n')
  plain(d,'db','import','db','batch','db2');(d/'decision').write_bytes(b'record\tdecision\treviewer\tevidence\nFilter@8\treviewed\tIndependent test role\tSynthetic revision 8 report\n');plain(d,'db','review','db2','decision','reviewed')
  plain(d,'pack','reviewed',rc/'model.ruat','approved','input=Supply@2','board=Filter@8');wb(d,'pack','approved','independent.ruaw')
  audit=json.loads(wb(d,'session-bindings','0',body=(d/'independent.ruaw').read_bytes()));a=next(v for v in audit['items'] if v['input']=='board.R');assert a['review']=='reviewed' and a['reviewer']=='Independent test role' and not a['identity_verified']
  assert p.read_bytes()==old
  for src,n in [(p,'original.ruaw'),(d/'revised.ruaw','pending.ruaw'),(d/'unassessed.ruaw','unchecked.ruaw'),(d/'independent.ruaw','reviewed-independent.ruaw'),(d/'new/waveforms.csv','pending-waveforms.csv'),(d/'orig/waveforms.csv','original-waveforms.csv')]: (pout/n).write_bytes(src.read_bytes())
  summary[mode]={'old_sha':h(old),'new_sha':h(revised),'original_oracle_max_V_A':m1,'pending_oracle_max_V_A':m2,'old_reference_status':o['reference']['status'],'edited_external_reference':new['reference']['status'],'preserved_old_point_check':new['point_checks'],'both_stale_checks_explicitly_removed_exit':3,'new_reviewer':fil['reviewer'],'independently_approved_reviewer':a['reviewer'],'already-held_other_revision':selected['record']}
(out/'summary.json').write_text(json.dumps({'scenarios':summary,'refusals':bad},indent=2)+'\n');print(json.dumps({'scenarios':summary,'rejected_cases':len(bad)}))
