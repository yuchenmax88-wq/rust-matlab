from pathlib import Path
import hashlib,json,struct,sys
p=Path(__file__).parent
directory=Path(sys.argv[1]) if len(sys.argv)>1 else p/'fixtures'
roles=['initial','midpoint','fine','retained_midpoint','retained_fine','event']
statuses=['','segment_ready','endpoint_ready','restart_pending','complete','stopped']
reasons=['','finished','refined_interval_clear','InvalidStepBounds','InvalidTolerance','InvalidEnd','InvalidAttemptLimits','ProgramExterior','MinStep','UnrepresentableGrid','AttemptLimit','RejectLimit','LowerFailure','DecisionFailure','ControllerFailure','Invariant','InvalidGuardCoordinate','InvalidGuardUnit','InvalidGuardThreshold','GuardCrossing','GuardFailure','InvalidLocalizationWidth','LocalizationLimit','LocalizationPlanFailure','LocalizationDecisionFailure']
def reason(d):return reasons.index(d['stop_reason'] or '')
def st(d):return statuses.index(d['status'])
def h(v):return int(v,16) if v else 0
def cl(p):return 1 if p['role'].startswith('retained') else (2 if p['role']=='event' else 0)
def val(p):return struct.unpack('>d',h(p['bits']).to_bytes(8,'big'))[0]
def sample(points,budget):
    shift=0;selected=[]
    for end in range(1,len(points)+1):
        while True:
            bins={}
            for p in points[:end]:
                b=0 if shift==64 else p['ordinal']>>shift
                bins.setdefault((b,cl(p)),[]).append(p)
            uniq={}
            for ps in bins.values():
                for q in [ps[0],ps[-1],min(ps,key=val),max(ps,key=val)]:uniq[q['ordinal']]=q
            selected=[uniq[x] for x in sorted(uniq)]
            if len(selected)<=budget:break
            shift+=1
            assert shift<=64
    return shift,selected
def fields(s):
    return list(map(str,[s['ordinal'],h(s['time_bits']),s['index'],int(s['unit']=='A'),h(s['bits']),roles.index(s['role']),int(s['committed']),int(s['side']=='R'),int(s['action'] is not None),s['action'] or 0,s['lineage'],int(s['predecessor'] is not None),s['predecessor'] or 0,s['step_index'],*s['x_owner_id'],['initial','be','event'].index(s['method']),int(s['h_bits'] is not None),h(s['h_bits'])]))
def testcase(name,index,budget):
    f=directory/(name+'.ndjson');raw=f.read_bytes();frames=[json.loads(l) for l in raw.splitlines()]
    hdr=frames[0];e=frames[-1];pts=[];last=None;x=None;selected=None;delivered=0
    for d in frames:
        k=d['kind']
        if k=='state_begin':x=d;selected=None
        if k=='observations':
            for q in d['values']:
                if q['index']==index:selected=q
        if k=='state_end':
            assert selected is not None
            pts.append({**x,**selected});selected=None
        if k=='action':last=d
        if k!='observations':delivered+=1
    assert len(pts)==e['emitted_prefix']
    shift,sampled=sample(pts,budget)
    d=[sum(cl(x)==k for x in pts) for k in range(3)];s=[sum(cl(x)==k for x in sampled) for k in range(3)]
    prog=[len(raw),len(raw),len(frames),len(pts),e['accepted_prefix'],e['retained_prefix'],e['completed_actions'],e['committed_event_prefix'],e['committed_begin_prefix'],e['next_ordinal'],st(e),delivered,0,len(sampled),None,shift,1 if len(sampled)==len(pts) else 2,*d,*s,1,1,0,0,0,0,reason(e)]
    header=[hdr['nodes'],hdr['unknowns'],hdr['devices'],hdr['diode_devices'],hdr['row_count'],hdr['observe_start'],hdr['observe_count'],index,int(index>=hdr['nodes']),hdr['left_knots'],hdr['right_knots'],h(hdr['initial_time_bits'])]
    end=[['complete','stopped','error'].index(e['outcome']),int(e['complete']),st(e),e['next_ordinal'],e['accepted_prefix'],e['retained_prefix'],e['emitted_accepted_prefix'],e['emitted_retained_prefix'],e['emitted_prefix'],e['completed_actions'],e['emitted_actions'],e['committed_event_prefix'],e['committed_begin_prefix'],e['emitted_event_prefix'],e['emitted_begin_prefix'],e['response_before_end'],e['flushed_before_end'],e['work_spent']&((1<<64)-1),e['work_spent']>>64,e['payload_before_end'],e['peak_resident_bytes'],h(e['time_bits']),reason(e)]
    action=None if last is None else [last['action'],['segment','transition','failure'].index(last['result']),st(last),last['ordinal_before'],last['ordinal_after'],int(last['retained']),int(last['event_committed']),int(last['begin_committed']),['','foreign_roster','auth','input','selection','segment','event','restart'].index(last['failure'] or ''),int(last['event_lineage'] is not None),last['event_lineage'] or 0,reason(last)]
    return dict(name=name,index=index,budget=budget,bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),status=1+['complete','stopped','error'].index(e['outcome']),progress=[None if v is None else str(v) for v in prog],header=list(map(str,header)),end=list(map(str,end)),action=None if action is None else list(map(str,action)),points=[fields(x) for x in sampled],point_meta=[{k:x[k] for k in ['ordinal','role','side','committed','time_bits','bits','lineage','predecessor','step_index','unit','index']} for x in sampled])
cases=[('two_events',1,12),('two_events_range',4,12),('multichunk',95,12),('multichunk_range',64,12),('empty',0,12),('early_finished',1,12),('pending',1,12),('incompatible',1,12)]
if (directory/'twentyfour_events.ndjson').exists():
    cases += [('twentyfour_events',i,b) for i in [1,4] for b in [12,13,24,1024]]
else:
    raise SystemExit('actual long parent recording required; no synthetic successful wire')
out=[testcase(*c) for c in cases]
(p/'browser_cases.json').write_text(json.dumps(out,indent=2)+'\n')
