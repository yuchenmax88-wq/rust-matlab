"""Independent exact authored Fraction/Decimal adaptive CLI scorer, no product imports."""
import argparse,json,hashlib,struct,subprocess,math
from fractions import Fraction as F
from pathlib import Path
P=Path(__file__).resolve().parent
REF=json.loads((P/'physical_reference.json').read_text())
POL=json.loads((P/'policies.json').read_text())
REL=F(64,2**52)
CAP=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','67108864','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576']
LARGE=['--resident-bytes','1073741824','--work-credits','100000000000','--payload-bytes','536870912','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','67108864','--response-bytes','268435456']
KEYS=['source_delivered_w','resistor_absorbed_w','capacitor_absorbed_w','inductor_absorbed_w','capacitor_stored_j','inductor_stored_j']
ENERGY=['source_work_j','resistor_work_j','capacitor_change_j','inductor_change_j','capacitor_be_damping_j','inductor_be_damping_j']
def bits(x):return struct.pack('>d',float(F(x))).hex()
def val(x):return struct.unpack('>d',bytes.fromhex(x))[0]
def close(a,b):
 a=F.from_float(float(a));b=F(b);assert abs(a-b)<=4*REL*abs(b),(a,b)
def physical(ph,r,mult=1):
 for k in KEYS:close(ph[k],F(r[k])*mult)
 loss=r.get('diode')
 if loss is None:assert 'diode' not in ph;d=0
 else:
  got=ph['diode'];assert list(got)==['device_count','absorbed_w','interval_work_j'] and got['device_count']==loss['device_count']*mult
  close(got['absorbed_w'],F(loss['absorbed_w'])*mult);d=got['absorbed_w'];assert d>=0
  if loss['interval_work_j'] is None:assert got['interval_work_j'] is None
  else:close(got['interval_work_j'],F(loss['interval_work_j'])*mult);assert got['interval_work_j']>=0
 assert abs(F(ph['power_balance_w']))<=REL*(sum(abs(F(ph[k])) for k in KEYS[:4])+abs(F(d)))
 assert all(0<=F(ph[k])<=REL for k in ('max_kcl_relative','max_voltage_source_relative','max_storage_relative'))
 e=ph['energy']
 if r['energy'] is None:assert e is None
 else:
  assert e['kind']=='be'
  for k in ENERGY:close(e[k],F(r['energy'][k])*mult)
  assert abs(e['energy_balance_j'])<=e['energy_allowance_j'] and e['max_storage_energy_defect_j']<=e['energy_allowance_j']
def args(name,deck,fmt,sel='all',large=False,policy=None):
 p=POL[name] if policy is None else policy
 flag=['native-physics-adaptive',str(deck),'--format',fmt]
 flag+=['--observe-all'] if sel=='all' else ['--observe-range',sel]
 for k,v in p.items():flag.extend(['--'+k.replace('_','-'),str(v)])
 return flag+(LARGE if large else CAP)
def run(cli,arguments,path):
 with path.open('wb') as f,path.with_suffix('.stderr').open('wb') as g:r=subprocess.run([str(cli),*arguments],stdout=f,stderr=g,timeout=180)
 path.with_suffix('.status').write_text(str(r.returncode)+'\n')
 return r.returncode,path.with_suffix('.stderr').read_text(),path.read_bytes()
def score(name,fmt,sel,actual,reference=None,nodes=1,mult=1,N=3):
 st,err,raw=actual;d=REF[name] if reference is None else reference
 stat=d['status'];expected_exit=0 if stat=='Finished' else 3
 assert st==expected_exit,(name,fmt,sel,st,err)
 refs=[x for x in d['events'] if x['kind'] in ('initial','state')]
 attempts=[x for x in d['events'] if x['kind'] in ('attempt','terminal')]
 start,count=(0,N) if sel=='all' else map(int,sel.split(':'))
 off=0;sidx=0;ridx=0;step=0;active=None;active_round=False;seen=0;footer=False;accepted=0;rejected=0;owners=[];states=[];rounds=[]
 a_tol=POL[name]['absolute_a'] if name in POL else .5
 for line in raw.splitlines(keepends=True):
  o=json.loads(line);assert line.endswith(b'\n') and o['schema']==4 and not footer
  kind=o['kind']
  if kind=='header':
   assert off==0 and o['scope']=='adaptive-knot-aligned-discrete' and o['format']==('NVMNA002' if fmt=='binary' else 'NVMNATEXT2')
   assert (o['nodes'],o['unknowns'],o['observe_start'],o['observe_count'])==(nodes,N,start,count)
   assert not o['lte'] and not o['verified_external'] and 'targets' not in o and 'plan_owner_ids' not in o
   assert o['policy']['nonlinear']['direction_profile']=='exact-original-projected-defect-refinement'
   assert o['initial_time_bits']==bits(refs[0]['time'])
   if name=='diode_pulse':assert o['diode_devices']==1
   else:assert 'diode_devices' not in o
  elif kind=='round_begin':
   q=attempts[ridx];assert not active_round and active is None and o['round']==ridx
   assert o['knot']['query_time_bits']==bits(q['start'] if q['kind']=='attempt' else q['time'])
   assert o['cap_time_bits']==bits(q['cap'])
   assert o['trial_present']==(q['kind']=='attempt')
   if q['kind']=='attempt':assert o['nominal_target_bits']==bits(q['target'])
   else:assert o['nominal_target_bits'] is None and not o['candidates']
   assert all(val(c['target_bits'])<=float(F(q['cap'])) for c in o['candidates'])
   owners=[];step=0;active_round=True
   rounds.append(dict(begin=o,steps=[]))
  elif kind=='trial_step':
   q=attempts[ridx];assert active_round and step<3 and o['round']==ridx and o['step']==step and o['role']==['coarse','midpoint','fine'][step]
   assert o['lineage']==q[['coarse_lineage','mid_lineage','fine_lineage'][step]]
   assert o['predecessor']==(q['mid_lineage'] if step==2 else q['prior'])
   assert o['time_bits']==bits(q['mid'] if step==1 else q['target']) and o['h_bits']==bits(F(q['h'])/(1 if step==0 else 2))
   owners.append(o['x_owner_id']);physical(o['physical'],q['trial_physical'][step],mult)
   rounds[-1]['steps'].append(o);step+=1
  elif kind=='round_end':
   q=attempts[ridx];assert active_round and o['round']==ridx and active is None
   if q['kind']=='attempt':
    assert step==3 and o['outcome']==('accepted' if q['accepted'] else 'rejected')
    assert o['status']==q['status'].lower() if q['status'] in ('Ready','Finished') else o['status']=='stopped' and o['stop_code']=='min-step'
    accepted+=q['accepted'];rejected+=not q['accepted']
    g=o['trial_grid'];assert (g['previous_time_bits'],g['target_time_bits'],g['midpoint_time_bits'],g['full_h_bits'],g['half_h_bits'])==(bits(q['start']),bits(q['target']),bits(q['mid']),bits(q['h']),bits(F(q['h'])/2))
    w=o['worst'];i=w['index'];assert 0<=i<N and o['checked_coordinates']==N
    c,f=val(w['coarse_bits']),val(w['fine_bits']);refi=i if mult==1 else (0 if i<nodes else 1)
    close(c,q['coarse'][refi]);close(f,q['final'][refi])
    delta,th=val(w['difference_upper_bits']),val(w['threshold_lower_bits'])
    assert delta==abs(c-f) and th==(0.125 if i<nodes else a_tol)
    error=F(q['difference'][refi]);assert abs(F(delta)-error)<=4*REL*abs(F(q['coarse'][refi]))
    assert (delta<=th)==q['accepted']
    assert (o['publication_work'] is not None)==q['accepted']
   else:
    assert step==0 and o['outcome']=='stopped' and o['stop_code']=='min-step' and not o['checked_coordinates']
    assert all(o[k] is None for k in ('trial_grid','worst','preflight_work','comparison_work','publication_work','decision_work'))
   c=o['counters'];assert (c['issued'],c['completed'],c['accepted'],c['rejected'])==(accepted+rejected,accepted+rejected,accepted,rejected)
   assert (o['accepted_prefix'],o['emitted_prefix'])==(1+2*accepted,sidx)
   rounds[-1]['end']=o;active_round=False;ridx+=1
  elif kind=='state_begin':
   q=refs[sidx];assert not active_round and active is None and o['ordinal']==sidx and o['phase']==q.get('role','initial')
   assert o['round']==(None if sidx==0 else ridx-1)
   assert (o['lineage'],o['predecessor'],o['step_index'])==(q['lineage'],q.get('predecessor'),sidx)
   assert o['time_bits']==bits(q['time'])==struct.pack('>d',o['time']).hex()
   if sidx==0:assert o['method']=='initial' and o['h_bits'] is None
   else:
    assert o['method']=='be' and o['x_owner_id']==owners[1 if q['role']=='midpoint' else 2]
    assert o['h_bits']==bits(F(attempts[ridx-1]['h'])/2)
   assert (o['observe_start'],o['observe_count'])==(start,count)
   physical(o['physical'],q['physical'],mult);active=o;seen=0;vals=[]
  elif kind=='observations':
   q=refs[sidx];assert active is not None and o['ordinal']==sidx and o['first_index']==start+seen
   assert o['count']==len(o['values'])==min(32,count-seen)
   for v in o['values']:
    i=start+seen;assert (v['index'],v['unit'],v['bits'])==(i,'V' if i<nodes else 'A',struct.pack('>d',v['value']).hex())
    close(v['value'],q['values'][i if mult==1 else (0 if i<nodes else 1)]);seen+=1;vals.append(v)
  elif kind=='state_end':
   assert active is not None and seen==count and o['ordinal']==sidx and o['observe_count']==count
   states.append(dict(state=active,values=vals));sidx+=1;active=None
  elif kind=='end':
   assert not active_round and active is None and sidx==d['states'] and ridx==len(attempts)
   assert o['status']==('finished' if stat=='Finished' else 'stopped')
   assert o['stop_code']==(None if stat=='Finished' else 'min-step')
   assert (o['accepted_prefix'],o['emitted_prefix'],o['emitted_macros'],o['completed_rounds'],o['emitted_rounds'])==(sidx,sidx,d['accepted'],ridx,ridx)
   assert o['response_before_end']==o['flushed_before_end']==off and o['time_bits']==bits(d['final_time'])
   assert not o['lte'] and not o['verified_external'];footer=True
  else:raise AssertionError(kind)
  off+=len(line)
 assert footer and (accepted,rejected)==(d['accepted'],d['rejected'])
 return states,rounds,dict(status=st,states=sidx,rounds=ridx,accepted=accepted,rejected=rejected,bytes=off,sha256=hashlib.sha256(raw).hexdigest(),stderr=err)
def comparable(states,rounds):
 # Actual owners/work ledgers/ingress formatting may differ by carrier and selection.
 # Preserve actual numeric values, states, history and full physical evidence.
 return ([({k:s['state'][k] for k in ('ordinal','phase','round','time_bits','lineage','predecessor','step_index','h_bits','physical','nonlinear')},s['values']) for s in states],
  [([{k:x[k] for k in ('round','step','role','lineage','predecessor','step_index','time_bits','h_bits','physical','nonlinear')} for x in r['steps']],{k:r['end'][k] for k in ('round','outcome','status','stop_code','counters','trial_grid','checked_coordinates','worst','accepted_prefix','emitted_prefix')}) for r in rounds])
def lowerrc(fmt,actual):
 st,err,raw=actual;rows=[json.loads(l) for l in raw.splitlines()]
 assert rows[0]['format']==('NVMNA002' if fmt=='binary' else 'NVMNATEXT2')
 if st==2:
  assert 'stage=Advance' in err and 'StorageLaw' in err and 'accepted_prefix=1 emitted_prefix=1' in err,err
  assert [x['kind'] for x in rows]==['header','state_begin','observations','state_end']
  assert rows[1]['phase']=='initial' and rows[1]['ordinal']==0
  for x,y in zip(rows[2]['values'],[0,5]):close(x['value'],y)
  assert rows[1]['physical']['energy'] is None
  return dict(status=st,states=1,sha256=hashlib.sha256(raw).hexdigest(),stderr=err)
 assert st==0 and not err and rows[-1]['kind']=='end' and rows[-1]['accepted_prefix']==3
 ob=[x for x in rows if x['kind']=='observations']
 assert len(ob)==3
 for r,y in zip(ob,[[0,5],[1,2],[1,0]]):
  for a,b in zip(r['values'],y):close(a['value'],b)
 return dict(status=st,states=3,sha256=hashlib.sha256(raw).hexdigest(),stderr=err)
def wide_model(n=100000):
 from prepare_adaptive_carriers import rec
 rs=[];ps=[];ord=[]
 for k in range(n):
  rs.extend([rec(0,k,n),rec(4,k,n),rec(2,n,k)]);ps.extend([(1.,),(1.,1.),(99.,)]);ord.append(3*k+2)
 for k in range(1,n):rs.append(rec(0,k-1,k));ps.append((1.,))
 return dict(n=n,rs=rs,ps=ps,ord=ord,knots=[0,1],amp=[1.]*(2*n),guess=[1.]*n+[-0.]*n)
def wide_reference():
 p=dict(source_delivered_w='1',resistor_absorbed_w='1',capacitor_absorbed_w='0',inductor_absorbed_w='0',capacitor_stored_j='1/2',inductor_stored_j='0',energy=None)
 def phy(h):return {**p,'energy':dict(kind='be',source_work_j=str(h),resistor_work_j=str(h),capacitor_change_j='0',inductor_change_j='0',capacitor_be_damping_j='0',inductor_be_damping_j='0')}
 events=[dict(kind='initial',ordinal=0,time='0',values=[1,0],lineage=1)]
 for k in range(2):
  t=F(k,2);end=t+F(1,2);mid=t+F(1,4);line=1+3*(k+1);prior=1+3*k
  events.append(dict(kind='attempt',start=str(t),target=str(end),mid=str(mid),cap='1',h='1/2',coarse=[1,0],midpoint=[1,0],final=[1,0],difference=[0,0],accepted=True,coarse_lineage=line-2,mid_lineage=line-1,fine_lineage=line,prior=prior,status='Finished' if k else 'Ready',trial_physical=[phy(F(1,2)),phy(F(1,4)),phy(F(1,4))]))
  for role,tm,li,pr in [('midpoint',mid,line-1,prior),('final',end,line,line-1)]:
   events.append(dict(kind='state',role=role,time=str(tm),values=[1,0],lineage=li,predecessor=pr,physical=phy(F(1,4))))
 events[0]['physical']=p
 return dict(status='Finished',events=events,states=5,issued=2,accepted=2,rejected=0,final_time='1')
BAD={
 'wrong_magic':('Header','FileFormat'),
 'truncated_header':('Header','FileFormat'),
 'truncated_guess':('Extent','Extent'),
 'trailing':('Extent','Extent'),
 'count_overflow':('Extent',None),
 'zero_knots':('Extent',('FileFormat','Extent')),
 'reserved_nonzero':('Extent','FileFormat'),
 'wrong_guess_count':('Extent','Extent'),
 'nonfinite_guess':('Guess','Nonfinite'),
}
TEXT_BAD={
 'wrong_magic':('Header',None),
 'wrong_unit':('Parameters','TextUnit'),
 'wrong_initial_storage_unit':('Parameters','TextUnit'),
 'wrong_guess_unit':('Guess','TextUnit'),
 'wrong_knot_unit':('Knots','TextUnit'),
 'nonfinite':(None,'TextNumber'),
 'duplicate_section':('Guess','TextSyntax'),
 'old_schedule':('Guess','TextSyntax'),
 'missing_end':(None,None),
 'trailing':(None,None),
 'wrong_counts':('Guess',None),
}
def invalid_ingress(cli,logs,summary):
 for fmt,ext,cases in [('binary','nvmna',BAD),('text','txt',TEXT_BAD)]:
  for k,(stage,cause) in cases.items():
   deck=P/'fixtures'/('bad_'+k+'.'+ext)
   label=f'invalid-{fmt}-{k}';st,err,raw=run(cli,args('pulse',deck,fmt),logs/(label+'.ndjson'))
   assert st==2 and not raw and 'native-physics-adaptive stage=' in err and 'accepted_prefix=0 emitted_prefix=0 response_bytes=0' in err,(label,err,raw[:100])
   if stage is not None:assert f'stage={stage} ' in err,(label,err)
   if cause is not None:assert any(f'cause={c}' in err for c in ((cause,) if isinstance(cause,str) else cause)),(label,err)
   if k=='reserved_nonzero':assert 'offset=48' in err,err
   summary[label]=dict(status=st,stderr=err)
def invalid_cli(cli,logs,summary):
 missing=logs/'MISSING';base=args('pulse',missing,'binary')
 expected='native-physics-adaptive stage=Options cause=InvalidOptions accepted_prefix=0 emitted_prefix=0 response_bytes=0'
 cases={}
 for key in POL['pulse']:
  f='--'+key.replace('_','-');i=base.index(f);cases['missing'+f]=base[:i]+base[i+2:]
 for f,v in [('--initial-time','NaN'),('--end-time','inf'),('--relative','1e-999'),('--absolute-v','1e999'),('--max-total-attempts','18446744073709551616'),('--max-consecutive-rejections','-1')]:
  q=base.copy();q[q.index(f)+1]=v;cases['bad'+f]=q
 for label,tail in [('duplicate',['--minimum-h','1']),('unknown',['--bad']),('single',['--observe','0']),('projected',['--projected-defect']),('original',['--original-defect']),('refined',['--physical-refinement']),('other_selection',['--observe-range','0:1']),('format_again',['--format','text'])]:
  cases[label]=base+tail
 for k,cmd in cases.items():
  label='options-'+k;st,err,raw=run(cli,cmd,logs/(label+'.ndjson'))
  assert st==2 and not raw and err.strip()==expected,(label,err)
  summary[label]=dict(status=st,stderr=err)
 # Author domain policy: all syntax valid, real Initial accepted then Start error,
 # no output. This is not fake pre-file Options rejection.
 for flag,v in [('--minimum-h','2.5'),('--initial-h','0'),('--absolute-v','0'),('--absolute-a','-1'),('--relative','-0.25'),('--max-total-attempts','0'),('--max-consecutive-rejections','0'),('--end-time','0'),('--end-time','3')]:
  q=args('pulse',P/'fixtures/pulse.nvmna','binary');q[q.index(flag)+1]=v
  label='domain-'+flag+'-'+v;st,err,raw=run(cli,q,logs/(label+'.ndjson'))
  assert st==2 and not raw and 'stage=Start' in err and 'accepted_prefix=1 emitted_prefix=0 response_bytes=0' in err,(label,err)
  summary[label]=dict(status=st,stderr=err)
def additional_controls(cli,logs,summ):
 from prepare_adaptive_carriers import binary,text,rec
 import os
 m=dict(n=1,rs=[rec(0,0,1),rec(4,0,1),rec(2,1,0)],ps=[(1.,),(1.,1.),(99.,)],ord=[2],knots=[-1.,-0.,1.],amp=[1.,1.,1.],guess=[1.,-0.])
 p={**POL['pulse'],'initial_time':-1,'end_time':0.0,'initial_h':1.,'maximum_h':1.}
 for fmt,ext,w in [('binary','nvmna',lambda p,m:p.write_bytes(binary(m))),('text','txt',lambda p,m:p.write_text(text(m)))]:
  deck=P/'fixtures'/('signed_zero.'+ext);assert deck.is_file()
  label='signed-zero-'+fmt;st,err,raw=run(cli,args('pulse',deck,fmt,policy=p),logs/(label+'.ndjson'));assert st==0 and not err,err
  rows=[json.loads(x) for x in raw.splitlines()];s=[x for x in rows if x['kind']=='state_begin']
  assert [x['time_bits'] for x in s]==['bff0000000000000','bfe0000000000000','8000000000000000']
  assert rows[-1]['time_bits']=='8000000000000000' and rows[-1]['status']=='finished' and rows[-1]['accepted_prefix']==3
  assert rows[0]['end_time_bits']=='0000000000000000'
  rb=[x for x in rows if x['kind']=='round_begin'][0];assert rb['cap_time_bits']=='8000000000000000'
  for o in rows:
   if o['kind']=='observations':
    for a,b in zip(o['values'],[1,0]):close(a['value'],b)
  summ[label]=dict(status=st,sha256=hashlib.sha256(raw).hexdigest(),states=len(s))
 for flag,v,stage,cause,prefix in [('--input-bytes','1','Open','InputLimit',0),('--response-bytes','1','Output','ResponseLimit',1)]:
  q=args('pulse',P/'fixtures/pulse.nvmna','binary');q[q.index(flag)+1]=v
  label='cap-'+flag;st,err,raw=run(cli,q,logs/(label+'.ndjson'))
  assert st==2 and not raw and f'stage={stage} ' in err and f'cause={cause}' in err and f'accepted_prefix={prefix} emitted_prefix=0' in err,(label,err)
  summ[label]=dict(status=st,stderr=err)
 if hasattr(os,'mkfifo'):
  fifo=logs/'nonregular.fifo';os.mkfifo(fifo)
  label='nonregular';st,err,raw=run(cli,args('pulse',fifo,'binary'),logs/(label+'.ndjson'))
  assert st==2 and not raw and 'stage=Open ' in err and 'accepted_prefix=0 emitted_prefix=0' in err,err
  summ[label]=dict(status=st,stderr=err);fifo.unlink()
def main():
 a=argparse.ArgumentParser();a.add_argument('cli',type=Path);a.add_argument('--logs',type=Path,required=True);a.add_argument('--scale',action='store_true');p=a.parse_args()
 logs=p.logs.resolve();logs.mkdir(parents=True,exist_ok=False);cli=p.cli.resolve();summ={}
 for name in REF:
  pair={}
  for fmt,ext in [('binary','nvmna'),('text','txt')]:
   for sel in ['all','1:2']:
    label=f'{name}-{fmt}-{sel.replace(":","_")}'
    r=run(cli,args(name,P/'fixtures'/(name+'.'+ext),fmt,sel),logs/(label+'.ndjson'))
    states,rounds,result=score(name,fmt,sel,r);summ[label]=result
    relation=comparable(states,rounds)
    if fmt=='binary':pair[sel]=relation
    else:assert relation==pair[sel],(name,sel,'carrier relation')
    if sel=='all':full=relation
    else:
     assert relation[1]==full[1]
     for (s,vs),(t,av) in zip(relation[0],full[0]):assert s==t and vs==av[1:3]
 for fmt,ext in [('binary','nvmna'),('text','txt')]:
  l='lower_rc-'+fmt;r=run(cli,args('lower_rc',P/'fixtures'/('lower_rc.'+ext),fmt),logs/(l+'.ndjson'));summ[l]=lowerrc(fmt,r)
 invalid_ingress(cli,logs,summ);invalid_cli(cli,logs,summ);additional_controls(cli,logs,summ)
 if p.scale:
  from prepare_adaptive_carriers import binary,text
  n=100000;m=wide_model(n);d=wide_reference()
  policy={**POL['pulse'],'end_time':1,'initial_h':.5,'maximum_h':1,'absolute_a':.5}
  wide_pair=None
  for fmt,ext,w in [('binary','nvmna',lambda p,m:p.write_bytes(binary(m))),('text','txt',lambda p,m:p.write_text(text(m)))]:
   deck=logs/('wide.'+ext);w(deck,m);sel=f'{n-1}:2';label='wide-'+fmt
   r=run(cli,args('wide',deck,fmt,sel,True,policy),logs/(label+'.ndjson'))
   states,rounds,result=score('wide',fmt,sel,r,d,n,n,2*n);summ[label]=result;relation=comparable(states,rounds)
   if wide_pair is None:wide_pair=relation
   else:assert relation==wide_pair
 (logs/'summary.json').write_text(json.dumps(summ,indent=2)+'\n')
 print('actual adaptive CLI cases',len(summ),'passed')
if __name__=='__main__':main()
