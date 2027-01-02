//! Independently witnessed actual general writer and file ingress hooks.
use super::*;
use std::{
    cell::{Cell, RefCell},
    io::Write,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
const TEXT: &str = "NVMNATEXT7 3 9 10 1 4 5\n[topology]\nG 0 gnd\nG 1 gnd\nVCCS 0 gnd 1 gnd\nVCCS 1 gnd 0 gnd\nVCCS 0 gnd 2 gnd\nVCCS 1 gnd 2 gnd\nV 2 gnd\nR 2 gnd\nL 2 gnd\n[parameters]\n0 1 S\n1 1 S\n2 2 S\n3 1 S\n4 -3 S\n5 -2 S\n6 1 V\n7 1 ohm\n8 1 H 1 A\n[driven]\n6\n[knots]\n0 s\n.5 s\n1 s\n2 s\n[amplitudes]\n1 V\n5 V\n1 V\n1 V\n[guess]\n1 V\n1 V\n1 V\n-2 A\n1 A\n[end]\n";
struct Temp(PathBuf);
impl Temp {
    fn new(s: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n6b3-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, s).unwrap();
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
type Opt = NativePhysicsTextGeneralAdaptiveFileOptionsV1;
type R = NativePhysicsGeneralAdaptiveObservationRunReceiptV1;
type FE = NativePhysicsTextGeneralAdaptiveFileRunErrorV1;
type Cause = NativePhysicsGeneralAdaptiveObservationCauseV1;
type F = NativePhysicsGeneralAdaptiveObservationFrameV1;
type B = NativePhysicsAdaptiveObservationFrameV1;
fn options() -> Opt {
    let lu = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: 25,
    };
    Opt {
        file: NativePhysicsAdaptiveFileOptionsV1 {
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
                reservations: 64,
                pins: 256,
                metadata_bytes: 8_000_000,
            },
            input_bytes: TEXT.len() as u64,
            response_bytes: 1 << 20,
            selection: NativePhysicsObservationSelectionV2::All,
            initial_time: 0.,
            policy: NativePhysicsAdaptiveFilePolicyV1 {
                end_time: 0.5,
                minimum_h: 0.125,
                initial_h: 0.5,
                maximum_h: 0.5,
                tolerance: NativeMnaAdaptiveBeToleranceV1 {
                    absolute_v: 0.25,
                    absolute_a: 0.25,
                    relative: 0.,
                },
                max_total_attempts: 4,
                max_consecutive_rejections: 2,
            },
        },
        linear: NativeMnaGeneralLinearPolicyV1 {
            correction: NativeCscLuPolicyV1 {
                profile: NativeCscLuProfileV1::OrdinaryF64,
                ..lu
            },
            terminal: lu,
            solve: NativeCscLuSolvePolicyV1 {
                audit: NativeCscLuAuditV1::ExactComponentwise,
                relative_tolerance_bits: 0,
            },
        },
    }
}
fn expected() -> Vec<F> {
    let mut f = vec![
        F::Base { frame: B::Header },
        F::Base {
            frame: B::StateBegin { ordinal: 0 },
        },
        F::InitialProof,
        F::Base {
            frame: B::Observations {
                ordinal: 0,
                start: 0,
                count: 5,
            },
        },
        F::Base {
            frame: B::StateEnd { ordinal: 0 },
        },
    ];
    for round in 0..3 {
        f.push(F::Base {
            frame: B::RoundBegin { round },
        });
        for step in 0..3 {
            f.push(F::Base {
                frame: B::TrialStep { round, step },
            });
            f.push(F::TrialProof { round, step });
        }
        f.push(F::Base {
            frame: B::RoundEnd { round },
        });
        if round != 0 {
            for ordinal in [2 * round - 1, 2 * round] {
                f.extend([
                    F::Base {
                        frame: B::StateBegin { ordinal },
                    },
                    F::Base {
                        frame: B::Observations {
                            ordinal,
                            start: 0,
                            count: 5,
                        },
                    },
                    F::Base {
                        frame: B::StateEnd { ordinal },
                    },
                ]);
            }
        }
    }
    f.push(F::Base { frame: B::End });
    assert_eq!(f.len(), 42);
    f
}
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(c.clone());
    });
}
fn before() {
    native_physics::TEST_NATIVE_PHYSICS_ADAPTIVE_FILE_CONTEXT_PROBE.with(|x| {
        assert!(x.borrow().is_none());
        *x.borrow_mut() = Some(capture);
    });
}
fn after() -> ResourceContextSnapshotV1 {
    native_physics::TEST_NATIVE_PHYSICS_ADAPTIVE_FILE_CONTEXT_PROBE
        .with(|x| *x.borrow_mut() = None);
    let c = CAPTURE.with(|x| x.borrow_mut().take().unwrap());
    let s = c.snapshot().unwrap();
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
    s
}
fn cost(f: F) -> u128 {
    match f {
        F::InitialProof | F::TrialProof { .. } => 640,
        F::Base { frame } => match frame {
            B::Header | B::RoundBegin { .. } | B::RoundEnd { .. } => 256,
            B::Observations { count, .. } => 128 + 8 * u128::from(count),
            _ => 128,
        },
    }
}
// Test the exact public inline error, without wrapping it in an extra allocation.
#[allow(clippy::result_large_err)]
fn call(p: &Path, o: Opt, w: &mut dyn Write, flag: &AtomicBool) -> Result<R, FE> {
    run_native_physics_text_general_adaptive_file_v1(p, o, w, flag)
}
fn success(result: &Result<R, FE>) -> &R {
    match result {
        Ok(r) => r,
        Err(error) => panic!("unexpected file failure {error:?}"),
    }
}
fn host_failure(result: &Result<R, FE>) -> &NativePhysicsGeneralAdaptiveObservationRunErrorV1 {
    match result {
        Err(FE::Host { error }) => error,
        Err(other) => panic!("unexpected ingress {other:?}"),
        Ok(_) => panic!("expected genuine host failure"),
    }
}
fn captured_work() -> u128 {
    CAPTURE.with(|x| x.borrow().as_ref().unwrap().snapshot().unwrap().work_spent)
}
#[inline(never)]
fn observe_complete(p: &Path) -> (Vec<F>, Vec<u128>, Vec<u8>, u128) {
    let frames = Rc::new(RefCell::new(Vec::new()));
    let f = frames.clone();
    let pre = Rc::new(RefCell::new(Vec::new()));
    let w = pre.clone();
    let writes = Rc::new(Cell::new(0));
    let ww = writes.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |point| match point {
            TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputWork {
                frame,
                work,
                ..
            } => {
                assert_eq!(work, cost(frame));
                f.borrow_mut().push(frame);
                w.borrow_mut().push(captured_work());
            }
            TestPoint::NativePhysicsGeneralAdaptiveObservationAfterOutputFlush { .. } => {
                ww.set(ww.get() + 1)
            }
            _ => {}
        }))
    });
    let mut out = Vec::new();
    let result = call(p, options(), &mut out, &NO);
    let r = success(&result);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let s = after();
    assert_eq!(writes.get(), 42);
    assert_eq!(r.progress.common.flushed_bytes, out.len() as u64);
    assert_eq!(s.work_spent, r.job.work_spent);
    let frames = frames.borrow().clone();
    let pre = pre.borrow().clone();
    assert_eq!(frames, expected());
    assert_eq!(frames.iter().copied().map(cost).sum::<u128>(), 11592);
    (frames, pre, out, s.work_spent)
}
#[inline(never)]
fn cancel_frame(p: &Path, target: F, lane: u8, prefix: &[u8], line: &[u8]) {
    let flag = Arc::new(AtomicBool::new(false));
    let c = flag.clone();
    let seen = Rc::new(Cell::new(0));
    let h = seen.clone();
    let subsequent = Rc::new(Cell::new(0));
    let sh = subsequent.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |point| {
            let mut trigger = false;
            match point {
                TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputWork {
                    frame,
                    work,
                    ..
                } => {
                    if c.load(Ordering::SeqCst) {
                        sh.set(sh.get() + 1);
                    }
                    if frame == target && lane == 0 {
                        assert_eq!(work, cost(frame));
                        trigger = true;
                    }
                }
                TestPoint::NativePhysicsGeneralAdaptiveObservationAfterOutputWork {
                    frame,
                    work,
                    ..
                } if frame == target && lane == 1 => {
                    assert_eq!(work, cost(frame));
                    trigger = true;
                }
                TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputWrite {
                    frame,
                    progress,
                    ..
                } if frame == target && lane == 2 => {
                    assert!(progress.common.response_bytes > progress.common.flushed_bytes);
                    trigger = true;
                }
                TestPoint::NativePhysicsGeneralAdaptiveObservationAfterOutputWrite {
                    frame,
                    progress,
                    ..
                } if frame == target && lane == 3 => {
                    assert!(progress.common.response_bytes > progress.common.flushed_bytes);
                    trigger = true;
                }
                TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputFlush {
                    frame,
                    progress,
                    ..
                } if frame == target && lane == 4 => {
                    assert!(progress.common.response_bytes > progress.common.flushed_bytes);
                    trigger = true;
                }
                TestPoint::NativePhysicsGeneralAdaptiveObservationAfterOutputFlush {
                    frame,
                    progress,
                    ..
                } if frame == target && lane == 5 => {
                    assert_eq!(
                        progress.common.response_bytes,
                        progress.common.flushed_bytes
                    );
                    trigger = true;
                }
                _ => {}
            }
            if trigger {
                h.set(h.get() + 1);
                c.store(true, Ordering::SeqCst);
            }
        }))
    });
    let mut out = Vec::new();
    let result = call(p, options(), &mut out, &flag);
    let e = host_failure(&result);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let _ = after();
    assert_eq!(seen.get(), 1);
    assert_eq!(subsequent.get(), 0);
    assert_eq!(e.frame, Some(target));
    assert!(matches!(&e.cause,Cause::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled));
    let n = prefix.len();
    let p = e.progress;
    assert_eq!(
        p.common.flushed_bytes,
        (n + if lane == 5 { line.len() } else { 0 }) as u64
    );
    assert_eq!(
        p.common.response_bytes,
        (n + if lane >= 2 { line.len() } else { 0 }) as u64
    );
    let mut expect = prefix.to_vec();
    if lane >= 3 {
        expect.extend(line);
    }
    assert_eq!(out, expect);
    let committed = lane == 5;
    let initial = target != F::InitialProof || committed;
    if matches!(
        target,
        F::InitialProof | F::TrialProof { .. } | F::Base { frame: B::End }
    ) {
        assert_eq!(p.initial_proof_emitted, initial);
    }
    match target {
        F::InitialProof => assert_eq!(p.trial_proofs_flushed, 0),
        F::TrialProof { round, step } => {
            assert_eq!(
                p.trial_proofs_flushed,
                3 * round + step + u64::from(committed)
            );
            assert_eq!(p.active_trial_proofs, step + u64::from(committed));
            assert_eq!(p.common.trial_steps_emitted, step + 1);
        }
        F::Base { frame: B::End } => {
            assert_eq!(p.common.footer_emitted, committed);
            assert_eq!(p.trial_proofs_flushed, 9);
        }
        _ => {}
    }
}
#[test]
fn n6b3_r_actual_new_paid_hook_cuts_and_post_footer() {
    let p = Temp::new(TEXT);
    let (frames, _, base, _) = observe_complete(p.path());
    let mut n = 0;
    for (f, line) in frames
        .into_iter()
        .zip(base.split_inclusive(|&b| b == b'\n'))
    {
        if matches!(
            f,
            F::InitialProof | F::TrialProof { .. } | F::Base { frame: B::End }
        ) {
            for lane in 0..6 {
                cancel_frame(p.path(), f, lane, &base[..n], line)
            }
        }
        n += line.len();
    }
}
#[inline(never)]
fn work_cut(p: &Path, target: F, cap: u128, prefix: &[u8]) {
    let mut o = options();
    o.file.limits.work_credits = cap;
    let mut out = Vec::new();
    before();
    let result = call(p, o, &mut out, &NO);
    let e = host_failure(&result);
    let _ = after();
    assert_eq!(e.frame, Some(target));
    assert!(matches!(&e.cause,Cause::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit));
    assert_eq!(out, prefix);
    assert_eq!(e.progress.common.flushed_bytes, prefix.len() as u64);
    assert_eq!(e.progress.common.response_bytes, prefix.len() as u64);
}
#[test]
fn n6b3_r_every_frame_actual_work_one_short() {
    let p = Temp::new(TEXT);
    let (frames, pre, base, _) = observe_complete(p.path());
    let mut n = 0;
    for ((f, w), line) in frames
        .into_iter()
        .zip(pre)
        .zip(base.split_inclusive(|&b| b == b'\n'))
    {
        work_cut(p.path(), f, w + cost(f) - 1, &base[..n]);
        n += line.len();
    }
}
#[test]
fn n6b3_r_text_actual_six_owners_and_eof() {
    let p = Temp::new(TEXT);
    let sections = Rc::new(RefCell::new(Vec::new()));
    let s = sections.clone();
    let eof = Rc::new(Cell::new(false));
    let e = eof.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |point| match point {
            TestPoint::NativePhysicsTextSectionCommitted {
                stage,
                owner,
                capacity_bytes,
            } => s.borrow_mut().push((stage, owner, capacity_bytes)),
            TestPoint::NativePhysicsTextAfterEofAuthorization { offset } => {
                assert_eq!(offset, TEXT.len() as u64);
                e.set(true);
            }
            TestPoint::NativePhysicsGeneralAdaptiveObservationBeforeOutputWork { .. } => {
                assert!(e.get())
            }
            TestPoint::MnaScheduleBeforePair { .. }
            | TestPoint::MnaScheduleAfterAuthorization { .. } => {
                panic!("invented authored schedule")
            }
            _ => {}
        }))
    });
    let mut out = Vec::new();
    let result = call(p.path(), options(), &mut out, &NO);
    let r = success(&result);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let _ = after();
    assert!(eof.get());
    assert_eq!(r.progress.common.emitted_prefix, 5);
    use NativePhysicsStageV1 as S;
    let s = sections.borrow();
    assert_eq!(
        s.iter().map(|x| (x.0, x.2)).collect::<Vec<_>>(),
        [
            (S::Topology, 360),
            (S::Parameters, 80),
            (S::Ordinals, 8),
            (S::Knots, 32),
            (S::Table, 32),
            (S::Guess, 40)
        ]
    );
    for (i, x) in s.iter().enumerate() {
        assert!(!s[..i].iter().any(|y| y.1 == x.1));
    }
}
#[inline(never)]
fn lower_cut(p: &Path, second: bool) {
    let flag = Arc::new(AtomicBool::new(false));
    let c = flag.clone();
    let count = Rc::new(Cell::new(0u32));
    let n = count.clone();
    before();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |point| {
            if let TestPoint::MnaAdaptiveBeAfterAction { stage, index, .. } = point
                && stage == NativeMnaAdaptiveBeStageV1::Compare
                && index == Some(1)
            {
                n.set(n.get() + 1);
                if n.get() == if second { 2 } else { 1 } {
                    c.store(true, Ordering::SeqCst);
                }
            }
        }))
    });
    let mut out = Vec::new();
    let result = call(p, options(), &mut out, &flag);
    let e = host_failure(&result);
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let _ = after();
    assert_eq!(count.get(), if second { 2 } else { 1 });
    assert!(e.frame.is_none());
    assert_eq!(e.progress.common.accepted_prefix, 1);
    assert_eq!(e.progress.common.emitted_prefix, 1);
    assert_eq!(e.progress.common.completed_rounds, u64::from(second));
    assert_eq!(e.progress.common.emitted_rounds, u64::from(second));
    assert_eq!(e.progress.trial_proofs_flushed, 3 * u64::from(second));
    assert_eq!(e.progress.common.flushed_bytes, out.len() as u64);
    assert!(!e.progress.common.footer_emitted);
    assert_eq!(
        out.split_inclusive(|&b| b == b'\n').count(),
        if second { 13 } else { 5 }
    );
    assert_eq!(e.last_round.is_some(), second);
    lower_cause(e);
}
#[inline(never)]
fn lower_cause(e: &NativePhysicsGeneralAdaptiveObservationRunErrorV1) {
    match &e.cause {
        Cause::Controller { error } => {
            assert_eq!(error.stage, NativeMnaAdaptiveBeControllerStageV1::Trial);
            assert!(error.completed.trial.is_none());
            match &error.cause {
                NativeMnaGeneralAdaptiveBeControllerCauseV1::Trial { error } => {
                    assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Compare);
                    assert!(
                        matches!(&error.cause,NativeMnaGeneralAdaptiveBeCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
                    );
                    assert_eq!(error.completed.proofs.iter().flatten().count(), 3);
                    assert_eq!(error.completed.common.steps.iter().flatten().count(), 3);
                    assert!(error.completed.common.publication.is_none());
                }
                other => panic!("bad trial cause {other:?}"),
            }
        }
        other => panic!("bad controller cause {other:?}"),
    }
}
#[test]
fn n6b3_r_lower_private_prefix_after_initial_and_after_rejected_round() {
    let p = Temp::new(TEXT);
    lower_cut(p.path(), false);
    lower_cut(p.path(), true);
}
