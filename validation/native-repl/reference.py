#!/usr/bin/env python3
"""Independent program-by-program state oracle for synthetic typed REPL transactions."""
from pathlib import Path
from hashlib import sha256
from fractions import Fraction
import json,struct
P=Path(__file__).resolve().parent
def bits(x):return '%016x'%struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def matrix(shape,values):return dict(kind='dense',dtype='f64',shape=shape,encoding='ieee754-binary64-hex-word',bits=list(map(bits,values)))
def scalar(v):return matrix([1,1],[v])
def successful(line,vars,control=False):
 raw=line.encode('ascii')if isinstance(line,str)else line
 return dict(line=raw.hex(),expected=vars,source_sha256=sha256(raw).hexdigest(),control=control,response_bound=512+sum(160+len(k)+19*len(v['bits'])for k,v in vars.items()))
def fail(line,code,stage,span=None,kernels=0):
 raw=line.encode('utf-8')if isinstance(line,str)else line
 e=dict(line=raw.hex(),error=dict(code=code,stage=stage,kernels_started=kernels))
 if span is not None:e['error'].update(start=span[0],end=span[1])
 return e
def framing(records,flag=None,tail=b'',label='session',eof=False):
 data=b''.join(bytes.fromhex(r['line'])+(b'\r\n'if i%2==0 else b'\n')for i,r in enumerate(records))
 if eof and records:data=data.rstrip(b'\r\n')
 return dict(label=label,args=flag or [],input=(b'\n \t\r\n'+data+tail).hex(),records=records,exit=0)
# Exact independent rational GEMM on two equal small matrices.
A=matrix([2,2],[1.,3.,2.,4.]);Am=[[1,2],[3,4]]
Y=matrix([2,2],[sum(Fraction(Am[i][k])*Fraction(Am[k][j])for k in range(2))for j in range(2)for i in range(2)])
C=matrix([2,2],[1.,3.,9.,4.]);Z=matrix([4,1],[1.,3.,9.,4.])
cases=[]
cases.append(framing([
 successful('A=[1 2;3 4];B=A;',{'B':A}),
 successful(' :get A ',{'A':A},True),
 successful('Y=gemm_f64(A,B);',{'Y':Y}),
 successful('A=cow_set_f64(A,1,2,9);',{'A':C}),
 successful(':get B',{'B':A},True),
 successful('Z=A(:);',{'Z':Z}),
 successful(':vars',{'A':C,'B':A,'Y':Y,'Z':Z},True),
 fail('A=8;Q=missing;','R_UNKNOWN_NAME','compile',[6,13]),
 successful(':get A',{'A':C},True),
 fail(':get Q','R5_RESULT_NAME','serialize',[0,0]),
 fail('Q=sum(A);','R_UNSUPPORTED_CALL','compile'),
 successful(':clear',{},True),
 successful(':vars',{},True),
 fail(':get B','R5_RESULT_NAME','serialize',[0,0]),
 successful('A=-0;',{'A':scalar(-0.)}),
 ],tail=b':quit\nA=999;\n',label='persistent_cow_gemm_rollback_clear'))
cases.append(framing([
 successful('A=1;',{'A':scalar(1.)}),
 fail('A=2;Q=gemm_f64(1e308,1e308);','R4_GEMM_NONFINITE_OUTPUT','execute',[6,27],4),
 successful(':get A',{'A':scalar(1.)},True),
 fail(':get Q','R5_RESULT_NAME','serialize',[0,0]),
 fail('Y=2*3;','R_LEX_UNSUPPORTED','compile',[3,4]),
 successful('Y=A;',{'Y':scalar(1.)}),
 ],label='execute_rollback',eof=True))
cases.append(framing([
 successful('A=1;',{'A':scalar(1.)}),
 successful('B=A;',{'B':scalar(1.)}),
 successful('C=A(:);',{'C':scalar(1.)}),
 fail('A=cow_set_f64(A,1,1,2);','R3_RESIDENT_LIMIT','compile',[0,0]),
 successful(':get A',{'A':scalar(1.)},True),
 successful(':get B',{'B':scalar(1.)},True),
 successful(':get C',{'C':scalar(1.)},True),
 ],flag=['--resident-bytes','8'],label='true_alias_cap8'))
cases.append(framing([
 successful('A=1;',{'A':scalar(1.)}),
 fail('A=[1 2;3 4];','R5_RESPONSE_RESOURCE','serialize',[0,0],1),
 successful(':get A',{'A':scalar(1.)},True),
 successful(':vars',{'A':scalar(1.)},True),
 successful(':clear',{},True),
 ],flag=['--response-bytes','700'],label='response_transaction'))
cases.append(framing([
 fail(':get','R_REPL_COMMAND','repl',[0,0]),
 fail(':get A B','R_REPL_COMMAND','repl',[0,0]),
 fail(':unknown','R_REPL_COMMAND','repl',[0,0]),
 fail(':quit extra','R_REPL_COMMAND','repl',[0,0]),
 fail(b'\xffA=1;','R_SOURCE','compile',[0,0]),
 fail('A=1;% 中文','R_SOURCE','compile',[0,0]),
 fail(b'A=1;'+b' '*(128*1024),'R_SOURCE','compile',[0,0]),
 successful('A=5e-324;',{'A':scalar(float.fromhex('0x0.0000000000001p-1022'))}),
 successful(':get A',{'A':scalar(float.fromhex('0x0.0000000000001p-1022'))},True),
 ],label='framing_and_recovery',eof=True))
for label,args in [
 ('invalid_resident_leading_zero',['--resident-bytes','08']),
 ('resident_above_cap',['--resident-bytes','8388609']),
 ('response_below_min',['--response-bytes','511']),
 ('response_above_max',['--response-bytes','2097153']),
 ('duplicate_flag',['--resident-bytes','8','--resident-bytes','8']),
 ('extra_positional',['source.rscript']),
 ('unknown_flag',['--bad','1']),
 ]:
 cases.append(dict(label=label,args=args,input=b'A=1;\n'.hex(),records=[fail('','R_CLI_USAGE','cli',[0,0])],exit=2))
if __name__=='__main__':
 (P/'reference.json').write_bytes((json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n').encode())
 print(len(cases),sum(len(c['records'])for c in cases))
