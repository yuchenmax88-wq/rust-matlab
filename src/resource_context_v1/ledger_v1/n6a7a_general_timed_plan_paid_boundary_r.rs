//! Actual context/scratch/EOF cancellation resource proof.
use super::*;
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static ID: AtomicU64 = AtomicU64::new(0);
type Opt = NativePhysicsTextGeneralTimedPlanOptionsV1;
type Stage = NativePhysicsTextTimedPlanStageV1;
type Cause = NativePhysicsTextGeneralTimedPlanCauseV1;
type Session<'s, 'r, 'a, 'j, 'c> = NativePhysicsTextGeneralTimedPlanSessionV1<'s, 'r, 'a, 'j, 'c>;
type Stop = NativePhysicsTextTimedPlanConsumerStopV1;
fn deck(extra: bool) -> String {
    let p = if extra { 5 } else { 4 };
    format!(
        "NVMNATEXT6 1 2 2 {p} 8 3 2 1\n[topology]\nV 0 gnd\nG 0 gnd\n[parameters]\n0 2 V\n1 1 S\n[programs]\n0 2 3\n[driven]\n0 1\n[knots]\n0 s 2 s 4 s\n[amplitudes]\n2 V 2 S 2 V 2 S 2 V 2 S\n1 1 2\n[driven]\n1\n[knots]\n0 s 4 s\n[amplitudes]\n1 S 1 S\n2 1 1\n[driven]\n0\n[knots]\n0 s\n[amplitudes]\n2 V\n3 1 4\n[driven]\n1\n[knots]\n0 s 1 s 2 s 4 s\n[amplitudes]\n1 S 1 S 1 S 1 S\n{}[targets]\n0 s 1 s 1 s 2 s 2 s 3 s 4 s 4 s\n[methods]\nInitial BE Event BE Event BE BDF2 Event\n[transitions]\n2 0\n4 1\n7 3\n[guess]\n2 V -2 A\n[end]\n",
        if extra {
            "4 1 1\n[driven]\n0\n[knots]\n0 s\n[amplitudes]\n2 V\n"
        } else {
            ""
        }
    )
}
struct Temp(PathBuf);
impl Temp {
    fn new(s: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n6a7a-r-{}-{}",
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
fn opt() -> Opt {
    Opt {
        file: NativePhysicsTextTimedPlanOptionsV1 {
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
                metadata_bytes: 4_000_000,
            },
            input_bytes: 65536,
        },
        linear: linear(4),
    }
}

fn linear(cap: u64) -> NativeMnaGeneralLinearPolicyV1 {
    let terminal = NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile: NativeCscLuProfileV1::CertifiedPivots,
        scaling: NativeCscLuScalingV1::None,
        fill_slots: cap,
    };
    NativeMnaGeneralLinearPolicyV1 {
        correction: NativeCscLuPolicyV1 {
            profile: NativeCscLuProfileV1::OrdinaryF64,
            ..terminal
        },
        terminal,
        solve: NativeCscLuSolvePolicyV1 {
            audit: NativeCscLuAuditV1::ExactComponentwise,
            relative_tolerance_bits: 0,
        },
    }
}

#[derive(Default)]
struct Counter {
    calls: u64,
}
impl NativePhysicsTextGeneralTimedPlanConsumerV1 for Counter {
    fn consume(&mut self, s: &mut Session<'_, '_, '_, '_, '_>) -> Result<(), Stop> {
        self.calls += 1;
        let e = s.evidence();
        let b = s.job_snapshot().unwrap();
        assert_eq!(
            b.pending_bytes,
            e.program_pins_actual_capacity_bytes
                + e.bound_programs_actual_capacity_bytes
                + e.rows_actual_capacity_bytes
        );
        assert_eq!(b.live_reservations, 3);
        Ok(())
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
    CAPTURE.with(|p| {
        p.borrow()
            .as_ref()
            .expect("actual context probe")
            .snapshot()
            .unwrap()
    })
}
fn begin() {
    native_physics::TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        *p.borrow_mut() = Some(capture);
    });
}
fn end() -> ResourceContextSnapshotV1 {
    TEST_PROBE.with(|p| *p.borrow_mut() = None);
    group_native::TEST_EVENT_PLAN_ROWS_RESERVE_EXTRA.with(|x| x.set(0));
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
#[test]
fn n6a7a_r_actual_three_collectors_excess_one_short_and_drop_order() {
    let t = Temp::new(&deck(false));
    for target in 0..3 {
        let mut need = 0;
        for reject in [false, true] {
            begin();
            let attempts = Rc::new(Cell::new(0usize));
            let count = attempts.clone();
            let native = Rc::new(RefCell::new(Vec::<(
                usize,
                u64,
                u64,
                ResourceContextSnapshotV1,
            )>::new()));
            let n = native.clone();
            let drops = Rc::new(RefCell::new(
                Vec::<(bool, u64, ResourceContextSnapshotV1)>::new(),
            ));
            let d = drops.clone();
            TEST_PROBE.with(|p| {
                assert!(p.borrow().is_none());
                *p.borrow_mut() = Some(Box::new(move |point| match point {
                    TestPoint::NativePhysicsEventPlanRowsBeforeNative { .. } => {
                        let i = count.get();
                        count.set(i + 1);
                        group_native::TEST_EVENT_PLAN_ROWS_RESERVE_EXTRA
                            .with(|x| x.set(if i == target { 4096 } else { 0 }));
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterNative {
                        requested_bytes,
                        actual_capacity_bytes,
                    } => {
                        n.borrow_mut().push((
                            count.get() - 1,
                            requested_bytes,
                            actual_capacity_bytes,
                            snap(),
                        ));
                    }
                    TestPoint::NativePhysicsEventPlanRowsAfterVecDrop {
                        actual_capacity_bytes,
                    } => d.borrow_mut().push((false, actual_capacity_bytes, snap())),
                    TestPoint::NativePhysicsEventPlanRowsAfterRelease {
                        actual_capacity_bytes,
                    } => d.borrow_mut().push((true, actual_capacity_bytes, snap())),
                    _ => {}
                }));
            });
            let mut o = opt();
            if reject {
                o.file.limits.resident_bytes = need - 1;
            }
            let mut consumer = Counter::default();
            let r = run_native_physics_text_general_timed_plan_v1(t.path(), o, &mut consumer, &NO);
            let final_state = end();
            let obs = native.borrow();
            let (_, req, actual, b) = obs[target];
            let element = if target == 2 { req / 3 } else { req / 4 };
            assert!(actual >= req + 4096 * element);
            assert!(b.pending_bytes >= req);
            let computed = b.committed_bytes + b.pending_bytes - req + actual;
            if reject {
                assert_eq!(computed, need);
                let e = match r {
                    Ok(_) => panic!("actual refusal"),
                    Err(e) => e,
                };
                assert_eq!(consumer.calls, 0);
                assert_eq!(
                    e.stage,
                    [
                        Stage::ProgramPinsScratch,
                        Stage::BoundProgramsScratch,
                        Stage::RowsScratch
                    ][target]
                );
                assert!(
                    matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::ResidentLimit&&error.need==Some(need as u128)&&error.cap==Some((need-1) as u128))
                );
                assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
                assert_eq!(attempts.get(), target + 1);
            } else {
                need = computed;
                assert_eq!(consumer.calls, 1);
                let r = r.unwrap();
                assert_eq!(attempts.get(), 3);
                assert_eq!(
                    r.job.pending_bytes,
                    r.evidence.program_pins_actual_capacity_bytes
                        + r.evidence.bound_programs_actual_capacity_bytes
                        + r.evidence.rows_actual_capacity_bytes
                );
                assert!(computed > b.peak_resident_bytes);
            }
            if !reject {
                assert_eq!(final_state.payload_spent, deck(false).len() as u64);
            }
            let d = drops.borrow();
            assert_eq!(d.len(), 2 * attempts.get());
            for (pair, i) in d.as_chunks::<2>().0.iter().zip((0..attempts.get()).rev()) {
                assert!(!pair[0].0 && pair[1].0);
                assert_eq!(pair[0].1, pair[1].1);
                assert_eq!(pair[0].1, obs[i].2);
                assert_eq!(pair[0].2.live_reservations, pair[1].2.live_reservations + 1);
                if i != target || !reject {
                    assert_eq!(pair[0].2.pending_bytes - pair[1].2.pending_bytes, pair[0].1);
                }
                assert_eq!(pair[0].2.live_owners, pair[1].2.live_owners);
                assert_eq!(pair[0].2.live_pin_slots, pair[1].2.live_pin_slots);
            }
            if !reject {
                assert!(d[3].2.live_owners >= d[4].2.live_owners + 12);
                assert!(d[3].2.live_pin_slots >= d[4].2.live_pin_slots + 12);
            }
        }
    }
}
#[test]
fn n6a7a_r_true_program_row_eof_consumer_cancel_and_cleanup() {
    let text = deck(false);
    let t = Temp::new(&text);
    for lane in 0..11 {
        let flag = Arc::new(AtomicBool::new(false));
        let sig = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let f = seen.clone();
        let sample = Rc::new(Cell::new(None::<ResourceContextSnapshotV1>));
        let ss = sample.clone();
        let eof = Rc::new(Cell::new(0u32));
        let ef = eof.clone();
        begin();
        TEST_PROBE.with(|p| {
            assert!(p.borrow().is_none());
            *p.borrow_mut() = Some(Box::new(move |point| {
                let hit = match point {
                    TestPoint::NativePhysicsTimedPlanBeforeProgramPinsPush { program_index: 1 } => {
                        lane == 0
                    }
                    TestPoint::NativePhysicsTimedPlanAfterProgramPinsPush { program_index: 1 } => {
                        lane == 1
                    }
                    TestPoint::NativePhysicsTimedPlanBeforeProgramBind { program_index: 1 } => {
                        lane == 2
                    }
                    TestPoint::NativePhysicsTimedPlanAfterProgramBind { program_index: 1 } => {
                        lane == 3
                    }
                    TestPoint::NativePhysicsTimedPlanBeforeBoundProgramPush {
                        program_index: 1,
                    } => lane == 4,
                    TestPoint::NativePhysicsTimedPlanAfterBoundProgramPush { program_index: 1 } => {
                        lane == 5
                    }
                    TestPoint::NativePhysicsTimedPlanBeforeRowPush {
                        transition_index: 1,
                    } => lane == 6,
                    TestPoint::NativePhysicsTimedPlanAfterRowPush {
                        transition_index: 1,
                    } => lane == 7,
                    TestPoint::NativePhysicsTextBeforeEof { .. } => {
                        ef.set(ef.get() + 1);
                        lane == 8
                    }
                    TestPoint::NativePhysicsTextAfterEofAuthorization { .. } => lane == 9,
                    TestPoint::NativePhysicsTimedPlanBeforeConsumer => {
                        assert_eq!(ef.get(), 1);
                        lane == 10
                    }
                    _ => false,
                };
                if hit {
                    assert!(!f.get());
                    f.set(true);
                    ss.set(Some(snap()));
                    sig.store(true, Ordering::SeqCst);
                }
            }));
        });
        let mut c = Counter::default();
        let r = run_native_physics_text_general_timed_plan_v1(t.path(), opt(), &mut c, &flag);
        let final_state = end();
        assert!(seen.get());
        assert_eq!(c.calls, 0);
        let e = match r {
            Ok(_) => panic!("actual refusal"),
            Err(e) => e,
        };
        let stage = match lane {
            0 | 1 => Stage::ProgramPinsPush,
            2 | 3 => Stage::ProgramBind,
            4 | 5 => Stage::BoundProgramsPush,
            6 | 7 => Stage::Rows,
            8 | 9 => Stage::End,
            _ => Stage::Consumer,
        };
        assert_eq!(e.stage, stage);
        assert_eq!(e.program_index, if lane < 6 { Some(1) } else { None });
        assert_eq!(
            e.transition_index,
            if lane == 6 || lane == 7 {
                Some(1)
            } else {
                None
            }
        );
        assert_eq!(final_state.work_spent, sample.get().unwrap().work_spent);
        assert_eq!(
            final_state.payload_spent,
            sample.get().unwrap().payload_spent
        );
        if lane < 10 {
            assert!(e.evidence.is_none() && e.initial.is_none() && e.summary.is_none());
            assert!(
                matches!(e.cause,Cause::Ingress{cause:NativePhysicsCauseV1::Ledger{error}}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
        } else {
            assert!(e.evidence.is_some() && e.initial.is_some() && e.summary.is_some());
            assert_eq!(e.summary.unwrap().last_step_index, 0);
            assert_eq!(final_state.payload_spent, text.len() as u64);
        }
    }
}

#[derive(Default)]
struct OldCounter {
    calls: u64,
}
impl NativePhysicsTextOpenTimedPlanConsumerV1 for OldCounter {
    fn consume(
        &mut self,
        _: &mut NativePhysicsTextOpenTimedPlanSessionV1<'_, '_, '_, '_, '_>,
    ) -> Result<(), Stop> {
        self.calls += 1;
        Ok(())
    }
}
#[test]
fn n6a7a_r_actual_shared_ingress_old_marker_meter() {
    let text = deck(false);
    let mut observed = Vec::new();
    for general in [false, true] {
        let t = Temp::new(&if general {
            text.clone()
        } else {
            text.replace("NVMNATEXT6", "NVMNATEXT5")
        });
        let flag = Arc::new(AtomicBool::new(false));
        let sig = flag.clone();
        begin();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |point| {
                if matches!(
                    point,
                    TestPoint::NativePhysicsTextAfterEofAuthorization { .. }
                ) {
                    sig.store(true, Ordering::SeqCst);
                }
            }))
        });
        let o = opt();
        if general {
            let mut c = Counter::default();
            let e = match run_native_physics_text_general_timed_plan_v1(t.path(), o, &mut c, &flag)
            {
                Ok(_) => panic!("cancel after EOF"),
                Err(e) => e,
            };
            assert_eq!(c.calls, 0);
            assert_eq!(e.stage, Stage::End);
        } else {
            let mut c = OldCounter::default();
            let e =
                match run_native_physics_text_open_timed_plan_v1(t.path(), o.file, &mut c, &flag) {
                    Ok(_) => panic!("cancel after EOF"),
                    Err(e) => e,
                };
            assert_eq!(c.calls, 0);
            assert_eq!(e.stage, Stage::End);
        }
        let q = end();
        observed.push((q.work_spent, q.payload_spent, q.peak_resident_bytes));
    }
    assert_eq!(observed[0], observed[1]);
}
