//! Actual wide rank marker, owners, last viable row pivot, scratch extension
//! and real paid cuts. Child ledger_v1.rs.
use super::*;
use crate::matrix::qr_v1::{QrPhaseV1, QrRankReasonV2, QrStageV1};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 6] = [4., 0., 4., 0., 0., 2.];
const B: [f64; 4] = [4., 2., 8., -2.];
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
fn clean(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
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
    assert_eq!(b.health, ResourceLedgerHealthV1::Ready);
}
fn no_debit(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    clean(a, b);
    assert_eq!(
        (a.work_spent, a.allocator_attempts),
        (b.work_spent, b.allocator_attempts)
    );
}
#[test]
fn n7d4a_r_actual_full_row_rank_last_pivot_and_wide_cod_owners() {
    use NativeDenseQrRoleV1::*;
    let (c, l) = ctx(344, 10, 10, 3, 7861);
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
    let (f, r) = j.factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO).unwrap();
    let fd = f.descriptor();
    assert_eq!(
        (
            fd.rank.numerical_rank,
            fd.rank.rank_reason,
            fd.rank.stopping_pivot_norm_bits
        ),
        (2, QrRankReasonV2::FullRowRank, None)
    );
    assert_eq!(fd.rank.original_scale_bits, 4.0f64.to_bits());
    assert_eq!(r.rank_tail_words, 1);
    assert_eq!(
        (
            r.common.counts.pivots_completed,
            r.common.counts.candidate_norms,
            r.common.counts.full_column_swap_pairs,
            r.common.counts.permutation_swaps
        ),
        (2, 5, 2, 1)
    );
    assert_eq!(f.permutation(), &[0, 2, 1]);
    assert_eq!(f.words(), &[1., 0., 0., 0.5, 1., 0.]);
    assert_eq!(
        f.tau().iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        [0; 3]
    );
    assert_eq!(r.common.reserved_work, 2876);
    assert_eq!(r.common.requested_bytes, [48, 24, 24]);
    assert_eq!(r.common.actual_capacity_bytes, [48, 24, 24]);
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            after.work_spent - base.work_spent,
            after.committed_bytes - base.committed_bytes,
            after.allocator_attempts - base.allocator_attempts
        ),
        (2876, 96, 3)
    );
    let mut raw = b"NV-A04-QR-CP-Rank-v2\0".to_vec();
    for x in [2, 3, fd.common.scale_bits, fd.common.rank_threshold_bits] {
        raw.extend(x.to_le_bytes());
    }
    raw.extend(fd.common.source_digest);
    for x in [
        2,
        3,
        fd.rank.original_scale_bits,
        0,
        fd.common.initial_max_norm_bits,
    ] {
        raw.extend(x.to_le_bytes());
    }
    assert_eq!(raw.len(), 125);
    for w in f.permutation() {
        raw.extend(w.to_le_bytes());
    }
    for w in f.tau().iter().chain(f.words()) {
        raw.extend(w.to_bits().to_le_bytes());
    }
    assert_eq!(fd.common.factor_digest, crate::content_digest::sha256(&raw));
    let s = f.share();
    drop(f);
    let f = j.pin_native_dense_qr_ranked_factor_v2(&s, &NO).unwrap();
    assert_eq!(f.descriptor(), fd);
    let base = c.snapshot().unwrap();
    let (cod, r) = j
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 2, &NO)
        .unwrap();
    let after = c.snapshot().unwrap();
    assert_eq!(
        (
            r.reserved_work,
            r.view_counts.stored_reads,
            r.view_counts.implicit_zero_reads
        ),
        (2794, 10, 2)
    );
    assert_eq!(
        (
            after.work_spent - base.work_spent,
            after.committed_bytes - base.committed_bytes,
            after.allocator_attempts - base.allocator_attempts
        ),
        (2794, 80, 3)
    );
    let cd = cod.descriptor();
    assert_eq!(cd.primary, fd);
    assert_eq!(cd.secondary.unwrap().source_capacity_bytes, 48);
    assert_eq!(r.secondary.unwrap().counts.owner_scan_words, 6);
    let t = cod.share();
    drop(cod);
    let cod = j
        .pin_native_dense_qr_cod_factor_v1(&t, &a, &f, &NO)
        .unwrap();
    assert!(t.same_owner(&cod.share()));
    let b = j.import_f64(&B, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let (o, r) = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
        .unwrap();
    let end = c.snapshot().unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert_eq!(r.common.reserved_work, 2161);
    assert_eq!(r.common.requested_bytes, [24, 48, 16]);
    assert_eq!(r.common.actual_capacity_bytes, [24, 48, 16]);
    assert_eq!(r.common.distinct_input_bytes, 256);
    assert_eq!(
        (
            end.work_spent - base.work_spent,
            end.committed_bytes - base.committed_bytes,
            end.allocator_attempts - base.allocator_attempts
        ),
        (2161, 64, 3)
    );
    assert_eq!(end.peak_resident_bytes, 344);
    assert_eq!(end.work_spent, 7861);
    assert_eq!(
        (
            r.cod_counts.copy_words,
            r.cod_counts.cod_scatter_words,
            r.common.counts.back_rows_completed
        ),
        (6, 6, 0)
    );
    assert_eq!(
        o.residual()
            .as_slice()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        [0; 2]
    );
    for (x, y) in o
        .solution()
        .as_slice()
        .iter()
        .zip([0.5, 0.5, 1., 1., 1., -1.])
    {
        assert!((x - y).abs() < 2e-14);
    }
    let tr = trace.borrow();
    assert_eq!(tr.len(), 9);
    assert_eq!((tr[6].0, tr[6].1, tr[6].2), (Scratch, 3, 24));
    assert_eq!(
        tr[7],
        (
            Output,
            6,
            48,
            6,
            48,
            o.solution().as_slice().as_ptr() as usize
        )
    );
    assert_eq!(
        tr[8],
        (
            Residual,
            2,
            16,
            2,
            16,
            o.residual().as_slice().as_ptr() as usize
        )
    );
    assert_ne!(o.solution().owner_id(), o.residual().owner_id());
}
#[test]
fn n7d4a_r_actual_rect_shape_auth_and_cap_no_numeric_debit() {
    use NativeDenseQrSourceCodeV1 as C;
    let (c, l) = ctx(32768, 12, 12, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let z = j.import_f64(&A, &NO).unwrap().0;
    let b = j.import_f64(&B, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let e = j.factor_native_dense_qr_v1(&a, 2, 3, &NO).err().unwrap();
    assert!(matches!(
        e.cause,
        NativeDenseQrCauseV1::Source { code: C::Shape, .. }
    ));
    assert_eq!(e.reserved_work, 0);
    no_debit(base, c.snapshot().unwrap());
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO).unwrap();
    let base = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_ranked_v2(&a, &f, &b, 2, &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source { code: C::Shape, .. }
    ));
    assert_eq!(e.common.reserved_work, 0);
    no_debit(base, c.snapshot().unwrap());
    let base = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_ranked_v2(&z, &f, &b, 2, &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.common.cause,
        NativeDenseQrCauseV1::Source {
            code: C::WrongSource,
            ..
        }
    ));
    assert_eq!(e.common.reserved_work, 0);
    no_debit(base, c.snapshot().unwrap());
    for (a, k, code, need, cap) in [
        (&a, 3, C::RankCapacity, Some(3), Some(2)),
        (&a, 1, C::RankCapacity, Some(2), Some(1)),
        (&z, 3, C::WrongSource, None, None),
    ] {
        let base = c.snapshot().unwrap();
        let e = j
            .factor_native_dense_qr_cod_with_rank_cap_v1(a, &f, k, &NO)
            .err()
            .unwrap();
        assert_eq!(e.common.reserved_work, 0);
        assert!(
            matches!(e.common.cause,NativeDenseQrCauseV1::Source{code:c,need:n,cap:p}if(c,n,p)==(code,need,cap))
        );
        no_debit(base, c.snapshot().unwrap());
    }
}
#[test]
fn n7d4a_r_actual_wide_zero_marker_scratch_stays_m() {
    let (c, l) = ctx(256, 7, 7, 3, 5000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&[-0.; 6], &NO).unwrap().0;
    let (f, r) = j.factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO).unwrap();
    assert_eq!(r.rank.rank_reason, QrRankReasonV2::ZeroScale);
    assert_eq!(r.rank_tail_words, 3);
    let base = c.snapshot().unwrap();
    let (cod, r) = j
        .factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, 0, &NO)
        .unwrap();
    let end = c.snapshot().unwrap();
    assert_eq!(r.reserved_work, 64);
    assert!(r.secondary.is_none());
    clean(base, end);
    assert_eq!(
        (end.work_spent - base.work_spent, end.allocator_attempts),
        (64, base.allocator_attempts)
    );
    let b = j.import_f64(&[3., 4., 0., 2.], &NO).unwrap().0;
    let (o, r) = j
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 2, &NO)
        .unwrap();
    assert_eq!(r.common.reserved_work, 1931);
    assert_eq!(r.common.requested_bytes, [16, 48, 16]);
    assert_eq!(r.common.actual_capacity_bytes, [16, 48, 16]);
    assert_eq!(r.cod_counts, Default::default());
    assert_eq!(
        o.solution()
            .as_slice()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        [0; 6]
    );
    assert_eq!(o.residual().as_slice(), &[5., 2.]);
    assert_eq!(c.snapshot().unwrap().peak_resident_bytes, 256);
}
fn big() -> Vec<f64> {
    let mut a = vec![0.; 518];
    a[0] = 4.;
    a[2] = 4.;
    a[517] = 2.;
    a
}
#[test]
fn n7d4a_r_actual_full_row_rank_second_tau_padding_cancel() {
    let (c, l) = ctx(32768, 4, 4, 3, 200000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&big(), &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let hh = hit.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let dd = drops.clone();
    let cx = c.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| match p {
            TestPoint::NativeDenseQrRankTailChunk {
                offset,
                elements,
                rank,
                counts,
                padded_words,
            } => {
                assert_eq!((rank, counts.pivots_completed), (2, 2));
                if offset == 258 {
                    assert_eq!((elements, padded_words), (1, 256));
                    hh.set(true);
                    cc.store(true, Ordering::Release);
                } else {
                    assert_eq!((offset, elements, padded_words), (2, 256, 0));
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
        .factor_native_dense_qr_ranked_v2(&a, 2, 259, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 74562);
    let p = e.rank_progress.unwrap();
    assert_eq!((p.completed_rank, p.padded_words), (2, 256));
    let d = p.decision.unwrap();
    assert_eq!(
        (d.numerical_rank, d.rank_reason, d.stopping_pivot_norm_bits),
        (2, QrRankReasonV2::FullRowRank, None)
    );
    let NativeDenseQrCauseV1::Lower(q) = e.common.cause else {
        panic!("{e:?}")
    };
    assert_eq!((q.code, q.phase), ("R_CANCELLED", QrPhaseV1::RankTailChunk));
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 74562);
    assert_eq!(drops.borrow().len(), 3);
    assert!(
        drops
            .borrow()
            .iter()
            .all(|x| !x.1 && x.2 > base.pending_bytes && x.3 > base.live_reservations)
    );
}
#[test]
fn n7d4a_r_actual_wide_full_swap_second_chunk_prefix() {
    // Genuine physical width exceeds rows; best later column causes entire
    // 257-row swap. Cancel before second chunk, before permutation exchange.
    let (c, l) = ctx(2_000_000, 4, 4, 3, 200_000_000);
    let j = c.open_job(l, &NO).unwrap();
    let mut a = vec![0.; 257 * 258];
    a[0] = 2.;
    a[257 * 257] = 4.;
    let a = j.import_f64(&a, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| {
            if let TestPoint::NativeDenseQrPoll {
                stage: QrStageV1::Factor,
                phase: QrPhaseV1::FullSwapChunk,
                coords,
                counts,
            } = p
            {
                assert_eq!(coords.col, Some(257));
                if coords.row == Some(256) {
                    assert_eq!(
                        (
                            counts.full_column_swap_pairs,
                            counts.permutation_swaps,
                            counts.pivots_completed
                        ),
                        (256, 0, 0)
                    );
                    h.set(true);
                    cc.store(true, Ordering::Release);
                }
            }
        }))
    });
    let e = j
        .factor_native_dense_qr_ranked_v2(&a, 257, 258, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(e.common.reserved_work, 101463362);
    let p = e.rank_progress.unwrap();
    assert_eq!((p.completed_rank, p.padded_words), (0, 0));
    assert!(p.decision.is_none());
    let NativeDenseQrCauseV1::Lower(q) = e.common.cause else {
        panic!("{e:?}")
    };
    assert_eq!(
        (q.code, q.phase, q.row, q.col),
        (
            "R_CANCELLED",
            QrPhaseV1::FullSwapChunk,
            Some(256),
            Some(257)
        )
    );
    assert_eq!(
        (
            q.counts_prefix.full_column_swap_pairs,
            q.counts_prefix.permutation_swaps
        ),
        (256, 0)
    );
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 101463362);
}
#[test]
fn n7d4a_r_actual_wide_copy_scatter_and_pair_cancel() {
    for cut in 0..4 {
        wide_cut(cut);
    }
}
#[inline(never)]
fn wide_cut(cut: usize) {
    use NativeDenseQrRoleV1::{Output, Residual, Scratch};
    let (c, l) = ctx(32768, 10, 10, 3, 200000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&big(), &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 2, 259, &NO).unwrap();
    let (cod, r) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    assert_eq!(r.reserved_work, 44287);
    let b = j.import_f64(&[4., 2.], &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let dd = drops.clone();
    let cx = c.clone();
    let scratch = Rc::new(Cell::new(0));
    let ss = scratch.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |p| {
            let selected = match p {
                TestPoint::NativeDenseQrAfterNative {
                    role: Scratch,
                    requested_bytes,
                    actual_capacity_bytes,
                    ..
                } => {
                    assert_eq!(requested_bytes, 2072);
                    assert_eq!(actual_capacity_bytes, 2072);
                    ss.set(actual_capacity_bytes);
                    false
                }
                TestPoint::NativeDenseQrPoll {
                    stage: QrStageV1::Solve,
                    phase,
                    coords,
                    ..
                } if coords.row == Some(256)
                    && ((cut == 0 && phase == QrPhaseV1::CodCopyChunk)
                        || (cut == 1 && phase == QrPhaseV1::CodScatterChunk)) =>
                {
                    true
                }
                TestPoint::NativeDenseQrBeforeAdoptChunk {
                    role: Output,
                    offset: 256,
                    elements,
                    counts,
                } if cut == 2 => {
                    assert_eq!(elements, 3);
                    assert_eq!(counts.output_adopt_scan_words, 256);
                    assert_eq!(counts.scatter_words, 259);
                    true
                }
                TestPoint::NativeDenseQrBeforeCommit {
                    stage: QrStageV1::Solve,
                    counts,
                    ..
                } if cut == 3 => {
                    assert_eq!((counts.output_adoptions, counts.residual_adoptions), (1, 1));
                    true
                }
                TestPoint::NativeDenseQrAfterVecDrop { role, prepared } => {
                    let s = cx.snapshot().unwrap();
                    dd.borrow_mut()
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
        .solve_native_dense_qr_cod_v1(&a, &f, &cod, &b, 1, &cancel)
        .err()
        .unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(hit.get());
    assert_eq!(scratch.get(), 2072);
    assert_eq!(e.common.reserved_work, 25284);
    let v = e.cod_counts.unwrap();
    assert_eq!(
        (v.copy_words, v.cod_scatter_words),
        match cut {
            0 => (256, 0),
            1 => (259, 256),
            _ => (259, 259),
        }
    );
    if cut < 3 {
        let NativeDenseQrCauseV1::Lower(q) = e.common.cause else {
            panic!("{e:?}")
        };
        assert_eq!(q.code, "R_CANCELLED");
        assert_eq!(
            q.phase,
            match cut {
                0 => QrPhaseV1::CodCopyChunk,
                1 => QrPhaseV1::CodScatterChunk,
                _ => QrPhaseV1::BeforeAdoptX,
            }
        );
    } else {
        assert!(
            matches!(e.common.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
        );
    }
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(end.work_spent - base.work_spent, 25284);
    assert_eq!(end.allocator_attempts - base.allocator_attempts, 3);
    for role in [Output, Residual] {
        let d = drops.borrow();
        let x = d.iter().find(|x| x.0 == role).unwrap();
        assert!(x.2 > base.pending_bytes && x.3 > base.live_reservations);
        if cut == 3 {
            assert!(x.1);
        }
    }
}
#[test]
fn n7d4a_r_actual_wide_solve_resident_and_work_one_short() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, work, pins, owners, code, dim) in [
        (343, 7861, 10, 10, C::ResidentLimit, D::ResidentBytes),
        (344, 7860, 10, 10, C::WorkLimit, D::WorkCredits),
        (344, 7861, 9, 10, C::MetadataLimit, D::PinSlots),
        (344, 7861, 10, 9, C::MetadataLimit, D::OwnerSlots),
    ] {
        wide_cap(res, work, pins, owners, code, dim);
    }
}
#[inline(never)]
fn wide_cap(
    res: u64,
    work: u128,
    pins: u32,
    owners: u32,
    code: ResourceLedgerCodeV1,
    dim: ResourceLedgerDimensionV1,
) {
    let (c, l) = ctx(res, pins, owners, 3, work);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_ranked_v2(&a, 2, 3, &NO).unwrap();
    let (cod, _) = j.factor_native_dense_qr_cod_v1(&a, &f, &NO).unwrap();
    let b = j.import_f64(&B, &NO).unwrap().0;
    let base = c.snapshot().unwrap();
    assert_eq!((base.committed_bytes, base.work_spent), (256, 5700));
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
