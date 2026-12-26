"""Verify C20 real comparison artifacts: CURRENT OLD_C19 SEALEDS REFCAPS NEW_OUT."""
import binascii,csv,hashlib,io,json,shutil,struct,subprocess,sys,tempfile
from pathlib import Path
from importlib.util import spec_from_file_location,module_from_spec
base=Path(__file__).resolve().parent; F=base/'fixtures/g3_comparison'
exe,old,actual,refs,out=(Path(x).resolve() for x in sys.argv[1:]);out.mkdir()
h=lambda v:hashlib.sha256(v).hexdigest()
pins=json.loads((F/'expected-pins.json').read_text());assert pins==json.loads((refs/'pins.json').read_text())
def run(b,cmd,args,code):
 r=subprocess.run([b,'workbench','physical-project-'+cmd,*map(str,args)],capture_output=True,timeout=80)
 assert r.returncode==code,(cmd,r.returncode,code,r.stderr[:380],r.stdout[:270])
 if code==2 and cmd.startswith('feedback-'):assert r.stderr and not r.stdout
 return r
def call(op,args,code):return run(exe,'feedback-'+op,args,code)
def field(raw):
 magic,raw=raw.split(b'\n',1);f={}
 while raw!=b'end\n':
  hdr,raw=raw.split(b'\n',1);key,n,crc=hdr.split();n=int(n);v=raw[:n];assert f'{binascii.crc32(v):08x}'.encode()==crc and raw[n]==10;raw=raw[n+1:];f[key.decode()]=v
 return magic,f
def frame(hd,f):
 s=hd+b'\n'
 for k,v in f.items():s+=f'{k} {len(v)} {binascii.crc32(v):08x}\n'.encode()+v+b'\n'
 return s+b'end\n'
def edit_csv(raw,mode):
 rows=list(csv.reader(io.StringIO(raw.decode())));idx=38
 if mode=='shift':rows[idx][0]=str(float(rows[idx][0])+1e-5)
 elif mode=='repeat':rows[idx][0]=rows[idx-1][0]
 elif mode=='short':rows.pop()
 elif mode=='unit':rows[0][1]=rows[0][1].rsplit('_',1)[0]+'_A'
 elif mode=='value':rows[idx][1]=str(float(rows[idx][1])+0.02)
 elif mode=='alias':rows[0][1]='another_V'
 elif mode=='nonfinite':rows[idx][1]='NaN'
 x=io.StringIO();csv.writer(x,lineterminator='\n').writerows(rows);return x.getvalue().encode()
summary={};negative={};misc={};two=[]
with tempfile.TemporaryDirectory() as t:
 temp=Path(t)
 for name,p in pins.items():
  fg=actual/name/'result.ruaf';rf=refs/(name+'.ruaref');rid,fr=p['result_id'],p['reference_sha256']
  parent=out/name;parent.mkdir();local=temp/name;local.mkdir();r=local/'result.ruaf';f=local/'reference.ruaref';shutil.copyfile(fg,r);shutil.copyfile(rf,f);pack=local/'new.ruac'
  assert call('compare',[r,rid,f,fr,pack],0).stdout==b'';check=parent/'check.ruac';pack.rename(check);shutil.rmtree(local)
  report=call('comparison-report',[check,rid,fr],0).stdout;(parent/'report.json').write_bytes(report);q=json.loads(report)
  assert q['numerical_comparison']=='pass' and q['original_simulation']=='unchecked' and q['original_exit']==3 and q['human_review']=='not_verified' and q['author_identity']=='not_authenticated'
  assert q['result_id']==rid and q['reference_sha256']==fr and q['original_reference_sha256']==p['original_sha256']
  assert q['reference']['evidence']['audit']=='not_verified' and q['reference']['evidence']['revision']==p['revision'] and q['reference']['evidence']['independence']=='declared_by_author'
  assert q['reference']['status']=='pass' and all(v['failures']==0 for v in q['reference']['channels'])
  # Numeric error per channel recalculated independently from actual and pinned
  # oracle projections; compare all named tolerance records and explicit knots.
  wave=parent/'waves.csv';call('comparison-waves',[check,rid,fr,wave],0);assert wave.read_bytes()==(actual/name/'waves.csv').read_bytes()
  assert run(old,'feedback-report',[fg],3).stdout==call('report',[fg,rid],3).stdout
  _,fld=field(rf.read_bytes());vv=list(csv.DictReader(io.StringIO(wave.read_text())));gold=list(csv.DictReader(io.StringIO(fld['reference-waves'].decode())));assert len(vv)==len(gold)
  m={}
  for c in q['reference']['channels']:
   key=c['name']+'_'+c['unit'];d=max(abs(float(x[key])-float(y[key])) for x,y in zip(vv,gold,strict=True));assert d==c['max_abs'] and c['samples']==len(vv) and c['rel_tol']==0 and c['abs_tol']=={'V':2e-10,'A':3e-10,'W':4e-10,'J':3e-12}[c['unit']];m[key]=d
  assert all(float(x['time_s'])==float(y['time_s']) for x,y in zip(vv,gold,strict=True))
  scatter=subprocess.run([exe,'scatter',wave,'comma','header','1','2','s','V'],capture_output=True);assert scatter.returncode==0;xy=json.loads(scatter.stdout)
  assert len(xy['points'])==len(vv) and all(b==struct.pack('>d',float(v['time_s'])).hex() and c==struct.pack('>d',float(v['cap_V'])).hex() for (_,b,c),v in zip(xy['points'],vv,strict=True))
  summary[name]=dict(rows=len(vv),channels=len(m),verified_values=len(vv)*len(m),max_abs=m,report_sha=h(report),portable_check_sha=h(check.read_bytes()),pin=fr,xy_points=len(vv));two.append((rid,fr))
 name='switched';fg=actual/name/'result.ruaf';rid,fr=pins[name]['result_id'],pins[name]['reference_sha256'];rf=refs/(name+'.ruaref');head,fields=field(rf.read_bytes());dest=temp/'no-output';candidate=temp/'alternate.ruaref'
 def invalid(label,op,args,needle):
  before=set(temp.iterdir());r=call(op,args,2);assert needle.encode() in r.stderr,(label,r.stderr);assert set(temp.iterdir())==before and not dest.exists();negative[label]=r.stderr.decode().strip()
 for mode,expected in [('shift','time axis mismatch'),('repeat','increasing sample times'),('short','time axis mismatch'),('unit','reference unit differs'),('alias','tolerance per channel'),('nonfinite','finite number')]:
  raw=frame(head,{**fields,'reference-waves':edit_csv(fields['reference-waves'],mode)});candidate.write_bytes(raw);invalid(mode,'compare',[fg,rid,candidate,h(raw),dest],expected)
 for label,k,sub,rep,error in [('reversed-terminals','selection',b'C1 A G V',b'C1 G A V','C20_DIRECTION'),('wrong-side','selection',b'cap after',b'cap before','C20_DIRECTION'),('wrong-role','selection',b'command after command',b'command after voltage','C20_DIRECTION'),('wrong-origin','original-reference',b'continuous_C1_V',b'continuous_F1_V','C20_ORIGIN'),('bad-result-link','origin',rid.encode(),two[0][0].encode(),'C20_ORIGIN'),('no-revision','evidence',b'revision ',b'old-version ','invalid reference evidence'),('missing-tolerance','evidence',b'tolerance cap 2e-10 0\n',b'','one tolerance per channel'),('duplicate-tolerance','evidence',b'tolerance cap 2e-10 0\n',b'tolerance cap 2e-10 0\ntolerance cap 2e-10 0\n','invalid reference evidence')]:
  changed=fields[k].replace(sub,rep,1);assert changed!=fields[k];raw=frame(head,{**fields,k:changed});candidate.write_bytes(raw);invalid(label,'compare',[fg,rid,candidate,h(raw),dest],error)
 invalid('wrong-result-pin','compare',[fg,two[0][0],rf,fr,dest],'C19_PIN')
 invalid('other-authored-reference','compare',[fg,rid,refs/'linear.ruaref',fr,dest],'C20_REFERENCE_PIN')
 invalid('correct-other-pin-wrong-result','compare',[fg,rid,refs/'linear.ruaref',two[0][1],dest],'C20_DIRECTION')
 # Clearly identified alternate hypothesis with one genuinely different input
 # point. Independent pin from the original does not admit this hypothesis.
 original=b'numerical mismatch fixture: correction +0.020 V at zero-based sample 37\n'
 varied=frame(head,{**fields,'original-reference':original,'origin':fields['origin'].replace(pins[name]['original_sha256'].encode(),h(original).encode()).replace(b'ruat-synthetic-BE-channels/1:switched',b'known-mismatch/1'),'evidence':fields['evidence'].replace(b'Independent Decimal engineering model:',b'Negative hypothesis with one deliberate mismatch:'),'reference-waves':edit_csv(fields['reference-waves'],'value')});candidate.write_bytes(varied);sp=h(varied)
 invalid('wrong-new-reference-pin','compare',[fg,rid,candidate,fr,dest],'C20_REFERENCE_PIN')
 bad=out/'numerical-fail.ruac';call('compare',[fg,rid,candidate,sp,bad],1);x=call('comparison-report',[bad,rid,sp],1).stdout;(out/'numerical-fail.json').write_bytes(x);wrong=json.loads(x)
 fail=[r for r in wrong['reference']['channels'] if r['failures']];assert len(fail)==1 and fail[0]['name']=='cap' and fail[0]['failures']==1 and fail[0]['first_failure']==37 and abs(fail[0]['max_abs']-.020)<2e-12
 assert wrong['original_simulation']=='unchecked' and wrong['human_review']=='not_verified'
 y=out/'fail-run-waves.csv';call('comparison-waves',[bad,rid,sp,y],1);assert y.read_bytes()==(actual/name/'waves.csv').read_bytes()
 misc['mismatch']=dict(channel='cap',index=37,actual_error=fail[0]['max_abs'],exit=1,alternate_pin=sp)
 # A legal alternate input whose output happens to agree still has a different pin.
 v=frame(head,{**fields,'evidence':fields['evidence'].replace(b'Independent Decimal',b'Separate authored Decimal')});candidate.write_bytes(v);alt=h(v)
 invalid('same-numbers-new-source-cannot-match-original-pin','compare',[fg,rid,candidate,fr,dest],'C20_REFERENCE_PIN')
 altfile=temp/'good-alternate';call('compare',[fg,rid,candidate,alt,altfile],0);Z=json.loads(call('comparison-report',[altfile,rid,alt],0).stdout);assert Z['human_review']=='not_verified' and Z['author_identity']=='not_authenticated' and Z['reference_sha256']!=fr
 checked=(out/name/'check.ruac').read_bytes();ch,cf=field(checked)
 for desc,key,new,err in [('saved-false-verdict','comparison-audit',cf['comparison-audit'].replace(b'"pass"',b'"fail"',1),'C20_AUDIT'),('swapped-nested-reference','independent-reference',(refs/'linear.ruaref').read_bytes(),'C20_REFERENCE_PIN')]:
  fault=temp/'bad-check';fault.write_bytes(frame(ch,{**cf,key:new}));invalid(desc,'comparison-waves',[fault,rid,fr,dest],err)
 invalid('absent-reference','compare',[fg,rid,temp/'missing',fr,dest],'No such file')
 guarded=temp/'guarded';guarded.write_text('untouched');er=call('compare',[fg,rid,rf,fr,guarded],2);assert guarded.read_text()=='untouched' and b'destination exists' in er.stderr
 # Real previously frozen nonlinear project invalid only at its third tick.
 spc=spec_from_file_location('c20_delayed',base/'fixtures/g3_diode_bank/circuits.py');mods=module_from_spec(spc);spc.loader.exec_module(mods)
 dr=temp/'late';dr.mkdir()
 for k,v in zip(('deck','db','map','g','b'),mods.delayed_domain_fault('0.0625'),strict=True):(dr/k).write_text(v)
 run(exe,'pack-mixed',[dr/'db',dr/'deck',dr/'map',dr/'p'],0);call('pack',[dr/'p',dr/'g',dr/'b',dr/'source'],0);(dr/'view').write_text('ruat-wave-selection 1\np after source-delivered - - - W\n')
 err=call('seal',[dr/'source',dr/'view',dr/'result'],2);assert b'P_SOLVE_' in err.stderr and not (dr/'result').exists()
 invalid('failed-native-run-no-comparison','compare',[dr/'result',rid,rf,fr,dest],'No such file')
data=dict(cases=summary,negative=negative,guards=misc);(out/'summary.json').write_text(json.dumps(data,indent=2)+'\n');print(json.dumps(data))
