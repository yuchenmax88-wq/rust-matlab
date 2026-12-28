#!/usr/bin/env python3
import importlib.util,sys,json,struct,math
sys.stdout.reconfigure(newline="\n")  # canonical portable fixture bytes
from pathlib import Path
p=Path(__file__).parent
sp=importlib.util.spec_from_file_location('oracle',p/'numeric-source-reference.py')
o=importlib.util.module_from_spec(sp);sp.loader.exec_module(o)
source=json.load(open(p/'numeric-source-reference.json'))['cases']
cases=[c for c in source if c['profile'] in ('ordinary','cow')]
def dense(a):
    z=o.expected('',a);return dict(kind='dense',dtype='f64',shape=z['shape'],bits=z['words'])
def good(label,s,variables,selected=None):
    return dict(label=label,source=s,profile='dense',result=selected,expected_variables=variables)
def bad(label,s,code,result='Y',span=None,flags=None,stage=None):
    r=dict(label=label,source=s,profile='dense',result=result,code=code,kernels_started=0)
    if span is not None:r['span']=span
    if flags is not None:r['flags']=flags
    if stage is not None:r['stage']=stage
    return r
new=[]
for c in cases:
    if 'expected' in c:
        z=c['expected'];new.append(dict(label=c['label'],source=c['source'],profile='dense',result=c['result'],expected_variables={c['result']:dict(kind='dense',dtype='f64',shape=z['shape'],bits=z['words'])}))
    else:
        # Exact existing arithmetic code to freeze when E confirms; kernel must
        # start and no result on finite-range refusal.
        new.append(dict(label=c['label'],source=c['source'],profile='dense',result=c['result'],code_family='arithmetic_nonfinite',kernels_started_min=1))
# One real script combines COW, GEMM, aliases, flatten: no dialect route switching.
s='A=[1 2;3 4];B=A;C=cow_set_f64(B,2,1,-2);Y=gemm_f64(C,[2;3]);Z=A(:);\n'
a=[[1.,2.],[3.,4.]];c=[[1.,2.],[-2.,4.]]
v=dict(A=dense(a),B=dense(a),C=dense(c),Y=dense(o.gemm(c,[[2.],[3.]])),Z=dense([[1.],[3.],[2.],[4.]]))
new.append(good('mixed_dense_all',s,v))
new.append(good('scalar_index','A=[1 2 3;4 5 6];Y=A(2,3);\n',{'Y':dense([[6.]])},'Y'))
new.append({**good('gui_same_dense',s,v),'gui':True})
# Error codes from released lexer/compiler and root-approved CLI envelope.
new.extend([
bad('undefined_name','A=B;\n','R_UNKNOWN_NAME',result='A',span=[2,3]),
bad('legacy_multiply','Y=2*3;\n','R_LEX_UNSUPPORTED',span=[3,4]),
bad('legacy_sum','A=[1 2];Y=sum(A);\n','R_UNSUPPORTED_CALL'),
bad('legacy_fft','A=[1 2];Y=fft(A);\n','R_UNSUPPORTED_CALL'),
bad('legacy_sparse_no_implicit','Y=sparse_coo_f64([1]);\n','R_UNSUPPORTED_CALL'),
bad('legacy_complex_literal','Y=complex(1,2);\n','R_UNSUPPORTED_CALL'),
bad('legacy_string',"Y='abc';\n",'R_LEX_UNSUPPORTED',span=[2,3]),
bad('legacy_unit_annotation','Y=1 V;\n','R_STATEMENT_END'),
bad('range_unsupported','Y=1:5;\n','R_STATEMENT_END',span=[3,4]),
bad('index_outside','A=[1 2];Y=A(:,3);\n','R_INDEX'),
bad('cow_invalid_index','A=[1 2];Y=cow_set_f64(A,0,1,0);\n','R_INDEX'),
bad('ragged_literal','Y=[1 2;3];\n','R_RECTANGULAR'),
bad('non_ascii','Y=1;% 中文\n','R_SOURCE',span=[0,0]),
bad('missing_result','A=1;\n','R5_RESULT_NAME',result='Y',span=[0,0]),
bad('legacy_positional_directory','Y=1;\n','R_CLI_USAGE',flags=['@legacy-dir'],span=[0,0]),
bad('resident_noncanonical','Y=1;\n','R_CLI_USAGE',flags=['--resident-bytes','01'],span=[0,0]),
bad('resident_above_ceiling','Y=1;\n','R_CLI_USAGE',flags=['--resident-bytes','8388609'],span=[0,0]),
bad('unknown_option','Y=1;\n','R_CLI_USAGE',flags=['--legacy'],span=[0,0]),
])
# Control-language absence should refuse using lexer/compiler; not a claim that
# an alternative host API lacks branch/repeat/function capability.
for label,s in [
 ('branch_not_cli','X=1;\nif lt(X,2)\nY=1;\nelse\nY=2;\nend\n'),
 ('repeat_not_cli','N=2;\nrepeat(N,3)\nY=1;\nend\n'),
 ('function_not_cli','function Y=f(X)\nY=X;\nend\nZ=f(2);\n'),
]:
    new.append(dict(label=label,source=s,profile='dense',result='Y',code_family='unadmitted_control',kernels_started=0))
# Independent sparse math: stable original ordinal duplicate grouping, then
# ascending column/row order, one rounded product plus sum, drop exact zero.
def sparse(label,m,n,t,x):
    raw=struct.pack('<8sQQQQ',b'NVCOO1\0\0',m,n,len(t),len(x))+b''.join(struct.pack('<QQd',i,j,o.lit(a)) for i,j,a in t)+b''.join(struct.pack('<d',o.lit(a))for a in x)
    ds={}
    for i,j,a in t:
        key=j-1,i-1;ds[key]=o.add(ds.get(key,0.),o.lit(a))
        if not math.isfinite(ds[key]):return dict(label=label,carrier=raw.hex(),profile='sparse',source='S=sparse_coo_f64(T);Y=spmv(S,X);\n',result='Y',code_family='arithmetic_nonfinite',kernels_started_min=1)
    ds={k:v for k,v in ds.items()if v!=0.}
    ptr=[0];rows=[];bits=[];y=[0.]*m
    for j in range(n):
        for (k,i),a in sorted(ds.items()):
            if k==j:
                rows.append(i);bits.append(o.word(a))
                q=o.product(a,o.lit(x[j]))
                if not math.isfinite(q):return dict(label=label,carrier=raw.hex(),profile='sparse',source='S=sparse_coo_f64(T);Y=spmv(S,X);\n',result='Y',code_family='arithmetic_nonfinite',kernels_started_min=1)
                y[i]=o.add(y[i],q)
                if not math.isfinite(y[i]):return dict(label=label,carrier=raw.hex(),profile='sparse',source='S=sparse_coo_f64(T);Y=spmv(S,X);\n',result='Y',code_family='arithmetic_nonfinite',kernels_started_min=1)
        ptr.append(len(rows))
    c=dict(kind='csc',dtype='f64',shape=[m,n],ptr=ptr,row=rows,bits=bits)
    v=dict(T=dict(kind='coo',dtype='f64',shape=[m,n],triples=[[i,j,o.word(o.lit(a))]for i,j,a in t]),X=dense([[o.lit(a)]for a in x]),S=c,Alias=c,Y=dense([[0. if q==0. else q]for q in y]))
    return dict(label=label,source='S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n',carrier=raw.hex(),profile='sparse',result=None,expected_variables=v)
sp_cases=[
 sparse('sparse_rect_dup_cancel',4,3,[(1,3,'5'),(2,1,'2'),(3,2,'7'),(2,1,'3'),(3,2,'-7'),(4,3,'-0')],['2','3','-4']),
 sparse('sparse_duplicate_order',2,2,[(1,1,'9007199254740992'),(1,1,'1'),(1,1,'-9007199254740992'),(2,2,'-2')],['-1','3']),
 sparse('sparse_empty',3,4,[],['1','2','3','4']),
 sparse('sparse_exact_min_sub',2,2,[(1,2,'5e-324'),(2,1,'-5e-324')],['1','1']),
 sparse('sparse_product_overflow',1,1,[(1,1,'1.7976931348623157e308')],['2']),
 sparse('sparse_dup_overflow',1,1,[(1,1,'1.7976931348623157e308'),(1,1,'1.7976931348623157e308')],['1']),
]
for v in sp_cases:new.append(v)
for label in ['T','S','Y']:
    q=sp_cases[0];new.append({**q,'label':'sparse_select_'+label,'result':label,'expected_variables':{label:q['expected_variables'][label]}})
r=bytes.fromhex(sp_cases[0]['carrier'])
for label,b,stage in [('bad_magic',b'BADMAGIC'+r[8:],'header'),('short_carrier',r[:-1],'length'),('row_zero',r[:40]+struct.pack('<Q',0)+r[48:],'validation'),('nan_value',r[:56]+struct.pack('<Q',0x7ff8000000000000)+r[64:],'validation')]:
    new.append(dict(label=label,source=sp_cases[0]['source'],carrier=b.hex(),profile='sparse',result='Y',code_family='sparse_input',stage=stage,kernels_started=0))
for c in new:
    c['source_sha256']=o.sha256(c['source'].encode()).hexdigest()
    if 'carrier' in c:c['carrier_sha256']=o.sha256(bytes.fromhex(c['carrier'])).hexdigest()
# Map frozen exact delegated old typed diagnostics. The CLI wrapper changes
# schema, not existing lexical/kernel errors.
codes={'product_overflow':'R4_GEMM_NONFINITE_OUTPUT','sum_overflow':'R4_GEMM_NONFINITE_OUTPUT',
'sparse_product_overflow':'R_A02_SPMV_OVERFLOW','sparse_dup_overflow':'R_A02_DUPLICATE_OVERFLOW',
'bad_magic':'R_A02_INPUT_MAGIC','short_carrier':'R_A02_INPUT_LENGTH','row_zero':'R_A02_TRIPLET_INDEX','nan_value':'R_A02_NONFINITE_INPUT',
'branch_not_cli':'R_PARSE','repeat_not_cli':'R_PARSE','function_not_cli':'R_PARSE'}
for c in new:
    if c['label'] in codes:c['code']=codes[c['label']];c.pop('code_family',None)
    if c['label']=='bad_magic':c['input_offset']=0
    if c['label']=='row_zero':c['input_offset']=40
    if c['label']=='nan_value':c['input_offset']=56
    if c['label']=='short_carrier':c['input_offset']=None
    if c['label']=='sparse_product_overflow':c['stage']='apply'
    if c['label']=='sparse_dup_overflow':c['stage']='assemble'
# Source/profile and output expectations remain independent of implementation.

json.dump(dict(scope='typed calc-v1 default CLI source seeds, dense/sparse only',cases=new),sys.stdout,sort_keys=True,separators=(',',':'));print()
