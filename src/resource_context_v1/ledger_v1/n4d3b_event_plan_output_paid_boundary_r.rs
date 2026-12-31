//! N4d3b independent pre-code actual output cancellation and context cleanup.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static ID: AtomicU64 = AtomicU64::new(0);
type Options = NativePhysicsTextEventPlanOptionsV1;
const FIRST: &str =
    "0.015625 s 0.125 s 0.125 s 1 s 0.125 V 0.75 A 0 1 1 4 0 V rising 2 V 0.0625 s 0";
const NEXT: &str =
    "0.015625 s 0.125 s 0.125 s 0.375 s 0.125 V 0.75 A 0 1 2 4 2 A rising 3 A 0.0625 s 0";
fn deck(rows: &str, count: u64) -> String {
    format!(
        "NVMNATEXT3 1 3 4 1 4 3 3 {count}\n[topology]\nV 0 gnd\nR 0 gnd\nL 0 gnd\n[parameters]\n0 99 V\n1 1 ohm\n2 1 H 1 A\n[driven]\n0\n[left-knots]\n0 s\n0.5 s\n1 s\n2 s\n[left-amplitudes]\n1 V\n5 V\n1 V\n1 V\n[right-knots]\n0 s\n0.125 s\n2 s\n[right-amplitudes]\n3 V\n3 V\n3 V\n[initial-guess]\n1 V\n-2 A\n1 A\n[event-guess]\n3 V\n-4.21875 A\n1.21875 A\n[initial-segment]\n0 s {FIRST}\n[transitions]\n{rows}[end]\n"
    )
}
struct Temp(PathBuf);
impl Temp {
    fn new(text: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n4d3a-r-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, text).unwrap();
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
fn options() -> Options {
    Options {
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
            metadata_bytes: 2_000_000,
        },
        input_bytes: 65536,
    }
}
type O = NativePhysicsTextEventPlanObservationOptionsV1;
type F = NativePhysicsTextEventPlanObservationFrameV1;
type OC = NativePhysicsTextEventPlanObservationCauseV1;
type Status = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
fn opt() -> O {
    let o = options();
    O {
        limits: o.limits,
        slots: o.slots,
        input_bytes: o.input_bytes,
        response_bytes: 1 << 20,
        selection: NativePhysicsObservationSelectionV2::All,
    }
}
thread_local! {static CAPTURE_R:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE_R.with(|q| {
        assert!(q.borrow().is_none());
        *q.borrow_mut() = Some(c.clone());
    });
}
fn live() -> ResourceContextSnapshotV1 {
    CAPTURE_R.with(|q| q.borrow().as_ref().unwrap().snapshot().unwrap())
}
#[test]
fn n4d3b_r_actual_cancel_at_work_write_read_and_intercommit() {
    for lane in 0..7 {
        assert_cancel_lane(lane);
    }
}
#[inline(never)]
fn assert_cancel_lane(lane: u8) {
    let text = deck(&format!("0 R {NEXT}\n"), 1);
    let t = Temp::new(&text);
    let flag = Arc::new(AtomicBool::new(false));
    let fc = flag.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let read = Rc::new(RefCell::new(Vec::<(u64, u64, u64)>::new()));
    let rd = read.clone();
    let header_before = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let hb = header_before.clone();
    let samples = Rc::new(Cell::new(0u64));
    let sa = samples.clone();
    let step_events = Rc::new(Cell::new(0u64));
    let ev = step_events.clone();
    native_physics::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE
        .with(|q| *q.borrow_mut() = Some(capture));
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let cut = match pt {
                TestPoint::NativePhysicsEventPlanObservationBeforeOutputWork {
                    frame: F::Header,
                    work,
                    progress,
                } => {
                    assert_eq!(work, 256);
                    assert_eq!(progress.accepted_prefix, 1);
                    hb.set(Some(live()));
                    lane == 0
                }
                TestPoint::NativePhysicsEventPlanObservationAfterOutputWork {
                    frame: F::Header,
                    work,
                    ..
                } => {
                    assert_eq!(work, 256);
                    lane == 1
                }
                TestPoint::NativePhysicsEventPlanObservationBeforeOutputWrite {
                    frame: F::Header,
                    bytes,
                    progress,
                } => {
                    assert_eq!(progress.response_bytes, bytes);
                    assert_eq!(progress.flushed_bytes, 0);
                    lane == 2
                }
                TestPoint::NativePhysicsEventPlanObservationAfterOutputWrite {
                    frame: F::Header,
                    bytes,
                    progress,
                } => {
                    assert_eq!(progress.flushed_bytes, bytes);
                    assert!(progress.header_emitted);
                    lane == 3
                }
                TestPoint::NativePhysicsEventPlanObservationBeforeRead {
                    ordinal: 0,
                    index: 1,
                } => lane == 4,
                TestPoint::NativePhysicsEventPlanObservationRead {
                    ordinal,
                    index,
                    bits,
                } => {
                    rd.borrow_mut().push((ordinal, index, bits));
                    lane == 5 && ordinal == 0 && index == 1
                }
                TestPoint::MnaDriveBeforeAction {
                    stage: NativeMnaDriveStageV1::TimeValidation,
                    ..
                } => {
                    sa.set(sa.get() + 1);
                    false
                }
                TestPoint::MnaAdaptiveBeGuardTransitionBeforeRestart {
                    event_publication, ..
                } => {
                    assert_eq!(
                        (event_publication.authorized, event_publication.barriers),
                        (64, 1)
                    );
                    ev.set(ev.get() + 1);
                    lane == 6
                }
                _ => false,
            };
            if cut {
                assert!(!h.get());
                h.set(true);
                fc.store(true, Ordering::SeqCst)
            }
        }))
    });
    let mut out = Vec::new();
    let result =
        run_native_physics_text_event_plan_observation_v1(t.path(), opt(), &mut out, &flag);
    let e = result.as_ref().unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    native_physics::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE.with(|q| *q.borrow_mut() = None);
    let final_snap = CAPTURE_R.with(|q| {
        q.borrow_mut()
            .take()
            .expect("actual single context")
            .snapshot()
            .unwrap()
    });
    assert!(hit.get());
    assert_eq!(
        (
            final_snap.committed_bytes,
            final_snap.pending_bytes,
            final_snap.live_owners,
            final_snap.live_pin_slots,
            final_snap.live_reservations,
            final_snap.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(final_snap.health, ResourceLedgerHealthV1::Ready);
    assert!(
        matches!(e.output.unwrap().cause,OC::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    let p = e.progress;
    assert_eq!(p.flushed_bytes, out.len() as u64);
    assert_eq!(
        final_snap.payload_spent,
        text.len() as u64 + p.response_bytes
    );
    assert!(!p.footer_emitted);
    let header = header_before.get().unwrap();
    assert_eq!(header.payload_spent, text.len() as u64);
    let f = e.file.as_ref().unwrap();
    let job = f.job.unwrap();
    assert_eq!(job.work_spent, final_snap.work_spent);
    assert_eq!(job.payload_spent, final_snap.payload_spent);
    if lane <= 5 {
        assert_eq!(
            (
                p.accepted_prefix,
                p.retained_prefix,
                p.completed_actions,
                p.committed_event_prefix,
                p.committed_begin_prefix
            ),
            (1, 0, 0, 0, 0)
        );
        assert!(matches!(
            &f.cause,
            NativePhysicsTextEventPlanCauseV1::Consumer {
                stop_requested: true,
                last_step_error: None
            }
        ));
        assert_eq!(step_events.get(), 0);
        if lane <= 3 {
            let fee = if lane == 0 { 0 } else { 256 };
            assert_eq!(job.work_spent - header.work_spent, fee);
            assert_eq!(p.header_emitted, lane == 3);
            assert_eq!(p.response_bytes > 0, lane >= 2);
            assert!(read.borrow().is_empty());
        } else {
            assert_eq!(job.work_spent - header.work_spent, 256 + 192 + 152);
            assert_eq!(p.active_ordinal, Some(0));
            assert!(p.state_begin_emitted);
            assert_eq!(p.observations_emitted, 0);
            let expected = if lane == 4 {
                vec![(0, 0, 1f64.to_bits())]
            } else {
                vec![(0, 0, 1f64.to_bits()), (0, 1, (-2f64).to_bits())]
            };
            assert_eq!(*read.borrow(), expected);
        }
    } else {
        assert_eq!(step_events.get(), 1);
        assert_eq!(
            (
                p.accepted_prefix,
                p.retained_prefix,
                p.emitted_accepted_prefix,
                p.emitted_retained_prefix,
                p.emitted_prefix
            ),
            (2, 2, 1, 2, 3)
        );
        assert_eq!(
            (
                p.completed_actions,
                p.emitted_actions,
                p.committed_event_prefix,
                p.committed_begin_prefix,
                p.emitted_event_prefix,
                p.emitted_begin_prefix
            ),
            (2, 1, 1, 0, 0, 0)
        );
        assert_eq!(
            (p.status, p.next_ordinal, p.active_action),
            (Some(Status::RestartPending), 0, Some(1))
        );
        assert!(matches!(
            &f.cause,
            NativePhysicsTextEventPlanCauseV1::Consumer {
                last_step_error: Some(_),
                ..
            }
        ));
        let s = f.summary.as_ref().unwrap();
        assert_eq!(s.current.state.method, NativeMnaEvaluationMethodV1::Event);
        assert_eq!(
            s.current.state,
            s.pending_event
                .as_ref()
                .unwrap()
                .event
                .acceptance
                .acceptance
                .state
        );
        assert!(samples.get() >= 1);
    }
}
#[test]
fn n4d3b_r_actual_ingress_eof_cancel_no_header_no_fake_state() {
    let text = deck(&format!("0 R {NEXT}\n"), 1);
    let t = Temp::new(&text);
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    native_physics::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE
        .with(|q| *q.borrow_mut() = Some(capture));
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| match pt {
            TestPoint::NativePhysicsTextAfterEofAuthorization { offset } => {
                assert_eq!(offset, text.len() as u64);
                f.store(true, Ordering::SeqCst);
            }
            TestPoint::NativePhysicsEventPlanObservationBeforeOutputWork { .. } => {
                panic!("untrusted ingress emitted frame")
            }
            _ => {}
        }))
    });
    let mut out = Vec::new();
    let result =
        run_native_physics_text_event_plan_observation_v1(t.path(), opt(), &mut out, &flag);
    let e = result.as_ref().unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    native_physics::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE.with(|q| *q.borrow_mut() = None);
    let snap = CAPTURE_R.with(|q| q.borrow_mut().take().unwrap().snapshot().unwrap());
    assert!(out.is_empty());
    assert!(e.output.is_none());
    assert_eq!(
        e.progress,
        NativePhysicsTextEventPlanObservationProgressV1::default()
    );
    let f = e.file.as_ref().unwrap();
    assert_eq!(f.stage, NativePhysicsTextEventPlanStageV1::End);
    assert!(f.initial.is_none() && f.summary.is_none());
    assert_eq!(
        (
            snap.committed_bytes,
            snap.pending_bytes,
            snap.live_owners,
            snap.live_pin_slots,
            snap.live_reservations,
            snap.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
}
