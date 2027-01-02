//! Actual QR owner/pointer, dual commit, work and rollback. No synthetic receipts.
use super::*;
use crate::matrix::qr_v1::{self as old, QrPhaseV1, QrStageV1};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const A: [f64; 6] = [4., 0., 0., 0., 2., 0.];
const B: [f64; 6] = [4., 2., 3., 8., -2., -4.];
const X: [f64; 4] = [1., 1., 2., -1.];
const R: [f64; 2] = [3., 4.];
fn limits(res: u64, work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: res,
        work_credits: work,
        payload_bytes: 32768,
        disk_bytes: 0,
        workers: 1,
    }
}
fn ctx(
    res: u64,
    pins: u32,
    owners: u32,
    reservations: u32,
    work: u128,
) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = limits(res, work);
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(ResourceLimitsV1 { workers: 2, ..l }),
            LedgerSlotsV1 {
                jobs: 2,
                owners,
                pins,
                reservations,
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
fn n7d1_r_direct_actual_factor_three_and_two_atomic_outputs() {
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
    let pre = c.snapshot().unwrap();
    let (f, fr) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
    let mid = c.snapshot().unwrap();
    assert_eq!(
        (
            mid.work_spent - pre.work_spent,
            mid.committed_bytes - pre.committed_bytes,
            mid.allocator_attempts - pre.allocator_attempts
        ),
        (2594, 80, 3)
    );
    assert_eq!(
        (mid.live_owners, mid.live_pin_slots, mid.live_reservations),
        (4, 4, 0)
    );
    assert_eq!(fr.reserved_work, 2594);
    assert_eq!(fr.requested_bytes, [48, 16, 16]);
    assert_eq!(fr.actual_capacity_bytes, [48, 16, 16]);
    let af = crate::matrix::factor_native::NativeAffine {
        owner: &A,
        rows: 3,
        cols: 2,
        offset: 0,
        strides: [1, 3],
    };
    let mut oc = old::Context::<u32>::new(QrStageV1::Factor);
    let fq = old::factor_price(&oc, 3, 2, 6).unwrap();
    let of = old::factor_kernel(&af, &fq, &mut oc, &mut |_, _| false).unwrap();
    let (w, t, p) = of.witness();
    assert_eq!(f.words(), w);
    assert_eq!(f.tau(), t);
    assert_eq!(f.permutation(), p);
    let d = f.descriptor();
    assert_eq!(d.source_digest, of.source_digest());
    assert_eq!(d.factor_digest, of.factor_digest());
    assert_eq!(fr.descriptor, d);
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
    let tracked = f.share();
    let alias = tracked.clone();
    assert!(tracked.same_owner(&alias));
    drop(f);
    let f = j.pin_native_dense_qr_factor(&alias, &NO).unwrap();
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
    let (o, sr) = j.solve_native_dense_qr_v1(&a, &f, &b, 2, &NO).unwrap();
    let post = c.snapshot().unwrap();
    assert_eq!(o.solution().as_slice(), &X);
    assert_eq!(o.residual().as_slice(), &R);
    assert_eq!(
        (
            post.work_spent - pre.work_spent,
            post.committed_bytes - pre.committed_bytes,
            post.allocator_attempts - pre.allocator_attempts
        ),
        (1961, 48, 3)
    );
    assert_eq!(
        (
            post.live_owners,
            post.live_pin_slots,
            post.live_reservations
        ),
        (7, 7, 0)
    );
    assert_eq!(sr.requested_bytes, [24, 32, 16]);
    assert_eq!(sr.actual_capacity_bytes, [24, 32, 16]);
    assert_eq!(sr.reserved_work, 1961);
    assert_eq!(sr.factor, d);
    assert_ne!(sr.output_owner_id, sr.residual_owner_id);
    assert_eq!(sr.output_owner_id, o.solution().owner_id());
    assert_eq!(sr.residual_owner_id, o.residual().owner_id());
    assert_eq!(sr.distinct_input_bytes, 176);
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
    let t = o.share();
    let q = t.clone();
    assert!(q.same_owner(&t));
    assert!(!q.solution().same_owner(q.residual()));
    assert!(q.solution().same_owner(t.solution()));
    assert!(q.residual().same_owner(t.residual()));
    let pp = [
        o.solution().as_slice().as_ptr(),
        o.residual().as_slice().as_ptr(),
    ];
    drop(o);
    let base = c.snapshot().unwrap();
    let z = j.pin_native_dense_qr_result(&q, &NO).unwrap();
    assert_eq!(
        [
            z.solution().as_slice().as_ptr(),
            z.residual().as_slice().as_ptr()
        ],
        pp
    );
    drop(z);
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (end.work_spent, end.allocator_attempts),
        (base.work_spent, base.allocator_attempts)
    );
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
}
#[test]
fn n7d1_r_actual_qr_wrong_source_and_result_foreign_job() {
    let (c, l) = ctx(32768, 14, 16, 6, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let other = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let z = j.import_f64(&A, &NO).unwrap().0;
    let b = j.import_f64(&B, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
    let before = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_v1(&z, &f, &b, 2, &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::WrongSource,
            ..
        }
    ));
    assert_eq!(e.reserved_work, 0);
    let after = c.snapshot().unwrap();
    clean(before, after);
    assert_eq!(
        (before.work_spent, before.allocator_attempts),
        (after.work_spent, after.allocator_attempts)
    );
    let (out, _) = j.solve_native_dense_qr_v1(&a, &f, &b, 2, &NO).unwrap();
    let t = out.share();
    let base = c.snapshot().unwrap();
    let e = other.pin_native_dense_qr_result(&t, &NO).err().unwrap();
    assert!(matches!(
        e.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::WrongJob,
            ..
        }
    ));
    let after = c.snapshot().unwrap();
    clean(base, after);
    assert_eq!(after.work_spent, base.work_spent);
}
#[test]
fn n7d1_r_actual_qr_both_adoption_chunk_prefix_and_cleanup() {
    use NativeDenseQrRoleV1::*;
    for role in [Output, Residual] {
        let (c, l) = ctx(32768, 7, 8, 3, 100000);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
        let b = j.import_f64(&[4., 2., 3.].repeat(257), &NO).unwrap().0;
        let base = c.snapshot().unwrap();
        let cancel = Rc::new(AtomicBool::new(false));
        let cc = cancel.clone();
        let observed = Rc::new(Cell::new(false));
        let oo = observed.clone();
        let destruction = Rc::new(RefCell::new(Vec::new()));
        let dd = destruction.clone();
        let ccx = c.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| match pt {
                TestPoint::NativeDenseQrBeforeAdoptChunk {
                    role: r,
                    offset,
                    elements,
                    counts,
                } if r == role && offset == 256 => {
                    assert_eq!(elements, if r == Residual { 1 } else { 256 });
                    assert_eq!(
                        counts.output_adopt_scan_words,
                        if r == Residual { 514 } else { 256 }
                    );
                    assert_eq!(
                        counts.residual_adopt_scan_words,
                        if r == Residual { 256 } else { 0 }
                    );
                    oo.set(true);
                    cc.store(true, Ordering::Release);
                }
                TestPoint::NativeDenseQrAfterVecDrop { role: r, prepared } => {
                    let s = ccx.snapshot().unwrap();
                    dd.borrow_mut()
                        .push((r, prepared, s.pending_bytes, s.live_reservations));
                }
                _ => {}
            }))
        });
        let e = j
            .solve_native_dense_qr_v1(&a, &f, &b, 257, &cancel)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(observed.get());
        assert_eq!(e.reserved_work, 38684);
        let NativeDenseQrCauseV1::Lower(err) = e.cause else {
            panic!("{e:?}")
        };
        assert_eq!(err.code, "R_CANCELLED");
        assert_eq!(err.physical_word, Some(256));
        assert_eq!(
            err.phase,
            if role == Output {
                QrPhaseV1::BeforeAdoptX
            } else {
                QrPhaseV1::BeforeAdoptResidual
            }
        );
        assert_eq!(err.counts_prefix.residual_adoptions, 0);
        assert_eq!(
            err.counts_prefix.output_adoptions,
            if role == Residual { 1 } else { 0 }
        );
        let post = c.snapshot().unwrap();
        clean(base, post);
        assert_eq!(post.work_spent - base.work_spent, 38684);
        let drops = destruction.borrow();
        for r in [Output, Residual] {
            let x = drops
                .iter()
                .find(|x| x.0 == r)
                .expect("actual holder destroyed");
            assert!(x.2 > base.pending_bytes && x.3 > base.live_reservations);
        }
    }
}
#[test]
fn n7d1_r_actual_qr_factor_admission_one_shorts() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, pins, owners, slots, work, code, dim) in [
        (127, 4, 4, 3, 100000, C::ResidentLimit, D::ResidentBytes),
        (128, 3, 4, 3, 100000, C::MetadataLimit, D::PinSlots),
        (128, 4, 3, 3, 100000, C::MetadataLimit, D::OwnerSlots),
        (128, 4, 4, 2, 100000, C::MetadataLimit, D::ReservationSlots),
        (128, 4, 4, 3, 2611, C::WorkLimit, D::WorkCredits),
    ] {
        let (c, l) = ctx(res, pins, owners, slots, work);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let before = c.snapshot().unwrap();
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
        let e = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).err().unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.reserved_work, 0);
        assert_eq!(e.actual_capacity_bytes, [None; 3]);
        assert!(
            matches!(e.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim)),
            "{e:?}"
        );
        let after = c.snapshot().unwrap();
        clean(before, after);
        assert_eq!(
            (after.work_spent, after.allocator_attempts),
            (before.work_spent, before.allocator_attempts)
        );
    }
}
#[test]
fn n7d1_r_actual_qr_solve_admission_one_shorts() {
    use ResourceLedgerCodeV1 as C;
    use ResourceLedgerDimensionV1 as D;
    for (res, pins, owners, work, code, dim) in [
        (247, 7, 8, 100000, C::ResidentLimit, D::ResidentBytes),
        (248, 6, 8, 100000, C::MetadataLimit, D::PinSlots),
        (248, 7, 6, 100000, C::MetadataLimit, D::OwnerSlots),
        (248, 7, 8, 4590, C::WorkLimit, D::WorkCredits),
    ] {
        let (c, l) = ctx(res, pins, owners, 3, work);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
        let b = j.import_f64(&B, &NO).unwrap().0;
        let before = c.snapshot().unwrap();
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
            .solve_native_dense_qr_v1(&a, &f, &b, 2, &NO)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.reserved_work, 0);
        assert_eq!(e.actual_capacity_bytes, [None; 3]);
        assert!(
            matches!(e.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==code&&error.dimension==Some(dim)),
            "{e:?}"
        );
        let after = c.snapshot().unwrap();
        clean(before, after);
        assert_eq!(
            (after.work_spent, after.allocator_attempts),
            (before.work_spent, before.allocator_attempts)
        );
    }
}
#[test]
fn n7d1_r_actual_qr_allocation_and_prepare_cancel_cleanup() {
    use NativeDenseQrRoleV1::*;
    // Every real allocation, accepted materialization and prepare hook; scratch
    // has no prepare (not a final owner). Second-final failure must retain neither.
    for (role, count) in [
        (Packed, 5),
        (Tau, 5),
        (Permutation, 5),
        (Scratch, 3),
        (Output, 5),
        (Residual, 5),
    ] {
        for hook in 0..count {
            let (c, l) = ctx(32768, 7, 8, 3, 100000);
            let j = c.open_job(l, &NO).unwrap();
            let a = j.import_f64(&A, &NO).unwrap().0;
            let factor = if matches!(role, Scratch | Output | Residual) {
                Some(j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap().0)
            } else {
                None
            };
            let b = if factor.is_some() {
                Some(j.import_f64(&B, &NO).unwrap().0)
            } else {
                None
            };
            let base = c.snapshot().unwrap();
            let cancel = Rc::new(AtomicBool::new(false));
            let cc = cancel.clone();
            let hit = Rc::new(Cell::new(false));
            let hh = hit.clone();
            let drops = Rc::new(RefCell::new(Vec::new()));
            let dd = drops.clone();
            let ccx = c.clone();
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |pt| {
                    let selected = match pt {
                        TestPoint::NativeDenseQrBeforeNative { role: r, .. } => {
                            r == role && hook == 0
                        }
                        TestPoint::NativeDenseQrAfterNative { role: r, .. } => {
                            r == role && hook == 1
                        }
                        TestPoint::NativeDenseQrAfterMaterialization { role: r } => {
                            r == role && hook == 2
                        }
                        TestPoint::NativeDenseQrBeforePrepare { role: r } => r == role && hook == 3,
                        TestPoint::NativeDenseQrAfterPrepare { role: r } => r == role && hook == 4,
                        TestPoint::NativeDenseQrAfterVecDrop { role: r, prepared } => {
                            let s = ccx.snapshot().unwrap();
                            dd.borrow_mut().push((
                                r,
                                prepared,
                                s.pending_bytes,
                                s.live_reservations,
                            ));
                            false
                        }
                        _ => false,
                    };
                    if selected {
                        hh.set(true);
                        cc.store(true, Ordering::Release);
                    }
                }))
            });
            let e = if let Some(f) = factor.as_ref() {
                j.solve_native_dense_qr_v1(&a, f, b.as_ref().unwrap(), 2, &cancel)
                    .err()
                    .unwrap()
            } else {
                j.factor_native_dense_qr_v1(&a, 3, 2, &cancel)
                    .err()
                    .unwrap()
            };
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert!(hit.get(), "{role:?}/{hook}");
            let post = c.snapshot().unwrap();
            clean(base, post);
            assert_eq!(
                post.work_spent - base.work_spent,
                if factor.is_some() { 1961 } else { 2594 }
            );
            assert_eq!(
                u128::from(e.reserved_work),
                post.work_spent - base.work_spent
            );
            if hook > 0 {
                let d = drops.borrow();
                let x = d
                    .iter()
                    .find(|x| x.0 == role)
                    .expect("actual holder destroyed before lease release");
                assert!(x.2 > base.pending_bytes && x.3 > base.live_reservations);
                if hook == 4 {
                    assert!(x.1);
                }
            }
            if role == Residual && hook == 4 {
                assert!(
                    drops.borrow().iter().any(|x| x.0 == Output && x.1),
                    "first prepared output must also be destroyed"
                );
            }
        }
    }
}
fn actual_poll_roster(stage: QrStageV1) -> Vec<QrPhaseV1> {
    let (c, l) = ctx(32768, 7, 8, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let f = if stage == QrStageV1::Solve {
        Some(j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap().0)
    } else {
        None
    };
    let b = if f.is_some() {
        Some(j.import_f64(&B, &NO).unwrap().0)
    } else {
        None
    };
    let roster = Rc::new(RefCell::new(Vec::new()));
    let rr = roster.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativeDenseQrPoll {
                stage: s,
                phase,
                counts,
                ..
            } = pt
            {
                assert_eq!(s, stage);
                let mut r = rr.borrow_mut();
                assert_eq!(counts.polls, r.len() as u64 + 1);
                r.push(phase);
            }
        }))
    });
    if let Some(f) = f.as_ref() {
        let (_, r) = j
            .solve_native_dense_qr_v1(&a, f, b.as_ref().unwrap(), 2, &NO)
            .unwrap();
        assert_eq!(r.counts.polls, roster.borrow().len() as u64);
    } else {
        let (_, r) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
        assert_eq!(r.counts.polls, roster.borrow().len() as u64);
    }
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    roster.borrow().clone()
}
#[test]
fn n7d1_r_actual_qr_each_real_poll_and_precommit() {
    for (stage, fee, bound) in [
        (QrStageV1::Factor, 2594u128, 35usize),
        (QrStageV1::Solve, 1961, 39),
    ] {
        let r = actual_poll_roster(stage);
        assert_eq!(r.first(), Some(&QrPhaseV1::Entry));
        assert_eq!(r.last(), Some(&QrPhaseV1::Commit));
        assert!(r.len() <= bound);
        if stage == QrStageV1::Solve {
            for p in [
                QrPhaseV1::BeforeAdoptX,
                QrPhaseV1::AfterAdoptX,
                QrPhaseV1::BeforeAdoptResidual,
                QrPhaseV1::AfterAdoptResidual,
            ] {
                assert!(r.contains(&p));
            }
        }
        for cut in 0..=r.len() {
            let (c, l) = ctx(32768, 7, 8, 3, 100000);
            let j = c.open_job(l, &NO).unwrap();
            let a = j.import_f64(&A, &NO).unwrap().0;
            let f = if stage == QrStageV1::Solve {
                Some(j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap().0)
            } else {
                None
            };
            let b = if f.is_some() {
                Some(j.import_f64(&B, &NO).unwrap().0)
            } else {
                None
            };
            let base = c.snapshot().unwrap();
            let cancel = Rc::new(AtomicBool::new(false));
            let cc = cancel.clone();
            let hit = Rc::new(Cell::new(false));
            let hh = hit.clone();
            let phase = r.get(cut).copied();
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |pt| {
                    let matchit = match pt {
                        TestPoint::NativeDenseQrPoll {
                            stage: s,
                            phase: p,
                            counts,
                            ..
                        } => s == stage && Some(p) == phase && counts.polls == cut as u64 + 1,
                        TestPoint::NativeDenseQrBeforeCommit { stage: s, .. } => {
                            s == stage && phase.is_none()
                        }
                        _ => false,
                    };
                    if matchit {
                        hh.set(true);
                        cc.store(true, Ordering::Release);
                    }
                }))
            });
            let e = if let Some(f) = f.as_ref() {
                j.solve_native_dense_qr_v1(&a, f, b.as_ref().unwrap(), 2, &cancel)
                    .err()
                    .unwrap()
            } else {
                j.factor_native_dense_qr_v1(&a, 3, 2, &cancel)
                    .err()
                    .unwrap()
            };
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert!(hit.get());
            let after = c.snapshot().unwrap();
            clean(base, after);
            assert_eq!(
                after.work_spent - base.work_spent,
                if cut == 0 { 0 } else { fee }
            );
            if let Some(phase) = phase {
                let NativeDenseQrCauseV1::Lower(e) = e.cause else {
                    panic!("{e:?}")
                };
                assert_eq!(
                    (e.code, e.phase, e.counts_prefix.polls),
                    ("R_CANCELLED", phase, cut as u64 + 1)
                );
            } else {
                assert!(
                    matches!(e.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
                );
            }
        }
    }
}
// Append independently frozen tests to n7d1_dense_qr_resource_r.rs.
#[test]
fn n7d1_r_actual_scratch_drop_before_release_and_two_output_abort() {
    use NativeDenseQrRoleV1::*;
    for cut in 0..3 {
        let (c, l) = ctx(32768, 7, 8, 3, 100000);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&A, &NO).unwrap().0;
        let (f, _) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
        let b = j.import_f64(&B, &NO).unwrap().0;
        let base = c.snapshot().unwrap();
        let cancel = Rc::new(AtomicBool::new(false));
        let cc = cancel.clone();
        let trace = Rc::new(RefCell::new(Vec::new()));
        let tt = trace.clone();
        let ccx = c.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| {
                let k = match pt {
                    TestPoint::NativeDenseQrBeforeScratchDrop { role: Scratch } => Some(0),
                    TestPoint::NativeDenseQrAfterScratchDrop { role: Scratch } => Some(1),
                    TestPoint::NativeDenseQrAfterScratchRelease { role: Scratch } => Some(2),
                    _ => None,
                };
                if let Some(k) = k {
                    let s = ccx.snapshot().unwrap();
                    tt.borrow_mut()
                        .push((k, s.pending_bytes, s.live_reservations));
                    if k == cut {
                        cc.store(true, Ordering::Release);
                    }
                }
            }))
        });
        let e = j
            .solve_native_dense_qr_v1(&a, &f, &b, 2, &cancel)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert_eq!(e.reserved_work, 1961);
        let end = c.snapshot().unwrap();
        clean(base, end);
        assert_eq!(end.work_spent - base.work_spent, 1961);
        let tr = trace.borrow();
        assert!(tr.iter().any(|x| x.0 == cut));
        let before = tr.iter().find(|x| x.0 == 0).unwrap();
        assert_eq!(before.1, base.pending_bytes + 72);
        assert_eq!(before.2, base.live_reservations + 3);
        if let Some(drop) = tr.iter().find(|x| x.0 == 1) {
            assert_eq!((drop.1, drop.2), (before.1, before.2));
        }
        if let Some(release) = tr.iter().find(|x| x.0 == 2) {
            assert_eq!((release.1, release.2), (before.1 - 24, before.2 - 1));
        }
    }
}
#[test]
fn n7d1_r_actual_qr_same_owner_rhs_and_second_result_pin_refusal() {
    let (c, l) = ctx(32768, 7, 8, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
    let (o, r) = j.solve_native_dense_qr_v1(&a, &f, &a, 2, &NO).unwrap();
    assert_eq!(o.solution().as_slice(), &[1., 0., 0., 1.]);
    assert_eq!(o.residual().as_slice(), &[0., 0.]);
    assert!(r.rhs_owner_shared_with_retained_a);
    assert_eq!(r.distinct_input_bytes, 128);
    assert_eq!(r.reserved_work, 1961);
    let tracked = o.share();
    drop(o);
    // Four retained pins (A + three factor). Two deliberate separate pins
    // leave just one free slot so the second result-component repin must roll back.
    let p1 = j.import_f64(&[7.], &NO).unwrap().0;
    let p2 = j.import_f64(&[8.], &NO).unwrap().0;
    assert_ne!(p1.owner_id(), p2.owner_id());
    assert_ne!(p1.owner_id(), a.owner_id());
    assert_ne!(p2.owner_id(), a.owner_id());
    let base = c.snapshot().unwrap();
    assert_eq!(base.live_pin_slots, 6);
    let e = j.pin_native_dense_qr_result(&tracked, &NO).err().unwrap();
    assert!(
        matches!(e.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::MetadataLimit&&error.dimension==Some(ResourceLedgerDimensionV1::PinSlots))
    );
    assert_eq!(e.reserved_work, 0);
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (base.work_spent, base.allocator_attempts),
        (end.work_spent, end.allocator_attempts)
    );
    drop((p1, p2));
    let z = j.pin_native_dense_qr_result(&tracked, &NO).unwrap();
    assert_eq!(z.solution().owner_id(), r.output_owner_id);
    assert_eq!(z.residual().owner_id(), r.residual_owner_id);
    let (other, l2) = ctx(32768, 7, 8, 3, 100000);
    let alien = other.open_job(l2, &NO).unwrap();
    let base = other.snapshot().unwrap();
    let e = alien
        .pin_native_dense_qr_factor(&f.share(), &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::ForeignContext,
            ..
        }
    ));
    let e = alien
        .pin_native_dense_qr_result(&tracked, &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        NativeDenseQrCauseV1::Source {
            code: NativeDenseQrSourceCodeV1::ForeignContext,
            ..
        }
    ));
    let end = other.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (base.work_spent, base.allocator_attempts),
        (end.work_spent, end.allocator_attempts)
    );
}
#[test]
fn n7d1_r_actual_qr_reservation_pressure_preserves_other_holder() {
    let (c, l) = ctx(32768, 7, 8, 3, 100000);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&A, &NO).unwrap().0;
    let (f, _) = j.factor_native_dense_qr_v1(&a, 3, 2, &NO).unwrap();
    let b = j.import_f64(&B, &NO).unwrap().0;
    let hold = j.reserve_host(8, 0, &NO).unwrap();
    let base = c.snapshot().unwrap();
    let e = j
        .solve_native_dense_qr_v1(&a, &f, &b, 2, &NO)
        .err()
        .unwrap();
    assert!(
        matches!(e.cause,NativeDenseQrCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::MetadataLimit&&error.dimension==Some(ResourceLedgerDimensionV1::ReservationSlots))
    );
    assert_eq!(e.reserved_work, 0);
    let end = c.snapshot().unwrap();
    clean(base, end);
    assert_eq!(
        (end.work_spent, end.allocator_attempts),
        (base.work_spent, base.allocator_attempts)
    );
    drop(hold);
    let (_, r) = j.solve_native_dense_qr_v1(&a, &f, &b, 2, &NO).unwrap();
    assert_eq!(r.reserved_work, 1961);
}
