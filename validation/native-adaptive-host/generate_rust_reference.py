"""Render exact RN reference constants from independent Fraction/Decimal JSON."""
from pathlib import Path
from fractions import Fraction
import json,struct
P=Path(__file__).resolve().parent
def bits(v):return f'f64::from_bits(0x{struct.unpack(">Q",struct.pack(">d",float(Fraction(v))))[0]:016x})'
def ar(a):return '['+', '.join(bits(v) for v in a)+']'
def phy(p):
 a=[p[k] for k in ['source_delivered_w','resistor_absorbed_w','capacitor_absorbed_w','inductor_absorbed_w','capacitor_stored_j','inductor_stored_j']]
 d=p.get('diode')
 e=p['energy']
 ds='None' if d is None else f'Some(({bits(d["absorbed_w"])},'+('None' if d['interval_work_j'] is None else 'Some('+bits(d['interval_work_j'])+')')+'))'
 es='None' if e is None else 'Some('+ar([e[k] for k in ['source_work_j','resistor_work_j','capacitor_change_j','inductor_change_j','capacitor_be_damping_j','inductor_be_damping_j']])+')'
 return 'PhysicalRef { p:'+ar(a)+', diode:'+ds+', energy:'+es+' }'
rows=json.loads((P/'physical_reference.json').read_text())
out=[]
for name,r in rows.items():
 states=[q for q in r['events'] if q['kind'] in ('initial','state')]
 at=[q for q in r['events'] if q['kind']=='attempt']
 out.append('const '+name.upper()+'_STATES: &[StateRef] = &[')
 for q in states:
  out.append('StateRef {time:'+bits(q['time'])+', x:'+ar(q['values'])+', lineage:'+str(q['lineage'])+', predecessor:'+('None' if q['kind']=='initial' else 'Some('+str(q['predecessor'])+')')+', role:"'+q.get('role','initial')+'", macro_index:'+str(q.get('macro',0))+', ph:'+phy(q['physical'])+'},')
 out.append('];')
 out.append('const '+name.upper()+'_ATTEMPTS: &[AttemptRef] = &[')
 for q in at:
  out.append('AttemptRef {start:'+bits(q['start'])+',target:'+bits(q['target'])+',mid:'+bits(q['mid'])+',cap:'+bits(q['cap'])+',h:'+bits(q['h'])+',lineages:['+str(q['coarse_lineage'])+','+str(q['mid_lineage'])+','+str(q['fine_lineage'])+'],prior:'+str(q['prior'])+',accepted:'+str(q['accepted']).lower()+',next_h:'+bits(q['next_h'])+',coarse:'+ar(q['coarse'])+',fine:'+ar(q['final'])+',difference:'+bits(q['difference'][1])+', physical:['+','.join(map(phy,q['trial_physical']))+']},')
 out.append('];')
 out.append('const '+name.upper()+': CaseRef = CaseRef{states:'+name.upper()+'_STATES,attempts:'+name.upper()+'_ATTEMPTS,status:"'+r['status']+'",issued:'+str(r['issued'])+',accepted:'+str(r['accepted'])+',rejected:'+str(r['rejected'])+',rounds:'+str(r['issued']+(name=='prefix_short_knot'))+'};')
(P/'reference.rs').write_text('\n'.join(out)+'\n')
