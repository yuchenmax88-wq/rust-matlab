"""Independent standard library capture of actual prior producer bytes. No decoder output."""
from pathlib import Path
from fractions import Fraction as F
import json,struct,math
D=Path(__file__).parent/'fixtures'; out=[]
def fmt(v):return str(v).lower() if isinstance(v,bool) else str(v)
def opt(v,f=fmt):return 'None' if v is None else 'Some('+f(v)+')'
def bits(v):return str(int(v,16))
def owner(v):return f'Owner{{slot:{v[0]},generation:{v[1]}}}'
def owners(v):return '['+','.join(map(owner,v))+']'
def pack(ty,fields):return ty+'{'+','.join(k+':'+v for k,v in fields.items())+'}'
def select(v):return pack('ScheduleSelection',{k:bits(x) if k=='target_time_bits' else work(x) if k=='work' else fmt(x) for k,x in v.items()})
def roster(v):return pack('RosterSelection',{k:owners(x) if k=='right_drive_owner_ids' else work(x) if k=='work' else fmt(x) for k,x in v.items()})
def work(v):return pack('Work',{k:fmt(x)for k,x in v.items()})
def enum(ty,x):return ty+'::'+''.join(y.title() for y in x.split('_'))
def method(ty,x):return ty+'::'+{'initial':'Initial','be':'BackwardEuler','bdf2':'Bdf2','event':'Event'}[x]
def raw_object(line,k):
 i=line.index('"'+k+'":')+len(k)+3;_,n=json.JSONDecoder().raw_decode(line[i:]);return 'r#"'+line[i:i+n]+'"#'
def header(v):
 f={k:owners(x) if k.endswith('_owner_ids') else opt(x,owner) if k=='branch_kind_owner_id' else bits(x) if k=='initial_time_bits' else fmt(x) for k,x in v.items() if k not in ['schema','kind','scope','format']};f['index']=fmt(v['observe_start']);f['unit']='Unit::Volt' if v['observe_start']<v['nodes'] else 'Unit::Ampere';return pack('Header',f)
def state(v):
 f={}
 for k,x in v.items():
  if k in ['schema','kind','time','observe_start','observe_count','nonlinear','physical']:continue
  if k in ['role','method']: f[k]=method(k.title(),x)
  elif k in ['sample','disposition']: f[k]=enum(k.title(),x.replace('-','_'))
  elif k=='time_bits':f[k]=bits(x)
  elif k=='h_bits':f[k]=opt(x,bits)
  elif k in ['predecessor','older_lineage']:f[k]=opt(x)
  elif k=='x_owner_id':f[k]=owner(x)
  elif k=='drive_owner_ids':f[k]=owners(x)
  elif k=='schedule_selection':f[k]=select(x)
  elif k=='roster_selection':f[k]=opt(x,roster)
  else:f[k]=fmt(x)
 return pack('State',f)
def sched_err(v):return pack('ScheduleError',{k:opt(x,bits if k=='target_time_bits' else work if k.endswith('_work') else fmt)for k,x in v.items()})
def failure(v):
 f={}
 for k,x in v.items():
  if k in ['schema','kind']:continue
  if k=='class':f[k]=enum('FailureClass',x)
  elif k=='cause':f[k]=enum('FailureCause',x)
  elif k=='code':f[k]=opt(x,lambda x:'FailureCode::'+x)
  elif k=='lower_stage':f[k]=opt(x,lambda x:enum('LowerStage',x))
  elif k=='schedule_selection':f[k]=opt(x,select)
  elif k=='roster_selection':f[k]=opt(x,roster)
  elif k=='lookup_active_work':f[k]=opt(x,work)
  elif k=='schedule_error':f[k]=opt(x,sched_err)
  elif k=='attempted_ordinal':f[k]=opt(x)
  else:f[k]=fmt(x)
 return pack('Failure',f)
def end(v):return pack('End',{k:enum('Outcome',x)if k=='outcome' else bits(x)if k=='time_bits'else fmt(x)for k,x in v.items()if k not in ['schema','kind','scope','lte','verified_external']})
def near(a,b):assert math.isfinite(a)and abs(a-float(b))<=64*2**-52*max(1,abs(float(b)))
for path in sorted(D.glob('*.ndjson')):
 name=path.stem;raw=path.read_bytes();lines=raw.decode().splitlines();objs=[json.loads(x)for x in lines];h=objs[0];ref=['Ref::Header('+header(h)+')'];cur=None;vals=[];count=0
 for line,v in zip(lines[1:],objs[1:]):
  k=v['kind']
  if k=='state_begin':
   cur=state(v);vals=[];ref.append('Ref::State('+cur+','+raw_object(line,'nonlinear')+','+raw_object(line,'physical')+')')
   if name in ('full','range','variable_bdf2','exterior'):
    s=([1,2,3,4,3,4,F(9,2),F(9,2)] if name=='variable_bdf2' else [1,2,3,4,3,4,5,5])[v['ordinal']];g=[1,1,F(1,2),F(1,2),1,1,1,1][v['ordinal']];p=2*g*(F(s+1)**2+F(s)**2);near(v['physical']['source_delivered_w'],p);near(v['physical']['resistor_absorbed_w'],p);near(v['physical']['capacitor_stored_j'],1)
  elif k=='observations':
   for x in v['values']:
    assert x['index']==h['observe_start']+len(vals);assert f'{struct.unpack(">Q",struct.pack(">d",x["value"]))[0]:016x}'==x['bits'];vals.append(bits(x['bits']))
  elif k=='state_end':assert len(vals)==h['observe_count'];ref.append('Ref::Point('+cur+',&['+','.join(vals)+'])');count+=1
  elif k=='failure':ref.append('Ref::Failure('+failure(v)+')')
  elif k=='end':assert v['accepted_prefix']==v['emitted_prefix']==count;ref.append('Ref::End('+end(v)+')')
 out.append('const '+name.upper()+': &[Ref]=&[\n'+',\n'.join(ref)+'\n];')
(Path(__file__).parent/'reference.rs').write_text('// Captured actual parent bytes with independent field mapping, not decoder output.\n'+'\n'.join(out)+'\n')
