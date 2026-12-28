#!/usr/bin/env python3
"""Independent native streaming file reference. No product outputs."""
from fractions import Fraction
from hashlib import sha256
from itertools import islice
import struct,json,math,sys
def word(v):return struct.pack('>d',v).hex()
def val(w):return struct.unpack('>d',bytes.fromhex(w))[0]
def rn(x,a):
 if not x or not a:return -0. if math.copysign(1,x)!=math.copysign(1,a)else 0.
 try:return float(Fraction(x)*Fraction(a))
 except OverflowError:return math.copysign(math.inf,x*a)
def samples(z):
 n=z['rows']*z['cols']
 if 'words'in z:yield from map(val,z['words']);return
 for i in range(n):yield -2.5 if n//3<=i<2*(n//3)else 1.25
def chunks(z,alphas=()):
 h=struct.pack('<8sQQ',b'NVDENSE1',z['rows'],z['cols']);yield h
 it=iter(samples(z))
 while xs:=list(islice(it,8192)):
  for a in alphas:xs=[rn(x,a)for x in xs]
  yield b''.join(struct.pack('<d',x)for x in xs)
def file_sha(z,alphas=()):
 h=sha256()
 for t in chunks(z,alphas):h.update(t)
 return h.hexdigest()
def good(label,source,selected,shape,vals,alphas,k=None):
 z=dict(label=label,source=source,selected=selected,rows=shape[0],cols=shape[1],alphas=alphas,k=len(alphas)if k is None else k)
 if vals is not None:z['words']=[word(v)for v in vals]
 n=z['rows']*z['cols'];k=z['k'];B=8*n+24
 z['caps']=[8*n*(1+k),3*n+4*n*k+3*n+3,16*n+24,B]
 z['expected_file_sha']=file_sha(z,alphas);z['input_sha']=file_sha(z)
 return z
def bad(base,label,code,stage,**kw):
 z={**base,'label':label,'error':code,'stage':stage,'kernels_expected':0,**kw};z.pop('expected_file_sha',None);return z
def main():
 tiny=good('stream_tiny','Y=scale_f64(A,-2);\n','Y',(2,3),(1.,-0.,3.,4.,5.,6.),[-2])
 alias=good('alias_selected','Alias=A;\n','Alias',(1,2),(-0.,5e-324),[])
 nested=good('nested_selected','Y=scale_f64(scale_f64(A,-2),0.5);\n','Y',(2,2),(5e-324,-5e-324,0.,-0.),[-2,.5])
 large=good('stream_1m','Alias=A;Y=scale_f64(Alias,2);\n','Y',(1000000,1),None,[2])
 cases=[tiny,alias,nested,large]
 for i,name in enumerate(('resident','work','payload','disk')):
  caps=tiny['caps'][:];caps[i]-=1
  cases.append(bad(tiny,name+'_one_short','R_NATIVE_'+name.upper()+'_LIMIT','admission',caps=caps))
 cases.append(bad(tiny,'compound_order','R_NATIVE_RESIDENT_LIMIT','admission',caps=[v-1 for v in tiny['caps']]))
 cases.extend([
  bad(tiny,'existing_regular','R_NATIVE_OUTPUT_EXISTS','output',path_mode='existing'),
  bad(tiny,'existing_directory','R_NATIVE_OUTPUT_EXISTS','output',path_mode='directory'),
  bad(tiny,'same_input','R_NATIVE_OUTPUT_EXISTS','output',path_mode='input'),
  bad(tiny,'missing_parent','R_NATIVE_OUTPUT_IO','output',path_mode='missing_parent'),
  bad(tiny,'file_parent','R_NATIVE_OUTPUT_IO','output',path_mode='file_parent'),
  bad(tiny,'missing_disk_flag','R_CLI_USAGE','cli',flags='missing_disk'),
  bad(tiny,'missing_output_flag','R_CLI_USAGE','cli',flags='missing_output'),
  bad(tiny,'missing_result_flag','R_CLI_USAGE','cli',flags='missing_result'),
  bad(tiny,'duplicate_output','R_CLI_USAGE','cli',flags='duplicate_output'),
  bad(tiny,'sparse_conflict','R_CLI_USAGE','cli',flags='sparse'),
  bad(tiny,'missing_result_name','R5_RESULT_NAME','compile',selected='Missing'),
 ])
 # Finite source but arithmetic overflow ensures output absent even after execution.
 over=good('overflow_seed','Y=scale_f64(A,1);\n','Y',(1,2),(1.,float.fromhex('0x1.fffffffffffffp1023')),[1])
 over=bad(over,'overflow_no_publication','R_NATIVE_SCALE_NONFINITE','execute',source='Y=scale_f64(A,2);\n',kernels_expected=1,element_index=1,raw_bits='7ff0000000000000')
 cases.append(over)
 # Actual stream output -> second native input, same exact bytes/mathematical.
 rt=good('roundtrip_1m','Z=scale_f64(A,0.5);\n','Z',(1000000,1),None,[.5])
 rt['input_from']='stream_1m';rt['input_sha']=large['expected_file_sha'];rt['expected_file_sha']=file_sha(large,[2,.5]);cases.append(rt)
 sys.stdout.buffer.write((json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n').encode())
if __name__=='__main__':main()
