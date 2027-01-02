//! Additive independent actual authority and partial-pin/dual-adoption checks.
//! Child ledger_v1.rs. Role/witness private spelling may be adapted, not assertions.
use super::*;
use crate::matrix::qr_v1::QrStageV1;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 12] = [0., 4., 0., 0., 0., 0., 2., 0., 0., 4., 0., 0.];
const B: [f64; 8] = [3., 4., 2., 0., -4., 8., -2., 0.];
fn ctx(pins: u32, owners: u32) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: 32768,
        work_credits: 200000,
        payload_bytes: 32768,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: 2, ..l }),
            LedgerSlotsV1 {
                jobs: 2,
                owners,
                pins,
                reservations: 3,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn clean(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent,
            a.active_jobs
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
            b.active_jobs
        )
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
fn no_debit(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    clean(b, a);
    assert_eq!(
        (a.work_spent, a.allocator_attempts),
        (b.work_spent, b.allocator_attempts)
    );
}
#[test]
fn n7d3a_r_actual_auth_wrong_primary_and_cross_job_marker() {
    for zero in [false, true] {
        auth(zero);
    }
}
#[inline(never)]
fn auth(zero: bool) {
    let (c, l) = ctx(20, 24);
    let j = c.open_job(l, &NO).unwrap();
    let other = c.open_job(l, &NO).unwrap();
    let words = if zero { [-0.; 12] } else { A };
    let a = j.import_f64(&words, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let tracked = cod.share();
    let b = j.import_f64(&B, &NO).unwrap().0;
    let (f2, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    assert_ne!(
        f.descriptor().common.factor_owner_ids,
        f2.descriptor().common.factor_owner_ids
    );
    assert_eq!(
        f.descriptor().common.factor_digest,
        f2.descriptor().common.factor_digest
    );
    let base = c.snapshot().unwrap();
    let e = j
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f2, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source { .. }
    ));
    no_debit(base, c.snapshot().unwrap());
    let base = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_cod_v1(&a, &f2, &cod, &b, 2, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source { .. }
    ));
    no_debit(base, c.snapshot().unwrap());
    let oa = other.import_f64(&words, &NO).unwrap().0;
    let (of, _) = other
        .factor_native_dense_qr_ranked_v2(&oa, 4, 3, &NO)
        .unwrap();
    let base = c.snapshot().unwrap();
    let e = other
        .pin_native_dense_qr_cod_factor_v1(&tracked, &oa, &of, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::WrongJob,
            ..
        }
    ));
    no_debit(base, c.snapshot().unwrap());
    let (cx, l) = ctx(7, 7);
    let alien = cx.open_job(l, &NO).unwrap();
    let aa = alien.import_f64(&words, &NO).unwrap().0;
    let (af, _) = alien
        .factor_native_dense_qr_ranked_v2(&aa, 4, 3, &NO)
        .unwrap();
    let base = cx.snapshot().unwrap();
    let e = alien
        .pin_native_dense_qr_cod_factor_v1(&tracked, &aa, &af, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::ForeignContext,
            ..
        }
    ));
    no_debit(base, cx.snapshot().unwrap());
}
#[test]
fn n7d3a_r_actual_partial_secondary_repin_rollback() {
    let (c, l) = ctx(7, 9);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let tracked = cod.share();
    drop(cod);
    let (p1, _) = j.import_f64(&[7.], &NO).unwrap();
    let (p2, _) = j.import_f64(&[8.], &NO).unwrap();
    assert_ne!(p1.owner_id(), p2.owner_id());
    let base = c.snapshot().unwrap();
    assert_eq!(base.live_pin_slots, 6);
    assert_eq!(base.live_owners, 9);
    let e = j
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(
        matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.dimension==Some(ResourceLedgerDimensionV1::PinSlots))
    );
    no_debit(base, c.snapshot().unwrap());
    drop((p1, p2));
    let cod = j
        .pin_native_dense_qr_cod_factor_v1(&tracked, &a, &f, &NO)
        .unwrap();
    assert!(tracked.same_owner(&cod.share()));
}
#[test]
fn n7d3a_r_actual_shared_a_rhs_no_duplicate_owner_charge() {
    let (c, l) = ctx(9, 10);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let base = c.snapshot().unwrap();
    let (o, r) = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &a, 3, &NO)
        .unwrap();
    assert!(r.common.rhs_owner_shared_with_retained_a);
    assert_eq!(r.common.rhs_owner_id, a.owner_id());
    assert_eq!(r.common.distinct_input_bytes, 320);
    assert_eq!(r.common.reserved_work, 2587);
    assert_eq!(
        c.snapshot().unwrap().allocator_attempts - base.allocator_attempts,
        3
    );
    assert_eq!(o.residual().as_slice(), &[0., 0., 0.]);
}
#[test]
fn n7d3a_r_actual_dual_adoption_partial_and_precommit_cuts() {
    for cut in 0..3 {
        adopt(cut);
    }
}
#[inline(never)]
fn adopt(cut: u32) {
    use NativeDenseQrRoleV1::{Output, Residual};
    let (c, l) = ctx(10, 11);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let b = j.import_f64(&[3., 4., 2., 0.].repeat(257), &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let d = drops.clone();
    let cx = c.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let selected = match pt {
                TestPoint::NativeDenseQrBeforeAdoptChunk {
                    role,
                    offset: 256,
                    elements,
                    counts,
                } if (role == Output && cut == 0) || (role == Residual && cut == 1) => {
                    assert_eq!(elements, if role == Output { 256 } else { 1 });
                    assert_eq!(
                        counts.output_adopt_scan_words,
                        if role == Output { 256 } else { 771 }
                    );
                    assert_eq!(
                        counts.residual_adopt_scan_words,
                        if role == Output { 0 } else { 256 }
                    );
                    assert_eq!(counts.back_rows_completed, 0);
                    assert_eq!(counts.scatter_words, 771);
                    true
                }
                TestPoint::NativeDenseQrBeforeCommit {
                    stage: QrStageV1::Solve,
                    counts,
                    ..
                } if cut == 2 => {
                    assert_eq!((counts.output_adoptions, counts.residual_adoptions), (1, 1));
                    true
                }
                TestPoint::NativeDenseQrAfterVecDrop { role, prepared } => {
                    let s = cx.snapshot().unwrap();
                    d.borrow_mut()
                        .push((role, prepared, s.pending_bytes, s.live_reservations));
                    false
                }
                _ => false,
            };
            if selected {
                h.set(true);
                cc.store(true, Ordering::Release);
            }
        }))
    });
    let e = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 257, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 69139);
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 69139);
    let d = drops.borrow();
    for role in [Output, Residual] {
        let x = d.iter().find(|x| x.0 == role).unwrap();
        assert!(x.2 > base.pending_bytes && x.3 > base.live_reservations);
        if cut == 2 {
            assert!(x.1);
        }
    }
}
