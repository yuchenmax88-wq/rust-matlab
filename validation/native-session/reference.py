#!/usr/bin/env python3
"""Independent tracked REPL synthetic session model and exact carrier references."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from metadata import decorate_session,quote,context
from math import prod
from itertools import product
import hashlib,json,struct
P=Path(__file__).resolve().parent
def word(v):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(v)))[0]
def arr(shape,vals):return dict(shape=shape,bits=list(map(word,vals)))
def carrier(a,fmt):
 h=(b'NVARRAY1'+bytes([len(a['shape'])])+bytes(7)+b''.join(struct.pack('<Q',v)for v in a['shape']))if fmt=='nvarray1'else b'NVDENSE1'+struct.pack('<QQ',*a['shape'])
 return h+b''.join(int(b,16).to_bytes(8,'little')for b in a['bits'])
def canonical(s):
 if 0 in s:return [0]*len(s)
 out=[];x=1
 for n in s:out.append(x);x*=n
 return out
def descriptor(owner,a,shape=None,strides=None,offset=0,kind='dense',canonical_owner=True):
 s=a['shape']if shape is None else shape
 return dict(kind=kind,dtype='f64',shape=s,encoding='native-array-descriptor-v1',logical_elements=prod(s),backing_elements=len(a['bits']),backing_bytes=8*len(a['bits']),offset=offset,strides=canonical(s)if strides is None else strides,canonical_owner=canonical_owner,owner_token=owner)
def data(a):return dict(kind='dense',dtype='f64',shape=a['shape'],encoding='ieee754-binary64-hex-word',bits=a['bits'])
def file(a,fmt):b=carrier(a,fmt);return dict(kind='dense',dtype='f64',shape=a['shape'],encoding=fmt+'-le-f64',bytes=len(b),sha256=hashlib.sha256(b).hexdigest())
def success(line,variables,work=0,payload=0,alloc=0,input_owners=0,kernels=0,views=0,mat=0,scale=0,gemm=0,precommit=None,live=None,kind='descriptor',**kwargs):
 rec=dict(line=line,variables=variables,kind=kind,op=dict(operation_work_spent=work,operation_payload_spent=payload,operation_accepted_allocations=alloc,input_owners=input_owners,kernels_started=kernels,view_calls=views,materialize_calls=mat,scale_calls=scale,gemm_calls=gemm),precommit=precommit,live=live)
 if kind=='descriptor':rec['bound']=2048+sum(1024+len(n)for n in variables)
 elif kind=='get':rec['bound']=2048+sum(384+len(n)+19*len(v['bits'])for n,v in variables.items())
 else:rec['bound']=2048
 rec.update(kwargs);return rec
def bad(line,code,stage='admission',kernels=0,**kw):return dict(line=line,error=dict(code=code,stage=stage,kernels_started=kernels,**kw))
def budget(line,committed,owners,spent,payload,alloc,peak=None):
 return success(line,{},precommit=committed,live=owners,kind='budget',budget=dict(committed_bytes=committed,live_owners=owners,work_spent=spent,payload_spent=payload,accepted_allocations=alloc,**({'peak_resident_bytes':peak}if peak is not None else {})))
def caps(B=1<<20,W=100000,P=1<<20,D=1<<20,S=16,M=1<<20,R=2<<20):return dict(resident=B,work=W,payload=P,disk=D,slots=S,metadata=M,response=R)
def inputs(**files):return {k:dict(array=a,fmt=f)for k,(a,f)in files.items()}
def case(label,cap,files,records,startup=None,exit=0,flags=None,expected_files=None,quit=True):
 return dict(label=label,cap=cap,files=files,records=records,startup=startup or [],exit=exit,flags=flags or [],expected_files=expected_files or {},quit=quit)
C=[]
a=arr([3,2,1,1],[1.,-0.,5e-324,4.,5.,6.])
da=descriptor('old',a);reverse=descriptor('old',a,[3,2,1,1],[-1,3,6,6],2,'dense-view',False)
qdesc=descriptor('old',a,[2,3,2,1],[3,-1,0,6],2,'dense-view',False)
# independent mapping: reverse original axis0, swap first two, broadcast axis2.
w=[a['bits'][c*3+(2-i)]for z in range(2)for i in range(3)for c in range(2)]
m=dict(shape=[2,3,2,1],bits=w);dm=descriptor('mat',m)
newa=dict(shape=[3,4],bits=w);ra=descriptor('mat',m,[3,4],[1,3],0,'dense-view',True)
l=descriptor('reload',newa)
C.append(case('rank4_persistent_owner_transactions',caps(),inputs(source=(a,'nvarray1')),[
 budget(':budget',0,0,0,0,0,0),
 success(':load A @source',{'A':da},work=18,payload=48,alloc=1,input_owners=1,precommit=48,live=1),
 success('B=A;',{'B':da},input_owners=1,precommit=48,live=1),
 success('X=nd_slice(A,1,3,3,-1);',{'X':reverse},input_owners=1,kernels=1,views=1,precommit=48,live=1),
 success(':describe X',{'X':reverse},precommit=48,live=1),
 success(':get X',{'X':data(dict(shape=a['shape'],bits=[a['bits'][i] for i in (2,1,0,5,4,3)]))},work=30,input_owners=1,precommit=48,live=1,kind='get'),
 bad(':save X nvarray1 @blocked','R_ND_MATERIALIZE_REQUIRED','repl'),
 success('P=nd_permute(X,2,1,3,4);Q=nd_broadcast(P,2,3,2,1);',{'Q':qdesc},input_owners=1,kernels=2,views=2,precommit=48,live=1),
 success('M=nd_materialize(Q);',{'M':dm},work=72,alloc=1,input_owners=1,kernels=1,mat=1,precommit=144,live=2),
 success('A=nd_reshape(M,3,4);',{'A':ra},input_owners=2,kernels=1,views=1,precommit=144,live=2),
 success(':get A',{'A':data(newa)},work=12,input_owners=1,precommit=144,live=2,kind='get'),
 success(':get B',{'B':data(a)},work=6,input_owners=1,precommit=144,live=2,kind='get'),
 success(':save A nvdense1 @saved',{'A':file(newa,'nvdense1')},work=39,payload=120,input_owners=1,precommit=144,live=2,kind='save',output_bytes=120,disk_reserved_bytes=120,temporary_cleanup_pending=False),
 success(':load L @saved',{'L':l},work=36,payload=96,alloc=1,input_owners=1,precommit=240,live=3),
 success(':get L',{'L':data(newa)},work=12,input_owners=1,precommit=240,live=3,kind='get'),
 budget(':budget',240,3,225,264,3,240),
 success(':clear',{},precommit=240,live=3),
 budget(':budget',0,0,225,264,3,240)
 ],expected_files={'saved':dict(array=newa,fmt='nvdense1')}))
# Native mode owner identity across giant logical view and exhausted numerical credits.
a1=arr([1],[3.5]);d1=descriptor('a',a1);giant=descriptor('a',a1,[(1<<64)-1],[0],0,'dense-view',False)
C.append(case('giant_metadata_exhausted',caps(B=8,W=3,P=8,D=0,S=1),inputs(source=(a1,'nvarray1')),[
 success(':load A @source',{'A':d1},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),
 success('B=nd_broadcast(A,18446744073709551615);',{'B':giant},input_owners=1,kernels=1,views=1,precommit=8,live=1),
 success(':describe B',{'B':giant},precommit=8,live=1),
 bad(':get B','R5_RESPONSE_RESOURCE','serialize'),
 bad(':save B nvarray1 @blocked','R_ND_MATERIALIZE_REQUIRED','repl'),
 budget(':budget',8,1,3,8,1,8)
 ]))
# Same-session rebind with old alias; cap and work never replenish after clear.
sa=arr([1,1],[2.]);sb=arr([1,1],[4.]);s0=descriptor('old',sa);s1=descriptor('scaled',sb)
C.append(case('cumulative_work_and_resident',caps(B=16,W=7,P=8,D=0,S=2),inputs(source=(sa,'nvdense1')),[
 success(':load A @source',{'A':s0},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),
 success('B=A;',{'B':s0},input_owners=1,precommit=8,live=1),
 bad('A=scale_f64(A,2);Y=missing;','R_UNKNOWN_NAME','compile'),
 success('A=scale_f64(A,2);',{'A':s1},work=4,alloc=1,input_owners=1,kernels=1,scale=1,precommit=16,live=2),
 bad(':get A','R_NATIVE_WORK_LIMIT'),
 success('C=A;',{'C':s1},input_owners=2,precommit=16,live=2),
 bad('D=nd_materialize(A);','R_NATIVE_RESIDENT_LIMIT'),
 budget(':budget',16,2,7,8,2,16),
 success(':clear',{},precommit=16,live=2),
 budget(':budget',0,0,7,8,2,16),
 bad(':load E @source','R_NATIVE_WORK_LIMIT'),
 budget(':budget',0,0,7,8,2,16)
 ]))
em=arr([0],[]);e0=descriptor('empty0',em);e1=descriptor('empty1',em)
C.append(case('empty_owners_count_slots',caps(B=0,W=0,P=0,D=0,S=1),inputs(source=(em,'nvarray1')),[
 success(':load A @source',{'A':e0},alloc=1,input_owners=1,precommit=0,live=1),
 success('B=A;',{'B':e0},input_owners=1,precommit=0,live=1),
 bad('C=nd_materialize(A);','R_NATIVE_OWNER_LIMIT'),
 budget(':budget',0,1,0,0,1,0),
 success(':clear',{},precommit=0,live=1),
 budget(':budget',0,0,0,0,1,0),
 success(':load A @source',{'A':e1},alloc=1,input_owners=1,precommit=0,live=1),
 budget(':budget',0,1,0,0,2,0)
 ]))
big=arr([100],range(100));bd=descriptor('a',big)
C.append(case('descriptor_response_cap',caps(R=3073),inputs(source=(big,'nvarray1')),[
 success(':load A @source',{'A':bd},work=300,payload=800,alloc=1,input_owners=1,precommit=800,live=1),
 success('B=A;',{'B':bd},input_owners=1,precommit=800,live=1),
 bad(':vars','R5_RESPONSE_RESOURCE','serialize'),
 bad(':get A','R5_RESPONSE_RESOURCE','serialize'),
 budget(':budget',800,1,300,800,1,800),
 success(':clear',{},precommit=800,live=1),
 budget(':budget',0,0,300,800,1,800)
 ]))
C.append(case('replace_load_needs_both_live',caps(B=8),inputs(source=(sa,'nvdense1'),other=(sb,'nvdense1')),[
 success(':load A @source',{'A':s0},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),
 bad(':load A @other','R_NATIVE_RESIDENT_LIMIT'),
 success(':get A',{'A':data(sa)},work=1,input_owners=1,precommit=8,live=1,kind='get'),
 budget(':budget',8,1,4,8,1,8)
 ]))
# Startup exact-path alias shares actual one owner; lexical startup order reversed.
C.append(case('startup_alias',caps(),inputs(source=(sa,'nvdense1')),[
 budget(':budget',8,1,3,8,1,8),
 success(':vars',{'A':s0,'B':s0},precommit=8,live=1),
 success('A=scale_f64(A,2);',{'A':s1},work=4,alloc=1,input_owners=1,kernels=1,scale=1,precommit=16,live=2),
 success(':get B',{'B':data(sa)},work=1,input_owners=1,precommit=16,live=2,kind='get'),
 budget(':budget',16,2,8,8,2,16)
 ],startup=[('B','source'),('A','source')]))
MAX=float.fromhex('0x1.fffffffffffffp+1023');am=arr([1,1],[MAX]);dmax=descriptor('a',am)
C.append(case('overflow_irrevocable_paid_rollback',caps(B=16,W=8,P=8,S=2),inputs(source=(am,'nvdense1')),[
 success(':load A @source',{'A':dmax},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),
 bad('Y=scale_f64(A,2);','R_NATIVE_SCALE_NONFINITE','execute',1,element_index=0,raw_bits='7ff0000000000000'),
 # Actual failed value allocation is accepted then discarded; paid work remains.
 budget(':budget',8,1,7,8,2,16),
 bad(':describe Y','R5_RESULT_NAME','serialize'),
 success(':get A',{'A':data(am)},work=1,input_owners=1,precommit=8,live=1,kind='get'),
 budget(':budget',8,1,8,8,2,16)
 ]))
for k,cap,code in [
 ('load_work_short',caps(B=8,W=2,P=8),'R_NATIVE_WORK_LIMIT'),
 ('load_payload_short',caps(B=8,W=3,P=7),'R_NATIVE_PAYLOAD_LIMIT'),
 ('load_resident_short',caps(B=7,W=3,P=8),'R_NATIVE_RESIDENT_LIMIT')
 ]:C.append(case(k,cap,inputs(source=(sa,'nvdense1')),[bad(':load A @source',code),budget(':budget',0,0,0,0,0,0)]))
for k,cap,code in [
 ('save_payload_short',caps(P=39),'R_NATIVE_PAYLOAD_LIMIT'),
 ('save_disk_short',caps(D=31),'R_NATIVE_DISK_LIMIT')
 ]:C.append(case(k,cap,inputs(source=(a1,'nvarray1')),[success(':load A @source',{'A':d1},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),bad(':save A nvarray1 @blocked',code),budget(':budget',8,1,3,8,1,8)]))
# Existing destination no overwrite, malformed controls, source framing, exact rank0 file reload.
z0=arr([],[-0.]);zdesc=descriptor('z',z0)
C.append(case('rank0_file_and_recovery',caps(),inputs(source=(z0,'nvarray1'),existing=(sa,'nvdense1')),[
 success(':load Z @source',{'Z':zdesc},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),
 bad(':save Z nvdense1 @blocked','R_NATIVE_OUTPUT_FORMAT'),
 bad(':save Z garbage @blocked','R_REPL_COMMAND','repl'),
 bad(':save Z nvarray1 @existing','R_NATIVE_OUTPUT_EXISTS','output'),
 bad(':describe Missing','R5_RESULT_NAME','serialize'),
 bad(':get !','R_REPL_COMMAND','repl'),
 bad(':load A ','R_REPL_COMMAND','repl'),
 bad('A=1;% 中文','R_SOURCE','compile'),
 success(':get Z',{'Z':data(z0)},work=1,input_owners=1,precommit=8,live=1,kind='get'),
 success(':save Z nvarray1 @saved',{'Z':file(z0,'nvarray1')},work=5,payload=24,input_owners=1,precommit=8,live=1,kind='save',output_bytes=24,disk_reserved_bytes=24,temporary_cleanup_pending=False),
 budget(':budget',8,1,9,32,1,8)
 ],expected_files={'saved':dict(array=z0,fmt='nvarray1')}))
# Descriptor response one-short preflight must not ingest or allocate.
C.append(case('descriptor_one_short',caps(R=3072),inputs(source=(sa,'nvdense1')),[
 bad(':load A @source','R5_RESPONSE_RESOURCE','serialize'),budget(':budget',0,0,0,0,0,0)
 ]))
# Raw framing errors recover in same native session.
C.append(case('native_framing_recovery',caps(),inputs(source=(sa,'nvdense1')),[
 dict(bad('','R_SOURCE','compile'),raw_hex='ff413d313b'),
 dict(bad('','R_SOURCE','compile'),oversized=True),
 success(':load A @source',{'A':s0},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),
 success(':get A',{'A':data(sa)},work=1,input_owners=1,precommit=8,live=1,kind='get'),
 budget(':budget',8,1,4,8,1,8)
 ]))
C.append(case('startup_invalid_header',caps(),{'bad':dict(raw_override=(b'NOTMAGIC'+bytes(16)).hex())},[
 bad('','R_NATIVE_FILE_FORMAT','input',input_offset=0)
 ],startup=[('A','bad')],exit=2,quit=False))
# Invocation errors before session reads. Separate raw flag override.
for label,cap,flags,code,stage in [
 ('missing_resource',caps(),['omit_work'],'R_CLI_USAGE','cli'),
 ('duplicate_resource',caps(),['duplicate_resident'],'R_CLI_USAGE','cli'),
 ('zero_owner_slots',caps(S=0),[],'R_CLI_USAGE','cli'),
 ('short_metadata',caps(M=0),[],'R_NATIVE_METADATA_LIMIT','admission'),
 ('response_below_floor',caps(R=2047),[],'R_CLI_USAGE','cli')
 ]:C.append(case(label,cap,{},[bad('',code,stage)],exit=2,flags=flags,quit=False))
# Separate exact/one-short metadata-only cases. Existing 22 sessions unchanged.
qcap=context(16,3)+quote('B=A;',1)['program']
C.append(case('metadata_program_exact',caps(M=qcap),inputs(source=(sa,'nvdense1')),[success(':load A @source',{'A':s0},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),success('B=A;',{'B':s0},input_owners=1,precommit=8,live=1),budget(':budget',8,1,3,8,1,8)]))
C.append(case('metadata_program_one_short',caps(M=qcap-1),inputs(source=(sa,'nvdense1')),[success(':load A @source',{'A':s0},work=3,payload=8,alloc=1,input_owners=1,precommit=8,live=1),bad('B=A;','R_NATIVE_METADATA_LIMIT'),bad(':describe B','R5_RESULT_NAME','serialize'),budget(':budget',8,1,3,8,1,8)]))
decorate_session(C)
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(C,sort_keys=True,separators=(',',':'))+'\n').encode());print(len(C),sum(len(c['records'])for c in C))
