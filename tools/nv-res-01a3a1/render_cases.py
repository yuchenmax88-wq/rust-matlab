import json, copy, sys
from pathlib import Path
d=json.load(open(sys.argv[1]))
def raw(s): return 'b"'+''.join(f'\\x{b:02x}' for b in s.encode('latin1'))+'"'
def opt(s,f):return 'None' if s is None else f'Some({f(s)})'
def dev(s):
    a,b=map(int,s.split(':')); return ((a&0xfff)<<8)|(b&0xff)|((b&~0xff)<<12)|((a&~0xfff)<<32)
def phase(f,ph):
    z=copy.deepcopy(d['baseline'])
    for p,k,a,v in f['mods']:
        if p not in ('both',ph):continue
        if a is None:z[k]=v
        elif a=='delete':z['nodes'].pop(k,None)
        elif a=='add':z['nodes'][k]=v
        elif a=='rename_prefix':
            z['nodes']={v+x[len(k):] if x==k or x.startswith(k+'/') else x:y for x,y in z['nodes'].items()}
        else:z['nodes'][k][a]=v
    return z
def node(p,n):
    kind='Directory' if n['kind']=='dir' else n['kind'].capitalize()
    return f'Node{{path:{raw(p)},meta:PathMeta{{dev:{dev(n["dev"])},ino:{n["ino"]},kind:PathKind::{kind}}},bytes:{opt(n.get("data"),raw)},meta_err:{opt(n.get("meta_error"),lambda x:"Reason::"+x)},read_err:{opt(n.get("read_error"),lambda x:"Reason::"+x)}}}'
def fact(value):
    tag,v=value
    if tag=='Known':return f'(Fact::Known({v}),Reason::Measured)'
    return f'(Fact::{tag},Reason::{v})'
def hin(v):return f'Fact::Known({v})' if isinstance(v,int) else 'Fact::Unknown'
def sample(p):
    return 'Snapshot{nodes:&['+','.join(node(k,v) for k,v in p['nodes'].items())+'],membership:'+raw(p['membership'])+',thread_membership:'+raw(p['thread_membership'])+',mountinfo:'+raw(p['mountinfo'])+',status:'+raw(p['thread_status'])+',hint:'+hin(p['hint'])+'}'
a=['static CASES:&[Case]=&[']
for f in d['fixtures']:
    e=f['expected']; h=e['hint']; eh='None' if h is None else 'Some('+('Fact::Known('+str(h[1])+')' if h[0]=='Known' else 'Fact::Unknown')+')'
    a.append('Case{name:'+json.dumps(f['name'])+',a:'+sample(phase(f,'A'))+',b:'+sample(phase(f,'B'))+',group:'+fact(e['group'])+',workers:'+fact(e['workers'])+',full:'+str(e['full']).lower()+',anc:'+str(e['ancestors'])+',hint:'+eh+'},')
a.append('];')
Path(sys.argv[2]).write_bytes(('\n'.join(a)+'\n').encode('utf-8'))
