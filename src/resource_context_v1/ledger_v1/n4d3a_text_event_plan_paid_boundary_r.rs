//! N4d3a independent, pre-code actual resource and callback test.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
type Options = NativePhysicsTextEventPlanOptionsV1;
type Stage = NativePhysicsTextEventPlanStageV1;
type Cause = NativePhysicsTextEventPlanCauseV1;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextEventPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextEventPlanConsumerStopV1;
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
#[derive(Default)]
struct Counter {
    calls: u64,
}
impl NativePhysicsTextEventPlanConsumerV1 for Counter {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        assert_eq!(
            s.job_snapshot().unwrap().pending_bytes,
            s.evidence().row_actual_capacity_bytes
        );
        Ok(())
    }
}
#[test]
fn n4d3a_r_actual_scratch_cancel_no_consumer_drop_before_release() {
    for lane in 0..7 {
        let text = deck(&format!("0 R {NEXT}\n"), 1);
        let t = Temp::new(&text);
        let mut c = Counter::default();
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let h = seen.clone();
        let stages = Rc::new(RefCell::new(Vec::<(u8, u64)>::new()));
        let trace = stages.clone();
        let row_bytes = std::mem::size_of::<NativeMnaAdaptiveBeGuardTransitionRosterRowV1>() as u64;
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| {
                let cut = match pt {
                    TestPoint::NativePhysicsEventPlanRowsBeforeAdmit { requested_bytes } => {
                        assert_eq!(requested_bytes, row_bytes);
                        lane == 0
                    }
                    TestPoint::NativePhysicsEventPlanRowsBeforeNative { requested_bytes } => {
                        assert_eq!(requested_bytes, row_bytes);
                        lane == 1
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterNative {
                        requested_bytes,
                        actual_capacity_bytes,
                    } => {
                        assert_eq!(requested_bytes, row_bytes);
                        assert!(actual_capacity_bytes >= requested_bytes);
                        trace.borrow_mut().push((0, actual_capacity_bytes));
                        lane == 2
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterActual {
                        actual_capacity_bytes,
                    } => {
                        trace.borrow_mut().push((1, actual_capacity_bytes));
                        lane == 3
                    }
                    TestPoint::NativePhysicsEventPlanRowsBeforePush { index } => {
                        assert_eq!(index, 0);
                        lane == 4
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterPush { index } => {
                        assert_eq!(index, 0);
                        lane == 5
                    }
                    TestPoint::NativePhysicsTextAfterEofAuthorization { offset } => {
                        assert_eq!(offset, text.len() as u64);
                        lane == 6
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterVecDrop {
                        actual_capacity_bytes,
                    } => {
                        trace.borrow_mut().push((2, actual_capacity_bytes));
                        false
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterRelease {
                        actual_capacity_bytes,
                    } => {
                        trace.borrow_mut().push((3, actual_capacity_bytes));
                        false
                    }
                    _ => false,
                };
                if cut {
                    h.set(true);
                    f.store(true, Ordering::SeqCst)
                }
            }))
        });
        let e =
            run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &flag).unwrap_err();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(seen.get());
        assert_eq!(c.calls, 0);
        assert!(
            matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}} if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        assert_eq!(
            e.stage,
            if lane <= 3 {
                Stage::RowsScratch
            } else if lane == 4 {
                Stage::Rows
            } else {
                Stage::End
            }
        );
        assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
        let trace = stages.borrow();
        if lane >= 2 {
            let actual = trace.iter().find(|x| x.0 == 0).unwrap().1;
            // Actual allocator return must be inspected even if cancellation
            // is set at its return checkpoint.
            assert_eq!(*trace, [(0, actual), (1, actual), (2, actual), (3, actual)]);
        } else if lane == 1 {
            // No allocation or actual bytes exist yet, but the reservation
            // must still release after the empty holder is destroyed.
            assert!(!trace.iter().any(|x| x.0 <= 1));
        }
    }
}
#[test]
fn n4d3a_r_real_eof_append_and_no_callback() {
    let text = deck(&format!("0 R {NEXT}\n"), 1);
    let t = Temp::new(&text);
    let mut c = Counter::default();
    let path = t.path().to_owned();
    let seen = Rc::new(Cell::new(false));
    let h = seen.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if let TestPoint::NativePhysicsTextAfterEofAuthorization { offset } = pt {
                assert_eq!(offset, text.len() as u64);
                h.set(true);
                use std::io::Write;
                std::fs::OpenOptions::new()
                    .append(true)
                    .open(&path)
                    .unwrap()
                    .write_all(b"x")
                    .unwrap();
            }
        }))
    });
    let e = run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &NO).unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert!(seen.get());
    assert_eq!(c.calls, 0);
    assert_eq!(e.stage, Stage::End);
    assert!(matches!(
        e.cause,
        Cause::Ingress {
            cause: NativePhysicsCauseV1::FileFormat { .. }
        }
    ));
    assert!(e.evidence.is_none() && e.summary.is_none());
}
#[test]
fn n4d3a_r_real_borrowed_scratch_success_and_paid_push_delta() {
    let text = deck(&format!("0 R {NEXT}\n"), 1);
    let t = Temp::new(&text);
    let mut c = Counter::default();
    let trace = Rc::new(RefCell::new(Vec::<(u8, u64)>::new()));
    let ts = trace.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| match pt {
            TestPoint::NativePhysicsEventPlanRowsAfterNative {
                actual_capacity_bytes,
                ..
            } => ts.borrow_mut().push((0, actual_capacity_bytes)),
            TestPoint::NativePhysicsEventPlanRowsAfterActual {
                actual_capacity_bytes,
            } => ts.borrow_mut().push((1, actual_capacity_bytes)),
            TestPoint::NativePhysicsEventPlanRowsAfterPush { index } => {
                assert_eq!(index, 0);
                ts.borrow_mut().push((4, index))
            }
            TestPoint::NativePhysicsEventPlanRowsAfterVecDrop {
                actual_capacity_bytes,
            } => ts.borrow_mut().push((2, actual_capacity_bytes)),
            TestPoint::NativePhysicsEventPlanRowsAfterRelease {
                actual_capacity_bytes,
            } => ts.borrow_mut().push((3, actual_capacity_bytes)),
            _ => {}
        }))
    });
    let r = run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &NO).unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let actual = r.evidence.row_actual_capacity_bytes;
    assert_eq!(c.calls, 1);
    assert_eq!(r.job.pending_bytes, actual);
    assert_eq!(
        *trace.borrow(),
        [(0, actual), (1, actual), (4, 0), (2, actual), (3, actual)]
    );
}
#[test]
fn n4d3a_r_one_credit_short_real_row_push() {
    let text = deck(&format!("0 R {NEXT}\n"), 1);
    let t = Temp::new(&text);
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if matches!(
                pt,
                TestPoint::NativePhysicsEventPlanRowsBeforePush { index: 0 }
            ) {
                f.store(true, Ordering::SeqCst)
            }
        }))
    });
    let mut c = Counter::default();
    let cut =
        run_native_physics_text_event_plan_v1(t.path(), options(), &mut c, &flag).unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert_eq!(cut.stage, Stage::Rows);
    assert_eq!(c.calls, 0);
    let paid = cut.job.unwrap().work_spent;
    let mut o = options();
    o.limits.work_credits = paid;
    let pushed = Rc::new(Cell::new(false));
    let p = pushed.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            if matches!(pt, TestPoint::NativePhysicsEventPlanRowsAfterPush { .. }) {
                p.set(true)
            }
        }))
    });
    let e = run_native_physics_text_event_plan_v1(t.path(), o, &mut c, &NO).unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    assert_eq!(e.stage, Stage::Rows);
    assert!(!pushed.get());
    assert_eq!(c.calls, 0);
    assert!(
        matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}} if error.code==ResourceLedgerCodeV1::WorkLimit)
    );
    assert_eq!(e.job.unwrap().work_spent, paid);
}
// Independent POST-CODE actual allocator and cleanup supplement. Append
// to private n4d3a_text_event_plan_paid_boundary_r.rs.
thread_local! {static EVENT_PLAN_CAPTURE_R:RefCell<Option<ResourceContextV1>>=const{RefCell::new(None)};}
fn capture_event_plan_r(ctx: &ResourceContextV1) {
    EVENT_PLAN_CAPTURE_R.with(|c| {
        assert!(c.borrow().is_none());
        *c.borrow_mut() = Some(ctx.clone());
    });
}
fn event_plan_live_r() -> ResourceContextSnapshotV1 {
    EVENT_PLAN_CAPTURE_R.with(|c| {
        c.borrow()
            .as_ref()
            .expect("authentic live context")
            .snapshot()
            .unwrap()
    })
}
#[test]
fn n4d3a_r_actual_row_allocator_excess_and_resident_one_byte_short_cleanup() {
    let text = deck(&format!("0 R {NEXT}\n"), 1);
    let t = Temp::new(&text);
    let row_bytes = std::mem::size_of::<NativeMnaAdaptiveBeGuardTransitionRosterRowV1>() as u64;
    let mut actual_required = 0;
    for reject in [false, true] {
        native_physics::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(capture_event_plan_r);
        });
        // Only the real borrowed-row allocator is forced to reserve extra.
        // All program, initial guess, and structure allocations are untouched.
        group_native::TEST_EVENT_PLAN_ROWS_RESERVE_EXTRA.with(|x| x.set(4096));
        let observations = Rc::new(RefCell::new(
            Vec::<(u8, u64, ResourceContextSnapshotV1)>::new(),
        ));
        let obs = observations.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| {
                let x = match pt {
                    TestPoint::NativePhysicsEventPlanRowsAfterNative {
                        requested_bytes,
                        actual_capacity_bytes,
                    } => {
                        assert_eq!(requested_bytes, row_bytes);
                        assert!(actual_capacity_bytes >= 4097 * row_bytes);
                        Some((0, actual_capacity_bytes))
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterActual {
                        actual_capacity_bytes,
                    } => Some((1, actual_capacity_bytes)),
                    TestPoint::NativePhysicsEventPlanRowsAfterVecDrop {
                        actual_capacity_bytes,
                    } => Some((2, actual_capacity_bytes)),
                    TestPoint::NativePhysicsEventPlanRowsAfterRelease {
                        actual_capacity_bytes,
                    } => Some((3, actual_capacity_bytes)),
                    _ => None,
                };
                if let Some((stage, bytes)) = x {
                    obs.borrow_mut().push((stage, bytes, event_plan_live_r()));
                }
            }))
        });
        let mut o = options();
        if reject {
            o.limits.resident_bytes = actual_required - 1;
        }
        let mut c = Counter::default();
        let result = run_native_physics_text_event_plan_v1(t.path(), o, &mut c, &NO);
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        group_native::TEST_EVENT_PLAN_ROWS_RESERVE_EXTRA.with(|x| x.set(0));
        native_physics::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE
            .with(|q| *q.borrow_mut() = None);
        let final_snap =
            EVENT_PLAN_CAPTURE_R.with(|c| c.borrow_mut().take().unwrap().snapshot().unwrap());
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
        let obs = observations.borrow();
        let (_, actual, before) = obs[0];
        assert_eq!(obs[0].0, 0);
        assert_eq!(before.pending_bytes, row_bytes);
        assert_eq!(before.live_reservations, 1);
        let n = before.committed_bytes + actual;
        assert!(
            n > before.peak_resident_bytes,
            "actual excess must be beyond all prior ingress peak"
        );
        if reject {
            assert_eq!(n, actual_required);
            assert_eq!(c.calls, 0);
            let e = result.unwrap_err();
            assert_eq!(e.stage, Stage::RowsScratch);
            assert!(
                matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}} if
                error.code==ResourceLedgerCodeV1::ResidentLimit && error.need==Some(n as u128) &&
                error.cap==Some((n-1) as u128))
            );
            assert_eq!(obs.iter().map(|x| x.0).collect::<Vec<_>>(), [0, 2, 3]);
            // Native return is real even when its capacity is refused.
            assert_eq!(obs[1].2.allocator_returns, before.allocator_returns + 1);
            assert_eq!(obs[1].2.accepted_allocations, before.accepted_allocations);
            assert_eq!(obs[1].2.pending_bytes, row_bytes);
        } else {
            actual_required = n;
            assert_eq!(c.calls, 1);
            let r = result.unwrap();
            assert_eq!(r.evidence.row_requested_bytes, row_bytes);
            assert_eq!(r.evidence.row_actual_capacity_bytes, actual);
            assert_eq!(r.job.pending_bytes, actual);
            assert_eq!(obs.iter().map(|x| x.0).collect::<Vec<_>>(), [0, 1, 2, 3]);
            let after = obs[1].2;
            assert_eq!(after.pending_bytes, actual);
            assert_eq!(after.allocator_returns, before.allocator_returns + 1);
            assert_eq!(after.accepted_allocations, before.accepted_allocations + 1);
            assert_eq!(after.live_owners, before.live_owners);
            assert_eq!(after.live_pin_slots, before.live_pin_slots);
            assert_eq!(after.committed_bytes, before.committed_bytes);
            assert_eq!(obs[2].2.pending_bytes, actual);
        }
        // Actual vector has been dropped at stage2, reservation retained
        // until stage3. No change in owners/pins or paid work in cleanup.
        let dropped = obs[obs.len() - 2].2;
        let released = obs[obs.len() - 1].2;
        assert_eq!(dropped.live_reservations, 1);
        assert_eq!(released.live_reservations, 0);
        assert_eq!(released.pending_bytes, 0);
        assert_eq!(
            (
                released.work_spent,
                released.payload_spent,
                released.committed_bytes,
                released.live_owners,
                released.live_pin_slots
            ),
            (
                dropped.work_spent,
                dropped.payload_spent,
                dropped.committed_bytes,
                dropped.live_owners,
                dropped.live_pin_slots
            )
        );
        assert_eq!(final_snap.work_spent, released.work_spent);
        assert_eq!(final_snap.payload_spent, released.payload_spent);
    }
}
