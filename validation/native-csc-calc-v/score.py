#!/usr/bin/env python3
"""N7a1 actual primary calc canonical CSC: independent wire + rational oracle."""
import argparse, hashlib, json, math, os, struct, subprocess, time
from fractions import Fraction as Q
from pathlib import Path
U=lambda x:struct.pack('<Q',x)
F=lambda x:struct.pack('<d',float(x))
B=lambda x:struct.pack('>d',float(x)).hex()
H=lambda x:hashlib.sha256(x).hexdigest()
def checked(pairs):
    d={}
    for k,v in pairs:
        assert k not in d,('duplicate JSON key',k)
        d[k]=v
    return d
def invalid(x):raise AssertionError(('nonfinite JSON',x))
def csc(r,c,p,rows,vals):
    assert len(p)==c+1 and len(rows)==len(vals)
    return b'NVCSC001'+U(r)+U(c)+U(len(rows))+b''.join(map(U,p+rows))+b''.join(map(F,vals))
def dense(x):return b'NVDENSE1'+U(len(x))+U(1)+b''.join(map(F,x))
def array(x,shape):return b'NVARRAY1'+bytes([len(shape)])+bytes(7)+b''.join(map(U,shape))+b''.join(map(F,x))
def change(raw,index,value):
    return raw[:index]+U(value)+raw[index+8:]
def oracle(r,c,p,rows,vals,x):
    assert len(x)==c
    out=[Q(0)]*r
    for col in range(c):
        for k in range(p[col],p[col+1]):
            out[rows[k]]+=Q(vals[k])*Q(x[col])
    # The chosen finite dyadic operands and sums are exact at every step.
    return out
R,C=3,4
P=[0,2,2,3,5];ROWS=[0,2,1,0,2];VALS=[2,-1,3,4,Q(1,2)]
A=csc(R,C,P,ROWS,VALS)
x=[1,2,-1,4];y=[-2,0,2,6]
X=oracle(R,C,P,ROWS,VALS,x);Y=oracle(R,C,P,ROWS,VALS,y)
assert X==[18,-3,1] and Y==[20,6,5]
OUT=[a+b for a,b in zip(X,Y)];assert OUT==[38,3,6]
S='Alias=A; x=spmv(Alias,b); y=spmv(A,c); out=x+y;\n'
def srcmeta(raw,names):
    r,c,z=struct.unpack_from('<QQQ',raw,8)
    return dict(names=sorted(names),shape=[r,c],nnz=z,storage=[8*(c+1),8*z,8*z],validation_work=2*(c+1)+c+4*z,ingress_work=2*(c+1)+5*z)
def cases(scale):
    base=[('A','A.csc',A),('b','b.dense',dense(x)),('c','c.dense',dense(y))]
    def good(label,source,inputs,result,want,ops,add=0,stream=False):
        return dict(label=label,source=source,inputs=inputs,result=result,want=want,ops=ops,add=add,stream=stream)
    def bad(label,source='out=spmv(A,b);\n',inputs=None,result='out',error=None,stream=False):
        return dict(label=label,source=source,inputs=inputs or base,result=result,error=error or {},stream=stream)
    for name,w in [('x',X),('y',Y),('out',OUT)]:
        yield good('rect_'+name,S,base,name,w,[(R,C,len(ROWS))]*2,add=R)
    yield good('rect_stream',S,base,'out',OUT,[(R,C,len(ROWS))]*2,add=R,stream=True)
    alias='x=spmv(A,b);y=spmv(A2,c);out=x+y;\n'
    for tag,p in [('same','A.csc'),('distinct','A2.csc')]:
        yield good('alias_'+tag,alias,base+[('A2',p,A)],'out',OUT,[(R,C,5)]*2,add=R)
    for label,r,c,p,rows,vals,rhs in [
        ('empty_nnz',3,4,[0]*5,[],[],x),
        ('empty_first_last_columns_rows',5,4,[0,0,1,2,2],[1,3],[2,-3],x),
        ('one_by_one',1,1,[0,1],[0],[-3],[2]),
    ]:
        raw=csc(r,c,p,rows,vals)
        yield good(label,'out=spmv(A,b);\n',[('A','A.csc',raw),('b','b.dense',dense(rhs))],'out',oracle(r,c,p,rows,vals,rhs),[(r,c,len(rows))])
    # Lower supports genuine zero axes, NVARRAY1 chosen for zero-sized RHS/output.
    for r,c in [(0,3),(3,0),(0,0)]:
        raw=csc(r,c,[0]*(c+1),[],[])
        item=good(f'zero_axis_{r}_{c}','out=spmv(A,b);\n',[('A','A.csc',raw),('b','b.array',array([1]*c,[c,1]))],'out',[Q(0)]*r,[(r,c,0)])
        yield item
        if r==0:
            streamed=dict(item,label=item['label']+'_stream',stream=True,fmt='nvarray1');yield streamed
    def mutation(label,raw,details):
        return bad(label,inputs=[('A','A.csc',raw),('b','b.dense',dense(x))],error=details)
    # Coordinates exactly from canonical wire, not parser implementation.
    for label,offset,word,operand,index,column in [
        ('pointer_start',32,1,'Pointer',0,None),
        ('pointer_range',40,6,'Pointer',1,None),
        ('pointer_order',48,1,'Pointer',2,None),
        ('pointer_end',64,4,'Pointer',4,None),
        ('row_range',72,3,'RowIndex',0,0),
        ('row_unsorted',72,2,'RowIndex',1,0),
        ('row_duplicate',80,0,'RowIndex',1,0),
        ('positive_zero',112,0,'Values',0,None),
        ('negative_zero',112,1<<63,'Values',0,None),
        ('nan',120,0x7ff8000000000042,None,1,None),
        ('inf',128,0x7ff0000000000000,None,2,None),
    ]:
        # Unsorted first mutation sets row0=2, then row1=2 (duplicate); make
        # strictly descending 2,0 instead, while keeping all lengths canonical.
        raw=change(A,offset,word)
        if label=='row_unsorted':raw=change(raw,80,0);word=0
        details=dict(tag=label,operand=operand,index=index,column=column,raw=word)
        if operand is None:details['offset']=offset
        yield mutation(label,raw,details)
    for label,raw in [('truncated_header',A[:31]),('truncated_tail',A[:-1]),('trailing',A+b'!'),('bad_magic',b'NVCSC000'+A[8:]),('overflow_cols',change(A,16,(1<<64)-1)),('overflow_nnz',change(A,24,(1<<64)-1)),('overflow_logical',change(A,8,(1<<64)-1))]:
        yield mutation(label,raw,dict(tag='format'))
    yield bad('nnz_exceeds_shape',inputs=[('A','A.csc',csc(1,1,[0,2],[0,0],[1,2])),('b','b.dense',dense([1]))],error=dict(tag='nnz_exceeds'))
    yield bad('rhs_wrong_length',inputs=[('A','A.csc',A),('b','b.dense',dense([1,2,3]))],error=dict(tag='compile'))
    yield bad('rhs_row_shape',inputs=[('A','A.csc',A),('b','b.dense',array(x,[1,4]))],error=dict(tag='compile'))
    yield bad('noncanonical_rhs','v=b(4:-1:1);out=spmv(A,v);\n',error=dict(tag='compile_or_execute'))
    yield bad('sparse_rhs','out=spmv(A,A);\n',error=dict(tag='compile'))
    for tag,source,result in [('selected_csc','Alias=A;','Alias'),('add_csc','out=A+A;','out'),('index_csc','out=A(:,1);','out'),('reshape_csc','out=nd_reshape(A,4,3);','out'),('conditional_csc','if lt(A,0);out=b;else;out=b;end;','out')]:
        yield bad(tag,source,result=result,error=dict(tag='compile_or_scope'))
    yield bad('selected_csc_file','Alias=A;',result='Alias',error=dict(tag='compile_or_scope'),stream=True)
    fast=bad('fast_profile',error=dict(tag='fast_scope'));fast['flags']=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'];yield fast
    repl=bad('persistent_csc_scope',error=dict(tag='fast_scope'),inputs=[('A','A.csc',A)]);repl['repl']=True;yield repl
    maxf=float.fromhex('0x1.fffffffffffffp+1023')
    yield bad('real_spmv_overflow',inputs=[('A','A.csc',csc(1,1,[0,1],[0],[maxf])),('b','b.dense',dense([2]))],error=dict(tag='spmv_overflow'))
    if scale:
        # Widely rectangular empty-column run; 1e10 logical coordinates but
        # only three actual sparse entries and 100001 real RHS/100003 results.
        rr,cc=100003,100001
        pp=[0];ii=[];vv=[]
        for j in range(cc):
            if j==0:ii.append(0);vv.append(2)
            if j==cc//2:ii.append(rr//2);vv.append(-3)
            if j==cc-1:ii.append(rr-1);vv.append(Q(1,2))
            pp.append(len(ii))
        xx=[j%7-3 for j in range(cc)]
        yy=oracle(rr,cc,pp,ii,vv,xx)
        yield good('true_rectangular_rare_3', 'out=spmv(A,b);\n',[('A','A.csc',csc(rr,cc,pp,ii,vv)),('b','b.dense',dense(xx))],'out',yy,[(rr,cc,3)],stream=True)
        n=100003;p=[0];rows=[];v=[]
        for col in range(n):
            if col:rows.append(col-1);v.append(Q(1,2))
            rows.append(col);v.append(2)
            if col+1<n:rows.append(col+1);v.append(-1)
            p.append(len(rows))
        z=3*n-2;assert len(rows)==z
        a=[i%17-8 for i in range(n)];b=[i%11-5 for i in range(n)]
        def independent(q,i):
            return 2*Q(q[i])-(Q(q[i-1]) if i else 0)+(Q(q[i+1],2) if i+1<n else 0)
        want=[independent(a,i)+independent(b,i) for i in range(n)]
        assert want==[u+w for u,w in zip(oracle(n,n,p,rows,v,a),oracle(n,n,p,rows,v,b))]
        yield good('true_connected_100003',S,[('A','A.csc',csc(n,n,p,rows,v)),('b','b.dense',dense(a)),('c','c.dense',dense(b))],'out',want,[(n,n,z)]*2,add=n,stream=True)

CODE={
 'pointer_start':'pointer_start','pointer_range':'pointer_range','pointer_order':'pointer_order','pointer_end':'pointer_end',
 'row_range':'row_range','row_duplicate':'row_order','row_unsorted':'row_order',
 'positive_zero':'explicit_zero','negative_zero':'explicit_zero',
}
def want_error(g,e):
    tag=e['tag'];assert g['status']=='error',g
    assert 'variables' not in g and 'receipt' not in g,g
    assert isinstance(g['code'],str) and g['code'].startswith('R_'),g
    if tag in CODE:
        assert (g['code'],g['stage'],g['kernels_started'])==('R_NATIVE_CSC_INPUT','input',0),g
        assert g['case']==0,g
        expected=dict(operand={'Pointer':'pointer','RowIndex':'row_index','Values':'values'}[e['operand']],code=CODE[tag],index=e['index'],column=e['column'],raw_bits=f"{e['raw']:016x}",need=None,cap=None)
        assert g['csc_detail']==expected,(g,expected)
    elif tag in ('nan','inf'):
        assert (g['code'],g['stage'],g['case'],g['input_offset'],g['element_index'],g['raw_bits'],g['kernels_started'])==('R_NATIVE_NONFINITE','input',0,e['offset'],e['index'],f"{e['raw']:016x}",0),g
    elif tag=='format':
        assert g['code']=='R_NATIVE_FILE_FORMAT' and g['kernels_started']==0,g
    elif tag=='nnz_exceeds':
        assert (g['code'],g['stage'],g['kernels_started'])==('R_NATIVE_CSC_INPUT','input',0),g
        assert g['csc_detail']==dict(operand='shape',code='stored_exceeds_logical',index=None,column=None,raw_bits=None,need=2,cap=1),g
    elif tag in ('compile','compile_or_execute','compile_or_scope'):
        assert g['stage'] in (('compile','select') if tag=='compile_or_scope' else ('compile','execute') if tag=='compile_or_execute' else ('compile',)),g
        if tag=='compile_or_scope':assert g['code']=='R_NATIVE_CSC_SCOPE',g
        assert type(g['start'])==int and type(g['end'])==int and g['end']>=g['start']>=0,g
        if tag!='compile_or_execute':assert g['kernels_started']==0,g
    elif tag=='fast_scope':
        assert g['code']=='R_NATIVE_CSC_SCOPE' and g['kernels_started']==0,g
    elif tag=='spmv_overflow':
        assert (g['code'],g['stage'],g['kernels_started'])==('R_NATIVE_SPMV','execute',1),g
        s=g['spmv_detail']
        assert s['operand']=='result' and s['code']=='non_finite' and s['raw_bits']=='7ff0000000000000',g
        # Frozen field naming for detailed SpMV sites is only "sufficiently
        # explicit"; accept index or slot but require genuine first site.
        assert s.get('slot',s.get('index'))==0,g
    else:raise AssertionError(tag)
def verify(case,g,rawout,paths,raw_stdout):
    assert g['status']=='computed' and g['plan']=='native-csc-v1' and g['profile']=='ordinary-f64-v1' and g['layout']=='column-major',g
    want=case['want'];r=len(want);name=case['result'];receipt=g['receipt']
    expected=dict(kind='dense',dtype='f64',shape=[r,1])
    if case['stream']:
        fmt=case.get('fmt','nvdense1');data=dense(want) if fmt=='nvdense1' else array(want,[r,1])
        expected.update(encoding=fmt+'-le-f64',bytes=len(data),sha256=H(data))
        assert rawout==data,'all binary64 words and header exact'
        assert receipt['output_bytes']==len(data) and receipt['disk_reserved_bytes']==len(data) and receipt['temporary_cleanup_pending'] is False,receipt
    else:
        expected.update(encoding='ieee754-binary64-hex-word',bits=[B(x) for x in want])
    assert g['variables']=={name:expected},(g['variables'],expected)
    groups=[];ingress=payload=0;source_owners=0
    bypath={}
    for n,p,raw in case['inputs']:
        bypath.setdefault(p,[]).append(n)
    for p,names in bypath.items():
        raw=paths[p]
        if raw[:8]==b'NVCSC001':
            m=srcmeta(raw,names);groups.append(m)
            ingress+=m['ingress_work']+m['validation_work'];payload+=sum(m['storage']);source_owners+=3
        else:
            if raw[:8]==b'NVDENSE1':n=(len(raw)-24)//8
            else:n=(len(raw)-16-8*raw[8])//8
            ingress+=3*n;payload+=8*n;source_owners+=1
    groups.sort(key=lambda x:x['names'][0])
    cscs=receipt['csc_sources'];assert len(cscs)==len(groups),(cscs,groups)
    ids=set()
    for actual,m in zip(cscs,groups):
        assert set(actual)=={'names','shape','nnz','owner_ids','capacity_bytes','validation_calls','validation_work'},actual
        for field in ('names','shape','nnz','validation_work'):
            assert actual[field]==m[field],(field,actual,m)
        assert actual['validation_calls']==1
        assert len(actual['owner_ids'])==len(actual['capacity_bytes'])==3
        for owner,cap,minimum in zip(actual['owner_ids'],actual['capacity_bytes'],m['storage']):
            assert set(owner)=={'slot','generation'} and all(type(i)==int and i>=0 for i in owner.values()),owner
            key=(owner['slot'],owner['generation'])
            assert key not in ids,('not distinct physical backing',owner)
            ids.add(key)
            assert type(cap)==int and cap>=minimum and cap%8==0,(actual,m)
    work=sum(a+2*b+8*z for a,b,z in case['ops'])
    count=len(case['ops'])
    assert receipt['spmv_calls']==count and receipt['spmv_work']==work,receipt
    assert receipt['input_owners']==source_owners,receipt
    adds=int(case['add']!=0)
    assert receipt['kernels_started']==count+adds,receipt
    assert receipt['accepted_allocations']==source_owners+count+adds,receipt
    expected_work=ingress+work+9*case['add']+(3*r+(4 if case.get('fmt')=='nvarray1' else 3) if case['stream'] else r)
    assert receipt['work_spent']==expected_work,(receipt,expected_work)
    assert receipt['payload_spent']==payload+(len(rawout) if case['stream'] else 0),receipt
    assert sum(sum(v['capacity_bytes']) for v in cscs)<=receipt['resident_peak_bytes']<=512*(1<<20),receipt
    assert receipt['metadata_bytes']>=8192 and len(raw_stdout)<=receipt['response_bound_bytes']+1,receipt

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('exe',type=Path);ap.add_argument('out',type=Path);ap.add_argument('--scale',action='store_true')
    args=ap.parse_args();exe=args.exe.resolve();root=args.out.resolve();root.mkdir(parents=True,exist_ok=False)
    results=[]
    for case in cases(args.scale):
        label=case['label'];d=root/label;d.mkdir();src=d/'source.rscript';src.write_text(case['source'],encoding='ascii')
        out=d/'result.nvdense';cmd=[str(exe),'calc',str(src),'--result',case['result'],'--resident-bytes',str(512<<20),'--work-credits',str(4_000_000_000),'--payload-bytes',str(64<<20),'--metadata-bytes',str(64<<20)]
        if case.get('repl'):
            cmd=[str(exe),'repl','--native-session','--resident-bytes',str(512<<20),'--work-credits',str(4_000_000_000),'--payload-bytes',str(64<<20),'--disk-bytes','0','--owner-slots','32','--metadata-bytes',str(64<<20)]
        if case['stream']:
            cmd+=['--output',str(out),'--disk-bytes',str(16<<20)]
            if case.get('fmt'):cmd+=['--native-output-format',case['fmt']]
        cmd+=case.get('flags',[])
        paths={}
        for n,p,raw in case['inputs']:
            if p in paths:assert paths[p]==raw
            else:(d/p).write_bytes(raw);paths[p]=raw
            cmd+=['--native-input',n+'='+str(d/p)]
        before=set(d.iterdir());start=time.monotonic();res=subprocess.run(cmd,input=b":quit\n" if case.get('repl') else None,capture_output=True,timeout=180);elapsed=time.monotonic()-start
        raw_stdout=res.stdout;rawout=out.read_bytes() if out.exists() else None
        row=dict(label=label,exit=res.returncode,seconds=elapsed,source_sha256=H(src.read_bytes()),input_sha256={p:H(x) for p,x in paths.items()},stdout_sha256=H(raw_stdout),output_sha256=H(rawout) if rawout is not None else None)
        try:
            assert not res.stderr,res.stderr[:500]
            assert raw_stdout.endswith(b'\n') and len(raw_stdout.splitlines())==1,raw_stdout[:500]
            g=json.loads(raw_stdout,object_pairs_hook=checked,parse_constant=invalid)
            assert g['schema']==3 and g['scope']=='typed-calc-v1',g
            assert src.read_text(encoding='ascii')==case['source']
            assert all((d/p).read_bytes()==raw for p,raw in paths.items()),'input changed'
            if 'error' in case:
                assert res.returncode==2 and rawout is None and set(d.iterdir())==before,(g,res.returncode)
                want_error(g,case['error'])
            else:
                assert res.returncode==0,(g,res.returncode)
                assert set(d.iterdir())==before|({out} if case['stream'] else set()),'partial or temp artifact'
                verify(case,g,rawout,paths,raw_stdout)
            row['passed']=True;row['response']=g
        except Exception as exc:
            row['passed']=False;row['failure']=str(exc);row['stderr']=res.stderr[:2000].decode('utf-8','replace')
        (d/'stdout.json').write_bytes(raw_stdout);(d/'stderr.txt').write_bytes(res.stderr)
        results.append(row)
        print(json.dumps({k:v for k,v in row.items() if k!='response'},sort_keys=True),flush=True)
    summary=dict(total=len(results),passed=sum(x['passed'] for x in results),failed=sum(not x['passed'] for x in results),cases=results)
    (root/'actual-score.json').write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
    print(json.dumps({k:v for k,v in summary.items() if k!='cases'}),flush=True)
    return bool(summary['failed'])
if __name__=='__main__':raise SystemExit(main())
