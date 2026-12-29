#!/usr/bin/env python3
"""Independent persistent C2 transaction and capture accounting checks."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from run import *
def descriptor(g,a,token,ids,options):
 owner=g['owner'];check(owner.keys()=={'slot','generation'},'owner identity')
 if token in ids:check(ids[token]==owner,'same owner')
 else:check(owner not in ids.values(),'distinct owner');ids[token]=owner
 shape=a['shape'];n=len(a['values']);strides=([1,shape[0]] if len(shape)==2 else [1] if len(shape)==1 else [])
 check(g==dict(kind=options.get('kind','dense'),dtype='f64',shape=shape,encoding='native-array-descriptor-v1',logical_elements=n,backing_elements=n,backing_bytes=8*n,offset=options.get('offset',0),strides=options.get('strides',strides),canonical_owner=options.get('canonical_owner',True),owner=owner),('descriptor',g))
exe=Path(sys.argv[1]).resolve();cs=json.loads((P/'persistent.json').read_bytes());fails=0;records=0
with tempfile.TemporaryDirectory(prefix='nv-control-session-V-')as t:
 for c in cs:
  d=Path(t)/c['label'];d.mkdir();flags=['repl','--native-session','--resident-bytes','1024','--work-credits','100000','--payload-bytes','1024','--disk-bytes','0','--owner-slots','16','--metadata-bytes',str(c.get('metadata_cap',1048576)),'--response-bytes','2097152'];files={}
  for k,x in c['inputs'].items():
   p=d/(k+'.nv');p.write_bytes(carrier(x));files[p]=sha(p.read_bytes());flags+=['--native-input',k+'='+str(p)]
  lines=[w['line']for w in c['records']];p=subprocess.run([str(exe),*flags],input=('\n'.join(lines)+'\n:quit\n').encode(),capture_output=True,timeout=90)
  try:
   check(p.returncode==0 and not p.stderr,'process status');ls=p.stdout.splitlines();check(len(ls)==len(lines),'line count');ids={};responses=[]
   for w,raw in zip(c['records'],ls):
    g=json.loads(raw,object_pairs_hook=obj);check(g['schema']==3 and g['scope']=='typed-calc-v1','schema');responses.append(g)
    if 'error'in w:
     check(g['status']=='error'and 'variables'not in g and 'receipt'not in g,'atomic error')
     for k,v in w['error'].items():check(g.get(k)==v,('error',k,g,v))
     if w['error']['code']=='R_NATIVE_METADATA_LIMIT':check(g.get('start')==0 and g.get('end')==0,'metadata ROOT span')
     continue
    check(g['status']=='computed' and g['source_sha256']==sha(w['line'].encode()),'success framing');r=g['receipt'];check(r['metadata_bytes']==c['context_metadata'],'context metadata');check(r['program_metadata_bytes']==w['program_metadata'],'program metadata');check(r['effective_metadata_bytes']==c['context_metadata']+w['program_metadata'],'effective metadata');check(r['effective_metadata_bytes']<=c.get('metadata_cap',1048576),'metadata cap')
    if 'budget'in w:
     for k,v in w['budget'].items():check(g['budget'][k]==v,('budget',k,g['budget'],v))
     for k in ('pending_bytes','disk_reserved','active_jobs','live_reservations','live_pin_slots'):check(g['budget'][k]==0,('idle',k))
    elif w.get('clear'):check(g['variables']=={},'clear')
    else:
     check(g['variables'].keys()==w['variables'].keys(),'bindings')
     for k,v in w['variables'].items():
      if 'token'in v:descriptor(g['variables'][k],v['array'],v['token'],ids,v)
      else:check(g['variables'][k]==rawvalue(v),'get raw')
     for a,b in [('operation_work_spent','opwork'),('operation_accepted_allocations','alloc'),('committed_bytes_precommit','precommit'),('live_owners_precommit','owners'),('kernels_started','kernels')]:check(r[a]==w[b],('receipt',a,r[a],w[b]))
     if w['control'] is not None:
      check(g['plan']=='native-control-v1' and r['control']==w['control'],('control',g,w['control']));name=next(iter(w['variables']));check(r['response_bound_bytes']==4096+len(name),'structured descriptor bound')
     else:check(g['plan']=='native-repl-v1' and 'control'not in r,'noncontrol receipt')
   check(all(sha(p.read_bytes())==v for p,v in files.items())and set(d.iterdir())==set(files),'source files unchanged');records+=len(ls)
   print(json.dumps(dict(label=c['label'],pass_=True,responses=responses,stdout_sha256=sha(p.stdout)),sort_keys=True,separators=(',',':')),flush=True)
  except Exception as e:
   fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),stdout=p.stdout[:6000].decode('utf-8','replace'),stderr=p.stderr[:1000].decode('utf-8','replace')),sort_keys=True),flush=True)
print(json.dumps(dict(total=len(cs),passed=len(cs)-fails,failed=fails,records=records),sort_keys=True));sys.exit(bool(fails))
