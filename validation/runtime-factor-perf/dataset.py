#!/usr/bin/env python3
"""A04-01b public performance inputs and independent binary64/receipt oracle.
Pure synthetic input, no product call or result read. Run before measurement.
Default --dry-run prints manifest; --out creates a fresh immutable dataset tree.
"""
import argparse, hashlib, json, math, struct, sys
from pathlib import Path
from fractions import Fraction as F

MASK=(1<<64)-1
SEED=0x4E565F4130343031
WORKLOADS=((32,1),(128,8),(256,16)) # n32p4 deliberately omitted, no post-hoc addition
assert sys.float_info.radix==2 and sys.float_info.mant_dig==53
def next64(x):
    x^=(x<<13)&MASK; x^=x>>7; x^=(x<<17)&MASK
    return x&MASK
def raw(xs):return b''.join(struct.pack('<d',x) for x in xs)
def u64s(xs):return b''.join(struct.pack('<Q',x) for x in xs)
def sha(b):return hashlib.sha256(b).hexdigest()
def rational(x):return [x.numerator,x.denominator]
def ceil(a,b):return (a+b-1)//b

def generate(n,p):
    # Q is strictly row diagonally dominant; cyclic row permutation P Q.
    x=SEED^(n<<32)^p
    q=[[0]*n for _ in range(n)]
    for j in range(n):
        for i in range(n):
            if i==j:q[i][j]=8192+128*(i%7)
            else:
                x=next64(x);q[i][j]=(x%31)-15
    a=q[1:]+q[:1]
    xi=[[((17*i+13*j+5)%63)-31 for i in range(n)] for j in range(p)]
    bi=[[sum(a[i][k]*xi[j][k] for k in range(n)) for i in range(n)] for j in range(p)]
    assert all(abs(z)<2**53 for col in bi for z in col)
    ar=[a[i][j]/4096 for j in range(n) for i in range(n)]
    br=[z/32768 for col in bi for z in col]
    xr=[z/8 for col in xi for z in col]
    # Independent explicit scalar binary64 algorithm. Every operation is a
    # distinct Python float op (no FMA or NumPy); exact rational residual
    # and known solution below independently check mathematical quality.
    scale=max(map(abs,ar));eps=16*2**-52*n
    rows=[[v/4096/scale for v in row] for row in a]
    piv=[];swaps=0
    for k in range(n):
        z=k
        for i in range(k+1,n):
            if abs(rows[i][k])>abs(rows[z][k]):z=i
        assert abs(rows[z][k])>eps
        if z!=k:
            for j in range(k,n):rows[k][j],rows[z][j]=rows[z][j],rows[k][j]
            swaps+=n-k
        piv.append(z)
        assert all(math.isfinite(v) and abs(v)*eps<1 for v in rows[k][k:])
        for i in range(k+1,n):
            m=rows[i][k]/rows[k][k];assert math.isfinite(m);rows[i][k]=m
            for j in range(k+1,n):
                term=m*rows[k][j]
                v=rows[i][j]-term
                assert math.isfinite(term) and math.isfinite(v) and abs(v)*eps<1
                rows[i][j]=v
    sol=[]
    for col in bi:
        b=[v/32768/scale for v in col]
        for k,z in enumerate(piv):
            if z!=k:b[k],b[z]=b[z],b[k]
            for i in range(k+1,n):
                m=rows[i][k]*b[k]
                b[i]=b[i]-m
                assert math.isfinite(b[i])
        for i in range(n-1,-1,-1):
            z=-0.0
            for k in range(i+1,n):
                term=rows[i][k]*b[k]; z=z+term
                assert math.isfinite(term) and math.isfinite(z)
            numerator=b[i]-z; b[i]=numerator/rows[i][i]
            assert math.isfinite(b[i])
        sol.extend(b)
    # Exact residual with integer common denominator for decoded f64 words.
    delta=F(min(abs(q[i][i])-sum(abs(q[i][k]) for k in range(n) if k!=i) for i in range(n)),4096)
    anorm=F(max(sum(map(abs,row)) for row in a),4096)
    assert delta>0
    kappa=anorm/delta
    eta_cap=F(64*n,1<<52)
    forward_cap=F(128*n,1<<52)*kappa
    residual_rows=[]
    for j in range(p):
        xhat=sol[j*n:(j+1)*n]
        ratios=[v.as_integer_ratio() for v in xhat]
        D=max(d for _,d in ratios)
        wide=[v*(D//d) for v,d in ratios]
        residual=max(abs(F(sum(a[i][k]*wide[k] for k in range(n)),4096*D)-F(bi[j][i],32768)) for i in range(n))
        xnorm=max(abs(F(v,d)) for v,d in ratios)
        bnorm=F(max(map(abs,bi[j])),32768)
        known_norm=F(max(map(abs,xi[j])),8)
        err=max(abs(F(v,d)-F(w,8)) for (v,d),w in zip(ratios,xi[j]))
        denominator=anorm*xnorm+bnorm
        eta=residual/denominator if denominator else F(0) if not residual else None
        forward=err/max(F(1),known_norm)
        assert eta is not None and eta<=eta_cap and forward<=forward_cap and err<=residual/delta
        residual_rows.append(dict(col=j,eta=rational(eta),forward=rational(forward),absolute_residual=rational(residual),absolute_forward=rational(err)))
    files={'a.f64le':raw(ar),'b.f64le':raw(br),'x-known.f64le':raw(xr),'x-ordinary.f64le':raw(sol),'lu-packed.f64le':raw([v for row in rows for v in row]),'pivot.u64le':u64s(piv)}
    source_digest=sha(b'NV-A04-A-F64-v1\0'+u64s([n])+files['a.f64le'])
    factor_digest=sha(b'NV-A04-LU-PP-Ord-v1\0'+u64s([n])+raw([scale])+bytes.fromhex(source_digest)+files['pivot.u64le']+files['lu-packed.f64le'])
    nn=n*n; tr=n*(n-1)//2; sq=n*(n-1)*(2*n-1)//6
    sb=8*nn; pb=8*n; shb=24+sb; fhb=68+pb+sb
    fact=dict(n=n,source_retained_full_bytes=sb,packed_bytes=sb,pivot_bytes=pb,resident_bytes=2*sb+pb,payload_bytes=2*sb+pb+1536,response_bytes=0,
        physical_scan=nn,scale=2*nn,normalize_pack=5*nn,pivot_select_record=3*tr+4*n,active_swap_max=3*(tr+n),multiplier=5*tr,coefficient_update=5*sq,growth_guard=tr+n+sq,signed_affine_address=16*nn,metadata=1024,
        source_hash=shb+64*ceil(shb+9,64),factor_hash=fhb+64*ceil(fhb+9,64),source_hash_bytes=shb,factor_hash_bytes=fhb,source_hash_blocks=ceil(shb+9,64),factor_hash_blocks=ceil(fhb+9,64),poll=3+4*n+tr+ceil(nn,256))
    fact['work']=sum(fact[k] for k in ['physical_scan','scale','normalize_pack','pivot_select_record','active_swap_max','multiplier','coefficient_update','growth_guard','signed_affine_address','metadata','source_hash','factor_hash','poll'])
    fc=dict(full_source_scan_words=nn,source_visible_scale_words=nn,normalization_attempts=nn,normalized_coefficients=nn,pivot_search_comparisons=tr,pivots_completed=n,pivot_active_growth_checks=tr+n,pivot_suffix_swaps=swaps,multiplier_divisions=tr,coefficient_products=sq,coefficient_subtractions=sq,coefficient_growth_checks=sq,affine_reads=2*nn,polls=fact['poll'],source_hash_bytes=shb,factor_hash_bytes=fhb,packed_capacity_bytes=sb,pivot_capacity_bytes=pb)
    def solve_price(cols):
        np=n*cols;qp=tr*cols;ob=8*np
        s=dict(n=n,p=cols,source_retained_full_bytes=sb,packed_bytes=sb,pivot_bytes=pb,rhs_owner_shared_with_retained_a=False,rhs_full_bytes=ob,rhs_additional_resident_bytes=ob,output_bytes=ob,resident_bytes=2*sb+pb+2*ob,payload_bytes=2*sb+pb+2*ob+1536,response_bytes=0,
        physical_scan=np,normalize=5*np,swap_max=3*np,forward=5*qp,back_terms=4*qp,back_cell=5*np,output_adopt_finite_scan=np,affine_address=8*np,metadata=1536,poll=4+cols+2*np+ceil(np,256))
        s['work']=sum(s[k] for k in ['physical_scan','normalize','swap_max','forward','back_terms','back_cell','output_adopt_finite_scan','affine_address','metadata','poll'])
        sc=dict(full_rhs_scan_words=np,rhs_normalization_attempts=np,normalized_rhs_words=np,forward_pivots_completed=np,forward_row_swaps=cols*sum(k!=z for k,z in enumerate(piv)),forward_products=qp,forward_subtractions=qp,back_products=qp,back_adds=qp,back_numerator_subtractions=np,back_divisions=np,back_rows_completed=np,affine_reads=np,polls=s['poll'],output_capacity_bytes=ob,output_adopt_finite_scan=np,output_adoptions=1)
        return s,sc
    s1,c1=solve_price(1); sm,cm=solve_price(p)
    for v in (fact,s1,sm):
        assert v['work']<=40_000_000 and v['resident_bytes']<=8*1024*1024 and v['payload_bytes']<=16*1024*1024 and v['response_bytes']==0
    label=f'n{n}-p{p}'
    meta=dict(schema=1,label=label,n=n,p=p,algorithm='dense-lu-pp-suffix-v1',profile='ordinary-f64-v1',input_seed=f'{SEED^(n<<32)^p:016x}',source_digest=source_digest,factor_digest=factor_digest,scale_bits=raw([scale]).hex(),eps_bits=raw([eps]).hex(),pivots=piv,files={k:dict(bytes=len(v),sha256=sha(v))for k,v in files.items()},factor_quote=fact,factor_counts=fc,single_quote=s1,single_counts=c1,multi_quote=sm,multi_counts=cm,delta=rational(delta),anorm=rational(anorm),kappa_bound=rational(kappa),eta_cap=rational(eta_cap),forward_cap=rational(forward_cap),independent_reference_residuals=residual_rows)
    # Stable scalar TSV for Rust harness to validate fields without adding a
    # third-party JSON parser: exact same source as independent JSON manifest.
    lines=[]
    for k in ('n','p','algorithm','profile','source_digest','factor_digest','scale_bits','eps_bits'):
        lines.append(f'{k}\t{meta[k]}')
    for k,v in meta['files'].items():lines.append(f'sha.{k}\t{v["sha256"]}')
    for k in ('factor_quote','factor_counts','single_quote','single_counts','multi_quote','multi_counts'):
        for f,v in meta[k].items():
            lines.append(f'{k}.{f}\t{int(v)}')
    files['contract.tsv']=('\n'.join(lines)+'\n').encode()
    meta['contract_tsv_sha256']=sha(files['contract.tsv'])
    files['manifest.json']=(json.dumps(meta,sort_keys=True,indent=2)+'\n').encode()
    return meta,files

def main():
    p=argparse.ArgumentParser()
    p.add_argument('--out',type=Path)
    opts=p.parse_args()
    if opts.out:opts.out.mkdir(exist_ok=False,parents=True)
    index=[]
    for n,k in WORKLOADS:
        meta,files=generate(n,k)
        label=meta['label']
        if opts.out:
            d=opts.out/label;d.mkdir()
            for name,data in files.items():(d/name).write_bytes(data)
        index.append(dict(label=label,manifest_sha256=sha(files['manifest.json']),contract_tsv_sha256=meta['contract_tsv_sha256'],source_digest=meta['source_digest'],factor_digest=meta['factor_digest'],ordinary_sha256=meta['files']['x-ordinary.f64le']['sha256'],quote_work=[meta['factor_quote']['work'],meta['single_quote']['work'],meta['multi_quote']['work']],peak_bytes=[meta['factor_quote']['resident_bytes'],meta['single_quote']['resident_bytes'],meta['multi_quote']['resident_bytes']],pivot_count=sum(i!=z for i,z in enumerate(meta['pivots'])),files=meta['files']))
    result=dict(schema=1,description='Independent frozen public binary64 synthetic factor-reuse timing fixtures; no product results',workloads=index)
    summary=(json.dumps(result,sort_keys=True,indent=2)+'\n').encode()
    if opts.out:(opts.out/'index.json').write_bytes(summary)
    print(summary.decode(),end='')
if __name__=='__main__':main()
