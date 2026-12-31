//! Independent endpoint retention V prereg; exact discrete V/R/L oracle, no continuum claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type Status = NativeMnaAdaptiveBeControllerStatusV1;
type Outcome = NativeMnaAdaptiveBeControllerOutcomeV1;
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
type ES = NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
type LS = NativeMnaAdaptiveBeGuardLocalizerStatusV1;

#[allow(clippy::too_many_arguments)]
fn scenario(
    index: u64,
    threshold: f64,
    width: f64,
    initial_h: f64,
    min: f64,
    local_max: u64,
    total: u64,
    targets: &[f64],
    halves: &[Option<u8>],
    expected: ES,
) {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let records = job
        .import_u64(&[1, 0, 1, X, X, 0, 0, 1, X, X, 5, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let params = job.import_f64(&[99., 1., 1., 1.], &NO).unwrap().0;
    let src = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let ts = job.import_f64(&[0., 0.5, 1.], &NO).unwrap().0;
    let vs = job.import_f64(&[1., 5., 1.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &vs, &NO)
        .unwrap();
    let other_vs = job.import_f64(&[1., 5., 1.], &NO).unwrap().0;
    let (other, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &other_vs, &NO)
        .unwrap();
    let guess = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            &guess,
            &program,
            0.,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let initial_desc = initial.descriptor();
    let mut p = policy(3, 0.5, min, initial_h, 0.5, 1.);
    p.max_total_attempts = total;
    let g = guard(index, Direction::Rising, threshold);
    let (mut c, b) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            &mut permit,
            &s,
            &program,
            initial,
            p,
            g,
            LP {
                time_tolerance: width,
                max_localization_attempts: local_max,
            },
            &NO,
        )
        .unwrap();
    assert_eq!(
        (
            b.validation.authorized,
            b.guarded.guard_validation.authorized,
            b.guarded.start.authorized
        ),
        (64, 64, 128)
    );
    assert_eq!(c.guard(), g);
    assert!(c.pending_endpoint().is_none());
    let mut historical = None;
    let mut first_owners = None;
    let mut accepted = 0;
    let mut t = 0.;
    let mut x = [1., -2., 1.];
    for (k, (&target, &half)) in targets.iter().zip(halves).enumerate() {
        assert_eq!(c.status(), ES::Ready);
        let prior = c.current().descriptor();
        let older = c.older().map(|o| o.descriptor());
        let old_h = c.next_h();
        let cap = c.pending_mid_cap_bits().or(c.ceiling_time_bits());
        let r = job
            .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                &mut permit,
                &s,
                &program,
                &mut c,
                &NO,
            )
            .unwrap();
        assert_eq!(r.status, c.status());
        let base = &r.localizer.guarded.controller;
        let ev = &r.localizer.guarded.guard;
        let loc = &r.localizer.localization;
        let plan = loc.plan.unwrap();
        assert_eq!(plan.work.authorized, 64);
        assert_eq!(plan.cap_time_bits, cap);
        assert_eq!(plan.stop_code, None);
        let decision = loc.decision.unwrap();
        assert_eq!(decision.work.authorized, 64);
        assert!(base.decision.is_some());
        assert_eq!(loc.pending_mid_cap_bits, c.pending_mid_cap_bits());
        assert_eq!(loc.ceiling_time_bits, c.ceiling_time_bits());
        let trial = base.trial.unwrap();
        let grid = trial.grid.unwrap();
        let h = target - t;
        let mid = t + h / 2.;
        assert_eq!(
            (
                grid.previous_time_bits,
                grid.midpoint_time_bits,
                grid.target_time_bits,
                grid.half_h_bits
            ),
            (
                t.to_bits(),
                mid.to_bits(),
                target.to_bits(),
                (h / 2.).to_bits()
            )
        );
        let vm = 1. + 8. * mid;
        let vf = 1. + 8. * target;
        let im = x[2] + h / 2. * vm;
        let fi = im + h / 2. * vf;
        let ci = x[2] + h * vf;
        let expected_states = [x, [vm, -vm - im, im], [vf, -vf - fi, fi]];
        let coarse = [vf, -vf - ci, ci];
        let w = trial.worst.unwrap();
        near(f64::from_bits(w.coarse_bits), coarse[w.index as usize]);
        near(
            f64::from_bits(w.fine_bits),
            expected_states[2][w.index as usize],
        );
        assert!(trial.publication.is_some() && trial.comparison.is_some());
        let samples = if half == Some(0) { 2 } else { 3 };
        assert_eq!(ev.samples.iter().flatten().count(), samples);
        for (j, expected_state) in expected_states.iter().enumerate().take(samples) {
            let sm = ev.samples[j].unwrap();
            near(
                f64::from_bits(sm.value_bits),
                expected_state[index as usize],
            );
            assert_eq!(sm.work.authorized, 32);
            if j == 0 {
                assert_eq!(
                    (sm.time_bits, sm.lineage_id, sm.x_owner_id, sm.step_index),
                    (
                        prior.state.time_bits,
                        prior.state.lineage_id,
                        prior.state.x_owner_id,
                        prior.state.step_index
                    )
                );
            } else {
                let step = trial.steps[j].unwrap();
                assert_eq!(
                    (
                        sm.time_bits,
                        sm.lineage_id,
                        sm.predecessor_lineage_id,
                        sm.x_owner_id,
                        sm.step_index
                    ),
                    (
                        step.time_bits,
                        step.lineage_id,
                        Some(step.predecessor_lineage_id),
                        step.x_owner_id,
                        step.step_index
                    )
                );
            }
        }
        assert_eq!(
            ev.crossing.map(|z| (z.left_sample, z.right_sample)),
            half.map(|j| (j, j + 1))
        );
        let actual_samples: Vec<_> = ev
            .samples
            .iter()
            .flatten()
            .map(|z| f64::from_bits(z.value_bits))
            .collect();
        assert_eq!(
            actual_samples
                .windows(2)
                .position(|z| z[0] < threshold && z[1] >= threshold)
                .map(|j| j as u8),
            half
        );
        if let Some(j) = half {
            let br = decision.bracket.unwrap();
            assert_eq!(br.left, ev.samples[j as usize].unwrap());
            assert_eq!(br.right, ev.samples[j as usize + 1].unwrap());
            assert_eq!(br.width_upper_bits, (h / 2.).to_bits());
            assert_eq!(br.trial_midpoint_time_bits, mid.to_bits());
            assert_eq!(br.trial_target_time_bits, target.to_bits());
            historical = Some(br);
            assert_eq!(c.last_bracket(), historical);
            assert_eq!(c.ceiling_time_bits(), Some(br.right.time_bits));
            assert_eq!(c.current().descriptor(), prior);
            assert_eq!(c.older().map(|o| o.descriptor()), older);
            assert_eq!(c.next_h(), old_h);
            assert_eq!(base.status, Status::Stopped(Code::GuardCrossing));
            assert_eq!(base.outcome, Some(Outcome::Stopped(Code::GuardCrossing)));
            let eligible = j == 1 && h / 2. <= width;
            assert_eq!(c.pending_endpoint().is_some(), eligible);
            assert_eq!(r.retained.is_some(), eligible);
            if eligible {
                assert_eq!(c.status(), ES::EndpointReady);
                assert_eq!(loc.status, LS::Localized);
                assert_eq!(decision.proposed_status, LS::Localized);
                let q = c.pending_endpoint().unwrap();
                let p = r.retained.unwrap();
                let md = q.midpoint_descriptor();
                let fd = q.endpoint_descriptor();
                let m = trial.steps[1].unwrap();
                let f = trial.steps[2].unwrap();
                assert_eq!(md.program, program.descriptor());
                assert_eq!(fd.program, program.descriptor());
                assert_eq!(
                    (p.midpoint_lineage_id, p.endpoint_lineage_id),
                    (m.lineage_id, f.lineage_id)
                );
                assert_eq!(
                    (p.midpoint_owner_id, p.endpoint_owner_id),
                    (m.x_owner_id, f.x_owner_id)
                );
                assert_eq!(
                    (md.state.x_owner_id, fd.state.x_owner_id),
                    (
                        q.midpoint_values().owner_id(),
                        q.endpoint_values().owner_id()
                    )
                );
                assert_eq!(
                    (md.state.x_owner_id, fd.state.x_owner_id),
                    (m.x_owner_id, f.x_owner_id)
                );
                assert_eq!(
                    (md.state.lineage_id, fd.state.lineage_id),
                    (m.lineage_id, f.lineage_id)
                );
                assert_eq!(
                    (md.state.time_bits, fd.state.time_bits),
                    (mid.to_bits(), target.to_bits())
                );
                assert_eq!(
                    (md.state.h_bits, fd.state.h_bits),
                    (Some((h / 2.).to_bits()), Some((h / 2.).to_bits()))
                );
                assert_eq!(
                    (
                        md.state.predecessor_lineage_id,
                        fd.state.predecessor_lineage_id
                    ),
                    (Some(prior.state.lineage_id), Some(md.state.lineage_id))
                );
                assert_eq!(
                    (md.state.step_index, fd.state.step_index),
                    (prior.state.step_index + 1, prior.state.step_index + 2)
                );
                state(q.midpoint_as_slice(), &expected_states[1]);
                state(q.endpoint_as_slice(), &expected_states[2]);
                assert_eq!(c.pending_mid_cap_bits(), None);
                if let Some((m0, f0, l0)) = first_owners {
                    assert_ne!(p.midpoint_owner_id, m0);
                    assert_ne!(p.endpoint_owner_id, m0);
                    assert_ne!(p.endpoint_owner_id, f0);
                    assert!(p.midpoint_lineage_id > l0);
                    // V2 specifically: newly accepted fine 139/128 differs
                    // from discarded old midpoint 140/128.
                    near(q.endpoint_as_slice()[2], 139. / 128.);
                    assert!((q.endpoint_as_slice()[2] - 140. / 128.).abs() > 1. / 256.);
                }
            } else {
                assert_ne!(loc.status, LS::Localized);
                assert_ne!(c.status(), ES::EndpointReady);
                if c.status() == ES::Ready {
                    assert_eq!(c.pending_mid_cap_bits(), Some(mid.to_bits()));
                }
                let m = trial.steps[1].unwrap();
                let f = trial.steps[2].unwrap();
                first_owners = Some((m.x_owner_id, f.x_owner_id, f.lineage_id));
            }
        } else {
            accepted += 1;
            t = target;
            x = expected_states[2];
            assert!(r.retained.is_none() && c.pending_endpoint().is_none());
            state(c.current().as_slice(), &x);
            state(c.older().unwrap().as_slice(), &expected_states[1]);
            assert_eq!(
                c.current().descriptor().state.x_owner_id,
                ev.samples[2].unwrap().x_owner_id
            );
            assert_eq!(
                c.older().unwrap().descriptor().state.x_owner_id,
                ev.samples[1].unwrap().x_owner_id
            );
            assert_eq!(c.last_bracket(), historical);
            assert_eq!(c.pending_mid_cap_bits(), None);
            assert_eq!(base.outcome, Some(Outcome::Accepted));
        }
        let n = k as u64 + 1;
        let count = c.counters();
        assert_eq!(
            (
                count.issued,
                count.completed,
                count.accepted,
                count.rejected
            ),
            (n, n, accepted, 0)
        );
        assert_eq!(c.localization_attempts(), n - 1);
    }
    if c.status() == ES::Ready {
        // Genuine min-step refusal, not illicit rerun of too-short bracket.
        let count = c.counters();
        let r = job
            .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                &mut permit,
                &s,
                &program,
                &mut c,
                &NO,
            )
            .unwrap();
        assert_eq!(
            r.localizer.localization.plan.unwrap().stop_code,
            Some(Code::MinStep)
        );
        assert!(r.localizer.guarded.controller.trial.is_none() && r.retained.is_none());
        assert_eq!(c.counters(), count);
    }
    assert_eq!(c.status(), expected);
    let prior = c.current().descriptor();
    let count = c.counters();
    if expected != ES::RefinedIntervalClear {
        assert_eq!(prior, initial_desc);
        assert!(c.older().is_none());
    }
    let pending = c
        .pending_endpoint()
        .map(|q| (q.midpoint_descriptor(), q.endpoint_descriptor()));
    let work = ctx.snapshot().unwrap().work_spent;
    let repeat = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            &mut permit,
            &s,
            &program,
            &mut c,
            &NO,
        )
        .unwrap();
    assert_eq!(repeat.status, expected);
    assert!(repeat.retained.is_none());
    assert!(
        repeat.localizer.localization.plan.is_none()
            && repeat.localizer.localization.decision.is_none()
    );
    assert!(
        repeat.localizer.guarded.controller.trial.is_none()
            && repeat
                .localizer
                .guarded
                .guard
                .samples
                .iter()
                .all(Option::is_none)
    );
    assert_eq!(ctx.snapshot().unwrap().work_spent, work);
    assert_eq!(c.counters(), count);
    assert_eq!(c.current().descriptor(), prior);
    assert_eq!(
        c.pending_endpoint()
            .map(|q| (q.midpoint_descriptor(), q.endpoint_descriptor())),
        pending
    );
    let cancel = AtomicBool::new(true);
    let err = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            &mut permit,
            &s,
            &program,
            &mut c,
            &cancel,
        )
        .unwrap_err();
    assert_eq!(err.status, expected);
    let err = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            &mut permit,
            &s,
            &other,
            &mut c,
            &NO,
        )
        .unwrap_err();
    assert_eq!(err.status, expected);
    assert_eq!(ctx.snapshot().unwrap().work_spent, work);
    assert_eq!(c.current().descriptor(), prior);
    assert_eq!(
        c.pending_endpoint()
            .map(|q| (q.midpoint_descriptor(), q.endpoint_descriptor())),
        pending
    );
    let (current, older, held) = c.into_parts();
    assert_eq!(current.descriptor(), prior);
    assert_eq!(
        held.as_ref()
            .map(|q| (q.midpoint_descriptor(), q.endpoint_descriptor())),
        pending
    );
    if expected == ES::EndpointReady {
        let q = held.unwrap();
        assert_eq!(
            q.midpoint_values().owner_id(),
            q.midpoint_descriptor().state.x_owner_id
        );
        assert_eq!(
            q.endpoint_values().owner_id(),
            q.endpoint_descriptor().state.x_owner_id
        );
        assert!(older.is_none());
        assert_eq!(current.as_slice(), [1., -2., 1.]);
    }
}

#[test]
fn endpoint_v1_fine_second_leg_on_last_allowed() {
    scenario(
        0,
        2.,
        1. / 16.,
        1. / 8.,
        1. / 64.,
        0,
        1,
        &[1. / 8.],
        &[Some(1)],
        ES::EndpointReady,
    );
}
#[test]
fn endpoint_v2_first_leg_narrow_requires_new_checked_fine() {
    scenario(
        0,
        1.5,
        1. / 16.,
        1. / 8.,
        1. / 64.,
        1,
        2,
        &[1. / 8., 1. / 16.],
        &[Some(0), Some(1)],
        ES::EndpointReady,
    );
}
#[test]
fn endpoint_v3_disappears_on_real_finer_grid() {
    scenario(
        2,
        27. / 16.,
        1. / 4.,
        1. / 2.,
        1. / 64.,
        1,
        2,
        &[1. / 2., 1. / 4.],
        &[Some(0), None],
        ES::RefinedIntervalClear,
    );
}
#[test]
fn endpoint_first_leg_zero_limit_global_and_strict_min() {
    scenario(
        0,
        1.5,
        1. / 16.,
        1. / 8.,
        1. / 64.,
        0,
        100,
        &[1. / 8.],
        &[Some(0)],
        ES::Stopped(Code::LocalizationLimit),
    );
    scenario(
        0,
        1.5,
        1. / 16.,
        1. / 8.,
        1. / 64.,
        0,
        1,
        &[1. / 8.],
        &[Some(0)],
        ES::Stopped(Code::AttemptLimit),
    );
    scenario(
        0,
        1.5,
        1. / 16.,
        1. / 8.,
        3. / 32.,
        3,
        100,
        &[1. / 8.],
        &[Some(0)],
        ES::Stopped(Code::MinStep),
    );
}

#[test]
fn endpoint_no_retention_on_actual_estimator_rejection() {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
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
    let ts = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let values = job.import_f64(&[1., 5.], &NO).unwrap().0;
    let (p, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &values, &NO)
        .unwrap();
    let g = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &s,
            &g,
            &p,
            0.,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let before = initial.descriptor();
    let (mut c, _) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            &mut permit,
            &s,
            &p,
            initial,
            policy(3, 1., 0.125, 1., 1., 0.5),
            guard(0, Direction::Rising, 3.),
            LP {
                time_tolerance: 0.25,
                max_localization_attempts: 4,
            },
            &NO,
        )
        .unwrap();
    let r = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            &mut permit,
            &s,
            &p,
            &mut c,
            &NO,
        )
        .unwrap();
    assert!(r.retained.is_none() && c.pending_endpoint().is_none());
    assert_eq!(
        r.localizer.guarded.controller.outcome,
        Some(Outcome::Rejected)
    );
    assert!(
        r.localizer
            .guarded
            .guard
            .samples
            .iter()
            .all(Option::is_none)
    );
    assert!(r.localizer.localization.decision.is_none());
    let trial = r.localizer.guarded.controller.trial.unwrap();
    assert!(trial.publication.is_none() && trial.comparison.is_some());
    let w = trial.worst.unwrap();
    near(f64::from_bits(w.difference_upper_bits), 1.);
    assert!(f64::from_bits(w.difference_upper_bits) > f64::from_bits(w.threshold_lower_bits));
    assert_eq!(c.current().descriptor(), before);
    assert_eq!(c.status(), ES::Ready);
    assert_eq!(c.next_h(), 0.5);
    let count = c.counters();
    assert_eq!(
        (
            count.issued,
            count.completed,
            count.accepted,
            count.rejected
        ),
        (1, 1, 0, 1)
    );
}
