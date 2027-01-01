//! Private actual shared one-sample endpoint and real cancellation boundaries.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
const X: u64 = u64::MAX;
static NO: AtomicBool = AtomicBool::new(false);
type C = NativeMnaDrivenGeneralAcceptanceCauseV1;
type D = NativeMnaGeneralDiagnosticCauseV1;
type DC = NativeMnaGeneralDirectionCauseV1;
type St = NativeCscLuStageV1;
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
    let p = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 4,
    };
    (
        NativeMnaGeneralLinearPolicyV1 {
            correction: p,
            terminal: p,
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
macro_rules! setup {
    ($j:ident,$st:ident,$pr:ident,$x:ident) => {
        let t = $j
            .import_u64(
                &[
                    10, 0, 2, X, X, 10, 1, 2, X, X, 3, 0, 2, 1, 2, 3, 1, 2, 0, 2, 2, 2, 0, X, X, 2,
                    2, 1, X, X, 10, 0, 2, X, X,
                ],
                &NO,
            )
            .unwrap()
            .0;
        let p = $j.import_f64(&[1., 1., 2., 1., 0., 0., 1.], &NO).unwrap().0;
        let src = $j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
        let $st = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let o = $j.import_u64(&[4, 5, 6], &NO).unwrap().0;
        let time = $j.import_f64(&[0., 2.], &NO).unwrap().0;
        let v = $j.import_f64(&[0., 0., -0., 6., 4., -0.], &NO).unwrap().0;
        let $pr = $j
            .bind_native_mna_drive_program_v3(&$st, &o, &time, &v, &NO)
            .unwrap()
            .0;
        let $x = $j.import_f64(&[0.; 2], &NO).unwrap().0;
    };
}
struct Probe;
impl Drop for Probe {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_MNA_DRIVEN_ENDPOINT_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_MNA_DRIVE_PWL_BRACKET_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_MNA_DRIVE_SAMPLE_PROBE.with(|p| *p.borrow_mut() = None);
    }
}
#[inline(never)]
fn success(interior: bool) {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_driven_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, g);
    let (lp, nl) = policies();
    let before = c.snapshot().unwrap();
    let pd = pr.descriptor();
    let ptr = pr.values().as_ptr() as usize;
    let time = if interior { 1f64 } else { 0f64 };
    let counts = Rc::new(Cell::new([0u64; 3]));
    let seen = Rc::new(Cell::new(None::<(NativeMnaDrivePwlDescriptorV1, usize)>));
    let s = seen.clone();
    let pc = counts.clone();
    TEST_MNA_DRIVEN_ENDPOINT_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |o| {
            let target = match *o.sample {
                NativeMnaDrivePwlDescriptorV1::Exact(d) => {
                    assert!(!interior);
                    assert_eq!(d.program, pd);
                    assert_eq!(o.row.as_ptr() as usize, ptr);
                    d.target_time_bits
                }
                NativeMnaDrivePwlDescriptorV1::Interpolated(d) => {
                    assert!(interior);
                    assert_eq!(d.program, pd);
                    assert_ne!(o.row.as_ptr() as usize, ptr);
                    d.target_time_bits
                }
            };
            assert_eq!(target, time.to_bits());
            assert_eq!(o.ordinals, &[4, 5, 6]);
            assert_eq!(&o.row[..2], if interior { &[3., 2.] } else { &[0., 0.] });
            assert_eq!(o.row[2].to_bits(), (-0f64).to_bits());
            let now = (*o.sample, o.row.as_ptr() as usize);
            if let Some(previous) = s.get() {
                assert_eq!(previous, now);
            } else {
                s.set(Some(now));
            }
            let mut n = pc.get();
            n[match o.phase {
                NativeMnaDrivenEndpointPhaseV1::EvaluationBound => 0,
                NativeMnaDrivenEndpointPhaseV1::ConvergedTerminal => 1,
                NativeMnaDrivenEndpointPhaseV1::PhysicalBound => 2,
            }] += 1;
            pc.set(n);
        }))
    });
    let exact = Rc::new(Cell::new(0));
    let e = exact.clone();
    TEST_MNA_DRIVE_SAMPLE_PROBE
        .with(|q| *q.borrow_mut() = Some(Box::new(move |_| e.set(e.get() + 1))));
    let brackets = Rc::new(Cell::new(0));
    let b = brackets.clone();
    TEST_MNA_DRIVE_PWL_BRACKET_PROBE
        .with(|q| *q.borrow_mut() = Some(Box::new(move |_| b.set(b.get() + 1))));
    let actions = Rc::new(Cell::new(0));
    let a = actions.clone();
    let publish = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let p = publish.clone();
    let cc = c.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| match pt {
            TestPoint::MnaDrivePwlAfterInterpolateAction { cost, .. } => {
                assert_eq!(cost, 512);
                a.set(a.get() + 1);
            }
            TestPoint::MnaInitialAcceptanceBeforeFinalAdmission { .. } => {
                p.set(Some(cc.snapshot().unwrap()))
            }
            _ => {}
        }))
    });
    let probe = Probe;
    let (t, r) = j
        .accept_native_mna_driven_general_initial_v1(&mut permit, &st, &g, &pr, time, lp, nl, &NO)
        .unwrap();
    drop(probe);
    assert_eq!(counts.get(), [if interior { 2 } else { 1 }, 1, 1]);
    assert_eq!(exact.get(), u64::from(!interior));
    assert_eq!(brackets.get(), u64::from(interior));
    assert_eq!(actions.get(), if interior { 3 } else { 0 });
    let desc = match r.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(x) => NativeMnaDrivePwlDescriptorV1::Exact(x.descriptor),
        NativeMnaDrivePwlReceiptV1::Interpolated(x) => {
            NativeMnaDrivePwlDescriptorV1::Interpolated(x.descriptor)
        }
    };
    assert_eq!(seen.get().unwrap().0, desc);
    let at = publish.get().expect("real final admission");
    assert_eq!(at.pending_bytes, before.pending_bytes);
    assert_eq!(at.live_reservations, before.live_reservations);
    assert_eq!(
        at.committed_bytes,
        before.committed_bytes
            + if interior {
                t.values().capacity_bytes()
            } else {
                0
            }
    );
    assert_eq!(at.live_owners, before.live_owners + u32::from(interior));
    assert_eq!(t.as_slice(), if interior { &[1.; 2] } else { &[0.; 2] });
    drop(t);
    clean(before, c.snapshot().unwrap());
}
#[test]
fn n6a3_r_private_actual_single_sample_and_endpoint_owner_lifetime() {
    success(false);
    success(true);
}
#[derive(Clone, Copy)]
enum Cut {
    SamplePay,
    SampleCommit,
    CorrectionPay,
    CorrectionCommit,
    SolvePay,
    SolveCommit,
    TerminalPay,
    TerminalCommit,
    Publish,
}
#[inline(never)]
fn cancel_lane(cut: Cut) {
    let l = lim();
    let (c, mut permit) =
        create_native_mna_driven_general_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    setup!(j, st, pr, g);
    let (lp, nl) = policies();
    let before = c.snapshot().unwrap();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let cc = c.clone();
    let hit = Rc::new(Cell::new(
        None::<(ResourceContextSnapshotV1, Option<WorkPrepayReceiptV1>)>,
    ));
    let h = hit.clone();
    let trace = Rc::new(RefCell::new(Vec::<bool>::new()));
    let done = trace.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let (selected, work) = match pt {
                TestPoint::MnaDrivePwlAfterInterpolateAction {
                    index: 0,
                    cost: 512,
                    work,
                } => (matches!(cut, Cut::SamplePay), Some(work)),
                TestPoint::MnaDrivePwlBeforeCommit => (matches!(cut, Cut::SampleCommit), None),
                TestPoint::NativeCscLuAfterAction {
                    stage, cost, work, ..
                } => {
                    let v = done.borrow();
                    let selected = match cut {
                        Cut::CorrectionPay => v.is_empty() && stage == St::PivotScan && cost == 8,
                        Cut::SolvePay => {
                            v.as_slice() == [true] && stage == St::Forward && cost == 8
                        }
                        Cut::TerminalPay => {
                            v.as_slice() == [true, false] && stage == St::PivotScan && cost == 8
                        }
                        _ => false,
                    };
                    (selected, Some(work))
                }
                TestPoint::NativeCscLuBeforeCommit { factor, work } => {
                    let mut v = done.borrow_mut();
                    let selected = match cut {
                        Cut::CorrectionCommit => factor && v.is_empty(),
                        Cut::SolveCommit => !factor && v.as_slice() == [true],
                        Cut::TerminalCommit => factor && v.as_slice() == [true, false],
                        _ => false,
                    };
                    v.push(factor);
                    (selected, Some(work))
                }
                TestPoint::MnaInitialAcceptanceBeforeFinalAdmission { lineage_id, .. } => {
                    assert_eq!(lineage_id, 1);
                    (matches!(cut, Cut::Publish), None)
                }
                _ => (false, None),
            };
            if selected {
                assert!(h.get().is_none());
                h.set(Some((cc.snapshot().unwrap(), work)));
                f.store(true, Ordering::SeqCst);
            }
        }))
    });
    let probe = Probe;
    let e = match j.accept_native_mna_driven_general_initial_v1(
        &mut permit,
        &st,
        &g,
        &pr,
        1.,
        lp,
        nl,
        &flag,
    ) {
        Ok(_) => panic!("no cancelled publication"),
        Err(e) => e,
    };
    drop(probe);
    let (at, work) = hit.get().expect("actual selected hook");
    let after = c.snapshot().unwrap();
    clean(before, after);
    assert_eq!(after.work_spent, at.work_spent);
    match cut {
        Cut::SamplePay | Cut::SampleCommit => {
            assert!(
                e.gauge.is_none()
                    && e.canonical.is_none()
                    && e.terminal_factor.is_none()
                    && e.directions.last_completed.is_none()
            );
            let C::Lower(NativeMnaDrivenAcceptanceErrorV1::Sample {
                error: NativeMnaDrivePwlErrorV1::Interpolation(err),
                ..
            }) = e.cause
            else {
                panic!("actual interpolation cancellation")
            };
            assert!(
                matches!(err.cause,NativeMnaDrivePwlCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            if matches!(cut, Cut::SamplePay) {
                assert_eq!(err.initialized_values, 0);
                assert_eq!(err.interpolation_work, work.unwrap());
            } else {
                assert_eq!(err.initialized_values, 3);
            }
            assert!(trace.borrow().is_empty());
        }
        Cut::CorrectionPay | Cut::CorrectionCommit | Cut::SolvePay | Cut::SolveCommit => {
            assert!(
                e.gauge.is_none()
                    && e.canonical.is_none()
                    && e.terminal_factor.is_none()
                    && e.directions.last_completed.is_none()
            );
            let C::Direction {
                completed,
                sample,
                progress,
            } = e.cause
            else {
                panic!("typed correction fault")
            };
            assert!(completed.initial_evaluation.is_some() && completed.nonlinear.is_none());
            assert!(
                matches!(sample,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.initialized_values==3)
            );
            let err = match progress.cause {
                DC::Factor(e) => {
                    assert!(matches!(cut, Cut::CorrectionPay | Cut::CorrectionCommit));
                    assert!(progress.factor.is_none());
                    e
                }
                DC::Solve(e) => {
                    assert!(matches!(cut, Cut::SolvePay | Cut::SolveCommit));
                    assert!(progress.factor.is_some());
                    e
                }
                _ => panic!("actual lower LU refusal"),
            };
            assert_eq!(err.work, work.unwrap());
            assert!(
                matches!(err.cause,NativeCscLuCauseV1::Ledger{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
        }
        Cut::TerminalPay | Cut::TerminalCommit => {
            assert!(
                e.directions.last_completed.is_some()
                    && e.gauge.is_some()
                    && e.canonical.is_some()
                    && e.terminal_factor.is_none()
            );
            let C::Diagnostic {
                completed,
                sample,
                cause: D::Factor(err),
            } = e.cause
            else {
                panic!("actual terminal factor failure")
            };
            assert!(completed.nonlinear.is_some() && completed.physical.is_none());
            assert!(
                matches!(sample,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.initialized_values==3)
            );
            assert_eq!(err.work, work.unwrap());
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
            assert_eq!(at.committed_bytes, before.committed_bytes + 16);
            assert_eq!(at.live_owners, before.live_owners + 1);
            let C::Lower(NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                error,
                sample: Some(s),
            }) = e.cause
            else {
                panic!("actual lower publish refusal")
            };
            assert!(
                matches!(s,NativeMnaDrivePwlReceiptV1::Interpolated(r)if r.initialized_values==3)
            );
            assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Publish);
            assert!(error.completed.nonlinear.is_some() && error.completed.physical.is_some());
        }
    }
    flag.store(false, Ordering::SeqCst);
    let (t, _) = j
        .accept_native_mna_driven_general_initial_v1(&mut permit, &st, &g, &pr, 1., lp, nl, &flag)
        .unwrap();
    assert_eq!(t.descriptor().state.lineage_id, 1);
    assert_eq!(t.as_slice(), &[1.; 2]);
    drop(t);
    clean(before, c.snapshot().unwrap());
}
#[test]
fn n6a3_r_private_real_sample_lu_and_publish_cancel() {
    for cut in [
        Cut::SamplePay,
        Cut::SampleCommit,
        Cut::CorrectionPay,
        Cut::CorrectionCommit,
        Cut::SolvePay,
        Cut::SolveCommit,
        Cut::TerminalPay,
        Cut::TerminalCommit,
        Cut::Publish,
    ] {
        cancel_lane(cut);
    }
}
