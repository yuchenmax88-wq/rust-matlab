//! Preregistered actual test hooks: cancellation after diode extra paid work
//! and immediately at BeforeData; no reading of either parameter allowed after.
use super::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
    )
}
const X: u64 = u64::MAX;
#[test]
fn n2d9_diode_cancel_at_two_real_paid_data_boundaries() {
    for at_data in [false, true] {
        let flag = Arc::new(AtomicBool::new(false));
        let no = AtomicBool::new(false);
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 64,
                reservations: 32,
                pins: 64,
                metadata_bytes: 1_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(l, &no).unwrap();
        {
            let r = j
                .import_u64(&[6, 0, 1, X, X, 1, 0, 1, X, X, 0, 0, 1, X, X], &no)
                .unwrap()
                .0;
            let p = j.import_f64(&[1., 1., -64., 64.], &no).unwrap().0;
            let src = j.bind_native_mna_source_v1(1, &r, &p, &no).unwrap();
            let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
            let x = j.import_f64(&[-64., 2.], &no).unwrap().0;
            let e = j
                .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &no)
                .unwrap();
            let base = live(&c);
            let before = c.snapshot().unwrap();
            let jb = j.snapshot().unwrap();
            let authorized = Rc::new(Cell::new(0u128));
            let data = Rc::new(Cell::new(0u32));
            let future = Rc::new(Cell::new(0u32));
            let ah = authorized.clone();
            let dh = data.clone();
            let fh = future.clone();
            let f = flag.clone();
            TEST_PROBE.with(|q| {
                assert!(q.borrow().is_none());
                *q.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::MnaPhysicalAfterAction {
                        stage: NativeMnaPhysicalAuditStageV1::Device,
                        index: Some(0),
                        cost: 256,
                        work,
                        ..
                    } if work.authorized == 626 => {
                        assert_eq!(ah.get(), 0);
                        ah.set(work.authorized);
                        if !at_data {
                            f.store(true, Ordering::SeqCst);
                        }
                    }
                    TestPoint::MnaPhysicalBeforeData {
                        stage: NativeMnaPhysicalAuditStageV1::Device,
                        index: Some(0),
                        cost: 256,
                        ..
                    } => {
                        assert!(!f.load(Ordering::SeqCst));
                        dh.set(dh.get() + 1);
                        if at_data && dh.get() == 2 {
                            assert_eq!(ah.get(), 626);
                            f.store(true, Ordering::SeqCst);
                        }
                    }
                    TestPoint::MnaPhysicalBeforeData {
                        stage: NativeMnaPhysicalAuditStageV1::Device,
                        index: Some(i),
                        ..
                    } if i > 0 && f.load(Ordering::SeqCst) => fh.set(fh.get() + 1),
                    _ => {}
                }));
            });
            let error = j.audit_native_mna_physical_v1(&e, &flag).unwrap_err();
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert!(flag.load(Ordering::SeqCst));
            assert_eq!(authorized.get(), 626);
            assert_eq!(data.get(), if at_data { 2 } else { 1 });
            assert_eq!(future.get(), 0);
            assert_eq!(
                (error.stage, error.index),
                (NativeMnaPhysicalAuditStageV1::Device, Some(0))
            );
            assert!(
                matches!(error.cause,NativeMnaPhysicalAuditCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(error.work.authorized, 626);
            assert!(error.work.prepaid >= 626);
            let post = c.snapshot().unwrap();
            assert_eq!(post.work_spent - before.work_spent, error.work.prepaid);
            assert_eq!(
                j.snapshot().unwrap().work_spent - jb.work_spent,
                error.work.prepaid
            );
            assert_eq!(post.allocator_attempts - before.allocator_attempts, 2);
            assert_eq!(
                post.peak_resident_bytes,
                before.peak_resident_bytes.max(before.committed_bytes + 40)
            );
            assert_eq!(live(&c), base);
            assert_eq!(x.as_slice(), &[-64., 2.]);
            assert_eq!(p.as_slice(), &[1., 1., -64., 64.]);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}

#[test]
fn n2d9_compensated_aggregate_cancel_at_two_real_paid_boundaries() {
    for (stage, index, cost, expected) in [
        (NativeMnaPhysicalAuditStageV1::Device, Some(0), 64, 370u128),
        (NativeMnaPhysicalAuditStageV1::Balance, None, 256, 1524u128),
    ] {
        for at_data in [false, true] {
            let flag = Arc::new(AtomicBool::new(false));
            let no = AtomicBool::new(false);
            let l = ResourceLimitsV1 {
                resident_bytes: 2 << 20,
                work_credits: 1_000_000,
                payload_bytes: 1 << 20,
                disk_bytes: 0,
                workers: 1,
            };
            let c = create_resource_context_v1(
                ResourceRequestV1::ExplicitV1(l),
                LedgerSlotsV1 {
                    jobs: 1,
                    owners: 64,
                    reservations: 32,
                    pins: 64,
                    metadata_bytes: 1_000_000,
                },
                &no,
            )
            .unwrap();
            let j = c.open_job(l, &no).unwrap();
            {
                let r = j
                    .import_u64(&[6, 0, 1, X, X, 1, 0, 1, X, X, 0, 0, 1, X, X], &no)
                    .unwrap()
                    .0;
                let p = j.import_f64(&[1., 1., -64., 64.], &no).unwrap().0;
                let src = j.bind_native_mna_source_v1(1, &r, &p, &no).unwrap();
                let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
                let x = j.import_f64(&[-64., 2.], &no).unwrap().0;
                let e = j
                    .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &no)
                    .unwrap();
                let base = live(&c);
                let before = c.snapshot().unwrap();
                let jb = j.snapshot().unwrap();
                let authorized = Rc::new(Cell::new(0u128));
                let data = Rc::new(Cell::new(0u32));
                let future = Rc::new(Cell::new(0u32));
                let ah = authorized.clone();
                let dh = data.clone();
                let fh = future.clone();
                let f = flag.clone();
                TEST_PROBE.with(|q| {
                    assert!(q.borrow().is_none());
                    *q.borrow_mut() = Some(Box::new(move |point| match point {
                        TestPoint::MnaPhysicalAfterAction {
                            stage: got_stage,
                            index: got_index,
                            cost: got_cost,
                            work,
                            ..
                        } if (got_stage, got_index, got_cost) == (stage, index, cost) => {
                            assert_eq!(ah.get(), 0);
                            assert_eq!(work.authorized, expected);
                            ah.set(work.authorized);
                            if !at_data {
                                f.store(true, Ordering::SeqCst);
                            }
                        }
                        TestPoint::MnaPhysicalBeforeData {
                            stage: got_stage,
                            index: got_index,
                            cost: got_cost,
                            ..
                        } if (got_stage, got_index, got_cost) == (stage, index, cost) => {
                            assert!(!f.load(Ordering::SeqCst));
                            dh.set(dh.get() + 1);
                            if at_data && dh.get() == 1 {
                                assert_eq!(ah.get(), expected);
                                f.store(true, Ordering::SeqCst);
                            }
                        }
                        TestPoint::MnaPhysicalBeforeData {
                            stage: NativeMnaPhysicalAuditStageV1::Device,
                            index: Some(i),
                            ..
                        } if i > 0 && f.load(Ordering::SeqCst) => fh.set(fh.get() + 1),
                        _ => {}
                    }));
                });
                let error = j.audit_native_mna_physical_v1(&e, &flag).unwrap_err();
                TEST_PROBE.with(|q| *q.borrow_mut() = None);
                assert!(flag.load(Ordering::SeqCst));
                assert_eq!(authorized.get(), expected);
                assert_eq!(data.get(), if at_data { 1 } else { 0 });
                assert_eq!(future.get(), 0);
                assert_eq!((error.stage, error.index), (stage, index));
                assert!(
                    matches!(error.cause,NativeMnaPhysicalAuditCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                assert_eq!(error.work.authorized, expected);
                assert!(error.work.prepaid >= expected);
                let post = c.snapshot().unwrap();
                assert_eq!(post.work_spent - before.work_spent, error.work.prepaid);
                assert_eq!(
                    j.snapshot().unwrap().work_spent - jb.work_spent,
                    error.work.prepaid
                );
                assert_eq!(post.allocator_attempts - before.allocator_attempts, 2);
                assert_eq!(
                    post.peak_resident_bytes,
                    before.peak_resident_bytes.max(before.committed_bytes + 40)
                );
                assert_eq!(live(&c), base);
                assert_eq!(x.as_slice(), &[-64., 2.]);
                assert_eq!(p.as_slice(), &[1., 1., -64., 64.]);
            }
            assert_eq!(live(&c), (0, 0, 0, 0, 0));
        }
    }
}
