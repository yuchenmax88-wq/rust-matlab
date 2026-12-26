"""Real native science stage/save/open boundary, independent of UI. Uses frozen synthetic engineering inputs."""
from pathlib import Path
import subprocess,json,hashlib,sys,tempfile
exe,old,eng,out=map(lambda p:Path(p).resolve(),sys.argv[1:]);out.mkdir()
def call(args,rc=0,data=None):
 r=subprocess.run([exe,'workbench',*args],input=data,capture_output=True,timeout=30);assert r.returncode==rc,(args,rc,r.returncode,r.stdout[:160],r.stderr[:160]);return r.stdout
def unpack(b):
 head,payload=b.split(b'\n\n',1);l=head.splitlines();a=int(l[1].split()[1]);b=int(l[2].split()[1]);assert a+b==len(payload);return l[0],payload[:a],payload[a:]
def outer(h,sc,e):return f'ruat-science-project {h}\nscience {len(sc)}\nengineering {len(e)}\n\n'.encode()+sc+e
h=lambda b:hashlib.sha256(b).hexdigest();cases={};guards={}
with tempfile.TemporaryDirectory() as t:
 d=Path(t);csv=d/'synthetic.csv';csv.write_bytes((old/'synthetic.csv').read_bytes())
 for k,f in [('capture',None),('old',old/'old.ruaw'),('intended',eng/'intended/carried.ruaw'),('other',eng/'other/carried.ruaw'),('two',eng/'two.ruaw')]:
  if f:p=d/(k+'.ruaw');p.write_bytes(f.read_bytes());opts=['--engineering',p]
  else:opts=[]
  staged=call(['science-project-stage',csv,'10','68','+08:00','degC','--include-original-selection','--gap','6','--range','0','100',*opts]);st,raw,preview=unpack(staged);assert st==b'ruat-science-stage 1';hd,cs,model=unpack(raw);v='1' if k in ('capture','old') else '2'
  assert hd==('ruat-science-project '+v).encode() and model==(f.read_bytes() if f else b'');assert preview==(old/'capture.preview').read_bytes()
  if v=='1':assert raw==(old/(k+'.rusp')).read_bytes()
  dest=d/(k+'.rusp');info=json.loads(call(['science-project-save',dest,'--confirm-original-selection'],0,raw));assert info['format']=='ruat-science-project '+v and dest.read_bytes()==raw
  opened=call(['science-project-open',dest]);assert opened==staged and call(['science-project-preview'],0,raw)==preview
  (out/(k+'.rusp')).write_bytes(raw);(out/(k+'.preview')).write_bytes(preview);cases[k]={'outer_version':v,'native_capture_bytes':len(cs),'science_sha':h(cs),'preview_sha':h(preview),'engineering_sha':h(model),'project_sha':h(raw)}
 def nope(name,bad,kind):
  target=d/(name+'.rusp');r=json.loads(call(['science-project-save',target,'--confirm-original-selection'],2,bad));assert kind in r['message'] and not target.exists(),(name,r);guards[name]=kind;(out/('bad-'+name+'.rusp')).write_bytes(bad)
 tagged,c,e=unpack((out/'intended.rusp').read_bytes());_,_,earlier=unpack((out/'old.rusp').read_bytes())
 nope('v1-carries-v2',outer(1,c,e),'C26_SCIENCE_PAIR');nope('v2-carries-v1',outer(2,c,earlier),'C26_SCIENCE_PAIR');nope('v2-missing-engine',outer(2,c,b''),'C26_SCIENCE_PAIR');nope('unknown-outer',outer(3,c,e),'VERSION');nope('unknown-inner',outer(2,c,e.replace(b'ruat-workbench 2',b'ruat-workbench 9',1)),'unsupported workbench');nope('stale-author',outer(2,c,e.replace(b'Dataset A',b'Dataset Z',1)),'C24_REVIEW_TARGET');nope('truncated',outer(2,c,e)[:-1],'FRAME');nope('trailing',outer(2,c,e)+b'x','FRAME');nope('nested-science-envelope',outer(2,c,outer(2,c,e)),'ENGINEERING')
 retained=d/'intended.rusp';before=retained.read_bytes();call(['science-project-save',retained,'--confirm-original-selection'],2,before);assert retained.read_bytes()==before
(out/'summary.json').write_text(json.dumps({'cases':cases,'refusals':guards,'v1_reproduced_exactly':True,'science_preview_identical_all_cases':True},indent=2)+'\n');print('5 native stage/save/open/preview pipelines; two legacy archives byte-identical;',len(guards),'invalid containers refused atomically')
