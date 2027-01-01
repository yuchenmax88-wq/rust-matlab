#!/usr/bin/env python3
"""Independent prerecorded schema8 admission oracle, using only genuine parent bytes.
No product imports, no extraction or full-scale DOM; parent V mathematical scorer
was preregistered before producer implementation. This pass adds temporal identity
and diagnostic proof checks before the decoder is implemented.
"""
import argparse,hashlib,importlib.util,json,math,struct,tarfile
from fractions import Fraction
from pathlib import Path
HERE=Path(__file__).resolve().parent
SHA='5ade1fa4911e42ee3cf79d50c9d052dc7ace79b07ea2dbeb2ee9e1e50dfbf048'
def digest(f):
 h=hashlib.sha256()
 for b in iter(lambda:f.read(65536),b''):h.update(b)
 return h.hexdigest()
def read_manifest(p):return dict((line.split()[1],line.split()[0]) for line in p.read_text().splitlines())
def load_prior_score(source):
 file=source/'validation/native-text-general-timed-plan-observation-v/score.py'
 spec=importlib.util.spec_from_file_location('independent_parent_v_score',file)
 o=importlib.util.module_from_spec(spec);spec.loader.exec_module(o);return o
def case_info(name,source,score):
 v=source/'validation/native-text-general-timed-plan-v/fixtures'
 own=source/'validation/native-text-general-timed-plan-observation-v/fixtures'
 if name.startswith('coupled-'):
  profile='certified-pivots' if 'certified-pivots' in name else 'ordinary-f64'
  scaling='exact-power-of-two-rows' if 'exact-power-of-two-rows' in name else 'none'
  audit='rounded-componentwise' if 'rounded-componentwise' in name else 'exact-componentwise'
  signed='signed-zero-policy' in name
  case='coupled';start,count=(1,1) if signed else (0,2);policy=score.policy(4,4,profile,scaling,audit,'-0' if signed else '0');length=(v/'coupled.txt').stat().st_size
 elif name.startswith('scale-'):
  case='scale';_,start,count=name.removesuffix('.ndjson').split('-');start=int(start);count=int(count);policy=score.policy(299998,299998);length=20573709
 else:
  case,start,count=name.removesuffix('.ndjson').split('-');start=int(start);count=int(count)
  caps={'floating':(1,1),'singular':(1,1),'uncertified':(4,4),'event_fill':(9,10),'exact_solve_refusal':(1,1),'exterior':(1,1),'unproven':(4,4),'event_fill_control':(10,10)}
  policy=score.policy(*caps[case]);length=(own/(('event_fill' if case=='event_fill_control' else case)+'.txt')).stat().st_size
 return case,start,count,policy,length
class TarMember:
 def __init__(self,t,m):self.t=t;self.m=m
 def open(self,mode):assert mode=='rb';return self.t.extractfile(self.m)
def ratio(q):
 row,a,b,ae,be=q
 if a==0:return Fraction(0)
 assert b!=0 and abs(ae-be)<10000 # actual finite corpus only, arbitrary-exponent negative tests separate
 return Fraction(a,b)*Fraction(2)**(ae-be)
def floatbits(s):return struct.unpack('>d',bytes.fromhex(s))[0]
def check_temporal(m,case,t):
 result=dict(proofs=0,directions=0,rhs_to_x_reuse=0,solve_to_terminal_reuse=0,fail=None)
 b=None;prefix=None;policy=None;last_state=None
 for line in t.extractfile(m):
  d=json.loads(line);kind=d['kind']
  if kind=='header':policy=d['linear_policy']
  elif kind=='state_begin':b=d
  elif kind=='linear_proof':
   result['proofs']+=1
   f=d['terminal_factor'];c=d['canonical'];D=d['directions'];L=D['last_completed']
   assert f['source_owners']==[c['ptr_owner'],c['row_owner'],c['value_owner']]
   assert D['factor_prepaid']+D['solve_prepaid']==D['solver_prepaid']
   if L is None:assert D['factor_prepaid']==D['solve_prepaid']==0;continue
   result['directions']+=1
   # Distinct generations of actual recycled ephemeral storage, not blanket slot distinctness.
   assert L['rhs_owner'][0]==b['x_owner_id'][0] and L['rhs_owner'][1]<b['x_owner_id'][1]
   result['rhs_to_x_reuse']+=1
   assert L['solve']['output_owner'][0]==f['factor_owner_ids'][0][0] and L['solve']['output_owner'][1]<f['factor_owner_ids'][0][1]
   result['solve_to_terminal_reuse']+=1
   z=L['canonical']['nnz'];n=f['pivots'];assert L['original_audit']['authorized']==40*n+256*z
   a=L['solve']['audit'];tol=Fraction(floatbits(policy['solve']['relative_tolerance_bits']))
   if a['kind']=='exact':assert ratio(a['lower'])<=ratio(a['upper'])<=tol
   else:assert Fraction(floatbits(a['ratio_bits']))<=tol
  elif kind=='state_end':last_state=b
  elif kind=='linear_failure_prefix':prefix=d
  elif kind=='linear_failure_active':
   assert prefix is not None;assert prefix['attempted_ordinal']==d['attempted_ordinal']==last_state['ordinal']+1
   lane=d['lane'];result['fail']=lane
   a=d['active_direction'];c=d['cause']
   if case=='floating':assert lane=='diagnostic' and prefix['gauge']['outcome']=='floating' and c=={'kind':'floating'}
   elif case=='singular':assert lane=='diagnostic' and prefix['canonical']['nnz']==0 and c['error']['cause']['code']=='SingularZeroColumn'
   elif case=='uncertified':
    x=c['error'];assert lane=='diagnostic' and x['stage']=='PivotScan' and x['cause']['code']=='UnprovenPivot'
    lo,hi=map(floatbits,x['cause']['bound_bits']);assert lo<0<hi and x['site']['column']==1
   elif case=='event_fill':
    x=c['error'];assert lane=='direction' and x['stage']=='InsertFill' and x['cause']['need']==10 and x['cause']['cap']==9 and x['site']['slot']==9
    assert a['factor'] is None and a['solve'] is None and a['original_audit'] is None
   elif case=='exact_solve_refusal':
    x=c['error'];e=x['cause']['evidence'];assert lane=='direction' and x['stage']=='AuditRows' and e['lower'][0]==e['upper'][0]==x['site']['row']==0
    t=Fraction(1,2**55-1);assert 0<ratio(e['lower'])<=t<=ratio(e['upper'])
    assert a['factor'] is not None and a['solve'] is None and a['original_audit'] is None
   elif case=='exterior':assert lane=='lower' and c is None and a is None and prefix['directions']['last_completed'] is None
 return result
def main():
 p=argparse.ArgumentParser();p.add_argument('archive',type=Path);p.add_argument('--source',type=Path,required=True);a=p.parse_args()
 with a.archive.open('rb') as f:assert digest(f)==SHA
 old=a.source/'validation/native-text-general-timed-plan-observation-v/ACTUAL-RAW-SHA256SUMS'
 expected=read_manifest(old);assert expected==read_manifest(HERE/'ACTUAL-PARENT-RAW-SHA256SUMS') and len(expected)==92
 score=load_prior_score(a.source)
 out=[];tot=[0,0,0,0]
 with tarfile.open(a.archive,'r:gz') as t:
  files={Path(m.name).name:m for m in t.getmembers() if m.isfile()}
  assert set(files)==set(expected)
  for name,m in files.items():
   with t.extractfile(m) as f:assert digest(f)==expected[name],name
   local=HERE/'fixtures'/name
   if name.endswith('.ndjson') and name!='scale-0-100000.ndjson':
    with local.open('rb') as f:assert digest(f)==expected[name]
  for name in sorted(files):
   m=files[name]
   if not name.endswith('.ndjson') or not m.size or name.startswith('legacy-'):continue
   case,start,count,policy,size=case_info(name,a.source,score)
   got=score.score(TarMember(t,m),case,start,count,policy,size)
   assert got['sha256']==expected[name]
   extra=check_temporal(m,case,t)
   for k,field in enumerate(['proofs','directions','rhs_to_x_reuse','solve_to_terminal_reuse']):tot[k]+=extra[field]
   out.append(dict(name=name,**got,**extra))
   if name=='scale-0-100000.ndjson':assert got['observations']==400000 and got['frames']==12514
 assert tot==[92,23,23,23],tot
 print(json.dumps(dict(schema8_streams=len(out),total_proofs=tot[0],corrected_directions=tot[1],rhs_slot_reuses=tot[2],solve_slot_reuses=tot[3],all_92_raw_hashes_verified=True,cases=out),indent=2))
if __name__=='__main__':main()
