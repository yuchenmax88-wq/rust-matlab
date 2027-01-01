//! Actual schema6 cancellation, tariff and cleanup hooks; no mock numerical state.
use super::*;
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
type O = NativePhysicsTextTimedPlanObservationOptionsV1;
type F = NativePhysicsTextTimedPlanObservationFrameV1;
type C = NativePhysicsTextTimedPlanObservationCauseV1;
static ID: AtomicU64 = AtomicU64::new(0);
const DECK: &str = "NVMNATEXT5 1 2 2 2 3 1 2 0\n[topology]\nV 0 gnd\nG 0 gnd\n[parameters]\n0 2 V\n1 1 S\n[programs]\n0 1 2\n[driven]\n1\n[knots]\n0 s 1 s\n[amplitudes]\n1 S 1 S\n1 1 2\n[driven]\n1\n[knots]\n0 s 1 s\n[amplitudes]\n2 S 2 S\n[targets]\n0 s 1 s 1 s\n[methods]\nInitial BE Event\n[transitions]\n2 1\n[guess]\n2 V -2 A\n[end]\n";
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n5b2f2-r-private-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&p, DECK).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn opt() -> O {
    O {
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
    }
}
thread_local! {static CAPTURE:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture(c: &ResourceContextV1) {
    CAPTURE.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(c.clone());
    });
}
fn snap() -> ResourceContextSnapshotV1 {
    CAPTURE.with(|p| p.borrow().as_ref().unwrap().snapshot().unwrap())
}
fn begin() {
    native_physics::TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(capture);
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
#[inline(never)]
fn cancel_lane(lane: u8) {
    let t = Temp::new();
    let flag = Arc::new(AtomicBool::new(false));
    let fc = flag.clone();
    let hit = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let h = hit.clone();
    let before = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
    let b = before.clone();
    let reads = Rc::new(RefCell::new(Vec::<(u64, u64, u64)>::new()));
    let rd = reads.clone();
    begin();
    TEST_PROBE.with(|p| {
        *p.borrow_mut() = Some(Box::new(move |pt| {
            let cut = match pt {
                TestPoint::NativePhysicsTimedPlanBeforeConsumer => lane == 0,
                TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWork {
                    frame: F::Header,
                    work,
                    progress,
                } => {
                    assert_eq!(work, 256);
                    assert_eq!(progress.accepted_prefix, 1);
                    b.set(Some(snap()));
                    lane == 1
                }
                TestPoint::NativePhysicsTimedPlanObservationAfterOutputWork {
                    frame: F::Header,
                    work,
                    ..
                } => {
                    assert_eq!(work, 256);
                    lane == 2
                }
                TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWrite {
                    frame: F::Header,
                    bytes,
                    progress,
                } => {
                    assert_eq!(progress.response_bytes, bytes);
                    assert_eq!(progress.flushed_bytes, 0);
                    lane == 3
                }
                TestPoint::NativePhysicsTimedPlanObservationAfterOutputWrite {
                    frame: F::Header,
                    bytes,
                    progress,
                } => {
                    assert_eq!(progress.flushed_bytes, bytes);
                    assert!(progress.header_emitted);
                    lane == 4
                }
                TestPoint::NativePhysicsTimedPlanObservationBeforeRead {
                    ordinal: 0,
                    index: 1,
                } => lane == 5,
                TestPoint::NativePhysicsTimedPlanObservationRead {
                    ordinal,
                    index,
                    bits,
                } => {
                    rd.borrow_mut().push((ordinal, index, bits));
                    lane == 6 && ordinal == 0 && index == 1
                }
                TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWork {
                    frame: F::StateBegin { ordinal: 2 },
                    work,
                    progress,
                } => {
                    assert_eq!(work, 448);
                    assert_eq!(
                        (
                            progress.accepted_prefix,
                            progress.emitted_prefix,
                            progress.committed_event_prefix,
                            progress.emitted_event_prefix
                        ),
                        (3, 2, 1, 0)
                    );
                    assert_eq!(progress.active_ordinal, None);
                    lane == 7
                }
                TestPoint::NativePhysicsTimedPlanObservationAfterOutputWrite {
                    frame: F::StateBegin { ordinal: 2 },
                    progress,
                    ..
                } => {
                    assert_eq!(progress.active_ordinal, Some(2));
                    assert!(progress.state_begin_emitted);
                    lane == 8
                }
                TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWork {
                    frame: F::End,
                    work,
                    progress,
                } => {
                    assert_eq!(work, 192);
                    assert!(progress.terminal_confirmed && progress.exhausted);
                    assert_eq!(progress.accepted_prefix, progress.emitted_prefix);
                    lane == 9
                }
                TestPoint::NativePhysicsTimedPlanObservationAfterOutputWrite {
                    frame: F::End,
                    progress,
                    ..
                } => {
                    assert!(progress.footer_emitted);
                    lane == 10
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
    let e = run_native_physics_text_open_timed_plan_observation_v1(&t.0, opt(), &mut out, &flag)
        .unwrap_err();
    let final_s = finish();
    let at = hit.get().expect("real checkpoint reached");
    let p = e.progress;
    assert_eq!(
        (final_s.work_spent, final_s.payload_spent),
        (at.work_spent, at.payload_spent)
    );
    assert_eq!(final_s.payload_spent, DECK.len() as u64 + p.response_bytes);
    assert_eq!(p.flushed_bytes, out.len() as u64);
    assert_eq!(p.accepted_prefix, if lane <= 6 { 1 } else { 3 });
    assert_eq!(p.committed_event_prefix, u64::from(lane >= 7));
    assert_eq!(
        p.attempted_pulls,
        if lane <= 6 {
            0
        } else if lane <= 8 {
            2
        } else {
            3
        }
    );
    if lane == 0 {
        assert!(e.output.is_none());
        assert!(out.is_empty());
        assert!(e.file.as_ref().unwrap().initial.is_some());
        assert_eq!(p.current_step_index, Some(0));
    } else {
        assert!(
            matches!(e.output.unwrap().cause,C::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        if lane <= 4 {
            let base = before.get().unwrap();
            assert_eq!(
                final_s.work_spent - base.work_spent,
                if lane == 1 { 0 } else { 256 }
            );
        }
    }
    if lane == 5 {
        assert_eq!(&*reads.borrow(), &[(0, 0, 2f64.to_bits())]);
    }
    if lane == 6 {
        assert_eq!(
            &*reads.borrow(),
            &[(0, 0, 2f64.to_bits()), (0, 1, (-2f64).to_bits())]
        );
    }
    if lane == 7 {
        assert_eq!(p.active_ordinal, None);
        assert_eq!(p.emitted_prefix, 2);
    }
    if lane == 8 {
        assert_eq!(p.active_ordinal, Some(2));
        assert_eq!(p.emitted_prefix, 2);
    }
    if lane >= 9 {
        assert_eq!((p.emitted_prefix, p.emitted_event_prefix), (3, 1));
        assert!(p.terminal_confirmed && p.exhausted);
    }
    assert_eq!(p.footer_emitted, lane == 10);
}
#[test]
fn n5b2f2_r_actual_cancellation_boundary_and_cleanup() {
    for lane in 0..11 {
        cancel_lane(lane);
    }
}

#[test]
fn n5b2f2_r_real_floating_failure_tariff_and_cancellation_prefix() {
    let t = Temp::new();
    let deck = "NVMNATEXT5 1 1 1 2 3 1 1 0\n[topology]\nG 0 gnd\n[parameters]\n0 1 S\n[programs]\n0 1 2\n[driven]\n0\n[knots]\n0 s 2 s\n[amplitudes]\n1 S 1 S\n1 1 2\n[driven]\n0\n[knots]\n0 s 2 s\n[amplitudes]\n-0 S -0 S\n[targets]\n0 s 1 s 1 s\n[methods]\nInitial BE Event\n[transitions]\n2 1\n[guess]\n0 V\n[end]\n";
    std::fs::write(&t.0, deck).unwrap();
    for lane in 0..3 {
        let flag = Arc::new(AtomicBool::new(false));
        let fc = flag.clone();
        let hit = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
        let h = hit.clone();
        let calls = Rc::new(Cell::new(0u32));
        let cc = calls.clone();
        begin();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |pt| {
                let cut = match pt {
                    TestPoint::NativePhysicsTimedPlanObservationBeforeOutputWork {
                        frame: F::Failure { .. },
                        work,
                        progress,
                    } => {
                        cc.set(cc.get() + 1);
                        assert_eq!(work, 384);
                        assert_eq!(
                            (
                                progress.accepted_prefix,
                                progress.emitted_prefix,
                                progress.committed_event_prefix,
                                progress.emitted_event_prefix
                            ),
                            (2, 2, 0, 0)
                        );
                        lane == 0
                    }
                    TestPoint::NativePhysicsTimedPlanObservationAfterOutputWork {
                        frame: F::Failure { .. },
                        work,
                        ..
                    } => {
                        assert_eq!(work, 384);
                        lane == 1
                    }
                    TestPoint::NativePhysicsTimedPlanObservationAfterOutputWrite {
                        frame: F::Failure { .. },
                        progress,
                        ..
                    } => {
                        assert!(progress.failure_emitted);
                        lane == 2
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
        let e =
            run_native_physics_text_open_timed_plan_observation_v1(&t.0, opt(), &mut out, &flag)
                .unwrap_err();
        let final_s = finish();
        let at = hit.get().unwrap();
        assert_eq!(calls.get(), 1);
        assert_eq!(
            (final_s.work_spent, final_s.payload_spent),
            (at.work_spent, at.payload_spent)
        );
        assert_eq!(e.progress.accepted_prefix, 2);
        assert_eq!(e.progress.emitted_prefix, 2);
        assert_eq!(e.progress.committed_event_prefix, 0);
        assert_eq!(e.progress.attempted_pulls, 2);
        assert!(!e.progress.footer_emitted);
        assert_eq!(e.progress.failure_emitted, lane == 2);
        assert_eq!(
            final_s.payload_spent,
            deck.len() as u64 + e.progress.response_bytes
        );
        assert!(
            matches!(e.output.unwrap().cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
        );
    }
}
