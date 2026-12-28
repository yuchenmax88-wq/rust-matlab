#!/usr/bin/env python3
"""Synthetic native multi-input GEMM CLI oracle, exact rational per-operation RNE."""
from fractions import Fraction as Q
from pathlib import Path
import hashlib,json,math,struct
P=Path(__file__).resolve().parent
def word(x):return struct.pack('<d',float(x)).hex() # little-endian carrier
def bits(x):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def dbl(w):return struct.unpack('<d',bytes.fromhex(w))[0]
def rn(x):
 try:return float(x)
 except OverflowError:return -math.inf if x<0 else math.inf
def mul(a,b):
 if not math.isfinite(a) or not math.isfinite(b) or a==0 or b==0:return a*b
 return rn(Q(a)*Q(b))
def add(a,b):
 if not math.isfinite(a)or not math.isfinite(b)or(a==0 and b==0):return a+b
 return rn(Q(a)+Q(b))
def gm(a,b):
 m,k=a[0];k2,n=b[0];assert k==k2
 aa,bb=a[1],b[1];y=[]
 for j in range(n):
  for i in range(m):
   v=0.
   for t in range(k):v=add(v,mul(aa[t*m+i],bb[j*k+t]))
   y.append(0. if v==0 else v)
 return ([m,n],y)
def sc(a,alpha):return(a[0],[mul(v,alpha)for v in a[1]])
def carrier(a):return b'NVDENSE1'+struct.pack('<QQ',*a[0])+b''.join(struct.pack('<d',v)for v in a[1])
def sha(a):return hashlib.sha256(carrier(a)).hexdigest()
def dense(a):return {'kind':'dense','dtype':'f64','shape':a[0],'bits':list(map(bits,a[1]))}
def filedesc(a):return {'kind':'dense','dtype':'f64','shape':a[0],'encoding':'nvdense1-le-f64','bytes':24+8*len(a[1]),'sha256':sha(a)}
def store(a):return {'shape':a[0],'words':list(map(word,a[1]))}
A=([3,2],[1.,2.,3.,-4.,5.,-6.]);B=([2,4],[2.,3.,-4.,1.,0.,2.,5.,-3.]);S=([2,2],[1.,2.,3.,4.]);I=([2,2],[2.,0.,0.,2.])
def build(label,source,inputs,ops,result='Y',stream=False,error=None):
 env={name:matrix for name,path,matrix in inputs};unique={path:matrix for _,path,matrix in inputs};resident=8*sum(len(a[1])for a in unique.values());work=3*sum(len(a[1])for a in unique.values());payload=resident;k=g=s=0
 for op in ops:
  name,optype,*args=op
  if optype=='alias':env[name]=env[args[0]]
  elif optype=='scale':
   x=env[args[0]];y=sc(x,args[1]);k+=1;s+=1;work+=4*len(y[1]);resident+=8*len(y[1]);env[name]=y
  else:
   a,b=map(env.get,args);y=gm(a,b);m,inner=a[0];n=b[0][1];k+=1;g+=1;work+=len(a[1])+len(b[1])+2*m*n+2*m*n*inner;resident+=8*m*n;env[name]=y
  # Nonfinite output errors intentionally fixture-defined, not success oracle.
 selected={result:env[result]}if result is not None else env
 v=sum(len(a[1])for a in selected.values());disk=0
 if stream:
  y=env[result];disk=24+8*len(y[1]);payload+=disk;work+=3*v+3;response=2048
 else:work+=v;response=512+sum(384+len(name)+19*len(a[1])for name,a in selected.items())
 c=dict(label=label,source=source,inputs=[dict(name=n,path=p,**store(a))for n,p,a in inputs],result=result,stream=stream,caps=[resident,work,payload,disk])
 if error:c['error']=error
 else:
  c['expected']={name:(filedesc(a)if stream else dense(a))for name,a in selected.items()}
  c['receipt']=dict(kernels_started=k,scale_calls=s,gemm_calls=g,view_calls=0,materialize_calls=0,input_owners=len(unique),accepted_allocations=len(unique)+k,resident_peak_bytes=resident,work_spent=work,payload_spent=payload,response_bound_bytes=response)
  if stream:c['receipt'].update(output_bytes=disk,disk_reserved_bytes=disk,temporary_cleanup_pending=False);c['file']=store(y)
 return c
def clone(c,label,**kwargs):
 v=json.loads(json.dumps(c));v['label']=label;v.update(kwargs);return v
C=[]
r=build('rectangular_json','Y=gemm_f64(A,B);\n',[('B','b',B),('A','a',A)],[('Y','gemm','A','B')])
C.append(r)
C.append(build('alias_same_path','Y=gemm_f64(Q,A);\n',[('Q','same',S),('A','same',S)],[('Y','gemm','Q','A')],None))
C.append(build('distinct_equal_path','Y=gemm_f64(A,B);\n',[('A','a',S),('B','b',S)],[('Y','gemm','A','B')]))
C.append(build('scale_then_gemm','U=scale_f64(A,-2);\nY=gemm_f64(U,B);\n',[('A','a',S),('B','b',I)],[('U','scale','A',-2),('Y','gemm','U','B')]))
C.append(build('two_gemm_no_overpay','P=gemm_f64(A,B);\nY=gemm_f64(P,A);\n',[('A','a',S),('B','b',I)],[('P','gemm','A','B'),('Y','gemm','P','A')]))
E=2**-52
C.append(build('nonfused','Y=gemm_f64(A,B);\n',[('A','a',([1,2],[-1.,1+E])),('B','b',([2,1],[1.,1-E]))],[('Y','gemm','A','B')]))
C.append(build('select_ingress','Y=gemm_f64(A,B);\n',[('A','a',S),('B','b',I)],[('Y','gemm','A','B')],'B'))
f=build('rectangular_stream','Y=gemm_f64(A,B);\n',[('A','a',A),('B','b',B)],[('Y','gemm','A','B')],stream=True);C.append(f)
for i,dim in enumerate(('RESIDENT','WORK','PAYLOAD','DISK')):
 c=clone(f,'one_short_'+dim.lower(),error={'code':'R_NATIVE_'+dim+'_LIMIT','stage':'admission','kernels_started':0});c['caps'][i]-=1;C.append(c)
c=clone(r,'shape_mismatch',source='Y=gemm_f64(B,A);\n',error={'code':'R4_GEMM_SHAPE','stage':'compile','kernels_started':0});C.append(c)
c=clone(r,'unknown_name',source='Y=gemm_f64(A,Z);\n',error={'code':'R_UNKNOWN_NAME','stage':'compile','kernels_started':0});C.append(c)
c=clone(r,'duplicate_name',error={'code':'R_CLI_USAGE','stage':'cli','kernels_started':0},duplicate=True);C.append(c)
c=clone(r,'unknown_result',result='Z',error={'code':'R5_RESULT_NAME','stage':'compile','kernels_started':0});C.append(c)
c=clone(r,'second_input_nonfinite',error={'code':'R_NATIVE_NONFINITE','stage':'input','kernels_started':0,'case':1,'input_offset':32,'element_index':1,'raw_bits':'7ff8000000000042'})
c['inputs'][0]['words'][1]='420000000000f87f';C.append(c)
MAX=float.fromhex('0x1.fffffffffffffp+1023')
c=build('gemm_overflow','Y=gemm_f64(A,B);\n',[('A','a',([2,1],[1.,-MAX])),('B','b',([1,1],[2.]))],[('Y','gemm','A','B')],stream=True,error={'code':'R_NATIVE_GEMM_NONFINITE_OUTPUT','stage':'execute','kernels_started':1,'element_index':1,'raw_bits':'fff0000000000000'})
C.append(c)
# Compact recipe for >100k real file output. Independent integer formula.
m=100003
large=dict(label='large_rectangular_stream',source='Y=gemm_f64(A,B);\n',result='Y',stream=True,recipe='large',m=m)
# A [m,2], B [2,2], each result cell exact integer.
large['caps']=[8*(2*m+4+2*m),3*(2*m+4)+(2*m+4)+2*(2*m)+2*m*2*2+3*(2*m)+3,8*(2*m+4)+(24+16*m),24+16*m]
def large_arrays(c):
 m=c['m'];a=([m,2],[float(i%11-5)for i in range(m)]+[float(i%7-3)for i in range(m)]);b=([2,2],[2.,-3.,-1.,2.]);x=[float(2*(i%11-5)-3*(i%7-3))for i in range(m)]+[float(-(i%11-5)+2*(i%7-3))for i in range(m)]
 return a,b,([m,2],x)
a,b,y=large_arrays(large)
large['expected']={'Y':filedesc(y)}
large['receipt']=dict(kernels_started=1,scale_calls=0,gemm_calls=1,view_calls=0,materialize_calls=0,input_owners=2,accepted_allocations=3,resident_peak_bytes=large['caps'][0],work_spent=large['caps'][1],payload_spent=large['caps'][2],response_bound_bytes=2048,output_bytes=large['caps'][3],disk_reserved_bytes=large['caps'][3],temporary_cleanup_pending=False)
C.append(large)
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(C,sort_keys=True,separators=(',',':'))+'\n').encode());print(len(C),sum('error'not in c for c in C),large['caps'],large['expected'])
