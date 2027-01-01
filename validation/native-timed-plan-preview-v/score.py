"""Score actual parent producer bytes, never manufacture a successful recording.
Usage: python score.py genuine-producer.ndjson"""
from pathlib import Path
from fractions import Fraction as F
from decimal import Decimal
import hashlib,json,math,struct,sys
D=Path(__file__).parent
ref=json.loads((D/'reference.json').read_text())
data=Path(sys.argv[1]).read_bytes()
lines=data.splitlines(keepends=True)
assert all(0<len(line)<=4096 and line[-1:]==b'\n' for line in lines)
stream=[json.loads(line,parse_float=Decimal) for line in lines]
fmt=lambda x:struct.pack('>d',float(x)).hex()
number=lambda bits:struct.unpack('>d',bytes.fromhex(bits))[0]
def lookup_cost(index,count):
    lo,hi,c=0,count,0
    while lo<hi:
        mid=(lo+hi)//2;c+=1
        if mid==index:return c*64
        if index<mid:hi=mid
        else:lo=mid+1
    raise AssertionError(index)
def owner(x):
    assert len(x)==2 and 0<=x[0]<2**32 and 0<x[1]<2**64
    return x[0]
H=stream[0]
assert H['schema']==6 and H['kind']=='header' and H['scope']=='timed-plan-discrete' and H['format']=='NVMNATEXT4'
for k,v in dict(nodes=4,devices=12,unknowns=6,diode_devices=0,program_count=2,initial_program_index=0,schedule_count=49,event_rows=24,initial_time_bits=fmt(0),observe_start=0,observe_count=6).items(): assert H[k]==v,(k,H[k],v)
fixed=H['source_owner_ids']+H['structure_owner_ids']+H['schedule_owner_ids']+[H['branch_kind_owner_id']]
known={0:H['initial_drive_owner_ids']}
assert len(set(map(owner,fixed+known[0])))==10
cost=256
assert len(stream)==149
for row in ref['rows']:
    k,t,p,m=row['ordinal'],row['time'],row['program'],row['method']
    B,O,E=stream[1+3*k:4+3*k]
    assert [r['kind'] for r in [B,O,E]]==['state_begin','observations','state_end'] and all(r['schema']==6 for r in [B,O,E]),k
    assert B['ordinal']==O['ordinal']==E['ordinal']==B['step_index']==k and B['lineage']==k+1
    assert B['role']==B['method']==m.lower() and B['committed'] is True and B['time_bits']==fmt(t) and F(B['time'])==t
    assert B['predecessor']==(k if k else None) and B['older_lineage'] is None and B['h_bits']==(fmt(1) if row['h'] else None),k
    assert B['program_schema']==2 and B['observe_start']==0 and B['observe_count']==E['observe_count']==6
    if p not in known:known[p]=B['drive_owner_ids']
    assert B['drive_owner_ids']==known[p],k
    assert len(set(map(owner,fixed+known[0]+known.get(1,[]))))==10+3*(1 in known)
    assert owner(B['x_owner_id']) not in set(map(owner,fixed+known[0]+known.get(1,[])))
    S=B['schedule_selection']; W=S['work']
    assert S['ordinal']==k and S['target_time_bits']==fmt(t) and S['method_tag']==dict(Initial=0,BE=1,Event=3)[m]
    assert W['authorized']==16 and W['prepaid']==W['authorized']+W['unused']
    R=B['roster_selection']
    if m=='Event':
        i=t-1
        assert R['row_index']==i and R['schedule_ordinal']==k and R['right_drive_owner_ids']==known[p]
        w=R['work'];assert w['authorized']==lookup_cost(i,24) and w['prepaid']==w['authorized']+w['unused']
        assert p!=ref['rows'][k-1]['program'] and t==ref['rows'][k-1]['time']
        assert abs(F(row['values'][0])-F(ref['rows'][k-1]['values'][0]))==1
    else:assert R is None
    if t in ref['knots']:
        j=ref['knots'].index(t)
        assert (B['sample'],B['lower_knot_index'],B['upper_knot_index'])==('exact',j,j)
    else:
        j=t//8
        assert (B['sample'],B['lower_knot_index'],B['upper_knot_index'])==('interpolated',j,j+1)
    N=B['nonlinear']
    if k:
        assert B['disposition']=='moved-corrected' and N['accepted_iterations']>=1,(k,N)
    else:assert B['disposition']=='repinned-adequate' and N['accepted_iterations']==0
    assert B['physical_authorized']>0
    assert O['first_index']==0 and O['count']==6 and len(O['values'])==6
    for i,(actual,expect) in enumerate(zip(O['values'],row['values'])):
        assert actual['index']==i and actual['unit']==('V' if i<4 else 'A')
        v=number(actual['bits'])
        assert math.isfinite(v) and fmt(actual['value'])==actual['bits'] and F(v)==F(expect),(k,i,v,expect)
    P=B['physical']; power=F(row['power'])
    for key,value in dict(max_kcl_a=0,max_kcl_relative=0,max_voltage_source_relative=0,max_storage_relative=0,source_delivered_w=power,resistor_absorbed_w=power,capacitor_absorbed_w=0,inductor_absorbed_w=0,power_balance_w=0,capacitor_stored_j=1,inductor_stored_j=0).items():assert F(P[key])==value,(k,key,P[key],value)
    if m!='BE':assert P['energy'] is None
    else:
        e=P['energy'];assert e['kind']=='be' and F(e['source_work_j'])==F(e['resistor_work_j'])==power
        for key in ['capacitor_change_j','inductor_change_j','capacitor_be_damping_j','inductor_be_damping_j','energy_balance_j','reciprocal_mismatch_bound','max_storage_energy_defect_j']:assert F(e[key])==0,(k,key)
        assert e['energy_allowance_j']>0
    cost+=256+(64 if m=='Event' else 0)+128+8*6+128
T=stream[-1]
assert T['kind']=='end' and T['schema']==6 and T['outcome']=='complete' and T['scope']=='timed-plan-discrete'
for key,value in dict(complete=True,exhausted=True,terminal_confirmed=True,last_step_index=48,accepted_prefix=49,emitted_prefix=49,committed_event_prefix=24,emitted_event_prefix=24,attempted_pulls=49,failure_emitted=False,time_bits=fmt(24),lte=False,verified_external=False).items():assert T[key]==value,(key,T[key],value)
assert T['response_before_end']==T['flushed_before_end']==sum(map(len,lines[:-1]))
assert T['payload_before_end']>=T['response_before_end'] and T['work_spent']>=cost+192
print('PASS actual states=49 scalar_observations=294 committed_events=24 frames=149 bytes='+str(len(data))+' sha256='+hashlib.sha256(data).hexdigest())
