"""Exercise four real runs and the standard independent hashlib checksum API.
RUAT PREVIOUS_RUAT DIR_WITH_PREVIOUS_4_V2_FILES NEW_OUTPUT
"""
from pathlib import Path
import binascii,hashlib,json,shutil,subprocess,sys,tempfile
exe,previous,pre,out=(Path(i).resolve() for i in sys.argv[1:]);out.mkdir();here=Path(__file__).resolve().parent/'fixtures'
files={'linear':('g3_result_identity',8),'diode':('g3_result_workspace',9),'scheduled':('g3_result_identity',10),'switched':('g3_result_workspace',11)}
const='ruat-integration-contract 1\nsolver native-unified-dense-be-zoh-1\nclock source-bound native-graph and MNA event order\nprojection native terminal points 1\nworkspace ruat-workspace 1\nreport ruat-native-result/1\n'.encode()
domain=b'RUAT-CONTENT-FIELD\0v1\0'
def tagged(k,v):
 h=hashlib.sha256();h.update(domain)
 for part in [k.encode(),v]:
  h.update(len(part).to_bytes(8,'big'))
  for at in range(0,len(part),61):h.update(part[at:at+61])
 return h.hexdigest()
def field(raw):
 h,raw=raw.split(b'\n',1);fields={}
 while raw!=b'end\n':
  hdr,raw=raw.split(b'\n',1);key,n,crc=hdr.split();n=int(n);v=raw[:n];assert f'{binascii.crc32(v):08x}'.encode()==crc and raw[n:n+1]==b'\n' and key not in fields;raw=raw[n+1:];fields[key.decode()]=v
 return h,fields
def frame(h,f):
 v=h+b'\n'
 for k,b in f.items():v+=f'{k} {len(b)} {binascii.crc32(b):08x}\n'.encode()+b+b'\n'
 return v+b'end\n'
def call(binary,op,args,rc):
 r=subprocess.run([binary,'workbench','physical-project-feedback-'+op,*args],capture_output=True,timeout=55);assert r.returncode==rc,(op,r.returncode,rc,r.stderr[:210],r.stdout[:150])
 if rc==2:assert r.stderr and not r.stdout
 return r
def mref(v2):
 _,rés=field(v2);_,source=field(rés['source-project']);_,plant=field(source['locked-plant'])
 data={'algorithm-contract':const,'status':b'complete; unchecked; exit=3; independent-reference=none\n','source-project':rés['source-project'],'locked-plant':source['locked-plant'],'physical-database':plant['locked-database'],'native-physics':plant['native-physics'],'physical-bindings':plant['mixed-bindings'],'graph':source['native-controller'],'feedback-bindings':source['closed-loop-bindings'],'selection':rés['selection'],'native-run':rés['native-run'],'workspace':rés['result-workspace'],'complete-v2-result':v2}
 m=b'ruat-result-content 1\nalgorithm SHA-256\n'
 for k,v in data.items():m+=f'{k} {len(v)} {tagged(k,v)}\n'.encode()
 key=tagged('manifest',m);return m+f'identity {key}\n'.encode(),key
bindings={};negative={}
with tempfile.TemporaryDirectory() as tmp:
 d=Path(tmp)
 for name,(kind,version) in files.items():
  f=here/kind;src=f/(name+'.ruaf');sel=f/(name+'.view');dir=out/name;dir.mkdir();v3=dir/'result.ruaf';v2=pre/(name+'.ruaf')
  call(exe,'seal',[src,sel,v3],3);h,outer=field(v3.read_bytes());assert h==b'ruat-sampled-feedback 3' and list(outer)==['result-v2','content-manifest'] and outer['result-v2']==v2.read_bytes()
  new=d/(name+'.v2');call(exe,'capture',[src,sel,new],3);assert new.read_bytes()==v2.read_bytes()
  m,pin=mref(v2.read_bytes());assert outer['content-manifest']==m
  (dir/'expected-content-id.txt').write_text(pin+'\n');(dir/'content-manifest.txt').write_bytes(m)
  identity=json.loads(call(exe,'id',[v3],3).stdout);assert identity['identity']==pin and not identity['author_authenticated'] and not identity['matches_supplied_pin'] and identity['numerical_status']=='unchecked'
  checked=json.loads(call(exe,'check-pin',[v3,pin],3).stdout);assert checked['identity']==pin and checked['matches_supplied_pin'] and not checked['author_authenticated']
  rr=call(exe,'report',[v3,pin],3).stdout
  assert rr==call(previous,'report',[v2],3).stdout==call(exe,'report',[new],3).stdout
  report=json.loads(rr);assert report['status']=='unchecked' and f'ruat-feedback-bindings {version}\n' in report['engine']['bindings'];(dir/'report.json').write_bytes(rr)
  for op,fn in [('workspace','workspace.ruws'),('waves','waves.csv')]:
   old=d/(name+fn);call(previous,op,[v2,old],3);dest=dir/fn;call(exe,op,[v3,dest,pin],3);assert old.read_bytes()==dest.read_bytes()
  copied=d/(name+'.copy');copied.write_bytes(frame(h,outer));assert copied.read_bytes()==v3.read_bytes() and json.loads(call(exe,'check-pin',[copied,pin],3).stdout)['matches_supplied_pin']
  assert 'C19_LEGACY' in call(exe,'id',[v2],2).stderr.decode() and 'C19_LEGACY' in call(exe,'check-pin',[v2,pin],2).stderr.decode()
  assert 'C18_FORMAT' in call(previous,'report',[v3],2).stderr.decode();assert call(exe,'id',[src],2).stderr
  bindings[name]=dict(binding=version,knots=report['preview']['samples'],channels=len(report['engine']['channels']),pinned_id=pin,legacy_sha=hashlib.sha256(v2.read_bytes()).hexdigest(),seal_sha=hashlib.sha256(v3.read_bytes()).hexdigest())
 def no(name,blob,pin,expect):
  test=d/'case.ruaf';dest=d/'absent';test.write_bytes(blob);before={x.name for x in d.iterdir()};r=call(exe,'workspace',[test,dest,pin],2);assert {x.name for x in d.iterdir()}==before and not dest.exists() and expect.encode() in r.stderr,(name,r.stderr);negative[name]=r.stderr.decode().strip()
 h,b=field((out/'linear/result.ruaf').read_bytes());q,b2=field((out/'scheduled/result.ruaf').read_bytes());pin=bindings['linear']['pinned_id']
 # Ordinary inconsistent pairings and independently re-authored sources; no
 # attempt to forge a SHA value, discover collisions or assess hash hardness.
 no('different-legitimate-v2',frame(h,{**b,'result-v2':b2['result-v2']}),pin,'C19_CONTENT')
 no('different-legitimate-manifest',frame(h,{**b,'content-manifest':b2['content-manifest']}),pin,'C19_CONTENT')
 no('short-manifest',frame(h,{**b,'content-manifest':b['content-manifest'][:-2]}),pin,'C19_CONTENT')
 rows=b['content-manifest'].splitlines(keepends=True);rows[2],rows[3]=rows[3],rows[2]
 no('reordered-records',frame(h,{**b,'content-manifest':b''.join(rows)}),pin,'C19_CONTENT')
 no('wrong-role',frame(h,{**b,'content-manifest':b['content-manifest'].replace(b'physical-database ',b'physical-bindings ',1)}),pin,'C19_CONTENT')
 no('wrong-length',frame(h,{**b,'content-manifest':b['content-manifest'].replace(b'algorithm-contract ',b'algorithm-contract 0',1)}),pin,'C19_CONTENT')
 legacy,assets=field(b['result-v2']);_,other=field(b2['result-v2'])
 for key in ['source-project','result-workspace','native-run','selection']:
  altered=frame(legacy,{**assets,key:other[key]});no('mismatched-'+key,frame(h,{**b,'result-v2':altered}),pin,'C19_CONTENT')
 no('wrong-pin',(out/'linear/result.ruaf').read_bytes(),bindings['diode']['pinned_id'],'C19_PIN')
 no('uppercase-pin',(out/'linear/result.ruaf').read_bytes(),pin.upper(),'C19_PIN')
 no('short-pin',(out/'linear/result.ruaf').read_bytes(),pin[1:],'C19_PIN')
 no('missing-content-field',frame(h,{'result-v2':b['result-v2']}),pin,'missing')
 no('legacy-is-not-pinned',b['result-v2'],pin,'C19_LEGACY')
 # New valid calculation with alternate alias: equality to its own expected
 # identity is not equality to the original identity, nor author authentication.
 authored=d/'alternate.view';authored.write_text((here/'g3_result_identity/linear.view').read_text().replace('capEnergy','Ecap'))
 alt=out/'alternate.ruaf';call(exe,'seal',[here/'g3_result_identity/linear.ruaf',authored,alt],3)
 alternate=json.loads(call(exe,'id',[alt],3).stdout);assert not alternate['author_authenticated'] and not alternate['matches_supplied_pin']
 alt_pin=mref(field(alt.read_bytes())[1]['result-v2'])[1];assert alternate['identity']==alt_pin and alt_pin!=pin
 assert json.loads(call(exe,'check-pin',[alt,alt_pin],3).stdout)['matches_supplied_pin']
 no('new-valid-not-old-pin',alt.read_bytes(),pin,'C19_PIN')
hist=dict(cases=bindings,checks=negative,alternate_id=alt_pin,no_authentication=True)
(out/'summary.json').write_text(json.dumps(hist,indent=2)+'\n');print(json.dumps(hist))
