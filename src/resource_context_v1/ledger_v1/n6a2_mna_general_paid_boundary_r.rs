//! R private actual N6a1 paid/commit hooks through the new general acceptance gate.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type C = NativeMnaGeneralAcceptanceCauseV1;
type D = NativeMnaGeneralDiagnosticCauseV1;
type DC = NativeMnaGeneralDirectionCauseV1;
type S = NativeCscLuStageV1;
fn lim() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 16 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 96,
        pins: 128,
        reservations: 64,
        metadata_bytes: 4_000_000,
    }
}
fn policies() -> (NativeMnaGeneralLinearPolicyV1, NativeMnaNonlinearPolicyV1) {
    let f = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 4,
    };
    (
        NativeMnaGeneralLinearPolicyV1 {
            correction: f,
            terminal: f,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
        },
        NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 0.,
                absolute_v: 0.,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 1,
            max_backtracks_per_direction: 0,
        },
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
            a.payload_spent
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent
        )
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
#[derive(Clone, Copy, Debug)]
enum Cut {
    CorrectionPay,
    CorrectionCommit,
    SolvePay,
    SolveCommit,
    TerminalPay,
    TerminalCommit,
    Publish,
}
struct Probe;
impl Drop for Probe {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
    }
}
#[inline(never)]
fn lane(cut: Cut) {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j
        .import_u64(
            &[
                10, 0, 2, X, X, 10, 1, 2, X, X, 3, 0, 2, 1, 2, 3, 1, 2, 0, 2, 2, 2, 0, X, X, 2, 2,
                1, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let p = j.import_f64(&[1., 1., 2., 1., 3., 2.], &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let g = j.import_f64(&[0.; 2], &NO).unwrap().0;
    let (lp, nl) = policies();
    let before = c.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let cc = c.clone();
    let hit = Rc::new(Cell::new(
        None::<(ResourceContextSnapshotV1, Option<WorkPrepayReceiptV1>)>,
    ));
    let h = hit.clone();
    let completed = Rc::new(RefCell::new(Vec::<bool>::new()));
    let trace = completed.clone();
    TEST_PROBE.with(|q| {
        assert!(q.borrow().is_none());
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let (selected, receipt) = match pt {
                TestPoint::NativeCscLuAfterAction {
                    stage, cost, work, ..
                } => {
                    let lane = trace.borrow();
                    let choose = match cut {
                        Cut::CorrectionPay => lane.is_empty() && stage == S::PivotScan && cost == 8,
                        Cut::SolvePay => {
                            lane.as_slice() == [true] && stage == S::Forward && cost == 8
                        }
                        Cut::TerminalPay => {
                            lane.as_slice() == [true, false] && stage == S::PivotScan && cost == 8
                        }
                        _ => false,
                    };
                    (choose, Some(work))
                }
                TestPoint::NativeCscLuBeforeCommit { factor, work } => {
                    let mut lane = trace.borrow_mut();
                    let choose = match cut {
                        Cut::CorrectionCommit => factor && lane.is_empty(),
                        Cut::SolveCommit => !factor && lane.as_slice() == [true],
                        Cut::TerminalCommit => factor && lane.as_slice() == [true, false],
                        _ => false,
                    };
                    lane.push(factor);
                    (choose, Some(work))
                }
                TestPoint::MnaInitialAcceptanceBeforeFinalAdmission { lineage_id, .. } => {
                    assert_eq!(lineage_id, 1);
                    (matches!(cut, Cut::Publish), None)
                }
                _ => (false, None),
            };
            if selected {
                assert!(h.get().is_none());
                h.set(Some((cc.snapshot().unwrap(), receipt)));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let probe = Probe;
    let e = match j.accept_native_mna_general_initial_v1(&mut permit, &st, &g, 0., lp, nl, &flag) {
        Err(error) => error,
        Ok(_) => panic!("actual acceptance cancellation"),
    };
    drop(probe);
    let (at, receipt) = hit.get().expect("genuine selected lower boundary");
    let after = c.snapshot().unwrap();
    clean(before, after);
    assert_eq!(after.work_spent, at.work_spent);
    assert_eq!(g.as_slice(), &[0.; 2]);
    match cut {
        Cut::CorrectionPay | Cut::CorrectionCommit | Cut::SolvePay | Cut::SolveCommit => {
            assert_eq!(e.directions.last_completed, None);
            assert_eq!(
                (e.directions.factor_prepaid, e.directions.solve_prepaid),
                (0, 0)
            );
            assert!(e.gauge.is_none() && e.canonical.is_none() && e.terminal_factor.is_none());
            let C::Direction {
                completed,
                progress,
            } = e.cause
            else {
                panic!("actual typed direction failure")
            };
            assert!(
                completed.initial_evaluation.is_some()
                    && completed.nonlinear.is_none()
                    && completed.physical.is_none()
            );
            assert!(
                progress.original_csc.is_some()
                    && progress.negative_rhs.is_some()
                    && progress.solve.is_none()
                    && progress.original_audit.is_none()
            );
            let err = match progress.cause {
                DC::Factor(e0) => {
                    assert!(matches!(cut, Cut::CorrectionPay | Cut::CorrectionCommit));
                    assert!(progress.factor.is_none());
                    e0
                }
                DC::Solve(e0) => {
                    assert!(matches!(cut, Cut::SolvePay | Cut::SolveCommit));
                    assert!(progress.factor.is_some());
                    e0
                }
                _ => panic!("actual lower cancellation"),
            };
            assert_eq!(err.work, receipt.unwrap());
            assert!(
                matches!(err.cause,NativeCscLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
        }
        Cut::TerminalPay | Cut::TerminalCommit => {
            let d = e.directions.last_completed.unwrap();
            assert_eq!(e.directions.factor_prepaid, d.factor.work.prepaid);
            assert_eq!(e.directions.solve_prepaid, d.solve.work.prepaid);
            assert!(e.gauge.is_some() && e.canonical.is_some() && e.terminal_factor.is_none());
            let C::Diagnostic {
                completed,
                cause: D::Factor(err),
            } = e.cause
            else {
                panic!("actual terminal factor cancellation")
            };
            assert!(completed.nonlinear.is_some() && completed.physical.is_none());
            assert_eq!(err.work, receipt.unwrap());
            assert!(
                matches!(err.cause,NativeCscLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
        }
        Cut::Publish => {
            assert!(
                e.directions.last_completed.is_some()
                    && e.gauge.is_some()
                    && e.canonical.is_some()
                    && e.terminal_factor.is_some()
            );
            assert_eq!(at.pending_bytes, before.pending_bytes);
            let C::Lower(e0) = e.cause else {
                panic!("actual shared publication cancellation")
            };
            assert_eq!(e0.stage, NativeMnaInitialAcceptanceStageV1::Publish);
            assert!(e0.completed.nonlinear.is_some() && e0.completed.physical.is_some());
        }
    }
    // Failure/cancel has not altered permit lineage or published any result.
    flag.store(false, Ordering::SeqCst);
    let (token, r) = j
        .accept_native_mna_general_initial_v1(&mut permit, &st, &g, 0., lp, nl, &flag)
        .unwrap();
    assert_eq!(token.descriptor().lineage_id, 1);
    assert_eq!(token.as_slice(), &[1.; 2]);
    assert!(r.directions.last_completed.is_some());
    drop(token);
    clean(before, c.snapshot().unwrap());
}
#[test]
fn n6a2_r_private_real_lu_and_publish_cancellations() {
    for cut in [
        Cut::CorrectionPay,
        Cut::CorrectionCommit,
        Cut::SolvePay,
        Cut::SolveCommit,
        Cut::TerminalPay,
        Cut::TerminalCommit,
        Cut::Publish,
    ] {
        lane(cut);
    }
}
