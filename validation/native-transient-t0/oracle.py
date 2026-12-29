#!/usr/bin/env python3
"""Source-free exact Fraction oracle for four bounded unified-v2 RLC cases, public synthetic.

No product evaluator imported, no results used to derive expected values. For each
smooth step solve (a0 I - h M) x_n = h b - a1 x_prev - a2 x_old exactly.
At an ideal switch event reset history after solving the left limit and hold
storage at the right limit. Physical readings derived independently from the
authored topology. Actual checks intentionally use numerical tolerances rather
than old serialized bytes. Not a T1 validator.
"""
from fractions import Fraction as Q
from pathlib import Path
import csv,json,math,hashlib,subprocess,sys,tempfile
ZERO=Q(0);ONE=Q(1)
def matrix_solve(A,b):
 if len(b)==1:return [b[0]/A[0][0]]
 (a,b0),(c,d)=A;u,v=b;det=a*d-b0*c
 return [(d*u-b0*v)/det,(a*v-c*u)/det]
def piece(kind,closed=False):
 if kind=='RC':return [[-Q(1,2)]],[Q(2)]
 if kind=='RL':return [[-Q(2)]],[Q(4)]
 if kind=='LC':return [[ZERO,-ONE],[Q(1,2),ZERO]],[ZERO,ZERO]
 if kind=='RL_SWITCH':return ([[ZERO]],[ZERO]) if closed else ([[-Q(2)]],[Q(4)])
 raise ValueError(kind)
def readings(kind,x,closed=False):
 if kind=='RC':
  v=x[0];i=(4-v)/2
  return {'Drive':(Q(4),-i),'R':(4-v,i),'C':(v,i)},{'S':Q(4),'N':v},v*v/2
 if kind in ('RL','RL_SWITCH'):
  i=x[0];v=ZERO if closed else 4-2*i;j=(4-v)/2
  branches={'Drive':(Q(4),-j),'R':(4-v,j),'L':(v,i)}
  if kind=='RL_SWITCH':branches.update(Shunt=(v,j-i))
  return branches,{'S':Q(4),'N':v},i*i/2
 if kind=='LC':
  v,i=x
  return {'C':(v,-i),'L':(v,i)},{'N':v},v*v/2+i*i
 raise ValueError(kind)
def rational_output(c):
 kind=c['kind'];h=Q(c['h']);stop=Q(c['stop'])
 times={ZERO,stop};t=h
 while t<stop:times.add(t);t+=h
 events={Q(a):v for a,v in c.get('events',[])}
 times=sorted(times|events.keys());closed=False;x=list(map(Q,c['initial']))
 prevh=None;older=None;counts={'backward_euler_steps':0,'bdf2_steps':0,'switch_events':len(events),'switch_transitions':len(events)}
 out=[]
 def record(t):
  bs,ns,e=readings(kind,x,closed);assert sum(v*i for v,i in bs.values())==0
  return dict(time=str(t),state=list(map(str,x)),branches={k:list(map(str,z)) for k,z in bs.items()},nodes={k:str(v) for k,v in ns.items()},energy=str(e))
 out.append(record(ZERO))
 for t0,t in zip(times,times[1:]):
  d=t-t0;M,b=piece(kind,closed);r=d/prevh if prevh is not None else None
  if r is not None and Q(1,2)<=r<=Q(3,2):
   a0=(1+2*r)/(1+r);a1=-(1+r);a2=r*r/(1+r);counts['bdf2_steps']+=1
  else:a0,a1,a2=ONE,-ONE,ZERO;counts['backward_euler_steps']+=1
  A=[[(a0 if i==j else ZERO)-d*M[i][j] for j in range(len(x))] for i in range(len(x))]
  rhs=[d*b[i]-a1*x[i]-(a2*older[i] if older is not None else ZERO) for i in range(len(x))]
  y=matrix_solve(A,rhs)
  assert all(sum(k*z for k,z in zip(row,y))==v for row,v in zip(A,rhs))
  older,x=x,y;prevh=d
  if t in events:closed=events[t];prevh=None;older=None
  out.append(record(t))
 return dict(rows=out,counts=counts)
def deck(c):
 lines=['ruat-physics 2',f"time {float(Q(c['h']))} s {float(Q(c['stop']))} s",'ground G']
 if c['kind']=='LC':
  lines+=['node N','capacitor C N G 1 F 1 V','inductor L N G 2 H -0.5 A']
 else:
  lines+=['node S','node N','voltage Drive S G 4 V','resistor R S N 2 ohm']
  if c['kind']=='RC':lines+=['capacitor C N G 1 F 1 V']
  else:lines+=['inductor L N G 1 H -0.5 A']
  if c['kind']=='RL_SWITCH':lines+=['switch Shunt N G schedule open 0.3125 s closed 0.5 s open']
 return '\n'.join(lines)+'\n'
CASES=[
 {'label':'RC_half_endpoint_bdf','kind':'RC','h':'1/8','stop':'7/16','initial':['1']},
 {'label':'RL_quarter_endpoint_be','kind':'RL','h':'1/8','stop':'13/32','initial':['-1/2']},
 {'label':'LC_coupled_signed_storage','kind':'LC','h':'1/8','stop':'7/16','initial':['1','-1/2']},
 {'label':'RL_event_restart_both_switch_edges','kind':'RL_SWITCH','h':'1/8','stop':'13/16','initial':['-1/2'],'events':[('5/16',True),('1/2',False)]}
]
def build():
 for c in CASES:c['source']=deck(c);c['expected']=rational_output(c)
 return CASES
def near(actual,ref,tag,scale=1):
 v=float(Q(ref));a=float(actual);assert math.isfinite(a)
 # Fixed synthetic modest conditioning. 2e-11 absolute+relative is much
 # smaller than the BE/BDF2 mismatch and the intentionally visible event jump.
 assert abs(a-v)<=2e-11*max(abs(v),scale),(tag,a,v)
 return abs(a-v)
def run(exe):
 for c in build():
  with tempfile.TemporaryDirectory(prefix='T0-physical-oracle-') as tmp:
   d=Path(tmp);src=d/'case.physics';src.write_bytes(c['source'].encode());out=d/'out'
   p=subprocess.run([str(exe),'physics',str(src),str(out)],capture_output=True,timeout=60)
   assert p.returncode==3 and not p.stderr,(c['label'],p.returncode,p.stdout,p.stderr)
   j=json.loads((out/'result.json').read_bytes());assert json.loads(p.stdout)==j
   assert j['status']=='unchecked' and j['format']=='ruat-physics 2'
   for k,v in c['expected']['counts'].items():assert j['solver'][k]==v,(c['label'],k,j['solver'][k],v)
   actual={}
   for row in list(csv.reader((out/'audit.csv').read_text().splitlines()))[1:]:
    assert len(row)==12
    key=(Q(float(row[0])),row[1],row[2]);assert key not in actual;actual[key]=row
   keys=set();maxerr=0.;powererr=0.
   for e in c['expected']['rows']:
    t=Q(e['time']);power=0.
    for label,v in e['nodes'].items():
     k=(t,'node',label);keys.add(k);maxerr=max(maxerr,near(actual[k][6],v,k))
    for label,(v,i) in e['branches'].items():
     k=(t,'branch',label);keys.add(k);row=actual[k]
     maxerr=max(maxerr,near(row[6],v,k),near(row[8],i,k),near(row[11],Q(v)*Q(i),k))
     power+=float(row[11])
    powererr=max(powererr,abs(power));assert abs(power)<2e-10
   assert keys==actual.keys(),(c['label'],keys^actual.keys())
   near(j['initial_stored_energy_j'],c['expected']['rows'][0]['energy'],'initial storage')
   near(j['final_stored_energy_j'],c['expected']['rows'][-1]['energy'],'final storage')
   assert j['max_kcl_a']<2e-10 and j['max_abs_power_balance_w']<2e-10
   assert math.isfinite(j['max_abs_energy_defect_j']) # BE/BDF2 discretization may dissipate; no zero-energy-defect overclaim.
   print(json.dumps(dict(label=c['label'],pass_=True,rows=len(keys),max_abs_v_a_p=maxerr,max_abs_net_power_w=powererr,solver=j['solver'],artifacts={k:hashlib.sha256((out/k).read_bytes()).hexdigest() for k in ('result.json','audit.csv','waveforms.csv')}),sort_keys=True),flush=True)
if __name__=='__main__':
 if len(sys.argv)==1:print(json.dumps(build(),sort_keys=True,indent=2))
 else:run(Path(sys.argv[1]).resolve())
