//! Independent precode explicit fresh post-Event segment V; no alternate runtime.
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
type Permit = NativeMnaAdaptiveBeGuardEndpointEventPermitV1;
type Cursor<'j> = NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>;
type Token<'j> = NativeMnaDrivenAcceptedStateV1<'j>;
type Adv = NativeMnaAdaptiveBeGuardEndpointLocalizerAdvanceReceiptV1;
type CStage = NativeMnaAdaptiveBeControllerStageV1;
type CCause = NativeMnaAdaptiveBeControllerCauseV1;
type Outcome = NativeMnaAdaptiveBeControllerOutcomeV1;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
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
#[inline(never)]
fn initial<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
) -> Token<'j> {
    job.accept_native_mna_driven_initial_v1(
        permit.endpoint_mut().adaptive_mut().driven_mut(),
        s,
        guess,
        p,
        0.,
        gm(3),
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
    prior: Token<'j>,
    policy: NativeMnaAdaptiveBeControllerPolicyV1,
    g: NativeMnaAdaptiveBeGuardV1,
    lp: LP,
) -> Cursor<'j> {
    let d = prior.descriptor();
    let ptr = prior.as_slice().as_ptr();
    let before = ctx.snapshot().unwrap();
    let (c, r) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_mut(),
            s,
            p,
            prior,
            policy,
            g,
            lp,
            &NO,
        )
        .unwrap();
    assert_eq!(
        (
            r.validation.authorized,
            r.guarded.guard_validation.authorized,
            r.guarded.start.authorized
        ),
        (64, 64, 128)
    );
    for w in [r.validation, r.guarded.guard_validation, r.guarded.start] {
        assert_eq!(w.authorized, w.prepaid);
        assert_eq!(w.unused, 0);
        assert_eq!(w.actions, 1);
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.work_spent - before.work_spent, 256);
    ownership(before, after);
    assert_eq!(c.current().descriptor(), d);
    assert_eq!(c.current().as_slice().as_ptr(), ptr);
    assert!(
        c.older().is_none()
            && c.pending_endpoint().is_none()
            && c.last_bracket().is_none()
            && c.ceiling_time_bits().is_none()
            && c.pending_mid_cap_bits().is_none()
    );
    assert_eq!(c.status(), CS::Ready);
    assert_eq!(c.guard(), g);
    assert_eq!(c.localization_attempts(), 0);
    assert_eq!(c.next_h(), policy.initial_h);
    let k = c.counters();
    assert_eq!(
        (
            k.issued,
            k.completed,
            k.accepted,
            k.rejected,
            k.consecutive_rejections
        ),
        (0, 0, 0, 0, 0)
    );
    c
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn bad_begin<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    prior: Token<'j>,
    policy: NativeMnaAdaptiveBeControllerPolicyV1,
    g: NativeMnaAdaptiveBeGuardV1,
    lp: LP,
    cancel: &AtomicBool,
    expected: CStage,
    code: Option<Code>,
    work: u128,
) -> Token<'j> {
    let d = prior.descriptor();
    let ptr = prior.as_slice().as_ptr();
    let original = prior
        .as_slice()
        .iter()
        .map(|v| v.to_bits())
        .collect::<Vec<_>>();
    let pre = ctx.snapshot().unwrap();
    let (returned, e) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_mut(),
            s,
            p,
            prior,
            policy,
            g,
            lp,
            cancel,
        )
        .unwrap_err();
    let err = &e.guarded.controller;
    assert_eq!(err.stage, expected);
    if let Some(code) = code {
        assert!(
            matches!(err.cause,CCause::Input{code:c,..} if c==code),
            "{err:?}"
        );
    } else {
        assert!(matches!(err.cause, CCause::Trial { .. }));
        assert!(err.active_work.is_none());
        assert!(e.localization.validation.is_none() && e.guarded.guard.validation.is_none());
    }
    assert_eq!(returned.descriptor(), d);
    assert_eq!(returned.as_slice().as_ptr(), ptr);
    assert_eq!(
        returned
            .as_slice()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        original
    );
    let post = ctx.snapshot().unwrap();
    assert_eq!(post.work_spent - pre.work_spent, work);
    ownership(pre, post);
    returned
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
        permit.endpoint_mut(),
        s,
        p,
        c,
        &NO,
    )
    .unwrap()
}
fn check_power(p: NativeMnaPhysicalReceiptV1, voltage: f64, current: f64) {
    near(p.source_delivered_w, voltage * (voltage + current));
    near(p.resistor_absorbed_w, voltage * voltage);
    near(p.inductor_absorbed_w, voltage * current);
    near(p.inductor_stored_j, current * current / 2.);
    assert_eq!(p.capacitor_stored_j, 0.);
    assert!(p.max_storage_relative <= 64. * f64::EPSILON);
    assert!(p.max_kcl_relative <= 64. * f64::EPSILON);
    assert!(p.max_voltage_source_relative <= 64. * f64::EPSILON);
    assert!(p.power_balance_w.abs() <= 64. * f64::EPSILON * voltage * (voltage + current));
}
fn check_be(p: NativeMnaPhysicalReceiptV1, old: f64, new: f64, v: f64, h: f64) {
    check_power(p, v, new);
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = p.energy else {
        panic!("real BE physical receipt required")
    };
    near(e.source_work_j, h * v * (v + new));
    near(e.resistor_work_j, h * v * v);
    near(e.inductor_change_j, (new * new - old * old) / 2.);
    near(e.inductor_be_damping_j, (new - old) * (new - old) / 2.);
    assert!(e.energy_balance_j.abs() <= e.energy_allowance_j);
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn event<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    c: Cursor<'j>,
    guess: &PinnedF64V1<'j>,
    v: f64,
    i: f64,
) -> Token<'j> {
    let fine = c.pending_endpoint().unwrap().endpoint_descriptor();
    let br = c.last_bracket().unwrap();
    let (ev, r) = job
        .accept_native_mna_adaptive_be_guard_endpoint_event_v1(
            permit,
            s,
            guess,
            old,
            right,
            c,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    assert_eq!(r.bracket, br);
    assert_eq!(r.event.previous_program, old.descriptor());
    assert_eq!(r.event.acceptance.program, right.descriptor());
    let d = ev.descriptor();
    let a = r.event.acceptance.acceptance;
    assert_eq!(d.program, right.descriptor());
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(d.state.time_bits, fine.state.time_bits);
    assert_eq!(d.state.predecessor_lineage_id, Some(fine.state.lineage_id));
    assert_eq!(d.state.lineage_id, fine.state.lineage_id + 1);
    assert_eq!(d.state.step_index, fine.state.step_index + 1);
    assert_eq!(d.state.h_bits, None);
    assert_eq!(
        a.initial_evaluation.descriptor.history_owner_ids,
        [Some(fine.state.x_owner_id), None]
    );
    assert_eq!(
        a.physical.history_owner_ids,
        [Some(fine.state.x_owner_id), None]
    );
    assert_eq!(a.initial_evaluation.coefficient_work, None);
    assert_eq!(a.initial_evaluation.descriptor.discretization, None);
    assert_eq!(a.physical.physical.energy, None);
    check_power(a.physical.physical, v, i);
    state(ev.as_slice(), &[v, -v - i, i]);
    ev
}
fn vec_state(v: f64, i: f64) -> [f64; 3] {
    [v, -v - i, i]
}
#[allow(clippy::too_many_arguments)]
fn trial(
    r: &Adv,
    prior: Desc,
    t: f64,
    h: f64,
    i0: f64,
    vm: f64,
    vf: f64,
    cross: Option<u8>,
    rejected: bool,
) -> [NativeMnaAdaptiveBeStepSummaryV1; 3] {
    assert_eq!(r.localizer.localization.plan.unwrap().work.authorized, 64);
    let a = &r.localizer.guarded.controller;
    let tproof = a.trial.unwrap();
    let grid = tproof.grid.unwrap();
    let m = t + h / 2.;
    let f = t + h;
    assert_eq!(
        (
            grid.previous_time_bits,
            grid.midpoint_time_bits,
            grid.target_time_bits,
            grid.full_h_bits,
            grid.half_h_bits
        ),
        (
            t.to_bits(),
            m.to_bits(),
            f.to_bits(),
            h.to_bits(),
            (h / 2.).to_bits()
        )
    );
    let im = i0 + h / 2. * vm;
    let fi = im + h / 2. * vf;
    let ci = i0 + h * vf;
    let st = tproof.steps.map(Option::unwrap);
    assert_eq!(
        (
            st[0].predecessor_lineage_id,
            st[1].predecessor_lineage_id,
            st[2].predecessor_lineage_id
        ),
        (
            prior.state.lineage_id,
            prior.state.lineage_id,
            st[1].lineage_id
        )
    );
    assert_eq!(
        (st[0].step_index, st[1].step_index, st[2].step_index),
        (
            prior.state.step_index + 1,
            prior.state.step_index + 1,
            prior.state.step_index + 2
        )
    );
    assert!(
        st[0].lineage_id > prior.state.lineage_id
            && st[1].lineage_id > st[0].lineage_id
            && st[2].lineage_id > st[1].lineage_id
    );
    assert_eq!(
        st.map(|s| s.time_bits),
        [f.to_bits(), m.to_bits(), f.to_bits()]
    );
    assert_eq!(
        st.map(|s| s.h_bits),
        [h.to_bits(), (h / 2.).to_bits(), (h / 2.).to_bits()]
    );
    check_be(st[0].physical, i0, ci, vf, h);
    check_be(st[1].physical, i0, im, vm, h / 2.);
    check_be(st[2].physical, im, fi, vf, h / 2.);
    assert!(tproof.comparison.is_some());
    assert_eq!(tproof.checked_coordinates, 3);
    let coarse = vec_state(vf, ci);
    let fine = vec_state(vf, fi);
    let w = tproof.worst.unwrap();
    near(f64::from_bits(w.coarse_bits), coarse[w.index as usize]);
    near(f64::from_bits(w.fine_bits), fine[w.index as usize]);
    if rejected {
        assert_ne!(ci, fi);
        assert!(tproof.publication.is_none());
        assert_eq!(a.outcome, Some(Outcome::Rejected));
        assert!(r.retained.is_none() && r.localizer.localization.decision.is_none());
        assert!(
            r.localizer
                .guarded
                .guard
                .samples
                .iter()
                .all(Option::is_none)
        );
        assert!(f64::from_bits(w.difference_upper_bits) > f64::from_bits(w.threshold_lower_bits));
        near(f64::from_bits(w.difference_upper_bits), (ci - fi).abs());
    } else {
        assert!(tproof.publication.is_some() && a.decision.is_some());
        assert_eq!(
            r.localizer.localization.decision.unwrap().work.authorized,
            64
        );
        assert_eq!(
            r.localizer
                .guarded
                .guard
                .crossing
                .map(|c| (c.left_sample, c.right_sample)),
            cross.map(|j| (j, j + 1))
        );
        let sm = r.localizer.guarded.guard.samples.map(Option::unwrap);
        assert_eq!(
            (sm[0].lineage_id, sm[0].x_owner_id, sm[0].time_bits),
            (
                prior.state.lineage_id,
                prior.state.x_owner_id,
                prior.state.time_bits
            )
        );
        for j in [1usize, 2] {
            assert_eq!(
                (
                    sm[j].lineage_id,
                    sm[j].x_owner_id,
                    sm[j].time_bits,
                    sm[j].step_index,
                    sm[j].predecessor_lineage_id
                ),
                (
                    st[j].lineage_id,
                    st[j].x_owner_id,
                    st[j].time_bits,
                    st[j].step_index,
                    Some(st[j].predecessor_lineage_id)
                )
            );
        }
        let expected_guards = if prior.state.method == NativeMnaEvaluationMethodV1::Initial {
            [1., vm, vf]
        } else {
            [i0, im, fi]
        };
        for (s, expected) in sm.into_iter().zip(expected_guards) {
            assert_eq!(s.work.authorized, 32);
            near(f64::from_bits(s.value_bits), expected);
        }
    }
    st
}
fn check_retained(
    c: &Cursor<'_>,
    r: &Adv,
    st: [NativeMnaAdaptiveBeStepSummaryV1; 3],
    v: [f64; 2],
    i: [f64; 2],
    old: Desc,
    older: Option<Desc>,
) {
    assert_eq!(c.status(), CS::EndpointReady);
    assert_eq!(c.current().descriptor(), old);
    assert_eq!(c.older().map(Token::descriptor), older);
    let q = c.pending_endpoint().unwrap();
    state(q.midpoint_as_slice(), &vec_state(v[0], i[0]));
    state(q.endpoint_as_slice(), &vec_state(v[1], i[1]));
    let a = q.midpoint_descriptor();
    let b = q.endpoint_descriptor();
    let rec = r.retained.unwrap();
    assert_eq!(
        (a.state.x_owner_id, b.state.x_owner_id),
        (st[1].x_owner_id, st[2].x_owner_id)
    );
    assert_eq!(
        (rec.midpoint_owner_id, rec.endpoint_owner_id),
        (st[1].x_owner_id, st[2].x_owner_id)
    );
    assert_eq!(
        (rec.midpoint_lineage_id, rec.endpoint_lineage_id),
        (st[1].lineage_id, st[2].lineage_id)
    );
    assert_eq!(
        (a.state.lineage_id, b.state.lineage_id),
        (st[1].lineage_id, st[2].lineage_id)
    );
    assert_eq!(
        (
            a.state.predecessor_lineage_id,
            b.state.predecessor_lineage_id
        ),
        (Some(old.state.lineage_id), Some(a.state.lineage_id))
    );
    assert_eq!(
        (a.state.h_bits, b.state.h_bits),
        (Some(st[1].h_bits), Some(st[2].h_bits))
    );
    assert_eq!(
        (a.state.method, b.state.method),
        (
            NativeMnaEvaluationMethodV1::BackwardEuler,
            NativeMnaEvaluationMethodV1::BackwardEuler
        )
    );
    let br = c.last_bracket().unwrap();
    assert_eq!(
        (br.left.x_owner_id, br.right.x_owner_id),
        (a.state.x_owner_id, b.state.x_owner_id)
    );
    assert_eq!(br.width_upper_bits, st[1].h_bits);
    assert_eq!(br.right.time_bits, st[2].time_bits);
    assert_eq!(c.ceiling_time_bits(), Some(b.state.time_bits));
}
fn terminal<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    c: &mut Cursor<'j>,
) {
    let pre = ctx.snapshot().unwrap();
    let current = c.current().descriptor();
    let k = c.counters();
    let held = c
        .pending_endpoint()
        .map(|q| (q.midpoint_descriptor(), q.endpoint_descriptor()));
    let status = c.status();
    let r = advance(job, permit, s, p, c);
    assert_eq!(r.status, status);
    assert!(
        r.retained.is_none()
            && r.localizer.guarded.controller.trial.is_none()
            && r.localizer.localization.plan.is_none()
            && r.localizer.localization.decision.is_none()
    );
    assert_eq!(c.current().descriptor(), current);
    assert_eq!(
        c.pending_endpoint()
            .map(|q| (q.midpoint_descriptor(), q.endpoint_descriptor())),
        held
    );
    assert_eq!(c.counters(), k);
    let post = ctx.snapshot().unwrap();
    assert_eq!(pre.work_spent, post.work_spent);
    ownership(pre, post);
}
#[inline(never)]
fn direct_refusal<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    ev: &Token<'j>,
) {
    let g0 = job.import_f64(&[3., -4., 1.], &NO).unwrap().0;
    let older = initial(job, permit, s, p, &g0);
    let g = job
        .import_f64(&[3., -147. / 32., 51. / 32.], &NO)
        .unwrap()
        .0;
    let e = job
        .accept_native_mna_driven_bdf2_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            s,
            &g,
            p,
            ev,
            &older,
            0.25,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap_err();
    let NativeMnaDrivenAcceptanceErrorV1::Acceptance {
        error,
        sample: None,
    } = e
    else {
        panic!("{e:?}")
    };
    assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Bind);
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::PreviousState,
            code: NativeMnaInitialAcceptanceCodeV1::InvalidHistoryPhase,
            ..
        }
    ));
}
#[inline(never)]
fn direct_restart<'j>(
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    p: &NativeMnaDriveProgramV1<'_, 'j>,
    ev: &Token<'j>,
) {
    let gb = job
        .import_f64(&[4., -207. / 32., 79. / 32.], &NO)
        .unwrap()
        .0;
    let gf = job
        .import_f64(&[4., -223. / 32., 95. / 32.], &NO)
        .unwrap()
        .0;
    let (be, r) = job
        .accept_native_mna_driven_be_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            s,
            &gb,
            p,
            ev,
            0.5,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    assert_eq!(be.as_slice(), gb.as_slice());
    assert_eq!(
        be.descriptor().state.predecessor_lineage_id,
        Some(ev.descriptor().state.lineage_id)
    );
    assert_eq!(
        r.acceptance.initial_evaluation.descriptor.history_owner_ids,
        [Some(ev.values().owner_id()), None]
    );
    check_be(
        r.acceptance.physical.physical,
        63. / 32.,
        79. / 32.,
        4.,
        1. / 8.,
    );
    let (bf, r) = job
        .accept_native_mna_driven_bdf2_v1(
            permit.endpoint_mut().adaptive_mut().driven_mut(),
            s,
            &gf,
            p,
            &be,
            ev,
            0.625,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    assert_eq!(bf.as_slice(), gf.as_slice());
    assert_eq!(
        (r.previous_lineage_id, r.older_lineage_id),
        (
            be.descriptor().state.lineage_id,
            ev.descriptor().state.lineage_id
        )
    );
    assert_eq!(
        r.acceptance
            .acceptance
            .initial_evaluation
            .descriptor
            .history_owner_ids,
        [Some(be.values().owner_id()), Some(ev.values().owner_id())]
    );
    check_power(r.acceptance.acceptance.physical.physical, 4., 95. / 32.);
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Case {
    Clear,
    Cross,
    Chain,
    Retry,
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn fresh<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut Permit,
    s: &NativeMnaStructureV1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    next: &NativeMnaDriveProgramV1<'_, 'j>,
    mut ev: Token<'j>,
    case: Case,
    first_bracket: NativeMnaAdaptiveBeGuardLocalizerBracketV1,
) {
    let original = ev.descriptor();
    assert_eq!(original.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(original.state.h_bits, None);
    assert_eq!(original.state.time_bits, (1f64 / 8.).to_bits());
    let retry = case == Case::Retry;
    let threshold = match case {
        Case::Clear => 3.,
        Case::Cross => 1.5,
        Case::Chain => 15. / 8.,
        Case::Retry => 23. / 16.,
    };
    let g = guard(2, Direction::Rising, threshold);
    let end = if matches!(case, Case::Clear | Case::Chain) {
        0.375
    } else {
        0.25
    };
    let mut p = policy(
        3,
        end,
        1. / 64.,
        1. / 8.,
        1. / 8.,
        if retry { 1. / 32. } else { 1. },
    );
    p.max_total_attempts = if case == Case::Cross { 1 } else { 2 };
    let lp = LP {
        time_tolerance: if retry { 1. / 32. } else { 1. / 16. },
        max_localization_attempts: 0,
    };
    if case == Case::Clear {
        direct_refusal(job, permit, s, right, &ev);
        let cancel = AtomicBool::new(true);
        ev = bad_begin(
            ctx,
            job,
            permit,
            s,
            old,
            ev,
            p,
            g,
            lp,
            &NO,
            CStage::Bind,
            None,
            0,
        );
        ev = bad_begin(
            ctx,
            job,
            permit,
            s,
            right,
            ev,
            p,
            g,
            lp,
            &cancel,
            CStage::Entry,
            None,
            0,
        );
        ev = bad_begin(
            ctx,
            job,
            permit,
            s,
            right,
            ev,
            p,
            g,
            LP {
                time_tolerance: 0.,
                ..lp
            },
            &NO,
            CStage::LocalizerValidate,
            Some(Code::InvalidLocalizationWidth),
            64,
        );
        ev = bad_begin(
            ctx,
            job,
            permit,
            s,
            right,
            ev,
            p,
            NativeMnaAdaptiveBeGuardV1 {
                unit: Unit::Voltage,
                ..g
            },
            lp,
            &NO,
            CStage::GuardValidate,
            Some(Code::InvalidGuardUnit),
            128,
        );
        let mut bad = p;
        bad.end_time = 1. / 8.;
        ev = bad_begin(
            ctx,
            job,
            permit,
            s,
            right,
            ev,
            bad,
            g,
            lp,
            &NO,
            CStage::Start,
            Some(Code::InvalidEnd),
            256,
        );
    }
    let mut c = begin(ctx, job, permit, s, right, ev, p, g, lp);
    assert_eq!(c.current().descriptor(), original);
    let pre = ctx.snapshot().unwrap();
    let r = advance(job, permit, s, right, &mut c);
    let (vm, vf) = if retry { (4., 5.) } else { (3., 3.) };
    let st = trial(
        &r,
        original,
        1. / 8.,
        1. / 8.,
        39. / 32.,
        vm,
        vf,
        if case == Case::Cross { Some(1) } else { None },
        retry,
    );
    if case == Case::Cross {
        check_retained(&c, &r, st, [3., 3.], [45. / 32., 51. / 32.], original, None);
        assert_ne!(c.last_bracket(), Some(first_bracket));
        assert_eq!(
            c.last_bracket().unwrap().left.predecessor_lineage_id,
            Some(original.state.lineage_id)
        );
        let count = c.counters();
        assert_eq!(
            (
                count.issued,
                count.completed,
                count.accepted,
                count.rejected
            ),
            (1, 1, 0, 0)
        );
        let post = ctx.snapshot().unwrap();
        assert_eq!(post.live_owners, pre.live_owners + 2);
        terminal(ctx, job, permit, s, right, &mut c);
        let (old, older, held) = c.into_parts();
        assert_eq!(old.descriptor(), original);
        assert!(older.is_none());
        let held = held.unwrap();
        assert_eq!(
            held.endpoint_descriptor().state.x_owner_id,
            st[2].x_owner_id
        );
        drop(held);
        drop(old);
        return;
    }
    if retry {
        assert_eq!(c.status(), CS::Ready);
        assert_eq!(c.current().descriptor(), original);
        assert!(c.older().is_none() && c.pending_endpoint().is_none());
        assert_eq!(c.next_h(), 1. / 16.);
        ownership(pre, ctx.snapshot().unwrap());
        let k = c.counters();
        assert_eq!(
            (k.issued, k.completed, k.accepted, k.rejected),
            (1, 1, 0, 1)
        );
        let prior = ctx.snapshot().unwrap();
        let r = advance(job, permit, s, right, &mut c);
        let newst = trial(
            &r,
            original,
            1. / 8.,
            1. / 16.,
            39. / 32.,
            3.5,
            4.,
            Some(1),
            false,
        );
        assert!(newst[0].lineage_id > st[2].lineage_id);
        check_retained(
            &c,
            &r,
            newst,
            [3.5, 4.],
            [85. / 64., 93. / 64.],
            original,
            None,
        );
        let k = c.counters();
        assert_eq!(
            (k.issued, k.completed, k.accepted, k.rejected),
            (2, 2, 0, 1)
        );
        assert_eq!(ctx.snapshot().unwrap().live_owners, prior.live_owners + 2);
        terminal(ctx, job, permit, s, right, &mut c);
        return;
    }
    assert_eq!(
        r.localizer.guarded.controller.outcome,
        Some(Outcome::Accepted)
    );
    assert_eq!(c.status(), CS::Ready);
    assert!(c.pending_endpoint().is_none() && c.last_bracket().is_none());
    state(c.current().as_slice(), &[3., -147. / 32., 51. / 32.]);
    state(c.older().unwrap().as_slice(), &[3., -141. / 32., 45. / 32.]);
    let current = c.current().descriptor();
    let older = c.older().unwrap().descriptor();
    assert_eq!(
        (current.state.x_owner_id, older.state.x_owner_id),
        (st[2].x_owner_id, st[1].x_owner_id)
    );
    assert_eq!(ctx.snapshot().unwrap().live_owners, pre.live_owners + 1);
    let r = advance(job, permit, s, right, &mut c);
    let st = trial(
        &r,
        current,
        0.25,
        1. / 8.,
        51. / 32.,
        3.,
        3.,
        if case == Case::Chain { Some(1) } else { None },
        false,
    );
    if case == Case::Chain {
        check_retained(
            &c,
            &r,
            st,
            [3., 3.],
            [57. / 32., 63. / 32.],
            current,
            Some(older),
        );
        assert_ne!(c.last_bracket(), Some(first_bracket));
        let k = c.counters();
        assert_eq!(
            (k.issued, k.completed, k.accepted, k.rejected),
            (2, 2, 1, 0)
        );
        terminal(ctx, job, permit, s, right, &mut c);
        let ge = job
            .import_f64(&[4., -191. / 32., 63. / 32.], &NO)
            .unwrap()
            .0;
        let before = ctx.snapshot().unwrap();
        let ev = event(job, permit, s, right, next, c, &ge, 4., 63. / 32.);
        assert_eq!(ev.descriptor().state.time_bits, 0.375f64.to_bits());
        let after = ctx.snapshot().unwrap();
        assert_eq!(before.live_owners - after.live_owners, 4);
        assert_eq!(before.live_pin_slots - after.live_pin_slots, 4);
        direct_restart(job, permit, s, next, &ev);
    } else {
        assert_eq!(c.status(), CS::Finished);
        assert!(c.pending_endpoint().is_none() && c.last_bracket().is_none());
        state(c.current().as_slice(), &[3., -159. / 32., 63. / 32.]);
        state(c.older().unwrap().as_slice(), &[3., -153. / 32., 57. / 32.]);
        assert_eq!(
            (
                c.current().descriptor().state.x_owner_id,
                c.older().unwrap().descriptor().state.x_owner_id
            ),
            (st[2].x_owner_id, st[1].x_owner_id)
        );
        let k = c.counters();
        assert_eq!(
            (k.issued, k.completed, k.accepted, k.rejected),
            (2, 2, 2, 0)
        );
        terminal(ctx, job, permit, s, right, &mut c);
    }
}
#[inline(never)]
fn exercise(case: Case) {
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
    let t = job.import_f64(&[0., 0.5], &NO).unwrap().0;
    let vl = job.import_f64(&[1., 5.], &NO).unwrap().0;
    let vr = job
        .import_f64(
            &if case == Case::Retry {
                [1., 9.]
            } else {
                [3., 3.]
            },
            &NO,
        )
        .unwrap()
        .0;
    let tn = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let vn = job.import_f64(&[4., 4.], &NO).unwrap().0;
    let (left, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &t, &vl, &NO)
        .unwrap();
    let (right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &t, &vr, &NO)
        .unwrap();
    let (next, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &tn, &vn, &NO)
        .unwrap();
    let g0 = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let gi = initial(&job, &mut permit, &s, &left, &g0);
    drop(g0);
    let mut p = policy(3, 0.5, 1. / 64., 1. / 8., 1. / 8., 1.);
    p.max_total_attempts = 1;
    let mut c = begin(
        &ctx,
        &job,
        &mut permit,
        &s,
        &left,
        gi,
        p,
        guard(0, Direction::Rising, 2.),
        LP {
            time_tolerance: 1. / 16.,
            max_localization_attempts: 0,
        },
    );
    let r = advance(&job, &mut permit, &s, &left, &mut c);
    let st = trial(
        &r,
        c.current().descriptor(),
        0.,
        1. / 8.,
        1.,
        1.5,
        2.,
        Some(1),
        false,
    );
    check_retained(
        &c,
        &r,
        st,
        [1.5, 2.],
        [35. / 32., 39. / 32.],
        c.current().descriptor(),
        None,
    );
    let b = c.last_bracket().unwrap();
    let ge = job
        .import_f64(&[3., -135. / 32., 39. / 32.], &NO)
        .unwrap()
        .0;
    let ev = event(&job, &mut permit, &s, &left, &right, c, &ge, 3., 39. / 32.);
    drop(ge); // actual Event token alone now owns the adequate state
    fresh(
        &ctx,
        &job,
        &mut permit,
        &s,
        &left,
        &right,
        &next,
        ev,
        case,
        b,
    );
}
#[test]
fn post_event_fresh_clear_two_macros_and_invalid_begin() {
    exercise(Case::Clear);
}
#[test]
fn post_event_fresh_second_leg_retains_actual_pair() {
    exercise(Case::Cross);
}
#[test]
fn post_event_clear_then_new_crossing_and_second_explicit_event() {
    exercise(Case::Chain);
}
#[test]
fn post_event_actual_rejection_then_smaller_eligible_trial() {
    exercise(Case::Retry);
}
