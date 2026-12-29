#!/usr/bin/env python3
"""Black-box C2 independent fresh CLI reference runner, requires exact built candidate."""
import hashlib,json,struct,subprocess,sys,tempfile
from pathlib import Path
P=Path(__file__).resolve().parent
def sha(b):return hashlib.sha256(b).hexdigest()
def check(x,msg):assert x,msg
def bits(v):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(v)))[0]
def carrier(a,fmt=None):
 s=a['shape'];fmt=fmt or ('nvdense1' if len(s)==2 and all(s)else'nvarray1');h=(b'NVDENSE1'+struct.pack('<QQ',*s))if fmt=='nvdense1'else b'NVARRAY1'+bytes([len(s)])+bytes(7)+b''.join(struct.pack('<Q',x)for x in s)
 return h+b''.join(int(x,16).to_bytes(8,'little')for x in a['values'])
def rawvalue(a):return dict(kind='dense',dtype='f64',shape=a['shape'],encoding='ieee754-binary64-hex-word',bits=a['values'])
def obj(xs):
 d={}
 for k,v in xs:check(k not in d,('duplicate key',k));d[k]=v
 return d
def run(exe):
 cs=json.loads((P/'reference.json').read_bytes());fails=0
 with tempfile.TemporaryDirectory(prefix='nv-control-V-')as t:
  for c in cs:
   d=Path(t)/c['label'];d.mkdir();src=d/'program';src.write_bytes(c['source'].encode());flags=['calc',str(src)];ins=c['inputs'];a=c.get('expected');out=d/'out.nv';rawout=None
   if c.get('recipe'):
    n=c['recipe'];v=[((i%13)-6)*0.25 for i in range(n)];ins['A']=dict(shape=[n,1],values=list(map(bits,v)));a=dict(shape=[n,1],values=[bits(4*z)for z in v]);rawout=carrier(a)
   immutable={}
   for k,x in ins.items():
    path=d/(k+'.nv');raw=carrier(x)
    if (c['label'].startswith('known_preflight') or c.get('poison')) and k=='A':raw=raw[:24]+struct.pack('<Q',0x7ff0000000000000)+raw[32:]
    path.write_bytes(raw);immutable[path]=sha(raw);flags+=['--native-input',k+'='+str(path)]
   if c.get('result'):flags+=['--result',c['result']]
   cap=c.get('cap')or [1<<24,10**9,1<<24]
   if c.get('stream'):flags+=['--output',str(out),'--disk-bytes',str(len(rawout)),'--native-output-format','nvdense1']
   flags+=['--resident-bytes',str(cap[0]),'--work-credits',str(cap[1]),'--payload-bytes',str(cap[2])]
   if 'metadata_cap'in c:flags+=['--metadata-bytes',str(c['metadata_cap'])]
   before=set(d.iterdir());p=subprocess.run([str(exe),*flags],capture_output=True,timeout=90)
   try:
    good='error'not in c;check(p.returncode==(0 if good else 2),('exit',p.returncode,p.stdout[:500],p.stderr[:500]));check(not p.stderr,'stderr');check(p.stdout.endswith(b'\n') and len(p.stdout.splitlines())==1,'framing');g=json.loads(p.stdout,object_pairs_hook=obj);check(g['schema']==3 and g['scope']=='typed-calc-v1','schema')
    check(all(sha(p.read_bytes())==h for p,h in immutable.items()),'immutable input');check(src.read_bytes()==c['source'].encode(),'immutable source')
    if good:
     check(g['status']=='computed'and g['plan']=='native-control-v1'and g['profile']=='ordinary-f64-v1','header');check(g['source_sha256']==sha(src.read_bytes()),'source digest')
     expected=rawvalue(a)if rawout is None else dict(kind='dense',dtype='f64',shape=a['shape'],encoding='nvdense1-le-f64',bytes=len(rawout),sha256=sha(rawout))
     check(g['variables']==({k:rawvalue(v) for k,v in c['all'].items()} if 'all' in c else {c['result']:expected}),('raw output',expected,g['variables']));r=g['receipt'];check(r['control']==c['control'],('control',r['control'],c['control']));check(r['kernels_started']==c['kernels'] and r['scale_calls']==c.get('scale_calls',c['kernels']) and r.get('view_calls',0)==c.get('view_calls',0) and r.get('materialize_calls',0)==c.get('materialize_calls',0) and r['accepted_allocations']==c['alloc']and r['work_spent']==c['work'],('actual numeric receipt',r,c))
     check(r['payload_spent']==8*sum(len(v['values'])for v in ins.values())+(len(rawout)if rawout else 0),'payload');check(r['input_owners']==len(ins) and r['gemm_calls']==0,'initial root owners and no synthetic GEMM');check(r['resident_peak_bytes']==c['peak_actual'] and r['resident_peak_bytes']<=c['control']['resident_bound_bytes'],'actual exact-capacity owner peak and nominal proof');check(r['metadata_bytes']==c['context_metadata'],'program-only context table');check(r['program_metadata_bytes']==c['program_metadata'],'exact source quote');check(r['effective_metadata_bytes']==c['context_metadata']+c['program_metadata'],'effective quote');check(r['effective_metadata_bytes']<=c.get('metadata_cap',256<<20),'effective metadata cap');check(r['response_bound_bytes']==(3072 if rawout else 1536+sum(384+len(k)+19*len(v['values']) for k,v in c['all'].items()) if 'all' in c else 1536+384+len(c['result'])+19*len(a['values'])),'exact structured bound');check(len(p.stdout)<=r['response_bound_bytes']+1,'response bound')
     if rawout:check(out.read_bytes()==rawout,'raw carrier');check(set(d.iterdir())==before|{out},'temp residue')
     else:check(set(d.iterdir())==before,'unexpected file')
    else:
     check(g['status']=='error' and 'variables'not in g and 'receipt'not in g,'atomic refusal');check(set(d.iterdir())==before,'partial output')
     for k,v in c['error'].items():check(g.get(k)==v,('diagnostic',k,g,v))
    print(json.dumps(dict(label=c['label'],pass_=True,response_sha256=sha(p.stdout),response=g),sort_keys=True,separators=(',',':')),flush=True)
   except Exception as ex:
    fails+=1;print(json.dumps(dict(label=c['label'],pass_=False,error=str(ex),exit=p.returncode,stdout=p.stdout[:4000].decode('utf-8','replace'),stderr=p.stderr[:1000].decode('utf-8','replace')),sort_keys=True),flush=True)
 print(json.dumps(dict(total=len(cs),passed=len(cs)-fails,failed=fails),sort_keys=True));return bool(fails)
if __name__=='__main__':sys.exit(run(Path(sys.argv[1]).resolve()))
