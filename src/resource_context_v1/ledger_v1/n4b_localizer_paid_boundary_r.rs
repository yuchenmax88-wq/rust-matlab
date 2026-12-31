//! Independent actual localizer cancellation at validate/plan/precommit with genuine prior pair.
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
        minimum_h: 0.015625,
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
use NativeMnaAdaptiveBeGuardLocalizerStatusV1 as LS;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
fn loc(tol: f64, attempts: u64) -> LP {
    LP {
        time_tolerance: tol,
        max_localization_attempts: attempts,
    }
}
#[test]
fn n4b_r_actual_localizer_validate_cancel_returns_original() {
    for lane in 0..4 {
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let sh = seen.clone();
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let p = policy(false);
            let g = guard(0, D::Rising, 2.);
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
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |point| {
                    let hit = match point {
                        TestPoint::MnaAdaptiveBeControllerBeforeAction {
                            stage: S::LocalizerValidate,
                            index: None,
                            cost: 64,
                        } if lane == 0 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeData {
                            stage: S::LocalizerValidate,
                            index: None,
                            cost: 64,
                        } if lane == 1 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeSeal {
                            stage: S::LocalizerValidate,
                        } if lane == 2 => true,
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::LocalizerValidate,
                            work,
                        } if lane == 3 => {
                            assert_eq!(work.authorized, 64);
                            true
                        }
                        TestPoint::MnaAdaptiveBeControllerBeforeAction {
                            stage: S::GuardValidate | S::Start,
                            ..
                        } => panic!("no guarded begin after canceled local validate"),
                        _ => false,
                    };
                    if hit {
                        sh.set(true);
                        f.store(true, Ordering::SeqCst);
                    }
                }))
            });
            let (t, e) = j
                .begin_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    token,
                    p,
                    g,
                    loc(0.03125, 5),
                    &flag,
                )
                .unwrap_err();
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert!(seen.get());
            assert_eq!(t.descriptor(), d);
            assert_eq!(e.guarded.controller.stage, S::LocalizerValidate);
            assert!(
                matches!(e.guarded.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert!(e.localization.validation.is_none());
            assert_eq!(
                e.guarded.guard,
                NativeMnaAdaptiveBeGuardReceiptV1::default()
            );
            let due = if lane == 0 { 0 } else { 64 };
            assert_eq!(e.guarded.controller.active_work.unwrap().authorized, due);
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
fn n4b_r_actual_local_plan_and_precommit_cancel_keep_authentic_pair_and_historical_evidence() {
    for lane in 0..6 {
        let flag = Arc::new(AtomicBool::new(false));
        let f = flag.clone();
        let seen = Rc::new(Cell::new(false));
        let sh = seen.clone();
        let later = Rc::new(Cell::new(0));
        let lh = later.clone();
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let p = policy(false);
            let g = guard(2, D::Rising, 23. / 8.);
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
            let (mut cursor, _) = j
                .begin_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    token,
                    p,
                    g,
                    loc(0.03125, 5),
                    &NO,
                )
                .unwrap();
            let first = j
                .advance_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(
                first.guarded.controller.outcome,
                Some(Outcome::Stopped(C::GuardCrossing))
            );
            if lane >= 2 {
                let second = j
                    .advance_native_mna_adaptive_be_guard_localizer_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(second.guarded.controller.outcome, Some(Outcome::Accepted));
                assert_eq!(
                    cursor.current().descriptor().state.time_bits,
                    0.25f64.to_bits()
                );
            }
            let old_desc = cursor.current().descriptor();
            let old_values = cursor.current().as_slice().to_vec();
            let old_older = cursor
                .older()
                .map(NativeMnaDrivenAcceptedStateV1::descriptor);
            let older_values = cursor.older().map(|t| t.as_slice().to_vec());
            let base = live(&ctx);
            let old_bracket = cursor.last_bracket();
            let old_ceiling = cursor.ceiling_time_bits();
            let old_cap = cursor.pending_mid_cap_bits();
            let old = ctx.snapshot().unwrap();
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |point| {
                    if f.load(Ordering::SeqCst)
                        && matches!(point, TestPoint::MnaAdaptiveBeControllerBeforeAction { .. })
                    {
                        lh.set(lh.get() + 1);
                    }
                    let hit = match point {
                        TestPoint::MnaAdaptiveBeControllerBeforeData {
                            stage: S::LocalizationPlan,
                            index: None,
                            cost: 64,
                        } if lane == 0 => true,
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::LocalizationPlan,
                            work,
                        } if lane == 1 => {
                            assert_eq!(work.authorized, 64);
                            true
                        }
                        TestPoint::MnaAdaptiveBeControllerBeforeData {
                            stage: S::LocalizationDecision,
                            index: None,
                            cost: 64,
                        } if lane == 2 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeSeal {
                            stage: S::LocalizationDecision,
                        } if lane == 3 => true,
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::LocalizationDecision,
                            work,
                        } if lane == 4 => {
                            assert_eq!(work.authorized, 64);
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
                .advance_native_mna_adaptive_be_guard_localizer_v1(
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
                e.guarded.controller.stage,
                if lane < 2 {
                    S::LocalizationPlan
                } else if lane < 5 {
                    S::LocalizationDecision
                } else {
                    S::Decision
                }
            );
            assert_eq!(e.guarded.controller.active_work.unwrap().authorized, 64);
            assert!(
                matches!(e.guarded.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(cursor.last_bracket(), old_bracket);
            assert_eq!(cursor.pending_mid_cap_bits(), old_cap);
            assert_eq!(cursor.ceiling_time_bits(), old_ceiling);
            assert_eq!(e.localization.pending_mid_cap_bits, old_cap);
            assert_eq!(e.localization.ceiling_time_bits, old_ceiling);
            assert_eq!(cursor.current().descriptor(), old_desc);
            assert_eq!(cursor.current().as_slice(), old_values);
            assert_eq!(
                cursor
                    .older()
                    .map(NativeMnaDrivenAcceptedStateV1::descriptor),
                old_older
            );
            assert_eq!(cursor.older().map(|t| t.as_slice().to_vec()), older_values);
            assert_eq!(live(&ctx), base);
            if lane < 2 {
                assert_eq!(cursor.status(), LS::Stopped(C::LocalizationPlanFailure));
                assert!(e.localization.plan.is_none() && e.localization.decision.is_none());
                assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, 64);
                assert_eq!(
                    ctx.snapshot().unwrap().allocator_attempts,
                    old.allocator_attempts
                );
                assert_eq!(cursor.localization_attempts(), 0);
            } else {
                assert_eq!(cursor.counters().accepted, 1);
                assert_eq!(cursor.counters().issued, 3);
                assert_eq!(cursor.counters().completed, 3);
                assert_eq!(cursor.localization_attempts(), 2);
                assert!(
                    e.guarded
                        .controller
                        .completed
                        .trial
                        .unwrap()
                        .publication
                        .is_some()
                );
                assert!(e.guarded.controller.completed.decision.is_none());
                assert_eq!(e.guarded.guard.samples.iter().flatten().count(), 3);
                assert!(e.guarded.guard.crossing.is_none());
                assert!(e.localization.plan.is_some());
                if lane == 5 {
                    let decision = e.localization.decision.unwrap();
                    assert_eq!(decision.proposed_status, LS::RefinedIntervalClear);
                    assert_eq!(cursor.status(), LS::Stopped(C::DecisionFailure));
                } else {
                    assert!(e.localization.decision.is_none());
                    assert_eq!(cursor.status(), LS::Stopped(C::LocalizationDecisionFailure));
                }
                let (current, older) = cursor.into_states();
                assert!(older.is_some());
                let (_, retry) = j
                    .trial_native_mna_adaptive_be_v1(
                        permit.adaptive_mut(),
                        &shape,
                        &program,
                        &current,
                        0.375,
                        p.gmres,
                        p.nonlinear,
                        p.tolerance,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(retry.steps[0].unwrap().lineage_id, 11);
                drop(current);
                drop(older);
            }
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
