"""From ONE copied archive and outside pins: native unpack, reconstruct and compare."""
from pathlib import Path
import hashlib,json,shutil,subprocess,sys,tempfile,zlib
bin=Path(sys.argv[1]).resolve(); fixtures=Path(sys.argv[2]).resolve();out=Path(sys.argv[3]).resolve();out.mkdir(parents=True)
pins=json.loads((fixtures/'references/pins.json').read_text()); old=json.loads((fixtures/'checked/summary.json').read_text());outcomes={};negative={};h=lambda b: hashlib.sha256(b).hexdigest()
def parse(b):
 hd,b=b.split(b'\n',1);a={}
 while b!=b'end\n':
  l,x=b.split(b'\n',1);k,n,c=l.split();n=int(n);d=x[:n];assert x[n:n+1]==b'\n' and int(c,16)==zlib.crc32(d);a[k.decode()]=d;b=x[n+1:]
 return hd,a
def encode(hd,f):
 return hd+b'\n'+b''.join(f'{k} {len(v)} {zlib.crc32(v):08x}\n'.encode()+v+b'\n' for k,v in f.items())+b'end\n'
def action(d,suffix,args,code):
 r=subprocess.run([bin,'workbench','physical-project-'+suffix,*args],cwd=d,capture_output=True);assert r.returncode==code,(suffix,r.returncode,code,(r.stdout+r.stderr)[:210]);return r
def ext(d,container,role,filename,rid,rp,k):
 args=[container,role,filename,rid]+([rp] if rp is not None else []);return action(d,'feedback-extract',args,k)
R=['source-project','selection','workspace','native-run-metadata','locked-plant','physical-database','native-physics','physical-bindings','native-controller','closed-loop-bindings','sealed-result','independent-reference','original-reference','reference-waves','reference-evidence']
for name,expected0 in [*[(k,0) for k in pins],('known-failure',1)]:
 refkey='switched' if expected0 else name;rid=pins[refkey]['result_id'];rf=pins[refkey]['reference_sha256'] if not expected0 else old['guards']['mismatch']['alternate_pin']
 original=fixtures/'checked'/name/'check.ruac' if not expected0 else fixtures/'checked/numerical-fail.ruac'
 dest=out/name;dest.mkdir()
 with tempfile.TemporaryDirectory() as td:
  d=Path(td);pack=d/'handoff';shutil.copyfile(original,pack);assert len(list(d.iterdir()))==1
  # An independently read framing table is evidence of byte identity, not an input to any RUAT command.
  hd,outer=parse(original.read_bytes());sealed=outer['sealed-result'];_,rs=parse(sealed);_,v2=parse(rs['result-v2']);_,fp=parse(v2['source-project']);_,ph=parse(fp['locked-plant']);_,ref=parse(outer['independent-reference'])
  want={'source-project':v2['source-project'],'selection':v2['selection'],'workspace':v2['result-workspace'],'native-run-metadata':v2['native-run'],'locked-plant':fp['locked-plant'],'physical-database':ph['locked-database'],'native-physics':ph['native-physics'],'physical-bindings':ph['mixed-bindings'],'native-controller':fp['native-controller'],'closed-loop-bindings':fp['closed-loop-bindings'],'sealed-result':sealed,'independent-reference':outer['independent-reference'],'original-reference':ref['original-reference'],'reference-waves':ref['reference-waves'],'reference-evidence':ref['evidence']}
  for role in R:
   result=ext(d,pack,role,role,rid,rf,expected0);assert not result.stdout and (d/role).read_bytes()==want[role] and not result.stderr
  assert sealed==(fixtures/'originals'/(refkey+'.ruaf')).read_bytes()
  if not expected0:assert (d/'independent-reference').read_bytes()==(fixtures/'references'/(refkey+'.ruaref')).read_bytes() and h(want['original-reference'])==pins[refkey]['original_sha256']
  pack.unlink()
  action(d,'pack-mixed',['physical-database','native-physics','physical-bindings','packed-plant'],0)
  action(d,'feedback-pack',['packed-plant','native-controller','closed-loop-bindings','rebuilt-source'],0)
  action(d,'feedback-seal',['rebuilt-source','selection','rebuilt-sealed'],3)
  action(d,'feedback-compare',['rebuilt-sealed',rid,'independent-reference',rf,'rebuilt-comparison'],expected0)
  for a,b in [('packed-plant','locked-plant'),('rebuilt-source','source-project'),('rebuilt-sealed','sealed-result')]:assert (d/a).read_bytes()==(d/b).read_bytes()
  assert (d/'rebuilt-comparison').read_bytes()==original.read_bytes()
  for role in R[:10]:
   ext(d,'rebuilt-sealed',role,'from-result-'+role,rid,None,3);assert (d/('from-result-'+role)).read_bytes()==want[role]
  rp=action(d,'feedback-comparison-report',['rebuilt-comparison',rid,rf],expected0).stdout;assert rp==outer['comparison-audit']+b'\n'
  (dest/'rebuild-report.json').write_bytes(rp)
  outcomes[name]={'compared_file_sha256':h(original.read_bytes()),'reconstructed_root_sha256':h((d/'rebuilt-comparison').read_bytes()),'sealed_id':rid,'external_reference_sha256':rf,'exit':expected0,'sources':{r:h(want[r]) for r in R}}
  if name=='linear':
   def refuse(label,container,role,rpin,refpin,needle):
    before=set(d.iterdir());q=ext(d,container,role,'rejected',rpin,refpin,2);msg=q.stderr.decode().strip();assert needle in msg and not (d/'rejected').exists() and before==set(d.iterdir()),(label,msg);negative[label]=msg
   refuse('unknown-role','rebuilt-comparison','unknown',rid,rf,'C21_ROLE')
   refuse('path-not-role','rebuilt-comparison','../selection',rid,rf,'C21_ROLE')
   refuse('wrong-result-id','rebuilt-comparison','physical-database','0'*64,rf,'C19_PIN')
   refuse('wrong-reference-id','rebuilt-comparison','original-reference',rid,'0'*64,'C20_REFERENCE_PIN')
   refuse('unsealed-reference-role','rebuilt-sealed','independent-reference',rid,None,'C21_ROLE')
   refuse('missing-comparison-reference-pin','rebuilt-comparison','selection',rid,None,'C18_FORMAT')
   refuse('extra-source-pin','rebuilt-sealed','selection',rid,rf,'C20_FORMAT')
   (d/'old').write_bytes(rs['result-v2']);refuse('old-v2-without-sealed-identity','old','source-project',rid,None,'C19_LEGACY')
   (d/'changed').write_bytes(encode(hd,{**outer,'comparison-audit':outer['comparison-audit'].replace(b'"pass"',b'"fail"',1)}));refuse('saved-false-verdict','changed','physical-database',rid,rf,'C20_AUDIT')
   refuse('absent-input','absent','physical-database',rid,rf,'No such file')
   (d/'existing').write_bytes(b'original caller text');rr=ext(d,'rebuilt-comparison','workspace','existing',rid,rf,2);assert b'destination exists' in rr.stderr and (d/'existing').read_bytes()==b'original caller text';negative['existing-output-preserved']=rr.stderr.decode().strip()
(out/'summary.json').write_text(json.dumps({'cases':outcomes,'refusals':negative},indent=2)+'\n');print(json.dumps({'cases':len(outcomes),'source_checks':sum(len(v['sources'])+10 for v in outcomes.values()),'refusals':len(negative)}))
