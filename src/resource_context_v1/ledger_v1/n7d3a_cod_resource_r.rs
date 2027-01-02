//! Direct actual ledger resource checks; frozen before E. Child ledger_v1.rs.
use super::*;
use crate::matrix::qr_v1::{QrPhaseV1, QrStageV1};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 12] = [0., 4., 0., 0., 0., 0., 2., 0., 0., 4., 0., 0.];
const B: [f64; 8] = [3., 4., 2., 0., -4., 8., -2., 0.];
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
fn no_debit(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    clean(b, a);
    assert_eq!(
        (a.work_spent, a.allocator_attempts),
        (b.work_spent, b.allocator_attempts)
    );
}
#[test]
fn n7d3a_r_actual_virtual_view_three_factor_two_result_owners() {
    use NativeDenseQrRoleV1::*;
    let (c, l) = ctx(32768, 11, 11, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, pr) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let fd = f.descriptor();
    assert_eq!(fd.rank.numerical_rank, 2);
    assert_ne!(f.words()[1].to_bits(), 0);
    // A genuine nonzero packed reflector is at T[0,1]'s forbidden source address.
    // Build independently expected logical transcript: actual packed upper entries or raw canonical +0.
    let mut preimage = b"NV-A04-QR-COD-T-v1\0".to_vec();
    for n in [4u64, 3, 2] {
        preimage.extend(n.to_le_bytes());
    }
    preimage.extend(fd.common.source_digest);
    preimage.extend(fd.common.factor_digest);
    assert_eq!(preimage.len(), 107);
    for i in 0..2 {
        for j in 0..3 {
            let bits = if j < i {
                0
            } else {
                f.words()[j * 4 + i].to_bits()
            };
            preimage.extend(bits.to_le_bytes());
        }
    }
    let expected = crate::content_digest::sha256(&preimage);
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
    let (cod, r) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let post = c.snapshot().unwrap();
    let d = cod.descriptor();
    let sec = d.secondary.unwrap();
    let s = r.secondary.unwrap();
    assert_eq!(d.primary, fd);
    assert_eq!(r.descriptor, d);
    assert_eq!(s.descriptor, sec);
    assert_eq!((sec.m, sec.n), (3, 2));
    assert_eq!(sec.source_owner_id, fd.common.factor_owner_ids[0]);
    assert_eq!(sec.source_capacity_bytes, 96);
    assert_eq!(sec.source_digest, expected);
    assert_eq!(
        (
            r.view_counts.stored_reads,
            r.view_counts.implicit_zero_reads
        ),
        (10, 2)
    );
    assert_eq!((s.counts.owner_scan_words, s.counts.affine_reads), (12, 12));
    assert_eq!(r.reserved_work, 2800);
    assert_eq!(s.reserved_work, r.reserved_work);
    assert_eq!(s.requested_bytes, [48, 16, 16]);
    assert_eq!(s.actual_capacity_bytes, [48, 16, 16]);
    assert_eq!(
        (
            post.work_spent - base.work_spent,
            post.committed_bytes - base.committed_bytes,
            post.allocator_attempts - base.allocator_attempts
        ),
        (2800, 80, 3)
    );
    assert_eq!(
        (
            post.live_owners - base.live_owners,
            post.live_pin_slots - base.live_pin_slots,
            post.live_reservations
        ),
        (3, 3, 0)
    );
    let ptrs = [
        cod.words().unwrap().as_ptr() as usize,
        cod.tau().unwrap().as_ptr() as usize,
        cod.permutation().unwrap().as_ptr() as usize,
    ];
    assert_eq!(
        trace.borrow().as_slice(),
        &[
            (Packed, 6, 48, 6, 48, ptrs[0]),
            (Tau, 2, 16, 2, 16, ptrs[1]),
            (Permutation, 2, 16, 2, 16, ptrs[2])
        ]
    );
    for id in sec.factor_owner_ids {
        assert!(!fd.common.factor_owner_ids.contains(&id));
    }
    let tracked = cod.share();
    let alias = tracked.clone();
    assert!(tracked.same_owner(&alias));
    drop(cod);
    let before = c.snapshot().unwrap();
    let cod = j
        .pin_native_dense_qr_cod_factor_v1(&alias, &a, &f, &NO)
        .unwrap();
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent,
            after.allocator_attempts,
            after.committed_bytes
        ),
        (
            before.work_spent,
            before.allocator_attempts,
            before.committed_bytes
        )
    );
    assert_eq!(
        [
            cod.words().unwrap().as_ptr() as usize,
            cod.tau().unwrap().as_ptr() as usize,
            cod.permutation().unwrap().as_ptr() as usize
        ],
        ptrs
    );
    let b = j.import_f64(&B, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let (out, rr) = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
        .unwrap();
    let end = c.snapshot().unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert_eq!(rr.factor, d);
    assert_eq!(rr.common.factor, fd.common);
    assert_eq!(rr.common.reserved_work, 2325);
    assert_eq!(
        (
            end.work_spent - base.work_spent,
            end.committed_bytes - base.committed_bytes,
            end.allocator_attempts - base.allocator_attempts
        ),
        (2325, 64, 3)
    );
    assert_eq!(rr.common.requested_bytes, [32, 48, 16]);
    assert_eq!(rr.common.actual_capacity_bytes, [32, 48, 16]);
    assert_eq!(
        rr.common.distinct_input_bytes,
        96 + 96 + 24 + 24 + 48 + 16 + 16 + 64
    );
    assert_eq!(rr.common.counts.back_rows_completed, 0);
    assert_eq!(rr.common.counts.arithmetic.back_divide, 0);
    assert_eq!(rr.common.counts.scatter_words, 6);
    assert_eq!(rr.common.counts.output_init_words, 6);
    assert_eq!(
        (
            rr.cod_counts.gather_words,
            rr.cod_counts.gather_normalize_attempts,
            rr.cod_counts.gather_normalized_words,
            rr.cod_counts.forward_product_attempts,
            rr.cod_counts.forward_add_attempts,
            rr.cod_counts.forward_numerator_attempts,
            rr.cod_counts.forward_divide_attempts,
            rr.cod_counts.forward_rows_completed,
            rr.cod_counts.secondary_decisions,
            rr.cod_counts.copy_words,
            rr.cod_counts.cod_scatter_words
        ),
        (4, 4, 4, 2, 2, 4, 4, 4, 4, 6, 6)
    );
    for (x, y) in out
        .solution()
        .as_slice()
        .iter()
        .zip([0.5, 1., 0.5, 1., -1., 1.])
    {
        assert!((x - y).abs() < 2e-14);
    }
    assert_eq!(out.residual().as_slice(), &[3., 4.]);
    assert_ne!(out.solution().owner_id(), out.residual().owner_id());
    assert_eq!(trace.borrow()[3].0, Scratch);
    assert_eq!(
        trace.borrow()[4],
        (
            Output,
            6,
            48,
            6,
            48,
            out.solution().as_slice().as_ptr() as usize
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
            out.residual().as_slice().as_ptr() as usize
        )
    );
    assert_eq!(pr.rank, fd.rank);
}
#[test]
fn n7d3a_r_actual_zero_marker_and_wrong_source() {
    let (c, l) = ctx(32768, 12, 12, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&[-0.; 12], &NO).unwrap().0;
    let a2 = j.import_f64(&[-0.; 12], &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let b = j.import_f64(&B, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let (cod, r) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (end.work_spent - base.work_spent, end.allocator_attempts),
        (64, base.allocator_attempts)
    );
    assert_eq!(r.reserved_work, 64);
    assert!(r.secondary.is_none());
    assert!(cod.descriptor().secondary.is_none());
    assert!(cod.words().is_none() && cod.tau().is_none() && cod.permutation().is_none());
    assert_eq!(
        (
            r.view_counts.stored_reads,
            r.view_counts.implicit_zero_reads
        ),
        (0, 0)
    );
    let t = cod.share();
    drop(cod);
    let base = c.snapshot().unwrap();
    let cod = j
        .pin_native_dense_qr_cod_factor_v1(&t, &a, &f, &NO)
        .unwrap();
    no_debit(base, c.snapshot().unwrap());
    let base = c.snapshot().unwrap();
    let e = j.factor_native_dense_qr_cod_v1(&a2, &f, &NO).err().unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::WrongSource,
            ..
        }
    ));
    no_debit(base, c.snapshot().unwrap());
    let base = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_cod_v1(&a2, &f, &cod, &b, 2, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    no_debit(base, c.snapshot().unwrap());
    let (out, rr) = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
        .unwrap();
    assert_eq!(rr.common.reserved_work, 2019);
    assert_eq!(
        out.solution()
            .as_slice()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        [0; 6]
    );
    assert_eq!(rr.cod_counts, Default::default());
    assert_eq!(
        (
            rr.common.counts.back_rows_completed,
            rr.common.counts.scatter_words,
            rr.common.counts.reflector_applications
        ),
        (0, 0, 0)
    );
    assert_eq!(rr.common.counts.output_init_words, 6);
}
#[test]
fn n7d3a_r_actual_secondary_late_caps_and_solve_late_caps() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, pins, owners, work, code, dim) in [
        (319, 7, 7, 100000, C::ResidentLimit, D::ResidentBytes),
        (320, 6, 7, 100000, C::MetadataLimit, D::PinSlots),
        (320, 7, 6, 100000, C::MetadataLimit, D::OwnerSlots),
        (320, 7, 7, 6311, C::WorkLimit, D::WorkCredits),
    ] {
        factor_cap(res, pins, owners, work, code, dim);
    }
    for (res, pins, owners, work, code, dim) in [
        (479, 10, 11, 100000, C::ResidentLimit, D::ResidentBytes),
        (480, 9, 11, 100000, C::MetadataLimit, D::PinSlots),
        (480, 10, 9, 100000, C::MetadataLimit, D::OwnerSlots),
        (480, 10, 11, 8660, C::WorkLimit, D::WorkCredits),
    ] {
        solve_cap(res, pins, owners, work, code, dim);
    }
}
#[inline(never)]
fn factor_cap(
    res: u64,
    pins: u32,
    owners: u32,
    work: u128,
    code: ResourceLedgerCodeV1,
    dim: ResourceLedgerDimensionV1,
) {
    let (c, l) = ctx(res, pins, owners, 3, work);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let base = c.snapshot().unwrap();
    assert_eq!(base.committed_bytes, 240);
    assert_eq!(base.work_spent, 3512);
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
    let e = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).err().unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert_eq!(e.common.reserved_work, 0);
    assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
    assert!(
        matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim))
    );
    no_debit(base, c.snapshot().unwrap());
}
#[inline(never)]
fn solve_cap(
    res: u64,
    pins: u32,
    owners: u32,
    work: u128,
    code: ResourceLedgerCodeV1,
    dim: ResourceLedgerDimensionV1,
) {
    let (c, l) = ctx(res, pins, owners, 3, work);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let b = j.import_f64(&B, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    assert_eq!(base.committed_bytes, 384);
    assert_eq!(base.work_spent, 6336);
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
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert_eq!(e.common.reserved_work, 0);
    assert_eq!(e.common.actual_capacity_bytes, [None; 3]);
    assert!(
        matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim))
    );
    no_debit(base, c.snapshot().unwrap());
}
#[test]
fn n7d3a_r_actual_secondary_hash_pack_commit_and_solve_phase_cuts() {
    use QrPhaseV1::*;
    for phase in [
        SourceColumnChunk,
        SourceFinalize,
        PackColumnChunk,
        FactorHeader,
        FactorFinalize,
        Commit,
    ] {
        factor_cut(phase);
    }
    for phase in [
        CodGatherChunk,
        CodForwardRow,
        CodForwardTermChunk,
        CodReverseDecision,
        CodReverseDotChunk,
        CodReverseUpdateChunk,
        CodCopyChunk,
        CodScatterChunk,
        BeforeAdoptX,
        BeforeAdoptResidual,
        Commit,
    ] {
        solve_cut(phase);
    }
}
#[inline(never)]
fn factor_cut(phase: QrPhaseV1) {
    let (c, l) = ctx(32768, 10, 11, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let trace = Rc::new(RefCell::new(Vec::new()));
    let t = trace.clone();
    let cx = c.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| match p {
            TestPoint::NativeDenseQrPoll {
                stage: QrStageV1::Factor,
                phase: x,
                ..
            } if x == phase => {
                h.set(true);
                cc.store(true, Ordering::Release);
            }
            TestPoint::NativeDenseQrAfterVecDrop { role, prepared } => {
                let s = cx.snapshot().unwrap();
                t.borrow_mut()
                    .push((role, prepared, s.pending_bytes, s.live_reservations));
            }
            _ => {}
        }))
    });
    let e = j
        .factor_native_dense_qr_cod_v1(&a, &f, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 2800);
    assert_eq!(e.stage, NativeDenseQrCodStageV1::Factor);
    assert!(e.cod_counts.is_none());
    let v = e.view_counts.unwrap();
    assert_eq!(
        (v.stored_reads, v.implicit_zero_reads),
        match phase {
            QrPhaseV1::SourceColumnChunk => (0, 0),
            QrPhaseV1::SourceFinalize | QrPhaseV1::PackColumnChunk => (5, 1),
            _ => (10, 2),
        }
    );
    let NativeDenseQrCauseV1::Lower(err) = e.common.cause else {
        panic!("{e:?}")
    };
    assert_eq!((err.code, err.phase), ("R_CANCELLED", phase));
    let after = c.snapshot().unwrap();
    clean(base, after);
    assert_eq!(after.work_spent - base.work_spent, 2800);
    assert!(
        trace
            .borrow()
            .iter()
            .all(|x| x.2 > base.pending_bytes && x.3 > base.live_reservations)
    );
    if matches!(
        phase,
        QrPhaseV1::PackColumnChunk
            | QrPhaseV1::FactorHeader
            | QrPhaseV1::FactorFinalize
            | QrPhaseV1::Commit
    ) {
        assert_eq!(trace.borrow().len(), 3);
    }
}
#[inline(never)]
fn solve_cut(phase: QrPhaseV1) {
    let (c, l) = ctx(32768, 10, 11, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let b = j.import_f64(&B, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let trace = Rc::new(RefCell::new(Vec::new()));
    let t = trace.clone();
    let cx = c.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| match p {
            TestPoint::NativeDenseQrPoll {
                stage: QrStageV1::Solve,
                phase: x,
                ..
            } if x == phase => {
                h.set(true);
                cc.store(true, Ordering::Release);
            }
            TestPoint::NativeDenseQrAfterVecDrop { role, prepared } => {
                let s = cx.snapshot().unwrap();
                t.borrow_mut()
                    .push((role, prepared, s.pending_bytes, s.live_reservations));
            }
            _ => {}
        }))
    });
    let e = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 2325);
    assert_eq!(e.stage, NativeDenseQrCodStageV1::Solve);
    assert!(e.view_counts.is_none());
    let v = e.cod_counts.unwrap();
    use QrPhaseV1::*;
    match phase {
        CodGatherChunk => assert_eq!(v.gather_words, 0),
        CodForwardRow => assert_eq!(
            (v.gather_normalized_words, v.forward_rows_completed),
            (2, 0)
        ),
        CodForwardTermChunk => assert_eq!(
            (
                v.forward_rows_completed,
                v.forward_product_attempts,
                v.forward_divide_attempts
            ),
            (1, 0, 1)
        ),
        CodReverseDecision => assert_eq!((v.forward_rows_completed, v.secondary_decisions), (2, 0)),
        CodReverseDotChunk | CodReverseUpdateChunk => assert_eq!(
            (
                v.forward_rows_completed,
                v.secondary_decisions,
                v.secondary_applications,
                v.secondary_identity_skips
            ),
            (2, 2, 1, 1)
        ),
        CodCopyChunk => assert_eq!((v.secondary_decisions, v.copy_words), (2, 0)),
        CodScatterChunk => assert_eq!((v.copy_words, v.cod_scatter_words), (3, 0)),
        BeforeAdoptX | BeforeAdoptResidual | Commit => assert_eq!(
            (v.forward_rows_completed, v.cod_scatter_words, v.copy_words),
            (4, 6, 6)
        ),
        _ => unreachable!(),
    }
    let NativeDenseQrCauseV1::Lower(err) = e.common.cause else {
        panic!("{e:?}")
    };
    assert_eq!((err.code, err.phase), ("R_CANCELLED", phase));
    assert_eq!(err.counts_prefix.back_rows_completed, 0);
    let after = c.snapshot().unwrap();
    clean(base, after);
    assert_eq!(after.work_spent - base.work_spent, 2325);
    for role in [NativeDenseQrRoleV1::Output, NativeDenseQrRoleV1::Residual] {
        let d = trace.borrow();
        let x = d.iter().find(|x| x.0 == role).unwrap();
        assert!(x.2 > base.pending_bytes && x.3 > base.live_reservations);
    }
}
#[test]
fn n7d3a_r_actual_reservation_pressure_no_pay_then_retry() {
    let (c, l) = ctx(32768, 10, 11, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let hold = j.reserve_host(8, 0, &NO).unwrap();
    let before = c.snapshot().unwrap();
    let e = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).err().unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(
        matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.dimension==Some(ResourceLedgerDimensionV1::ReservationSlots))
    );
    no_debit(before, c.snapshot().unwrap());
    drop(hold);
    let (cod, r) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    assert_eq!(r.reserved_work, 2800);
    let b = j.import_f64(&B, &NO).unwrap().0;
    let hold = j.reserve_host(8, 0, &NO).unwrap();
    let before = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    assert!(
        matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.dimension==Some(ResourceLedgerDimensionV1::ReservationSlots))
    );
    no_debit(before, c.snapshot().unwrap());
    drop(hold);
    let (_, r) = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
        .unwrap();
    assert_eq!(r.common.reserved_work, 2325);
}
#[test]
fn n7d3a_r_actual_zero_cancel_after_metadata_fee() {
    let (c, l) = ctx(32768, 4, 4, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&[-0.; 12], &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 4, 3, &NO).unwrap();
    let base = c.snapshot().unwrap();
    let cancelled = AtomicBool::new(true);
    let e = j
        .factor_native_dense_qr_cod_v1(&a, &f, &cancelled)
        .err()
        .unwrap();
    assert_eq!(e.common.reserved_work, 0);
    no_debit(base, c.snapshot().unwrap());
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| match p {
            TestPoint::NativeDenseQrPoll {
                stage: QrStageV1::Factor,
                phase: QrPhaseV1::CodZeroPublish,
                ..
            } => {
                h.set(true);
                cc.store(true, Ordering::Release);
            }
            TestPoint::NativeDenseQrBeforeNative { .. } => {
                panic!("zero marker has no numeric allocation")
            }
            _ => {}
        }))
    });
    let e = j
        .factor_native_dense_qr_cod_v1(&a, &f, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 64);
    assert_eq!(e.stage, NativeDenseQrCodStageV1::Factor);
    assert_eq!(e.view_counts.unwrap(), Default::default());
    assert!(e.cod_counts.is_none());
    let NativeDenseQrCauseV1::Lower(err) = e.common.cause else {
        panic!("{e:?}")
    };
    assert_eq!(
        (err.code, err.phase, err.counts_prefix.polls),
        ("R_CANCELLED", QrPhaseV1::CodZeroPublish, 1)
    );
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (end.work_spent - base.work_spent, end.allocator_attempts),
        (64, base.allocator_attempts)
    );
}
