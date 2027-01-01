#!/usr/bin/env python3
"""Independent schema7 stream scorer, actual binary required, no product import."""
import argparse, hashlib, json, math, struct, subprocess
from fractions import Fraction as Q
from pathlib import Path
ROOT=Path(__file__).parent
PROOF_KEYS=['gauge','ground_root','open_devices','gauge_authorized','csc_nnz','csc_ptr_owner','csc_row_owner','csc_value_owner','canonical_prepaid','rank','rank_authorized']
SCOPE='timed-plan-open-discrete'
OLD_FLAGS=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','8000000','--owner-slots','128','--pin-slots','256','--reservation-slots','64','--input-bytes','65536','--response-bytes','16777216']
def flags(path): return ['--resident-bytes',str(256<<20),'--work-credits','1000000000000','--payload-bytes',str(256<<20),'--metadata-bytes','1000000','--owner-slots','512','--pin-slots','512','--reservation-slots','512','--input-bytes',str(path.stat().st_size),'--response-bytes',str(128<<20)]
def unique(pairs):
    d={}
    for k,v in pairs:
        assert k not in d,f'duplicate JSON key {k}'
        d[k]=v
    return d
def fbits(x):return struct.unpack('>Q',struct.pack('>d',float(x)))[0]
def parse_bits(x):
    assert isinstance(x,str) and len(x)==16
    return int(x,16)
def exact(x,y):
    assert math.isfinite(x) and abs(x-float(y))<=64*2**-52*max(1,abs(float(y))),(x,y)
def work(x,a):
    assert x['authorized']==a and x['prepaid']==a+x['unused']
def verify_owner(o):
    assert isinstance(o,list) and len(o)==2 and all(type(x) is int and x>=0 for x in o)
def values(obj, label):
    if isinstance(obj,dict):
        return label in obj.values() or any(values(v,label) for v in obj.values())
    if isinstance(obj,list):return any(values(v,label) for v in obj)
    return obj==label
def score(path,case,start,count):
    large=case=='scale_100k';fixed=case=='fixed_two_v';positive=case=='positive_text5'
    failure=case in ('floating','singular','unproven')
    n=100000 if large else (2 if case=='unproven' else 1)
    unknown=n+int(fixed)
    times=[0,1] if failure else ([0,1,1,2] if large else [0,1,1,2,2,3])
    tags=[0,1] if failure else ([0,1,3,1] if large else [0,1,3,1,3,1])
    opens=[0]*len(times) if positive or failure else ([0,0,n,n] if large else [0,0,1,1,0,0])
    program_index=[0,0] if failure else ([0,0,1,1] if large else [0,0,1,1,2,2])
    # Independent rational KCL (fixed voltage terminal and G), not copied product values.
    g=[Q(0) if x else Q(1) for x in opens]
    def expected(k,i):
        if fixed:return Q(2) if i==0 else -Q(2)*g[k]
        return Q(0)
    digest=hashlib.sha256();total=0;frames=0
    with path.open('rb') as f:
        def read():
            nonlocal total,frames
            raw=f.readline();assert raw and raw.endswith(b'\n')
            digest.update(raw);total+=len(raw);frames+=1
            q=json.loads(raw,object_pairs_hook=unique,parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
            assert q['schema']==7
            return q
        h=read();assert h['kind']=='header' and h['format']=='NVMNATEXT5' and h['scope']==SCOPE
        assert h['nodes']==n and h['unknowns']==unknown
        assert h['observe_start']==start and h['observe_count']==count
        assert h['schedule_count']==(6 if case=='floating' else 3) if failure else h['schedule_count']==len(times)
        drive_by_program={};old=None;obs=0;chunks=0;events=0
        for k,(t,tag) in enumerate(zip(times,tags)):
            b=read();assert b['kind']=='state_begin';assert b['ordinal']==b['step_index']==k
            assert b['method']==b['role']==['initial','be','bdf2','event'][tag]
            assert b['committed'] is True;assert b['program_schema']==3
            assert parse_bits(b['time_bits'])==fbits(t)==fbits(b['time'])
            assert b['lineage']==k+1 and b['predecessor']==(None if k==0 else k)
            assert b['older_lineage'] is None
            assert b['h_bits'] is None if tag in (0,3) else parse_bits(b['h_bits'])==fbits(1)
            prog=program_index[k];drive=b['drive_owner_ids']
            if prog in drive_by_program:assert drive_by_program[prog]==drive
            else:
                assert drive not in drive_by_program.values();drive_by_program[prog]=drive
            if k:assert (drive!=old)==(tag==3)
            else:assert drive==h['initial_drive_owner_ids']
            old=drive
            sc=b['schedule_selection'];assert sc['ordinal']==k and sc['method_tag']==tag and parse_bits(sc['target_time_bits'])==fbits(t)
            work(sc['work'],16)
            rr=b['roster_selection']
            if tag==3:
                events+=1
                assert rr['row_index']==events-1 and rr['schedule_ordinal']==k and rr['right_drive_owner_ids']==drive
                work(rr['work'],128 if k==2 and not large else 64)
            else:assert rr is None
            if k==2:assert b['sample']=='interpolated'
            if k==4:assert b['sample']=='exact'
            p=b['open_proof'];assert list(p)==PROOF_KEYS
            assert p['gauge']=='referenced' and p['open_devices']==opens[k] and p['gauge_authorized']>0
            assert p['rank'] in ('singleton','weakly_chained_dominant') and p['rank_authorized']>0
            z=p['csc_nnz'];assert z>0
            if large:assert z==3*n-2 and p['rank']=='weakly_chained_dominant'
            elif fixed:assert z==(2 if opens[k] else 3) and p['rank']=='singleton'
            elif not failure:assert z==1 and p['rank']=='singleton'
            assert p['canonical_prepaid']==2*(unknown+1)+unknown+4*z
            for key in ('csc_ptr_owner','csc_row_owner','csc_value_owner'):verify_owner(p[key])
            assert len({tuple(p[x]) for x in ('csc_ptr_owner','csc_row_owner','csc_value_owner')})==3
            assert b['observe_start']==start and b['observe_count']==count
            if fixed:
                ph=b['physical'];exact(ph['resistor_absorbed_w'],4*g[k]);exact(ph['source_delivered_w'],4*g[k])
            idx=start
            while idx<start+count:
                ob=read();assert ob['kind']=='observations' and ob['ordinal']==k and ob['first_index']==idx
                m=min(32,start+count-idx);assert ob['count']==m==len(ob['values'])
                for v in ob['values']:
                    assert v['index']==idx and v['unit']==('V' if idx<n else 'A')
                    assert parse_bits(v['bits'])==fbits(v['value']);exact(v['value'],expected(k,idx))
                    idx+=1;obs+=1
                chunks+=1
            end=read();assert end['kind']=='state_end' and end['ordinal']==k and end['observe_count']==count
        if failure:
            e=read();assert e['kind']=='failure' and e['attempted_ordinal']==2 and e['current_step_index']==1
            d=e['open_diagnostic'];assert isinstance(d,dict)
            label={'floating':'floating','singular':'singular_witness','unproven':'unproven'}[case]
            assert values(d,label),d
            assert d['gauge'] is not None
            if case=='floating':assert d['canonical'] is None and d['rank'] is None
            else:assert d['canonical'] is not None and d['rank'] is not None
            assert e['roster_selection']['schedule_ordinal']==2
        before=total;footer=read();assert footer['kind']=='end' and footer['scope']==SCOPE
        assert footer['accepted_prefix']==footer['emitted_prefix']==len(times)
        assert footer['committed_event_prefix']==footer['emitted_event_prefix']==events
        assert footer['last_step_index']==len(times)-1
        assert footer['response_before_end']==footer['flushed_before_end']==before
        assert footer['payload_before_end']>=before  # includes genuine input ingress
        assert footer['failure_emitted']==failure
        if failure:
            assert footer['outcome']=='error' and footer['complete'] is False and footer['terminal_confirmed'] is False
        else:
            assert footer['complete'] is True and footer['exhausted'] is True and footer['terminal_confirmed'] is True
        assert not f.read(1)
    assert obs==count*len(times)
    return {'case':case,'start':start,'count':count,'states':len(times),'events':events,'observations':obs,'chunks':chunks,'frames':frames,'bytes':total,'sha256':digest.hexdigest()}
def run(binary,out,case,start=None,count=None):
    deck=ROOT/'fixtures'/f'{case}.txt'
    cmd=[binary,'native-physics-open-timed-plan',str(deck)]
    if start is None:
        cmd+=['--observe-all'];start=0
        count=100000 if case=='scale_100k' else (2 if case in ('fixed_two_v','unproven') else 1)
    else:cmd+=['--observe-range',f'{start}:{count}']
    cmd+=flags(deck)
    name=f'{case}-{start}-{count}';wire=out/(name+'.ndjson');err=out/(name+'.stderr')
    with wire.open('wb') as o, err.open('wb') as e: status=subprocess.run(cmd,stdout=o,stderr=e,check=False).returncode
    (out/(name+'.status')).write_text(f'{status}\n')
    want=2 if case in ('floating','singular','unproven') else 0
    assert status==want,(case,status,err.read_text()[-4096:])
    if want==0:assert not err.stat().st_size
    return score(wire,case,start,count)
def replay_old(binary,out):
    deck=ROOT/'fixtures/old_long.txt';expected=ROOT/'fixtures/old_long.ndjson'
    p=out/'old_long.ndjson';err=out/'old_long.stderr'
    with p.open('wb') as o,err.open('wb') as e:status=subprocess.run([binary,'native-physics-timed-plan',str(deck),'--observe-all']+OLD_FLAGS,stdout=o,stderr=e,check=False).returncode
    assert status==0 and not err.stat().st_size
    assert p.read_bytes()==expected.read_bytes(),'schema6 byte regression'
    for case,mode in [('positive_text4','native-physics-open-timed-plan'),('positive_text5','native-physics-timed-plan')]:
        deck=ROOT/'fixtures'/f'{case}.txt'
        r=subprocess.run([binary,mode,str(deck),'--observe-all']+flags(deck),capture_output=True,check=False)
        assert r.returncode==2 and not r.stdout
    return {'schema6_old_long_bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}
def main():
    ap=argparse.ArgumentParser();ap.add_argument('binary');ap.add_argument('out',type=Path);ap.add_argument('--scale',action='store_true');a=ap.parse_args();a.out.mkdir(parents=True,exist_ok=True)
    print(json.dumps(replay_old(a.binary,a.out)))
    for case in ('fixed_two_v','pure_g','positive_text5','floating','singular','unproven'):print(json.dumps(run(a.binary,a.out,case)))
    if a.scale:
        for start,count in [(None,None),(31,65),(99999,1)]:print(json.dumps(run(a.binary,a.out,'scale_100k',start,count)))
if __name__=='__main__':main()
