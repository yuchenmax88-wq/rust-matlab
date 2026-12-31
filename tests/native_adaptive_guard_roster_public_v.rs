//! N4d2 independent pre-code explicit ordered-roster V.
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
type Permit = NativeMnaAdaptiveBeGuardTransitionRosterPermitV1;
type Plan = NativeMnaAdaptiveBeGuardTransitionPlanV1;
type Program<'a, 'j> = NativeMnaDriveProgramV1<'a, 'j>;
type Row<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterRowV1<'a, 'j>;
type Roster<'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterV1<'a, 'j>;
type Runner<'r, 'a, 'j> = NativeMnaAdaptiveBeGuardTransitionRosterCursorV1<'r, 'a, 'j>;
type Cursor<'j> = NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>;
type Receipt = NativeMnaAdaptiveBeGuardTransitionRosterStepReceiptV1;
type Error = NativeMnaAdaptiveBeGuardTransitionRosterStepErrorV1;
type SC = NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1;
type RC = NativeMnaAdaptiveBeGuardTransitionRosterCodeV1;
type RS = NativeMnaAdaptiveBeGuardTransitionRosterStatusV1;
type ES = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;
type Outcome = NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1;
type Owned<'j> = NativeMnaAdaptiveBeGuardTransitionRosterOwnedPhaseV1<'j>;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
fn plan(n: u64, g: NativeMnaAdaptiveBeGuardV1, end: f64, max: u64) -> Plan {
    let mut p = policy(n, end, 1. / 64., 1. / 8., 1. / 8., 1.);
    p.max_total_attempts = max;
    Plan {
        event_gmres: gm(n),
        event_nonlinear: nonlinear(),
        restart_policy: p,
        restart_guard: g,
        restart_localization_policy: LP {
            time_tolerance: 1. / 16.,
            max_localization_attempts: 0,
        },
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
fn initial_cursor<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    left: &Program<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    p: Plan,
) -> Cursor<'j> {
    let (init, _) = job
        .accept_native_mna_driven_initial_v1(
            permit
                .transition_mut()
                .endpoint_event_mut()
                .endpoint_mut()
                .adaptive_mut()
                .driven_mut(),
            s,
            guess,
            left,
            0.,
            p.event_gmres,
            p.event_nonlinear,
            &NO,
        )
        .unwrap();
    let (c, _) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.transition_mut().endpoint_event_mut().endpoint_mut(),
            s,
            left,
            init,
            p.restart_policy,
            p.restart_guard,
            p.restart_localization_policy,
            &NO,
        )
        .unwrap();
    c
}
#[inline(never)]
fn bind<'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &Permit,
    s: &'a NativeMnaStructureV1<'j>,
    left: &'a Program<'a, 'j>,
    rows: &'a [Row<'a, 'j>],
) -> Roster<'a, 'j> {
    let pre = ctx.snapshot().unwrap();
    let (r, b) = job
        .bind_native_mna_adaptive_be_guard_transition_roster_v1(permit, s, left, rows, &NO)
        .unwrap();
    let d = r.descriptor();
    assert_eq!(d, b.descriptor);
    assert_eq!(d.initial_program, left.descriptor());
    assert_eq!(d.row_count, rows.len() as u64);
    assert_eq!(
        d.borrowed_row_bytes,
        rows.len() as u128 * std::mem::size_of::<Row<'a, 'j>>() as u128
    );
    assert_eq!(b.metadata.authorized, 64);
    if rows.is_empty() {
        assert_eq!(b.scan, None);
    } else {
        let w = b.scan.unwrap();
        assert_eq!(w.authorized, rows.len() as u128 * 64);
        assert_eq!(w.actions, rows.len() as u128);
    }
    let post = ctx.snapshot().unwrap();
    assert_eq!(
        post.work_spent - pre.work_spent,
        64 + rows.len() as u128 * 64
    );
    ownership(pre, post);
    r
}
#[inline(never)]
fn begin<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &Permit,
    r: &'r Roster<'a, 'j>,
    c: Cursor<'j>,
) -> Runner<'r, 'a, 'j> {
    let old = snapshot(&c);
    let pre = ctx.snapshot().unwrap();
    let run = job
        .begin_native_mna_adaptive_be_guard_transition_roster_v1(permit, r, c, &NO)
        .unwrap();
    assert_eq!(run.next_ordinal(), 0);
    assert_eq!(run.roster_descriptor(), r.descriptor());
    assert_eq!(run.active_program(), r.descriptor().initial_program);
    assert_eq!(snapshot(run.segment_cursor().unwrap()), old);
    let post = ctx.snapshot().unwrap();
    assert_eq!(post.work_spent, pre.work_spent);
    ownership(pre, post);
    run
}
#[inline(never)]
fn step<'r, 'a, 'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    guess: Option<&PinnedF64V1<'j>>,
) -> (Runner<'r, 'a, 'j>, Receipt) {
    match job.step_native_mna_adaptive_be_guard_transition_roster_v1(permit, run, guess, &NO) {
        Ok(v) => v,
        Err((_, e)) => panic!("{e:?}"),
    }
}
#[inline(never)]
fn failed_step<'r, 'a, 'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    guess: Option<&PinnedF64V1<'j>>,
    check: impl FnOnce(&Error),
) -> Runner<'r, 'a, 'j> {
    let (run, e) = job
        .step_native_mna_adaptive_be_guard_transition_roster_v1(permit, run, guess, &NO)
        .err()
        .unwrap_or_else(|| panic!("actual step refusal"));
    check(&e);
    run
}
#[inline(never)]
fn bad_guess<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    guess: Option<&PinnedF64V1<'j>>,
    code: RC,
) -> Runner<'r, 'a, 'j> {
    let status = run.status();
    let ordinal = run.next_ordinal();
    let old = run.segment_cursor().map(snapshot);
    let pending = run.pending_restart().map(|p| {
        (
            p.event_descriptor(),
            *p.event_receipt(),
            p.plan(),
            p.event_as_slice()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
        )
    });
    let pre = ctx.snapshot().unwrap();
    let run = failed_step(job, permit, run, guess, |e| {
        assert_eq!(e.ordinal, ordinal);
        assert_eq!(e.status, status);
        assert!(e.selection.is_none() && e.active_selection_work.is_none());
        assert!(matches!(e.cause,SC::Input{code:c} if c==code));
    });
    assert_eq!(run.status(), status);
    assert_eq!(run.next_ordinal(), ordinal);
    assert_eq!(run.segment_cursor().map(snapshot), old);
    assert_eq!(
        run.pending_restart().map(|p| (
            p.event_descriptor(),
            *p.event_receipt(),
            p.plan(),
            p.event_as_slice()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>()
        )),
        pending
    );
    let post = ctx.snapshot().unwrap();
    assert_eq!(pre.work_spent, post.work_spent);
    ownership(pre, post);
    run
}
#[inline(never)]
fn terminal<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
) -> Runner<'r, 'a, 'j> {
    let pre = ctx.snapshot().unwrap();
    let n = run.next_ordinal();
    let status = run.status();
    let old = snapshot(run.segment_cursor().unwrap());
    let (run, r) = step(job, permit, run, None);
    assert_eq!((r.ordinal_before, r.ordinal_after), (n, n));
    assert_eq!(r.status, status);
    assert_eq!(run.status(), status);
    assert!(r.selection.is_none() && matches!(r.outcome, Outcome::Terminal));
    assert_eq!(snapshot(run.segment_cursor().unwrap()), old);
    let post = ctx.snapshot().unwrap();
    assert_eq!(pre.work_spent, post.work_spent);
    ownership(pre, post);
    run
}
fn powers(p: NativeMnaPhysicalReceiptV1, v: f64, i: f64) {
    near(p.source_delivered_w, v * (v + i));
    near(p.resistor_absorbed_w, v * v);
    near(p.inductor_absorbed_w, v * i);
    near(p.inductor_stored_j, i * i / 2.);
    assert!(
        p.max_storage_relative <= 64. * f64::EPSILON && p.max_kcl_relative <= 64. * f64::EPSILON
    );
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn check_transition(
    run: &Runner<'_, '_, '_>,
    r: Receipt,
    n: u64,
    expected_status: RS,
    fine: Desc,
    old: NativeMnaDriveProgramDescriptorV1,
    right: NativeMnaDriveProgramDescriptorV1,
    plan: Plan,
    v: f64,
    i: f64,
) {
    assert_eq!((r.ordinal_before, r.ordinal_after), (n, n + 1));
    assert_eq!(run.next_ordinal(), n + 1);
    assert_eq!(r.status, expected_status);
    assert_eq!(run.status(), expected_status);
    assert_eq!(r.selection.unwrap().authorized, 64);
    let Outcome::Transition { receipt } = r.outcome else {
        panic!("one actual transition")
    };
    assert_eq!(receipt.plan, plan);
    assert_eq!(
        (
            receipt.restart.validation.authorized,
            receipt.restart.guarded.guard_validation.authorized,
            receipt.restart.guarded.start.authorized
        ),
        (64, 64, 128)
    );
    assert_eq!(
        receipt.event.bracket.right.x_owner_id,
        fine.state.x_owner_id
    );
    assert_eq!(receipt.event.event.previous_program, old);
    assert_eq!(receipt.event.event.acceptance.program, right);
    assert_eq!(run.active_program(), right);
    let c = run.segment_cursor().unwrap();
    assert_eq!(c.status(), ES::Ready);
    assert!(c.older().is_none() && c.pending_endpoint().is_none() && c.last_bracket().is_none());
    let k = c.counters();
    assert_eq!(
        (k.issued, k.completed, k.accepted, k.rejected),
        (0, 0, 0, 0)
    );
    let d = c.current().descriptor();
    let a = receipt.event.event.acceptance.acceptance;
    assert_eq!(d.program, right);
    assert_eq!(d.state, a.state);
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(d.state.time_bits, fine.state.time_bits);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(d.state.lineage_id, fine.state.lineage_id + 1);
    assert_eq!(d.state.predecessor_lineage_id, Some(fine.state.lineage_id));
    assert_eq!(d.state.step_index, fine.state.step_index + 1);
    assert_eq!(
        a.initial_evaluation.descriptor.history_owner_ids,
        [Some(fine.state.x_owner_id), None]
    );
    assert_eq!(
        a.physical.history_owner_ids,
        [Some(fine.state.x_owner_id), None]
    );
    assert_eq!(a.initial_evaluation.coefficient_work, None);
    assert_eq!(a.physical.physical.energy, None);
    state(c.current().as_slice(), &[v, -v - i, i]);
    powers(a.physical.physical, v, i);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn check_segment(
    run: &Runner<'_, '_, '_>,
    r: Receipt,
    n: u64,
    prior: Desc,
    vm: f64,
    im: f64,
    vf: f64,
    ifl: f64,
    expected: RS,
) {
    assert_eq!((r.ordinal_before, r.ordinal_after), (n, n));
    assert_eq!(run.next_ordinal(), n);
    assert_eq!(r.status, expected);
    assert_eq!(run.status(), expected);
    assert!(r.selection.is_none());
    let Outcome::Segment { receipt } = r.outcome else {
        panic!("one actual segment")
    };
    let t = receipt.localizer.guarded.controller.trial.unwrap();
    assert!(t.publication.is_some() && t.comparison.is_some());
    let ss = t.steps.map(Option::unwrap);
    assert_eq!(
        (
            ss[0].predecessor_lineage_id,
            ss[1].predecessor_lineage_id,
            ss[2].predecessor_lineage_id
        ),
        (
            prior.state.lineage_id,
            prior.state.lineage_id,
            ss[1].lineage_id
        )
    );
    assert_eq!(
        (ss[0].lineage_id, ss[1].lineage_id, ss[2].lineage_id),
        (
            prior.state.lineage_id + 1,
            prior.state.lineage_id + 2,
            prior.state.lineage_id + 3
        )
    );
    powers(ss[1].physical, vm, im);
    powers(ss[2].physical, vf, ifl);
    let mtime = f64::from_bits(prior.state.time_bits) + 1. / 16.;
    let ftime = f64::from_bits(prior.state.time_bits) + 1. / 8.;
    assert_eq!(
        (ss[1].time_bits, ss[2].time_bits),
        (mtime.to_bits(), ftime.to_bits())
    );
    let c = run.segment_cursor().unwrap();
    if expected == RS::EndpointReady {
        assert_eq!(
            receipt
                .localizer
                .guarded
                .guard
                .crossing
                .map(|g| (g.left_sample, g.right_sample)),
            Some((1, 2))
        );
        let held = c.pending_endpoint().unwrap();
        assert_eq!(c.current().descriptor(), prior);
        state(held.midpoint_as_slice(), &[vm, -vm - im, im]);
        state(held.endpoint_as_slice(), &[vf, -vf - ifl, ifl]);
        assert_eq!(
            (
                held.midpoint_descriptor().state.x_owner_id,
                held.endpoint_descriptor().state.x_owner_id
            ),
            (ss[1].x_owner_id, ss[2].x_owner_id)
        );
        let rr = receipt.retained.unwrap();
        assert_eq!(
            (rr.midpoint_lineage_id, rr.endpoint_lineage_id),
            (ss[1].lineage_id, ss[2].lineage_id)
        );
    } else {
        assert_eq!(
            receipt.localizer.guarded.controller.outcome,
            Some(NativeMnaAdaptiveBeControllerOutcomeV1::Accepted)
        );
        assert!(receipt.retained.is_none() && c.pending_endpoint().is_none());
        state(c.older().unwrap().as_slice(), &[vm, -vm - im, im]);
        state(c.current().as_slice(), &[vf, -vf - ifl, ifl]);
        assert_eq!(
            (
                c.older().unwrap().descriptor().state.x_owner_id,
                c.current().descriptor().state.x_owner_id
            ),
            (ss[1].x_owner_id, ss[2].x_owner_id)
        );
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Two,
    Three,
    Equal,
    Empty,
    Finished,
    Unresolved,
    Invalid,
}
#[inline(never)]
fn sequence(case: Case) {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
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
    let v0 = job.import_f64(&[1., 5.], &NO).unwrap().0;
    let v1 = job.import_f64(&[3., 3.], &NO).unwrap().0;
    let v2 = job.import_f64(&[4., 4.], &NO).unwrap().0;
    let v3 = job.import_f64(&[5., 5.], &NO).unwrap().0;
    let ve = job.import_f64(&[3., 3.], &NO).unwrap().0;
    let (left, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &v0, &NO)
        .unwrap();
    let (p1, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &v1, &NO)
        .unwrap();
    let (p2, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &v2, &NO)
        .unwrap();
    let (p3, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &v3, &NO)
        .unwrap();
    let (equal, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &ve, &NO)
        .unwrap();
    let g0 = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let g1 = job
        .import_f64(&[3., -135. / 32., 39. / 32.], &NO)
        .unwrap()
        .0;
    let g2 = job
        .import_f64(
            &if case == Case::Equal {
                [3., -147. / 32., 51. / 32.]
            } else {
                [4., -179. / 32., 51. / 32.]
            },
            &NO,
        )
        .unwrap()
        .0;
    let g3 = job
        .import_f64(&[5., -227. / 32., 67. / 32.], &NO)
        .unwrap()
        .0;
    let p0 = plan(
        3,
        guard(
            0,
            Direction::Rising,
            if case == Case::Unresolved { 1.5 } else { 2. },
        ),
        0.5,
        if case == Case::Unresolved { 2 } else { 1 },
    );
    let row1 = plan(
        3,
        guard(
            2,
            Direction::Rising,
            if case == Case::Finished { 3. } else { 1.5 },
        ),
        if case == Case::Invalid {
            1. / 8.
        } else if case == Case::Finished {
            0.25
        } else {
            0.375
        },
        1,
    );
    let row2 = plan(
        3,
        guard(
            2,
            Direction::Rising,
            if case == Case::Three { 2. } else { 3. },
        ),
        0.5,
        1,
    );
    let row3 = plan(3, guard(2, Direction::Rising, 4.), 0.5, 1);
    let r2 = if case == Case::Equal { &equal } else { &p2 };
    let rows = [
        Row {
            right_program: &p1,
            plan: row1,
        },
        Row {
            right_program: r2,
            plan: row2,
        },
        Row {
            right_program: &p3,
            plan: row3,
        },
    ];
    let n = if case == Case::Empty {
        0
    } else if case == Case::Three {
        3
    } else {
        2
    };
    if case == Case::Equal {
        same_adjacent(&ctx, &job, &permit, &s, &left, &p1, row1);
    }
    let roster = bind(&ctx, &job, &permit, &s, &left, &rows[..n]);
    let c = initial_cursor(&job, &mut permit, &s, &left, &g0, p0);
    drop(g0);
    let original = c.current().descriptor();
    let run = begin(&ctx, &job, &permit, &roster, c);
    let Some(run) = sequence_first(
        &ctx,
        &job,
        &mut permit,
        run,
        case,
        n,
        original,
        &g1,
        &left,
        &p1,
        row1,
    ) else {
        return;
    };
    let Some(run) = sequence_second(&ctx, &job, &mut permit, run, case, n, &g2, &p1, r2, row2)
    else {
        return;
    };
    let e2 = run.segment_cursor().unwrap().current().descriptor();
    sequence_third(&ctx, &job, &mut permit, run, &g3, &p2, &p3, row3, e2);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn sequence_first<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    case: Case,
    n: usize,
    original: Desc,
    g1: &PinnedF64V1<'j>,
    left: &Program<'a, 'j>,
    p1: &Program<'a, 'j>,
    row1: Plan,
) -> Option<Runner<'r, 'a, 'j>> {
    if n == 0 {
        assert_eq!(run.status(), RS::Complete);
        let run = terminal(ctx, job, permit, run);
        let (n, p) = run.into_parts();
        let Owned::Segment { cursor } = p else {
            panic!("actual initial cursor")
        };
        assert_eq!(n, 0);
        assert_eq!(cursor.current().descriptor(), original);
        assert_eq!(cursor.status(), ES::Ready);
        return None;
    }
    assert_eq!(run.status(), RS::SegmentReady);
    let run = bad_guess(ctx, job, permit, run, Some(g1), RC::UnexpectedGuess);
    let (run, r) = step(job, permit, run, None);
    if case == Case::Unresolved {
        assert_eq!((r.ordinal_before, r.ordinal_after), (0, 0));
        assert!(r.selection.is_none());
        assert_eq!(
            run.status(),
            RS::Stopped(ES::Stopped(Code::LocalizationLimit))
        );
        assert_eq!(
            run.segment_cursor().unwrap().current().descriptor(),
            original
        );
        let run = terminal(ctx, job, permit, run);
        assert_eq!(run.next_ordinal(), 0);
        return None;
    }
    check_segment(
        &run,
        r,
        0,
        original,
        1.5,
        35. / 32.,
        2.,
        39. / 32.,
        RS::EndpointReady,
    );
    let run = bad_guess(ctx, job, permit, run, None, RC::GuessRequired);
    let fine = run
        .segment_cursor()
        .unwrap()
        .pending_endpoint()
        .unwrap()
        .endpoint_descriptor();
    if case == Case::Invalid {
        invalid_flow(ctx, job, permit, run, g1, fine, row1, p1.descriptor());
        return None;
    }
    let (run, r) = step(job, permit, run, Some(g1));
    check_transition(
        &run,
        r,
        0,
        RS::SegmentReady,
        fine,
        left.descriptor(),
        p1.descriptor(),
        row1,
        3.,
        39. / 32.,
    );
    Some(run)
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn sequence_second<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    case: Case,
    n: usize,
    g2: &PinnedF64V1<'j>,
    p1: &Program<'a, 'j>,
    r2: &Program<'a, 'j>,
    row2: Plan,
) -> Option<Runner<'r, 'a, 'j>> {
    let e1 = run.segment_cursor().unwrap().current().descriptor();
    let (run, r) = step(job, permit, run, None);
    if case == Case::Finished {
        check_segment(
            &run,
            r,
            1,
            e1,
            3.,
            45. / 32.,
            3.,
            51. / 32.,
            RS::Stopped(ES::Finished),
        );
        let run = terminal(ctx, job, permit, run);
        assert_eq!(run.next_ordinal(), 1);
        assert_eq!(run.active_program(), p1.descriptor());
        return None;
    }
    check_segment(
        &run,
        r,
        1,
        e1,
        3.,
        45. / 32.,
        3.,
        51. / 32.,
        RS::EndpointReady,
    );
    let fine = run
        .segment_cursor()
        .unwrap()
        .pending_endpoint()
        .unwrap()
        .endpoint_descriptor();
    let (run, r) = step(job, permit, run, Some(g2));
    check_transition(
        &run,
        r,
        1,
        if n == 2 {
            RS::Complete
        } else {
            RS::SegmentReady
        },
        fine,
        p1.descriptor(),
        r2.descriptor(),
        row2,
        if case == Case::Equal { 3. } else { 4. },
        51. / 32.,
    );
    let e2 = run.segment_cursor().unwrap().current().descriptor();
    if n == 2 {
        let run = terminal(ctx, job, permit, run);
        let (n, p) = run.into_parts();
        let Owned::Segment { cursor } = p else {
            panic!("actual final fresh cursor")
        };
        assert_eq!(n, 2);
        assert_eq!(cursor.current().descriptor(), e2);
        assert_eq!(e2.state.time_bits, 0.25f64.to_bits());
        assert_eq!(cursor.status(), ES::Ready);
        return None;
    }
    Some(run)
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn sequence_third<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    g3: &PinnedF64V1<'j>,
    p2: &Program<'a, 'j>,
    p3: &Program<'a, 'j>,
    row3: Plan,
    e2: Desc,
) {
    let (run, r) = step(job, permit, run, None);
    check_segment(
        &run,
        r,
        2,
        e2,
        4.,
        59. / 32.,
        4.,
        67. / 32.,
        RS::EndpointReady,
    );
    let fine = run
        .segment_cursor()
        .unwrap()
        .pending_endpoint()
        .unwrap()
        .endpoint_descriptor();
    let (run, r) = step(job, permit, run, Some(g3));
    check_transition(
        &run,
        r,
        2,
        RS::Complete,
        fine,
        p2.descriptor(),
        p3.descriptor(),
        row3,
        5.,
        67. / 32.,
    );
    let d = run.segment_cursor().unwrap().current().descriptor();
    let run = terminal(ctx, job, permit, run);
    let (n, p) = run.into_parts();
    let Owned::Segment { cursor } = p else {
        panic!("actual final fresh cursor")
    };
    assert_eq!(n, 3);
    assert_eq!(d.state.time_bits, 0.375f64.to_bits());
    assert_eq!(cursor.current().descriptor(), d);
    assert_eq!(cursor.status(), ES::Ready);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn invalid_flow<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    guess: &PinnedF64V1<'j>,
    fine: Desc,
    p: Plan,
    right: NativeMnaDriveProgramDescriptorV1,
) {
    let before = ctx.snapshot().unwrap();
    let run = failed_step(job, permit, run, Some(guess), |e| {
        assert_eq!(e.ordinal, 0);
        assert_eq!(e.status, RS::RestartPending);
        assert_eq!(e.selection.unwrap().authorized, 64);
        let SC::Restart { error } = &e.cause else {
            panic!("{e:?}")
        };
        assert_eq!(
            error.guarded.controller.stage,
            NativeMnaAdaptiveBeControllerStageV1::Start
        );
    });
    assert_eq!(run.next_ordinal(), 0);
    assert_eq!(run.status(), RS::RestartPending);
    assert_eq!(run.active_program(), right);
    assert!(run.segment_cursor().is_none());
    let pending = run.pending_restart().unwrap();
    assert_eq!(pending.plan(), p);
    assert_eq!(pending.right_program(), right);
    let d = pending.event_descriptor();
    let b = *pending.event_receipt();
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(d.state.lineage_id, fine.state.lineage_id + 1);
    assert_eq!(d.state.predecessor_lineage_id, Some(fine.state.lineage_id));
    assert_eq!(d.state.time_bits, fine.state.time_bits);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(pending.event_as_slice(), guess.as_slice());
    assert_eq!(pending.event_values().owner_id(), guess.owner_id());
    powers(
        b.event.acceptance.acceptance.physical.physical,
        3.,
        39. / 32.,
    );
    let after = ctx.snapshot().unwrap();
    assert_eq!(before.live_owners - after.live_owners, 3);
    let run = bad_guess(ctx, job, permit, run, Some(guess), RC::UnexpectedGuess);
    let pre = ctx.snapshot().unwrap();
    let run = failed_step(job, permit, run, None, |e| {
        assert_eq!(e.ordinal, 0);
        assert_eq!(e.status, RS::RestartPending);
        assert!(e.selection.is_none() && e.active_selection_work.is_none());
        let SC::Restart { error } = &e.cause else {
            panic!("{e:?}")
        };
        assert_eq!(
            error.guarded.controller.stage,
            NativeMnaAdaptiveBeControllerStageV1::Start
        );
    });
    let post = ctx.snapshot().unwrap();
    assert_eq!(post.work_spent - pre.work_spent, 256);
    ownership(pre, post);
    assert_eq!(run.next_ordinal(), 0);
    assert_eq!(run.active_program(), right);
    let (n, owned) = run.into_parts();
    assert_eq!(n, 0);
    let Owned::RestartPending { pending } = owned else {
        panic!("actual committed Event pending")
    };
    assert_eq!(pending.event_descriptor(), d);
    assert_eq!(pending.event_receipt(), &b);
    assert_eq!(pending.plan(), p);
    let (event, receipt, plan) = pending.into_event();
    assert_eq!(event.descriptor(), d);
    assert_eq!(receipt, b);
    assert_eq!(plan, p);
}
#[test]
fn roster_two_declared_transitions() {
    sequence(Case::Two)
}
#[test]
fn roster_three_declared_transitions() {
    sequence(Case::Three)
}
#[test]
fn roster_distinct_equal_value_generation() {
    sequence(Case::Equal)
}
#[test]
fn roster_empty_complete_and_no_future_trial() {
    sequence(Case::Empty)
}
#[test]
fn roster_early_finished_and_unresolved_do_not_switch() {
    sequence(Case::Finished);
    sequence(Case::Unresolved);
}
#[test]
fn roster_invalid_immutable_restart_pending_same_ordinal() {
    sequence(Case::Invalid);
}
#[inline(never)]
fn same_adjacent<'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &Permit,
    s: &'a NativeMnaStructureV1<'j>,
    left: &'a Program<'a, 'j>,
    right: &'a Program<'a, 'j>,
    plan: Plan,
) {
    let rows = [
        Row {
            right_program: right,
            plan,
        },
        Row {
            right_program: right,
            plan,
        },
    ];
    let pre = ctx.snapshot().unwrap();
    let e = job
        .bind_native_mna_adaptive_be_guard_transition_roster_v1(permit, s, left, &rows, &NO)
        .err()
        .unwrap_or_else(|| panic!("adjacent same-program row refusal"));
    assert_eq!(
        e.stage,
        NativeMnaAdaptiveBeGuardTransitionRosterStageV1::Rows
    );
    assert_eq!(e.index, Some(1));
    assert_eq!(e.rows_validated, 1);
    assert!(matches!(
        e.cause,
        NativeMnaAdaptiveBeGuardTransitionRosterBindCauseV1::Input {
            code: RC::SameProgram
        }
    ));
    assert_eq!(e.metadata.unwrap().authorized, 64);
    assert_eq!(e.active_work.unwrap().authorized, 128);
    let post = ctx.snapshot().unwrap();
    assert_eq!(post.work_spent - pre.work_spent, 192);
    ownership(pre, post);
}
#[test]
fn roster_genuine_incompatible_row_does_not_skip_good_next() {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_roster_context_v1(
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
    let ge = job.import_f64(&[1., 2., -1., 0.], &NO).unwrap().0;
    let g = NativeMnaAdaptiveBeGuardV1 {
        index: 1,
        unit: Unit::Voltage,
        direction: Direction::Rising,
        threshold: 2.,
    };
    let p = plan(
        4,
        NativeMnaAdaptiveBeGuardV1 { threshold: 3., ..g },
        0.375,
        2,
    );
    let rows = [
        Row {
            right_program: &bad,
            plan: p,
        },
        Row {
            right_program: &good,
            plan: p,
        },
    ];
    let roster = bind(&ctx, &job, &permit, &s, &left, &rows);
    let c = initial_cursor(&job, &mut permit, &s, &left, &g0, plan(4, g, 0.5, 1));
    drop(g0);
    let run = begin(&ctx, &job, &permit, &roster, c);
    incompatible_flow(&ctx, &job, &mut permit, run, &ge, &left, &bad);
}
#[inline(never)]
fn incompatible_flow<'r, 'a, 'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    run: Runner<'r, 'a, 'j>,
    ge: &PinnedF64V1<'j>,
    left: &Program<'a, 'j>,
    bad: &Program<'a, 'j>,
) {
    let (mut run, r) = step(job, permit, run, None);
    assert_eq!(r.ordinal_before, 0);
    assert_eq!(r.ordinal_after, 0);
    assert_eq!(run.status(), RS::EndpointReady);
    assert!(r.selection.is_none());
    let c = run.segment_cursor().unwrap();
    let q = c.pending_endpoint().unwrap();
    assert_eq!(q.midpoint_as_slice(), [1., 1.5, -1., 0.]);
    assert_eq!(q.endpoint_as_slice(), [1., 2., -1., 0.]);
    let original = snapshot(c);
    for _ in 0..2 {
        let pre = ctx.snapshot().unwrap();
        run = failed_step(job, permit, run, Some(ge), |e| {
            assert_eq!(e.ordinal, 0);
            assert_eq!(e.status, RS::EndpointReady);
            assert_eq!(e.selection.unwrap().authorized, 64);
            assert!(e.active_selection_work.is_none());
            let SC::Event {
                error:
                    NativeMnaAdaptiveBeGuardEndpointEventErrorV1::Event {
                        error:
                            NativeMnaDrivenEventAcceptanceErrorV1::Lower {
                                error:
                                    NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                                        error,
                                        sample: Some(sample),
                                    },
                            },
                    },
            } = &e.cause
            else {
                panic!("{e:?}")
            };
            assert!(matches!(
                error.stage,
                NativeMnaInitialAcceptanceStageV1::Solve
                    | NativeMnaInitialAcceptanceStageV1::Physical
            ));
            assert!(error.completed.initial_evaluation.is_some());
            assert!(matches!(
                error.cause,
                NativeMnaInitialAcceptanceCauseV1::Nonlinear(_)
                    | NativeMnaInitialAcceptanceCauseV1::Physical(_)
            ));
            let NativeMnaDrivePwlReceiptV1::Interpolated(sr) = sample else {
                panic!("actual failing selected right sample")
            };
            assert_eq!(sr.descriptor.program, bad.descriptor());
            assert_eq!(sr.descriptor.target_time_bits, (1f64 / 8.).to_bits());
        });
        assert_eq!(run.status(), RS::EndpointReady);
        assert_eq!(run.next_ordinal(), 0);
        assert_eq!(run.active_program(), left.descriptor());
        assert_eq!(snapshot(run.segment_cursor().unwrap()), original);
        let after = ctx.snapshot().unwrap();
        assert!(after.work_spent > pre.work_spent + 64);
        ownership(pre, after);
    }
    let (n, p) = run.into_parts();
    assert_eq!(n, 0);
    let Owned::Segment { cursor } = p else {
        panic!("actual retained endpoint")
    };
    assert_eq!(snapshot(&cursor), original);
}
