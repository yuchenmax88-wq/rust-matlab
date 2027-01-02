"""Actual optimized CLI driver and streaming independent schema9 oracle."""
import argparse,hashlib,json,math,struct,subprocess,re,time
from fractions import Fraction as F
from pathlib import Path
from generate import generate
from reference import REF
HERE=Path(__file__).resolve().parent
SCOPE='general-adaptive-knot-aligned-discrete'
def keys(d,w):assert list(d)==w.split(),(list(d),w)
def relative_keys(d,w,extra):
 assert set(d)==set(w.split())|set(extra.split()),list(d)
 assert [k for k in d if k not in extra.split()]==w.split(),list(d)
def unique(p):
 d={}
 for k,v in p:assert k not in d,k;d[k]=v
 return d
def bits(v):return struct.pack('>d',float(v)).hex()
def rawbits(v):assert isinstance(v,str) and re.fullmatch('[0-9a-f]{16}',v);return struct.unpack('>d',bytes.fromhex(v))[0]
def val(a,b):assert type(a) in (int,float) and math.isfinite(a) and float(a)==float(b),(a,b)
def owner(x):
 assert isinstance(x,list) and len(x)==2 and all(type(v)==int and v>=0 for v in x) and x[1]>0,x
 return tuple(x)
def work(w,auth=None):
 keys(w,'prepaid authorized unused actions refills barriers')
 assert all(type(v)==int and v>=0 for v in w.values())
 assert w['prepaid']==w['authorized']+w['unused']
 if auth is not None:assert w['authorized']==auth,(w,auth)
 return w['authorized']
def policy(cap,profile='ordinary_f64',scale='none',audit='exact_componentwise',tol='0000000000000000',terminal=None):
 return dict(backend='native_row_pivot_v1',correction=dict(profile=profile,scaling=scale,fill_slots=cap),solve=dict(audit=audit,relative_tolerance_bits=tol),terminal=dict(profile='certified_pivots',scaling=scale,fill_slots=cap if terminal is None else terminal))
def model(case):
 if case in ('normal','scale','range','certified'):return [0,1,2],[False,True,True],None,F(1,4),F(1,2),F(1,2)
 if case=='growth':return [1,2,3],[True,True,True],None,F(1,2),F(1,4),F(1)
 if case in ('min','reject','attempt'):return [0],[False],{'min':'min-step','reject':'reject-limit','attempt':'attempt-limit'}[case],F(1,4),F(1,2),F(1,2)
 if case=='plan_min':return [None],[False],'min-step',F(1,4),F(1,2),F(1,16)
 if case=='final_equality':return [0],[True],None,F(1,2),F(1,2),F(1,2)
 raise ValueError(case)
def physical(p,row,m):
 v,j=row['v'],row['il'];res=(2*m+1)*v*v;src=res+v*j
 vals={'source_delivered_w':src,'resistor_absorbed_w':res,'capacitor_absorbed_w':0,'inductor_absorbed_w':v*j,'capacitor_stored_j':0,'inductor_stored_j':j*j/2,'power_balance_w':0,'max_kcl_a':0}
 for k,w in vals.items():val(p[k],w)
 assert all(0<=p[k]<=64*2**-52 for k in ('max_kcl_relative','max_voltage_source_relative','max_storage_relative'))
 assert 'diode' not in p
 e=p['energy']
 if row['h'] is None:assert e is None;return
 assert e['kind']=='be';h=row['h']
 for k,w in {'source_work_j':h*src,'resistor_work_j':h*res,'capacitor_change_j':0,'inductor_change_j':row['change'],'capacitor_be_damping_j':0,'inductor_be_damping_j':row['defect'],'energy_balance_j':0}.items():val(e[k],w)
 assert e['max_storage_energy_defect_j']<=e['energy_allowance_j']
def counters(o,i,a,r,c):
 keys(o,'issued completed accepted rejected consecutive_rejections')
 assert tuple(o.values())==(i,i,a,r,c)
def proof(q,state,n,z,pol,initial,live):
 base='schema kind ordinal' if initial else 'schema kind round step'
 keys(q,base+' lineage predecessor factor_prepaid solve_prepaid gauge canonical terminal_factor')
 assert (q['lineage'],q['predecessor'])==(state['lineage'],state['predecessor'])
 if initial:assert q['ordinal']==0 and q['factor_prepaid']==q['solve_prepaid']==0
 else:assert q['factor_prepaid']>0 and q['solve_prepaid']>0
 g=q['gauge'];keys(g,'ground_root open_devices checked_nodes work');assert 0<=g['ground_root']<n and g['open_devices']==0 and g['checked_nodes']==n-2;assert work(g['work'])>0
 c=q['canonical'];keys(c,'source_nnz source_owners prepaid');assert c['source_nnz']==z
 ids=[owner(x) for x in c['source_owners']];assert len(set(ids))==3 and c['prepaid']==3*n+2+4*z
 f=q['terminal_factor'];keys(f,'source_nnz source_owners profile scaling fill_slots placements fill_insertions pivots rank rank_pivots factor_owner_ids factor_capacity_bytes prepaid authorized')
 assert f['source_nnz']==z and f['source_owners']==c['source_owners']
 assert all(f[k]==pol['terminal'][k] for k in ('profile','scaling','fill_slots'))
 assert f['placements']==z+f['fill_insertions'] and f['placements']<=f['fill_slots']
 assert f['pivots']==f['rank_pivots']==n and f['rank']=='proven_non_singular'
 fs=[owner(x) for x in f['factor_owner_ids']]
 assert len({*ids,*fs})==5 and not set(fs)&live and not set(fs)&{owner(state['x_owner_id'])}
 assert all(type(x)==int and x>0 for x in f['factor_capacity_bytes']);assert f['prepaid']>=f['authorized']>0
 return f['fill_insertions']
H='schema kind scope format nodes devices unknowns observe_start observe_count selection source_owner_ids structure_owner_ids branch_kind_owner_id drive_owner_ids initial_time_bits end_time_bits policy lte verified_external'
B='schema kind ordinal round phase method time_bits time h_bits lineage predecessor step_index x_owner_id observe_start observe_count sample lower_knot_index upper_knot_index disposition nonlinear physical_authorized physical'
T='schema kind round step role lineage predecessor step_index time_bits h_bits x_owner_id sample lower_knot_index upper_knot_index disposition nonlinear physical_authorized physical'
R='schema kind round outcome status stop_code counters trial_grid checked_coordinates worst preflight_work comparison_work publication_work decision_work accepted_prefix emitted_prefix'
E='schema kind scope status stop_code counters accepted_prefix emitted_prefix emitted_macros completed_rounds emitted_rounds response_before_end flushed_before_end work_spent payload_before_end peak_resident_bytes time_bits lte verified_external'
def check_sample(q,row):
 t=row['time'];a,b=(0,0)if t==0 else (1,1)if t==F(1,2)else (2,2)if t==1 else (0,1)if t<F(1,2)else(1,2)
 assert (q['lower_knot_index'],q['upper_knot_index'],q['sample'])==(a,b,'exact' if a==b else 'interpolated')
def score(path,case,m,sel,pol):
 seq,accept,stop,atol,ih,end=model(case);nodes=2*m+1;n=nodes+2;start,count=(0,n) if sel=='all' else tuple(map(int,sel.split(':')))
 rawhash=hashlib.sha256();frames=off=obs=fees=0
 with path.open('rb') as f:
  def read(kind):
   nonlocal frames,off,fees
   buf=f.readline();assert buf.endswith(b'\n') and len(buf)<=4096,(kind,buf[:100])
   assert buf.isascii();rawhash.update(buf);off+=len(buf);frames+=1
   q=json.loads(buf,object_pairs_hook=unique,parse_constant=lambda x:(_ for _ in ()).throw(ValueError(x)))
   assert q['schema']==9 and q['kind']==kind,(kind,q['kind'])
   fees+= {'header':256,'initial_proof':640,'trial_proof':640,'round_begin':256,'round_end':256,'state_begin':128,'state_end':128,'trial_step':128,'end':128,'observations':128+8*q.get('count',0)}[kind]
   return q
  h=read('header');keys(h,H)
  assert h['scope']==SCOPE and h['format']=='NVMNATEXT7'
  assert (h['nodes'],h['devices'],h['unknowns'],h['observe_start'],h['observe_count'],h['selection'])==(nodes,6*m+3,n,start,count,'all' if sel=='all' else 'range')
  live={owner(x)for x in h['source_owner_ids']+h['structure_owner_ids']+h['drive_owner_ids']+[h['branch_kind_owner_id']]}
  assert len(live)==8
  assert not h['lte'] and not h['verified_external'];assert h['initial_time_bits']==bits(0) and h['end_time_bits']==bits(end)
  keys(h['policy'],'minimum_h initial_h maximum_h absolute_v absolute_a relative max_total_attempts max_consecutive_rejections linear_policy nonlinear')
  assert h['policy']['linear_policy']==pol and h['policy']['nonlinear']['direction_profile']=='unprojected'
  val(h['policy']['absolute_a'],atol);val(h['policy']['initial_h'],ih);assert h['policy']['relative']==0
  ordinal=0;proofs=0;accepted=rejected=0;history=[];fills=[]
  def state(row,lin,pred,round,phase,step=None):
   nonlocal obs,ordinal
   q=read('state_begin');keys(q,B)
   assert (q['ordinal'],q['step_index'],q['round'],q['phase'],q['method'],q['lineage'],q['predecessor'])==(ordinal,ordinal,round,phase,'initial' if ordinal==0 else 'be',lin,pred)
   assert q['time_bits']==bits(row['time'])==bits(q['time']);assert q['h_bits']==(None if row['h'] is None else bits(row['h']))
   assert (q['observe_start'],q['observe_count'])==(start,count);check_sample(q,row);physical(q['physical'],row,m)
   xo=owner(q['x_owner_id'])
   if step is not None:
    for k in ('lineage','predecessor','step_index','time_bits','h_bits','x_owner_id','sample','lower_knot_index','upper_knot_index','disposition','nonlinear','physical_authorized','physical'):assert q[k]==step[k],k
   else:
    p=read('initial_proof');fills.append(proof(p,q,n,6*m+5,pol,True,live|{xo}))
   i=0
   while i<count:
    ch=read('observations');keys(ch,'schema kind ordinal first_index count values')
    k=min(32,count-i);assert (ch['ordinal'],ch['first_index'],ch['count'],len(ch['values']))==(ordinal,start+i,k,k)
    for a in ch['values']:
     keys(a,'index unit bits value')
     idx=start+i;want=row['v'] if idx<nodes else row['iv'] if idx==nodes else row['il']
     assert (a['index'],a['unit'],a['bits'])==(idx,'V' if idx<nodes else 'A',bits(want));assert bits(a['value'])==a['bits']
     i+=1;obs+=1
   e=read('state_end');keys(e,'schema kind ordinal observe_count');assert (e['ordinal'],e['observe_count'])==(ordinal,count)
   ordinal+=1;history.append(xo);return q
  prior=state(dict(time=F(0),h=None,v=F(1),iv=F(-2),il=F(1)),1,None,None,'initial')
  final_time=F(0)
  for ri,which in enumerate(seq):
   rb=read('round_begin');keys(rb,'schema kind round knot cap_time_bits nominal_target_bits plan_work candidates trial_present');assert rb['round']==ri
   k=rb['knot'];keys(k,'query_time_bits relation lower next search_visits successor_read time_validation lookup_work')
   assert k['query_time_bits']==bits(final_time);work(k['time_validation'],64);assert work(k['lookup_work'])>0
   cap=min(end,F(1,2) if final_time<F(1,2) else F(1));assert rb['cap_time_bits']==bits(cap);work(rb['plan_work'],64)
   rows=[];steps=[];before=ordinal
   if which is None:
    assert not rb['trial_present'] and not rb['candidates'] and rb['nominal_target_bits'] is None
   else:
    rows,delta=REF[which];target=rows[0]['time'];assert rb['trial_present'] and rb['nominal_target_bits']==bits(target) and len(rb['candidates'])==1
    c=rb['candidates'][0];keys(c,'target_bits code grid work');assert c['target_bits']==bits(target) and c['code'] is None;work(c['work'],32)
    grid=c['grid'];keys(grid,'previous_time_bits target_time_bits midpoint_time_bits full_h_bits half_h_bits')
    assert list(grid.values())==[bits(final_time),bits(target),bits(rows[1]['time']),bits(rows[0]['h']),bits(rows[1]['h'])]
    for i,row in enumerate(rows):
     s=read('trial_step');keys(s,T);li=2+3*ri+i;pred=li-1 if i==2 else prior['lineage']
     assert (s['round'],s['step'],s['role'],s['lineage'],s['predecessor'],s['step_index'])==(ri,i,['coarse','midpoint','fine'][i],li,pred,ordinal+(i==2))
     assert s['time_bits']==bits(row['time']) and s['h_bits']==bits(row['h']);check_sample(s,row);physical(s['physical'],row,m)
     assert s['disposition']=='moved-corrected' and s['nonlinear']['directions_completed']>0
     p=read('trial_proof');assert (p['round'],p['step'])==(ri,i)
     fills.append(proof(p,s,n,6*m+6,pol,False,live|set(history[-2:])|{owner(x['x_owner_id'])for x in steps}))
     proofs+=1;steps.append(s)
   re_=read('round_end');relative_keys(re_,R,'trial_proofs_flushed active_trial_proofs')
   assert re_['round']==ri and re_['trial_proofs_flushed']==proofs and re_['active_trial_proofs']==len(steps)
   good=accept[ri];assert re_['outcome']==('stopped' if which is None else 'accepted' if good else 'rejected')
   status='ready' if ri+1<len(seq) else ('stopped' if stop else 'finished')
   assert (re_['status'],re_['stop_code'])==(status,stop if status=='stopped' else None)
   if which is None:
    assert all(re_[k] is None for k in ('trial_grid','worst','preflight_work','comparison_work','publication_work','decision_work')) and re_['checked_coordinates']==0
   else:
    assert re_['trial_grid']==grid and re_['checked_coordinates']==n
    work(re_['preflight_work'],64);work(re_['comparison_work'],64*n);work(re_['decision_work'],64)
    if good:work(re_['publication_work'],64);accepted+=1
    else:assert re_['publication_work'] is None;rejected+=1
    w=re_['worst'];keys(w,'index unit coarse_bits fine_bits difference_upper_bits threshold_lower_bits')
    assert list(w.values())==[nodes,'A',bits(rows[0]['iv']),bits(rows[2]['iv']),bits(delta),bits(atol)]
   counters(re_['counters'],accepted+rejected,accepted,rejected,0 if good or not rejected else 1)
   assert (re_['accepted_prefix'],re_['emitted_prefix'])==(1+2*accepted,before)
   if good:
    for idx,phase in [(1,'midpoint'),(2,'final')]:
     prior=state(rows[idx],steps[idx]['lineage'],steps[idx]['predecessor'],ri,phase,steps[idx])
    final_time=rows[2]['time']
  before=off;e=read('end');relative_keys(e,E,'initial_proof_emitted trial_proofs_flushed')
  assert (e['scope'],e['status'],e['stop_code'])==(SCOPE,'stopped' if stop else 'finished',stop)
  assert e['initial_proof_emitted'] is True and e['trial_proofs_flushed']==proofs
  assert (e['accepted_prefix'],e['emitted_prefix'],e['emitted_macros'],e['completed_rounds'],e['emitted_rounds'])==(ordinal,ordinal,accepted,len(seq),len(seq))
  counters(e['counters'],accepted+rejected,accepted,rejected,0 if accept[-1] or not rejected else 1)
  assert e['response_before_end']==e['flushed_before_end']==before and e['payload_before_end']>=before and e['work_spent']>=fees-128
  assert e['time_bits']==bits(final_time) and not e['lte'] and not e['verified_external'];assert not f.read(1)
 assert obs==ordinal*count
 expected=2+ordinal*(2+(count+31)//32)+1+2*len(seq)+2*proofs
 assert frames==expected
 if case=='scale' and sel=='all':assert (frames,obs,ordinal,proofs)==(15667,500005,5,9)
 if case=='normal' and sel=='all':assert frames==42 and fees==11592
 return dict(case=case,m=m,selection=sel,frames=frames,observations=obs,states=ordinal,rounds=len(seq),trial_proofs=proofs,bytes=off,sha256=rawhash.hexdigest(),output_authorized=fees,actual_work_before_footer=e['work_spent'],actual_peak=e['peak_resident_bytes'],fills=fills)
def arguments(deck,case,m,sel,pol,extra=None):
 if case=='floating':atol=F(1);ih=end=F(1,2);minh=F(1,8);mx=F(1,2);attempts=4;rejects=2
 else:
  _,_,_,atol,ih,end=model(case)
  minh=F(1,2)if case=='min' else F(1,8);mx=F(1,2)
  attempts=1 if case in ('min','reject','attempt','final_equality') else 4
  rejects=1 if case in ('min','reject','final_equality') else 2
 pairs={'initial-time':0,'end-time':float(end),'minimum-h':float(minh),'initial-h':float(ih),'maximum-h':float(mx),'absolute-v':1,'absolute-a':float(atol),'relative':0,'max-total-attempts':attempts,'max-consecutive-rejections':rejects,'resident-bytes':2<<30 if m>1 else 128<<20,'work-credits':1_000_000_000_000 if m>1 else 1_000_000_000,'payload-bytes':512<<20 if m>1 else 32<<20,'metadata-bytes':8_000_000,'owner-slots':512,'pin-slots':512,'reservation-slots':256,'input-bytes':deck.stat().st_size,'response-bytes':256<<20 if m>1 else 4<<20,'correction-profile':pol['correction']['profile'].replace('_','-'),'correction-scaling':pol['correction']['scaling'].replace('_','-'),'correction-fill-slots':pol['correction']['fill_slots'],'solve-audit':pol['solve']['audit'].replace('_','-'),'solve-relative-tolerance':rawbits(pol['solve']['relative_tolerance_bits']),'terminal-scaling':pol['terminal']['scaling'].replace('_','-'),'terminal-fill-slots':pol['terminal']['fill_slots']}
 if extra:pairs.update(extra)
 a=['native-physics-general-adaptive',str(deck)]+(['--observe-all'] if sel=='all' else ['--observe-range',sel])
 for k,v in pairs.items():a+=['--'+k,str(v)]
 return a
def launch(bin,out,name,args):
 raw=out/(name+'.ndjson');err=out/(name+'.stderr')
 t=time.monotonic()
 with raw.open('wb')as f,err.open('wb')as e:r=subprocess.run([str(bin),*args],stdout=f,stderr=e,timeout=900)
 elapsed=time.monotonic()-t
 (out/(name+'.status')).write_text(str(r.returncode)+'\n')
 return raw,r.returncode,err.read_text(),elapsed
def partial(raw,err,expected,required):
 lines=raw.read_bytes().splitlines(keepends=True)
 assert all(x.endswith(b'\n') and len(x)<=4096 for x in lines)
 parsed=[json.loads(x,object_pairs_hook=unique)for x in lines]
 assert [x['kind'] for x in parsed]==expected,(raw,parsed)
 assert all(x['schema']==9 for x in parsed)
 assert all(re.search(x,err,re.I) for x in required),(required,err)
 assert err and all(len(x)<=4096 for x in err.splitlines())
 if len(parsed)>=5:
  st=parsed[1];p=parsed[2];obs=parsed[3]
  assert st['ordinal']==0 and st['lineage']==1 and st['predecessor'] is None
  assert p['ordinal']==0 and p['lineage']==1 and p['predecessor'] is None
  assert p['terminal_factor']['rank']=='proven_non_singular'
  assert obs['ordinal']==0 and parsed[4]['ordinal']==0
  expected_values=[0.] if parsed[0]['unknowns']==1 else [1.,1.,1.,-2.,1.]
  assert [v['bits'] for v in obs['values']]==[bits(v) for v in expected_values]
 return dict(frames=len(lines),bytes=raw.stat().st_size,sha256=hashlib.sha256(raw.read_bytes()).hexdigest(),stderr=err)
def run_all(bin,out,full):
 out.mkdir(parents=True,exist_ok=True);deck=HERE/'fixtures/rl.txt';pol=policy(25);results=[]
 def run(name,case,m,sel,deck,pol):
  raw,rc,err,elapsed=launch(bin,out,name,arguments(deck,case,m,sel,pol))
  assert rc==(3 if model(case)[2] else 0),(name,rc,err)
  if rc==0:assert not err,err
  q=score(raw,case,m,sel,pol);q.update(name=name,exit=rc,elapsed_s=elapsed);results.append(q)
  print(json.dumps(q),flush=True)
 for c in ['normal','growth','min','reject','attempt','plan_min','final_equality']:
  run(c,c,1,'all',deck,pol)
 run('range-current','range',1,'3:2',deck,pol)
 run('certified','certified',1,'all',deck,policy(25,'certified_pivots'))
 f=HERE/'fixtures/floating.txt'
 start=['header','state_begin','initial_proof','observations','state_end']
 for name,src,case,p,extra,fr,required in [
  ('floating',f,'floating',policy(1),{},start,['stage=Advance','floating']),
  ('fill-low',deck,'normal',policy(11,terminal=25),{},start,['stage=Advance','factor|fill|capacity']),
  ('initial-fill-low',deck,'normal',policy(25,terminal=1),{},[],['stage=Initial','factor|fill|capacity']),
  ('invalid-start',deck,'normal',pol,{'end-time':3},[],['stage=Start','ProgramExterior|program.exterior']),
  ('out-of-range',deck,'normal',pol,{},[],['range|selection']),
 ]:
  sel='5:1' if name=='out-of-range' else 'all'
  raw,rc,err,elapsed=launch(bin,out,name,arguments(src,case,1,sel,p,extra));assert rc==2,(name,rc,err)
  q=partial(raw,err,fr,required);q.update(name=name,exit=rc,elapsed_s=elapsed);results.append(q)
  print(json.dumps(q),flush=True)
 # Exact output cap at previous actual StateBegin: proof may not be represented as flushed.
 with (out/'normal.ndjson').open('rb') as f:cap=len(f.readline())+len(f.readline())
 raw,rc,err,elapsed=launch(bin,out,'proof-response-short',arguments(deck,'normal',1,'all',pol,{'response-bytes':cap}));assert rc==2,(rc,err)
 q=partial(raw,err,['header','state_begin'],['response','InitialProof|initial.proof|proof']);q.update(name='proof-response-short',exit=rc,elapsed_s=elapsed);results.append(q);print(json.dumps(q),flush=True)
 text=deck.read_text()
 malformed={'missing-end':text.replace('[end]\n',''),'trailing':text+'junk\n','wrong-count':text.replace('3 9 10 1 4 5','3 9 11 1 4 5'),'wrong-G-unit':text.replace('0 1 S','0 1 A'),'duplicate-section':text.replace('[driven]','[driven]\n[driven]'),'old-magic':text.replace('NVMNATEXT7','NVMNATEXT2'),'bad-node-prefix':text.replace('G 0 gnd','G n0 gnd')}
 for name,txt in malformed.items():
  p=out/(name+'.txt');p.write_text(txt)
  raw,rc,err,elapsed=launch(bin,out,name,arguments(p,'normal',1,'all',pol));assert rc==2,(name,rc,err)
  q=partial(raw,err,[],['stage=']);q.update(name=name,exit=rc,elapsed_s=elapsed);results.append(q);print(json.dumps(q),flush=True)
 for name,tail in [('format',['--format','text']),('duplicate-policy',['--correction-profile','ordinary-f64']),('single',['--observe','0']),('missing-policy',[])]:
  a=arguments(deck,'normal',1,'all',pol)
  if name=='missing-policy':a=a[:-2]
  raw,rc,err,elapsed=launch(bin,out,name,a+tail);assert rc==2,(name,rc,err)
  q=partial(raw,err,[],['Options|InvalidOptions|usage']);q.update(name=name,exit=rc,elapsed_s=elapsed);results.append(q);print(json.dumps(q),flush=True)
 if full:
  scale=out/'scale.txt';receipt=generate(scale,49999)
  assert receipt['sha256']=='65b650f5410b3976e7858d1b3fa728bdd70a2310fb8fbc82f84d056de0285ce3'
  (out/'scale-input.json').write_text(json.dumps(receipt)+'\n')
  run('scale-all','scale',49999,'all',scale,policy(400024))
  run('scale-range','scale',49999,'99999:2',scale,policy(400024))
 (out/'actual-score.json').write_text(json.dumps(results,indent=2)+'\n')
if __name__=='__main__':
 a=argparse.ArgumentParser();a.add_argument('binary',type=Path);a.add_argument('output',type=Path);a.add_argument('--scale',action='store_true');x=a.parse_args();run_all(x.binary.resolve(),x.output,x.scale)
