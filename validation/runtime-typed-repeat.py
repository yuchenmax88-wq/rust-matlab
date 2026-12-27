#!/usr/bin/env python3
"""Public independent NV-A03c typed_repeat synthetic host witness (repo MIT).
Build: cargo build --locked --offline --release --features
runtime-foundation-experimental --example typed_repeat
Run: python -I -B validation/runtime-typed-repeat.py target/release/examples/typed_repeat
Use .exe on Windows. No third-party packages, external inputs, file adapter,
network or hidden data. Actual resource-limit/cancellation failures require
separate Rust host tests; receipt corruption is an oracle test only.
"""
import argparse
import copy
from fractions import Fraction as F
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess

SOURCE = b'Initial=X;\nrepeat(N,4)\nX=gemm_f64(A,X);\nend\nY=X;\n'
SOURCE_SHA = 'c22bc55b38fdbbaa3f3393dd493cfda7f2bb0c459c539789333c94fda1245dbf'
CASES = ((0,[8,4]),(3,[4,8]),(4,[4,8]))


def check(ok,label):
    if not ok:
        raise ValueError(str(label))


def sha(b):
    return hashlib.sha256(b).hexdigest()


def sha_words(words):
    return sha(b''.join(bytes.fromhex(w)[::-1] for w in words))


def value(seq,shape):
    words=[struct.pack('>d',float(x)).hex() for x in seq]
    return dict(shape=shape,bits=words,raw_le_sha256=sha_words(words))


def equal(actual,expected,label):
    check(type(actual) is type(expected),(label,'type'))
    if type(expected) is dict:
        for key,want in expected.items():
            check(key in actual,(label,'missing',key))
            equal(actual[key],want,(label,key))
    elif type(expected) is list:
        check(len(actual)==len(expected),(label,'length'))
        for i,(a,b) in enumerate(zip(actual,expected)):
            equal(a,b,(label,i))
    else:
        check(actual==expected,(label,actual,expected))


def oracle(count,x):
    # All input/recurrence values are dyadic rationals, exactly representable.
    # Independent recurrence, not interpreter or candidate-produced words.
    x0=list(map(F,x))
    v=x0[:]
    steps=[]
    for _ in range(count):
        v=[v[0]/2+v[1]/4,v[1]/2]
        steps.append(value(v,[2,1]))
    # Public declared maxima and each actual region's live-set/quote algebra.
    m,k,n=2,2,1
    maximum=4
    def q(d):
        return 8*d+16
    def h(d):
        return d+10
    ingress=8*(m*k+k*n+1)
    generated=8*m*n
    backing=ingress+maximum*generated
    qpre=q(4)+q(1)+2*q(2)
    qbody=qpre+2*q(2)
    qpost=qpre+q(2)
    gemm_work=2*m*k*n+m*k+k*n+m*n
    wbody=gemm_work+(m*n+2)
    binder=h(4)+h(1)+h(2)
    carry=binder+h(2)
    post=carry+h(2)
    work=binder+4+carry+maximum*(4+wbody+carry)+post
    payload=backing+qpre+maximum*qbody+qpost
    final=ingress+(generated if count else 0)
    peaks=[ingress]+[ingress+generated*min(i+1,2) for i in range(count)]+[final]
    live=[ingress]+[ingress+generated]*count+[final]
    receipt=dict(accounted_numeric_backing_peak_bytes=max(peaks),
        after_region_numeric_backing_bytes=live,body_boundary_work=carry,
        body_kernels=[1]*count,body_potential_generated_bytes_per_iteration=generated,
        body_region_payload=qbody,body_region_work=wbody,combined_backing_bound=backing,
        combined_payload_bound=payload,combined_work_bound=work,count_control_work=4,
        cow_copied_bytes=0,cow_detaches=0,cow_written_bytes=0,executed_literal_bytes=0,
        final_live_numeric_backing_bytes=final,gemm_borrowed_bytes=count*8*(m*k+k*n),
        gemm_calls=count,gemm_input_copy_bytes=0,gemm_output_bytes=count*generated,
        gemm_scratch_heap_peak=0,gemm_work=count*gemm_work,generated_dense_buffers=count,
        generated_dense_bytes=count*generated,host_binding_work_bound=binder,
        ingress_unique_capacity_bytes=ingress,iteration_control_work=4,
        iterations_completed=count,iterations_requested=count,max_iterations=maximum,
        pin_binding_work_bound=0,plan_literal_bytes=0,plan_literal_refs=0,
        post_boundary_work=post,post_kernels=0,post_potential_generated_bytes=0,
        post_region_payload=qpost,post_region_work=0,pre_boundary_work=carry,pre_kernels=0,
        pre_potential_generated_bytes=0,pre_region_payload=qpre,pre_region_work=0,
        region_peak_numeric_backing_bytes=peaks,response_bound_bytes=0,total_kernels=count,
        view_numeric_bytes_copied=0,view_ops=0)
    inputs=dict(A=value([F(1,2),0,F(1,4),F(1,2)],[2,2]),N=value([count],[1,1]),X=value(x0,[2,1]))
    identity=dict(final_x_backing_bytes=16,final_x_column_view=False,
        final_x_same_original_x=count==0,final_x_shares_a=False,
        final_x_shares_original_x=count==0,initial_same_original_x=True,y_same_final_x=True)
    return dict(inputs=inputs,Initial=value(x0,[2,1]),X=value(v,[2,1]),Y=value(v,[2,1]),
                identity=identity,receipt=receipt,steps=steps)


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
    d=json.loads(raw,object_pairs_hook=pairs,parse_constant=bad_constant)
    check(type(d) is dict,'JSON object')
    return d


def validate(doc):
    equal(doc,dict(schema=1,status='computed',scope='typed-repeat-experimental',
        repeat_plan_version=1,source_sha256=SOURCE_SHA,compile_count=1,
        execute_count=3,example_bound_bytes=32768),'job identity')
    plan_id=doc.get('plan_id')
    check(type(plan_id) is str and re.fullmatch(r'[0-9a-f]{64}',plan_id) is not None,'plan id')
    check('code' not in doc and 'error' not in doc,'success not diagnostic')
    check(type(doc['cases']) is list and len(doc['cases'])==3,'three cases')
    for i,(case,(count,x)) in enumerate(zip(doc['cases'],CASES),1):
        expected=oracle(count,x)
        # Mathematical prefix witnesses in the preregistration are NOT
        # retained historical runtime handles; actual example has no steps.
        expected.pop('steps')
        equal(case,expected,('case',i))
        check('steps' not in case,'example must omit historical trajectory')
        if 'plan_id' in case:
            equal(case['plan_id'],plan_id,('case plan id',i))
        if 'parent' in case:
            equal(case['parent'],None,('parent',i))
        if 'pins' in case:
            equal(case['pins'],[],('pins',i))
    return [c['receipt'] for c in doc['cases']]


def corrupt_controls(doc):
    records=[]
    def put(path,value):
        d=copy.deepcopy(doc)
        a=d
        for k in path[:-1]:
            a=a[k]
        a[path[-1]]=value
        records.append(d)
    put(('source_sha256',),'0'*64)
    put(('plan_id',),'wrong-plan-id')
    put(('repeat_plan_version',),2)
    put(('compile_count',),3)
    put(('execute_count',),2)
    put(('example_bound_bytes',),32769)
    put(('cases',1,'inputs','N'),doc['cases'][0]['inputs']['N'])
    put(('cases',1,'Initial'),doc['cases'][0]['Initial'])
    put(('cases',1,'X'),doc['cases'][0]['X'])
    put(('cases',2,'Y'),doc['cases'][1]['Y'])
    wrong=copy.deepcopy(doc)
    wrong['cases'][2]['Y']['bits'].reverse()
    wrong['cases'][2]['Y']['raw_le_sha256']=sha_words(wrong['cases'][2]['Y']['bits'])
    records.append(wrong)
    put(('cases',1,'Y','raw_le_sha256'),'0'*64)
    put(('cases',0,'identity','final_x_same_original_x'),False)
    put(('cases',2,'identity','final_x_shares_original_x'),True)
    put(('cases',2,'identity','final_x_backing_bytes'),32)
    put(('cases',1,'identity','y_same_final_x'),False)
    put(('cases',0,'receipt','body_kernels'),[1])
    put(('cases',1,'receipt','iterations_completed'),2)
    put(('cases',2,'receipt','total_kernels'),3)
    put(('cases',0,'receipt','combined_backing_bound'),119)
    put(('cases',1,'receipt','combined_work_bound'),442)
    put(('cases',2,'receipt','combined_payload_bound'),1223)
    put(('cases',2,'receipt','response_bound_bytes'),32768)
    put(('cases',2,'receipt','gemm_input_copy_bytes'),16)
    put(('cases',2,'receipt','generated_dense_bytes'),48)
    put(('cases',2,'receipt','region_peak_numeric_backing_bytes'),[56,72,88,104,120,120])
    put(('cases',2,'receipt','after_region_numeric_backing_bytes'),[56,72,88,104,120,120])
    put(('cases',2,'receipt','final_live_numeric_backing_bytes'),120)
    put(('cases',2,'receipt','accounted_numeric_backing_peak_bytes'),120)
    put(('cases',2,'receipt','pre_kernels'),False)
    for bad in records:
        try:
            validate(bad)
        except (ValueError,KeyError,TypeError):
            continue
        raise ValueError('corrupt record falsely passed')
    return len(records)


def run(exe):
    p=subprocess.run([str(exe)],capture_output=True,timeout=60,check=False)
    check(p.returncode==0 and not p.stderr,('exit/stderr',p.returncode,p.stderr[:512],p.stdout[:512]))
    return p.stdout,decode(p.stdout)


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('exe',type=Path)
    exe=ap.parse_args().exe.resolve(strict=True)
    check(sha(SOURCE)==SOURCE_SHA,'frozen public source identity')
    raw,doc=run(exe)
    receipts=validate(doc)
    again,doc2=run(exe)
    validate(doc2)
    check(raw==again,'repeat exact bytes/plan IDs')
    mutations=corrupt_controls(doc)
    for bad in (b'{"bad":1,"bad":2}\n',b'{"n":NaN}\n',b'{}\n{}\n'):
        try:
            decode(bad)
        except ValueError:
            continue
        raise ValueError('malformed JSON falsely passed')
    for c in receipts:
        print('N',c['iterations_requested'],'B/W/P',c['combined_backing_bound'],
              c['combined_work_bound'],c['combined_payload_bound'],'peak',c['region_peak_numeric_backing_bytes'],
              'live',c['after_region_numeric_backing_bytes'])
    print('stdout SHA-256',sha(raw))
    print(f'PASS: 2 complete example invocations, 3 exact cases each, {mutations} corrupt-record and 3 malformed JSON controls')
    print('Actual resource and cancellation refusals are covered independently by Rust host tests, not example CLI flags.')


if __name__=='__main__':
    main()
