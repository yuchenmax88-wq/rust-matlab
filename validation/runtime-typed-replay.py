#!/usr/bin/env python3
"""Public synthetic NV-A03b typed_replay host witness (repository MIT).
Build with cargo build --locked --offline --release --features
runtime-foundation-experimental --example typed_replay; run:
python -I -B validation/runtime-typed-replay.py target/release/examples/typed_replay
Use the .exe on Windows. No third-party packages, network, hidden inputs,
or persistent files. Actual resource-limit/cancellation failures are tested
by Rust host tests; example corruption tests are not actual failure runs.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess


def check(ok, label):
    if not ok:
        raise ValueError(str(label))


def sha(data):
    return hashlib.sha256(data).hexdigest()


def sha_words(words):
    return sha(b''.join(bytes.fromhex(w)[::-1] for w in words))


def sha_ints(values):
    return sha(b''.join(struct.pack('<Q', v) for v in values))


def equal(actual, expected, label):
    check(type(actual) is type(expected), (label, 'type'))
    if type(expected) is dict:
        for key, value in expected.items():
            check(key in actual, (label, 'missing', key))
            equal(actual[key], value, (label, key))
    elif type(expected) is list:
        check(len(actual) == len(expected), (label, 'length'))
        for i, (a, b) in enumerate(zip(actual, expected)):
            equal(a, b, (label, i))
    else:
        check(actual == expected, (label, actual, expected))


PRODUCER = b'S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n'
CONSUMER = (b'Alias=B;\nif lt(P,0)\nC=cow_set_f64(B,1,1,-0);\n'
            b'else\nC=cow_set_f64(B,2,1,7);\nend\nD=gemm_f64(C,P);\n')
PRODUCER_SHA = '6531c73f5d2c4fec6ccdc3a7884e8bc0a728ab3be8bfe2ac4b93617812955090'
CONSUMER_SHA = 'e8f49e857c503dc77483aa32ef18f0f3c5496206486edce37a790148928fd4a0'
INPUTS = (
    ([(1,1,2),(1,2,-1),(2,3,4),(3,1,1),(3,1,-1)], [3,5,7], -2),
    ([(1,3,3),(2,1,-2),(3,2,5),(3,2,-1),(1,1,1)], [2,-1,4], 3),
)


def dense(values):
    bits = [struct.pack('>d', x).hex() for x in values]
    return dict(shape=[len(values), 1], bits=bits, raw_le_sha256=sha_words(bits))


def numeric_oracle(triples, x, p):
    # Exact small-integer reference, not candidate source execution.
    merged = {}
    for r, c, v in triples:
        key = (c - 1, r - 1)
        merged[key] = merged.get(key, 0) + v
    ptr, row, raw, y = [0], [], [], [0, 0, 0]
    for c in range(3):
        for (col, r), v in sorted(merged.items()):
            if c == col and v != 0:
                row.append(r)
                raw.append(struct.pack('>d', v).hex())
                y[r] += v * x[c]
        ptr.append(len(row))
    edit = y[:]
    if p < 0:
        edit[0] = -0.0
    else:
        edit[1] = 7
    # Ordinary GEMM canonicalizes all zero results.
    result = [v * p or 0.0 for v in edit]
    t_sha = sha(b''.join(struct.pack('<QQd', r,c,v) for r,c,v in triples))
    return dict(X=dense(x), P=dense([p]), Y=dense(y), Alias=dense(y),
                C=dense(edit), D=dense(result), taken_then=p < 0,
                input=dict(T_le_sha256=t_sha),
                csc=dict(shape=[3,3], nnz=len(row),
                         col_ptr_le_sha256=sha_ints(ptr), row_idx_le_sha256=sha_ints(row),
                         value_le_sha256=sha_words(raw)))


def receipt_oracle():
    m,n,k = 3,3,5
    u = min(k,m*n)
    t,x,y,p = 24*k,8*n,8*m,8
    b6 = t+x+8*(n+1)+16*u+4*k+16*m
    l7,o7 = 8,3*y
    ingress = 2*(t+x+p)
    b = ingress+2*(b6-t-x)+l7+2*o7
    w6 = (1_000_000+32*len(PRODUCER)+2*(32*(k+1)*(k.bit_length()+1)
          +32*(k+1)+24*(m+n+1)+64*(u+1))+4*(40+t+x))
    w7,h = 9*m+22,4*(3*k+n+m+41)
    r6 = 19*m+16384+128*(n+1+u)
    p7 = 15*(8*m+16)+5*24
    response = 8192+38*(n+1+4*m)
    a6 = 8*(n+1)+16*u+y
    a7 = 2*y
    checkpoints = [ingress+l7]
    for _ in range(2):
        checkpoints.extend((checkpoints[-1]+a6,checkpoints[-1]+a6+a7))
    return dict(ingress_unique_capacity_bytes=ingress,
        sparse_backing_bound_per_case=b6, sparse_new_capacity_bound_per_case=b6-t-x,
        consumer_plan_literal_bytes=l7, consumer_potential_output_bytes_per_case=o7,
        combined_backing_bound=b, sparse_pair_work_bound=w6, branch_work_bound_per_case=w7,
        host_binding_work_bound=h, combined_work_bound=w6+2*w7+h,
        reserved_sparse_response_bound=r6, branch_region_payload_per_case=p7,
        response_bound_bytes=response, combined_payload_bound=b+r6+2*p7+response,
        backing_checkpoints=checkpoints, accounted_numeric_backing_peak_bytes=max(checkpoints),
        producer_peak_local_bytes=t+x+a6, producer_retained_new_bytes_per_case=a6,
        consumer_generated_bytes_per_case=a7, producer_kernels_per_case=2,
        consumer_kernels_per_case=3, branch_predicate_evaluations_per_case=1,
        cow_copied_bytes_per_case=y, cow_written_bytes_per_case=8,
        handoff_numeric_copy_bytes=0,total_kernels=10)


def pairs(items):
    out = {}
    for key,val in items:
        check(key not in out, ('duplicate JSON key',key))
        out[key]=val
    return out


def bad_constant(word):
    raise ValueError(('non-JSON constant',word))


def decode(raw):
    check(0<len(raw)<=8801,'published response bound')
    check(raw.endswith(b'\n') and len(raw.splitlines())==1,'one complete JSON line')
    doc=json.loads(raw,object_pairs_hook=pairs,parse_constant=bad_constant)
    check(type(doc) is dict,'JSON object')
    return doc


def validate(doc):
    equal(doc,dict(schema=1,status='computed',scope='typed-host-replay-experimental',
            producer_plan_version=6,consumer_plan_version=7,
            producer_source_sha256=PRODUCER_SHA,consumer_source_sha256=CONSUMER_SHA,
            producer_compile_count=1,consumer_compile_count=1,
            producer_execute_count=2,consumer_execute_count=2),'job identity')
    for field in ('producer_plan_id','consumer_plan_id'):
        v=doc.get(field)
        check(type(v) is str and re.fullmatch(r'[0-9a-f]{64}',v) is not None,field)
    check(doc['producer_plan_id']!=doc['consumer_plan_id'],'distinct plans')
    check('code' not in doc and 'error' not in doc,'success not diagnostic')
    check(type(doc['cases']) is list and len(doc['cases'])==2,'two ordered cases')
    r=receipt_oracle()
    equal(doc['receipt'],r,'combined receipts')
    for i,(case,args) in enumerate(zip(doc['cases'],INPUTS),1):
        want=numeric_oracle(*args)
        taken=want['taken_then']
        want.update(case=i,producer_kernels=2,consumer_kernels=3,predicate_evaluations=1,
            pre_kernels=1,then_kernels=int(taken),else_kernels=int(not taken),post_kernels=1,
            cow_detaches=1,cow_copied_bytes=24,cow_written_bytes=8,
            gemm_borrowed_bytes=32,gemm_input_copy_bytes=0,gemm_output_bytes=24,
            gemm_scratch_heap_peak=0,handoff_numeric_copy_bytes=0,
            shared_y_b_alias=True,shared_s_alias=True,cow_detached=True,gemm_owned=True,
            gemm_calls=1,handoff_same_handle=True,handoff_shares_backing=True,
            handoff_same_ptr=True,alias_same_handle=True,c_new_backing=True,d_new_backing=True)
        equal(case,want,('case',i))
        for field in ('producer_plan_id','consumer_plan_id'):
            if field in case:
                equal(case[field],doc[field],('same plan',i,field))
        if 'B' in case:
            equal(case['B'],want['Y'],('same handoff B',i))
    check(doc['cases'][0]['Y']['bits']!=doc['cases'][1]['Y']['bits'],'not stale replay')
    return r


def corrupt_controls(doc):
    muts=[]
    def put(path,value):
        new=copy.deepcopy(doc)
        obj=new
        for key in path[:-1]:
            obj=obj[key]
        obj[path[-1]]=value
        muts.append(new)
    put(('producer_source_sha256',),'0'*64)
    put(('consumer_plan_id',),doc['producer_plan_id'])
    put(('producer_compile_count',),2)
    put(('consumer_execute_count',),1)
    put(('cases',1,'taken_then'),True)
    # Coherent hash of WRONG data must still fail exact independent oracle.
    wrong=copy.deepcopy(doc)
    wrong['cases'][0]['C']['bits'][0]='0000000000000000'
    wrong['cases'][0]['C']['raw_le_sha256']=sha_words(wrong['cases'][0]['C']['bits'])
    muts.append(wrong)
    wrong=copy.deepcopy(doc)
    wrong['cases'][1]['D']['bits'].reverse()
    wrong['cases'][1]['D']['raw_le_sha256']=sha_words(wrong['cases'][1]['D']['bits'])
    muts.append(wrong)
    put(('cases',1,'Y'),doc['cases'][0]['Y'])
    put(('cases',1,'X'),doc['cases'][0]['X'])
    put(('cases',0,'Alias','raw_le_sha256'),'f'*64)
    put(('cases',0,'input','T_le_sha256'),doc['cases'][1]['input']['T_le_sha256'])
    for key in ('col_ptr_le_sha256','row_idx_le_sha256','value_le_sha256'):
        put(('cases',0,'csc',key),doc['cases'][1]['csc'][key])
    put(('cases',0,'shared_y_b_alias'),False)
    put(('cases',0,'else_kernels'),1)
    put(('cases',1,'gemm_input_copy_bytes'),24)
    put(('receipt','consumer_potential_output_bytes_per_case'),48)
    put(('receipt','combined_backing_bound'),815)
    put(('receipt','combined_work_bound'),1005545)
    put(('receipt','combined_payload_bound'),28648)
    put(('receipt','handoff_numeric_copy_bytes'),8)
    put(('receipt','accounted_numeric_backing_peak_bytes'),816)
    put(('receipt','producer_kernels_per_case'),True)
    for bad in muts:
        try:
            validate(bad)
        except (ValueError,KeyError,TypeError):
            continue
        raise ValueError('corrupt public record falsely passed')
    return len(muts)


def execute(exe):
    proc=subprocess.run([str(exe)],capture_output=True,timeout=60,check=False)
    check(proc.returncode==0 and not proc.stderr,('example exit/stderr',proc.returncode,
          proc.stderr[:1000],proc.stdout[:1000]))
    return proc.stdout,decode(proc.stdout)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('exe',type=Path)
    exe=parser.parse_args().exe.resolve(strict=True)
    check(sha(PRODUCER)==PRODUCER_SHA and sha(CONSUMER)==CONSUMER_SHA,'frozen input sources')
    raw,doc=execute(exe)
    r=validate(doc)
    again,repeat=execute(exe)
    validate(repeat)
    check(raw==again,'exact repeated record and plan IDs')
    n=corrupt_controls(doc)
    for bad in (b'{"bad":1,"bad":2}\n',b'{"n":NaN}\n',b'{}\n{}\n'):
        try:
            decode(bad)
        except ValueError:
            continue
        raise ValueError('malformed JSON falsely passed')
    print('32 exact dense raw words, both T digests, six CSC digests and stage receipts')
    print('B/W/P/R/peak',r['combined_backing_bound'],r['combined_work_bound'],
          r['combined_payload_bound'],r['response_bound_bytes'],r['accounted_numeric_backing_peak_bytes'])
    print('stdout SHA-256',sha(raw))
    print(f'PASS: 2 example invocations, {n} corrupt-record and 3 malformed JSON controls')
    print('Actual lower-limit and cancellation failures require independent Rust host tests.')


if __name__=='__main__':
    main()
