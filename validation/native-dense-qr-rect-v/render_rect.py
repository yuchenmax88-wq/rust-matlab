#!/usr/bin/env python3
from pathlib import Path
import json
P=Path(__file__).parent
cases=json.loads((P/'small-reference.json').read_text())+[json.loads((P/'scale-final.json').read_text())]
def words(ws):return '&['+','.join('0x'+x for x in ws)+']'
def nums(a):return '['+','.join(str(x)for x in a)+']'
def counts(prefix,counts,extra=(),skip=()):
 return '\n'.join(f'    assert_eq!({prefix}.{k}, {v}, "{k}");'for k,v in dict(counts,**dict(extra)).items()if k not in skip and not k.startswith('arithmetic.forward_') and k!='forward_rows_completed')
def pattern_checks(expr,patterns):
 out=[];offset=0
 for p in patterns:
  n=p['n'];out.append(f'    assert_pattern(&{expr}[{offset}..{offset+n}], {words(p["prefix"])}, {words(p["period"])});');offset+=n
 return '\n'.join(out)
header='''//! Independent exact rectangular ranked/COD direct API verification.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1,ResourceRequestV1,ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool=AtomicBool::new(false);
fn raw(a:&[f64])->Vec<u64>{a.iter().map(|v|v.to_bits()).collect()}
fn hex(a:&[u8])->String{a.iter().map(|x|format!("{x:02x}")).collect::<Vec<_>>().join("")}
fn from_raw(a:&[u64])->Vec<f64>{a.iter().copied().map(f64::from_bits).collect()}
fn pattern(p:&[u64],n:usize)->Vec<f64>{(0..n).map(|i|f64::from_bits(p[i%p.len()])).collect()}
fn assert_pattern(a:&[f64],prefix:&[u64],period:&[u64]){
    assert!(!period.is_empty() && prefix.len()<=a.len());
    for (i,x) in a.iter().enumerate(){
        let want=if i<prefix.len(){prefix[i]}else{period[(i-prefix.len())%period.len()]};
        assert_eq!(x.to_bits(),want,"exact raw word {i}");
    }
}
fn context(payload_bytes:u64)->(ResourceContextV1,ResourceLimitsV1){
    let l=ResourceLimitsV1{resident_bytes:64_000_000,work_credits:2_000_000_000,payload_bytes,disk_bytes:0,workers:1};
    (create_resource_context_v1(ResourceRequestV1::ExplicitV1(l),LedgerSlotsV1{jobs:1,owners:24,pins:16,reservations:4,metadata_bytes:u64::MAX},&NO).unwrap(),l)
}
fn source_error(e:NativeDenseQrErrorV1,code:NativeDenseQrSourceCodeV1,need:Option<u128>,cap:Option<u128>){
    assert_eq!(e.cause,NativeDenseQrCauseV1::Source{code,need,cap});
    assert_eq!(e.reserved_work,0);
    assert_eq!(e.requested_bytes,[0;3]);
    assert_eq!(e.actual_capacity_bytes,[None;3]);
}
fn no_numeric_delta(a:ResourceContextSnapshotV1,b:ResourceContextSnapshotV1){
    assert_eq!((a.work_spent,a.allocator_attempts,a.committed_bytes,a.pending_bytes,a.live_owners,a.live_pin_slots,a.live_reservations),
      (b.work_spent,b.allocator_attempts,b.committed_bytes,b.pending_bytes,b.live_owners,b.live_pin_slots,b.live_reservations));
}
'''
def primary_check(ref,scale):
 f=ref['primary'];m,n=f['shape'];r=f['numerical_rank'];reason={'full-row-rank':'FullRowRank','full-column-rank':'FullColumnRank','threshold':'Threshold','zero-scale':'ZeroScale'}[f['rank_reason']]
 stop='None'if f['stopping_pivot_norm_bits']is None else 'Some(0x'+f['stopping_pivot_norm_bits']+')'
 out=f'''    assert_eq!(fd.rank.numerical_rank,{r});
    assert_eq!(fd.rank.rank_reason,QrRankReasonV2::{reason});
    assert_eq!(fd.rank.original_scale_bits,0x{f['original_scale_bits']});
    assert_eq!(fd.rank.stopping_pivot_norm_bits,{stop});
    assert_eq!(fd.common.m,{m});
    assert_eq!(fd.common.n,{n});
    assert_eq!(fd.common.source_owner_id,a.owner_id());
    assert_eq!(hex(&fd.common.source_digest),"{f['source_digest']}");
    assert_eq!(hex(&fd.common.factor_digest),"{f['factor_digest']}");
    assert_eq!(fd.common.scale_bits,0x{f['scale']});
    assert_eq!(fd.common.rank_threshold_bits,0x{f['rank_threshold']});
    assert_eq!(fd.common.initial_max_norm_bits,0x{f['initial_max_norm']});
    assert_eq!(fr.common.descriptor,fd.common);
    assert_eq!(fr.rank,fd.rank);
    assert_eq!(fr.rank_tail_words,{n-r});
    assert_eq!(fr.common.reserved_work,{f['work']});
    assert_eq!(fr.common.requested_bytes,{nums([8*m*n,8*n,8*n])});
    assert_eq!(fr.common.actual_capacity_bytes,{nums([8*m*n,8*n,8*n])});
    assert_eq!(fd.common.factor_capacity_bytes,{nums([8*m*n,8*n,8*n])});
    assert_eq!(after.work_spent-before.work_spent,{f['work']});
    assert_eq!(after.allocator_attempts-before.allocator_attempts,3);
    assert_eq!(after.live_owners-before.live_owners,3);
    assert_eq!(after.committed_bytes-before.committed_bytes,{8*m*n+16*n});
    assert_eq!(after.live_reservations,before.live_reservations);
    assert_eq!(fr.common.counts.source_hash_bytes,{f['source_hash_bytes']});
    assert_eq!(fr.common.counts.factor_hash_bytes,{f['factor_hash_bytes']});
    assert_eq!(fr.common.counts.affine_reads,{2*m*n});
    assert_eq!(fr.common.counts.tail_zero_words,{sum(m-k-1 for k in range(r))});
    assert_eq!(fr.common.counts.polls,{f['polls']});
'''
 if scale:
  out+=pattern_checks('f.words()',f['packed_pattern'])+'\n'+pattern_checks('f.tau()',f['tau_pattern'])+'\n    assert_eq!(f.permutation().len(),100000);\n    for (k,&v) in f.permutation().iter().enumerate(){assert_eq!(v,k as u64);}\n'
 else:
  out+=f'''    assert_eq!(raw(f.words()).as_slice(),{words(f['packed'])});
    assert_eq!(raw(f.tau()).as_slice(),{words(f['tau'])});
    assert_eq!(f.permutation(),&{nums(f['permutation'])});
'''
 out+=counts('fr.common.counts',f['counts'])
 return out
def cod_check(ref,scale):
 f=ref['primary'];sf=ref['secondary'];e=ref['secondary_exact'];m,n=f['shape'];r=f['numerical_rank']
 out=f'''
    assert_eq!(cr.descriptor,cd);
    assert_eq!(cd.primary,fd);
    assert_eq!(cr.reserved_work,{e['work']});
    assert_eq!(cr.view_counts.stored_reads,{e['stored']});
    assert_eq!(cr.view_counts.implicit_zero_reads,{e['implicit']});
    assert_eq!(after.work_spent-before.work_spent,{e['work']});
    assert_eq!(after.allocator_attempts-before.allocator_attempts,{3 if r else 0});
    assert_eq!(after.live_owners-before.live_owners,{3 if r else 0});
    assert_eq!(after.committed_bytes-before.committed_bytes,{8*n*r+16*r});
    assert_eq!(after.live_reservations,before.live_reservations);
'''
 if not r:return out+'    assert!(cd.secondary.is_none() && cr.secondary.is_none());\n    assert!(cod.words().is_none() && cod.tau().is_none() && cod.permutation().is_none());'
 out+=f'''    let sd=cd.secondary.unwrap();
    let sc=cr.secondary.unwrap();
    assert_eq!(sc.descriptor,sd);
    assert_eq!(sd.source_owner_id,fd.common.factor_owner_ids[0]);
    assert_eq!(sd.source_capacity_bytes,{8*m*n});
    assert_eq!((sd.m,sd.n),({n},{r}));
    assert_eq!(hex(&sd.source_digest),"{e['source_digest']}");
    assert_eq!(hex(&sd.factor_digest),"{e['factor_digest']}");
    assert_eq!(sd.scale_bits,0x{sf['scale']});
    assert_eq!(sd.rank_threshold_bits,0x{sf['rank_threshold']});
    assert_eq!(sd.initial_max_norm_bits,0x{sf['initial_max_norm']});
    assert_eq!(sc.reserved_work,{e['work']});
    assert_eq!(sc.requested_bytes,{nums([8*n*r,8*r,8*r])});
    assert_eq!(sc.actual_capacity_bytes,{nums([8*n*r,8*r,8*r])});
    assert_eq!(sd.factor_capacity_bytes,{nums([8*n*r,8*r,8*r])});
    assert_eq!(sc.counts.source_hash_bytes,{e['source_bytes']});
    assert_eq!(sc.counts.factor_hash_bytes,{e['factor_bytes']});
    assert_eq!(sc.counts.affine_reads,{2*n*r});
    assert_eq!(sc.counts.owner_scan_words,{m*n});
    assert_eq!(sc.counts.tail_zero_words,{sum(n-k-1 for k in range(r))});
    assert_eq!(sc.counts.polls,{e['polls']});
    assert_ne!(sd.factor_owner_ids[0],sd.factor_owner_ids[1]);
    assert_ne!(sd.factor_owner_ids[0],sd.factor_owner_ids[2]);
    assert_ne!(sd.factor_owner_ids[1],sd.factor_owner_ids[2]);
    assert!(sd.factor_owner_ids.iter().all(|id| !fd.common.factor_owner_ids.contains(id)));
'''
 if scale:out+=pattern_checks('cod.words().unwrap()',sf['packed_pattern'])+'\n'
 else:out+=f'    assert_eq!(raw(cod.words().unwrap()).as_slice(),{words(sf["packed_column_major"])});\n'
 out+=f'''    assert_eq!(raw(cod.tau().unwrap()).as_slice(),{words(sf['tau'])});
    assert_eq!(cod.permutation().unwrap(),&{nums(sf['permutation'])});
'''
 out+=counts('sc.counts',sf['counts'],skip=('owner_scan_words',))
 return out
def solve_check(ref,g,scale):
 f=ref['primary'];m,n=f['shape'];r=f['numerical_rank'];p=len(g['residual_norm']);scratch=max(m,n)if r else m
 out=f'''    assert_eq!(sr.factor,cd);
    assert_eq!(sr.common.factor,fd.common);
    assert_eq!(sr.common.rhs_owner_id,b.owner_id());
    assert_eq!(sr.common.rhs_shape,[{m},{p}]);
    assert_eq!(sr.common.output_shape,[{n},{p}]);
    assert_eq!(sr.common.residual_shape,[1,{p}]);
    assert_eq!(sr.common.output_owner_id,o.solution().owner_id());
    assert_eq!(sr.common.residual_owner_id,o.residual().owner_id());
    assert_ne!(sr.common.output_owner_id,sr.common.residual_owner_id);
    assert_eq!(sr.common.requested_bytes,{nums([8*scratch,8*n*p,8*p])});
    assert_eq!(sr.common.actual_capacity_bytes,{nums([8*scratch,8*n*p,8*p])});
    assert_eq!(sr.common.scratch_capacity_bytes,{8*scratch});
    assert_eq!(sr.common.reserved_work,{g['work']});
    assert_eq!(after.work_spent-before.work_spent,{g['work']});
    assert_eq!(after.allocator_attempts-before.allocator_attempts,3);
    assert_eq!(after.live_owners-before.live_owners,2);
    assert_eq!(after.committed_bytes-before.committed_bytes,{8*n*p+8*p});
    assert_eq!(after.live_reservations,before.live_reservations);
    assert_eq!(sr.common.distinct_input_bytes,{8*(2*m*n+2*n+n*r+2*r+m*p)});
    assert_eq!(sr.common.counts.polls,{g['polls']});
    assert_eq!(sr.common.counts.affine_reads,{m*p});
    assert_eq!(sr.common.counts.output_init_words,{n*p});
    assert_eq!(sr.common.counts.output_adopt_scan_words,{n*p});
    assert_eq!(sr.common.counts.residual_adopt_scan_words,{p});
    assert_eq!(sr.common.counts.output_adoptions,1);
    assert_eq!(sr.common.counts.residual_adoptions,1);
    assert_eq!(sr.common.counts.scatter_words,{n*p if r else 0});
    assert_eq!(sr.common.counts.staged_columns,{p});
    assert_eq!(sr.common.counts.back_rows_completed,0);
    assert_eq!(sr.common.counts.arithmetic.back_product,0);
    assert_eq!(sr.common.counts.arithmetic.back_add,0);
    assert_eq!(sr.common.counts.arithmetic.back_numerator,0);
    assert_eq!(sr.common.counts.arithmetic.back_divide,0);
    assert_eq!(raw(o.residual().as_slice()).as_slice(),{words(g['residual_norm'])});
'''
 if scale:out+=pattern_checks('o.solution().as_slice()',g['x_pattern'])+'\n'
 else:out+=f"    assert_eq!(raw(o.solution().as_slice()).as_slice(),{words(g['x_column_major'])});\n"
 out+=counts('sr.common.counts',g['counts'])+'\n'+counts('sr.cod_counts',g['cod_counts'])+f"\n    assert_eq!(sr.cod_counts.forward_rows_completed,{g['cod_counts']['forward_rows_completed']});\n"
 out+=f'    println!("rect COD actual {m}x{n}, rank {r}, RHS {p}, scratch {{}} work {{}} polls {{}} residual raw {{:x?}}",sr.common.scratch_capacity_bytes,sr.common.reserved_work,sr.common.counts.polls,raw(o.residual().as_slice()));\n'
 return out
tests=[]
for ref in cases:
 f=ref['primary'];m,n=f['shape'];r=f['numerical_rank'];sc='input_patterns'in ref
 ins=ref['input_patterns']if sc else ref['inputs'];pload=8*(m*n+sum(m*len(g['residual_norm'])for g in ref['solves']))
 Ainput=f'pattern({words(ins[0])},{m*n})'if sc else f'from_raw({words(ins[0])})'
 txt=f'''#[test]
fn n7d4a_v_{ref['label']}(){{
    let (ctx,limits)=context({pload});
    let job=ctx.open_job(limits,&NO).unwrap();
    let a=job.import_f64(&{Ainput},&NO).unwrap().0;
    let before=ctx.snapshot().unwrap();
    let (f,fr)=job.factor_native_dense_qr_ranked_v2(&a,{m},{n},&NO).unwrap();
    let fd=f.descriptor();
    let after=ctx.snapshot().unwrap();
'''+primary_check(ref,sc)+f'''
    let keep=f.share();
    drop(f);
    let f=job.pin_native_dense_qr_ranked_factor_v2(&keep,&NO).unwrap();
    assert_eq!(f.descriptor(),fd);
    let before=ctx.snapshot().unwrap();
    let (cod,cr)=job.factor_native_dense_qr_cod_with_rank_cap_v1(&a,&f,{r},&NO).unwrap();
    let cd=cod.descriptor();
    let after=ctx.snapshot().unwrap();
'''+cod_check(ref,sc)+'''
    let tracked=cod.share();
    drop(cod);
    let cod=job.pin_native_dense_qr_cod_factor_v1(&tracked,&a,&f,&NO).unwrap();
    assert!(tracked.same_owner(&cod.share()));
    assert_eq!(cod.descriptor(),cd);
'''
 for insb,g in zip(ins[1:],ref['solves']):
  p=len(g['residual_norm'])
  txt+=f'''
    {{
    let b=job.import_f64(&from_raw({words(insb)}),&NO).unwrap().0;
    let before=ctx.snapshot().unwrap();
    let (o,sr)=job.solve_native_dense_qr_cod_v1(&a,&f,&cod,&b,{p},&NO).unwrap();
    let after=ctx.snapshot().unwrap();
'''+solve_check(ref,g,sc)+'''
    drop(o);
    let clear=ctx.snapshot().unwrap();
    assert_eq!(clear.live_owners,before.live_owners);
    assert_eq!(clear.committed_bytes,before.committed_bytes);
    }
'''
 txt+='}\n';tests.append(txt)
tests.append('''#[test]
fn n7d4a_v_auth_and_wide_basic_refusals(){
    use NativeDenseQrSourceCodeV1::*;
    let (ctx,limits)=context(4096);
    let job=ctx.open_job(limits,&NO).unwrap();
    let a=job.import_f64(&[1.,0.,0.,1.,1.,1.,2.,-1.],&NO).unwrap().0;
    let a2=job.import_f64(a.as_slice(),&NO).unwrap().0;
    let b=job.import_f64(&[1.,2.],&NO).unwrap().0;
    let before=ctx.snapshot().unwrap();
    let e=job.factor_native_dense_qr_v1(&a,2,4,&NO).err().unwrap();
    source_error(e,Shape,None,None);
    no_numeric_delta(before,ctx.snapshot().unwrap());
    let (f,_)=job.factor_native_dense_qr_ranked_v2(&a,2,4,&NO).unwrap();
    let before=ctx.snapshot().unwrap();
    let e=job.solve_native_dense_qr_ranked_v2(&a,&f,&b,1,&NO).err().unwrap();
    source_error(e.common,Shape,None,None);
    no_numeric_delta(before,ctx.snapshot().unwrap());
    let e=job.factor_native_dense_qr_cod_with_rank_cap_v1(&a,&f,3,&NO).err().unwrap();
    source_error(e.common,RankCapacity,Some(3),Some(2));
    no_numeric_delta(before,ctx.snapshot().unwrap());
    let e=job.factor_native_dense_qr_cod_with_rank_cap_v1(&a,&f,1,&NO).err().unwrap();
    source_error(e.common,RankCapacity,Some(2),Some(1));
    no_numeric_delta(before,ctx.snapshot().unwrap());
    let e=job.factor_native_dense_qr_cod_with_rank_cap_v1(&a2,&f,1,&NO).err().unwrap();
    source_error(e.common,WrongSource,None,None);
    no_numeric_delta(before,ctx.snapshot().unwrap());
    let(c,_)=job.factor_native_dense_qr_cod_v1(&a,&f,&NO).unwrap();
    let tracked=c.share();
    drop(c);
    let (g,_)=job.factor_native_dense_qr_ranked_v2(&a,2,4,&NO).unwrap();
    let before=ctx.snapshot().unwrap();
    let e=job.pin_native_dense_qr_cod_factor_v1(&tracked,&a,&g,&NO).err().unwrap();
    source_error(e.common,WrongSource,None,None);
    no_numeric_delta(before,ctx.snapshot().unwrap());
}
''')
(P/'native_dense_qr_rect_public_v.rs').write_text(header+'\n'.join(tests))
