//! Private real hook proof, independently preregistered. No candidate changes.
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
fn n2d8_cancellation_after_each_new_paid_ref_boundary() {
    // Source first controlled extra; Count; Emit; eval tag8, tag9;
    // physical tag8, tag9. Paid prefix independently summed.
    for lane in 0..7 {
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
                .import_u64(
                    &[
                        8, 1, 2, 1, X, 9, 0, 2, 1, X, 1, 1, 2, X, X, 0, 0, 2, X, X, 0, 1, 2, X, X,
                    ],
                    &no,
                )
                .unwrap()
                .0;
            let p = j.import_f64(&[1., -2., 1., 1., 1.], &no).unwrap().0;
            let src = j.bind_native_mna_source_v1(2, &r, &p, &no).unwrap();
            let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
            let x = j.import_f64(&[1., 1., -1., -0.5], &no).unwrap().0;
            let e = j
                .evaluate_native_mna_mode_v1(&a, &x, NativeMnaEvaluationModeV1::Initial, &no)
                .unwrap();
            let base = live(&c);
            let before = c.snapshot().unwrap();
            let jb = j.snapshot().unwrap();
            let paid_hook = Rc::new(Cell::new(0u128));
            let touches = Rc::new(Cell::new(0u64));
            let paid = paid_hook.clone();
            let seen = touches.clone();
            let copy = flag.clone();
            TEST_PROBE.with(|q| {
                assert!(q.borrow().is_none());
                *q.borrow_mut() = Some(Box::new(move |point| {
                    let auth = match point {
                        TestPoint::MnaStructureAfterAction {
                            phase: NativeMnaPhaseV1::SourceBind,
                            stage: NativeMnaStageV1::Validate,
                            index: Some(0),
                            cost: 16,
                            authorized: 32,
                            ..
                        } if lane == 0 => Some(32),
                        TestPoint::MnaStructureAfterAction {
                            phase: NativeMnaPhaseV1::StructureCompile,
                            stage,
                            index: Some(0),
                            cost,
                            authorized,
                            ..
                        } if (lane == 1 && stage == NativeMnaStageV1::Count && cost == 8)
                            || (lane == 2 && stage == NativeMnaStageV1::Emit && cost == 16) =>
                        {
                            Some(authorized)
                        }
                        TestPoint::MnaEvaluationAfterAction {
                            stage: NativeMnaStageV1::Stamp,
                            index: Some(index),
                            cost: 64,
                            authorized,
                            ..
                        } if (lane == 3 && index == 0) || (lane == 4 && index == 1) => {
                            Some(authorized)
                        }
                        TestPoint::MnaPhysicalAfterAction {
                            stage: NativeMnaPhysicalAuditStageV1::Device,
                            index: Some(index),
                            cost,
                            work,
                            ..
                        } if (lane == 5 && index == 0 && cost == 32)
                            || (lane == 6 && index == 1 && cost == 64) =>
                        {
                            Some(work.authorized)
                        }
                        TestPoint::MnaSourceParameterRead { record: 0, .. }
                        | TestPoint::MnaStructureTouch { record: 0, .. }
                        | TestPoint::MnaPhysicalBeforeData {
                            stage: NativeMnaPhysicalAuditStageV1::Device,
                            ..
                        } if copy.load(Ordering::SeqCst) => {
                            seen.set(seen.get() + 1);
                            None
                        }
                        _ => None,
                    };
                    if let Some(auth) = auth {
                        assert_eq!(paid.get(), 0);
                        paid.set(auth);
                        copy.store(true, Ordering::SeqCst);
                    }
                }));
            });
            let (authorized, prepaid) = if lane == 0 {
                let err = match j.bind_native_mna_source_v1(2, &r, &p, &flag) {
                    Err(e) => e,
                    Ok(_) => panic!("cancelled source published authority"),
                };
                let NativeMnaErrorV1::Ledger {
                    phase,
                    stage,
                    index,
                    error,
                    work,
                } = err
                else {
                    panic!("wrong source cancellation")
                };
                assert_eq!(
                    (phase, stage, index, error.code),
                    (
                        NativeMnaPhaseV1::SourceBind,
                        NativeMnaStageV1::Validate,
                        Some(0),
                        ResourceLedgerCodeV1::Cancelled
                    )
                );
                (work.authorized, work.prepaid)
            } else if lane <= 2 {
                let err = match j.compile_native_mna_structure_v1(&src, &flag) {
                    Err(e) => e,
                    Ok(_) => panic!("cancelled structure published owners"),
                };
                let NativeMnaErrorV1::Ledger {
                    phase,
                    stage,
                    index,
                    error,
                    work,
                } = err
                else {
                    panic!("wrong structure cancellation")
                };
                assert_eq!(
                    (phase, stage, index, error.code),
                    (
                        NativeMnaPhaseV1::StructureCompile,
                        if lane == 1 {
                            NativeMnaStageV1::Count
                        } else {
                            NativeMnaStageV1::Emit
                        },
                        Some(0),
                        ResourceLedgerCodeV1::Cancelled
                    )
                );
                (work.authorized, work.prepaid)
            } else if lane <= 4 {
                let err = match j.evaluate_native_mna_mode_v1(
                    &a,
                    &x,
                    NativeMnaEvaluationModeV1::Initial,
                    &flag,
                ) {
                    Err(e) => e,
                    Ok(_) => panic!("cancelled evaluation published owners"),
                };
                let NativeMnaErrorV1::Ledger {
                    phase,
                    stage,
                    index,
                    error,
                    work,
                } = err.error
                else {
                    panic!("wrong eval cancellation")
                };
                assert_eq!(
                    (phase, stage, index, error.code),
                    (
                        NativeMnaPhaseV1::Evaluate,
                        NativeMnaStageV1::Stamp,
                        Some((lane - 3) as u64),
                        ResourceLedgerCodeV1::Cancelled
                    )
                );
                (work.authorized, work.prepaid)
            } else {
                let err = j.audit_native_mna_physical_v1(&e, &flag).unwrap_err();
                assert_eq!(
                    (err.stage, err.index),
                    (
                        NativeMnaPhysicalAuditStageV1::Device,
                        Some((lane - 5) as u64)
                    )
                );
                assert!(
                    matches!(err.cause,NativeMnaPhysicalAuditCauseV1::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                (err.work.authorized, err.work.prepaid)
            };
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert_eq!(authorized, [32, 24, 152, 363, 715, 372, 692][lane]);
            assert_eq!(paid_hook.get(), authorized);
            assert_eq!(touches.get(), 0);
            assert!(prepaid >= authorized);
            assert_eq!(
                c.snapshot().unwrap().work_spent - before.work_spent,
                prepaid
            );
            assert_eq!(j.snapshot().unwrap().work_spent - jb.work_spent, prepaid);
            assert_eq!(live(&c), base);
            assert_eq!(x.as_slice(), &[1., 1., -1., -0.5]);
        }
        assert_eq!(live(&c), (0, 0, 0, 0, 0));
    }
}
