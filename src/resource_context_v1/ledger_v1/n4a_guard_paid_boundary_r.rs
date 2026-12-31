//! Independent actual guard read/cancel/after-seal prefix with real retained pair.
use super::*;
use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const LIMIT: u128 = 1_000_000_000;
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: LIMIT,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 128,
        reservations: 64,
        pins: 256,
        metadata_bytes: 2_000_000,
    }
}
fn policy(reject: bool) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: 0.125,
        initial_h: if reject { 1. } else { 0.5 },
        maximum_h: if reject { 1. } else { 0.5 },
        end_time: 1.,
        max_total_attempts: 8,
        max_consecutive_rejections: 4,
        gmres: GmresPolicyV1 {
            restart: 3,
            max_iterations: 128,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        nonlinear: NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 1e-14,
                absolute_v: 1e-14,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 8,
            max_backtracks_per_direction: 4,
        },
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 0.125,
            absolute_a: if reject { 0.5 } else { 0.75 },
            relative: 0.,
        },
    }
}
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
macro_rules! fixture {
    ($j:ident,$shape:ident,$program:ident,$guess:ident,$reject:expr) => {
        let na = u64::MAX;
        let records = $j
            .import_u64(&[1, 0, 1, na, na, 0, 0, 1, na, na, 5, 0, 1, na, na], &NO)
            .unwrap()
            .0;
        let params = $j.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
        let src = $j
            .bind_native_mna_source_v1(1, &records, &params, &NO)
            .unwrap();
        let $shape = $j.compile_native_mna_structure_v1(&src, &NO).unwrap();
        let ord = $j.import_u64(&[0], &NO).unwrap().0;
        let times = if $reject {
            &[0., 1., 2.][..]
        } else {
            &[0., 0.5, 1., 2.][..]
        };
        let table = if $reject {
            &[1., 5., 9.][..]
        } else {
            &[1., 5., 1., 1.][..]
        };
        let time = $j.import_f64(times, &NO).unwrap().0;
        let table = $j.import_f64(table, &NO).unwrap().0;
        let ($program, _) = $j
            .bind_native_mna_drive_program_v1(&$shape, &ord, &time, &table, &NO)
            .unwrap();
        let $guess = $j.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    };
}
use NativeMnaAdaptiveBeControllerCodeV1 as C;
use NativeMnaAdaptiveBeControllerOutcomeV1 as Outcome;
use NativeMnaAdaptiveBeControllerStageV1 as S;
use NativeMnaAdaptiveBeControllerStatusV1 as Status;
use NativeMnaAdaptiveBeGuardDirectionV1 as D;
use NativeMnaAdaptiveBeUnitV1 as U;
fn guard(index: u64, direction: D, threshold: f64) -> NativeMnaAdaptiveBeGuardV1 {
    NativeMnaAdaptiveBeGuardV1 {
        index,
        direction,
        threshold,
        unit: if index == 0 { U::Voltage } else { U::Ampere },
    }
}
#[test]
fn n4a_r_actual_cancel_guard_validate_preserves_original_token() {
    for lane in 0..4 {
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let p = policy(false);
            let (token, _) = j
                .accept_native_mna_driven_initial_v1(
                    permit.adaptive_mut().driven_mut(),
                    &shape,
                    &guess,
                    &program,
                    0.,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap();
            let d = token.descriptor();
            let base = live(&ctx);
            let old = ctx.snapshot().unwrap();
            let seen = Rc::new(Cell::new(false));
            let sh = seen.clone();
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |point| {
                    let hit = match point {
                        TestPoint::MnaAdaptiveBeControllerBeforeAction {
                            stage: S::GuardValidate,
                            index: None,
                            cost: 64,
                        } if lane == 0 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeData {
                            stage: S::GuardValidate,
                            index: None,
                            cost: 64,
                        } if lane == 1 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeSeal {
                            stage: S::GuardValidate,
                        } if lane == 2 => true,
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::GuardValidate,
                            work,
                        } if lane == 3 => {
                            assert_eq!(work.authorized, 64);
                            true
                        }
                        TestPoint::MnaAdaptiveBeControllerBeforeAction {
                            stage: S::Start, ..
                        } => panic!("start after cancelled guard validation"),
                        _ => false,
                    };
                    if hit {
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                }))
            });
            let (t, e) = j
                .begin_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    token,
                    p,
                    guard(0, D::Rising, 2.),
                    &flag,
                )
                .unwrap_err();
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert!(seen.get());
            assert_eq!(t.descriptor(), d);
            assert_eq!(e.controller.stage, S::GuardValidate);
            assert_eq!(e.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
            assert!(
                matches!(e.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            let due = if lane == 0 { 0 } else { 64 };
            assert_eq!(e.controller.active_work.unwrap().authorized, due);
            assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, due);
            assert_eq!(
                ctx.snapshot().unwrap().allocator_attempts,
                old.allocator_attempts
            );
            assert_eq!(live(&ctx), base);
            drop(t);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4a_r_actual_prior_committed_pair_guard_cancel_at_read_and_decision_seal() {
    for lane in 0..6 {
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let p = policy(false);
            let (token, _) = j
                .accept_native_mna_driven_initial_v1(
                    permit.adaptive_mut().driven_mut(),
                    &shape,
                    &guess,
                    &program,
                    0.,
                    p.gmres,
                    p.nonlinear,
                    &NO,
                )
                .unwrap();
            let g = guard(0, D::Falling, 4.);
            let (mut cursor, _) = j
                .begin_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    token,
                    p,
                    g,
                    &NO,
                )
                .unwrap();
            let first = j
                .advance_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(first.controller.outcome, Some(Outcome::Accepted));
            assert_eq!(first.guard.samples.iter().flatten().count(), 3);
            let d = cursor.current().descriptor();
            let older = cursor.older().unwrap().descriptor();
            let prior_values = cursor.current().as_slice().to_vec();
            let old_values = cursor.older().unwrap().as_slice().to_vec();
            let base = live(&ctx);
            let h = cursor.next_h();
            let seen = Rc::new(Cell::new(false));
            let sh = seen.clone();
            let index = Rc::new(Cell::new(99));
            let ix = index.clone();
            let later = Rc::new(Cell::new(0));
            let lh = later.clone();
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |point| {
                    if let TestPoint::MnaAdaptiveBeControllerBeforeAction {
                        stage: S::GuardRead,
                        index: Some(i),
                        cost: 32,
                    } = point
                    {
                        assert!(i < 2, "first actual crossing must skip fine endpoint");
                        ix.set(i);
                    }
                    if f.load(Ordering::SeqCst)
                        && matches!(point, TestPoint::MnaAdaptiveBeControllerBeforeAction { .. })
                    {
                        lh.set(lh.get() + 1);
                    }
                    let hit = match point {
                        TestPoint::MnaAdaptiveBeControllerBeforeAction {
                            stage: S::GuardRead,
                            index: Some(0),
                            cost: 32,
                        } if lane == 0 => true,
                        TestPoint::MnaAdaptiveBeControllerAfterAction {
                            stage: S::GuardRead,
                            index: Some(0),
                            cost: 32,
                            work,
                        } if lane == 1 => {
                            assert_eq!(work.authorized, 32);
                            true
                        }
                        TestPoint::MnaAdaptiveBeControllerBeforeData {
                            stage: S::GuardRead,
                            index: Some(1),
                            cost: 32,
                        } if lane == 2 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeSeal {
                            stage: S::GuardRead,
                        } if lane == 3 && ix.get() == 1 => true,
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::GuardRead,
                            work,
                        } if lane == 4 && ix.get() == 1 => {
                            assert_eq!(work.authorized, 32);
                            true
                        }
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::Decision,
                            work,
                        } if lane == 5 => {
                            assert_eq!(work.authorized, 64);
                            true
                        }
                        _ => false,
                    };
                    if hit {
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                }))
            });
            let e = j
                .advance_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &flag,
                )
                .unwrap_err();
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert!(seen.get());
            assert_eq!(later.get(), 0);
            assert_eq!(
                e.controller.stage,
                if lane == 5 { S::Decision } else { S::GuardRead }
            );
            assert!(
                matches!(e.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(
                e.controller.active_work.unwrap().authorized,
                match lane {
                    0 => 0,
                    5 => 64,
                    _ => 32,
                }
            );
            assert_eq!(
                e.guard.samples.iter().flatten().count(),
                match lane {
                    0 | 1 => 0,
                    5 => 2,
                    _ => 1,
                }
            );
            assert!(e.guard.samples[2].is_none());
            if lane == 5 {
                assert_eq!(
                    e.guard.crossing.map(|c| (c.left_sample, c.right_sample)),
                    Some((0, 1))
                );
            } else {
                assert!(e.guard.crossing.is_none());
            }
            assert!(e.controller.completed.trial.unwrap().publication.is_some());
            assert!(
                e.controller.completed.decision.is_none()
                    && e.controller.completed.outcome.is_none()
            );
            let c = cursor.counters();
            assert_eq!(
                (c.issued, c.completed, c.accepted, c.rejected),
                (2, 2, 1, 0)
            );
            assert_eq!(e.controller.completed.counters, c);
            assert_eq!(
                cursor.status(),
                Status::Stopped(if lane == 5 {
                    C::DecisionFailure
                } else {
                    C::GuardFailure
                })
            );
            assert_eq!(cursor.next_h(), h);
            assert_eq!(cursor.current().descriptor(), d);
            assert_eq!(cursor.older().unwrap().descriptor(), older);
            assert_eq!(cursor.current().as_slice(), prior_values);
            assert_eq!(cursor.older().unwrap().as_slice(), old_values);
            assert_eq!(live(&ctx), base);
            // Exact old pair remains authentic; no rollback of genuine consumed
            // candidate lineages. Explicit new direct lower from prior current.
            let (current, older) = cursor.into_states();
            let (_, retry) = j
                .trial_native_mna_adaptive_be_v1(
                    permit.adaptive_mut(),
                    &shape,
                    &program,
                    &current,
                    0.75,
                    p.gmres,
                    p.nonlinear,
                    p.tolerance,
                    &NO,
                )
                .unwrap();
            assert_eq!(retry.steps[0].unwrap().lineage_id, 8);
            drop(current);
            drop(older);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
