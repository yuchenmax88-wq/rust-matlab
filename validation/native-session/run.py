#!/usr/bin/env python3
"""Independent actual multi-request native REPL state and cumulative resource oracle."""
from pathlib import Path
import hashlib,importlib.util,json,os,subprocess,sys,tempfile,re
P=Path(__file__).resolve().parent
sys.path.insert(0,str(P))
sp=importlib.util.spec_from_file_location('ref',P/'reference.py');ref=importlib.util.module_from_spec(sp);sp.loader.exec_module(ref)
def check(x,msg):assert x,msg
def obj(xs):
 d={}
 for k,v in xs:check(k not in d,('duplicate key',k));d[k]=v
 return d
def invalid(x):raise AssertionError(('invalid JSON',x))
def sha(b):return hashlib.sha256(b).hexdigest()
def linebytes(w,paths):
 if 'raw_hex'in w:return bytes.fromhex(w['raw_hex'])
 if w.get('oversized'):return b'A=1;'+b' '*(128*1024)
 return re.sub(r'@([a-z_]+)',lambda m:str(paths[m.group(1)]),w['line']).encode('utf-8')
def verify_desc(actual,want,owners):
 expected=dict(want)
 if 'owner_token'in expected:
  token=expected.pop('owner_token')
  oid=actual.get('owner');check(type(oid)is dict and oid.keys()=={'slot','generation'}and all(type(v)is int and v>=0 for v in oid.values()),('owner descriptor',oid))
  if token in owners:check(owners[token]==oid,('owner alias',token,owners[token],oid))
  else:
   check(oid not in owners.values(),('distinct live/new owner',token,oid));owners[token]=oid
  expected['owner']=oid
 check(actual==expected,('value descriptor',actual,expected))
def check_success(g,w,raw,owners,counters,caps):
 check(g.keys()==({'schema','status','scope','profile','plan','layout','source_sha256','variables','receipt','budget'}if w['kind']=='budget'else {'schema','status','scope','profile','plan','layout','source_sha256','variables','receipt'}),('success fields',g.keys()))
 for k,v in [('schema',3),('status','computed'),('scope','typed-calc-v1'),('profile','ordinary-f64-v1'),('plan','native-repl-v1'),('layout','column-major'),('source_sha256',sha(raw))]:check(g.get(k)==v,('header',k,g.get(k),v))
 check(g['variables'].keys()==w['variables'].keys(),'binding keys')
 for n,a in g['variables'].items():verify_desc(a,w['variables'][n],owners)
 rr=g['receipt'];expected_keys={'kernels_started','scale_calls','gemm_calls','view_calls','materialize_calls','dynamic_index_calls','dynamic_selector_reads','input_owners','accepted_allocations','operation_accepted_allocations','resident_peak_bytes','committed_bytes_precommit','live_owners_precommit','work_spent','payload_spent','operation_work_spent','operation_payload_spent','metadata_bytes','program_metadata_bytes','effective_metadata_bytes','response_bound_bytes'}
 if w['kind']=='save':expected_keys|={'output_bytes','disk_reserved_bytes','temporary_cleanup_pending'}
 check(rr.keys()==expected_keys,('receipt keys',rr.keys(),expected_keys))
 for k in ('dynamic_index_calls','dynamic_selector_reads'):check(type(rr[k])is int and rr[k]==0,('no dynamic indexing',k,rr[k]))
 for k,v in w['op'].items():check(type(rr[k])is type(v)and rr[k]==v,('operation receipt',k,rr[k],v))
 for name,op in [('work_spent','operation_work_spent'),('payload_spent','operation_payload_spent'),('accepted_allocations','operation_accepted_allocations')]:
  counters[name]+=w['op'][op]
 # A preceding numerical failure may have spent actual credits; frozen :budget
 # supplies independently expected irrevocable totals, never infer from product.
 if w['kind']=='budget':
  for k in counters: counters[k]=w['budget'][k]
 for k,v in counters.items():check(rr[k]==v,('cumulative receipt',k,rr[k],v))
 for k,v in [('response_bound_bytes',w['bound']),('committed_bytes_precommit',w['precommit']),('live_owners_precommit',w['live'])]:check(rr[k]==v,('receipt',k,rr[k],v))
 check(rr['resident_peak_bytes']>=rr['committed_bytes_precommit'] and rr['resident_peak_bytes']<=caps['resident'],'actual resident peak bounded')
 for k,v in [('metadata_bytes',w['metadata_context_expected']),('program_metadata_bytes',w['program_metadata_expected']),('effective_metadata_bytes',w['effective_metadata_expected'])]:check(rr[k]==v,('independent exact metadata',k,rr[k],v))
 check(rr['effective_metadata_bytes']<=caps['metadata'],'effective metadata cap')
 if w['kind']=='save':
  for k in ('output_bytes','disk_reserved_bytes','temporary_cleanup_pending'):check(rr[k]==w[k],('save receipt',k,rr,k))
 if w['kind']=='budget':
  b=g['budget'];keys={'resident_limit_bytes','work_limit_credits','payload_limit_bytes','disk_limit_bytes','owner_slots','metadata_limit_bytes','response_limit_bytes','committed_bytes','pending_bytes','peak_resident_bytes','work_spent','payload_spent','disk_reserved','metadata_bytes','workers_held','active_jobs','live_owners','retired_owners','live_reservations','live_pin_slots','allocator_attempts','allocator_returns','accepted_allocations','health'}
  check(b.keys()==keys,('budget keys',b.keys(),keys))
  expected=dict(w['budget'])
  expected.update(resident_limit_bytes=caps['resident'],work_limit_credits=caps['work'],payload_limit_bytes=caps['payload'],disk_limit_bytes=caps['disk'],owner_slots=caps['slots'],metadata_limit_bytes=caps['metadata'],response_limit_bytes=caps['response'],pending_bytes=0,disk_reserved=0,workers_held=0,active_jobs=0,live_reservations=0,live_pin_slots=0,health='ready')
  for k,v in expected.items():check(b[k]==v,('actual budget',k,b[k],v))
  check(b['allocator_attempts']>=b['allocator_returns']>=b['accepted_allocations'],'native count consistency')
  check(b['metadata_bytes']==rr['metadata_bytes'],'metadata consistency')
def main():
 exe=Path(sys.argv[1]).resolve();cs=json.loads((P/'reference.json').read_text());fails=0;records=0
 with tempfile.TemporaryDirectory(prefix='nv-session-V-')as tmp:
  for c in cs:
   d=Path(tmp)/c['label'];d.mkdir();paths={}
   # Unicode and interior spaces are literal path bytes, not shell quoting.
   for name in set(c['files'])|set(c['expected_files'])|{'blocked','saved'}:paths[name]=d/(name+' 测试 data.nv')
   initial={}
   for name,f in c['files'].items():
    raw=bytes.fromhex(f['raw_override'])if 'raw_override'in f else ref.carrier(f['array'],f['fmt']);paths[name].write_bytes(raw);initial[name]=sha(raw)
   cap=c['cap'];flags=['repl','--native-session']
   for key,flag in [('resident','--resident-bytes'),('work','--work-credits'),('payload','--payload-bytes'),('disk','--disk-bytes'),('slots','--owner-slots'),('metadata','--metadata-bytes'),('response','--response-bytes')]:
    if key=='work'and 'omit_work'in c['flags']:continue
    flags.extend([flag,str(cap[key])])
   if 'duplicate_resident'in c['flags']:flags.extend(['--resident-bytes',str(cap['resident'])])
   for n,k in c['startup']:flags.extend(['--native-input',n+'='+str(paths[k])])
   rawlines=[linebytes(w,paths)for w in c['records']]
   payload=b'\n \t\r\n'+b''.join(l+(b'\r\n'if i%2==0 else b'\n')for i,l in enumerate(rawlines))
   if c['quit']:payload+=b':quit\n:budget\n'
   p=subprocess.run([str(exe),*flags],input=payload,capture_output=True,timeout=90)
   try:
    check(p.returncode==c['exit'],('exit',p.returncode,c['exit'],p.stdout[:500],p.stderr[:500]));check(not p.stderr,'stderr')
    lines=p.stdout.splitlines();check(len(lines)==len(c['records']),('record count',len(lines),len(c['records']),p.stdout[:500]));check(p.stdout.endswith(b'\n'),'framing')
    owners={};counters=dict(work_spent=0,payload_spent=0,accepted_allocations=0)
    if c['exit']==0:
     for tag in set(k for _,k in c['startup']):
      n=len(c['files'][tag]['array']['bits']);counters['work_spent']+=3*n;counters['payload_spent']+=8*n;counters['accepted_allocations']+=1
    out=[]
    for i,(line,w,raw)in enumerate(zip(lines,c['records'],rawlines)):
     g=json.loads(line,object_pairs_hook=obj,parse_constant=invalid)
     try:
      if 'error'in w:
       check(g.get('schema')==3 and g.get('scope')=='typed-calc-v1'and g.get('status')=='error'and 'variables'not in g and 'receipt'not in g,'structured atomic error')
       for k,v in w['error'].items():check(type(g.get(k))is type(v)and g[k]==v,('diagnostic',k,g,v))
       if w['error']['stage']in ('admission','serialize','repl','cli','output') or w['error']['code']=='R_SOURCE':check(g.get('start')==0 and g.get('end')==0,'root diagnostic span')
      else:
       check_success(g,w,raw,owners,counters,cap);check(len(line)+1<=w['bound']+1,'response bound')
     except Exception as e:raise AssertionError(('record',i,w['line'],str(e)))from e
     out.append(g);records+=1
    check(all(sha(paths[n].read_bytes())==v for n,v in initial.items()),'immutable source/existing file')
    for name,f in c['expected_files'].items():check(paths[name].read_bytes()==ref.carrier(f['array'],f['fmt']),'actual output raw file')
    check(set(d.iterdir())=={paths[n]for n in set(initial)|set(c['expected_files'])},'no partial/temp/unexpected output')
    print(json.dumps(dict(label=c['label'],pass_=True,stdout_sha256=sha(p.stdout),responses=out),sort_keys=True,separators=(',',':')),flush=True)
   except Exception as e:
    fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(e),exit=p.returncode,stdout=p.stdout[:6000].decode('utf-8','replace'),stderr=p.stderr[:1000].decode('utf-8','replace')),sort_keys=True),flush=True)
 print(json.dumps(dict(total=len(cs),passed=len(cs)-fails,failed=fails,records=records),sort_keys=True),flush=True)
 return bool(fails)
if __name__=='__main__':sys.exit(main())
