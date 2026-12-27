"""Compact independent C7c public analytical oracle. No product imports or candidate reads.

All numeric values are exact dyadics. Hash each logical lane in column-major order as raw
IEEE-754 binary64 little-endian bytes. No giant fixtures. A verifier must additionally compare
each actual lane word against the exact value formula, not merely compare the digest.
"""
from pathlib import Path
import hashlib,json,struct,math,sys
PARENT="75d3d850eaa0767aff4c234431b30c421f12cbda"
RAW=["Saved=X; P=Z;","P=gemm_f64(H,X);","Y=X;","R=gemm_f64(V,U);"]
TAPE=''.join(s+'\n' for s in RAW).encode('ascii')
assert len(TAPE)==53
PDOMAIN=b'NUMVERIS-MIXED-PRICE\0';RDOMAIN=b'NUMVERIS-MIXED-REQUEST\0'
FIELDS='''compile_work compile_payload source_bytes source_fragments sites input_records instructions bindings weighted_bindings blocks edges maps closure_limit closure_passes declared_roots final_slots max_region_instructions max_ingress_bytes generated_bytes legacy_payload_without_ingress edge_payload execution_metadata_payload response_metadata root_binding_work initial_ledger_work initial_reference_work execution_base_work execution_layout_work execution_dispatch_work execution_probe_work execution_transition_work execution_instruction_work execution_binding_work execution_edge_work execution_result_work source_hash_blocks numeric_hash_blocks structural_hash_blocks price_hash_blocks source_hash_bytes numeric_hash_bytes structural_hash_bytes price_hash_bytes hash_work admission_metadata_work admission_work execution_work total_work payload_without_ingress'''.split()
assert len(FIELDS)==49
u32=lambda x:struct.pack('<I',x)
u64=lambda x:struct.pack('<Q',x)
def s(name):return u32(len(name))+name.encode('ascii')
def names(ns):return u32(len(ns))+b''.join(s(n) for n in ns)
def seq(*children):return b'\x10'+u32(len(children))+b''.join(children)
def frag(i):return b'\x11'+u32(i)
def request(m,L):
    specs=[('H',1,m,8*m,0),('X',m,1,16*m,1),('K',1,1,8,0),('Z',1,1,8,0),('N',1,1,8,0)]
    rec=u32(5)+b''.join(b'\x02'+s(n)+b'\x01\x02'+u64(a)+u64(b)+u64(cap)+bytes([v]) for n,a,b,cap,v in specs)
    call=b'\x15'+s('step')+names(['K','X'])+s('X')
    cond=b'\x13'+s('P')+s('Z')+seq(call)+seq(b'\x12')
    loop=b'\x14'+s('N')+u64(L)+seq(frag(1),cond)
    root=seq(frag(0),loop,frag(2))
    child=b'\x20'+u32(1)+b'\x21'+s('step')+names(['U','V'])+s('R')+seq(frag(3))
    tail=b'\x30'+u32(4)+b''.join(b'\x31'+u32(i)+u32(len(raw))+raw.encode('ascii') for i,raw in enumerate(RAW))
    msg=RDOMAIN+u32(1)+b'\x01\x01\x01'+rec+root+child+tail
    assert len(msg)==421
    return hashlib.sha256(msg).hexdigest()
assert request(3,2)=='743c63489b9f8f800f3c5163bf03d089c2bcd9d19b7d3aa8cc568353f19518f6'
assert request(128,2)=='bbdd57092558343a44d4db2ae828f47b3772efc284bca81d8386c17bd9af1136'
def price(m,L):
    assert 2<=m<=100000 and 0<=L<=64
    f=5;z=8;G=8*L*(m+1);C=5+6*L;M=47+60*L;V=4+7*L;Q=33+34*L;T=10+16*L;I=12+11*L;A=3+2*L;ep=22+54*L
    legacy_w=9*m+211+L*(19*m+225);legacy_p=56*m+304+L*(72*m+328);edge_p=16*ep
    U=2*m+53;L0=20;R0=20
    base=legacy_w+12+19*L+4*ep+10*m+232+L*(24*m+570)+4*m+84+562+714*L+258+300*L
    assert base==23*m+1447+L*(43*m+2044)
    old_admit=U+4+L0+R0;eb=base-old_admit
    extras=[128*(f*C+M),64*V,32*(Q-3),32*T,64*I,64*A,64*ep,64*z]
    Pmeta=6720
    sha_bs=[1,237,195,8];sha_bytes=[53,7496,12442,450]
    hW=64*sum(sha_bs)+sum(sha_bytes);a_meta=104432
    Wa=old_admit+hW+a_meta;We=eb+sum(extras);W=Wa+We;Pzero=legacy_p+edge_p+Pmeta
    assert (Wa,We,W,Pzero)==(153194+2*m,21*m+14982+L*(43*m+19900),23*m+168176+L*(43*m+19900),56*m+7376+L*(72*m+1192))
    vals=[48080256,1034880,53,4,4,21,23,5,A,11,12,76,15,1,f,z,8,24*m+24,G,legacy_p,edge_p,Pmeta,0,U,L0,R0,eb,*extras,*sha_bs,*sha_bytes,hW,a_meta,Wa,We,W,Pzero]
    assert len(vals)==len(FIELDS)
    return dict(zip(FIELDS,vals))
def price_id(structural_seal,fields):
    # Structural seal is an independently observed opaque baseline value, not invented
    # or obtained from product price code. Verify public digest with this explicit schema.
    raw=PDOMAIN+struct.pack('<IB',1,1)+bytes.fromhex(structural_seal)+struct.pack('<49Q',*(fields[n] for n in FIELDS))
    assert len(raw)==450
    return hashlib.sha256(raw).hexdigest()
assert price_id('c4be03cb825a1c9877bc945879bbcbec33ddbd87e09f9729b927c9da54e6e2fa',price(3,2))=='5d2bcdbb11c0acda54edde783c6bba9eedd89bafc430c5aae9eae5dabac9d888'
def raw_x(i,equal=False):
    if i==0:return -0. if equal else -8.
    return -0. if i%257==1 else float(17*i%63-31)/8
def h(i):return 1. if i==0 else 0.
def computed(x):return 0. if x==0. else x
def digest(values):
    sha=hashlib.sha256();cnt=0;first=last=None
    for x in values:
        word=struct.pack('<d',x);sha.update(word);cnt+=1
        if first is None:first=word.hex()
        last=word.hex()
    return {'words':cnt,'sha256_le_binary64':sha.hexdigest(),'first_le_word':first,'last_le_word':last}
def idigest(values):
    sha=hashlib.sha256();cnt=0
    for x in values:sha.update(u64(x));cnt+=1
    return {'words':cnt,'sha256_le_u64':sha.hexdigest()}
def scalar(x):return digest([float(x)])
def planned_price(m,L,I):
    q=price(m,L)
    return {'m':m,'L':L,'source_sha256':hashlib.sha256(TAPE).hexdigest(),'request_id':request(m,L),'request_bytes':421,'structural_bytes':12442,'fields':q,
            'job':{'ingress_bytes':I,'backing_bytes':I+q['generated_bytes'],'admission_work':q['admission_work'],'execution_work':q['execution_work'],'total_work':q['total_work'],'payload_bytes':I+q['payload_without_ingress'],'response_bytes':0}}
def counts(m,n,C,F,I):
    assert 0<=C<=n
    cuts=5+2*n+4*C;M=47+22*n+38*C
    peak=I if n==0 else I+max(8 if n==1 else 16,(8*m+8) if C==1 and n==1 else ((8*m+16) if C==1 else (16*m+8)) if C else 0)
    return {'visits':4+5*n+2*C,'regions':2+n+C,'kernels':n+C,'predicates':n,'latches':n,'calls_started':C,'calls_completed':C,'probes':33+22*n+12*C,'transitions':10+11*n+5*C,'edge_pairs':22+35*n+5*C,'edges':3+5*n+2*C,'max_depth':int(C>0),'cuts':cuts,'candidates':M,'references':F*cuts+M,'ingress_unique_roots':F,'ingress_bytes':I,'peak':peak,'final_live':I+(8 if n else 0)+(8*m if C else 0),'generated_dense_bytes':8*n+8*m*C,'created_dense_buffers':n+C,'gemm_work':(4*m+1)*(n+C),'gemm_borrowed_bytes':16*m*n+8*(m+1)*C,'gemm_output_bytes':8*n+8*m*C,'gemm_input_copy_bytes':0,'frame_copy_bytes':0,'return_copy_bytes':0,'view_numeric_bytes_copied':0,'gemm_scratch_heap_peak':0}
def case(label,m,L,n,C,mode='owned',alias=False,k=.5,z=0.,equal=False,refuse=None):
    if alias:assert z==float(n)
    I=16*m+24+8*m*int(mode=='external')-8*int(alias);F=5-int(alias)
    x=lambda i:raw_x(i,equal)
    inp={'H':digest(h(i) for i in range(m)),'X':digest(x(i) for i in range(m)),'K':scalar(k),'Z':scalar(z),'N':scalar(n)}
    result={'case':label,'m':m,'L':L,'N':n,'mode':mode,'shared_nz':alias,'K':k,'Z':z,'equal_seed':equal,'input':inp,'expected_fixed_roots':F,'price':planned_price(m,L,I)}
    if mode=='external':result['parent_first_col']=digest(float(100+i%31) for i in range(m))
    if refuse:
        result['required_refusal']=refuse;return result
    # One-hot sense, exact dyadic transforms; calls all, first-only, or none.
    assert C in (0,1,n) and (C==n or C in (0,1))
    y=lambda i:x(i) if C==0 else computed(math.ldexp(x(i),-C) if k==.5 else -math.ldexp(x(i),-1))
    p=z if n==0 else computed(x(0) if not C else (math.ldexp(x(0),-(n-1)) if k==.5 else (-math.ldexp(x(0),-1) if n>1 else x(0))))
    yhash=digest(y(i) for i in range(m))
    result.update({'calls':C,'expected_choices':([True]*C+[False]*(n-C)),'output':{**inp,'X':yhash,'Y':yhash,'Saved':inp['X'],'P':scalar(p)},'receipt':counts(m,n,C,F,I),'identity':{'Saved_is_input_X':True,'Y_is_final_X':True,'Y_is_Saved':C==0,'P_is_Z':n==0,'Saved_backing_parent':mode=='external','Saved_offset_bytes':8*m if mode=='external' else 0}})
    return result
CASES=[
case('Z0',128,0,0,0),
case('R6_owned',128,6,6,6),
case('R6_shared',128,6,6,6,alias=True,z=6.),
case('B6',128,6,6,1,k=-.5),
case('E6',128,6,6,0,equal=True),
case('N0',128,6,0,0),
case('S1',4096,1,1,1),
case('S6',4096,6,6,6),
case('O6',16384,6,6,6),
case('V6',16384,6,6,6,mode='external'),
case('X1',100000,1,1,1),
case('X2_refuse',100000,2,0,0,refuse={'code':'C7_PAYLOAD_LIMIT','stage':'Run','phase':'AfterCount','kernels_started':0}),
]
def pipeline():
    m=4096
    coeff=lambda i:[2.,-1.,.5][i%3]
    sy=lambda i:computed(coeff(i)*raw_x(i))
    my=lambda i:computed(math.ldexp(sy(i),-6))
    cy=lambda i:computed(2.*my(i))
    # Reversed one-based raw COO triples; native CSC sorted, pointers/rows zero-based.
    triples=(x for i in reversed(range(m)) for x in (i+1,i+1,struct.unpack('<Q',struct.pack('<d',coeff(i)))[0]))
    return {'m':m,'COO_raw_triplets':idigest(triples),'COO_shape':[m,m],'COO_raw_count':m,'CSC_stored_entries':m,'CSC_backing_bytes':24*m+8,
            'CSC_col_ptr':idigest(range(m+1)),'CSC_row_idx':idigest(range(m)),'CSC_raw_values':digest(coeff(i) for i in range(m)),
            'producer_input_X':digest(raw_x(i) for i in range(m)),'producer_Y':digest(sy(i) for i in range(m)),
            'mixed_input_X_is_producer_Y':True,'mixed_Saved_same_handle':True,'mixed_Y':digest(my(i) for i in range(m)),'mixed_P':scalar(-.5),
            'mixed_price':planned_price(m,6,16*m+24),'mixed_receipt':counts(m,6,6,5,16*m+24),
            'consumer_N0_Y':digest(my(i) for i in range(m)),'consumer_N1_Y':digest(cy(i) for i in range(m)),'consumer_Initial_is_mixed_Y':True,'consumer_N0_Y_is_mixed_Y':True}
def manifest():
    return {'baseline':PARENT,'tape':RAW,'cases':CASES,'pipeline':pipeline(),
            'quote_only_optional':[planned_price(m,6,16*m+24) for m in (33259,33260)],
            'negative_controls':[
              {'case':'S6','override':'backing_bytes-1','code':'C7_BACKING_LIMIT','phase':'AfterCount','recover':True},
              {'case':'V6','override':'total_work-1','code':'C7_WORK_LIMIT','phase':'AfterCount','recover':True},
              {'case':'X1','override':'payload_bytes-1','code':'C7_PAYLOAD_LIMIT','phase':'AfterCount','recover':True},
              {'case':'O6','override':'cancel_true','code':'R_CANCELLED','phase':'Entry','recover':True},
              {'shape':[1,100001],'code':'R_A03B_SHAPE','stage':'Compile'},
              {'shape':[100000,2],'code':'R_A03B_SHAPE','stage':'Handle::dense'}],
            'timing_only':['R6_owned','O6']}

# Independent scorer adapter; preceding frozen public scale-oracle functions are
# copied verbatim except its standalone __main__ JSON Printer.
import argparse
class Evidence:
    def __init__(self,path):
        self.path=path
        self.rows={}
        self.files=set()
        with (path/'records.tsv').open(encoding='ascii',newline='') as f:
            assert f.readline().rstrip('\n\r')=='C7C_EVIDENCE_V1'
            for line in f:
                a=line.rstrip('\n\r').split('\t')
                assert len(a)==4,a
                case,tag,key,val=a
                group=self.rows.setdefault((case,tag),{})
                assert key not in group,(case,tag,key)
                group[key]=val
    def group(self,c,t):
        return self.rows.pop((c,t))
    def expect(self,c,t,expected):
        actual=self.group(c,t)
        want={str(k):str(v) for k,v in expected.items()}
        assert actual==want,(c,t,{k:(actual.get(k),want.get(k)) for k in actual.keys()|want.keys() if actual.get(k)!=want.get(k)})
    def word_stream(self,c,t,n,words,expected_hash=None):
        name=f'{c}.{t}.{n}.u64le'
        assert name not in self.files,name
        self.files.add(name)
        sha=hashlib.sha256()
        with (self.path/name).open('rb') as f:
            for i,w in enumerate(words):
                got=f.read(8); want=struct.pack('<Q',w)
                assert got==want,(c,t,n,i,got.hex(),want.hex())
                sha.update(got)
            assert not f.read(1),(c,t,n,'trailing bytes')
        if expected_hash:assert sha.hexdigest()==expected_hash,(c,t,n)
    def finish(self):
        assert not self.rows,sorted(self.rows)
        assert {p.name for p in self.path.iterdir()}==self.files|{'records.tsv'}
        print(f'C7C independent raw scorer passed: {len(self.files)} complete word files')
def bits(x):return struct.unpack('<Q',struct.pack('<d',x))[0]
def vals(n,func):return (bits(func(i)) for i in range(n))
def fwords(xs):return (bits(x) for x in xs)
def ident(name,m,l,ids,p):
    a=ids[(m,l)]
    assert p['request_id']==a['request_id']
    assert price_id(a['structure_id'],p['fields'])==a['price_id']
    return {'m':m,'max':l,'source_sha256':p['source_sha256'],'request_id':a['request_id'],'structure_id':a['structure_id'],'price_id':a['price_id']}
def plan_check(e,name,p,ids):
    i=ident(name,p['m'],p['L'],ids,p)
    e.expect(name,'PLAN',i);e.expect(name,'PRICE',p['fields']);e.expect(name,'QUOTE',p['job'])
    return i
def dense_meta(n,shape,cap,view=False,offset=0):
    return {f'{n}.{k}':v for k,v in {'rows':shape[0],'cols':shape[1],'stored':0,'backing':cap,'view':int(view),'kind':'dense','offset':offset,'words':shape[0]*shape[1]}.items()}
def sparse_meta(n,kind,m,stored,cap):
    return {f'{n}.{k}':v for k,v in {'rows':m,'cols':m,'stored':stored,'backing':cap,'view':0,'kind':kind}.items()}
def binding_spec(c,seed,output=False):
    m=c['m'];n=c['N'];k=c['K'];z=c['Z'];C=c.get('calls',0);v=c['mode']=='external'
    x=lambda i:seed(i)
    yw=lambda i:x(i) if C==0 else computed(math.ldexp(x(i),-C) if k==.5 else -math.ldexp(x(i),-1))
    pred=z if n==0 else computed(x(0) if not C else (math.ldexp(x(0),-(n-1)) if k==.5 else (-math.ldexp(x(0),-1) if n>1 else x(0))))
    # Values and descriptor triples, with lazy lane generators.
    def item(name,shape,cap,func,view=False,offset=0):
        return dense_meta(name,shape,cap,view,offset),vals(shape[0]*shape[1],func)
    d={'H':item('H',(1,m),8*m,h),'K':item('K',(1,1),8,lambda _:k),'Z':item('Z',(1,1),8,lambda _:z),'N':item('N',(1,1),8,lambda _:float(n))}
    if output:
        d['Saved']=item('Saved',(m,1),8*m*(1+v),x,v,8*m*v)
        ov=v and C==0
        d['X']=item('X',(m,1),8*m*(1+ov),yw,ov,8*m*ov)
        d['Y']=item('Y',(m,1),8*m*(1+ov),yw,ov,8*m*ov)
        d['P']=item('P',(1,1),8,lambda _:pred)
    else:
        d['X']=item('X',(m,1),8*m*(1+v),x,v,8*m*v)
        if v:d['Parent']=item('Parent',(m,2),16*m,lambda i:float(100+i%31) if i<m else x(i-m))
    return d
def snapshot_check(e,label,tag,d,hashes=None):
    meta={}
    for name,(attrs,words) in d.items():
        meta.update(attrs)
        expected_hash=hashes.get(name,{}).get('sha256_le_binary64') if hashes else None
        e.word_stream(label,tag,name,words,expected_hash)
    e.expect(label,tag,meta)
def alias_check(e,label,c):
    C=c['calls'];n=c['N'];shared=c['shared_nz']
    inp=['H','X','K','Z','N']
    a=[(f'in.{name}','Z' if name=='N' and shared else name,'Z' if name=='N' and shared else name) for name in inp]
    if c['mode']=='external':a.append(('parent.Parent','Parent','X'))
    for name in ['H','K','N','P','Saved','X','Y','Z']:
        group=('Z' if name=='N' and shared else
               'X' if name=='Saved' or (name in ('X','Y') and C==0) else
               'Y' if name in ('X','Y') else
               'Z' if name=='P' and n==0 else name)
        a.append((f'out.{name}',group,group))
    d={}
    for i,(aa,h1,b1) in enumerate(a):
        for bb,h2,b2 in a[i:]:
            d[f'{aa}:{bb}:same']=int(h1==h2)
            d[f'{aa}:{bb}:backing']=int(b1==b2)
    e.expect(label,'ALIAS',d)
def storage_fields(c):
    m,n,C=c['m'],c['N'],c['calls'];r=c['receipt']
    return {'cow_detaches':0,'cow_copied_bytes':0,'cow_written_bytes':0,'view_ops':0,'view_numeric_bytes_copied':0,
            'created_dense_buffers':n+C,'created_dense_capacity':r['generated_dense_bytes'],'plan_literal_refs':0,'plan_literal_capacity':0,
            'view_adapter_calls':0,'view_adapter_bytes':0,'gemm_calls':n+C,'gemm_work':r['gemm_work'],'gemm_borrowed_bytes':r['gemm_borrowed_bytes'],
            'gemm_input_copy_bytes':0,'gemm_scratch_heap_peak':0,'gemm_output_bytes':r['gemm_output_bytes'],'gemm_adopted_buffers':n+C,'gemm_coeff_sum':4*m*n+4*C}
def success(e,c,ids,seed=None):
    label=c['case']
    if seed is None:seed=lambda i:raw_x(i,c['equal_seed'])
    pi=plan_check(e,label,c['price'],ids)
    for tag in ('IN','AFTER'):
        snapshot_check(e,label,tag,binding_spec(c,seed),c.get('input'))
    snapshot_check(e,label,'OUT',binding_spec(c,seed,True),c.get('output'))
    alias_check(e,label,c)
    r=c['receipt']
    e.expect(label,'RECEIPT',{'schema':1,'request_id':pi['request_id'],'price_id':pi['price_id'],
        'census_cuts':r['cuts'],'census_candidates':r['candidates'],'census_references':r['references'],'ingress_unique_roots':r['ingress_unique_roots']})
    e.expect(label,'ACTUAL_QUOTE',c['price']['job'])
    e.expect(label,'PROGRESS',{**{k:r[k] for k in ('kernels','regions','latches','predicates','peak','final_live','edge_pairs','edges','max_depth','frame_copy_bytes','return_copy_bytes')},
                              'started':r['calls_started'],'returned':r['calls_completed']})
    e.expect(label,'STORAGE',storage_fields(c));e.expect(label,'STATUS',{'status':'passed'})
def diag(e,label,code,stage,phase='-'):
    fields={'code':code,'stage':stage,'phase':phase,'location':'-','block':'-','instruction':'-','occurrence':'-'}
    fields.update({k:0 for k in ('start','end','iteration','frame_call_id','frame_depth','entry_prefix','kernels_started','calls_started','calls_completed','latches','regions','predicates')})
    e.expect(label,'DIAG',fields)
def refusal_case(e,c,ids,label,code,phase,limit,recovery=None):
    plan_check(e,label,c['price'],ids)
    seed=lambda i:raw_x(i,c['equal_seed'])
    for tag in ('IN','AFTER'):snapshot_check(e,label,tag,binding_spec(c,seed),c.get('input'))
    e.expect(label,'LIMIT',limit);diag(e,label,code,'Run',phase)
    e.expect(label,'STATUS',{'status':'refused'})
    if recovery:e.expect(label,'RECOVERY',{'case':recovery})
def exact_limit(c):
    q=c['price']['job'];return {'resident_bytes':q['backing_bytes'],'work':q['total_work'],'payload_bytes':q['payload_bytes'],'response_bytes':q['response_bytes'],'cancel':0}
def sparse_pipeline(e,d,ids):
    p=d['pipeline'];m=p['m'];label='pipeline_sparse'
    cf=lambda i:[2.,-1.,.5][i%3]
    sy=lambda i:computed(cf(i)*raw_x(i))
    my=lambda i:computed(math.ldexp(sy(i),-6))
    rawhash=p['COO_raw_triplets']['sha256_le_u64']
    coo=lambda:(x for i in reversed(range(m)) for x in (i+1,i+1,bits(cf(i))))
    for tag in ('IN','AFTER'):
        e.expect(label,tag,{**sparse_meta('T','coo',m,m,24*m),**dense_meta('X',(m,1),8*m)})
        e.word_stream(label,tag,'T',coo(),rawhash)
        e.word_stream(label,tag,'X',vals(m,raw_x),p['producer_input_X']['sha256_le_binary64'])
    e.expect(label,'OUT',{**sparse_meta('T','coo',m,m,24*m),**dense_meta('X',(m,1),8*m),
        **sparse_meta('S','csc',m,m,p['CSC_backing_bytes']),**sparse_meta('Alias','csc',m,m,p['CSC_backing_bytes']),**dense_meta('Y',(m,1),8*m)})
    e.word_stream(label,'OUT','T',coo(),rawhash)
    e.word_stream(label,'OUT','X',vals(m,raw_x),p['producer_input_X']['sha256_le_binary64'])
    e.word_stream(label,'OUT','Y',vals(m,sy),p['producer_Y']['sha256_le_binary64'])
    e.word_stream(label,'OUT','S_ptr',range(m+1),p['CSC_col_ptr']['sha256_le_u64'])
    e.word_stream(label,'OUT','S_rows',range(m),p['CSC_row_idx']['sha256_le_u64'])
    e.word_stream(label,'OUT','S_values',vals(m,cf),p['CSC_raw_values']['sha256_le_binary64'])
    e.expect(label,'ALIAS',{'S_Alias':1,'T_ingress':1,'X_ingress':1})
    st=e.group(label,'STAGE')
    assert set(st)==set('kernels_started producer_peak_local_bytes predicate_evaluations cow_detaches cow_copied_bytes cow_written_bytes gemm_calls gemm_borrowed_bytes gemm_input_copy_bytes gemm_output_bytes gemm_scratch_heap_peak generated_dense_bytes executed_literal_bytes view_ops view_numeric_bytes_copied region_kernels taken_then'.split())
    # Existing separate sparse receipt fields: preserve full actual record, compare
    # known numerical/copy counters, don't confuse sparse local peak with mixed B.
    for k in ('predicate_evaluations','cow_detaches','cow_copied_bytes','cow_written_bytes','gemm_calls','gemm_borrowed_bytes','gemm_input_copy_bytes','gemm_output_bytes','gemm_scratch_heap_peak','executed_literal_bytes','view_ops','view_numeric_bytes_copied'):
        assert st[k]=='0',(label,k,st[k])
    assert int(st['kernels_started'])==2 and int(st['producer_peak_local_bytes'])>0
    assert st['region_kernels']=='0,0,0,0' and st['taken_then']=='-'
    # Legacy StageReceipt maps this field to the generic dense/COW StorageReceipt,
    # which does not record native sparse SpMV output. Verify omitted legacy counter,
    # true physical Y backing (OUT descriptor above), and native sparse trace peak.
    # T=24m, X=8m, CSC=24m+8, Y=8m; ordering scratch is dropped earlier.
    assert int(st['generated_dense_bytes'])==0
    assert int(st['producer_peak_local_bytes'])==64*m+8
    e.expect(label,'STATUS',{'status':'passed'})
    c={'case':'pipeline_mixed','m':m,'L':6,'N':6,'K':.5,'Z':0.,'calls':6,'mode':'owned','equal_seed':False,'shared_nz':False,'price':p['mixed_price'],'receipt':p['mixed_receipt']}
    success(e,c,ids,sy); e.expect('pipeline_mixed','HANDOFF',{'producer_Y_same':1})
    for n in (0,1):
        label=f'pipeline_repeat{n}'
        def item(name,shape,fn):
            return dense_meta(name,shape,8*shape[0]*shape[1]),vals(shape[0]*shape[1],fn)
        def inputs():return {'X':item('X',(m,1),my),'K':item('K',(1,1),lambda _:2.),'N':item('N',(1,1),lambda _:float(n))}
        for tag in ('IN','AFTER'):snapshot_check(e,label,tag,inputs())
        end=lambda i:computed(my(i)*(1 if n==0 else 2))
        out=inputs();out['Initial']=item('Initial',(m,1),my);out['X']=item('X',(m,1),end);out['Y']=item('Y',(m,1),end)
        snapshot_check(e,label,'OUT',out,{'Y':p[f'consumer_N{n}_Y']})
        e.expect(label,'ALIAS',{'Initial_ingress':1,'Y_X':1,'Y_ingress':int(n==0),'ingress_producer':1})
        r=e.group(label,'REPEAT')
        assert set(r)==set('ingress_unique_capacity_bytes plan_literal_bytes pre_potential_generated_bytes body_potential_generated_bytes_per_iteration post_potential_generated_bytes combined_backing_bound host_binding_work_bound pin_binding_work_bound count_control_work iteration_control_work pre_boundary_work body_boundary_work post_boundary_work pre_region_work body_region_work post_region_work combined_work_bound pre_region_payload body_region_payload post_region_payload combined_payload_bound response_bound_bytes max_iterations iterations_requested iterations_completed pre_kernels post_kernels total_kernels final_live_numeric_backing_bytes accounted_numeric_backing_peak_bytes generated_dense_buffers generated_dense_bytes plan_literal_refs executed_literal_bytes cow_detaches cow_copied_bytes cow_written_bytes gemm_calls gemm_work gemm_borrowed_bytes gemm_input_copy_bytes gemm_output_bytes gemm_scratch_heap_peak view_ops view_numeric_bytes_copied body_kernels region_peak_numeric_backing_bytes after_region_numeric_backing_bytes'.split())
        expected={'ingress_unique_capacity_bytes':8*m+16,'plan_literal_bytes':0,'pre_potential_generated_bytes':0,'body_potential_generated_bytes_per_iteration':8*m,'post_potential_generated_bytes':0,'combined_backing_bound':16*m+16,'pin_binding_work_bound':0,'response_bound_bytes':0,'max_iterations':1,'iterations_requested':n,'iterations_completed':n,'pre_kernels':0,'post_kernels':0,'total_kernels':n,'final_live_numeric_backing_bytes':8*m+16+8*m*n,'accounted_numeric_backing_peak_bytes':8*m+16+8*m*n,'generated_dense_buffers':n,'generated_dense_bytes':8*m*n,'plan_literal_refs':0,'executed_literal_bytes':0,'cow_detaches':0,'cow_copied_bytes':0,'cow_written_bytes':0,'gemm_calls':n,'gemm_work':(4*m+1)*n,'gemm_borrowed_bytes':8*(m+1)*n,'gemm_input_copy_bytes':0,'gemm_output_bytes':8*m*n,'gemm_scratch_heap_peak':0,'view_ops':0,'view_numeric_bytes_copied':0}
        for k,v in expected.items():assert int(r[k])==v,(label,k,r[k],v)
        assert r['body_kernels']==('1' if n else '')
        for k in ('region_peak_numeric_backing_bytes','after_region_numeric_backing_bytes'):
            actual=[int(x) for x in r[k].split(',')]
            assert len(actual)==2+n and actual[-1]==expected['final_live_numeric_backing_bytes']
        e.expect(label,'STATUS',{'status':'passed'})
def score(path,tier,ids):
    d=manifest();c={v['case']:v for v in d['cases']};e=Evidence(path)
    if tier=='core':
        for name in ('Z0','R6_owned','R6_shared','B6','E6','N0','S1','S6','O6','V6'):success(e,c[name],ids)
        for name,short,code,key,phase in [('S6','S6_short','C7_BACKING_LIMIT','resident_bytes','AfterCount'),('V6','V6_short','C7_WORK_LIMIT','work','AfterCount'),('O6','O6_cancel','R_CANCELLED','cancel','Entry')]:
            l=exact_limit(c[name]);l[key]+=1 if key=='cancel' else -1
            refusal_case(e,c[name],ids,short,code,phase,l,name)
        sparse_pipeline(e,d,ids)
    else:
        success(e,c['X1'],ids)
        l=exact_limit(c['X1']);l['payload_bytes']-=1
        refusal_case(e,c['X1'],ids,'X1_short','C7_PAYLOAD_LIMIT','AfterCount',l,'X1')
        refusal_case(e,c['X2_refuse'],ids,'X2_refuse','C7_PAYLOAD_LIMIT','AfterCount',{'resident_bytes':8*1024*1024,'work':200000000,'payload_bytes':16*1024*1024,'response_bytes':2*1024*1024,'cancel':0})
        for q in d['quote_only_optional']:
            label=f"Q{q['m']}";plan_check(e,label,q,ids);e.expect(label,'STATUS',{'status':'quote-only'})
        diag(e,'Shape_declared','R_A03B_SHAPE','Compile')
        e.expect('Shape_declared','STATUS',{'status':'refused'})
        e.expect('Shape_backing','HOST_DIAG',{'code':'R_A03B_SHAPE','stage':'preflight','case':0,'kernels_started':0,'start':0,'end':0,'api':'Handle::dense'})
        e.expect('Shape_backing','STATUS',{'status':'refused'})
    e.expect('CHECK','STATUS',{'status':tier});e.finish()

def score_timing(path,ids):
    from fractions import Fraction
    e=Evidence(path);key_order=list(e.rows)
    meta=e.group('BENCH','META')
    assert meta['workload'] in ('m128','m16384')
    m=int(meta['workload'][1:])
    label='R6_owned' if m==128 else 'O6'
    c=next(x for x in manifest()['cases'] if x['case']==label)
    plan_check(e,'BENCH',c['price'],ids)
    seed=0xC7C20261228
    assert int(meta['seed'])==seed and int(meta['pairs'])==31
    assert set(meta)==set('workload seed pairs pilot_A_median_ns pilot_B_median_ns N pilot_precision final_A_median_ns final_B_median_ns final_precision'.split())
    sequence=[('BENCH','PLAN'),('BENCH','PRICE'),('BENCH','QUOTE'),('BENCH','META')]
    def warm(phase,i,arm,n):
        k=f'{phase}_{i:02}_{arm}';sequence.append((k,'WARMUP'))
        e.expect(k,'WARMUP',{'phase':phase,'pair':i,'arm':arm,'N':n,'elapsed_ns':'-'})
    def sample(phase,i,arm,n):
        k=f'{phase}_{i:02}_{arm}';sequence.append((k,'TIME'))
        r=e.group(k,'TIME')
        assert set(r)==set('phase pair arm N plan_ns execute_ns operation_ns drop_ns elapsed_ns'.split())
        assert (r['phase'],int(r['pair']),r['arm'],int(r['N']))==(phase,i,arm,n)
        p,x,op,drop,total=(int(r[k]) for k in ('plan_ns','execute_ns','operation_ns','drop_ns','elapsed_ns'))
        assert all(v>=0 for v in (p,x,op,drop,total))
        assert op==p+x and total==op+drop
        if phase=='compile':assert x==0
        return total,p,x,drop
    def ordered(phase,i,ab):
        k=f'{phase}_{i:02}';sequence.append((k,'ORDER'))
        order='AB' if ab else 'BA';e.expect(k,'ORDER',{'order':order});return order
    def xnext(x):
        mask=(1<<64)-1
        x=(x^(x<<13))&mask;x=(x^(x>>7))&mask;x=(x^(x<<17))&mask
        return x
    for i in range(5):
        for a in 'AB':warm('prewarm',i,a,1)
    pilot={a:[] for a in 'AB'}
    for i in range(5):
        for a in ordered('pilot',i,i%2==0):pilot[a].append(sample('pilot',i,a,8))
    med=lambda xs:sorted(xs)[len(xs)//2]
    pm={a:med([s[0] for s in pilot[a]]) for a in 'AB'};fast=min(pm.values())
    assert int(meta['pilot_A_median_ns'])==pm['A'] and int(meta['pilot_B_median_ns'])==pm['B']
    N=512 if fast==0 else min(512,max(1,(1_200_000_000+fast-1)//fast))
    pi=fast>0 and fast*512>=20_000_000*8
    assert int(meta['N'])==N and int(meta['pilot_precision'])==int(pi)
    for i in range(5):
        for a in ordered('warm',i,i%2==0):warm('warm',i,a,N)
    order=[True]*16+[False]*15;state=seed
    for i in range(30,0,-1):
        state=xnext(state);j=state%(i+1);order[i],order[j]=order[j],order[i]
    assert ['AB' if x else 'BA' for x in order]=='AB AB BA AB AB BA BA BA AB BA AB AB BA BA BA AB BA BA BA BA AB BA BA BA AB AB AB AB AB AB AB'.split()
    paired=[]
    for i,ab in enumerate(order):
        actual={}
        for a in ordered('measure',i,ab):actual[a]=sample('measure',i,a,N)
        paired.append(actual)
    compile=[sample('compile',i,'A',1) for i in range(31)]
    aa=[p['A'][0] for p in paired];bb=[p['B'][0] for p in paired]
    ma,mb=med(aa),med(bb)
    fp=min(ma,mb)>=20_000_000
    assert (int(meta['final_A_median_ns']),int(meta['final_B_median_ns']),int(meta['final_precision']))==(ma,mb,int(fp))
    e.expect('BENCH','STATUS',{'status':'raw-complete'});sequence.append(('BENCH','STATUS'))
    assert key_order==sequence,(key_order,sequence)
    e.finish()
    p95a=Fraction(sorted(aa)[29],N);p95b=Fraction(sorted(bb)[29],N)
    precision=pi and fp and all(x>0 for x in aa+bb)
    ratios=[] if any(x==0 for x in bb) else [Fraction(a,b) for a,b in zip(aa,bb)]
    if ratios:
        primary=med(ratios)
        state=seed^0x9E3779B97F4A7C15
        res=[]
        for _ in range(10000):
            draw=[]
            for _ in range(31):
                state=xnext(state);draw.append(ratios[state%31])
            res.append(med(draw))
        res.sort();lower,upper=res[249],res[9749]
    else:primary=lower=upper=None
    ok=bool(precision and primary is not None and primary>=Fraction(103,100) and lower>=Fraction(103,100) and p95b<=Fraction(105,100)*p95a)
    def exact(x):return None if x is None else str(x)
    def decimal(x):return None if x is None else float(x)
    out={'schema':'C7C_TIMING_SCORE_V1','workload':meta['workload'],'N':N,'pairs':31,'precision':precision,
         'paired_median_A_over_B':exact(primary),'paired_median_decimal':decimal(primary),
         'bootstrap95_lower':exact(lower),'bootstrap95_lower_decimal':decimal(lower),
         'bootstrap95_upper':exact(upper),'bootstrap95_upper_decimal':decimal(upper),
         'A_p95_batch_normalized_ns':exact(p95a),'B_p95_batch_normalized_ns':exact(p95b),
         'A_median_batch_normalized_ns':exact(Fraction(ma,N)),'B_median_batch_normalized_ns':exact(Fraction(mb,N)),
         'compile_only_median_ns':med([s[0] for s in compile]),
         'compile_only_median_plan_ns':med([s[1] for s in compile]),
         'compile_only_median_drop_ns':med([s[3] for s in compile]),
         'claim':'GO_COMPILE_REUSE_ONLY' if ok else 'HOLD_TIMING_CLAIM',
         'scope':'paired same binary compile amortization; not MATLAB benchmark or per-request p95'}
    print(json.dumps(out,sort_keys=True))

if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('tier',choices=('core','boundary','timing'))
    ap.add_argument('evidence',type=Path)
    ns=ap.parse_args()
    raw=json.loads(Path(__file__).with_name('runtime-mixed-scale-ids-v1.json').read_text(encoding='ascii'))
    assert raw['baseline']==PARENT
    ids={(i['m'],i['L']):i for i in raw['verified']}
    assert len(ids)==9
    if ns.tier=="timing": score_timing(ns.evidence,ids)
    else: score(ns.evidence,ns.tier,ids)
