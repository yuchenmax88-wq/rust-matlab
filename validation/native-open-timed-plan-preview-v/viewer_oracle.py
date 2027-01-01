"""Independent raw parent schema7 oracle: exhaustive full-prefix class bins.
External test oracle only, not used by the viewer."""
from pathlib import Path
import hashlib,json,struct
import argparse
arg=argparse.ArgumentParser();arg.add_argument('corpus',type=Path);arg.add_argument('manifest',type=Path);ARGS=arg.parse_args();D=ARGS.corpus
def b(x):return int(x,16) if x is not None else 0
def val(p):return struct.unpack('>d',b(p['bits']).to_bytes(8,'big'))[0]
def cl(p):return int(p['method']=='event')
def method(p):return ['initial','be','bdf2','event'].index(p['method'])
def sample(points,budget):
    shift=0
    for end in range(1,len(points)+1):
        while True:
            bins={}
            for p in points[:end]:
                k=(p['ordinal']>>shift if shift<64 else 0,cl(p))
                bins.setdefault(k,[]).append(p)
            selected={}
            for group in bins.values():
                for x in (group[0],group[-1],min(group,key=val),max(group,key=val)):
                    selected[x['ordinal']]=x
            if len(selected)<=budget:break
            shift+=1
            assert shift<=64
    return shift,[selected[k] for k in sorted(selected)]
def flatten(owners):return [v for q in owners for v in q]
def words(x):return [x&((1<<64)-1),x>>64]
def proof(p):
    result=[p['ground_root'],p['open_devices'],*words(p['gauge_authorized']),p['csc_nnz'],*p['csc_ptr_owner'],*p['csc_row_owner'],*p['csc_value_owner'],*words(p['canonical_prepaid']),['','singleton','weakly_chained_dominant'].index(p['rank']),*words(p['rank_authorized'])]
    assert len(result)==16
    return result
def fields(p):
    before=p['before']
    right=[p['ordinal'],b(p['time_bits']),p['index'],int(p['unit']=='A'),b(p['bits']),method(p),p['lineage'],int(p['predecessor'] is not None),p['predecessor'] or 0,int(p['older_lineage'] is not None),p['older_lineage'] or 0,*p['x_owner_id'],int(p['h_bits'] is not None),b(p['h_bits']),*flatten(p['drive_owner_ids']),int(before is not None)]
    left=[before['ordinal'],b(before['time_bits']),b(before['bits']),before['lineage'],method(before),*before['x_owner_id'],*flatten(before['drive_owner_ids'])] if before else [0]*13
    assert len(right+left)==35
    return list(map(str,right+left+[1]+proof(p['open_proof'])+[int(before is not None)]+(proof(before['open_proof']) if before else [0]*16)))
classes=['','auth','roster_select','schedule','program','initial','input','advance','event']
causes=['','ledger','schedule','drive','input','wrong_permit_context','invariant','acceptance','program','sample','missing_history','old_program','right_program','open_diagnostic']
codes=['','ForeignContext','WrongJob','WrongSource','Empty','Shape','Overflow','OutOfRange','NotIncreasing','UnsupportedDevice','NonFinite','NoKnot','NonPositiveConductance','LengthMismatch','InvalidMethodTag','InvalidMethodPhase','EventTimeMismatch','ForeignRoster','CountOverflow','BorrowedBytesOverflow','MissingRow','ExtraRow','MisalignedRow','SameProgram','Invariant','MissingRightProgram','UnexpectedRightProgram','NegativeConductance','OpenAdmissionRequired']
stages=['','entry','bind','metadata','scan','select','seal','ordinals','times','values','time_validation','lookup','row','bracket','next_knot','validate_time','sample','evaluate','solve','physical','repin','publish','gauge','canonical','rank','invariant']
diagnostic_labels=['','floating','singular_witness','unproven','gauge_error','canonical_error','rank_error','invariant','lower']
rank_outcomes=['','proven','singular_witness','unproven']
singular_codes=['','EmptyColumn','EmptyRow','ReducedEmptyRow']
unproven_codes=['','ActiveSetMismatch','MissingDiagonal','DominanceBoundOverflow','NotWeaklyDominant','UnreachableStrictRow']
def case(name,index,budget):
    path=D/(name+'.ndjson');raw=path.read_bytes();frames=[json.loads(l) for l in raw.splitlines()]
    assert all(f['schema']==7 for f in frames);h,e=frames[0],frames[-1];ps=[];failure=None;s=None;selected=None;delivered=0
    for d in frames:
        k=d['kind']
        if k=='state_begin':s=d;selected=None
        if k=='observations':
            for q in d['values']:
                if q['index']==index:selected=q
        if k=='state_end':
            assert selected is not None
            p={**s,**selected,'before':None}
            if cl(p):
                before=ps[-1]
                assert before['ordinal']+1==p['ordinal'] and before['time_bits']==p['time_bits'] and before['lineage']==p['predecessor'] and before['drive_owner_ids']!=p['drive_owner_ids']
                p['before']={k:v for k,v in before.items() if k!='before'}
            ps.append(p)
        if k=='failure':failure=d
        if k not in ['observations']:delivered+=1
    shift,kept=sample(ps,budget)
    n=sum(map(cl,ps));m=sum(map(cl,kept))
    progress=[len(raw),len(raw),len(frames),len(ps),n,len(ps),n,delivered,len(ps),0,len(kept),None,shift,1 if len(kept)==len(ps) else 2,len(ps)-n,n,len(kept)-m,m,1,1,0,0,0,int(failure is not None),1,b(e['time_bits'])]
    header=[h['nodes'],h['unknowns'],h['devices'],h['diode_devices'],h['schedule_count'],h['observe_start'],h['observe_count'],index,int(index>=h['nodes']),h['program_count'],h['initial_program_index'],h['event_rows'],b(h['initial_time_bits'])]
    end=[0 if e['outcome']=='complete' else 2,*map(int,[e['complete'],e['exhausted'],e['terminal_confirmed']]),e['last_step_index'],e['accepted_prefix'],e['emitted_prefix'],e['committed_event_prefix'],e['emitted_event_prefix'],e['attempted_pulls'],int(e['failure_emitted']),e['response_before_end'],e['flushed_before_end'],e['work_spent']&((1<<64)-1),e['work_spent']>>64,e['payload_before_end'],e['peak_resident_bytes'],b(e['time_bits'])]
    f=None
    if failure:
        z=failure;s=z['schedule_selection'];r=z['roster_selection']
        f=[int(z['attempted_ordinal'] is not None),z['attempted_ordinal'] or 0,z['current_step_index'],classes.index(z['class']),causes.index(z['cause']),codes.index(z['code'] or ''),stages.index(z['lower_stage'] or ''),int(s is not None),s['ordinal'] if s else 0,b(s['target_time_bits']) if s else 0,s['method_tag'] if s else 0,int(r is not None),r['row_index'] if r else 0,r['schedule_ordinal'] if r else 0,int(z['lookup_active_work'] is not None),int(z['schedule_error'] is not None)]
        d=z['open_diagnostic'];f += [int(d is not None)]
        if d is None: f += [0]*48
        else:
            g,c,r,active=(d[k] for k in ('gauge','canonical','rank','active'))
            f += [diagnostic_labels.index(d['cause']),int(g is not None)]
            f += ([1 if g['outcome']=='referenced'else 2,g['ground_root'],int('node'in g),g.get('node',0),g.get('component_root',0),g['open_devices'],*words(g['authorized'])] if g else [0]*8)
            f += [int(c is not None)]
            f += ([c['nnz'],*words(c['prepaid']),*c['ptr_owner'],*c['row_owner'],*c['value_owner']] if c else [0]*9)
            f += [int(r is not None)]
            if r:
                reason=0 if r['outcome']=='proven'else (singular_codes if r['outcome']=='singular_witness'else unproven_codes).index(r['code'])
                site=r.get('site',{})
                f += [rank_outcomes.index(r['outcome']),['','singleton','weakly_chained_dominant'].index(r.get('proof','')),reason]
                f += [v for k in ['row','column','slot','index']for v in (int(site.get(k)is not None),site.get(k)or 0)]
                f += words(r['authorized'])
            else:f += [0]*13
            # Actual F2 mathematical diagnostic corpus has no partial active error.
            assert active is None
            f += [0]*14
        assert len(f)==65
    return dict(name=name,index=index,budget=budget,bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),status=1 if e['outcome']=='complete' else 3,progress=[None if x is None else str(x) for x in progress],header=list(map(str,header)),end=list(map(str,end)),failure=None if f is None else list(map(str,f)),failure_meta=failure,points=[fields(p) for p in kept],point_meta=[{k:p[k] for k in ['ordinal','method','time_bits','bits','lineage','predecessor','older_lineage','x_owner_id','drive_owner_ids','h_bits','unit','index','before','open_proof']} for p in kept])
cases=[('fixed_two_v-0-2',0,8),('fixed_two_v-0-2',1,8),('pure_g-0-1',0,8),('positive_text5-0-1',0,8),('floating-0-1',0,8),('singular-0-1',0,8),('unproven-0-2',0,8),('unproven-0-2',1,9),('scale_100k-31-65',31,8),('scale_100k-31-65',95,8),('scale_100k-99999-1',99999,8)]
cases.extend(('open_long',i,budget)for i in [0,1]for budget in [8,9,16,17,49])
out=[case(*c)for c in cases]
assert any(p['before'] is not None and p['before']['ordinal'] not in [q['ordinal']for q in c['point_meta']]for c in out for p in c['point_meta'])
# Actual open_long independently expected KCL, two real program generations, 49 states.
long=[json.loads(l)for l in (D/'open_long.ndjson').read_bytes().splitlines()]
states=[f for f in long if f['kind']=='state_begin']
assert len(states)==49 and sum(s['method']=='event'for s in states)==24
for i,s in enumerate(states):
    k=i//2
    assert int(s['time_bits'],16)==b(struct.pack('>d',float((i+1)//2)).hex())
    assert s['open_proof']['open_devices']==(k%2)
    vals=next(f for f in long if f['kind']=='observations'and f['ordinal']==i)['values']
    assert abs(vals[0]['value']-2)<1e-13 and abs(vals[1]['value']-(0 if k%2 else -2))<1e-13
ARGS.manifest.write_text(json.dumps(out,indent=2)+'\n')
print('actual independent schema7 expected cases',len(out))
