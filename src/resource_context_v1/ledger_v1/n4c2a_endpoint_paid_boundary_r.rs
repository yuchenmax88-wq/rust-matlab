//! N4c2a independent actual private endpoint retention cancellation probes.
use super::*;
use std::sync::atomic::AtomicBool;
use std::{cell::Cell, rc::Rc, sync::atomic::Ordering};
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
use NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1 as LS;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
fn loc(tol: f64, attempts: u64) -> LP {
    LP {
        time_tolerance: tol,
        max_localization_attempts: attempts,
    }
}
#[test]
fn n4c2a_r_actual_fine_retention_paid_commit_cancellation() {
    for lane in 0..7 {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let mut p = policy(false);
            p.initial_h = 0.125;
            p.maximum_h = 0.125;
            p.max_total_attempts = 1;
            let (initial, _) = j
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
            let prior = initial.descriptor();
            let (mut cursor, _) = j
                .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    initial,
                    p,
                    guard(0, D::Rising, 2.),
                    loc(0.0625, 0),
                    &NO,
                )
                .unwrap();
            let live0 = live(&ctx);
            let before = ctx.snapshot().unwrap();
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let seen = Rc::new(Cell::new(false));
            let sh = seen.clone();
            let later = Rc::new(Cell::new(0usize));
            let lh = later.clone();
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
                            cost: 64,
                            ..
                        } if lane == 0 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeData {
                            stage: S::GuardRead,
                            cost: 32,
                            ..
                        } if lane == 1 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeData {
                            stage: S::LocalizationDecision,
                            cost: 64,
                            ..
                        } if lane == 2 => true,
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::LocalizationDecision,
                            work,
                        } if lane == 3 => {
                            assert_eq!(work.authorized, 64);
                            true
                        }
                        TestPoint::MnaAdaptiveBeControllerBeforeAction {
                            stage: S::Decision,
                            cost: 64,
                            ..
                        } if lane == 4 => true,
                        TestPoint::MnaAdaptiveBeControllerBeforeSeal { stage: S::Decision }
                            if lane == 5 =>
                        {
                            true
                        }
                        TestPoint::MnaAdaptiveBeControllerAfterSeal {
                            stage: S::Decision,
                            work,
                        } if lane == 6 => {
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
                .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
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
            assert!(cursor.pending_endpoint().is_none());
            assert_eq!(cursor.current().descriptor(), prior);
            assert!(cursor.older().is_none());
            assert_eq!(cursor.current().as_slice(), &[1., -2., 1.]);
            assert_eq!(live(&ctx), live0);
            let c = e.localizer.guarded.controller;
            let stage = match lane {
                0 => S::LocalizationPlan,
                1 => S::GuardRead,
                2 | 3 => S::LocalizationDecision,
                _ => S::Decision,
            };
            assert_eq!(c.stage, stage);
            assert!(
                matches!(c.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            assert_eq!(
                c.active_work.unwrap().authorized,
                match lane {
                    1 => 32,
                    4 => 0,
                    _ => 64,
                }
            );
            assert!(cursor.last_bracket().is_none());
            assert!(cursor.pending_mid_cap_bits().is_none());
            assert!(cursor.ceiling_time_bits().is_none());
            let status = match lane {
                0 => LS::Stopped(C::LocalizationPlanFailure),
                1 => LS::Stopped(C::GuardFailure),
                2 | 3 => LS::Stopped(C::LocalizationDecisionFailure),
                _ => LS::Stopped(C::DecisionFailure),
            };
            assert_eq!(cursor.status(), status);
            assert_eq!(e.status, status);
            if lane == 0 {
                assert_eq!(ctx.snapshot().unwrap().work_spent - before.work_spent, 64);
                assert_eq!(cursor.counters().issued, 0);
            } else {
                assert_eq!(cursor.counters().issued, 1);
                assert_eq!(cursor.counters().completed, 1);
            }
            assert_eq!(cursor.counters().accepted, 0);
            assert_eq!(cursor.counters().rejected, 0);
            if lane >= 4 {
                assert_eq!(
                    e.localizer.localization.decision.unwrap().proposed_status,
                    NativeMnaAdaptiveBeGuardLocalizerStatusV1::Localized
                );
                let samples = e.localizer.guarded.guard.samples;
                assert_eq!(samples[1].unwrap().time_bits, 0.0625f64.to_bits());
                assert_eq!(samples[2].unwrap().time_bits, 0.125f64.to_bits());
                assert!(c.completed.decision.is_none());
                assert!(c.completed.trial.is_some());
            }
            drop(cursor);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
