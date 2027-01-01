//! Actual paid schema8 flush/cancel hooks; pre-code R, no fake state.
use super::*;
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
type O = NativePhysicsTextGeneralTimedPlanObservationOptionsV1;
type F = NativePhysicsTextTimedPlanObservationFrameV1;
type C = NativePhysicsTextTimedPlanObservationCauseV1;
static ID: AtomicU64 = AtomicU64::new(0);
const SUCCESS: &str = "NVMNATEXT6 1 2 2 2 3 1 2 0\n[topology]\nV 0 gnd\nG 0 gnd\n[parameters]\n0 2 V\n1 1 S\n[programs]\n0 2 2\n[driven]\n0 1\n[knots]\n0 s 2 s\n[amplitudes]\n2 V 1 S 2 V 1 S\n1 2 2\n[driven]\n0 1\n[knots]\n0 s 2 s\n[amplitudes]\n2 V 2 S 2 V 2 S\n[targets]\n0 s 1 s 1 s\n[methods]\nInitial BE Event\n[transitions]\n2 1\n[guess]\n2 V -2 A\n[end]\n";
const FLOAT: &str = "NVMNATEXT6 1 1 1 2 3 1 1 0\n[topology]\nG 0 gnd\n[parameters]\n0 1 S\n[programs]\n0 1 2\n[driven]\n0\n[knots]\n0 s 2 s\n[amplitudes]\n1 S 1 S\n1 1 2\n[driven]\n0\n[knots]\n0 s 2 s\n[amplitudes]\n-0 S -0 S\n[targets]\n0 s 1 s 1 s\n[methods]\nInitial BE Event\n[transitions]\n2 1\n[guess]\n0 V\n[end]\n";
struct Temp(PathBuf);
impl Temp {
    fn new(s: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n6a7b-r-private-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, s).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn opt(fill: u64) -> O {
    let terminal = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: fill,
    };
    O {
        observation: NativePhysicsTextTimedPlanObservationOptionsV1 {
            limits: ResourceLimitsV1 {
                resident_bytes: 128 << 20,
                work_credits: 1_000_000_000,
                payload_bytes: 32 << 20,
                disk_bytes: 0,
                workers: 1,
            },
            slots: LedgerSlotsV1 {
                jobs: 1,
                owners: 128,
                pins: 256,
                reservations: 64,
                metadata_bytes: 8_000_000,
            },
            input_bytes: 65536,
            response_bytes: 1 << 20,
            selection: NativePhysicsObservationSelectionV2::All,
        },
        linear: NativeMnaGeneralLinearPolicyV1 {
            correction: NativeCscLuPolicyV1 {
                profile: NativeCscLuProfileV1::OrdinaryF64,
                ..terminal
            },
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
            terminal,
        },
    }
}
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(c.clone())
    });
}
fn snap() -> ResourceContextSnapshotV1 {
    CAPTURE.with(|p| p.borrow().as_ref().unwrap().snapshot().unwrap())
}
fn begin() {
    native_physics::TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(capture)
    });
}
fn finish() -> ResourceContextSnapshotV1 {
    TEST_PROBE.with(|p| *p.borrow_mut() = None);
    native_physics::TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE.with(|p| *p.borrow_mut() = None);
    let s = CAPTURE.with(|p| p.borrow_mut().take().unwrap().snapshot().unwrap());
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
    s
}
fn fee(frame: F) -> u128 {
    match frame {
        F::Header => 384,
        F::StateBegin { ordinal } => 256 + if ordinal == 2 { 64 } else { 0 },
        F::LinearProof { .. } => 640,
        F::Observations { count, .. } => 128 + 8 * u128::from(count),
        F::StateEnd { .. } => 128,
        F::LinearFailurePrefix { .. } => 640,
        F::LinearFailureActive { .. } => 768,
        F::Failure { .. } => 256,
        F::End => 192,
    }
}
#[derive(Clone, Copy, Debug)]
struct Expect {
    accepted: u64,
    emitted: u64,
    committed: u64,
    emitted_events: u64,
    pulls: u64,
    proofs_before: u64,
    prefix_before: bool,
    active_before: bool,
    failure_before: bool,
    reads: u64,
}
fn expected(f: F, fail: bool) -> Expect {
    let mut e = Expect {
        accepted: 1,
        emitted: 0,
        committed: 0,
        emitted_events: 0,
        pulls: 0,
        proofs_before: 0,
        prefix_before: false,
        active_before: false,
        failure_before: false,
        reads: 0,
    };
    match f {
        F::Header => {}
        F::StateBegin { ordinal }
        | F::LinearProof { ordinal }
        | F::Observations { ordinal, .. }
        | F::StateEnd { ordinal } => {
            e.accepted = ordinal + 1;
            e.emitted = ordinal;
            e.committed = u64::from(ordinal == 2);
            e.pulls = ordinal;
            e.proofs_before =
                ordinal + u64::from(matches!(f, F::Observations { .. } | F::StateEnd { .. }));
            let n = if fail { 1 } else { 2 };
            e.reads = ordinal * n
                + if matches!(f, F::StateEnd { .. }) {
                    n
                } else {
                    0
                };
        }
        F::LinearFailurePrefix { .. } | F::LinearFailureActive { .. } | F::Failure { .. } => {
            e.accepted = 2;
            e.emitted = 2;
            e.pulls = 2;
            e.proofs_before = 2;
            e.reads = 2;
            e.prefix_before = !matches!(f, F::LinearFailurePrefix { .. });
            e.active_before = matches!(f, F::Failure { .. });
        }
        F::End => {
            e.accepted = if fail { 2 } else { 3 };
            e.emitted = e.accepted;
            e.committed = u64::from(!fail);
            e.emitted_events = e.committed;
            e.pulls = if fail { 2 } else { 3 };
            e.proofs_before = e.accepted;
            e.prefix_before = fail;
            e.active_before = fail;
            e.failure_before = fail;
            e.reads = if fail { 2 } else { 6 };
        }
    }
    e
}
#[inline(never)]
fn cancel_frame(frame: F, phase: u8, fail: bool) {
    let text = if fail { FLOAT } else { SUCCESS };
    let t = Temp::new(text);
    let flag = Arc::new(AtomicBool::new(false));
    let fc = flag.clone();
    let baseline = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let b = baseline.clone();
    let cut = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let h = cut.clone();
    let paid_bytes = Rc::new(Cell::new(0u64));
    let pb = paid_bytes.clone();
    let flush_before = Rc::new(Cell::new(0u64));
    let fb = flush_before.clone();
    let observed = Rc::new(RefCell::new(Vec::<(u64, u64, u64)>::new()));
    let ob = observed.clone();
    let reads_count = Rc::new(Cell::new(None::<usize>));
    let rc = reads_count.clone();
    let calls = Rc::new(Cell::new(0u64));
    let cc = calls.clone();
    begin();
    TEST_PROBE.with(|p| {
        *p.borrow_mut() = Some(Box::new(move |pt| {
            let (target, step, pr) = match pt {
                TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWork {
                    frame: f,
                    work,
                    progress,
                } if f == frame => {
                    assert_eq!(work, fee(f));
                    assert!(b.get().is_none());
                    b.set(Some(snap()));
                    fb.set(progress.flushed_bytes);
                    cc.set(cc.get() + 1);
                    (true, 0, Some(progress))
                }
                TestPoint::NativePhysicsTimedPlanObservationAfterOutputWork {
                    frame: f,
                    work,
                    progress,
                } if f == frame => {
                    assert_eq!(work, fee(f));
                    (true, 1, Some(progress))
                }
                TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWrite {
                    frame: f,
                    bytes,
                    progress,
                } if f == frame => {
                    pb.set(bytes);
                    assert_eq!(progress.response_bytes, fb.get() + bytes);
                    assert_eq!(progress.flushed_bytes, fb.get());
                    (true, 2, Some(progress))
                }
                TestPoint::NativePhysicsTimedPlanObservationAfterOutputWrite {
                    frame: f,
                    bytes,
                    progress,
                } if f == frame => {
                    assert_eq!(pb.get(), bytes);
                    assert_eq!(progress.flushed_bytes, fb.get() + bytes);
                    (true, 3, Some(progress))
                }
                TestPoint::NativePhysicsTimedPlanObservationRead {
                    ordinal,
                    index,
                    bits,
                } => {
                    assert!(h.get().is_none(), "no read after actual cut");
                    ob.borrow_mut().push((ordinal, index, bits));
                    (false, 0, None)
                }
                _ => (false, 0, None),
            };
            if target && step == phase {
                let e = expected(frame, fail);
                let pr = pr.unwrap();
                assert_eq!(
                    (
                        pr.accepted_prefix,
                        pr.committed_event_prefix,
                        pr.attempted_pulls
                    ),
                    (e.accepted, e.committed, e.pulls)
                );
                // Observation chunks pay before reading each value; at stage after write the chunk is read.
                let seen = ob.borrow().len();
                let expected = e.reads
                    + if matches!(frame, F::Observations { .. }) && phase >= 2 {
                        if fail { 1 } else { 2 }
                    } else {
                        0
                    };
                assert_eq!(seen, expected as usize);
                rc.set(Some(seen));
                assert!(h.get().is_none());
                h.set(Some(snap()));
                fc.store(true, Ordering::SeqCst);
            }
        }))
    });
    let mut out = Vec::new();
    let e = run_native_physics_text_general_timed_plan_observation_v1(
        &t.0,
        opt(if fail { 1 } else { 4 }),
        &mut out,
        &flag,
    )
    .unwrap_err();
    let after = finish();
    let before = baseline.get().unwrap();
    let at = cut.get().expect("actual hook reached");
    assert_eq!(calls.get(), 1);
    assert_eq!(reads_count.get(), Some(observed.borrow().len()));
    let p = e.progress;
    let x = p.common;
    let exp = expected(frame, fail);
    assert_eq!(
        (after.work_spent, after.payload_spent),
        (at.work_spent, at.payload_spent)
    );
    assert_eq!(
        after.work_spent - before.work_spent,
        if phase == 0 { 0 } else { fee(frame) }
    );
    assert_eq!(
        after.payload_spent - before.payload_spent,
        if phase >= 2 { paid_bytes.get() } else { 0 }
    );
    assert_eq!(after.payload_spent, text.len() as u64 + x.response_bytes);
    assert_eq!(
        (x.response_bytes, x.flushed_bytes),
        (
            flush_before.get() + if phase >= 2 { paid_bytes.get() } else { 0 },
            flush_before.get() + if phase == 3 { paid_bytes.get() } else { 0 }
        )
    );
    assert_eq!(out.len() as u64, x.flushed_bytes);
    let er = e.output.unwrap();
    assert_eq!(er.frame, Some(frame));
    assert!(matches!(er.cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled));
    assert_eq!(
        (
            x.accepted_prefix,
            x.committed_event_prefix,
            x.attempted_pulls
        ),
        (exp.accepted, exp.committed, exp.pulls)
    );
    assert_eq!(
        (x.emitted_prefix, x.emitted_event_prefix),
        (
            exp.emitted + u64::from(phase == 3 && matches!(frame, F::StateEnd { .. })),
            exp.emitted_events
                + u64::from(phase == 3 && matches!(frame, F::StateEnd { ordinal: 2 }))
        )
    );
    assert_eq!(
        p.linear_proofs_flushed,
        exp.proofs_before + u64::from(phase == 3 && matches!(frame, F::LinearProof { .. }))
    );
    assert_eq!(
        p.failure_prefix_flushed,
        exp.prefix_before || (phase == 3 && matches!(frame, F::LinearFailurePrefix { .. }))
    );
    assert_eq!(
        p.failure_active_flushed,
        exp.active_before || (phase == 3 && matches!(frame, F::LinearFailureActive { .. }))
    );
    assert_eq!(
        x.failure_emitted,
        exp.failure_before || (phase == 3 && matches!(frame, F::Failure { .. }))
    );
    assert_eq!(x.footer_emitted, phase == 3 && matches!(frame, F::End));
    if fail
        && matches!(
            frame,
            F::LinearFailurePrefix { .. }
                | F::LinearFailureActive { .. }
                | F::Failure { .. }
                | F::End
        )
    {
        assert!(matches!(
            e.file.unwrap().cause,
            NativePhysicsTextGeneralTimedPlanCauseV1::Consumer {
                last_step_error: Some(_),
                ..
            }
        ));
    }
}
#[test]
fn n6a7b_r_private_actual_success_hooks_and_cleanup() {
    for f in [
        F::Header,
        F::StateBegin { ordinal: 0 },
        F::LinearProof { ordinal: 0 },
        F::Observations {
            ordinal: 0,
            start: 0,
            count: 2,
        },
        F::StateEnd { ordinal: 0 },
        F::LinearProof { ordinal: 2 },
        F::StateBegin { ordinal: 2 },
        F::StateEnd { ordinal: 2 },
        F::End,
    ] {
        for phase in 0..4 {
            cancel_frame(f, phase, false);
        }
    }
}
#[test]
fn n6a7b_r_private_actual_diagnostic_hooks_and_cleanup() {
    for f in [
        F::LinearFailurePrefix {
            attempted_ordinal: Some(2),
        },
        F::LinearFailureActive {
            attempted_ordinal: Some(2),
        },
        F::Failure {
            attempted_ordinal: Some(2),
        },
        F::End,
    ] {
        for phase in 0..4 {
            cancel_frame(f, phase, true)
        }
    }
}
#[test]
fn n6a7b_r_private_actual_read_cancel_after_proof_no_replay() {
    let t = Temp::new(SUCCESS);
    for after_read in [false, true] {
        let flag = Arc::new(AtomicBool::new(false));
        let fc = flag.clone();
        let hit = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
        let h = hit.clone();
        let reads = Rc::new(RefCell::new(Vec::new()));
        let rd = reads.clone();
        begin();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |pt| {
                let cut = match pt {
                    TestPoint::NativePhysicsTimedPlanObservationBeforeRead {
                        ordinal: 0,
                        index: 1,
                    } => !after_read,
                    TestPoint::NativePhysicsTimedPlanObservationRead {
                        ordinal,
                        index,
                        bits,
                    } => {
                        rd.borrow_mut().push((ordinal, index, bits));
                        after_read && ordinal == 0 && index == 1
                    }
                    _ => false,
                };
                if cut {
                    assert!(h.get().is_none());
                    h.set(Some(snap()));
                    fc.store(true, Ordering::SeqCst);
                }
            }))
        });
        let mut out = Vec::new();
        let e = run_native_physics_text_general_timed_plan_observation_v1(
            &t.0,
            opt(4),
            &mut out,
            &flag,
        )
        .unwrap_err();
        let end = finish();
        let at = hit.get().unwrap();
        assert_eq!(
            (end.work_spent, end.payload_spent),
            (at.work_spent, at.payload_spent)
        );
        let p = e.progress;
        assert_eq!(
            (
                p.common.accepted_prefix,
                p.common.emitted_prefix,
                p.common.attempted_pulls,
                p.linear_proofs_flushed
            ),
            (1, 0, 0, 1)
        );
        assert_eq!(p.common.active_ordinal, Some(0));
        assert_eq!(p.common.observations_emitted, 0);
        assert_eq!(p.common.flushed_bytes, out.len() as u64);
        assert_eq!(p.common.response_bytes, p.common.flushed_bytes);
        assert_eq!(
            end.payload_spent,
            SUCCESS.len() as u64 + p.common.response_bytes
        );
        let expected = [(0, 0, 2f64.to_bits()), (0, 1, (-2f64).to_bits())];
        assert_eq!(
            reads.borrow().as_slice(),
            if after_read {
                &expected[..]
            } else {
                &expected[..1]
            }
        );
        assert!(
            matches!(e.output.unwrap().cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
        );
    }
}
#[test]
fn n6a7b_r_private_lower_cancel_never_formats_fabricated_diagnostic() {
    let t = Temp::new(SUCCESS);
    let flag = Arc::new(AtomicBool::new(false));
    let fc = flag.clone();
    let armed = Rc::new(Cell::new(false));
    let a = armed.clone();
    let hit = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let h = hit.clone();
    let attempts = Rc::new(Cell::new(0u64));
    let ac = attempts.clone();
    begin();
    TEST_PROBE.with(|p| {
        *p.borrow_mut() = Some(Box::new(move |pt| match pt {
            TestPoint::NativePhysicsTimedPlanObservationAfterOutputWrite {
                frame: F::StateEnd { ordinal: 1 },
                ..
            } => a.set(true),
            TestPoint::NativeCscLuBeforeCommit { factor: true, .. }
                if a.get() && h.get().is_none() =>
            {
                h.set(Some(snap()));
                fc.store(true, Ordering::SeqCst);
            }
            TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWork {
                frame:
                    F::LinearFailurePrefix {
                        attempted_ordinal: Some(2),
                    },
                work,
                ..
            } => {
                assert_eq!(work, 640);
                assert!(h.get().is_some());
                ac.set(ac.get() + 1);
            }
            TestPoint::NativePhysicsTimedPlanObservationAfterOutputWork {
                frame: F::LinearFailurePrefix { .. },
                ..
            } => panic!("already-cancelled lower failure charged output"),
            _ => {}
        }))
    });
    let mut out = Vec::new();
    let e =
        run_native_physics_text_general_timed_plan_observation_v1(&t.0, opt(4), &mut out, &flag)
            .unwrap_err();
    let final_s = finish();
    let at = hit.get().expect("real Event factor commit reached");
    assert_eq!(attempts.get(), 1);
    assert_eq!(
        (final_s.work_spent, final_s.payload_spent),
        (at.work_spent, at.payload_spent)
    );
    assert_eq!(
        (
            e.progress.common.accepted_prefix,
            e.progress.common.emitted_prefix,
            e.progress.common.committed_event_prefix,
            e.progress.common.attempted_pulls,
            e.progress.linear_proofs_flushed
        ),
        (2, 2, 0, 2, 2)
    );
    assert!(
        !e.progress.failure_prefix_flushed
            && !e.progress.failure_active_flushed
            && !e.progress.common.failure_emitted
            && !e.progress.common.footer_emitted
    );
    assert!(
        matches!(e.output.unwrap(),NativePhysicsTextTimedPlanObservationOutputErrorV1{frame:Some(F::LinearFailurePrefix{attempted_ordinal:Some(2)}),cause:C::Ledger{error},..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert!(matches!(
        e.file.unwrap().cause,
        NativePhysicsTextGeneralTimedPlanCauseV1::Consumer {
            last_step_error: Some(_),
            ..
        }
    ));
    assert_eq!(e.progress.common.flushed_bytes, out.len() as u64);
    assert_eq!(
        std::str::from_utf8(&out)
            .unwrap()
            .matches("\"kind\":\"linear_proof\"")
            .count(),
        2
    );
}
