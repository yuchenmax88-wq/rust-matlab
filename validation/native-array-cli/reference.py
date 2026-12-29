#!/usr/bin/env python3
"""Independent native N-D CLI fixture generator. Coordinate enumeration, exact RN products."""
from pathlib import Path
from itertools import product
from math import prod
from fractions import Fraction as Q
import hashlib,json,struct
P=Path(__file__).resolve().parent
def bits(x):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def val(w):return struct.unpack('<d',int(w,16).to_bytes(8,'little'))[0]
def arr(shape,values):return {'shape':shape,'bits':[bits(v)for v in values]}
def coords(s):return [tuple(reversed(c))for c in product(*(range(n)for n in reversed(s)))]
def transform(a,shape,fn):
 m=dict(zip(coords(a['shape']),a['bits']))
 return {'shape':shape,'bits':[m[fn(c)]for c in coords(shape)]}
def sl(a,ax,start,n,step):
 shape=a['shape'].copy();shape[ax]=n
 return transform(a,shape,lambda c:tuple(start+step*x if i==ax else x for i,x in enumerate(c)))
def perm(a,o):
 return transform(a,[a['shape'][i]for i in o],lambda c:tuple(c[o.index(i)]for i in range(len(o))))
def br(a,s):return transform(a,s,lambda c:tuple(0 if a['shape'][i]==1 else x for i,x in enumerate(c)))
def reshape(a,s):assert prod(s)==len(a['bits']);return dict(shape=s,bits=a['bits'].copy())
def scale(a,k):return arr(a['shape'],[float(Q(val(x))*Q(k))if val(x)!=0. else val(x)*k for x in a['bits']])
def gemm(a,b):
 m,k=a['shape'];kk,n=b['shape'];assert k==kk
 x=list(map(val,a['bits']));y=list(map(val,b['bits']));z=[]
 for j in range(n):
  for i in range(m):
   s=0.
   for l in range(k):s=float(Q(s)+Q(float(Q(x[l*m+i])*Q(y[j*k+l]))))
   z.append(0. if s==0 else s)
 return arr([m,n],z)
def carrier(a,fmt):
 if fmt=='nvarray1':header=b'NVARRAY1'+bytes([len(a['shape'])])+bytes(7)+b''.join(struct.pack('<Q',v)for v in a['shape'])
 else:header=b'NVDENSE1'+struct.pack('<QQ',*a['shape'])
 return header+b''.join(int(w,16).to_bytes(8,'little')for w in a['bits'])
def filedesc(a,fmt):
 b=carrier(a,fmt);return dict(kind='dense',dtype='f64',shape=a['shape'],encoding=fmt+'-le-f64',bytes=len(b),sha256=hashlib.sha256(b).hexdigest())
def jsondesc(a):return dict(kind='dense',dtype='f64',shape=a['shape'],encoding='ieee754-binary64-hex-word',bits=a['bits'])
def build(label,source,inputs,ops,result='Y',fmt=None,recipe=None):
 # Explicit independent operation list; no parser or product evaluator.
 env={name:a for name,path,f,a in inputs};unique={path:a for _,path,_,a in inputs}
 size=sum(len(a['bits'])for a in unique.values());nr=size;work=3*size;alloc=len(unique);views=mat=gem=scale_calls=0
 for name,k,*arg in ops:
  if k=='alias':env[name]=env[arg[0]];continue
  if k=='slice':a=sl(env[arg[0]],*arg[1:]);views+=1
  elif k=='permute':a=perm(env[arg[0]],arg[1]);views+=1
  elif k=='broadcast':a=br(env[arg[0]],arg[1]);views+=1
  elif k=='broadcast_unselected':a={'shape':arg[1],'bits':[]};views+=1 # deliberately metadata-only giant view, never selected/materialized
  elif k=='reshape':a=reshape(env[arg[0]],arg[1]);views+=1
  elif k=='materialize':
   a=env[arg[0]];mat+=1;alloc+=1;nr+=len(a['bits']);work+=(len(a['shape'])+2)*len(a['bits'])
  elif k=='scale':
   a=scale(env[arg[0]],arg[1]);scale_calls+=1;alloc+=1;nr+=len(a['bits']);work+=4*len(a['bits'])
  elif k=='gemm':
   aa,bb=map(env.get,arg);a=gemm(aa,bb);gem+=1;alloc+=1;nr+=len(a['bits']);m,inner=aa['shape'];n=bb['shape'][1];work+=len(aa['bits'])+len(bb['bits'])+2*m*n+2*m*n*inner
  else:raise ValueError(k)
  env[name]=a
 selected={result:env[result]}if result is not None else env
 payload=8*size;disk=0
 if fmt:
  a=env[result];disk=len(carrier(a,fmt));payload+=disk;work+=3*len(a['bits'])+(disk-8*len(a['bits']))//8;response=2048
 else:
  work+=sum(len(a['bits'])for a in selected.values());response=512+sum(384+len(name)+19*len(a['bits'])for name,a in selected.items())
 c=dict(label=label,source=source,inputs=[dict(name=n,path=p,fmt=f,array=a)for n,p,f,a in inputs],result=result,fmt=fmt,caps=[8*nr,work,payload,disk],expected={name:(filedesc(a,fmt)if fmt else jsondesc(a))for name,a in selected.items()},receipt=dict(kernels_started=views+mat+gem+scale_calls,view_calls=views,materialize_calls=mat,scale_calls=scale_calls,gemm_calls=gem,input_owners=len(unique),accepted_allocations=alloc,resident_peak_bytes=8*nr,work_spent=work,payload_spent=payload,response_bound_bytes=response))
 if fmt:c['receipt'].update(output_bytes=disk,disk_reserved_bytes=disk,temporary_cleanup_pending=False);c['output']=env[result]
 return c
def clone(c,label,**kw):
 z=json.loads(json.dumps(c));z['label']=label;z.update(kw);return z
def reject(c,label,code,stage='compile',**fields):return clone(c,label,error=dict(code=code,stage=stage,kernels_started=0,**fields))
F='nvarray1';D='nvdense1';cases=[]
scalar=arr([],[-0.]);cases.append(build('rank0_stream','Y=nd_materialize(A);\n',[('A','a',F,scalar)],[('Y','materialize','A')],fmt=F))
one=arr([3],[0.,-0.,5e-324]);base=build('rank1_reverse','X=nd_slice(A,1,3,3,-1);Y=nd_materialize(X);\n',[('A','a',F,one)],[('X','slice','A',0,2,3,-1),('Y','materialize','X')]);cases.append(base)
rank8=arr([1,2,1,1,1,1,1,1],[1.5,-2.]);cases.append(build('rank8_permute','X=nd_permute(A,8,7,6,5,4,3,2,1);Y=nd_materialize(X);\n',[('A','a',F,rank8)],[('X','permute','A',list(range(7,-1,-1))),('Y','materialize','X')]))
empty=arr([0,3,2],[]);cases.append(build('empty_rank3_stream','X=nd_permute(A,3,1,2);Y=nd_materialize(X);\n',[('A','a',F,empty)],[('X','permute','A',[2,0,1]),('Y','materialize','X')],fmt=F))
a=arr([2,3,1],[1.,2.,3.,4.,5.,6.])
composed=build('reverse_permute_broadcast_gemm','R=nd_slice(A,2,3,3,-1);P=nd_permute(R,2,1,3);B=nd_broadcast(P,3,2,2);M=nd_materialize(B);H=nd_reshape(M,3,4);Y=gemm_f64(H,C);\n',[('A','a',F,a),('C','c',D,arr([4,1],[1.,-2.,3.,-1.]))],[('R','slice','A',1,2,3,-1),('P','permute','R',[1,0,2]),('B','broadcast','P',[3,2,2]),('M','materialize','B'),('H','reshape','M',[3,4]),('Y','gemm','H','C')],fmt=D);cases.append(composed)
mixed=build('mixed_rank2','Y=gemm_f64(A,B);\n',[('A','a',D,arr([2,3],[1,2,3,4,5,6])),('B','b',F,arr([3,2],[2,-1,1,0,3,2]))],[('Y','gemm','A','B')],fmt=D);cases.append(mixed)
cases.append(build('canonical_reshape_no_copy','Y=nd_reshape(A,3,2);\n',[('A','a',D,arr([2,3],[1,2,3,4,5,6]))],[('Y','reshape','A',[3,2])]))
cases.append(build('rank0_reshape_and_scale','X=nd_reshape(A,1,1,1);Y=scale_f64(X,2);\n',[('A','a',F,arr([],[-0.]))],[('X','reshape','A',[1,1,1]),('Y','scale','X',2)],fmt=F))
cases.append(build('same_file_alias','Y=nd_materialize(Q);\n',[('Q','same',F,one),('A','same',F,one)],[('Y','materialize','Q')],result=None))
cases.append(build('giant_metadata_only','X=nd_broadcast(A,18446744073709551615);\n',[('A','a',F,arr([1],[3.5]))],[('X','broadcast_unselected','A',[(1<<64)-1])],result='A'))
cases.append(build('zero_slice_materialize','X=nd_slice(A,1,4,0,1);Y=nd_materialize(X);\n',[('A','a',F,one)],[('X','slice','A',0,3,0,1),('Y','materialize','X')],fmt=F))
# JSON now presents the actual view, so poison is rejected by actual ingress.
noncanon=reject(base,'noncanonical_poisoned','R_NATIVE_NONFINITE','input',element_index=1,raw_bits='7ff8000000000042',input_offset=32);noncanon['source']='Y=nd_slice(A,1,3,3,-1);\n';noncanon['inputs'][0]['array']['bits'][1]='7ff8000000000042';cases.append(noncanon)
# Explicit strided file export still rejects before poisoned ingress.
blocked=reject(base,'strided_export_preflight_poisoned','R_ND_MATERIALIZE_REQUIRED');blocked['source']=noncanon['source'];blocked['fmt']=F;blocked['caps']=[48,1000,1024,1024];blocked['inputs'][0]['array']['bits'][1]='7ff8000000000042';cases.append(blocked)
for label,source,code in [
 ('duplicate_perm','Y=nd_permute(A,1,1);\n','R_ND_PERMUTE'),
 ('zero_axis','Y=nd_slice(A,0,1,1,1);\n','R_ND_INDEX'),
 ('step_zero','Y=nd_slice(A,1,1,1,0);\n','R_ND_INDEX'),
 ('wrong_broadcast','Y=nd_broadcast(A,3,3);\n','R_ND_BROADCAST'),
 ('reshape_count','Y=nd_reshape(A,5);\n','R_ND_RESHAPE_SHAPE'),
 ('metadata_not_decimal','Y=nd_reshape(A,2e0,3);\n','R_ND_RESHAPE_SHAPE'),
 ('reshape_noncanonical','X=nd_permute(A,2,1);Y=nd_reshape(X,6);\n','R_ND_RESHAPE_SHAPE'),
 ('scale_requires_materialize','X=nd_permute(A,2,1);Y=scale_f64(X,2);\n','R_ND_MATERIALIZE_REQUIRED'),
 ('slice_stride_overflow','Y=nd_slice(A,2,1,1,-9223372036854775808);\n','R_ND_LAYOUT_OVERFLOW')
 ]:
 c=reject(base,label,code);c['source']=source;c['inputs']=[dict(name='A',path='a',fmt=F,array=arr([2,3],[1,2,3,4,5,6]))];cases.append(c)
for idx,resource in enumerate(('RESIDENT','WORK','PAYLOAD','DISK')):
 c=reject(composed,'one_short_'+resource.lower(),'R_NATIVE_'+resource+'_LIMIT','admission');c['caps'][idx]-=1;cases.append(c)
# Header fixtures use exact bytes override and known absolute offset.
for label,raw,offset in [
 ('rank9',b'NVARRAY1'+bytes([9])+bytes(7),8),
 ('reserved_nonzero',b'NVARRAY1'+bytes([1,0,7])+bytes(5)+struct.pack('<Q',1)+struct.pack('<d',1.),10),
 ('truncated_header',b'NVARRAY1'+bytes([2])+bytes(7)+struct.pack('<Q',2),24),
 ('shape_overflow',b'NVARRAY1'+bytes([2])+bytes(7)+struct.pack('<QQ',(1<<64)-1,2),16),
 ('wrong_magic',b'BADMAGIC'+bytes(8),0),
 ('truncated_body',carrier(one,F)[:-1],len(carrier(one,F))-1),
 ]:
 c=reject(base,label,'R_NATIVE_FILE_FORMAT','input',input_offset=offset);c['inputs'][0]['raw_override']=raw.hex();cases.append(c)
c=reject(base,'nonfinite_body','R_NATIVE_NONFINITE','input',element_index=1,raw_bits='7ff8000000000042',input_offset=32);c['inputs'][0]['array']['bits'][1]='7ff8000000000042';cases.append(c)
c=reject(cases[0],'rank0_wrong_default_format','R_NATIVE_OUTPUT_FORMAT','admission');c['omit_format']=True;cases.append(c)
c=reject(base,'format_selector_without_output','R_CLI_USAGE','cli');c['selector_only']=True;cases.append(c)
# Large synthetic rank4 recipe, exact output from direct coordinate formula (no affine oracle reuse).
def large_arrays(n):
 a=arr([n,2,1,1],[float((i%31)-15)/2 for i in range(2*n)])
 out=[]
 for z in range(2):
  for i in range(n):
   for c in range(2):
    v=val(a['bits'][c*n+n-1-i]);out.append(v*2.)
 return a,arr([2,n,2,1],out)
def large_case(n):
 a,y=large_arrays(n);N=4*n;bytes_=16+8*4+8*N
 c=dict(label='rank4_large_stream',source='R=nd_slice(A,1,100003,100003,-1);P=nd_permute(R,2,1,3,4);B=nd_broadcast(P,2,100003,2,1);M=nd_materialize(B);Y=scale_f64(M,2);\n',recipe='large',n=n,result='Y',fmt=F,caps=[8*(2*n+2*N),3*2*n+6*N+4*N+3*N+6,16*n+bytes_,bytes_],expected={'Y':filedesc(y,F)},receipt=dict(kernels_started=5,view_calls=3,materialize_calls=1,scale_calls=1,gemm_calls=0,input_owners=1,accepted_allocations=3,resident_peak_bytes=8*(2*n+2*N),work_spent=3*2*n+6*N+4*N+3*N+6,payload_spent=16*n+bytes_,response_bound_bytes=2048,output_bytes=bytes_,disk_reserved_bytes=bytes_,temporary_cleanup_pending=False))
 return c
cases.append(large_case(100003))
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n').encode())
 print(len(cases),sum('error'not in c for c in cases))
