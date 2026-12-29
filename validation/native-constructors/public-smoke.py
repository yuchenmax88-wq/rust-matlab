#!/usr/bin/env python3
"""C3a source-owned public smoke; independent V/R fixtures not read."""
import hashlib,json,struct,subprocess,sys,tempfile
from pathlib import Path
exe=Path(sys.argv[1]).resolve()
def bits(x):return f'{struct.unpack("<Q",struct.pack("<d",x))[0]:016x}'
def call(args,stdin=None,expected=0):
    p=subprocess.run([str(exe),*args],input=stdin,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    assert p.returncode==expected and not p.stderr,(p.returncode,p.stdout,p.stderr,args)
    return [json.loads(x) for x in p.stdout.splitlines()]
with tempfile.TemporaryDirectory(prefix='c3a-E-public-') as td:
    root=Path(td);src=root/'source.rscript'
    def calc(text,*args,want=0):
        src.write_bytes(text.encode('ascii'))
        out=call(['calc',str(src),*args],expected=want)
        assert len(out)==1,out
        d=out[0]
        if want==0:assert d['source_sha256']==hashlib.sha256(text.encode()).hexdigest(),d
        return d
    d=calc('X=-0;');r=d['receipt']
    assert d['plan']=='native-dense-v1' and d['variables']['X']['shape']==[1,1] and d['variables']['X']['bits']==[bits(-0.)],d
    assert (r['work_spent'],r['payload_spent'],r['input_owners'],r['accepted_allocations'],r['resident_peak_bytes'],r['kernels_started'])==(4,0,0,1,8,1),r
    d=calc('S=fill_f64(-0);');r=d['receipt']
    assert d['plan']=='native-array-v1' and d['variables']['S']['shape']==[] and d['variables']['S']['bits']==[bits(-0.)],d
    assert (r['work_spent'],r['payload_spent'],r['accepted_allocations'])==(2,0,1),r
    d=calc('Z=zeros_f64(18446744073709551615,0);','--resident-bytes','0','--work-credits','0','--payload-bytes','0');r=d['receipt']
    assert d['variables']['Z']['shape']==[18446744073709551615,0] and d['variables']['Z']['bits']==[],d
    assert (r['work_spent'],r['payload_spent'],r['accepted_allocations'],r['resident_peak_bytes'],r['kernels_started'])==(0,0,1,0,1),r
    text='A=[1,2;3,4];B=A;'
    d=calc(text,'--result','B');r=d['receipt'];cap=r['effective_metadata_bytes']
    assert d['variables']['B']['bits']==[bits(x) for x in (1.,3.,2.,4.)],d
    assert (r['work_spent'],r['payload_spent'],r['accepted_allocations'],r['resident_peak_bytes'])==(16,0,1,32),r
    assert calc(text,'--result','B','--metadata-bytes',str(cap))==d
    bad=calc(text,'--result','B','--metadata-bytes',str(cap-1),want=2)
    assert bad['code']=='R_NATIVE_METADATA_LIMIT' and bad['kernels_started']==0,bad
    file=root/'large.nvdense'
    d=calc('Z=zeros_f64(100000,1);','--result','Z','--output',str(file),'--resident-bytes','800000','--work-credits','400003','--payload-bytes','800024','--disk-bytes','800024');r=d['receipt']
    expect=b'NVDENSE1'+struct.pack('<QQ',100000,1)+bytes(800000)
    assert file.read_bytes()==expect and (r['work_spent'],r['payload_spent'],r['input_owners'],r['accepted_allocations'])==(400003,800024,0,1),r
    rows=call(['repl'],b'X=2;\nY=X;\n:get Y\n:budget\n:quit\n')
    assert len(rows)==4 and rows[0]['plan']=='native-repl-v1',rows
    assert rows[0]['variables']['X']['owner']==rows[1]['variables']['Y']['owner'],rows
    assert rows[2]['variables']['Y']['bits']==[bits(2.)] and rows[3]['budget']['work_spent']==4 and rows[3]['budget']['payload_spent']==0,rows
    assert rows[3]['budget']['resident_limit_bytes']==268435456 and rows[3]['budget']['work_limit_credits']==2000000000,rows
    text='A=[1,2;3,4];Y=gemm_f64(A,[1;2]);'
    d=calc(text)
    w=call(['workbench','session-script-run'],text.encode())[0]
    assert d==w and w['variables']['Y']['bits']==[bits(5.),bits(11.)],w
    d=calc('A=1;B=A(:);');r=d['receipt'];assert d['plan']=='native-array-v1' and d['variables']['B']['bits']==[bits(1.)] and (r['kernels_started'],r['view_calls'],r['accepted_allocations'],r['work_spent'])==(2,1,1,5),d
    bad=calc('A=fill_f64(1,1e3);',want=2)
    assert bad['code']=='R_NATIVE_DIM_LITERAL' and bad['kernels_started']==0,bad
    d=calc('function R=f(X);T=fill_f64(2,1,1);R=gemm_f64(X,T);end;A=5;Y=call(f,A);','--result','Y');r=d['receipt']
    assert d['variables']['Y']['bits']==[bits(10.)] and r['control']['call_completed']==1 and r['accepted_allocations']==3,d
    rows=call(['repl'],b'A=1;\nA=2;Y=scale_f64(A,1e308);\n:get A\n:quit\n')
    assert rows[1]['code']=='R_NATIVE_SCALE_NONFINITE' and rows[2]['variables']['A']['bits']==[bits(1.)],rows
    print(json.dumps(dict(E_public_C3a='GO',source_literal_work=4,literal_payload=0,large_output_sha256=hashlib.sha256(expect).hexdigest(),metadata_exact=cap,default_routes='same native',empty_owner='genuine',rollback='actual'),sort_keys=True))
