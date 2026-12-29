#!/usr/bin/env python3
"""Independent native dense carrier and exact rational scaling reference."""
from hashlib import sha256
from fractions import Fraction
import math,struct,json,sys
def bits(x):return struct.pack('>d',x).hex()
def from_bits(x):return struct.unpack('>d',bytes.fromhex(x))[0]
def rn(x,alpha):
    if not x or not alpha:
        return -0. if math.copysign(1,x)!=math.copysign(1,alpha) else 0.
    q=Fraction(x)*Fraction(alpha)
    try:return float(q)
    except OverflowError:return math.copysign(math.inf,1 if q>0 else -1)
def source_values(case):
    if 'words' in case:return [from_bits(x) for x in case['words']]
    n=case['rows']*case['cols'];return [1.25 if i<n//3 or i>=2*(n//3) else -2.5 for i in range(n)]
def carrier(case):
    vals=source_values(case)
    raw=struct.pack('<8sQQ',b'NVDENSE1',case['rows'],case['cols'])+b''.join(struct.pack('<d',x)for x in vals)
    mod=case.get('mutation')
    if mod=='magic':raw=b'WRONGMAG'+raw[8:]
    if mod=='short':raw=raw[:11]
    if mod=='zero_row':raw=raw[:8]+struct.pack('<Q',0)+raw[16:]
    if mod=='zero_col':raw=raw[:16]+struct.pack('<Q',0)+raw[24:]
    if mod=='shape_overflow':raw=raw[:8]+struct.pack('<QQ',2**64-1,2)+raw[24:]
    if mod=='truncated':raw=raw[:-3]
    if mod=='trailing':raw+=b'X'
    return raw
def result(case,values):
    env={'A':values};k=0
    for name,origin,alphas in case['operations']:
        v=env[origin]
        for a in alphas:
            v=[rn(x,float(a))for x in v];k+=1
            assert all(math.isfinite(x)for x in v)
        env[name]=v
    names=sorted(env)if case['selected']is None else [case['selected']]
    n=len(values);bound=512+sum(384+len(name)+19*n for name in names)
    expected={}
    for name in names:
        v=env[name]
        expected[name]=dict(shape=[case['rows'],case['cols']],length=n,sha256=sha256(b''.join(struct.pack('<d',x)for x in v)).hexdigest(),samples={str(i):bits(v[i])for i in sorted({0,n-1,n//3,max(0,n//3-1),min(n-1,2*(n//3))})})
        if n<=16:expected[name]['bits']=[bits(x)for x in v]
    return dict(variables=expected,kernels_started=k,scale_calls=k,accepted_allocations=1+k,work_spent=(3+4*k+len(names))*n,payload_spent=8*n,response_bound_bytes=bound,resident_upper=8*n*(1+k))
def case(label,s,ops,selected,shape=(2,3),vals=(1.,-0.,3.,4.,5.,6.),caps=None):
    c=dict(label=label,source=s,operations=ops,selected=selected,rows=shape[0],cols=shape[1])
    if vals is not None:c['words']=[bits(x)for x in vals]
    n=c['rows']*c['cols'];v=source_values(c);e=result(c,v)
    c['expected']=e
    # No repeated source plan simulation from actual output: independent formulas.
    c['caps']=caps or [e['resident_upper'],e['work_spent'],e['payload_spent']]
    return c
def identity_gemm_case():
    # Independent 1×1 alias product; exact rational multiplication, one unique
    # input owner and one result. Current documented tariff: input 3 words of
    # work, mk+kn+2mn+2mkn kernel (6), one selected output word (1).
    x=float(Fraction(1,1)*Fraction(1,1))
    v=dict(shape=[1,1],length=1,sha256=sha256(struct.pack('<d',x)).hexdigest(),samples={'0':bits(x)},bits=[bits(x)])
    return dict(label='native_identity_gemm',source='Y=gemm_f64(A,A);\n',operations=[],selected='Y',rows=1,cols=1,words=[bits(1.)],caps=[16,3+1+1+2+2+1,8],expected=dict(variables={'Y':v},kernels_started=1,scale_calls=0,gemm_calls=1,accepted_allocations=2,work_spent=3+1+1+2+2+1,payload_spent=8,response_bound_bytes=512+384+len('Y')+19,resident_upper=16))
def literal_with_input_case():
    # Independent C3a scalar literal with one distinct genuine imported owner.
    # N=1: import work3, literal work3, selected JSON work1, payload8.
    x=1.0
    v=dict(shape=[1,1],length=1,sha256=sha256(struct.pack('<d',x)).hexdigest(),samples={'0':bits(x)},bits=[bits(x)])
    return dict(label='literal_with_native_input',source='Y=1;\n',operations=[],selected='Y',rows=1,cols=1,words=[bits(x)],caps=[16,7,8],expected=dict(variables={'Y':v},kernels_started=1,scale_calls=0,gemm_calls=0,accepted_allocations=2,work_spent=7,payload_spent=8,response_bound_bytes=512+384+len('Y')+19,resident_upper=16))
def scalar_binary_with_input_case():
    # Native * scalar dispatch, independent exact integer result:
    # one imported scalar (3W), two literal owners (6W), rank2 binary (9W),
    # one selected output word (1W), four actual owners.
    x=float(Fraction(2)*Fraction(3))
    v=dict(shape=[1,1],length=1,sha256=sha256(struct.pack('<d',x)).hexdigest(),samples={'0':bits(x)},bits=[bits(x)])
    return dict(label='scalar_binary_with_input',source='Y=2*3;\n',operations=[],selected='Y',rows=1,cols=1,words=[bits(1.)],caps=[32,19,8],expected=dict(variables={'Y':v},kernels_started=3,scale_calls=0,gemm_calls=0,accepted_allocations=4,work_spent=19,payload_spent=8,response_bound_bytes=512+384+len('Y')+19,resident_upper=32))
def indexed_scalar_with_input_case():
    # One imported scalar, exact rank2 full-view selection, no new owner.
    x=1.0
    v=dict(shape=[1,1],length=1,sha256=sha256(struct.pack('<d',x)).hexdigest(),samples={'0':bits(x)},bits=[bits(x)])
    return dict(label='indexed_scalar_with_input',source='Y=A(:,1);\n',operations=[],selected='Y',rows=1,cols=1,words=[bits(x)],caps=[8,4,8],expected=dict(variables={'Y':v},plan='native-array-v1',view_calls=1,kernels_started=1,scale_calls=0,gemm_calls=0,accepted_allocations=1,work_spent=4,payload_spent=8,response_bound_bytes=512+384+len('Y')+19,resident_upper=8))
def bad(label,s,code,stage,shape=(1,1),vals=(1.,),selected='Y',mutation=None,caps=(1048576,10000000,1048576),span=None,index=None,raw=None,offset=None,k=0,flags=None):
    c=dict(label=label,source=s,selected=selected,rows=shape[0],cols=shape[1],caps=list(caps),code=code,stage=stage,kernels_started=k,input_offset=offset)
    if vals is not None:c['words']=[bits(x) for x in vals]
    if mutation:c['mutation']=mutation
    if span is not None:c['span']=span
    if index is not None:c['element_index']=index;c['raw_bits']=raw
    if flags is not None:c['flags']=flags
    return c
def main():
    c=[
      case('selected_ingress','Alias=A;\n',[('Alias','A',[])],'A'),
      case('alias_all','Alias=A;\n',[('Alias','A',[])],None),
      case('single_scale','Y=scale_f64(A,-2);\n',[('Y','A',[-2])],'Y'),
      case('named_alias_scale_all','Alias=A;Y=scale_f64(Alias,-2);\n',[('Alias','A',[]),('Y','Alias',[-2])],None),
      case('nested_scale','Y=scale_f64(scale_f64(A,-2),0.5);\n',[('Y','A',[-2,0.5])],'Y'),
      case('rebind_final','B=scale_f64(A,2);Old=B;B=scale_f64(B,-0);\n',[('B','A',[2]),('Old','B',[]),('B','B',[-0.0])],None),
      case('signed_underflow','Y=scale_f64(A,0.5);\n',[('Y','A',[.5])],'Y',shape=(2,2),vals=(5e-324,-5e-324,0.,-0.)),
      case('finite_round_max','Y=scale_f64(A,1);\n',[('Y','A',[1])],'Y',shape=(1,1),vals=(float.fromhex('0x1.fffffffffffffp1023'),)),
      case('large_nonconstant','Alias=A;Y=scale_f64(Alias,2);\n',[('Alias','A',[]),('Y','Alias',[2])],'Y',shape=(100002,1),vals=None),
      case('large_row_nonconstant','Y=scale_f64(A,-2);\n',[('Y','A',[-2])],'Y',shape=(1,100001),vals=None),
    ]
    s='Y=scale_f64(A,-2);\n'
    n=6;R=16*n;W=8*n;P=8*n
    for label,cap,code in [('resident_one_short',[R-1,W,P],'R_NATIVE_RESIDENT_LIMIT'),('work_one_short',[R,W-1,P],'R_NATIVE_WORK_LIMIT'),('payload_one_short',[R,W,P-1],'R_NATIVE_PAYLOAD_LIMIT'),('compound_cap_order',[R-1,W-1,P-1],'R_NATIVE_RESIDENT_LIMIT')]:
        c.append(bad(label,s,code,'admission',shape=(2,3),vals=(1.,-0.,3.,4.,5.,6.),caps=cap,span=[0,0]))
    c += [
      bad('response_all_overflow','Alias=A;Y=scale_f64(A,2);\n','R5_RESPONSE_RESOURCE','compile',shape=(100002,1),vals=None,selected=None,caps=(3200064,2000000,1000000)),
      bad('response_selected_overflow','Alias=A;\n','R5_RESPONSE_RESOURCE','compile',shape=(120000,1),vals=None,selected='Alias',caps=(960000,1000000,960000)),
      bad('missing_name','Alias=A;\n','R5_RESULT_NAME','compile',selected='Y',span=[0,0]),
      bad('unknown_name','Y=B;\n','R_UNKNOWN_NAME','compile',span=[2,3]),
      bad('forbid_rebind_a','A=scale_f64(A,2);\n','R_PLAN_PROFILE','compile',selected='A',span=[2,16]),
      literal_with_input_case(),
      identity_gemm_case(),
      indexed_scalar_with_input_case(),
      bad('nonliteral_alpha','B=A;Y=scale_f64(A,B);\n','R_PLAN_PROFILE','compile',span=[6,20]),
      scalar_binary_with_input_case(),
      bad('product_overflow','Y=scale_f64(A,2);\n','R_NATIVE_SCALE_NONFINITE','execute',shape=(1,3),vals=(1.,float.fromhex('0x1.fffffffffffffp1023'),2.),span=[2,16],index=1,raw='7ff0000000000000',k=1),
      bad('negative_product_overflow','Y=scale_f64(A,-2);\n','R_NATIVE_SCALE_NONFINITE','execute',shape=(1,1),vals=(float.fromhex('0x1.fffffffffffffp1023'),),span=[2,17],index=0,raw='fff0000000000000',k=1),
      bad('input_nan','Y=scale_f64(A,2);\n','R_NATIVE_NONFINITE','input',shape=(1,3),vals=(1.,from_bits('7ff8000000000001'),2.),index=1,raw='7ff8000000000001',offset=32,span=[0,0]),
      bad('input_negative_inf','Y=scale_f64(A,2);\n','R_NATIVE_NONFINITE','input',shape=(1,2),vals=(float('-inf'),3.),index=0,raw='fff0000000000000',offset=24,span=[0,0]),
      bad('wrong_magic','Y=scale_f64(A,2);\n','R_NATIVE_FILE_FORMAT','input',mutation='magic',offset=0,span=[0,0]),
      bad('short_header','Y=scale_f64(A,2);\n','R_NATIVE_FILE_FORMAT','input',mutation='short',offset=11,span=[0,0]),
      bad('zero_row','Y=scale_f64(A,2);\n','R_NATIVE_FILE_FORMAT','input',mutation='zero_row',offset=8,span=[0,0]),
      bad('zero_col','Y=scale_f64(A,2);\n','R_NATIVE_FILE_FORMAT','input',mutation='zero_col',offset=16,span=[0,0]),
      bad('shape_product_overflow','Y=scale_f64(A,2);\n','R_NATIVE_FILE_FORMAT','input',mutation='shape_overflow',offset=8,span=[0,0]),
      bad('truncated_body','Y=scale_f64(A,2);\n','R_NATIVE_FILE_FORMAT','input',mutation='truncated',offset=29,span=[0,0]),
      bad('trailing_body','Y=scale_f64(A,2);\n','R_NATIVE_FILE_FORMAT','input',mutation='trailing',offset=32,span=[0,0]),
      bad('missing_work_flag','Y=scale_f64(A,2);\n','R_CLI_USAGE','cli',flags=['omit_work'],span=[0,0]),
      bad('malformed_work','Y=scale_f64(A,2);\n','R_CLI_USAGE','cli',flags=['bad_work'],span=[0,0]),
      bad('sparse_conflict','Y=scale_f64(A,2);\n','R_CLI_USAGE','cli',flags=['also_sparse'],span=[0,0]),
    ]
    for z in c:
        z['source_sha256']=sha256(z['source'].encode()).hexdigest()
        raw=carrier(z);z['carrier_sha256']=sha256(raw).hexdigest();z['carrier_length']=len(raw)
    sys.stdout.buffer.write((json.dumps(dict(scope='native-dense calc v1 synthetic oracle, exact finite binary64 scaling and scalar GEMM',cases=c),sort_keys=True,separators=(',',':'))+'\n').encode())
if __name__=='__main__':main()
