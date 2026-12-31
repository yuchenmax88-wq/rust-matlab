//! Independent pre-code consuming handoff V; exact discrete Fraction references.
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
type CS = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;
type EE = NativeMnaAdaptiveBeGuardEndpointEventErrorV1;
type DE = NativeMnaDrivenEventAcceptanceErrorV1;
type LErr = NativeMnaDrivenAcceptanceErrorV1;
type Stage = NativeMnaInitialAcceptanceStageV1;
type Operand = NativeMnaInitialAcceptanceOperandV1;
type CodeA = NativeMnaInitialAcceptanceCodeV1;
type Cause = NativeMnaInitialAcceptanceCauseV1;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
type Cursor<'j> = NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>;

fn snapshot(c: &Cursor<'_>) -> impl PartialEq + std::fmt::Debug + use<> {
    // All persistent actual metadata and all numerical raw bits, including
    // both held tokens rather than only their historical bracket receipt.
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
        c.pending_endpoint().map(|p| {
            (
                p.midpoint_descriptor(),
                bits(p.midpoint_as_slice()),
                p.endpoint_descriptor(),
                bits(p.endpoint_as_slice()),
            )
        }),
    )
}
fn no_leak(a: ResourceContextSnapshotV1, b: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.pending_bytes
        ),
        (
            b.committed_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.pending_bytes
        )
    );
}
fn lower_input(e: &LErr, stage: Stage, operand: Operand, code: CodeA) {
    let LErr::Acceptance {
        error,
        sample: None,
    } = e
    else {
        panic!("{e:?}")
    };
    assert_eq!(error.stage, stage);
    assert!(
        matches!(error.cause,Cause::Input{operand:a,code:b,..} if a==operand&&b==code),
        "{e:?}"
    );
}
fn powers(p: NativeMnaPhysicalReceiptV1, expect: [f64; 4]) {
    for (a, b) in [
        p.source_delivered_w,
        p.resistor_absorbed_w,
        p.inductor_absorbed_w,
        p.inductor_stored_j,
    ]
    .into_iter()
    .zip(expect)
    {
        near(a, b);
    }
    assert!(p.max_kcl_relative <= 64. * f64::EPSILON);
    assert!(p.max_storage_relative <= 64. * f64::EPSILON);
    assert!(p.max_voltage_source_relative <= 64. * f64::EPSILON);
    assert!(p.power_balance_w.abs() <= 64. * f64::EPSILON * expect[0]);
}

type Permit = NativeMnaAdaptiveBeGuardEndpointEventPermitV1;
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn reject_event<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    structure: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: Cursor<'j>,
    n: u64,
    cancel: &AtomicBool,
    check: impl FnOnce(&EE),
) -> Cursor<'j> {
    let (cursor, error) = job
        .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
            permit,
            structure,
            guess,
            old,
            right,
            cursor,
            gm(n),
            nonlinear(),
            cancel,
        )
        .unwrap_err();
    check(&error);
    cursor
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn accept_event<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    structure: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: Cursor<'j>,
    n: u64,
) -> (
    NativeMnaDrivenAcceptedStateV1<'j>,
    NativeMnaAdaptiveBeGuardEndpointEventReceiptV1,
) {
    job.accept_native_mna_adaptive_be_guard_endpoint_event_v1(
        permit,
        structure,
        guess,
        old,
        right,
        cursor,
        gm(n),
        nonlinear(),
        &NO,
    )
    .unwrap()
}
#[inline(never)]
fn initial_token<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    structure: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    n: u64,
) -> NativeMnaDrivenAcceptedStateV1<'j> {
    job.accept_native_mna_driven_initial_v1(
        permit.endpoint_mut().adaptive_mut().driven_mut(),
        structure,
        guess,
        program,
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
fn begin_endpoint<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    initial: NativeMnaDrivenAcceptedStateV1<'j>,
    policy: NativeMnaAdaptiveBeControllerPolicyV1,
    guard: NativeMnaAdaptiveBeGuardV1,
    lp: LP,
) -> Cursor<'j> {
    job.begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
        permit.endpoint_mut(),
        structure,
        program,
        initial,
        policy,
        guard,
        lp,
        &NO,
    )
    .unwrap()
    .0
}
#[inline(never)]
fn advance_endpoint<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    structure: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: &mut Cursor<'j>,
) -> NativeMnaAdaptiveBeGuardEndpointLocalizerAdvanceReceiptV1 {
    job.advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
        permit.endpoint_mut(),
        structure,
        program,
        cursor,
        &NO,
    )
    .unwrap()
}

#[test]
fn endpoint_event_consumes_actual_fine_and_restarts_explicitly() {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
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
    let tl = job.import_f64(&[0., 0.5], &NO).unwrap().0;
    let vl = job.import_f64(&[1., 5.], &NO).unwrap().0;
    let (left, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tl, &vl, &NO)
        .unwrap();
    let tr = job.import_f64(&[0., 0.25, 0.5], &NO).unwrap().0;
    let vr = job.import_f64(&[3., 3., 3.], &NO).unwrap().0;
    let (right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tr, &vr, &NO)
        .unwrap();
    let tx = job.import_f64(&[0.25, 0.5], &NO).unwrap().0;
    let vx = job.import_f64(&[3., 3.], &NO).unwrap().0;
    let (exterior, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tx, &vx, &NO)
        .unwrap();
    let other_shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let (foreign_shape, _) = job
        .bind_native_mna_drive_program_v1(&other_shape, &ord, &tr, &vr, &NO)
        .unwrap();
    let g0 = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let ge = job
        .import_f64(&[3., -135. / 32., 39. / 32.], &NO)
        .unwrap()
        .0;
    let gb = job
        .import_f64(&[3., -147. / 32., 51. / 32.], &NO)
        .unwrap()
        .0;
    let gf = job
        .import_f64(&[3., -159. / 32., 63. / 32.], &NO)
        .unwrap()
        .0;
    let initial = initial_token(&job, &mut permit, &s, &g0, &left, 3);
    drop(g0);
    let mut p = policy(3, 0.5, 1. / 64., 1. / 8., 0.5, 1.);
    p.max_total_attempts = 1;
    let mut c = begin_endpoint(
        &job,
        &mut permit,
        &s,
        &left,
        initial,
        p,
        guard(0, Direction::Rising, 2.),
        LP {
            time_tolerance: 1. / 16.,
            max_localization_attempts: 0,
        },
    );
    let rr = advance_endpoint(&job, &mut permit, &s, &left, &mut c);
    assert_eq!(c.status(), CS::EndpointReady);
    assert!(rr.retained.is_some());
    let hold = c.pending_endpoint().unwrap();
    state(hold.midpoint_as_slice(), &[1.5, -83. / 32., 35. / 32.]);
    state(hold.endpoint_as_slice(), &[2., -103. / 32., 39. / 32.]);
    assert_eq!(c.current().as_slice(), [1., -2., 1.]);
    let prior = c.current().descriptor();
    assert!(c.older().is_none());
    let md = hold.midpoint_descriptor();
    let fd = hold.endpoint_descriptor();
    let bracket = c.last_bracket().unwrap();
    assert_eq!(bracket.right.x_owner_id, fd.state.x_owner_id);
    let max_lineage = rr
        .localizer
        .guarded
        .controller
        .trial
        .unwrap()
        .steps
        .into_iter()
        .flatten()
        .map(|s| s.lineage_id)
        .max()
        .unwrap();
    assert_eq!(max_lineage, fd.state.lineage_id);
    let baseline = snapshot(&c);
    let before = ctx.snapshot().unwrap();
    let cancel = AtomicBool::new(true);
    c = reject_event(
        &job,
        &mut permit,
        &s,
        &ge,
        &left,
        &right,
        c,
        3,
        &cancel,
        |e| {
            assert!(matches!(e, EE::Preflight { .. }));
        },
    );
    assert_eq!(snapshot(&c), baseline);
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    c = reject_event(&job, &mut permit, &s, &ge, &right, &left, c, 3, &NO, |e| {
        assert!(matches!(e, EE::Preflight { .. }));
    });
    assert_eq!(snapshot(&c), baseline);
    c = reject_event(
        &job,
        &mut permit,
        &s,
        &ge,
        &left,
        &foreign_shape,
        c,
        3,
        &NO,
        |e| {
            assert!(matches!(
                e,
                EE::Event {
                    error: DE::RightProgram { .. }
                }
            ));
        },
    );
    assert_eq!(snapshot(&c), baseline);
    c = reject_event(&job, &mut permit, &s, &ge, &left, &left, c, 3, &NO, |e| {
        let EE::Event {
            error: DE::Lower { error },
        } = e
        else {
            panic!("{e:?}")
        };
        lower_input(
            error,
            Stage::Bind,
            Operand::RightProgram,
            CodeA::SameProgram,
        );
    });
    assert_eq!(snapshot(&c), baseline);
    assert_eq!(ctx.snapshot().unwrap().work_spent, before.work_spent);
    no_leak(before, ctx.snapshot().unwrap());
    // Actual right lookup refusal; no synthetic wrapper-only contradiction.
    c = reject_event(
        &job,
        &mut permit,
        &s,
        &ge,
        &left,
        &exterior,
        c,
        3,
        &NO,
        |e| {
            assert!(matches!(
                e,
                EE::Event {
                    error: DE::Lower {
                        error: LErr::Sample { .. }
                    }
                }
            ));
        },
    );
    assert_eq!(snapshot(&c), baseline);
    let pre = ctx.snapshot().unwrap();
    assert!(pre.work_spent > before.work_spent);
    no_leak(before, pre);
    // Successful consuming handoff releases the actual rolling and two pending
    // owners. Adequate Event guess is separately caller-owned, not one of them.
    let (ev, r) = accept_event(&job, &mut permit, &s, &ge, &left, &right, c, 3);
    assert_eq!(r.bracket, bracket);
    let d = ev.descriptor();
    let ar = r.event.acceptance.acceptance;
    assert_eq!(r.event.previous_program, left.descriptor());
    assert_eq!(r.event.acceptance.program, right.descriptor());
    assert_eq!(d.program, right.descriptor());
    assert_eq!(d.state, ar.state);
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(d.state.predecessor_lineage_id, Some(fd.state.lineage_id));
    assert_eq!(d.state.lineage_id, max_lineage + 1);
    assert_eq!(d.state.step_index, fd.state.step_index + 1);
    assert_eq!(d.state.time_bits, fd.state.time_bits);
    assert_eq!(d.state.time_bits, (1f64 / 8.).to_bits());
    assert_eq!(d.state.h_bits, None);
    assert_eq!(d.state.x_owner_id, ge.owner_id());
    assert_eq!(ev.as_slice(), ge.as_slice());
    assert_eq!(
        ar.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(
        ar.initial_evaluation.descriptor.history_owner_ids,
        [Some(fd.state.x_owner_id), None]
    );
    assert_eq!(
        ar.physical.history_owner_ids,
        [Some(fd.state.x_owner_id), None]
    );
    assert_eq!(
        ar.physical.distinct_history_bytes,
        u128::from(fd.state.capacity_bytes)
    );
    assert_eq!(ar.initial_evaluation.descriptor.discretization, None);
    assert_eq!(ar.initial_evaluation.coefficient_work, None);
    assert_eq!(ar.physical.descriptor, ar.nonlinear.final_eval_descriptor);
    assert_eq!(ar.physical.physical.energy, None);
    powers(
        ar.physical.physical,
        [405. / 32., 9., 117. / 32., 1521. / 2048.],
    );
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.event.acceptance.sample else {
        panic!("actual right interpolation required")
    };
    assert_eq!(sample.descriptor.target_time_bits, fd.state.time_bits);
    assert_eq!(sample.descriptor.program, right.descriptor());
    assert_eq!(
        (
            sample.descriptor.lower_knot_index,
            sample.descriptor.upper_knot_index
        ),
        (0, 1)
    );
    assert_eq!(sample.initialized_values, 1);
    let post = ctx.snapshot().unwrap();
    assert_eq!(
        pre.committed_bytes - post.committed_bytes,
        prior.state.capacity_bytes + md.state.capacity_bytes + fd.state.capacity_bytes
    );
    assert_eq!(pre.live_owners - post.live_owners, 3);
    assert_eq!(pre.live_pin_slots - post.live_pin_slots, 3);
    assert_eq!(pre.live_reservations, post.live_reservations);

    restart(&job, &mut permit, &s, &ge, &gb, &gf, &left, &right, &ev);
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn reject_be<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    ev: &NativeMnaDrivenAcceptedStateV1<'j>,
    time: f64,
    stage: Stage,
    operand: Operand,
    code: CodeA,
) {
    let err = job
        .accept_native_mna_driven_be_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            s,
            guess,
            program,
            ev,
            time,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap_err();
    lower_input(&err, stage, operand, code);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn reject_bdf2<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    ev: &NativeMnaDrivenAcceptedStateV1<'j>,
    older: &NativeMnaDrivenAcceptedStateV1<'j>,
) {
    let err = job
        .accept_native_mna_driven_bdf2_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            s,
            guess,
            program,
            ev,
            older,
            0.25,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap_err();
    lower_input(
        &err,
        Stage::Bind,
        Operand::PreviousState,
        CodeA::InvalidHistoryPhase,
    );
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn restart<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    ge: &PinnedF64V1<'j>,
    gb: &PinnedF64V1<'j>,
    gf: &PinnedF64V1<'j>,
    left: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    ev: &NativeMnaDrivenAcceptedStateV1<'j>,
) {
    let d = ev.descriptor();
    // Explicit restart on the same underlying permit. A separate genuine
    // right-program Initial token tests immediate BDF2 phase priority.
    let older_guess = job.import_f64(&[3., -4., 1.], &NO).unwrap().0;
    let older = initial_token(job, permit, s, &older_guess, right, 3);
    reject_bdf2(job, permit, s, gf, right, ev, &older);
    reject_be(
        job,
        permit,
        s,
        ge,
        right,
        ev,
        0.125,
        Stage::ValidateTime,
        Operand::TargetTime,
        CodeA::NonIncreasingTime,
    );
    reject_be(
        job,
        permit,
        s,
        gb,
        left,
        ev,
        0.25,
        Stage::Bind,
        Operand::PreviousState,
        CodeA::WrongSource,
    );
    let (be, br) = job
        .accept_native_mna_driven_be_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            s,
            gb,
            right,
            ev,
            0.25,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    assert_eq!(be.as_slice(), gb.as_slice());
    assert_eq!(
        be.descriptor().state.lineage_id,
        older.descriptor().state.lineage_id + 1
    );
    assert_eq!(
        be.descriptor().state.predecessor_lineage_id,
        Some(d.state.lineage_id)
    );
    assert_eq!(
        br.acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [Some(ev.values().owner_id()), None]
    );
    powers(
        br.acceptance.physical.physical,
        [441. / 32., 9., 153. / 32., 2601. / 2048.],
    );
    let (bdf, bfr) = job
        .accept_native_mna_driven_bdf2_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            s,
            gf,
            right,
            &be,
            ev,
            0.375,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    assert_eq!(bdf.as_slice(), gf.as_slice());
    assert_eq!(
        (bfr.previous_lineage_id, bfr.older_lineage_id),
        (be.descriptor().state.lineage_id, d.state.lineage_id)
    );
    assert_eq!(
        bfr.acceptance
            .acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [Some(be.values().owner_id()), Some(ev.values().owner_id())]
    );
    powers(
        bfr.acceptance.acceptance.physical.physical,
        [477. / 32., 9., 189. / 32., 3969. / 2048.],
    );
}

#[test]
fn endpoint_event_genuine_conflict_and_good_retry() {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    // Parallel V/C/R on a; a separate b resistive driven guard. Both
    // constraints exact during left trajectory. Only scalar b changes.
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
    let ge = job.import_f64(&[1., 2., -1., 0.], &NO).unwrap().0;
    let initial = initial_token(&job, &mut permit, &s, &g0, &left, 4);
    let g = NativeMnaAdaptiveBeGuardV1 {
        index: 1,
        unit: Unit::Voltage,
        direction: Direction::Rising,
        threshold: 2.,
    };
    let mut c = begin_endpoint(
        &job,
        &mut permit,
        &s,
        &left,
        initial,
        policy(4, 0.5, 1. / 64., 1. / 8., 0.5, 1.),
        g,
        LP {
            time_tolerance: 1. / 16.,
            max_localization_attempts: 0,
        },
    );
    let r = advance_endpoint(&job, &mut permit, &s, &left, &mut c);
    assert_eq!(c.status(), CS::EndpointReady);
    let hold = c.pending_endpoint().unwrap();
    assert_eq!(hold.midpoint_as_slice(), [1., 1.5, -1., 0.]);
    assert_eq!(hold.endpoint_as_slice(), [1., 2., -1., 0.]);
    let fd = hold.endpoint_descriptor();
    let b = c.last_bracket().unwrap();
    let trial = r.localizer.guarded.controller.trial.unwrap();
    let max_lineage = trial
        .steps
        .into_iter()
        .flatten()
        .map(|s| s.lineage_id)
        .max()
        .unwrap();
    assert_eq!(max_lineage, fd.state.lineage_id);
    let baseline = snapshot(&c);
    let pre = ctx.snapshot().unwrap();
    let c = reject_event(&job, &mut permit, &s, &ge, &left, &bad, c, 4, &NO, |e| {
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
        assert!(
            matches!(error.stage, Stage::Solve | Stage::Physical),
            "{error:?}"
        );
        assert!(error.completed.initial_evaluation.is_some());
        assert!(matches!(
            error.cause,
            Cause::Nonlinear(_) | Cause::Physical(_)
        ));
    });
    assert_eq!(snapshot(&c), baseline);
    let post = ctx.snapshot().unwrap();
    assert!(post.work_spent > pre.work_spent);
    no_leak(pre, post);
    // Different genuine right generation, physically compatible C voltage.
    let (ev, r) = accept_event(&job, &mut permit, &s, &ge, &left, &good, c, 4);
    assert_eq!(r.bracket, b);
    assert_eq!(ev.as_slice(), ge.as_slice());
    assert_eq!(ev.descriptor().state.lineage_id, max_lineage + 1);
    assert_eq!(
        ev.descriptor().state.predecessor_lineage_id,
        Some(fd.state.lineage_id)
    );
    assert_eq!(ev.descriptor().state.time_bits, fd.state.time_bits);
    let a = r.event.acceptance.acceptance;
    assert_eq!(
        a.physical.history_owner_ids,
        [Some(fd.state.x_owner_id), None]
    );
    assert_eq!(a.physical.physical.energy, None);
    assert_eq!(a.physical.physical.capacitor_stored_j, 0.5);
    assert_eq!(a.physical.physical.source_delivered_w, 5.);
    assert_eq!(a.physical.physical.resistor_absorbed_w, 5.);
    assert_eq!(a.physical.physical.capacitor_absorbed_w, 0.);
}

#[test]
fn endpoint_event_no_ready_even_with_historical_bracket() {
    for scenario in 0..3 {
        let l = caps();
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_event_context_v1(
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
        let (left, _) = job
            .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vl, &NO)
            .unwrap();
        let (right, _) = job
            .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vr, &NO)
            .unwrap();
        let g0 = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
        let initial = initial_token(&job, &mut permit, &s, &g0, &left, 3);
        let (h, g, limit, expected) = match scenario {
            0 => (0.125, guard(0, Direction::Rising, 1.5), 1, CS::Ready),
            1 => (
                0.125,
                guard(0, Direction::Rising, 1.5),
                0,
                CS::Stopped(Code::LocalizationLimit),
            ),
            _ => (
                0.5,
                guard(2, Direction::Rising, 27. / 16.),
                1,
                CS::RefinedIntervalClear,
            ),
        };
        let mut c = begin_endpoint(
            &job,
            &mut permit,
            &s,
            &left,
            initial,
            policy(3, 0.5, 1. / 64., h, 0.5, 1.),
            g,
            LP {
                time_tolerance: if scenario == 2 { 0.25 } else { 0.0625 },
                max_localization_attempts: limit,
            },
        );
        for _ in 0..if scenario == 2 { 2 } else { 1 } {
            let r = advance_endpoint(&job, &mut permit, &s, &left, &mut c);
            assert!(r.retained.is_none());
        }
        assert_eq!(c.status(), expected);
        assert!(c.last_bracket().is_some());
        assert!(c.pending_endpoint().is_none());
        let baseline = snapshot(&c);
        let pre = ctx.snapshot().unwrap();
        // Old program auth applies before ineligible status.
        let c = reject_event(&job, &mut permit, &s, &g0, &right, &left, c, 3, &NO, |e| {
            assert!(matches!(e, EE::Preflight { .. }));
        });
        assert_eq!(snapshot(&c), baseline);
        let c = reject_event(&job, &mut permit, &s, &g0, &left, &right, c, 3, &NO, |e| {
            assert!(matches!(e,EE::NotEndpointReady{status} if *status==expected));
        });
        assert_eq!(snapshot(&c), baseline);
        let after = ctx.snapshot().unwrap();
        assert_eq!(pre.work_spent, after.work_spent);
        no_leak(pre, after);
    }
}
