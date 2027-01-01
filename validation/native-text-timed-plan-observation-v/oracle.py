"""Independent Fraction and standard-library NDJSON scorer for real CLI output.
Usage: oracle.py file.ndjson full|range|scale|scale-range|failure|initial
Only verifies provided actual stream; never fabricates solver output.
"""
from fractions import Fraction as F
from pathlib import Path
import json,sys,struct,math
kind=sys.argv[2] if len(sys.argv)>2 else 'full'
raw=Path(sys.argv[1]).read_bytes(); records=raw.splitlines(keepends=True);obj=[json.loads(x,object_pairs_hook=dict) for x in records]
assert all(x.endswith(b'\n') for x in records)
h=obj[0];e=obj[-1];assert h['schema']==6 and h['kind']=='header';assert e['kind']=='end';assert e['response_before_end']==e['flushed_before_end']==sum(map(len,records[:-1]));assert not e['lte'] and not e['verified_external']
def bits(x):return f'{struct.unpack(">Q",struct.pack(">d",x))[0]:016x}'
def near(a,b):assert math.isfinite(a) and abs(a-float(b))<=64*2**-52*max(1,abs(float(b)))
scale=kind.startswith('scale');failure=kind=='failure';initial=kind=='initial';N=100000 if scale else 1 if failure else 4
if scale:
 T=[0,1,1,2];M=[0,1,3,1];W=[F(300000)]*2+[F(175000)]*2;S=[None]*4;P=[0,0,1,1]
elif failure:
 T=[0,1];M=[0,1];W=[F(1)]*2;S=[None]*2;P=[0,0]
else:
 T=[0,1,1,2,2,3,4,4];M=[0,1,3,1,3,1,2,3];S=[1,2,3,4,3,4,5,5];P=[1,1,0,0,1,1,1,2];G=[1,1,F(1,2),F(1,2),1,1,1,1];W=[2*g*(F(s+1)**2+F(s)**2) for s,g in zip(S,G)]
 if initial:T,M,W,S,P=T[:1],M[:1],W[:1],S[:1],[0]
start,count=h['observe_start'],h['observe_count'];assert count>0 and start+count<=h['unknowns'];idx=1;lineages=[];seen={}
for k,(t,m,w,s,p) in enumerate(zip(T,M,W,S,P)):
 q=obj[idx];idx+=1;assert q['kind']=='state_begin' and q['ordinal']==q['step_index']==k and q['committed'];assert q['time_bits']==bits(t) and q['time']==t;assert q['method']==q['role']==['initial','be','bdf2','event'][m];assert q['predecessor']==(lineages[-1] if lineages else None);assert q['older_lineage']==(lineages[-2] if m==2 else None);lineages.append(q['lineage']);assert q['h_bits']==(None if m in(0,3) else bits(1));ids=q['drive_owner_ids'];assert q['program_schema']==2
 if p in seen:assert ids==seen[p]
 else:assert ids not in seen.values();seen[p]=ids
 assert q['schedule_selection']['ordinal']==k and q['schedule_selection']['method_tag']==m and q['schedule_selection']['work']['authorized']==16
 if m==3:assert q['roster_selection']['schedule_ordinal']==k and q['roster_selection']['right_drive_owner_ids']==ids
 else:assert q['roster_selection'] is None
 ph=q['physical'];near(ph['source_delivered_w'],w);near(ph['resistor_absorbed_w'],w);near(ph['capacitor_stored_j'],0 if scale else F(1,2) if failure else 1);assert (ph['energy'] is None)==(m in (0,3))
 i=start
 while i<start+count:
  q=obj[idx];idx+=1;n=min(32,start+count-i);assert q['kind']=='observations' and q['ordinal']==k and q['first_index']==i and q['count']==n and len(q['values'])==n
  for v in q['values']:
   assert v['index']==i and v['unit']==('V' if i<N else 'A') and v['bits']==bits(v['value']);want=1+(i%2) if scale else [1,-1,0][i] if failure else [s+1,s,s+1,s,0,0][i];near(v['value'],want)
   if scale:assert v['bits']==bits(want)
   i+=1
 q=obj[idx];idx+=1;assert q['kind']=='state_end' and q['ordinal']==k and q['observe_count']==count
if failure:q=obj[idx];idx+=1;assert q['kind']=='failure' and q['attempted_ordinal']==2 and q['current_step_index']==1 and q['class']=='event' and q['cause']=='acceptance'
assert idx==len(obj)-1;assert e['accepted_prefix']==e['emitted_prefix']==len(T);assert e['committed_event_prefix']==e['emitted_event_prefix']==M.count(3);assert e['attempted_pulls']==len(T);assert e['complete']==e['terminal_confirmed']==e['exhausted']==(not failure)
print(f'actual schema6 {kind}: {len(T)} states, {count*len(T)} observed values, {len(obj)} frames PASS')
