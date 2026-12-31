//! N4d1 exact independent two-commit transition resource prereg.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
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
type Failure<'j> = NativeMnaAdaptiveBeGuardTransitionFailureV1<'j>;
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
#[inline(never)]
fn independent_event_fee(interp: bool) -> u128 {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    fixture!(j, shape, left, ig, false);
    right_fixture!(j, shape, right, eg, interp);
    let c = begin(&j, &mut permit, &shape, &left, &ig, true);
    let p = plan();
    let b = ctx.snapshot().unwrap();
    let (e, r) = j
        .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
            &mut permit,
            &shape,
            &eg,
            &left,
            &right,
            c,
            p.event_gmres,
            p.event_nonlinear,
            &NO,
        )
        .unwrap();
    assert_eq!(e.as_slice(), eg.as_slice());
    let fee = event_fee(&r);
    assert_eq!(ctx.snapshot().unwrap().work_spent - b.work_spent, fee);
    fee
}
#[test]
fn n4d1_r_actual_two_commit_success_and_event_failed_metadata() {
    for interp in [false, true] {
        let expected = independent_event_fee(interp);
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, left, ig, false);
            right_fixture!(j, shape, right, eg, interp);
            let c = begin(&j, permit.endpoint_event_mut(), &shape, &left, &ig, true);
            let prior = saved(&c);
            let p = plan();
            let b = ctx.snapshot().unwrap();
            let base = live(&ctx);
            let Failure::EventFailed { cursor: c, error } = j
                .transition_native_mna_adaptive_be_guard_endpoint_event_v1(
                    &mut permit,
                    &shape,
                    &eg,
                    &left,
                    &left,
                    c,
                    p,
                    &NO,
                )
                .unwrap_err()
            else {
                panic!("wrong phase")
            };
            assert!(matches!(
                error,
                NativeMnaAdaptiveBeGuardEndpointEventErrorV1::Event { .. }
            ));
            assert_eq!(saved(&c), prior);
            assert_eq!(ctx.snapshot().unwrap(), b);
            let (mut c, r) = j
                .transition_native_mna_adaptive_be_guard_endpoint_event_v1(
                    &mut permit,
                    &shape,
                    &eg,
                    &left,
                    &right,
                    c,
                    p,
                    &NO,
                )
                .unwrap();
            assert_restart(&r, p, &c);
            assert_eq!(r.event.bracket, prior.bracket);
            assert_eq!(
                r.event
                    .event
                    .acceptance
                    .acceptance
                    .state
                    .predecessor_lineage_id,
                Some(prior.fine.state.lineage_id)
            );
            assert_eq!(
                c.current().descriptor().state.lineage_id,
                prior.fine.state.lineage_id + 1
            );
            assert_eq!(c.current().values().owner_id(), eg.owner_id());
            assert!(std::ptr::eq(c.current().as_slice(), eg.as_slice()));
            assert_eq!(
                ctx.snapshot().unwrap().work_spent - b.work_spent,
                expected + 256
            );
            assert_eq!(event_fee(&r.event), expected);
            assert_eq!(
                live(&ctx),
                (
                    base.0 - prior.middle.state.capacity_bytes - prior.fine.state.capacity_bytes,
                    base.1,
                    base.2 - 2,
                    base.3 - 2,
                    base.4
                )
            );
            let after = live(&ctx);
            let capacity = eg.capacity_bytes();
            drop(eg);
            assert_eq!(live(&ctx), after);
            let adv = j
                .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                    permit.endpoint_event_mut().endpoint_mut(),
                    &shape,
                    &right,
                    &mut c,
                    &NO,
                )
                .unwrap();
            let steps = adv
                .localizer
                .guarded
                .controller
                .trial
                .unwrap()
                .steps
                .map(Option::unwrap);
            assert_eq!(
                steps[0].predecessor_lineage_id,
                r.event.event.acceptance.acceptance.state.lineage_id
            );
            assert_eq!(
                steps[1].predecessor_lineage_id,
                steps[0].predecessor_lineage_id
            );
            assert_eq!(c.current().as_slice(), &[3., -147. / 32., 51. / 32.]);
            assert_eq!(ctx.snapshot().unwrap().live_owners, after.2 + 1);
            assert_eq!(
                ctx.snapshot().unwrap().committed_bytes + capacity,
                after.0
                    + c.current().values().capacity_bytes()
                    + c.older().unwrap().values().capacity_bytes()
            );
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4d1_r_actual_one_short_distinguishes_event_publish_and_restart_start() {
    let due = independent_event_fee(false);
    for event_short in [true, false] {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_context_v1(
            ResourceRequestV1::ExplicitV1(limits(2)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        let other = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, left, ig, false);
            right_fixture!(j, shape, right, eg, false);
            let c = begin(&j, permit.endpoint_event_mut(), &shape, &left, &ig, true);
            let prior = saved(&c);
            let p = plan();
            let base = live(&ctx);
            let remaining = if event_short { due - 1 } else { due + 255 };
            other
                .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - remaining, &NO)
                .unwrap();
            let before = ctx.snapshot().unwrap();
            let result = j
                .transition_native_mna_adaptive_be_guard_endpoint_event_v1(
                    &mut permit,
                    &shape,
                    &eg,
                    &left,
                    &right,
                    c,
                    p,
                    &NO,
                )
                .unwrap_err();
            match result {
                Failure::EventFailed { cursor, error } => {
                    assert!(event_short);
                    assert_eq!(saved(&cursor), prior);
                    assert_eq!(live(&ctx), base);
                    let NativeMnaAdaptiveBeGuardEndpointEventErrorV1::Event {
                        error:
                            NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                                error:
                                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                                        error,
                                        sample: Some(_),
                                    },
                            },
                    } = error
                    else {
                        panic!("expected actual Event Publish")
                    };
                    assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Publish);
                    assert!(
                        matches!(error.cause,NativeMnaInitialAcceptanceCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
                    );
                    assert_eq!(
                        ctx.snapshot().unwrap().work_spent - before.work_spent,
                        due - 64
                    );
                }
                Failure::RestartFailed { pending, error } => {
                    assert!(!event_short);
                    assert_pending(&pending, p, &eg, &right, prior.fine.state);
                    assert_eq!(event_fee(pending.event_receipt()), due);
                    assert_eq!(error.guarded.controller.stage, S::Start);
                    assert!(
                        matches!(error.guarded.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
                    );
                    assert_eq!(error.guarded.controller.active_work.unwrap().authorized, 0);
                    assert_eq!(error.localization.validation.unwrap().authorized, 64);
                    assert_eq!(error.guarded.guard.validation.unwrap().authorized, 64);
                    assert_eq!(
                        ctx.snapshot().unwrap().work_spent - before.work_spent,
                        due + 128
                    );
                    assert_eq!(
                        live(&ctx),
                        (
                            base.0
                                - prior.middle.state.capacity_bytes
                                - prior.fine.state.capacity_bytes,
                            base.1,
                            base.2 - 2,
                            base.3 - 2,
                            base.4
                        )
                    );
                }
            }
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4d1_r_invalid_plan_is_real_committed_event_and_explicit_escape() {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, left, ig, false);
        right_fixture!(j, shape, right, eg, false);
        let c = begin(&j, permit.endpoint_event_mut(), &shape, &left, &ig, true);
        let prior = saved(&c);
        let mut p = plan();
        p.restart_policy.end_time = 0.125;
        let b = ctx.snapshot().unwrap();
        let Failure::RestartFailed { pending, error } = j
            .transition_native_mna_adaptive_be_guard_endpoint_event_v1(
                &mut permit,
                &shape,
                &eg,
                &left,
                &right,
                c,
                p,
                &NO,
            )
            .unwrap_err()
        else {
            panic!("Event must commit first")
        };
        assert_eq!(error.guarded.controller.stage, S::Start);
        assert!(matches!(
            error.guarded.controller.cause,
            NativeMnaAdaptiveBeControllerCauseV1::Input {
                code: NativeMnaAdaptiveBeControllerCodeV1::InvalidEnd,
                ..
            }
        ));
        assert_pending(&pending, p, &eg, &right, prior.fine.state);
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - b.work_spent,
            event_fee(pending.event_receipt()) + 256
        );
        let receipt = *pending.event_receipt();
        let before = ctx.snapshot().unwrap();
        let (pending, error) = j
            .retry_native_mna_adaptive_be_guard_transition_restart_v1(
                &mut permit,
                &shape,
                &left,
                pending,
                &NO,
            )
            .unwrap_err();
        assert_eq!(error.guarded.controller.stage, S::Bind);
        assert_pending(&pending, p, &eg, &right, prior.fine.state);
        assert_eq!(*pending.event_receipt(), receipt);
        assert_eq!(ctx.snapshot().unwrap(), before);
        let (pending, error) = j
            .retry_native_mna_adaptive_be_guard_transition_restart_v1(
                &mut permit,
                &shape,
                &right,
                pending,
                &NO,
            )
            .unwrap_err();
        assert_eq!(error.guarded.controller.stage, S::Start);
        assert_pending(&pending, p, &eg, &right, prior.fine.state);
        assert_eq!(*pending.event_receipt(), receipt);
        check_no_new(&ctx, before, 256);
        let before = ctx.snapshot().unwrap();
        let (event, e, original) = pending.into_event();
        assert_eq!((e, original), (receipt, p));
        assert_eq!(ctx.snapshot().unwrap(), before);
        assert_eq!(event.values().owner_id(), eg.owner_id());
        let valid = plan();
        let (cursor, _) = j
            .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                permit.endpoint_event_mut().endpoint_mut(),
                &shape,
                &right,
                event,
                valid.restart_policy,
                valid.restart_guard,
                valid.restart_localization_policy,
                &NO,
            )
            .unwrap();
        check_no_new(&ctx, before, 256);
        assert_eq!(
            cursor.current().descriptor().state,
            receipt.event.acceptance.acceptance.state
        );
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4d1_r_combined_quote_exact_and_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(1));
    let q = quote_native_mna_adaptive_be_guard_transition_context_v1(req, slots()).unwrap();
    let old = quote_native_mna_adaptive_be_guard_endpoint_event_context_v1(req, slots()).unwrap();
    assert!(q.metadata.shell_bytes >= old.metadata.shell_bytes);
    assert_eq!(
        q.metadata.shell_bytes,
        NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_SHELL_BYTES_V1
    );
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_adaptive_be_guard_transition_context_v1(req, s, &NO).is_ok());
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_adaptive_be_guard_transition_context_v1(req,s,&NO),Err(e)if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
