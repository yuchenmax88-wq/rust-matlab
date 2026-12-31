from fractions import Fraction as F
from pathlib import Path
import json,sys,struct
p=Path(__file__).parent
source=Path(sys.argv[1]) if len(sys.argv)>1 else p/'original-two-events.txt'
old=source.read_text()
prefix=old.split('[initial-segment]\n')[0]
prefix=prefix.replace('NVMNATEXT3 4 12 14 4 2 2 6 2','NVMNATEXT3 4 12 14 4 2 2 6 24')
prefix=prefix.replace('0 s 0.5 s','0 s 4 s').replace('6 A 5 A 6 A 5 A','34 A 33 A 34 A 33 A').replace('7 A 6 A 7 A 6 A','35 A 34 A 35 A 34 A')
assert 'NVMNATEXT3 4 12 14 4 2 2 6 24' in prefix
assert prefix.count('0 s 4 s')==2
def seg(k):
    # Every new actual segment guard rises by one from its real initial side value.
    return f'0.03125 s 0.125 s 0.125 s 4 s 0.001 V 0.001 A 0 1 4 4 1 V rising {2+k+k%2} V 0.0625 s 0'
deck=prefix+'[initial-segment]\n0 s '+seg(0)+'\n[transitions]\n'+''.join(f'{i} {"R" if i%2==0 else "L"} '+seg(i+1)+'\n' for i in range(24))+'[end]\n'
(p/'twentyfour_events.txt').write_text(deck)
def bits(x):return f'{struct.unpack(">Q",struct.pack(">d",float(x)))[0]:016x}'
def sample(ordinal,t,side,role,lineage,pred,step,action):
    S=(1 if side=='L' else 2)+8*t
    x=[S+1,S,S+1,S,F(0),F(0)]
    w=2*((S+1)**2+S**2)
    be=role.startswith('retained')
    return dict(ordinal=ordinal,time=str(t),time_bits=bits(t),side=side,role=role,committed=not be,lineage=lineage,predecessor=pred,step_index=step,action=action,h_bits=bits(F(1,16)) if be else None,x=list(map(str,x)),bits=list(map(bits,x)),source_w=str(w),resistor_w=str(w),capacitor_stored_j='1',capacitor_power_w='0',source_work_j=str(w/16) if be else None,resistor_work_j=str(w/16) if be else None)
points=[sample(0,F(0),'L','initial',1,None,0,None)]
for k in range(24):
    side='L' if k%2==0 else 'R';right='R' if side=='L' else 'L'
    points += [sample(3*k+1,F(2*k+1,16),side,'retained_midpoint',4*k+3,4*k+1,3*k+1,2*k),
               sample(3*k+2,F(k+1,8),side,'retained_fine',4*k+4,4*k+3,3*k+2,2*k),
               sample(3*k+3,F(k+1,8),right,'event',4*k+5,4*k+4,3*k+3,2*k+1)]
assert len(points)==73 and points[-1]['lineage']==97 and points[-1]['time']=='3'
assert sum(p['committed'] for p in points)==25
(p/'analytic.json').write_text(json.dumps(dict(expected_status='complete',accepted_prefix=25,retained_prefix=48,groups=73,completed_actions=48,committed_event_prefix=24,committed_begin_prefix=24,next_ordinal=24,last_time_bits=bits(F(3)),states=points),indent=2)+'\n')
# Independent post-producer scorer: exact structure/roles/lineage/time and all actual raw coordinates,
# numerical values compared with physical tolerance scale only, no fake recording constructed.
if len(sys.argv)>2:
    frames=[json.loads(x) for x in Path(sys.argv[2]).read_text().splitlines()]
    seen=[];cur=None
    for d in frames:
        if d['kind']=='state_begin':
            q=points[len(seen)];cur=d;values=[]
            for key in ['ordinal','time_bits','side','role','committed','lineage','predecessor','step_index','action','h_bits']:assert d[key]==q[key],(key,d,q)
            for key in ['source_delivered_w','resistor_absorbed_w']:
                assert abs(d['physical'][key]-float(q['source_w']))<=64*2**-52*max(1,abs(float(q['source_w']))),(key,d,q)
            assert d['physical']['capacitor_stored_j']==1
        elif d['kind']=='observations':values += d['values']
        elif d['kind']=='state_end':
            assert len(values)==6
            for v,b in zip(values,points[len(seen)]['x']):
                assert abs(v['value']-float(F(b)))<=64*2**-52*max(1,abs(float(F(b)))),(v,b)
            seen.append(cur)
    assert len(seen)==73 and frames[-1]['outcome']=='complete'
    for key,v in [('accepted_prefix',25),('retained_prefix',48),('emitted_prefix',73),('completed_actions',48),('committed_event_prefix',24),('committed_begin_prefix',24),('next_ordinal',24)]:assert frames[-1][key]==v,(key,frames[-1])
    print('independent actual 24-transition producer trace matches analytic reference')
