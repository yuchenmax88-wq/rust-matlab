"""Independent external test oracle; never called by viewer."""
import argparse, hashlib, json, struct
from pathlib import Path
def bits(x):return int(x,16) if x is not None else 0
def val(p):return struct.unpack('>d',bits(p['bits']).to_bytes(8,'big'))[0]
def cl(p):return int(p['method']=='event')
def mid(p):return ['initial','be','bdf2','event'].index(p['method'])
def words(x):return [x&((1<<64)-1),x>>64]
def opt(x):return [int(x is not None),x or 0]
def owners(x):return sum(x,[])
def ids(x,labels):return labels.split().index(x)+1 if x is not None else 0
def strings(x):return list(map(str,x))
def reps(ps,shift):
 bins={}
 for p in ps:bins.setdefault((p['ordinal']>>shift,cl(p)),[]).append(p)
 keep={}
 for g in bins.values():
  for p in (g[0],g[-1],min(g,key=val),max(g,key=val)):keep[p['ordinal']]=p
 return [keep[k] for k in sorted(keep)]
def proof(p):
 g,c,f,d=(p[k] for k in ('gauge','canonical','terminal_factor','directions'))
 return [1,ids(g['outcome'],'referenced floating'),g['ground_root'],g['open_devices'],*words(g['authorized']),c['nnz'],*c['ptr_owner'],*c['row_owner'],*c['value_owner'],*words(c['prepaid']),ids(f['rank'],'numerical_only proven_non_singular'),*owners(f['factor_owner_ids']),*words(f['prepaid']),*words(f['authorized']),*words(d['factor_prepaid']),*words(d['solve_prepaid']),*words(d['solver_prepaid']),int(d['last_completed'] is not None)]
def point(p):
 b=p['before'];base=[p['ordinal'],bits(p['time_bits']),p['index'],int(p['unit']=='A'),bits(p['bits']),mid(p),p['lineage'],*opt(p['predecessor']),*opt(p['older_lineage']),*p['x_owner_id'],int(p['h_bits'] is not None),bits(p['h_bits']),*owners(p['drive_owner_ids']),int(b is not None)]
 base+= [b['ordinal'],bits(b['time_bits']),bits(b['bits']),b['lineage'],mid(b),*b['x_owner_id'],*owners(b['drive_owner_ids'])] if b else [0]*13
 return [strings(base),strings(proof(p['proof'])),strings(proof(b['proof']) if b else [0]*31)]
def policy(h):
 p=h['linear_policy'];c,t,s=p['correction'],p['terminal'],p['solve']
 f=lambda a:[ids(a['profile'],'ordinary_f64 certified_pivots'),ids(a['scaling'],'none exact_power_of_two_rows'),a['fill_slots']]
 return [1,*f(c),ids(s['audit'],'rounded_componentwise exact_componentwise'),bits(s['relative_tolerance_bits']),*f(t)]
def prefix(f):
 if f is None:return [0]*33
 g,c,t,d=(f[k] for k in ('gauge','canonical','terminal_factor','directions'))
 a=[1,*opt(f['attempted_ordinal']),int(g is not None)]
 a+= [ids(g['outcome'],'referenced floating'),g['ground_root'],*opt(g.get('node')),g.get('component_root',0),g['open_devices'],*words(g['authorized'])] if g else [0]*8
 a+=[int(c is not None)]
 a+= [c['nnz'],*c['ptr_owner'],*c['row_owner'],*c['value_owner'],*words(c['prepaid'])] if c else [0]*9
 a+=[int(t is not None),ids(t['rank'],'numerical_only proven_non_singular') if t else 0,int(d is not None)]
 a+= [*words(d['factor_prepaid']),*words(d['solve_prepaid']),int(d['solver_prepaid'] is not None),*words(d['solver_prepaid'] or 0),int(d['last_completed'] is not None)] if d else [0]*8
 assert len(a)==33
 return a
def active(f):
 if f is None:return [0]*6
 return [1,*opt(f['attempted_ordinal']),ids(f['lane'],'none lower policy direction diagnostic'),ids(f['cause']['kind'] if f['cause'] else None,'policy canonical negative_rhs factor solve original_audit ledger invariant gauge floating'),int(f['active_direction'] is not None)]
LU_STAGE='Bind Validate Metadata Admit Allocate Initialize ScaleScan ScaleRow Ingest PivotStart PivotScan PivotRecord EliminateScan Multiplier MapRow UpdateVisit UpdateValue InsertFill Finalize Forward Backward AuditPlan AuditRows ScratchRelease Seal Prepare Commit'
LU_CODE='ForeignContext WrongJob WrongSource Shape Capacity Overflow InvalidTolerance NonFinite NumericalPivotUnavailable SingularZeroColumn UnprovenPivot NumericArithmetic ScaleArithmetic FillLimit AuditArithmetic ResidualRejected Invariant'
def detail(f):
 a=[0]*77
 if not f or not f['cause']:return a
 c=f['cause'];kind=c['kind'];a[0]=1
 if kind=='floating':a[1]=12;return a
 if kind=='invariant':a[1]=11;return a
 assert kind in ('factor','solve'),c
 e=c['error'];v=e['cause'];a[1]=ids(v['kind'],'policy input numeric ledger native defect residual arithmetic rowunit representation invariant floating')
 a[2]=ids(e['operation'],'factor solve');a[3]=1;a[4]=ids(e['stage'],LU_STAGE)
 for i,k in enumerate(('row','column','slot','index')):a[12+2*i:14+2*i]=opt(e['site'][k])
 if v['kind'] in ('input','numeric'):
  a[5]=4;a[6]=ids(v['code'],LU_CODE);a[34:36]=[int(v['raw_word'] is not None),bits(v['raw_word'])]
  for k,i in [('need',36),('cap',39)]:
   x=v.get(k);a[i:i+3]=[int(x is not None),*words(x or 0)]
  if v.get('bound_bits') is not None:a[48]=1;a[49:51]=[bits(x) for x in v['bound_bits']]
 elif v['kind']=='residual':
  r=v['evidence'];a[51:53]=[1,bits(v['tolerance_bits'])]
  if r['kind']=='exact':
   a[48]=3
   for k,i in [('lower',55),('upper',60)]:a[i:i+5]=[x%2**64 for x in r[k]]
  else:a[48]=2;a[53:55]=[r['row'],bits(r['ratio_bits'])]
 else:raise AssertionError(v)
 a[42:48]=[1,*words(e['prepaid']),1,*words(e['authorized'])]
 return a
def case(path,index,budget):
 h=None;s=None;pr=None;sel=None;points=[];shift=0;prefixes=[];pre=act=None;failure=None;count=0;off=0;callbacks=0
 hash=hashlib.sha256()
 for raw in path.open('rb'):
  hash.update(raw);off+=len(raw);count+=1;f=json.loads(raw);assert f['schema']==8;k=f['kind']
  callbacks+=k!='observations'
  if k=='header':h=f
  elif k=='state_begin':s=f;pr=sel=None
  elif k=='linear_proof':pr=f
  elif k=='observations':
   for q in f['values']:
    if q['index']==index:sel=q
  elif k=='state_end':
   assert sel and pr and s['ordinal']==len(points)
   p={**s,**sel,'proof':pr,'before':None}
   if cl(p):
    b=points[-1];assert b['ordinal']+1==p['ordinal'] and b['time_bits']==p['time_bits'] and b['lineage']==p['predecessor'] and b['drive_owner_ids']!=p['drive_owner_ids']
    p['before']={k:v for k,v in b.items() if k!='before'}
   points.append(p)
   while len(reps(points,shift))>budget:shift+=1
   retained=reps(points,shift)
   prefixes.append({'offset':off,'shift':shift,'points':[point(p) for p in retained]})
  elif k=='linear_failure_prefix':pre=f
  elif k=='linear_failure_active':act=f
  elif k=='failure':failure=f
  elif k=='end':e=f
 assert h and e
 # Independent exact voltage-current oracle for real long input.
 if path.stem=='general_long':
  v=[[2,3,1,4,2,4,1,3]*3+[2],[3,1,5,2,5,2,3,1]*3+[3]]
  assert len(points)==49 and sum(map(cl,points))==24
  for i,p in enumerate(points):
   k=i//2;t=(i+1)//2;v0=v[k%2][t]
   assert val(p)==(v0 if index==0 else -(1-k%2)*v0),p
   assert p['proof']['gauge']['open_devices']==k%2
 return dict(name=path.stem,index=index,budget=budget,bytes=off,sha256=hash.hexdigest(),status=1 if e['outcome']=='complete' else 3,policy=strings(policy(h)),prefixes=prefixes,points=prefixes[-1]['points'] if prefixes else [],failure_prefix=strings(prefix(pre)),failure_active=strings(active(act)),failure_detail=strings(detail(act)),failure_meta=failure,active_meta=act,frames=count,callbacks=callbacks,proof_frames=len(points),delivered=len(points),events=sum(map(cl,points)),shift=shift)
if __name__=='__main__':
 a=argparse.ArgumentParser();a.add_argument('fixtures',type=Path);a.add_argument('out',type=Path);a.add_argument('--long',type=Path);a.add_argument('--full',type=Path);args=a.parse_args()
 cases=[]
 for f in sorted(args.fixtures.glob('*.ndjson')):
  if not f.stat().st_size or f.name.startswith('legacy'):continue
  h=json.loads(f.open('rb').readline())
  for i in sorted({h['observe_start'],h['observe_start']+h['observe_count']-1}):cases.append(case(f,i,8))
 if args.long:
  for i in (0,1):
   for budget in (8,9,16,49):cases.append(case(args.long,i,budget))
  assert any(p[0][21]=='1' and p[0][22] not in [q[0][0] for q in c['points']] for c in cases if c['name']=='general_long' for p in c['points'])
 if args.full:
  for i in (0,50000,99999):cases.append(case(args.full,i,8))
 args.out.write_text(json.dumps(cases,separators=(',',':'))+'\n')
 print('Independent expected cases',len(cases))
