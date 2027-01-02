import json
from pathlib import Path
P=Path(__file__).parent
cs=json.loads((P/'cod-reference.json').read_text())
header=r'''//! Independently generated exact IEEE/Fraction COD direct API verification.
//! The reference was frozen before implementation; actual Rust engine only.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
fn raw(a: &[f64]) -> Vec<u64> { a.iter().map(|v| v.to_bits()).collect() }
fn hex(a: &[u8]) -> String { a.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join("") }
fn from_raw(a: &[u64]) -> Vec<f64> { a.iter().copied().map(f64::from_bits).collect() }
fn repeat_columns(a: &[u64], m: usize) -> Vec<f64> {
    a.chunks_exact(4).flat_map(|col| (0..m).map(move |i| f64::from_bits(col[i%4]))).collect()
}
fn context() -> (ResourceContextV1, ResourceLimitsV1) {
    let l=ResourceLimitsV1{resident_bytes:64_000_000,work_credits:2_000_000_000,payload_bytes:32768,disk_bytes:0,workers:1};
    (create_resource_context_v1(ResourceRequestV1::ExplicitV1(l),LedgerSlotsV1{jobs:1,owners:24,pins:16,reservations:4,metadata_bytes:u64::MAX},&NO).unwrap(),l)
}
'''
def words(ws):return '&['+','.join('0x'+x for x in ws)+']'
def nums(ws):return '['+','.join(str(x)for x in ws)+']'
def scal(s):return '0x'+s
def check_counts(actual,counts,skip=()):
    return '\n'.join(f'assert_eq!({actual}.{k}, {v}, "{k}");'for k,v in counts.items()if k not in skip and k!='forward_rows_completed')
def factor_check(c):
    pf=c['primary'];sf=c['secondary'];e=c['secondary_exact'];m,n=pf['shape'];r=pf['numerical_rank']
    out=[
      f'assert_eq!(fd.rank.numerical_rank,{r});',
      f'assert_eq!(hex(&fd.common.factor_digest),"{pf["factor_digest"]}");',
      f'assert_eq!(hex(&fd.common.source_digest),"{pf["source_digest"]}");',
      f'assert_eq!(cr.reserved_work,{e["work"]});',
      f'assert_eq!(after.work_spent-before.work_spent,{e["work"]});',
      'assert_eq!(cr.descriptor, cd);',
      'assert_eq!(cd.primary,fd);',
      f'assert_eq!(cr.view_counts.stored_reads,{e["stored"]});',
      f'assert_eq!(cr.view_counts.implicit_zero_reads,{e["implicit"]});',
      f'assert_eq!(after.allocator_attempts-before.allocator_attempts,{3 if r else 0});',
      f'assert_eq!(after.live_owners-before.live_owners,{3 if r else 0});',
      f'assert_eq!(after.committed_bytes-before.committed_bytes,{8*n*r+16*r});',
      'assert_eq!(after.live_reservations,before.live_reservations);']
    if not r:
      out+=['assert!(cd.secondary.is_none() && cr.secondary.is_none());','assert!(cod.words().is_none() && cod.tau().is_none() && cod.permutation().is_none());']
    else:
      out+=['let sd=cd.secondary.unwrap();','let sc=cr.secondary.unwrap();','assert_eq!(sc.descriptor,sd);','assert_eq!(sd.source_owner_id,fd.common.factor_owner_ids[0]);',f'assert_eq!((sd.m,sd.n),({n},{r}));',f'assert_eq!(sd.source_capacity_bytes,{8*m*n});',f'assert_eq!(hex(&sd.source_digest),"{e["source_digest"]}");',f'assert_eq!(hex(&sd.factor_digest),"{e["factor_digest"]}");',f'assert_eq!(sd.scale_bits,{scal(sf["scale"])});',f'assert_eq!(sd.rank_threshold_bits,{scal(sf["rank_threshold"])});',f'assert_eq!(sd.initial_max_norm_bits,{scal(sf["initial_max_norm"])});',f'assert_eq!(raw(cod.words().unwrap()).as_slice(), {words(sf["packed_column_major"])});',f'assert_eq!(raw(cod.tau().unwrap()).as_slice(), {words(sf["tau"])});',f'assert_eq!(cod.permutation().unwrap(), &{nums(sf["permutation"])});',f'assert_eq!(sc.reserved_work,{e["work"]});',f'assert_eq!(sc.requested_bytes,{nums([8*n*r,8*r,8*r])});',f'assert_eq!(sc.actual_capacity_bytes,{nums([8*n*r,8*r,8*r])});',f'assert_eq!(sd.factor_capacity_bytes,{nums([8*n*r,8*r,8*r])});',f'assert_eq!(sc.counts.source_hash_bytes,{e["source_bytes"]});',f'assert_eq!(sc.counts.factor_hash_bytes,{e["factor_bytes"]});',f'assert_eq!(sc.counts.affine_reads,{2*n*r});',f'assert_eq!(sc.counts.owner_scan_words,{m*n});',f'assert_eq!(sc.counts.polls,{e["polls"]});','assert_ne!(sd.factor_owner_ids[0],sd.factor_owner_ids[1]);','assert_ne!(sd.factor_owner_ids[0],sd.factor_owner_ids[2]);','assert_ne!(sd.factor_owner_ids[1],sd.factor_owner_ids[2]);','assert!(sd.factor_owner_ids.iter().all(|id| !fd.common.factor_owner_ids.contains(id)));',check_counts('sc.counts',sf['counts'],('owner_scan_words',))]
    return '\n'.join(out)
def solve_check(m,n,r,g):
    p=len(g['residual_norm']); counts=g['counts'];out=[
      'assert_eq!(sr.factor,cd);','assert_eq!(sr.common.factor,fd.common);','assert_eq!(sr.common.rhs_owner_id,b.owner_id());',
      f'assert_eq!(sr.common.rhs_shape,[{m},{p}]);',f'assert_eq!(sr.common.output_shape,[{n},{p}]);',f'assert_eq!(sr.common.residual_shape,[1,{p}]);',
      'assert_eq!(sr.common.output_owner_id,o.solution().owner_id());','assert_eq!(sr.common.residual_owner_id,o.residual().owner_id());',
      'assert_ne!(sr.common.output_owner_id,sr.common.residual_owner_id);',
      f'assert_eq!(raw(o.solution().as_slice()).as_slice(),{words(g["x_column_major"])});',f'assert_eq!(raw(o.residual().as_slice()).as_slice(),{words(g["residual_norm"])});',
      f'assert_eq!(sr.common.requested_bytes,{nums([8*m,8*n*p,8*p])});',f'assert_eq!(sr.common.actual_capacity_bytes,{nums([8*m,8*n*p,8*p])});',
      f'assert_eq!(sr.common.reserved_work,{g["work"]});',f'assert_eq!(after.work_spent-before.work_spent,{g["work"]});',
      'assert_eq!(after.allocator_attempts-before.allocator_attempts,3);', 'assert_eq!(after.live_owners-before.live_owners,2);',f'assert_eq!(after.committed_bytes-before.committed_bytes,{8*n*p+8*p});','assert_eq!(after.live_reservations,before.live_reservations);',
      f'assert_eq!(sr.common.distinct_input_bytes,{8*(m*n+m*n+2*n+n*r+2*r+m*p)});',
      f'assert_eq!(sr.common.counts.polls,{g["polls"]});',
      f'assert_eq!(sr.common.counts.output_init_words,{n*p});',f'assert_eq!(sr.common.counts.output_adopt_scan_words,{n*p});',f'assert_eq!(sr.common.counts.residual_adopt_scan_words,{p});',
      'assert_eq!(sr.common.counts.output_adoptions,1);','assert_eq!(sr.common.counts.residual_adoptions,1);',
      f'assert_eq!(sr.common.counts.scatter_words,{n*p if r else 0});',f'assert_eq!(sr.common.counts.staged_columns,{p});',
      'assert_eq!(sr.common.counts.back_rows_completed,0);','assert_eq!(sr.common.counts.arithmetic.back_product,0);','assert_eq!(sr.common.counts.arithmetic.back_add,0);','assert_eq!(sr.common.counts.arithmetic.back_numerator,0);','assert_eq!(sr.common.counts.arithmetic.back_divide,0);',
      check_counts('sr.common.counts',counts,tuple(k for k in counts if k.startswith("arithmetic.forward"))),
      check_counts('sr.cod_counts',g['cod_counts'])+f'\nassert_eq!(sr.cod_counts.forward_rows_completed,{g["cod_counts"]["forward_rows_completed"]});',
      f'println!("COD actual work {{}} polls {{}} X {{:x?}} R {{:x?}}",sr.common.reserved_work,sr.common.counts.polls,raw(o.solution().as_slice()).as_slice(),raw(o.residual().as_slice()));']
    return '\n'.join(out)
tests=[]
for c in cs:
    m,n=c['primary']['shape'];r=c['primary']['numerical_rank'];label=c['label'];pat='input_patterns'in c;vals=c['input_patterns']if pat else c['inputs']
    setup=lambda x:('repeat_columns('+words(x)+f',{m})')if pat else 'from_raw('+words(x)+')'
    txt=f'''#[test]
fn n7d3a_v_{label}() {{
    let (ctx,limits)=context();
    let job=ctx.open_job(limits,&NO).unwrap();
    let a=job.import_f64(&{setup(vals[0])},&NO).unwrap().0;
    let (f,_)=job.factor_native_dense_qr_ranked_v2(&a,{m},{n},&NO).unwrap();
    let fd=f.descriptor();
    let before=ctx.snapshot().unwrap();
    let (cod,cr)=job.factor_native_dense_qr_cod_v1(&a,&f,&NO).unwrap();
    let cd=cod.descriptor();
    let after=ctx.snapshot().unwrap();
'''
    txt+=factor_check(c)
    txt+='''
    let tracked=cod.share();
    assert!(tracked.same_owner(&tracked.clone()));
    drop(cod);
    let cod=job.pin_native_dense_qr_cod_factor_v1(&tracked,&a,&f,&NO).unwrap();
    assert_eq!(cod.descriptor(),cd);
    assert!(tracked.same_owner(&cod.share()));
'''
    for b,g in zip(vals[1:],c['solves']):
        p=len(g['residual_norm']);txt+=f'''
    {{
        let b=job.import_f64(&{setup(b)},&NO).unwrap().0;
        let before=ctx.snapshot().unwrap();
        let (o,sr)=job.solve_native_dense_qr_cod_v1(&a,&f,&cod,&b,{p},&NO).unwrap();
        let after=ctx.snapshot().unwrap();
'''+solve_check(m,n,r,g)+'''
        drop(o);
        let cleared=ctx.snapshot().unwrap();
        assert_eq!(cleared.live_owners,before.live_owners);
        assert_eq!(cleared.committed_bytes,before.committed_bytes);
    }
'''
    txt+='}\n';tests.append(txt)
full=next(c for c in cs if c['label']=='full_rank_secondary_swap')
# Existing independent strict QR reference exact bits, separately run actual old direct API.
tests.append(f'''#[test]
fn n7d3a_v_full_rank_strict_reference() {{
    let (ctx,limits)=context();
    let job=ctx.open_job(limits,&NO).unwrap();
    let a=job.import_f64(&from_raw({words(full["inputs"][0])}),&NO).unwrap().0;
    let b=job.import_f64(&from_raw({words(full["inputs"][1])}),&NO).unwrap().0;
    let(f,_)=job.factor_native_dense_qr_v1(&a,4,4,&NO).unwrap();
    let(o,_)=job.solve_native_dense_qr_v1(&a,&f,&b,2,&NO).unwrap();
    assert_eq!(raw(o.solution().as_slice()).as_slice(), &[0x3ff0000000000002,0xc000000000000001,0x4007ffffffffffff,0x4010000000000002,0xbff0000000000002,0x3fe0000000000009,0x4000000000000000,0xc008000000000003]);
    assert_eq!(raw(o.residual().as_slice()).as_slice(), &[0,0]);
}}
''')
(P/'native_dense_qr_cod_public_v.rs').write_text(header+'\n'.join(tests))
