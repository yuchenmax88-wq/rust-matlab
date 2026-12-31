//! Test-only private paid-action boundary observer. Add as cfg(test) module
//! in ledger_v1, using existing genuine test hooks, not product instrumentation.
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
fn n2d7_cancel_after_real_vcvs_paid_action_and_no_published_owner() {
    for lane in 0..4 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let lim = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(lim),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 64,
                pins: 64,
                reservations: 32,
                metadata_bytes: 1_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(lim, &no).unwrap();
        {
            let r = j
                .import_u64(&[7, 0, 2, 0, 1, 1, 1, 2, X, X, 0, 0, 2, X, X], &no)
                .unwrap()
                .0;
            let p = j.import_f64(&[-1., 2., 1.], &no).unwrap().0;
            let src = j.bind_native_mna_source_v1(2, &r, &p, &no).unwrap();
            let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
            let x = j.import_f64(&[1., 2., -1., 0.], &no).unwrap().0;
            let e = j
                .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &no)
                .unwrap();
            let before = c.snapshot().unwrap();
            let before_job = j.snapshot().unwrap();
            let base = live(&c);
            let paid_hook = Rc::new(Cell::new(0u128));
            let after_touches = Rc::new(Cell::new(0u64));
            let copy = flag.clone();
            let paid = paid_hook.clone();
            let touches = after_touches.clone();
            TEST_PROBE.with(|q| {
                assert!(q.borrow().is_none());
                *q.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::MnaStructureAfterAction {
                        phase: NativeMnaPhaseV1::StructureCompile,
                        stage,
                        index: Some(0),
                        cost,
                        authorized,
                        ..
                    } if (lane == 0 && stage == NativeMnaStageV1::Count && cost == 8)
                        || (lane == 1 && stage == NativeMnaStageV1::Emit && cost == 16) =>
                    {
                        assert_eq!(paid.get(), 0);
                        paid.set(authorized);
                        copy.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaEvaluationAfterAction {
                        stage: NativeMnaStageV1::Stamp,
                        index: Some(0),
                        cost: 64,
                        authorized,
                        ..
                    } if lane == 2 => {
                        assert_eq!(paid.get(), 0);
                        paid.set(authorized);
                        copy.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaPhysicalAfterAction {
                        stage: NativeMnaPhysicalAuditStageV1::Device,
                        index: Some(0),
                        cost: 64,
                        work,
                        ..
                    } if lane == 3 => {
                        assert_eq!(paid.get(), 0);
                        paid.set(work.authorized);
                        copy.store(true, Ordering::SeqCst);
                    }
                    TestPoint::MnaStructureTouch { record: 0, .. }
                    | TestPoint::MnaPhysicalBeforeData {
                        stage: NativeMnaPhysicalAuditStageV1::Device,
                        index: Some(0),
                        cost: 64,
                        ..
                    } if copy.load(Ordering::SeqCst) => {
                        touches.set(touches.get() + 1);
                    }
                    _ => {}
                }));
            });
            let (authorized, prepaid) = if lane <= 1 {
                let err = match j.compile_native_mna_structure_v1(&src, &flag) {
                    Err(e) => e,
                    Ok(_) => panic!("cancelled compile published owner"),
                };
                let NativeMnaErrorV1::Ledger {
                    phase,
                    stage,
                    index,
                    error,
                    work,
                } = err
                else {
                    panic!("wrong compile cancellation")
                };
                assert_eq!(phase, NativeMnaPhaseV1::StructureCompile);
                assert_eq!(
                    stage,
                    if lane == 0 {
                        NativeMnaStageV1::Count
                    } else {
                        NativeMnaStageV1::Emit
                    }
                );
                assert_eq!(index, Some(0));
                assert_eq!(error.code, ResourceLedgerCodeV1::Cancelled);
                (work.authorized, work.prepaid)
            } else if lane == 2 {
                let err = match j.evaluate_native_mna_mode_v1(
                    &a,
                    &x,
                    NativeMnaEvaluationModeV1::Initial,
                    &flag,
                ) {
                    Err(e) => e,
                    Ok(_) => panic!("cancelled evaluation published owner"),
                };
                let NativeMnaErrorV1::Ledger {
                    phase,
                    stage,
                    index,
                    error,
                    work,
                } = err.error
                else {
                    panic!("wrong evaluation cancellation")
                };
                assert_eq!(
                    (phase, stage, index, error.code),
                    (
                        NativeMnaPhaseV1::Evaluate,
                        NativeMnaStageV1::Stamp,
                        Some(0),
                        ResourceLedgerCodeV1::Cancelled
                    )
                );
                (work.authorized, work.prepaid)
            } else {
                let err = j.audit_native_mna_physical_v1(&e, &flag).unwrap_err();
                assert_eq!(
                    (err.stage, err.index),
                    (NativeMnaPhysicalAuditStageV1::Device, Some(0))
                );
                assert!(
                    matches!(err.cause,NativeMnaPhysicalAuditCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                (err.work.authorized, err.work.prepaid)
            };
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert_eq!(authorized, [24, 112, 362, 372][lane]);
            assert_eq!(paid_hook.get(), authorized);
            assert_eq!(after_touches.get(), 0);
            assert!(prepaid >= authorized);
            assert_eq!(
                c.snapshot().unwrap().work_spent - before.work_spent,
                prepaid
            );
            assert_eq!(
                j.snapshot().unwrap().work_spent - before_job.work_spent,
                prepaid
            );
            assert_eq!(live(&c), base);
            assert_eq!(x.as_slice(), &[1., 2., -1., 0.]);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
