//! N4d1 independent pre-code V: two truthful commits and immutable pending.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type Code = NativeMnaAdaptiveBeControllerCodeV1;
type Direction = NativeMnaAdaptiveBeGuardDirectionV1;
type Unit = NativeMnaAdaptiveBeUnitV1;
fn caps() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 128 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    }
}
fn gm(n: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n.min(32),
        max_iterations: 128,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn nonlinear() -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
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
    }
}
fn tol(a: f64) -> NativeMnaAdaptiveBeToleranceV1 {
    NativeMnaAdaptiveBeToleranceV1 {
        absolute_v: 1. / 8.,
        absolute_a: a,
        relative: 0.,
    }
}
fn policy(
    n: u64,
    end: f64,
    hmin: f64,
    h: f64,
    hmax: f64,
    a: f64,
) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: hmin,
        initial_h: h,
        maximum_h: hmax,
        end_time: end,
        max_total_attempts: 100,
        max_consecutive_rejections: 8,
        gmres: gm(n),
        nonlinear: nonlinear(),
        tolerance: tol(a),
    }
}
fn near(a: f64, b: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= 256. * f64::EPSILON * b.abs(),
        "{a:?} expected {b:?}"
    )
}
fn state(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len());
    for (&a, &b) in a.iter().zip(b) {
        near(a, b)
    }
}
fn guard(i: u64, d: Direction, t: f64) -> NativeMnaAdaptiveBeGuardV1 {
    NativeMnaAdaptiveBeGuardV1 {
        index: i,
        unit: if i == 0 { Unit::Voltage } else { Unit::Ampere },
        direction: d,
        threshold: t,
    }
}
type Permit = NativeMnaAdaptiveBeGuardTransitionPermitV1;
type Cursor<'j> = NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>;
type Token<'j> = NativeMnaDrivenAcceptedStateV1<'j>;
type Plan = NativeMnaAdaptiveBeGuardTransitionPlanV1;
type Receipt = NativeMnaAdaptiveBeGuardTransitionReceiptV1;
type Pending<'j> = NativeMnaAdaptiveBeGuardTransitionPendingRestartV1<'j>;
type Fail<'j> = NativeMnaAdaptiveBeGuardTransitionFailureV1<'j>;
type CS = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;
type CStage = NativeMnaAdaptiveBeControllerStageV1;
type CCause = NativeMnaAdaptiveBeControllerCauseV1;
type EE = NativeMnaAdaptiveBeGuardEndpointEventErrorV1;
type DE = NativeMnaDrivenEventAcceptanceErrorV1;
type LErr = NativeMnaDrivenAcceptanceErrorV1;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
type Bracket = NativeMnaAdaptiveBeGuardLocalizerBracketV1;
type Adv = NativeMnaAdaptiveBeGuardEndpointLocalizerAdvanceReceiptV1;
fn lp(n: u64) -> LP {
    LP {
        time_tolerance: 1. / 16.,
        max_localization_attempts: n,
    }
}
fn plan(n: u64, g: NativeMnaAdaptiveBeGuardV1, end: f64, max: u64) -> Plan {
    let mut p = policy(n, end, 1. / 64., 1. / 8., 1. / 8., 1.);
    p.max_total_attempts = max;
    Plan {
        event_gmres: gm(n),
        event_nonlinear: nonlinear(),
        restart_policy: p,
        restart_guard: g,
        restart_localization_policy: lp(0),
    }
}
fn ownership(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.pending_bytes,
            a.payload_spent
        ),
        (
            b.committed_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.pending_bytes,
            b.payload_spent
        )
    );
}
fn snapshot(c: &Cursor<'_>) -> impl PartialEq + std::fmt::Debug + use<> {
    let bits = |x: &[f64]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    (
        c.status(),
        c.counters(),
        c.next_h().to_bits(),
        c.guard(),
        c.localization_attempts(),
        c.last_bracket(),
        c.ceiling_time_bits(),
        c.pending_mid_cap_bits(),
        (c.current().descriptor(), bits(c.current().as_slice())),
        c.older().map(|x| (x.descriptor(), bits(x.as_slice()))),
        c.pending_endpoint().map(|x| {
            (
                x.midpoint_descriptor(),
                bits(x.midpoint_as_slice()),
                x.endpoint_descriptor(),
                bits(x.endpoint_as_slice()),
            )
        }),
    )
}
#[inline(never)]
fn initial<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    n: u64,
) -> Token<'j> {
    job.accept_native_mna_driven_initial_v1(
        permit
            .endpoint_event_mut()
            .endpoint_mut()
            .adaptive_mut()
            .driven_mut(),
        s,
        guess,
        p,
        0.,
        gm(n),
        nonlinear(),
        &NO,
    )
    .unwrap()
    .0
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn begin<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    previous: Token<'j>,
    plan: Plan,
) -> Cursor<'j> {
    let d = previous.descriptor();
    let pre = ctx.snapshot().unwrap();
    let (c, r) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_event_mut().endpoint_mut(),
            s,
            p,
            previous,
            plan.restart_policy,
            plan.restart_guard,
            plan.restart_localization_policy,
            &NO,
        )
        .unwrap();
    assert_eq!(
        r.validation.authorized
            + r.guarded.guard_validation.authorized
            + r.guarded.start.authorized,
        256
    );
    assert_eq!(
        (
            r.validation.authorized,
            r.guarded.guard_validation.authorized,
            r.guarded.start.authorized
        ),
        (64, 64, 128)
    );
    let post = ctx.snapshot().unwrap();
    assert_eq!(post.work_spent - pre.work_spent, 256);
    ownership(pre, post);
    check_fresh(&c, d, plan);
    c
}
#[inline(never)]
fn advance<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    c: &mut Cursor<'j>,
) -> Adv {
    job.advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
        permit.endpoint_event_mut().endpoint_mut(),
        s,
        p,
        c,
        &NO,
    )
    .unwrap()
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn transition_ok<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    g: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    c: Cursor<'j>,
    plan: Plan,
) -> (Cursor<'j>, Receipt) {
    job.transition_native_mna_adaptive_be_guard_endpoint_event_v1(
        permit, s, g, old, right, c, plan, &NO,
    )
    .unwrap()
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn fail_event<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    g: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    c: Cursor<'j>,
    plan: Plan,
    check: impl FnOnce(&EE),
) -> Cursor<'j> {
    let Fail::EventFailed { cursor, error } = job
        .transition_native_mna_adaptive_be_guard_endpoint_event_v1(
            permit, s, g, old, right, c, plan, &NO,
        )
        .unwrap_err()
    else {
        panic!("must fail before the Event commit")
    };
    check(&error);
    cursor
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn fail_restart<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    g: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    c: Cursor<'j>,
    plan: Plan,
) -> Pending<'j> {
    let Fail::RestartFailed { pending, error } = job
        .transition_native_mna_adaptive_be_guard_endpoint_event_v1(
            permit, s, g, old, right, c, plan, &NO,
        )
        .unwrap_err()
    else {
        panic!("must be genuine completed Event then Start refusal")
    };
    check_invalid_end(&error);
    pending
}
fn check_invalid_end(e: &NativeMnaAdaptiveBeGuardLocalizerErrorV1) {
    assert_eq!(e.guarded.controller.stage, CStage::Start);
    assert!(matches!(
        e.guarded.controller.cause,
        CCause::Input {
            code: Code::InvalidEnd,
            ..
        }
    ));
    assert_eq!(e.localization.validation.unwrap().authorized, 64);
    assert_eq!(e.guarded.guard.validation.unwrap().authorized, 64);
    assert_eq!(e.guarded.controller.active_work.unwrap().authorized, 128);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn retry_bad<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    pending: Pending<'j>,
    cancel: &AtomicBool,
    stage: CStage,
    fee: u128,
) -> Pending<'j> {
    let descriptor = pending.event_descriptor();
    let ptr = pending.event_as_slice().as_ptr();
    let original = *pending.event_receipt();
    let plan = pending.plan();
    let right_desc = pending.right_program();
    let bits = pending
        .event_as_slice()
        .iter()
        .map(|v| v.to_bits())
        .collect::<Vec<_>>();
    let pre = ctx.snapshot().unwrap();
    let (pending, e) = job
        .retry_native_mna_adaptive_be_guard_transition_restart_v1(permit, s, right, pending, cancel)
        .unwrap_err();
    assert_eq!(e.guarded.controller.stage, stage);
    if stage == CStage::Start {
        check_invalid_end(&e);
    } else {
        assert!(matches!(e.guarded.controller.cause, CCause::Trial { .. }));
        assert!(
            e.guarded.controller.active_work.is_none()
                && e.localization.validation.is_none()
                && e.guarded.guard.validation.is_none()
        );
    }
    assert_eq!(pending.event_descriptor(), descriptor);
    assert_eq!(pending.event_as_slice().as_ptr(), ptr);
    assert_eq!(
        pending
            .event_as_slice()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        bits
    );
    assert_eq!(pending.event_receipt(), &original);
    assert_eq!(pending.right_program(), right_desc);
    assert_eq!(pending.plan(), plan);
    let post = ctx.snapshot().unwrap();
    assert_eq!(post.work_spent - pre.work_spent, fee);
    ownership(pre, post);
    pending
}
fn check_fresh(c: &Cursor<'_>, d: Desc, plan: Plan) {
    assert_eq!(c.current().descriptor(), d);
    assert!(
        c.older().is_none()
            && c.pending_endpoint().is_none()
            && c.last_bracket().is_none()
            && c.ceiling_time_bits().is_none()
            && c.pending_mid_cap_bits().is_none()
    );
    assert_eq!(c.status(), CS::Ready);
    assert_eq!(c.next_h(), plan.restart_policy.initial_h);
    assert_eq!(c.guard(), plan.restart_guard);
    assert_eq!(c.localization_attempts(), 0);
    let count = c.counters();
    assert_eq!(
        (
            count.issued,
            count.completed,
            count.accepted,
            count.rejected,
            count.consecutive_rejections
        ),
        (0, 0, 0, 0, 0)
    );
}
fn check_event(
    r: &NativeMnaAdaptiveBeGuardEndpointEventReceiptV1,
    br: Bracket,
    fine: Desc,
    d: Desc,
    old: &NativeMnaDriveProgramV1<'_, '_>,
    right: &NativeMnaDriveProgramV1<'_, '_>,
) {
    assert_eq!(r.bracket, br);
    assert_eq!(r.event.previous_program, old.descriptor());
    assert_eq!(r.event.acceptance.program, right.descriptor());
    let a = r.event.acceptance.acceptance;
    assert_eq!(a.state, d.state);
    assert_eq!(d.program, right.descriptor());
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(d.state.time_bits, fine.state.time_bits);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(d.state.lineage_id, fine.state.lineage_id + 1);
    assert_eq!(d.state.step_index, fine.state.step_index + 1);
    assert_eq!(d.state.predecessor_lineage_id, Some(fine.state.lineage_id));
    let hist = [Some(fine.state.x_owner_id), None];
    assert_eq!(a.initial_evaluation.descriptor.history_owner_ids, hist);
    assert_eq!(a.physical.history_owner_ids, hist);
    assert_eq!(
        a.physical.distinct_history_bytes,
        u128::from(fine.state.capacity_bytes)
    );
    assert_eq!(a.initial_evaluation.descriptor.discretization, None);
    assert_eq!(a.initial_evaluation.coefficient_work, None);
    assert_eq!(a.physical.descriptor, a.nonlinear.final_eval_descriptor);
    assert_eq!(a.physical.physical.energy, None);
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.event.acceptance.sample else {
        panic!("actual right interpolation required")
    };
    assert_eq!(sample.descriptor.target_time_bits, fine.state.time_bits);
    assert_eq!(sample.descriptor.program, right.descriptor());
}
fn check_receipt(r: &Receipt, c: &Cursor<'_>, plan: Plan) {
    assert_eq!(r.plan, plan);
    assert_eq!(
        r.event.event.acceptance.acceptance.state,
        c.current().descriptor().state
    );
    assert_eq!(
        (
            r.restart.validation.authorized,
            r.restart.guarded.guard_validation.authorized,
            r.restart.guarded.start.authorized
        ),
        (64, 64, 128)
    );
    for w in [
        r.restart.validation,
        r.restart.guarded.guard_validation,
        r.restart.guarded.start,
    ] {
        assert_eq!(w.authorized, w.prepaid);
        assert_eq!(w.actions, 1);
        assert_eq!(w.unused, 0);
    }
    check_fresh(c, c.current().descriptor(), plan);
}
fn vl_power(p: NativeMnaPhysicalReceiptV1, v: f64, i: f64) {
    near(p.source_delivered_w, v * (v + i));
    near(p.resistor_absorbed_w, v * v);
    near(p.inductor_absorbed_w, v * i);
    near(p.inductor_stored_j, i * i / 2.);
    assert!(
        p.max_kcl_relative <= 64. * f64::EPSILON && p.max_storage_relative <= 64. * f64::EPSILON
    );
    assert!(p.power_balance_w.abs() <= 64. * f64::EPSILON * v * (v + i));
}
fn check_consumed(
    pre: ResourceContextSnapshotV1,
    post: ResourceContextSnapshotV1,
    old: Desc,
    mid: Desc,
    fine: Desc,
) {
    assert_eq!(pre.live_owners - post.live_owners, 3);
    assert_eq!(pre.live_pin_slots - post.live_pin_slots, 3);
    assert_eq!(
        pre.committed_bytes - post.committed_bytes,
        old.state.capacity_bytes + mid.state.capacity_bytes + fine.state.capacity_bytes
    );
    assert_eq!(pre.live_reservations, post.live_reservations);
    assert_eq!(pre.pending_bytes, post.pending_bytes);
}
fn check_repeat_macro(c: &Cursor<'_>, r: &Adv, previous: Desc, cross: bool) {
    let t = r.localizer.guarded.controller.trial.unwrap();
    let grid = t.grid.unwrap();
    assert_eq!(
        (
            grid.previous_time_bits,
            grid.midpoint_time_bits,
            grid.target_time_bits,
            grid.half_h_bits
        ),
        (
            (1f64 / 8.).to_bits(),
            (3f64 / 16.).to_bits(),
            0.25f64.to_bits(),
            (1f64 / 16.).to_bits()
        )
    );
    let st = t.steps.map(Option::unwrap);
    assert_eq!(
        (
            st[0].predecessor_lineage_id,
            st[1].predecessor_lineage_id,
            st[2].predecessor_lineage_id
        ),
        (
            previous.state.lineage_id,
            previous.state.lineage_id,
            st[1].lineage_id
        )
    );
    assert_eq!(
        (st[0].lineage_id, st[1].lineage_id, st[2].lineage_id),
        (
            previous.state.lineage_id + 1,
            previous.state.lineage_id + 2,
            previous.state.lineage_id + 3
        )
    );
    assert_eq!(
        (st[1].step_index, st[2].step_index),
        (previous.state.step_index + 1, previous.state.step_index + 2)
    );
    assert!(t.publication.is_some() && t.comparison.is_some());
    vl_power(st[1].physical, 3., 45. / 32.);
    vl_power(st[2].physical, 3., 51. / 32.);
    assert!(matches!(
        st[2].physical.energy,
        Some(NativeRlcIntervalEnergyV1::BackwardEuler(_))
    ));
    let sm = r.localizer.guarded.guard.samples.map(Option::unwrap);
    assert_eq!(
        (sm[0].lineage_id, sm[0].x_owner_id),
        (previous.state.lineage_id, previous.state.x_owner_id)
    );
    if cross {
        assert_eq!(
            r.localizer
                .guarded
                .guard
                .crossing
                .map(|z| (z.left_sample, z.right_sample)),
            Some((1, 2))
        );
        let p = c.pending_endpoint().unwrap();
        state(p.midpoint_as_slice(), &[3., -141. / 32., 45. / 32.]);
        state(p.endpoint_as_slice(), &[3., -147. / 32., 51. / 32.]);
        assert_eq!(
            (
                p.midpoint_descriptor().state.x_owner_id,
                p.endpoint_descriptor().state.x_owner_id
            ),
            (st[1].x_owner_id, st[2].x_owner_id)
        );
        assert_eq!(c.current().descriptor(), previous);
        assert_eq!(c.status(), CS::EndpointReady);
    } else {
        assert!(r.retained.is_none() && c.pending_endpoint().is_none());
        assert_eq!(
            r.localizer.guarded.controller.outcome,
            Some(NativeMnaAdaptiveBeControllerOutcomeV1::Accepted)
        );
        state(c.older().unwrap().as_slice(), &[3., -141. / 32., 45. / 32.]);
        state(c.current().as_slice(), &[3., -147. / 32., 51. / 32.]);
        assert_eq!(
            (
                c.older().unwrap().descriptor().state.x_owner_id,
                c.current().descriptor().state.x_owner_id
            ),
            (st[1].x_owner_id, st[2].x_owner_id)
        );
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Success,
    Double,
    Invalid,
}
#[inline(never)]
fn vrl(case: Case) {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let rr = job
        .import_u64(&[1, 0, 1, X, X, 0, 0, 1, X, X, 5, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let pp = job.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(1, &rr, &pp, &NO).unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let ts = job.import_f64(&[0., 0.5], &NO).unwrap().0;
    let vl = job.import_f64(&[1., 5.], &NO).unwrap().0;
    let vr = job.import_f64(&[3., 3.], &NO).unwrap().0;
    let vd = job.import_f64(&[3., 3.], &NO).unwrap().0;
    let vn = job.import_f64(&[4., 4.], &NO).unwrap().0;
    let (old, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vl, &NO)
        .unwrap();
    let (right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vr, &NO)
        .unwrap();
    let (different, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vd, &NO)
        .unwrap();
    let (next, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vn, &NO)
        .unwrap();
    let g0 = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let init = initial(&job, &mut permit, &s, &old, &g0, 3);
    drop(g0);
    let mut c = begin(
        &ctx,
        &job,
        &mut permit,
        &s,
        &old,
        init,
        plan(3, guard(0, Direction::Rising, 2.), 0.5, 1),
    );
    let a = advance(&job, &mut permit, &s, &old, &mut c);
    assert_eq!(c.status(), CS::EndpointReady);
    assert_eq!(
        a.localizer
            .guarded
            .guard
            .crossing
            .map(|x| (x.left_sample, x.right_sample)),
        Some((1, 2))
    );
    let held = c.pending_endpoint().unwrap();
    state(held.midpoint_as_slice(), &[1.5, -83. / 32., 35. / 32.]);
    state(held.endpoint_as_slice(), &[2., -103. / 32., 39. / 32.]);
    let fd = held.endpoint_descriptor();
    let md = held.midpoint_descriptor();
    let prev = c.current().descriptor();
    let br = c.last_bracket().unwrap();
    let ge = job
        .import_f64(&[3., -135. / 32., 39. / 32.], &NO)
        .unwrap()
        .0;
    let restart = plan(
        3,
        guard(
            2,
            Direction::Rising,
            if case == Case::Double { 1.5 } else { 3. },
        ),
        if case == Case::Invalid {
            1. / 8.
        } else {
            0.375
        },
        if case == Case::Double { 1 } else { 2 },
    );
    let snapshot_before = ctx.snapshot().unwrap();
    if case == Case::Invalid {
        invalid_flow(
            &ctx,
            &job,
            &mut permit,
            &s,
            &ge,
            &old,
            &right,
            &different,
            c,
            restart,
            prev,
            md,
            fd,
            br,
            snapshot_before,
        );
        return;
    }
    let (mut c, r) = transition_ok(&job, &mut permit, &s, &ge, &old, &right, c, restart);
    let d = c.current().descriptor();
    check_receipt(&r, &c, restart);
    check_event(&r.event, br, fd, d, &old, &right);
    assert_eq!(d.state.x_owner_id, ge.owner_id());
    assert_eq!(c.current().as_slice(), ge.as_slice());
    vl_power(
        r.event.event.acceptance.acceptance.physical.physical,
        3.,
        39. / 32.,
    );
    check_consumed(snapshot_before, ctx.snapshot().unwrap(), prev, md, fd);
    drop(ge); // Event cursor now singly owns its actual state.
    let a = advance(&job, &mut permit, &s, &right, &mut c);
    check_repeat_macro(&c, &a, d, case == Case::Double);
    if case == Case::Double {
        let held = c.pending_endpoint().unwrap();
        let md = held.midpoint_descriptor();
        let fd = held.endpoint_descriptor();
        let prev = c.current().descriptor();
        let br = c.last_bracket().unwrap();
        let g2 = job
            .import_f64(&[4., -179. / 32., 51. / 32.], &NO)
            .unwrap()
            .0;
        let plan2 = plan(3, guard(2, Direction::Rising, 3.), 0.5, 2);
        let pre = ctx.snapshot().unwrap();
        let (c, r) = transition_ok(&job, &mut permit, &s, &g2, &right, &next, c, plan2);
        check_receipt(&r, &c, plan2);
        check_event(&r.event, br, fd, c.current().descriptor(), &right, &next);
        assert_eq!(c.current().as_slice(), g2.as_slice());
        vl_power(
            r.event.event.acceptance.acceptance.physical.physical,
            4.,
            51. / 32.,
        );
        check_consumed(pre, ctx.snapshot().unwrap(), prev, md, fd);
    }
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn invalid_flow<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    ge: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    different: &NativeMnaDriveProgramV1<'_, 'j>,
    c: Cursor<'j>,
    restart: Plan,
    prev: Desc,
    md: Desc,
    fd: Desc,
    br: Bracket,
    before: ResourceContextSnapshotV1,
) {
    let p = fail_restart(job, permit, s, ge, old, right, c, restart);
    let d = p.event_descriptor();
    let proof = *p.event_receipt();
    check_event(&proof, br, fd, d, old, right);
    assert_eq!(p.plan(), restart);
    assert_eq!(p.right_program(), right.descriptor());
    assert_eq!(p.event_values().owner_id(), ge.owner_id());
    assert_eq!(p.event_as_slice(), ge.as_slice());
    vl_power(
        proof.event.acceptance.acceptance.physical.physical,
        3.,
        39. / 32.,
    );
    check_consumed(before, ctx.snapshot().unwrap(), prev, md, fd);
    assert!(ctx.snapshot().unwrap().work_spent > before.work_spent + 256);
    let cancel = AtomicBool::new(true);
    let p = retry_bad(ctx, job, permit, s, old, p, &NO, CStage::Bind, 0);
    let p = retry_bad(ctx, job, permit, s, different, p, &NO, CStage::Bind, 0);
    let p = retry_bad(ctx, job, permit, s, right, p, &cancel, CStage::Entry, 0);
    let p = retry_bad(ctx, job, permit, s, right, p, &NO, CStage::Start, 256);
    let (ev, r, original) = p.into_event();
    assert_eq!(ev.descriptor(), d);
    assert_eq!(r, proof);
    assert_eq!(original, restart);
    assert_eq!(ev.as_slice(), ge.as_slice());
    // Explicit escape; a revised plan is not accepted by retry.
    let fixed = plan(3, guard(2, Direction::Rising, 3.), 0.375, 2);
    let mut c = begin(ctx, job, permit, s, right, ev, fixed);
    assert_eq!(c.current().descriptor(), d);
    let a = advance(job, permit, s, right, &mut c);
    check_repeat_macro(&c, &a, d, false);
}
#[test]
fn transition_declared_success_and_explicit_advance() {
    vrl(Case::Success);
}
#[test]
fn transition_second_declared_event_not_automation() {
    vrl(Case::Double);
}
#[test]
fn transition_real_event_invalid_immutable_restart_retry_escape() {
    vrl(Case::Invalid);
}
#[test]
fn transition_event_side_genuine_conflict_retains_original() {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let rr = job
        .import_u64(
            &[
                1, 0, 2, X, X, 4, 0, 2, X, X, 0, 0, 2, X, X, 0, 1, 2, X, X, 2, 2, 1, X, X,
            ],
            &NO,
        )
        .unwrap()
        .0;
    let pp = job.import_f64(&[1., 1., 1., 1., 1., 1.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(2, &rr, &pp, &NO).unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0, 4], &NO).unwrap().0;
    let ts = job.import_f64(&[0., 0.5], &NO).unwrap().0;
    let vl = job.import_f64(&[1., 1., 1., 5.], &NO).unwrap().0;
    let vb = job.import_f64(&[2., 2., 2., 2.], &NO).unwrap().0;
    let vg = job.import_f64(&[1., 2., 1., 2.], &NO).unwrap().0;
    let (left, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vl, &NO)
        .unwrap();
    let (bad, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vb, &NO)
        .unwrap();
    let (good, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vg, &NO)
        .unwrap();
    let g0 = job.import_f64(&[1., 1., -1., 0.], &NO).unwrap().0;
    let init = initial(&job, &mut permit, &s, &left, &g0, 4);
    drop(g0);
    let g = NativeMnaAdaptiveBeGuardV1 {
        index: 1,
        unit: Unit::Voltage,
        direction: Direction::Rising,
        threshold: 2.,
    };
    let mut c = begin(&ctx, &job, &mut permit, &s, &left, init, plan(4, g, 0.5, 1));
    let a = advance(&job, &mut permit, &s, &left, &mut c);
    assert_eq!(c.status(), CS::EndpointReady);
    assert_eq!(
        a.localizer
            .guarded
            .guard
            .crossing
            .map(|c| (c.left_sample, c.right_sample)),
        Some((1, 2))
    );
    let held = c.pending_endpoint().unwrap();
    assert_eq!(held.midpoint_as_slice(), [1., 1.5, -1., 0.]);
    assert_eq!(held.endpoint_as_slice(), [1., 2., -1., 0.]);
    let fd = held.endpoint_descriptor();
    let md = held.midpoint_descriptor();
    let prev = c.current().descriptor();
    let br = c.last_bracket().unwrap();
    let ge = job.import_f64(&[1., 2., -1., 0.], &NO).unwrap().0;
    let p = plan(
        4,
        NativeMnaAdaptiveBeGuardV1 { threshold: 3., ..g },
        0.375,
        2,
    );
    let baseline = snapshot(&c);
    let pre = ctx.snapshot().unwrap();
    let c = fail_event(&job, &mut permit, &s, &ge, &left, &left, c, p, |e| {
        let EE::Event {
            error:
                DE::Lower {
                    error:
                        LErr::Acceptance {
                            error,
                            sample: None,
                        },
                },
        } = e
        else {
            panic!("{e:?}")
        };
        assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Bind);
        assert!(matches!(
            error.cause,
            NativeMnaInitialAcceptanceCauseV1::Input {
                operand: NativeMnaInitialAcceptanceOperandV1::RightProgram,
                code: NativeMnaInitialAcceptanceCodeV1::SameProgram,
                ..
            }
        ));
    });
    assert_eq!(snapshot(&c), baseline);
    assert_eq!(ctx.snapshot().unwrap().work_spent, pre.work_spent);
    ownership(pre, ctx.snapshot().unwrap());
    let c = fail_event(&job, &mut permit, &s, &ge, &left, &bad, c, p, |e| {
        let EE::Event {
            error:
                DE::Lower {
                    error:
                        LErr::Acceptance {
                            error,
                            sample: Some(_),
                        },
                },
        } = e
        else {
            panic!("{e:?}")
        };
        assert!(matches!(
            error.stage,
            NativeMnaInitialAcceptanceStageV1::Solve | NativeMnaInitialAcceptanceStageV1::Physical
        ));
        assert!(error.completed.initial_evaluation.is_some());
        assert!(matches!(
            error.cause,
            NativeMnaInitialAcceptanceCauseV1::Nonlinear(_)
                | NativeMnaInitialAcceptanceCauseV1::Physical(_)
        ));
    });
    assert_eq!(snapshot(&c), baseline);
    let after = ctx.snapshot().unwrap();
    assert!(after.work_spent > pre.work_spent);
    ownership(pre, after);
    let (c, r) = transition_ok(&job, &mut permit, &s, &ge, &left, &good, c, p);
    check_receipt(&r, &c, p);
    check_event(&r.event, br, fd, c.current().descriptor(), &left, &good);
    assert_eq!(c.current().as_slice(), ge.as_slice());
    let physical = r.event.event.acceptance.acceptance.physical.physical;
    assert_eq!(physical.capacitor_stored_j, 0.5);
    assert_eq!(physical.capacitor_absorbed_w, 0.);
    assert_eq!(physical.source_delivered_w, 5.);
    assert_eq!(physical.resistor_absorbed_w, 5.);
    check_consumed(after, ctx.snapshot().unwrap(), prev, md, fd);
}
