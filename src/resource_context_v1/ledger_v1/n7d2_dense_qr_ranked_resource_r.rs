//! Real rank-aware factor/solve and typed paid cancellation. Same QR owners, no fake rank rows.
use super::*;
use crate::matrix::qr_v1::{QrPhaseV1, QrStageV1};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 6] = [4., 0., 0., 4., 0., 0.];
const B: [f64; 6] = [4., 0., 3., 8., 0., -4.];
const Z: [f64; 12] = [-0., 0., 0., -0., 0., -0., 0., 0., 0., 0., -0., 0.];
const C: [f64; 8] = [3., 4., 0., 0., 0., 0., 0., 2.];
fn ctx(
    res: u64,
    pins: u32,
    owners: u32,
    slots: u32,
    work: u128,
) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: res,
        work_credits: work,
        payload_bytes: res,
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
                reservations: slots,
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
#[test]
fn n7d2_r_actual_rank1_factor_and_two_final_owner_pointers() {
    use NativeDenseQrRoleV1::*;
    let (c, l) = ctx(32768, 7, 8, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let trace = Rc::new(RefCell::new(Vec::new()));
    let t = trace.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseQrAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            } = pt
            {
                t.borrow_mut().push((
                    role,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ptr,
                ));
            }
        }))
    });
    let base = c.snapshot().unwrap();
    let (f, r) = j.factor_native_dense_qr_ranked_v2(&a, 3, 2, &NO).unwrap();
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent - base.work_spent,
            after.committed_bytes - base.committed_bytes,
            after.allocator_attempts - base.allocator_attempts
        ),
        (2766, 80, 3)
    );
    assert_eq!(
        (
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations
        ),
        (4, 4, 0)
    );
    let d = f.descriptor();
    assert_eq!(r.rank, d.rank);
    assert_eq!(r.common.descriptor, d.common);
    assert_eq!(d.rank.numerical_rank, 1);
    assert_eq!(d.rank.original_scale_bits, 4.0f64.to_bits());
    assert_eq!(d.rank.stopping_pivot_norm_bits, Some(0));
    assert_eq!(r.common.counts.pivots_completed, 1);
    assert_eq!(r.common.reserved_work, 2766);
    assert_eq!(f.words(), &[1., 0., 0., 1., 0., 0.]);
    assert_eq!(
        f.tau().iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        [0, 0]
    );
    assert_eq!(f.permutation(), &[0, 1]);
    assert_eq!(r.common.requested_bytes, [48, 16, 16]);
    assert_eq!(r.common.actual_capacity_bytes, [48, 16, 16]);
    let ptrs = [
        f.words().as_ptr() as usize,
        f.tau().as_ptr() as usize,
        f.permutation().as_ptr() as usize,
    ];
    assert_eq!(
        trace.borrow().as_slice(),
        &[
            (Packed, 6, 48, 6, 48, ptrs[0]),
            (Tau, 2, 16, 2, 16, ptrs[1]),
            (Permutation, 2, 16, 2, 16, ptrs[2])
        ]
    );
    let t = f.share();
    let alias = t.clone();
    assert!(t.same_owner(&alias));
    drop(f);
    let f = j.pin_native_dense_qr_ranked_factor_v2(&alias, &NO).unwrap();
    assert_eq!(
        [
            f.words().as_ptr() as usize,
            f.tau().as_ptr() as usize,
            f.permutation().as_ptr() as usize
        ],
        ptrs
    );
    let b = j.import_f64(&B, &NO).unwrap().0;
    let pre = c.snapshot().unwrap();
    let (o, s) = j
        .solve_native_dense_qr_ranked_v2(&a, &f, &b, 2, &NO)
        .unwrap();
    let end = c.snapshot().unwrap();
    assert_eq!(
        (
            end.work_spent - pre.work_spent,
            end.committed_bytes - pre.committed_bytes,
            end.allocator_attempts - pre.allocator_attempts
        ),
        (1997, 48, 3)
    );
    assert_eq!(s.rank, d.rank);
    assert_eq!(s.common.factor, d.common);
    assert_eq!(s.common.counts.back_rows_completed, 2);
    assert_eq!(s.common.counts.scatter_words, 2);
    assert_eq!(s.common.counts.output_init_words, 4);
    assert_eq!(s.common.reserved_work, 1997);
    assert_eq!(s.common.actual_capacity_bytes, [24, 32, 16]);
    assert_eq!(
        o.solution()
            .as_slice()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        [1.0f64, 0., 2., 0.].map(f64::to_bits)
    );
    assert_eq!(o.residual().as_slice(), &[3., 4.]);
    assert_ne!(o.solution().owner_id(), o.residual().owner_id());
    assert_eq!(trace.borrow()[3].0, Scratch);
    assert_eq!(
        trace.borrow()[4],
        (
            Output,
            4,
            32,
            4,
            32,
            o.solution().as_slice().as_ptr() as usize
        )
    );
    assert_eq!(
        trace.borrow()[5],
        (
            Residual,
            2,
            16,
            2,
            16,
            o.residual().as_slice().as_ptr() as usize
        )
    );
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
}
#[test]
fn n7d2_r_actual_rank0_zero_scale_and_auth_refusal() {
    let (c, l) = ctx(32768, 14, 16, 6, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let other = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&Z, &NO).unwrap().0;
    let z = j.import_f64(&Z, &NO).unwrap().0;
    let b = j.import_f64(&C, &NO).unwrap().0;
    let (f, r) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let d = f.descriptor();
    assert_eq!(d.rank.numerical_rank, 0);
    assert_eq!(d.rank.original_scale_bits, 0);
    assert_eq!(d.common.scale_bits, 1.0f64.to_bits());
    assert_eq!(d.common.initial_max_norm_bits, 0);
    assert_eq!(d.common.rank_threshold_bits, 0);
    assert_eq!(d.rank.stopping_pivot_norm_bits, Some(0));
    assert_eq!(r.common.counts.pivots_completed, 0);
    assert_eq!(
        f.tau().iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        [0, 0, 0]
    );
    let base = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_ranked_v2(&z, &f, &b, 2, &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::WrongSource,
            ..
        }
    ));
    assert_eq!(e.common.reserved_work, 0);
    assert!(e.rank_progress.is_none());
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (end.work_spent, end.allocator_attempts),
        (base.work_spent, base.allocator_attempts)
    );
    let t = f.share();
    let base = c.snapshot().unwrap();
    let e = other
        .pin_native_dense_qr_ranked_factor_v2(&t, &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::WrongJob,
            ..
        }
    ));
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent, base.work_spent);
    let (o, r) = j
        .solve_native_dense_qr_ranked_v2(&a, &f, &b, 2, &NO)
        .unwrap();
    assert_eq!(
        o.solution()
            .as_slice()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        [0; 6]
    );
    assert_eq!(o.residual().as_slice(), &[5., 2.]);
    assert_eq!(r.common.reserved_work, 2223);
    let q = r.common.counts;
    assert_eq!(
        (
            q.back_rows_completed,
            q.scatter_words,
            q.identity_applications_skipped,
            q.reflector_applications,
            q.arithmetic.back_divide
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(
        (
            q.output_init_words,
            q.output_adopt_scan_words,
            q.residual_adopt_scan_words
        ),
        (6, 6, 2)
    );
}
#[test]
fn n7d2_r_actual_second_pivot_cancel_before_rank_decision() {
    let (c, l) = ctx(32768, 7, 8, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseQrPoll {
                stage: QrStageV1::Factor,
                phase: QrPhaseV1::PivotDecision,
                counts,
                ..
            } = pt
                && counts.pivots_completed == 1
            {
                h.set(true);
                cc.store(true, Ordering::Release);
            }
        }))
    });
    let e = j
        .factor_native_dense_qr_ranked_v2(&a, 3, 2, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 2766);
    let p = e.rank_progress.unwrap();
    assert_eq!((p.completed_rank, p.padded_words), (1, 0));
    assert!(p.decision.is_none());
    let NativeDenseQrCauseV1::Lower(err) = e.common.cause else {
        panic!("{e:?}")
    };
    assert_eq!(
        (err.code, err.phase, err.counts_prefix.pivots_completed),
        ("R_CANCELLED", QrPhaseV1::PivotDecision, 1)
    );
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 2766);
}
#[test]
fn n7d2_r_actual_rank_zero_second_padding_chunk_prefix() {
    let (c, l) = ctx(2_000_000, 4, 4, 3, 200_000_000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&vec![-0.; 66049], &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let dd = drops.clone();
    let cx = c.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| match pt {
            TestPoint::NativeDenseQrRankTailChunk {
                offset,
                elements,
                rank,
                counts,
                padded_words,
            } => {
                assert_eq!(rank, 0);
                assert_eq!(counts.pivots_completed, 0);
                assert_eq!(padded_words, offset);
                if offset == 256 {
                    assert_eq!(elements, 1);
                    h.set(true);
                    cc.store(true, Ordering::Release);
                }
            }
            TestPoint::NativeDenseQrAfterVecDrop { role, prepared } => {
                let s = cx.snapshot().unwrap();
                dd.borrow_mut()
                    .push((role, prepared, s.pending_bytes, s.live_reservations));
            }
            _ => {}
        }))
    });
    let e = j
        .factor_native_dense_qr_ranked_v2(&a, 257, 257, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 100882460);
    let p = e.rank_progress.unwrap();
    assert_eq!((p.completed_rank, p.padded_words), (0, 256));
    let d = p.decision.unwrap();
    assert_eq!(d.numerical_rank, 0);
    assert_eq!(d.original_scale_bits, 0);
    assert_eq!(d.stopping_pivot_norm_bits, Some(0));
    let NativeDenseQrCauseV1::Lower(err) = e.common.cause else {
        panic!("{e:?}")
    };
    assert_eq!(
        (err.code, err.phase),
        ("R_CANCELLED", QrPhaseV1::RankTailChunk)
    );
    assert_eq!(err.counts_prefix.pivots_completed, 0);
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 100882460);
    assert_eq!(end.allocator_attempts - base.allocator_attempts, 3);
    assert_eq!(drops.borrow().len(), 3);
    assert!(
        drops
            .borrow()
            .iter()
            .all(|x| x.2 > base.pending_bytes && x.3 > base.live_reservations && !x.1)
    );
}
#[test]
fn n7d2_r_actual_rank_tail_complete_digest_and_factor_commit_cuts() {
    for phase in [
        QrPhaseV1::FactorHeader,
        QrPhaseV1::FactorFinalize,
        QrPhaseV1::Commit,
    ] {
        let (c, l) = ctx(32768, 4, 4, 3, 100000);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let base = c.snapshot().unwrap();
        let cancel = Rc::new(AtomicBool::new(false));
        let cc = cancel.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| {
                if let TestPoint::NativeDenseQrPoll {
                    stage: QrStageV1::Factor,
                    phase: p,
                    ..
                } = pt
                    && phase == p
                {
                    h.set(true);
                    cc.store(true, Ordering::Release);
                }
            }))
        });
        let e = j
            .factor_native_dense_qr_ranked_v2(&a, 3, 2, &cancel)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(hit.get());
        assert_eq!(e.common.reserved_work, 2766);
        let p = e.rank_progress.unwrap();
        assert_eq!((p.completed_rank, p.padded_words), (1, 1));
        assert_eq!(p.decision.unwrap().numerical_rank, 1);
        let NativeDenseQrCauseV1::Lower(err) = e.common.cause else {
            panic!("{e:?}")
        };
        assert_eq!((err.code, err.phase), ("R_CANCELLED", phase));
        let after = c.snapshot().unwrap();
        clean(base, after);
        assert_eq!(after.work_spent - base.work_spent, 2766);
    }
}
#[test]
fn n7d2_r_actual_ranked_both_adoption_and_atomic_commit_cuts() {
    use NativeDenseQrRoleV1::*;
    for cut in 0..3 {
        let (c, l) = ctx(32768, 7, 8, 3, 100000);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&Z, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
        let b = j.import_f64(&[3., 4., 0., 0.].repeat(257), &NO).unwrap().0;
        let base = c.snapshot().unwrap();
        let cancel = Rc::new(AtomicBool::new(false));
        let cc = cancel.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        let drops = Rc::new(RefCell::new(Vec::new()));
        let dd = drops.clone();
        let cx = c.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| {
                let selected = match pt {
                    TestPoint::NativeDenseQrBeforeAdoptChunk {
                        role,
                        offset: 256,
                        elements,
                        counts,
                    } => {
                        if (role == Output && cut == 0) || (role == Residual && cut == 1) {
                            assert_eq!(elements, if role == Output { 256 } else { 1 });
                            assert_eq!(counts.back_rows_completed, 0);
                            assert_eq!(counts.scatter_words, 0);
                            assert_eq!(
                                counts.output_adopt_scan_words,
                                if role == Output { 256 } else { 771 }
                            );
                            assert_eq!(
                                counts.residual_adopt_scan_words,
                                if role == Output { 0 } else { 256 }
                            );
                            true
                        } else {
                            false
                        }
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
                        dd.borrow_mut().push((
                            role,
                            prepared,
                            s.pending_bytes,
                            s.live_reservations,
                        ));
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
            .solve_native_dense_qr_ranked_v2(&a, &f, &b, 257, &cancel)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(hit.get());
        assert_eq!(e.common.reserved_work, 64192);
        assert!(e.rank_progress.is_none());
        if cut < 2 {
            let NativeDenseQrCauseV1::Lower(err) = e.common.cause else {
                panic!("{e:?}")
            };
            assert_eq!((err.code, err.physical_word), ("R_CANCELLED", Some(256)));
            assert_eq!(
                err.phase,
                if cut == 0 {
                    QrPhaseV1::BeforeAdoptX
                } else {
                    QrPhaseV1::BeforeAdoptResidual
                }
            );
            assert_eq!(
                (
                    err.counts_prefix.back_rows_completed,
                    err.counts_prefix.scatter_words
                ),
                (0, 0)
            );
        } else {
            assert!(
                matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
        }
        let end = c.snapshot().unwrap();
        clean(base, end);
        assert_eq!(end.work_spent - base.work_spent, 64192);
        let d = drops.borrow();
        for role in [Output, Residual] {
            let x = d.iter().find(|x| x.0 == role).unwrap();
            assert!(x.2 > base.pending_bytes && x.3 > base.live_reservations);
            if cut == 2 {
                assert!(x.1);
            }
        }
    }
}
#[test]
fn n7d2_r_actual_ranked_factor_late_one_shorts() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, pins, owners, slots, work, code, dim) in [
        (127, 4, 4, 3, 100000, C::ResidentLimit, D::ResidentBytes),
        (128, 3, 4, 3, 100000, C::MetadataLimit, D::PinSlots),
        (128, 4, 3, 3, 100000, C::MetadataLimit, D::OwnerSlots),
        (128, 4, 4, 2, 100000, C::MetadataLimit, D::ReservationSlots),
        (128, 4, 4, 3, 2783, C::WorkLimit, D::WorkCredits),
    ] {
        let (c, l) = ctx(res, pins, owners, slots, work);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let base = c.snapshot().unwrap();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(|p| {
                assert!(!matches!(
                    p,
                    TestPoint::NativeDenseQrBeforeNative { .. }
                        | TestPoint::NativeDenseQrPoll {
                            phase: QrPhaseV1::ScanChunk,
                            ..
                        }
                ))
            }))
        });
        let e = j
            .factor_native_dense_qr_ranked_v2(&a, 3, 2, &NO)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.common.reserved_work, 0);
        assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
        assert!(
            matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim))
        );
        let p = e.rank_progress.unwrap();
        assert_eq!((p.completed_rank, p.padded_words), (0, 0));
        assert!(p.decision.is_none());
        let end = c.snapshot().unwrap();
        clean(base, end);
        assert_eq!(
            (base.work_spent, base.allocator_attempts),
            (end.work_spent, end.allocator_attempts)
        );
    }
}
#[test]
fn n7d2_r_actual_ranked_solve_late_one_shorts() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, pins, owners, work, code, dim) in [
        (247, 7, 8, 100000, C::ResidentLimit, D::ResidentBytes),
        (248, 6, 8, 100000, C::MetadataLimit, D::PinSlots),
        (248, 7, 6, 100000, C::MetadataLimit, D::OwnerSlots),
        (248, 7, 8, 4798, C::WorkLimit, D::WorkCredits),
    ] {
        let (c, l) = ctx(res, pins, owners, 3, work);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 3, 2, &NO).unwrap();
        let b = j.import_f64(&B, &NO).unwrap().0;
        let base = c.snapshot().unwrap();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(|p| {
                assert!(!matches!(
                    p,
                    TestPoint::NativeDenseQrBeforeNative { .. }
                        | TestPoint::NativeDenseQrPoll {
                            phase: QrPhaseV1::ScanChunk,
                            ..
                        }
                ))
            }))
        });
        let e = j
            .solve_native_dense_qr_ranked_v2(&a, &f, &b, 2, &NO)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.common.reserved_work, 0);
        assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
        assert!(
            matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim))
        );
        assert!(e.rank_progress.is_none());
        let end = c.snapshot().unwrap();
        clean(base, end);
        assert_eq!(
            (base.work_spent, base.allocator_attempts),
            (end.work_spent, end.allocator_attempts)
        );
    }
}
