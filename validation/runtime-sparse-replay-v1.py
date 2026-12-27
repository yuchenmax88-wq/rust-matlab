#!/usr/bin/env python3
import argparse,hashlib,json,struct,subprocess
from pathlib import Path
NAMES=('coo','x','csc_ptr','csc_row','csc_values','order','y')
def sha(data): return hashlib.sha256(data).hexdigest()
def check(ok,label):
    if not ok: raise ValueError(str(label))
def budget(m,n,k,source_len):
    u=min(k,m*n); B=24*k+8*n+8*(n+1)+16*u+4*k+16*m
    W=1000000+32*source_len+2*(32*(k+1)*(k.bit_length()+1)+32*(k+1)+24*(m+n+1)+64*(u+1))+4*(40+24*k+8*n)
    R=19*m+16384+(128*(n+1+u) if m<=32 and n<=32 else 0)
    return B,W,R
def run(exe,src,a,b,emit,limit,out,tag,code):
    p=subprocess.run([exe,'runtime-experimental','--profile','ordinary-f64-v1',src,'--result','Y','--plan','sparse-replay-v1','--input',a,'--input',b,'--emit-case',str(emit),'--sparse-bytes',str(limit)],capture_output=True,timeout=90)
    (out/(tag+'.json')).write_bytes(p.stdout);(out/(tag+'.stderr')).write_bytes(p.stderr);(out/(tag+'.exit')).write_text(str(p.returncode)+'\n')
    check(p.returncode==code and not p.stderr and len(p.stdout.splitlines())==1,tag)
    return json.loads(p.stdout)
def validate(doc,pair,emit,source_len,digest,limit):
    m,n=pair[0]['shape'];k=pair[0]['raw_count'];u=min(k,m*n);B,W,R=budget(m,n,k,source_len)
    check(doc['status']=='computed' and doc['scope']=='sparse-runtime-experimental' and doc['plan_version']==6 and doc['plan']=='sparse-replay-v1' and doc['profile']=='ordinary-f64-v1' and doc['compile_count']==1 and doc['execute_count']==2 and doc['source_sha256']==digest and doc['emit_case']==emit and len(doc['cases'])==2,'plan identity')
    top=doc['receipt'];check((top['sparse_backing_bound'],top['estimated_work'],top['response_bound_bytes'],top['estimated_payload'],top['sparse_bytes_limit'],top['kernels_started'])==(B,W,R,B+R,limit,4),'budget')
    check(0<top['response_capacity_bytes']<=R and W<=200000000 and B<=limit,'response')
    peaks=[];caps=dict(zip(NAMES,(24*k,8*n,8*(n+1),8*u,8*u,4*k,8*m)))
    for i,(want,got) in enumerate(zip(pair,doc['cases']),1):
        check(got['case']==i and got['plan_id']==doc['plan_id'],'replay')
        for key in want:
            if key not in ('name','y_bits'): check(got[key]==want[key],(want['name'],key))
        r=got['receipt']
        for key,val in caps.items(): check(r[key+'_capacity_bytes']==val,('capacity',key))
        check((r['constructor_calls'],r['apply_calls'],r['csr_adapter_builds'],r['dense_square_allocations'],r['product_terms'],r['validated_triplets'],r['validated_ptr_words'],r['validated_row_words'],r['validated_value_words'],r['validated_x_words'],r['kernels_started'])==(1,1,0,0,want['nnz'],k,n+1,want['nnz'],want['nnz'],n,2),'actual work')
        check(r['sort_comparisons']<=4*(k+1)*(k.bit_length()+1),'sort')
        held=8*m if i==2 and emit==1 else 0;check(r['retained_selected_input_bytes']==held,'held')
        live=peak=held;active=set();seen=set()
        for e in r['allocation_trace']:
            name=e['buffer'];check(e['capacity_bytes']==caps[name],'capacity trace')
            if e['event']=='reserve':
                check(name not in active and name not in seen,'duplicate reserve');seen.add(name);active.add(name);live+=caps[name]
            elif e['event']=='release':
                check(name in active,'release');active.remove(name);live-=caps[name]
            else: raise ValueError('event')
            check(live==e['live_after_bytes'] and live<=B,'live');peak=max(peak,live)
        check(active==({'y'} if i==emit else set()) and seen==set(NAMES),'trace liveness')
        check(r['actual_numeric_backing_peak_bytes']==peak,'trace peak')
        check(r['largest_individual_numeric_capacity_bytes']==max(caps.values()) and r['largest_dense_request_elements']==max(m,n),'largest requests');peaks.append(peak)
    check(top['actual_numeric_backing_peak_bytes']==max(peaks),'global peak')
    res=doc['result'];want=pair[emit-1]
    check(res['case']==emit and res['shape']==[m,1] and res['dtype']=='f64' and res['name']=='Y' and res['order']=='column-major','result metadata')
    words=want['y_bits']
    check(res['bits']==words,'all result words');check(sha(b''.join(bytes.fromhex(x)[::-1] for x in res['bits']))==want['y_le64_sha256']==res['raw_le_sha256'],'output hash')
def main():
    p=argparse.ArgumentParser();p.add_argument('exe',type=Path);p.add_argument('fixture_dir',type=Path);p.add_argument('out',type=Path);args=p.parse_args()
    root=args.fixture_dir;out=args.out;out.mkdir(parents=True,exist_ok=False)
    manifest={x['name']:x for x in json.loads((root/'public-expected.json').read_text())};negatives=json.loads((root/'public-negative.json').read_text())
    src=root/'sparse-plan.rscript';source=src.read_bytes();h=sha(source)
    for group in ['B','rect','round','diag100k','empty']:
        pair=[manifest[group+'-1'],manifest[group+'-2']];m,n=pair[0]['shape'];k=pair[0]['raw_count'];B,_,_=budget(m,n,k,len(source))
        a,b=[root/(x['name']+'.nvcoo') for x in pair]
        for path,w in zip((a,b),pair):
            raw=path.read_bytes(); check(sha(raw)==w['input_sha256'],path.name)
            if 'y_bits' not in w:
                # Only the pre-registered identity diagonal is allowed to derive all output words from X.
                check(group=='diag100k' and m==n==k==100000,'missing explicit oracle words')
                records=struct.iter_unpack('<QQQ',raw[40:40+24*k])
                seen=set()
                for row,col,value in records:
                    check(row==col and 1<=row<=m and row not in seen and value==0x3ff0000000000000,'identity matrix')
                    seen.add(row)
                check(len(seen)==m,'identity coverage')
                words=[f'{v[0]:016x}' for v in struct.iter_unpack('<Q',raw[40+24*k:])]
                check(len(words)==m and sha(raw[40+24*k:])==w['y_le64_sha256'],'identity expected digest')
                w['y_bits']=words
        ids=[]
        for emit in (1,2):
            doc=run(args.exe,src,a,b,emit,B,out,f'{group}-{emit}',0);validate(doc,pair,emit,len(source),h,B);ids.append(doc['plan_id'])
            doc['result']['bits'][0]='ffffffffffffffff'
            try: validate(doc,pair,emit,len(source),h,B)
            except ValueError: pass
            else: raise ValueError('corrupt oracle accepted')
        check(ids[0]==ids[1],'plan stable across emit choices')
        bad=run(args.exe,src,a,b,1,B-1,out,group+'-short',2);check(bad['code']=='R_A02_BACKING_LIMIT' and bad['kernels_started']==0 and 'cases' not in bad,'short pre-admission')
        print(group,B,'2 successful pair runs + one-short refusal',flush=True)
    codes={'header':{'badmagic':'R_A02_INPUT_MAGIC','axis0':'R_A02_INPUT_SHAPE','axis-over':'R_A02_INPUT_SHAPE','count-over':'R_A02_INPUT_COUNT','count-wrap':'R_A02_INPUT_COUNT','x-count':'R_A02_INPUT_SHAPE'},'length':{'truncated':'R_A02_INPUT_LENGTH','trailing':'R_A02_INPUT_LENGTH'},'validation':{'row0':'R_A02_TRIPLET_INDEX','row-over':'R_A02_TRIPLET_INDEX','col-over':'R_A02_TRIPLET_INDEX','nan':'R_A02_NONFINITE_INPUT','inf-x':'R_A02_NONFINITE_INPUT'},'assemble':{'duplicate-overflow':'R_A02_DUPLICATE_OVERFLOW'},'apply':{'product-overflow':'R_A02_SPMV_OVERFLOW'},'rebind':{'stale-shape':'R_A02_REBIND_SIGNATURE'}}
    for name,w in negatives.items():
        path=root/(name+'.nvcoo');check(sha(path.read_bytes())==w['sha256'],name);doc=run(args.exe,src,root/'B-1.nvcoo',path,1,8388608,out,name,2);stage=w['expected_stage'];k={'header':0,'length':0,'validation':2,'assemble':3,'apply':4,'rebind':0}[stage]
        check((doc['stage'],doc['code'],doc['case'],doc['kernels_started'],doc['case_kernels_started'])==(stage,codes[stage][name],2,k,max(0,k-2)),(name,doc));check('cases' not in doc and 'result' not in doc,name)
        if stage in ('assemble','apply'):check((doc['start'],doc['end'])==((2,19) if stage=='assemble' else (30,43)),doc)
        print(name,doc['code'],doc['input_offset'],k,flush=True)
    print('PASS: frozen public pairs/words/receipts/limits and all 16 negative prefixes')
if __name__=='__main__':main()
