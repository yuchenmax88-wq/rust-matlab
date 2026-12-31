//! N4d2 independent exact borrowed roster resource prereg.
use super::*;
use std::sync::atomic::AtomicBool;
use std::{cell::Cell, rc::Rc, sync::Arc, sync::atomic::Ordering};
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

type Cursor<'j> = NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>;
type Permit = NativeMnaAdaptiveBeGuardEndpointEventPermitV1;
fn epolicy() -> NativeMnaAdaptiveBeControllerPolicyV1 {
    let mut p = policy(false);
    p.initial_h = 0.125;
    p.maximum_h = 0.125;
    p.max_total_attempts = 1;
    p
}
macro_rules! right_fixture {
    ($j:ident,$shape:ident,$right:ident,$event_guess:ident,$interp:expr) => {
        let ro = $j.import_u64(&[0], &NO).unwrap().0;
        let rt = $j
            .import_f64(
                if $interp {
                    &[0., 2.][..]
                } else {
                    &[0., 0.125, 2.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let rv = $j
            .import_f64(
                if $interp {
                    &[3., 3.][..]
                } else {
                    &[3., 3., 3.][..]
                },
                &NO,
            )
            .unwrap()
            .0;
        let ($right, _) = $j
            .bind_native_mna_drive_program_v1(&$shape, &ro, &rt, &rv, &NO)
            .unwrap();
        let $event_guess = $j.import_f64(&[3., -135. / 32., 39. / 32.], &NO).unwrap().0;
    };
}
fn begin<'j>(
    j: &'j JobBudgetV1,
    permit: &mut Permit,
    shape: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    advance: bool,
) -> Cursor<'j> {
    let p = epolicy();
    let (initial, _) = j
        .accept_native_mna_driven_initial_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            shape,
            guess,
            program,
            0.,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let (mut c, _) = j
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_mut(),
            shape,
            program,
            initial,
            p,
            guard(0, D::Rising, 2.),
            loc(0.0625, 0),
            &NO,
        )
        .unwrap();
    if advance {
        let r = j
            .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                permit.endpoint_mut(),
                shape,
                program,
                &mut c,
                &NO,
            )
            .unwrap();
        assert_eq!(r.status, LS::EndpointReady);
        assert!(r.retained.is_some());
        assert_eq!(
            c.pending_endpoint().unwrap().endpoint_as_slice(),
            &[2., -103. / 32., 39. / 32.]
        );
    }
    c
}

fn fresh_policy() -> NativeMnaAdaptiveBeControllerPolicyV1 {
    let mut p = epolicy();
    p.end_time = 0.375;
    p.max_total_attempts = 2;
    p
}
fn check_no_new(c: &ResourceContextV1, b: ResourceContextSnapshotV1, paid: u128) {
    let a = c.snapshot().unwrap();
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent,
            a.allocator_attempts,
            a.allocator_returns,
            a.health
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
            b.allocator_attempts,
            b.allocator_returns,
            b.health
        )
    );
    assert_eq!(a.work_spent - b.work_spent, paid);
}

type Plan = NativeMnaAdaptiveBeGuardTransitionPlanV1;
type Pending<'j> = NativeMnaAdaptiveBeGuardTransitionPendingRestartV1<'j>;
fn plan() -> Plan {
    let p = fresh_policy();
    Plan {
        event_gmres: p.gmres,
        event_nonlinear: p.nonlinear,
        restart_policy: p,
        restart_guard: guard(2, D::Rising, 3.),
        restart_localization_policy: loc(0.0625, 0),
    }
}
fn event_fee(r: &NativeMnaAdaptiveBeGuardEndpointEventReceiptV1) -> u128 {
    let a = r.event.acceptance.acceptance;
    let sample = match r.event.acceptance.sample {
        NativeMnaDrivePwlReceiptV1::Exact(s) => s.time_validation.prepaid + s.lookup_work.prepaid,
        NativeMnaDrivePwlReceiptV1::Interpolated(s) => {
            s.time_validation.prepaid + s.lookup_work.prepaid + s.interpolation_work.prepaid
        }
    };
    let n = a.nonlinear.work;
    assert_eq!(
        n,
        NativeMnaNonlinearWorkV1 {
            validate: n.validate,
            initial_check: n.initial_check,
            ..Default::default()
        }
    );
    assert_eq!(a.physical.work.authorized, 1036);
    a.time_validation.prepaid
        + sample
        + a.initial_evaluation.work.prepaid
        + n.validate
        + n.initial_check
        + a.physical.work.prepaid
        + a.publication.prepaid
}
fn assert_restart(r: &NativeMnaAdaptiveBeGuardTransitionReceiptV1, p: Plan, c: &Cursor<'_>) {
    assert_eq!(r.plan, p);
    for (w, n) in [
        (r.restart.validation, 64),
        (r.restart.guarded.guard_validation, 64),
        (r.restart.guarded.start, 128),
    ] {
        assert_eq!(
            (
                w.prepaid,
                w.authorized,
                w.unused,
                w.actions,
                w.refills,
                w.barriers
            ),
            (n, n, 0, 1, 1, 1)
        );
    }
    assert_eq!(c.status(), LS::Ready);
    assert_eq!(
        c.counters(),
        NativeMnaAdaptiveBeControllerCountersV1::default()
    );
    assert_eq!(c.next_h(), p.restart_policy.initial_h);
    assert_eq!(c.localization_attempts(), 0);
    assert!(
        c.older().is_none()
            && c.pending_endpoint().is_none()
            && c.last_bracket().is_none()
            && c.ceiling_time_bits().is_none()
            && c.pending_mid_cap_bits().is_none()
    );
    assert_eq!(
        c.current().descriptor().state,
        r.event.event.acceptance.acceptance.state
    );
    assert_eq!(
        c.current().descriptor().program,
        r.event.event.acceptance.program
    );
    assert_eq!(c.current().as_slice(), &[3., -135. / 32., 39. / 32.]);
}
fn assert_pending(
    pend: &Pending<'_>,
    p: Plan,
    eg: &PinnedF64V1<'_>,
    right: &NativeMnaDriveProgramV1<'_, '_>,
    fine: NativeMnaAcceptedStateDescriptorV1,
) {
    assert_eq!(pend.plan(), p);
    assert_eq!(pend.right_program(), right.descriptor());
    let d = pend.event_descriptor();
    let r = pend.event_receipt();
    assert_eq!(d.state, r.event.acceptance.acceptance.state);
    assert_eq!(d.program, r.event.acceptance.program);
    assert_eq!(d.program, right.descriptor());
    assert_eq!(d.state.predecessor_lineage_id, Some(fine.lineage_id));
    assert_eq!(d.state.lineage_id, fine.lineage_id + 1);
    assert_eq!(d.state.time_bits, fine.time_bits);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(pend.event_values().owner_id(), eg.owner_id());
    assert!(std::ptr::eq(pend.event_as_slice(), eg.as_slice()));
    assert_eq!(
        r.event
            .acceptance
            .acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [Some(fine.x_owner_id), None]
    );
    assert_eq!(r.event.acceptance.acceptance.physical.physical.energy, None);
    assert_eq!(r.event.acceptance.acceptance.publication.authorized, 64);
}
#[derive(Debug, PartialEq)]
struct Prior {
    current: NativeMnaDrivenAcceptedStateDescriptorV1,
    middle: NativeMnaDrivenAcceptedStateDescriptorV1,
    fine: NativeMnaDrivenAcceptedStateDescriptorV1,
    bracket: NativeMnaAdaptiveBeGuardLocalizerBracketV1,
    counters: NativeMnaAdaptiveBeControllerCountersV1,
    h: u64,
    status: LS,
    attempts: u64,
    cap: Option<u64>,
    ceiling: Option<u64>,
}
fn saved(c: &Cursor<'_>) -> Prior {
    let p = c.pending_endpoint().unwrap();
    assert_eq!(c.current().as_slice(), &[1., -2., 1.]);
    assert!(c.older().is_none());
    assert_eq!(p.midpoint_as_slice(), &[1.5, -83. / 32., 35. / 32.]);
    assert_eq!(p.endpoint_as_slice(), &[2., -103. / 32., 39. / 32.]);
    Prior {
        current: c.current().descriptor(),
        middle: p.midpoint_descriptor(),
        fine: p.endpoint_descriptor(),
        bracket: c.last_bracket().unwrap(),
        counters: c.counters(),
        h: c.next_h().to_bits(),
        status: c.status(),
        attempts: c.localization_attempts(),
        cap: c.pending_mid_cap_bits(),
        ceiling: c.ceiling_time_bits(),
    }
}
type RS = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
type Stage = NativeMnaAdaptiveBeGuardTransitionRosterStageV1;
type Cause = NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1;
type BindCause = NativeMnaAdaptiveBeGuardTransitionRosterBindCauseV1;
type Row<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a, 'j>;
type Outcome = NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1;
fn fee(w: WorkPrepayReceiptV1, n: u128, actions: u128) {
    assert_eq!(
        (
            w.prepaid,
            w.authorized,
            w.unused,
            w.actions,
            w.refills,
            w.barriers
        ),
        (n, n, 0, actions, 1, 1)
    );
}
#[test]
fn n4d2_r_actual_paid_bind_and_selection_cuts() {
    // Metadata and row1: BeforeAction, AfterAction, BeforeData, BeforeSeal, AfterSeal.
    for lane in 0..15 {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, left, ig, false);
            right_fixture!(j, shape, right, eg, false);
            let rows = [
                Row {
                    right_program: &right,
                    plan: plan(),
                },
                Row {
                    right_program: &left,
                    plan: plan(),
                },
            ];
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let stage = if lane < 5 {
                Stage::Metadata
            } else if lane < 10 {
                Stage::Rows
            } else {
                Stage::Select
            };
            let index = match stage {
                Stage::Metadata => None,
                Stage::Rows => Some(1),
                _ => Some(0),
            };
            let pos = lane % 5;
            let seen = Rc::new(Cell::new(false));
            let h = seen.clone();
            let samples = Rc::new(Cell::new(0));
            let ns = samples.clone();
            let probe = move |pt| {
                if matches!(pt, TestPoint::MnaDriveBeforeAction { .. }) {
                    ns.set(ns.get() + 1)
                }
                let cut = match pt {
                    TestPoint::MnaAdaptiveBeGuardRosterBeforeAction {
                        stage: s,
                        index: i,
                        cost,
                    } if pos == 0 && s == stage && i == index => {
                        assert_eq!(cost, 64);
                        true
                    }
                    TestPoint::MnaAdaptiveBeGuardRosterAfterAction {
                        stage: s,
                        index: i,
                        cost,
                        ..
                    } if pos == 1 && s == stage && i == index => {
                        assert_eq!(cost, 64);
                        true
                    }
                    TestPoint::MnaAdaptiveBeGuardRosterBeforeData {
                        stage: s,
                        index: i,
                        cost,
                    } if pos == 2 && s == stage && i == index => {
                        assert_eq!(cost, 64);
                        true
                    }
                    TestPoint::MnaAdaptiveBeGuardRosterBeforeSeal { stage: s } if pos == 3 => {
                        s == stage
                    }
                    TestPoint::MnaAdaptiveBeGuardRosterAfterSeal { stage: s, .. } if pos == 4 => {
                        s == stage
                    }
                    _ => false,
                };
                if cut {
                    h.set(true);
                    f.store(true, Ordering::SeqCst)
                }
            };
            if lane < 10 {
                let b = ctx.snapshot().unwrap();
                TEST_PROBE.with(|q| *q.borrow_mut() = Some(Box::new(probe)));
                let Err(e) = j.bind_native_mna_adaptive_be_guard_transition_roster_v1(
                    &permit, &shape, &left, &rows, &flag,
                ) else {
                    panic!("cut bind")
                };
                TEST_PROBE.with(|q| *q.borrow_mut() = None);
                assert_eq!(e.stage, stage);
                assert!(
                    matches!(e.cause,BindCause::Ledger{error} if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                assert_eq!(
                    e.rows_validated,
                    if lane < 5 {
                        0
                    } else if pos < 3 {
                        1
                    } else {
                        2
                    }
                );
                let paid = if lane < 5 {
                    if pos == 0 { 0 } else { 64 }
                } else {
                    192
                };
                check_no_new(&ctx, b, paid);
                if let Some(w) = e.active_work {
                    assert_eq!(w.barriers, u128::from(pos == 4));
                }
            } else {
                let (roster, _) = j
                    .bind_native_mna_adaptive_be_guard_transition_roster_v1(
                        &permit, &shape, &left, &rows, &NO,
                    )
                    .unwrap();
                let c = begin(
                    &j,
                    permit.transition_mut().endpoint_event_mut(),
                    &shape,
                    &left,
                    &ig,
                    true,
                );
                let prior = saved(&c);
                let run = j
                    .begin_native_mna_adaptive_be_guard_transition_roster_v1(
                        &permit, &roster, c, &NO,
                    )
                    .unwrap_or_else(|_| panic!("begin"));
                let b = ctx.snapshot().unwrap();
                TEST_PROBE.with(|q| *q.borrow_mut() = Some(Box::new(probe)));
                let (run, e) = j
                    .step_native_mna_adaptive_be_guard_transition_roster_v1(
                        &mut permit,
                        run,
                        Some(&eg),
                        &flag,
                    )
                    .err()
                    .unwrap_or_else(|| panic!("selection cut"));
                TEST_PROBE.with(|q| *q.borrow_mut() = None);
                assert!(
                    matches!(e.cause,Cause::Selection{cause:BindCause::Ledger{error}} if error.code==ResourceLedgerCodeV1::Cancelled)
                );
                assert_eq!((run.status(), run.next_ordinal()), (RS::EndpointReady, 0));
                assert_eq!(saved(run.segment_cursor().unwrap()), prior);
                check_no_new(&ctx, b, if pos == 0 { 0 } else { 64 });
            }
            assert!(seen.get());
            assert_eq!(samples.get(), 0);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4d2_r_true_event_precommit_vs_pending_restart_retry() {
    for lane in 0..2 {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, left, ig, false);
            right_fixture!(j, shape, right, eg, false);
            let p = plan();
            let rows = [Row {
                right_program: &right,
                plan: p,
            }];
            let (roster, _) = j
                .bind_native_mna_adaptive_be_guard_transition_roster_v1(
                    &permit, &shape, &left, &rows, &NO,
                )
                .unwrap();
            let c = begin(
                &j,
                permit.transition_mut().endpoint_event_mut(),
                &shape,
                &left,
                &ig,
                true,
            );
            let prior = saved(&c);
            let run = j
                .begin_native_mna_adaptive_be_guard_transition_roster_v1(&permit, &roster, c, &NO)
                .unwrap_or_else(|_| panic!("begin"));
            let b = ctx.snapshot().unwrap();
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let samples = Rc::new(Cell::new(0));
            let ns = samples.clone();
            TEST_PROBE.with(|q| {
                *q.borrow_mut() = Some(Box::new(move |pt| {
                    if matches!(
                        pt,
                        TestPoint::MnaDriveBeforeAction {
                            stage: NativeMnaDriveStageV1::TimeValidation,
                            ..
                        }
                    ) {
                        ns.set(ns.get() + 1)
                    }
                    if (lane == 0
                        && matches!(
                            pt,
                            TestPoint::MnaInitialAcceptanceBeforeFinalAdmission { .. }
                        ))
                        || (lane == 1
                            && matches!(
                                pt,
                                TestPoint::MnaAdaptiveBeGuardTransitionBeforeRestart { .. }
                            ))
                    {
                        f.store(true, Ordering::SeqCst)
                    }
                }))
            });
            let (run, e) = j
                .step_native_mna_adaptive_be_guard_transition_roster_v1(
                    &mut permit,
                    run,
                    Some(&eg),
                    &flag,
                )
                .err()
                .unwrap_or_else(|| panic!("cut"));
            TEST_PROBE.with(|q| *q.borrow_mut() = None);
            assert_eq!(samples.get(), 1);
            assert_eq!(run.next_ordinal(), 0);
            fee(e.selection.unwrap(), 64, 1);
            if lane == 0 {
                assert!(matches!(e.cause, Cause::Event { .. }));
                assert_eq!(run.status(), RS::EndpointReady);
                assert_eq!(saved(run.segment_cursor().unwrap()), prior);
                assert_eq!(
                    live(&ctx),
                    (
                        b.committed_bytes,
                        b.pending_bytes,
                        b.live_owners,
                        b.live_pin_slots,
                        b.live_reservations
                    )
                );
                let (run, r) = j
                    .step_native_mna_adaptive_be_guard_transition_roster_v1(
                        &mut permit,
                        run,
                        Some(&eg),
                        &NO,
                    )
                    .unwrap_or_else(|_| panic!("reselect"));
                fee(r.selection.unwrap(), 64, 1);
                let Outcome::Transition { receipt } = r.outcome else {
                    panic!("transition")
                };
                assert_eq!(
                    ctx.snapshot().unwrap().work_spent - b.work_spent,
                    2 * (64 + event_fee(&receipt.event)) + 256
                );
                assert_restart(&receipt, p, run.segment_cursor().unwrap());
            } else {
                assert!(matches!(e.cause, Cause::Restart { .. }));
                assert_eq!(run.status(), RS::RestartPending);
                let pending = run.pending_restart().unwrap();
                assert_pending(pending, p, &eg, &right, prior.fine.state);
                let event = *pending.event_receipt();
                assert_eq!(
                    ctx.snapshot().unwrap().work_spent - b.work_spent,
                    64 + event_fee(&event)
                );
                let b = ctx.snapshot().unwrap();
                TEST_PROBE.with(|q| {
                    *q.borrow_mut() = Some(Box::new(|pt| {
                        if matches!(
                            pt,
                            TestPoint::MnaAdaptiveBeGuardRosterBeforeAction { .. }
                                | TestPoint::MnaDriveBeforeAction { .. }
                                | TestPoint::MnaInitialAcceptanceBeforeAction { .. }
                                | TestPoint::MnaAdaptiveBeBeforeAction { .. }
                        ) {
                            panic!("pending retry ran selector/sample/Event/trial")
                        }
                    }))
                });
                let (run, r) = j
                    .step_native_mna_adaptive_be_guard_transition_roster_v1(
                        &mut permit,
                        run,
                        None,
                        &NO,
                    )
                    .unwrap_or_else(|_| panic!("retry"));
                TEST_PROBE.with(|q| *q.borrow_mut() = None);
                assert_eq!((run.status(), run.next_ordinal()), (RS::Complete, 1));
                assert!(r.selection.is_none());
                let Outcome::Restart { receipt } = r.outcome else {
                    panic!("actual restart")
                };
                assert_eq!(receipt.event, event);
                assert_restart(&receipt, p, run.segment_cursor().unwrap());
                check_no_new(&ctx, b, 256);
            }
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
