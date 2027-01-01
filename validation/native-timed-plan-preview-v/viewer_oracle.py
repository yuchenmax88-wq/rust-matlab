"""Independent raw parent schema6 oracle: exhaustive full-prefix class bins.
External test oracle only, not used by the viewer."""
from pathlib import Path
import hashlib,json,struct
D=Path(__file__).parent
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
def fields(p):
    before=p['before']
    right=[p['ordinal'],b(p['time_bits']),p['index'],int(p['unit']=='A'),b(p['bits']),method(p),p['lineage'],int(p['predecessor'] is not None),p['predecessor'] or 0,int(p['older_lineage'] is not None),p['older_lineage'] or 0,*p['x_owner_id'],int(p['h_bits'] is not None),b(p['h_bits']),*flatten(p['drive_owner_ids']),int(before is not None)]
    left=[before['ordinal'],b(before['time_bits']),b(before['bits']),before['lineage'],method(before),*before['x_owner_id'],*flatten(before['drive_owner_ids'])] if before else [0]*13
    assert len(right+left)==35
    return list(map(str,right+left))
classes=['','auth','roster_select','schedule','program','initial','input','advance','event']
causes=['','ledger','schedule','drive','input','wrong_permit_context','invariant','acceptance','program','sample','missing_history','old_program','right_program']
codes=['','ForeignContext','WrongJob','WrongSource','Empty','Shape','Overflow','OutOfRange','NotIncreasing','UnsupportedDevice','NonFinite','NoKnot','NonPositiveConductance','LengthMismatch','InvalidMethodTag','InvalidMethodPhase','EventTimeMismatch','ForeignRoster','CountOverflow','BorrowedBytesOverflow','MissingRow','ExtraRow','MisalignedRow','SameProgram','Invariant','MissingRightProgram','UnexpectedRightProgram']
stages=['','entry','bind','metadata','scan','select','seal','ordinals','times','values','time_validation','lookup','row','bracket','next_knot','validate_time','sample','evaluate','solve','physical','repin','publish']
def case(name,index,budget):
    path=D/'fixtures'/(name+'.ndjson');raw=path.read_bytes();frames=[json.loads(l) for l in raw.splitlines()]
    h,e=frames[0],frames[-1];ps=[];failure=None;s=None;selected=None;delivered=0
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
    return dict(name=name,index=index,budget=budget,bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),status=1 if e['outcome']=='complete' else 3,progress=[None if x is None else str(x) for x in progress],header=list(map(str,header)),end=list(map(str,end)),failure=None if f is None else list(map(str,f)),failure_meta=failure,points=[fields(p) for p in kept],point_meta=[{k:p[k] for k in ['ordinal','method','time_bits','bits','lineage','predecessor','older_lineage','x_owner_id','drive_owner_ids','h_bits','unit','index','before']} for p in kept])
cases=[('full',0,8),('full',4,8),('range',5,8),('initial',0,8),('failure',0,8),('variable_bdf2',1,8),('exterior',0,8),('connected_scale_range',99999,8)]
cases.extend(('twentyfour_timed_events',i,budget) for i in [0,4] for budget in [8,9,16,17,49])
out=[case(*c) for c in cases]
assert any(p['before'] is not None and p['before']['ordinal'] not in [q['ordinal'] for q in c['point_meta']] for c in out for p in c['point_meta'])
(D/'browser_cases.json').write_text(json.dumps(out,indent=2)+'\n')
print('independent raw expected cases',len(out))
