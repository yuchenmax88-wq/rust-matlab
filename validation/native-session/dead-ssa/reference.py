#!/usr/bin/env python3
"""Independent symbolic owner-lifetime case for the sole native REPL R2 amendment."""
from pathlib import Path
import json,struct,sys
P=Path(__file__).resolve().parent
def bits(x):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
a=dict(shape=[1,1],bits=[bits(1.)]);y=dict(shape=[1,1],bits=[bits(6.)])
def desc(token,ar):
 return dict(kind='dense',dtype='f64',shape=ar['shape'],encoding='native-array-descriptor-v1',logical_elements=1,backing_elements=1,backing_bytes=8,offset=0,strides=[1,1],canonical_owner=True,owner_token=token)
def op(work=0,payload=0,alloc=0,inputs=0,kernels=0,scales=0):
 return dict(operation_work_spent=work,operation_payload_spent=payload,operation_accepted_allocations=alloc,input_owners=inputs,kernels_started=kernels,view_calls=0,materialize_calls=0,scale_calls=scales,gemm_calls=0)
def record(line,variables,precommit,live,peak,op_=None,kind='descriptor',budget=None):
 if kind=='descriptor':bound=2048+sum(1024+len(k)for k in variables)
 elif kind=='get':bound=2048+sum(384+len(k)+19*len(v['bits'])for k,v in variables.items())
 else:bound=2048
 r=dict(line=line,variables=variables,kind=kind,op=op_ or op(),precommit=precommit,live=live,bound=bound,exact_peak=peak)
 if budget is not None:r['budget']=budget
 return r
def budget(line,committed,live,spent,payload,alloc,peak):
 return record(line,{},committed,live,peak,kind='budget',budget=dict(committed_bytes=committed,live_owners=live,work_spent=spent,payload_spent=payload,accepted_allocations=alloc,peak_resident_bytes=peak))
# A retains one scalar owner, two scale calls allocate intermediate and final
# owners (3 total live at transient peak). First Y no longer bound after second
# assignment; R2 drops register Arcs before snapshot while old/staged maps live.
# Independent exact scalars: 1*2*3=6. W=3+4+4, P=8, owner peak 24; before
# publication only A and final Y remain, precommit=16 and live owner count=2.
C=[dict(label='dead_ssa_transient_peak_vs_precommit',cap=dict(resident=24,work=12,payload=8,disk=0,slots=3,metadata=1<<20,response=2<<20),files={'source':dict(array=a,fmt='nvdense1')},startup=[],exit=0,flags=[],expected_files={},quit=True,records=[
 record(':load A @source',{'A':desc('a',a)},8,1,8,op(3,8,1,1)),
 record('Y=scale_f64(A,2);Y=scale_f64(Y,3);',{'Y':desc('final',y)},16,2,24,op(8,0,2,1,2,2)),
 budget(':budget',16,2,11,8,3,24),
 record(':get Y',{'Y':dict(kind='dense',dtype='f64',shape=[1,1],encoding='ieee754-binary64-hex-word',bits=y['bits'])},16,2,24,op(1,0,0,1),kind='get'),
 budget(':budget',16,2,12,8,3,24),
 record(':clear',{},16,2,24),
 budget(':budget',0,0,12,8,3,24)
 ])]
sys.path.insert(0,str(P.parent))
from metadata import decorate_session
decorate_session(C)
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(C,sort_keys=True,separators=(',',':'))+'\n').encode())
 print(len(C),sum(len(c['records'])for c in C))
