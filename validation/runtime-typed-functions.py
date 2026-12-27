#!/usr/bin/env python3
"""Public independent NV-A03d typed_functions witness (repository MIT).
Build: cargo build --locked --offline --release --features
runtime-foundation-experimental --example typed_functions
Run: python -I -B validation/runtime-typed-functions.py target/release/examples/typed_functions
On Windows use .exe. No external data/packages/network or hidden fixtures.
Negative record corruption is an oracle control, not actual Rust resource or
cancellation refusal. Those use independent direct host tests.
"""
import argparse
import copy
from fractions import Fraction as F
import hashlib
from itertools import combinations
import json
from pathlib import Path
import re
import struct
import subprocess

SOURCE=(b'function R=step(M,S)\nKeep=S;\nS=cow_set_f64(S,2,1,-0);\n'
        b'R=gemm_f64(M,S);\nend\nfunction R=twice(M,S)\nT=call(step,M,S);\n'
        b'R=call(step,M,T);\nend\nSaved=X;\nY=call(twice,A,X);\n')
SOURCE_SHA='deb78f63e6ce3846e3e06bc18ba5b3dcc7f0a3112b149d3ccf3cbd9a5a168e88'
CASES=([8,4],[4,8])


def check(ok,label):
    if not ok:
        raise ValueError(str(label))


def sha(b):
    return hashlib.sha256(b).hexdigest()


def sha_words(words):
    return sha(b''.join(bytes.fromhex(w)[::-1] for w in words))


def value(xs,shape):
    bits=[struct.pack('>d',float(x)).hex() for x in xs]
    return dict(shape=shape,bits=bits,raw_le_sha256=sha_words(bits))


def equal(actual,expected,label):
    # Strict map keys and exact JSON types; bool is NOT integer here.
    check(type(actual) is type(expected),(label,'type'))
    if type(expected) is dict:
        check(set(actual)==set(expected),(label,'keys',set(actual)^set(expected)))
        for key,want in expected.items():
            equal(actual[key],want,(label,key))
    elif type(expected) is list:
        check(len(actual)==len(expected),(label,'length'))
        for i,(a,b) in enumerate(zip(actual,expected)):
            equal(a,b,(label,i))
    else:
        check(actual==expected,(label,actual,expected))


def oracle(x):
    # Public descriptor quote and work algebra, not candidate result data.
    def q(d):
        return 8*d+16
    def h(d):
        return d+10
    qa,qx=q(4),q(2)
    ha,hx=h(4),h(2)
    ingress=8*(4+2)
    calls,steps=3,2
    new=steps*(16+16)
    qregions=qa+qx+qx+steps*(qa+qx+3*qx+2*qx)
    qcalls=calls*(qa+qx+qx)
    gemm_work=2*2*2+4+2+2
    wstep=(2+4+4)+(gemm_work+4)
    wregions=steps*wstep
    wrbound=ha+2*hx+steps*(ha+3*hx)
    wcformal=calls*(ha+hx)
    wcret=calls*hx
    wcbound=(ha+2*hx)+2*(ha+3*hx)
    work=ha+hx+wregions+wrbound+wcformal+wcret+wcbound+2*calls*4
    b=ingress+new
    p=b+qregions+qcalls
    # Independent model of named immutable handles and active frame maps.
    # At a step's only numeric region end all COW / GEMM regs are still live;
    # popped frame locals do not survive unless actually returned/referenced.
    caps={'A':32,'X':16}
    fixed={'A':'A','X':'X'}
    frames=[{'A':'A','X':'X','Saved':'X'}]
    def live():
        ids=set(fixed.values())|{v for f in frames for v in f.values()}
        return sum(caps[id] for id in ids)
    enids,endeps,enlive=[],[],[]
    retids,retdeps,retlive,retk=[],[],[],[]
    peaks,rk,regionids=[live()],[0],[0]
    kernels=0
    def enter(i,args):
        frames.append(dict(zip(('M','S'),args)))
        enids.append(i)
        endeps.append(len(frames)-1)
        enlive.append(live())
    def ret(i,target,out,started):
        retids.append(i)
        retdeps.append(len(frames)-1)
        retk.append(started)
        frames.pop()
        frames[-1][target]=out
        retlive.append(live())
    enter(1,['A','X'])
    y=list(map(F,x))
    for i,target in ((2,'T'),(3,'R')):
        enter(i,['A',frames[-1]['S' if i==2 else 'T']])
        f=frames[-1]
        f['Keep']=f['S']
        s,r=f'cow{i}',f'gemm{i}'
        caps[s]=caps[r]=16
        f['S']=s
        f['R']=r
        kernels+=2
        peaks.append(live())
        rk.append(2)
        regionids.append(i)
        # Exact dyadics: local COW overwrites row2 with -0. GEMM canonicalizes
        # zero, so rational 0 is sufficient for returned numerical result.
        corrected=[y[0],F(0)]
        y=[corrected[0]*F(1,2)+corrected[1]*F(1,4),corrected[1]*F(1,2)]
        ret(i,target,r,2)
    ret(1,'Y',frames[-1]['R'],kernels)
    outputids=frames[0]
    labels={**{'input.'+n:id for n,id in fixed.items()},
            **{'output.'+n:id for n,id in outputids.items()}}
    aliases=[list(pair) for pair in combinations(sorted(labels),2)
             if labels[pair[0]]==labels[pair[1]]]
    identity=dict(outputs={n:dict(backing_bytes=caps[id],column_view=False,offset_bytes=0)
                           for n,id in outputids.items()},
                  same_backing_pairs=aliases,same_handle_pairs=aliases)
    inputs=dict(A=value([F(1,2),0,F(1,4),F(1,2)],[2,2]),X=value(x,[2,1]))
    outputs=dict(A=inputs['A'],X=inputs['X'],Saved=inputs['X'],Y=value(y,[2,1]))
    receipt=dict(accounted_numeric_backing_peak_bytes=max(peaks),
        after_region_numeric_backing_bytes=peaks,call_caller_boundary_work_bound=wcbound,
        call_entry_control_work_bound=calls*4,call_entry_depths=endeps,
        call_entry_live_numeric_backing_bytes=enlive,call_entry_occurrence_ids=enids,
        call_formal_binding_work_bound=wcformal,call_frame_payload_bound=qcalls,
        call_return_binding_work_bound=wcret,call_return_control_work_bound=calls*4,
        call_return_depths=retdeps,call_return_kernel_counts=retk,
        call_return_live_numeric_backing_bytes=retlive,call_return_occurrence_ids=retids,
        calls_completed=len(retids),calls_started=len(enids),combined_backing_bound=b,
        combined_payload_bound=p,combined_work_bound=work,compiled_numeric_regions=2,
        cow_copied_bytes=steps*16,cow_detaches=steps,cow_written_bytes=steps*8,
        executed_literal_bytes=0,expanded_call_count=calls,final_live_numeric_backing_bytes=live(),
        frame_numeric_copy_bytes=0,function_definitions=2,gemm_borrowed_bytes=steps*(4+2)*8,
        gemm_calls=steps,gemm_input_copy_bytes=0,gemm_output_bytes=steps*16,gemm_scratch_heap_peak=0,
        gemm_work=steps*gemm_work,generated_dense_buffers=steps*2,generated_dense_bytes=new,
        host_binding_work_bound=ha+hx,ingress_unique_capacity_bytes=ingress,max_call_depth=2,
        max_call_depth_seen=max(endeps),numeric_regions_executed=len(rk),pin_binding_work_bound=0,
        plan_literal_bytes=0,plan_literal_refs=0,potential_generated_bytes=new,
        region_boundary_work_bound=wrbound,region_call_ids=regionids,region_compute_work_bound=wregions,
        region_kernels=rk,region_payload_bound=qregions,region_peak_numeric_backing_bytes=peaks,
        response_bound_bytes=0,return_numeric_copy_bytes=0,total_kernels=kernels,
        view_numeric_bytes_copied=0,view_ops=0)
    return dict(identity=identity,inputs=inputs,outputs=outputs,receipt=receipt)


def pairs(items):
    out={}
    for key,val in items:
        check(key not in out,('duplicate JSON key',key))
        out[key]=val
    return out


def bad_constant(word):
    raise ValueError(('non-JSON constant',word))


def decode(raw):
    check(0<len(raw)<=32769,'example response bound')
    check(raw.endswith(b'\n') and len(raw.splitlines())==1,'one complete JSON line')
    doc=json.loads(raw,object_pairs_hook=pairs,parse_constant=bad_constant)
    check(type(doc) is dict,'JSON object')
    return doc


def validate(doc):
    header=dict(schema=1,status='computed',scope='typed-functions-experimental',
        function_plan_version=1,source_sha256=SOURCE_SHA,compile_count=1,
        execute_count=2,example_bound_bytes=32768)
    check(set(doc)==set(header)|{'plan_id','cases'},'exact top-level keys')
    for name,want in header.items():
        equal(doc[name],want,('header',name))
    pid=doc['plan_id']
    check(type(pid) is str and re.fullmatch(r'[0-9a-f]{64}',pid) is not None,'opaque plan id')
    check(type(doc['cases']) is list and len(doc['cases'])==2,'two ordered cases')
    for i,(case,x) in enumerate(zip(doc['cases'],CASES),1):
        check(type(case) is dict,'case object')
        expected=oracle(x)
        # Optional EMPTY fixture metadata only, never frame/history buffers.
        for name,val in (('parents',{}),('pins',[]),('input_views',{})):
            if name in case:
                expected[name]=val
        equal(case,expected,('case',i))
    return [c['receipt'] for c in doc['cases']]


def corrupt_controls(doc):
    mutations=[]
    def put(path,val):
        new=copy.deepcopy(doc)
        obj=new
        for key in path[:-1]:
            obj=obj[key]
        obj[path[-1]]=val
        mutations.append(new)
    def delete(path):
        new=copy.deepcopy(doc)
        obj=new
        for key in path[:-1]:
            obj=obj[key]
        del obj[path[-1]]
        mutations.append(new)
    for key in ('source_sha256','scope','status','plan_id'):
        put((key,),'incorrect')
    for key in ('function_plan_version','compile_count','execute_count','example_bound_bytes'):
        put((key,),doc[key]+1)
    put(('cases',1,'inputs','X'),doc['cases'][0]['inputs']['X'])
    put(('cases',1,'outputs','Y'),doc['cases'][0]['outputs']['Y'])
    put(('cases',0,'outputs','Saved'),doc['cases'][1]['inputs']['X'])
    put(('cases',1,'outputs','Y','shape'),[1,2])
    put(('cases',1,'outputs','Y','raw_le_sha256'),'0'*64)
    # A coherent digest of incorrect raw words and wrong signed zero still fails.
    wrong=copy.deepcopy(doc)
    wrong['cases'][0]['outputs']['Y']['bits'][1]='8000000000000000'
    wrong['cases'][0]['outputs']['Y']['raw_le_sha256']=sha_words(wrong['cases'][0]['outputs']['Y']['bits'])
    mutations.append(wrong)
    wrong=copy.deepcopy(doc)
    wrong['cases'][1]['outputs']['Y']['bits'].reverse()
    wrong['cases'][1]['outputs']['Y']['raw_le_sha256']=sha_words(wrong['cases'][1]['outputs']['Y']['bits'])
    mutations.append(wrong)
    delete(('cases',0,'outputs','Saved'))
    wrong=copy.deepcopy(doc)
    wrong['cases'][0]['outputs']['Keep']=wrong['cases'][0]['inputs']['X']
    mutations.append(wrong)
    wrong=copy.deepcopy(doc)
    wrong['cases'][0]['frames']=[]
    mutations.append(wrong)
    # All numeric receipts/categories including entry/return topology and order,
    # cap/accounting, actual copy/kernels and actual vs potential byte counters.
    for key,val in doc['cases'][0]['receipt'].items():
        if type(val) is list:
            altered=val[:]
            if altered:
                altered[0]+=1
            else:
                altered.append(1)
        else:
            check(type(val) is int,('unexpected receipt type',key))
            altered=val-1 if key in ('combined_backing_bound','combined_work_bound',
                                     'combined_payload_bound') else val+1
        put(('cases',0,'receipt',key),altered)
    # Type coercion and missing receipts must be refused even if equality lax.
    put(('cases',1,'receipt','frame_numeric_copy_bytes'),False)
    delete(('cases',0,'receipt','body_kernels') if 'body_kernels' in doc['cases'][0]['receipt']
           else ('cases',0,'receipt','call_return_occurrence_ids'))
    for key in ('same_handle_pairs','same_backing_pairs'):
        old=doc['cases'][0]['identity'][key]
        put(('cases',0,'identity',key),old[1:])
        put(('cases',0,'identity',key),old+[['input.A','output.Y']])
        put(('cases',0,'identity',key),list(reversed(old)))
    for name,d in doc['cases'][0]['identity']['outputs'].items():
        for key,v in d.items():
            put(('cases',0,'identity','outputs',name,key),not v if type(v) is bool else v+8)
    for bad in mutations:
        try:
            validate(bad)
        except (ValueError,KeyError,TypeError):
            continue
        raise ValueError('corrupt public record falsely passed')
    return len(mutations)


def malformed_controls():
    controls=(b'{"bad":1,"bad":2}\n',b'{"n":NaN}\n',b'{}\n{}\n',b'{}',b'{'+b' '*32768+b'}\n')
    for bad in controls:
        try:
            decode(bad)
        except ValueError:
            continue
        raise ValueError('malformed JSON falsely passed')
    return len(controls)


def self_test():
    # Pure synthetic envelope built by independent oracle, not candidate run.
    doc=dict(schema=1,status='computed',scope='typed-functions-experimental',
        function_plan_version=1,source_sha256=SOURCE_SHA,plan_id='a'*64,
        compile_count=1,execute_count=2,example_bound_bytes=32768,
        cases=[oracle(x) for x in CASES])
    raw=json.dumps(doc,separators=(',',':')).encode('ascii')+b'\n'
    validate(decode(raw))
    n=corrupt_controls(doc)
    m=malformed_controls()
    print(f'SYNTHETIC SELF-TEST ONLY: {n} corrupt records and {m} malformed JSON rejected; no example executed.')


def run(exe):
    p=subprocess.run([str(exe)],capture_output=True,timeout=60,check=False)
    check(p.returncode==0 and not p.stderr,('example exit/stderr',p.returncode,p.stderr[:512],p.stdout[:512]))
    return p.stdout,decode(p.stdout)


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('exe',type=Path,nargs='?')
    ap.add_argument('--self-test',action='store_true')
    args=ap.parse_args()
    check(sha(SOURCE)==SOURCE_SHA,'frozen source identity')
    if args.self_test:
        check(args.exe is None,'self-test takes no executable')
        self_test()
        return
    if args.exe is None:
        ap.error('supply example executable or --self-test')
    exe=args.exe.resolve(strict=True)
    raw,doc=run(exe)
    receipts=validate(doc)
    again,doc2=run(exe)
    validate(doc2)
    check(raw==again,'two independent invocations exact bytes/plan IDs')
    n=corrupt_controls(doc)
    m=malformed_controls()
    for i,c in enumerate(receipts,1):
        print('case',i,'B/W/P/R',c['combined_backing_bound'],c['combined_work_bound'],
              c['combined_payload_bound'],c['response_bound_bytes'],
              'entry live',c['call_entry_live_numeric_backing_bytes'],
              'return live',c['call_return_live_numeric_backing_bytes'],
              'peak/final',c['accounted_numeric_backing_peak_bytes'],c['final_live_numeric_backing_bytes'])
    print('stdout SHA-256',sha(raw))
    print(f'PASS: 2 real example invocations, 2 exact cases each, {n} corrupt-record and {m} malformed JSON controls')
    print('Direct runtime cap/rollback/cancellation refusals require independent Rust host tests.')


if __name__=='__main__':
    main()
