from pathlib import Path
from fractions import Fraction as F
import json, struct
p=Path(__file__).parent
names=['two_events','two_events_range','multichunk','multichunk_range','empty','early_finished','pending','incompatible']
def h(x):return int(x,16)
def rs(x):
    if x is None:return 'None'
    return f'Some({x})'
def boolean(x):return str(x).lower()
def record(name,d):
    return name+'{'+','.join(f'{k}:{v}' for k,v in d.items())+'}'
def owner(v):
    return record('Owner',dict(slot=v[0],generation=v[1]))
def row(v):return '['+','.join(map(owner,v))+']'
def status(d):
    s=d['status']
    if s=='stopped':
        label=d['stop_reason'];label={'finished':'Finished','refined_interval_clear':'RefinedIntervalClear'}.get(label,label)
        return f'Status::Stopped(StopReason::{label})'
    return 'Status::'+{'segment_ready':'SegmentReady','endpoint_ready':'EndpointReady','restart_pending':'RestartPending','complete':'Complete'}[s]
def variant(typ,s):
    return typ+'::'+''.join(w.capitalize() for w in s.split('_'))
def optvariant(typ,s):return 'None' if s is None else rs(variant(typ,s))
def work(w):return record('Work',w) if w is not None else None
def bracket(b):
    if b is None:return None
    return record('Bracket',{k:h(v) if k.endswith('_bits') else v for k,v in b.items()})
def header(d):
    r={k:d[k] for k in ['nodes','devices','unknowns','diode_devices','left_knots','right_knots','row_count','observe_start','observe_count']}
    for k in ['source_owner_ids','structure_owner_ids','left_drive_owner_ids','right_drive_owner_ids']:r[k]=row(d[k])
    r['branch_kind_owner_id']=rs(owner(d['branch_kind_owner_id']) if d['branch_kind_owner_id'] else None)
    r['initial_time_bits']=h(d['initial_time_bits']);r['index']=d['observe_start'];r['unit']='Unit::Volt' if d['observe_start']<d['nodes'] else 'Unit::Ampere'
    return record('Header',r)
def action(d):
    r={k:d[k] for k in ['action','ordinal_before','ordinal_after']}
    r['result']=variant('ActionResult',d['result']);r['status']=status(d);r['controller_outcome']=optvariant('ControllerOutcome',d['controller_outcome'])
    r['crossing']=rs(str(d['crossing']) if d['crossing'] else None);r['bracket']=rs(bracket(d['bracket']))
    for k in ['retained','event_committed','begin_committed']:r[k]=boolean(d[k])
    for k in ['selection','active_selection_work','event_publication']:r[k]=rs(work(d[k]))
    r['event_lineage']=rs(d['event_lineage']);r['begin_work']=rs('['+','.join(map(work,d['begin_work']))+']' if d['begin_work'] else None)
    r['failure']=optvariant('Failure',d['failure']);return record('Action',r)
def state(d):
    r={k:d[k] for k in ['ordinal','lineage','step_index','lower_knot_index','upper_knot_index','physical_authorized']}
    r['action']=rs(d['action']);r['role']=variant('Role',d['role']);r['committed']=boolean(d['committed'])
    r['side']='Side::Left' if d['side']=='L' else 'Side::Right'
    r['method']='Method::'+{'be':'BackwardEuler','event':'Event','initial':'Initial'}[d['method']]
    r['time_bits']=h(d['time_bits']);r['h_bits']=rs(h(d['h_bits']) if d['h_bits'] else None)
    r['predecessor']=rs(d['predecessor']);r['x_owner_id']=owner(d['x_owner_id']);r['sample']=variant('Sample',d['sample'])
    r['disposition']='Disposition::'+{'repinned-adequate':'RepinnedAdequate','moved-corrected':'MovedCorrected'}[d['disposition']]
    return record('State',r)
def end(d):
    r={k:v for k,v in d.items() if k not in ['schema','kind','scope','outcome','complete','status','stop_reason','time_bits','lte','verified_external']}
    r['outcome']=variant('Outcome',d['outcome']);r['status']=status(d);r['complete']=boolean(d['complete']);r['time_bits']=h(d['time_bits']);return record('End',r)
out=['// Independently captured exact published producer metadata; not decoder output.']
for name in names:
    frames=[json.loads(l) for l in (p/'fixtures'/f'{name}.ndjson').read_text().splitlines()]
    raw=(p/'fixtures'/f'{name}.ndjson').read_text().splitlines()
    ref=[];curr=None;vals=[];head=frames[0]
    for d,l in zip(frames,raw):
        k=d['kind']
        if k=='header':ref.append('Ref::Header('+header(d)+')')
        elif k=='action':ref.append('Ref::Action('+action(d)+')')
        elif k=='state_begin':
            curr=d;vals=[]
            # Compact source substrings preserve exact raw object bytes, not json reconstruction.
            non=l.split('"nonlinear":',1)[1].split(',"physical_authorized":',1)[0]
            phy=l.split('"physical":',1)[1][:-1]
            ref.append('Ref::State('+state(d)+',r#"'+non+'"#,r#"'+phy+'"#)')
        elif k=='observations': vals += [h(v['bits']) for v in d['values']]
        elif k=='state_end':
            assert len(vals)==head['observe_count']
            # Independent analytic oracle: common-mode pairs, genuine V||C left-only.
            t=F(curr['time']);side=curr['side'];n=head['nodes']
            if name=='incompatible':x=[F(1),1+8*t,F(-1),F(0)]
            else:
                S=(1 if side=='L' else 2)+8*t
                x=[S+1-(i%2) for i in range(n)]+[F(0)]*(head['unknowns']-n)
            actual=[struct.unpack('>d',v.to_bytes(8,'big'))[0] for v in vals]
            expected=x[head['observe_start']:head['observe_start']+head['observe_count']]
            assert all(abs(a-float(b))<=64*2**-52*max(1,abs(float(b))) for a,b in zip(actual,expected)),(name,curr,actual,expected)
            ref.append('Ref::Point('+state(curr)+',&['+','.join(map(str,vals))+'])')
        elif k=='end':ref.append('Ref::End('+end(d)+')')
    out.append('const '+name.upper()+': &[Ref]=&[\n'+',\n'.join(ref)+'\n];')
(p/'reference.rs').write_text('\n'.join(out)+'\n')
