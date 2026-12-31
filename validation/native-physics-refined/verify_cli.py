"""Independent actual schema3 CLI end-to-end scorer; no product parser or solver import."""
import argparse,hashlib,json,re,struct,subprocess,sys
from fractions import Fraction as F
from pathlib import Path
from oracle import be,read64,REL
D=Path(__file__).resolve().parent;FIX=D/'fixtures'
REF=json.loads((D/'reference.json').read_text());SCALE=json.loads((D/'scale-reference.json').read_text());PARENT=json.loads((D/'published-parent-direct-observations.json').read_text())
HEX=re.compile(r'[0-9a-f]{16}\Z')
WORK=['prepaid','authorized','unused','actions','refills','barriers']
COUNTS=['directions_issued','directions_completed','trials_issued','trials_completed','accepted_iterations','rejected_trials']
HEADER=['schema','kind','scope','format','nodes','devices','unknowns','targets','observe_start','observe_count','selection','physical_refinement','source_owner_ids','structure_owner_ids','plan_owner_ids','policy']
BEGIN=['schema','kind','ordinal','time_bits','time','method_tag','method','lineage','predecessor','older','observe_start','observe_count','sample','disposition','repair_expected','nonlinear','selection','physical']
REPAIR=['schema','kind','ordinal','first_x_owner','final_x_owner','witness','first_audit','first_counts','eligibility_work','repair_direction_issued','decision','decision_within','decision_strict_descent']
OBS=['schema','kind','ordinal','first_index','count','values']
STATE_END=['schema','kind','ordinal','observe_count']
END=['schema','kind','scope','accepted_prefix','emitted_prefix','response_before_end','work_spent','payload_before_end','peak_resident_bytes','limits','verified_external','lte','active_ordinal','state_begin_emitted','observations_emitted','repair_expected','repair_emitted']
SCOPE='native-scheduled-discrete-refined-observations-v3'
def pairs(items):
 z=dict(items);assert len(z)==len(items),'duplicate key';return z
def parse(raw):
 assert raw.endswith(b'\n') and len(raw)<=4096 and b'\r' not in raw
 return json.loads(raw,object_pairs_hook=pairs)
def keys(o,expected):assert list(o)==expected,(list(o),expected)
def uint(x):assert type(x) is int and 0<=x<2**128;return x
def hx(s):assert isinstance(s,str) and HEX.fullmatch(s);return read64(s)
def rawnum(x):return F.from_float(float(x))
def exact_float(word,x):assert bytes.fromhex(word)==struct.pack('>d',x),(word,x)
def near(actual,ideal,scale=None):
 actual=rawnum(actual);scale=abs(ideal) if scale is None else scale
 assert abs(actual-ideal)<=128*F(1,2**52)*scale,(actual,ideal,scale)
def work(w):
 keys(w,WORK)
 for n in w.values():uint(n)
 assert w['prepaid']==w['authorized']+w['unused'];return w
def counts(c):
 keys(c,COUNTS)
 for n in c.values():uint(n)
 assert c['directions_completed']<=c['directions_issued'] and c['trials_completed']<=c['trials_issued']
 return c
def owner(o):assert isinstance(o,list) and len(o)==2 and 0<=uint(o[0])<2**32 and 0<uint(o[1])<2**64
def evidence(e,st,n):
 keys(e,REPAIR);assert e['ordinal']==st['ordinal'];owner(e['first_x_owner']);owner(e['final_x_owner']);assert e['first_x_owner']!=e['final_x_owner']
 w=e['witness'];keys(w,['record','branch_row','signed_lower_bits','signed_upper_bits','defect_upper_bits','local_scale_bits','threshold_bits'])
 assert uint(w['record'])<st['_devices'];assert uint(w['branch_row'])<n
 lo,hi,defect,scale,threshold=map(hx,[w[k] for k in ['signed_lower_bits','signed_upper_bits','defect_upper_bits','local_scale_bits','threshold_bits']])
 assert lo<=hi and defect>=max(abs(lo),abs(hi)) and scale>0 and defect>threshold
 exact_float(w['threshold_bits'],float(REL*scale))
 a=e['first_audit'];keys(a,['stage','index','lengths','requested_bytes','actual_capacity_bytes','work'])
 assert a['stage']=='Device' and a['index']==w['record'];assert len(a['lengths'])==len(a['requested_bytes'])==len(a['actual_capacity_bytes'])==2
 for r,c in zip(a['requested_bytes'],a['actual_capacity_bytes']):assert uint(c)>=uint(r)
 work(a['work']);old=counts(e['first_counts']);new=counts(st['nonlinear'])
 assert all(new[k]==old[k]+1 for k in COUNTS[:-1]) and new['rejected_trials']==old['rejected_trials']
 assert work(e['eligibility_work'])==dict(prepaid=64,authorized=64,unused=0,actions=1,refills=1,barriers=1)
 q=e['decision'];keys(q,['checked_rows','outcome','bounds','work'])
 assert q['checked_rows']==n and q['outcome']=='WithinRepresentedTolerance'
 b=q['bounds'];keys(b,['old_lower_bits','old_upper_bits','new_lower_bits','new_upper_bits'])
 for v in b.values():assert len(v)==2
 ol,ou,nl,nu=([hx(v) for v in b[k]] for k in b)
 assert all(0<=a<=b for a,b in zip(ol,ou)) and all(0<=a<=b for a,b in zip(nl,nu))
 # Fixed scales 1/1: global max grouped magnitude (actual old classifier).
 assert max(nu)<max(ol)
 dw=work(q['work']);assert dw['authorized']==45*n+128 and dw['actions']==n+1
 assert e['repair_direction_issued'] is True and e['decision_within'] is True and e['decision_strict_descent'] is True
 if st['ordinal']==8 and st.get('_case')=='rc':
  assert w['record']==1 and w['branch_row']==1
  assert [w[k] for k in ['signed_lower_bits','signed_upper_bits','defect_upper_bits']]==['3cb0000000000000']*3
  assert w['local_scale_bits']=='3cc8000000000000' and w['threshold_bits']=='39e8000000000000'
  assert old==dict(zip(COUNTS,[1,1,1,1,1,0]))
  assert a['work']['authorized']==706 and q['bounds']['new_upper_bits']==['0000000000000000']*2
def compare_rc(k,vals,prev,st):
 assert len(vals)==2
 v,z=map(hx,vals);I=REF['ideal'][k]['drive']['bits'];ph=st['physical']
 if k==0:
  assert v==z==0;return
 o=be(prev[0],vals[0],vals[1],I)
 q=PARENT[k-1];assert (prev[0],vals[0],vals[1])==(q['previous'],q['voltage'],q['current']),'same genuine scheduled lower trajectory'
 fudge=1+4*F(1,2**52)
 assert abs(o['kcl_defect'])<=REL*o['kcl_scale']*fudge
 assert abs(o['storage_defect'])<=REL*o['storage_scale']*fudge
 for field,k2 in [('source_delivered_w','source_work'),('resistor_absorbed_w','resistor_work'),('capacitor_absorbed_w','branch_work'),('capacitor_stored_j','stored_energy')]:near(ph[field],o[k2])
 en=ph['energy'];assert en['kind']=='be'
 for field,k2 in [('source_work_j','source_work'),('resistor_work_j','resistor_work'),('capacitor_change_j','storage_change'),('capacitor_be_damping_j','damping')]:near(en[field],o[k2])
 assert abs(en['energy_balance_j'])<=en['energy_allowance_j'] and en['max_storage_energy_defect_j']<=en['energy_allowance_j']
 if k==8:
  assert prev[0]==REF['authentic_t8_previous_bits']
  assert abs(z-o['reference_i'])<=REL*abs(o['reference_i'])
  assert o['reference_i']==hx(REF['authentic_t8_exact_current_bits'])
  assert o['reference_v']==hx(REF['authentic_t8_exact_voltage_bits'])
def same_state(st):
 return {k:v for k,v in st.items() if k not in ('observe_start','observe_count','_devices','_case')}
def same_repair(e):
 return {k:v for k,v in e.items() if k not in ('first_x_owner','final_x_owner')}
def score(path,kind,fmt,select,extent,expected_full,base=None):
 n=200000 if kind=='scale' else 2;nodes=100000 if kind=='scale' else 1;dev=399999 if kind=='scale' else 3
 targets={'rc':18,'ramp':6,'ratio':3,'exterior':4,'scale':5}[kind]
 start,count=(0,n) if select=='all' else tuple(map(int,select.split(':')))
 times={'rc':list(range(18)),'ramp':[0,1,2,2.5,4,5.5],'ratio':[0,1,3],'exterior':[0,1,2,4],'scale':[0,.5,1,1.5,2]}[kind]
 tags={'rc':[0]+[1]*17,'ramp':[0,1,2,2,1,2],'ratio':[0,1,2],'exterior':[0,1,2,1],'scale':[0,1,2,1,2]}[kind]
 states=[];prior=None;active=None;position=None;repair=None;recorded=0;offset=0;frames=0;footer=False
 with path.open('rb') as f:
  for raw in f:
   assert not footer
   o=parse(raw);assert o['schema']==3
   k=o['kind'];frames+=1
   if frames==1:
    keys(o,HEADER);assert (k,o['scope'],o['format'],o['nodes'],o['devices'],o['unknowns'],o['targets'])==('header',SCOPE,'NVMNA001' if fmt=='binary' else 'NVMNATEXT1',nodes,dev,n,targets)
    assert (o['observe_start'],o['observe_count'],o['selection'],o['physical_refinement'])==(start,count,'all' if select=='all' else 'range','one-full-strict-descent')
    for label in ('source_owner_ids','structure_owner_ids','plan_owner_ids'):
     assert len(o[label])==2
     for x in o[label]:owner(x)
   elif k=='state_begin':
    keys(o,BEGIN);assert active is None;ordinal=len(states);assert o['ordinal']==ordinal and ordinal<expected_full
    assert (o['observe_start'],o['observe_count'],o['method_tag'])==(start,count,tags[ordinal])
    exact_float(o['time_bits'],times[ordinal]);exact_float(o['time_bits'],o['time'])
    assert o['lineage']==ordinal+1 and o['predecessor']==(None if ordinal==0 else ordinal)
    assert o['older']==(ordinal-1 if tags[ordinal]==2 else None)
    assert o['method'] in (['initial'] if tags[ordinal]==0 else ['be'] if tags[ordinal]==1 else ['bdf2-fixed','bdf2-variable'])
    assert type(o['repair_expected']) is bool and type(o['nonlinear']['accepted_iterations']) is int
    if ordinal==0 or kind!='rc' or ordinal<8:assert o['repair_expected'] is False
    if kind=='rc' and ordinal==8:assert o['repair_expected'] is True
    assert work(o['selection'])['authorized']==16
    ph=o['physical'];assert all(0<=ph[x]<=float(REL) for x in ['max_kcl_relative','max_voltage_source_relative','max_storage_relative'])
    if kind=='scale':
     assert (ph['source_delivered_w'],ph['resistor_absorbed_w'],ph['capacitor_absorbed_w'],ph['capacitor_stored_j'])==(100000,100000,0,50000)
     if ordinal:assert ph['energy']['energy_balance_j']==0
    active=o;active['_devices']=dev;active['_case']=kind;position=start;repair=None;vals=[]
   elif k=='physical_refinement':
    assert active is not None and active['repair_expected'] and position==start and repair is None
    evidence(o,active,n);repair=o
   elif k=='observations':
    keys(o,OBS);assert active is not None and ((repair is not None)==active['repair_expected'])
    assert o['ordinal']==active['ordinal'] and o['first_index']==position and o['count']==min(32,start+count-position) and o['count']>0
    assert len(o['values'])==o['count']
    for row in o['values']:
     keys(row,['index','unit','bits','value']);assert row['index']==position and row['unit']==('V' if position<nodes else 'A')
     exact_float(row['bits'],row['value'])
     if kind=='scale':assert row['bits']==('3ff0000000000000' if position<nodes else '0000000000000000')
     elif kind=='ramp':
      want=F(times[active['ordinal']] if position==0 else 1);assert abs(hx(row['bits'])-want)<=REL*abs(want)
     elif kind=='ratio':assert hx(row['bits'])==0
     elif kind=='exterior':assert hx(row['bits'])==0
     if kind!='scale':vals.append(row['bits'])
     position+=1;recorded+=1
   elif k=='state_end':
    keys(o,STATE_END);assert active is not None and o['ordinal']==active['ordinal'] and o['observe_count']==count and position==start+count and ((repair is not None)==active['repair_expected'])
    if base is not None and kind!='scale':
     a,ev,previous_values=base[len(states)];assert same_state(active)==a;assert (same_repair(repair) if repair else None)==ev;assert vals==previous_values[start:start+count]
    if kind=='rc' and select=='all':compare_rc(len(states),vals,prior,active);prior=vals
    states.append((same_state(active),same_repair(repair) if repair else None,vals))
    active=None
   elif k=='end':
    keys(o,END);assert active is None and expected_full==targets and len(states)==targets
    assert (o['scope'],o['accepted_prefix'],o['emitted_prefix'],o['response_before_end'],o['payload_before_end'])==(SCOPE,targets,targets,offset,extent+offset)
    assert (o['verified_external'],o['lte'],o['active_ordinal'],o['state_begin_emitted'],o['observations_emitted'],o['repair_expected'],o['repair_emitted'])==(False,False,None,False,0,False,False)
    footer=True
   else:raise AssertionError(k)
   offset+=len(raw)
 assert active is None and len(states)==expected_full and footer==(expected_full==targets)
 assert recorded==expected_full*count
 return states,{'frames':frames,'bytes':offset,'observations':recorded,'repair_ordinals':[i for i,(_,r,_) in enumerate(states) if r]}
CAP=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576']
LARGE=['--resident-bytes','1073741824','--work-credits','100000000000','--payload-bytes','536870912','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','67108864','--response-bytes','268435456']
def args(exe,deck,fmt,sel,refined,large=False):
 out=[str(exe),'native-physics',str(deck),'--format',fmt,'--original-defect']
 if refined:out+=['--physical-refinement']
 out+=['--observe-all'] if sel=='all' else ['--observe-range',sel]
 return out+(LARGE if large else CAP)
def run(cmd,out):
 err=out.with_suffix('.stderr')
 with out.open('wb') as f,err.open('wb') as e:r=subprocess.run(cmd,stdout=f,stderr=e)
 out.with_suffix('.status').write_text(str(r.returncode)+'\n')
 return r.returncode,err.read_text()
def diagnostic(s):return dict(re.findall(r'(\w+)=([^\s]+)',s))
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path);p.add_argument('--logs',type=Path,required=True);p.add_argument('--disabled-cli',type=Path);p.add_argument('--scale',choices=['none','range','all'],default='range');ns=p.parse_args()
 cli=ns.cli.resolve();logs=ns.logs.resolve();logs.mkdir(parents=True,exist_ok=True);base=None;summary={}
 for fmt,suffix in [('binary','nvmna'),('text','txt')]:
  deck=FIX/f'nonmonotonic_rc.{suffix}'
  out=logs/f'strict-{fmt}.ndjson';status,err=run(args(cli,deck,fmt,'all',False),out)
  assert status==2 and out.read_bytes()==(FIX/f'nonmonotonic-{fmt}.ndjson').read_bytes()
  assert err==(FIX/f'nonmonotonic-{fmt}.stderr').read_text()
  out=logs/f'refined-{fmt}-all.ndjson';status,err=run(args(cli,deck,fmt,'all',True),out);assert status==0 and not err
  state,s=score(out,'rc',fmt,'all',deck.stat().st_size,18,base);summary[f'rc-{fmt}-all']=s
  assert 8 in s['repair_ordinals'];base=state if base is None else base
  # Genuine range selection may not influence any lower numeric state/evidence.
  for sel in ('0:1','1:1'):
   out=logs/f'refined-{fmt}-{sel.replace(":","_")}.ndjson';status,err=run(args(cli,deck,fmt,sel,True),out);assert status==0 and not err
   _,s=score(out,'rc',fmt,sel,deck.stat().st_size,18,base);summary[f'rc-{fmt}-{sel}']=s
 for kind,file,targets,reason,ordinal,raw_time in [('ramp','rc_ramp',6,None,None,None),('ratio','ratio_refusal',2,'StepRatioOutOfRange',2,'4008000000000000'),('exterior','exterior_refusal',3,'OutOfRange',3,'4010000000000000')]:
  for fmt,suffix in [('binary','nvmna'),('text','txt')]:
   deck=FIX/f'{file}.{suffix}';out=logs/f'{kind}-{fmt}.ndjson';status,err=run(args(cli,deck,fmt,'all',True),out)
   _,s=score(out,kind,fmt,'all',deck.stat().st_size,targets);summary[f'{kind}-{fmt}']=s
   if reason:
    z=diagnostic(err);assert status==2 and (z['stage'],z['cause'],z['reason'],z['ordinal'],z['target_time_bits'])==('Advance','RefinedTrajectory',reason,str(ordinal),raw_time)
    assert (z['accepted_prefix'],z['emitted_prefix'],z['response_bytes'],z['active_ordinal'],z['repair_expected'],z['repair_emitted'],z['frame'])==(str(targets),str(targets),str(s['bytes']),'none','false','false','none')
   else:assert status==0 and not err
 missing=logs/'file-does-not-exist.nvmna'
 common=[str(cli),'native-physics',str(missing),'--format','binary']
 for i,flags in enumerate([['--physical-refinement','--observe'],['--physical-refinement','--observe','0'],['--physical-refinement','--physical-refinement','--observe-all'],['--physical-refinement'],['--physical-refinement','--observe-range','0:0'],['--physical-refinement','--observe-all','--observe-range','0:1']]):
  out=logs/f'options-{i}.ndjson';status,err=run(common+flags+CAP,out)
  assert status==2 and out.stat().st_size==0 and err.strip()=='native-physics stage=Options cause=InvalidOptions accepted_prefix=0 emitted_prefix=0 response_bytes=0',(flags,err)
 out=logs/'series-conflict.ndjson';status,err=run([str(cli),'workbench','native-physics-series',str(missing),'--format','binary','--observe-all','--physical-refinement','--series-index','0','--series-input-bytes','65536','--series-output-bytes','65536']+CAP,out)
 assert status==2 and out.stat().st_size==0 and err.strip()=='native-physics-series cause=InvalidOptions offset=0 received_bytes=0 committed_bytes=0 complete_prefix=0 projected_bytes=0 producer=none'
 if ns.disabled_cli:
  out=logs/'disabled.ndjson';status,err=run(args(ns.disabled_cli.resolve(),missing,'binary','all',True),out);assert status==2 and out.stat().st_size==0 and err.strip()=='native-physics disabled'
 if ns.scale!='none':
  deck=logs/'connected100k.nvmna';generated=json.loads(subprocess.check_output([sys.executable,'-B',str(D/'generate_scale.py'),str(deck)]));assert generated==SCALE
  for sel in (['99999:2','all'] if ns.scale=='all' else ['99999:2']):
   out=logs/f'scale-{sel.replace(":","_")}.ndjson';status,err=run(args(cli,deck,'binary',sel,True,True),out);assert status==0 and not err
   _,s=score(out,'scale','binary',sel,deck.stat().st_size,5);summary[f'scale-{sel}']=s
 (logs/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
