//! Independent actual discrete guard localizer references; no continuous root claim.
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
fn crosses(a: f64, b: f64, g: NativeMnaAdaptiveBeGuardV1) -> bool {
    match g.direction {
        Direction::Rising => a < g.threshold && b >= g.threshold,
        Direction::Falling => a > g.threshold && b <= g.threshold,
    }
}
type LS = NativeMnaAdaptiveBeGuardLocalizerStatusV1;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
#[allow(clippy::too_many_arguments)] // Independent fixture retains explicit policies and authorities.
fn scenario(
    index: u64,
    threshold: f64,
    width: f64,
    limit: u64,
    total: u64,
    min: f64,
    targets: &[f64],
    halves: &[Option<u8>],
    expected: LS,
    expected_current: f64,
) {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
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
    let knots = job.import_f64(&[0., 0.5, 1.], &NO).unwrap().0;
    let values = job.import_f64(&[1., 5., 1.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &knots, &values, &NO)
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
    let mut p = policy(3, 0.5, min, 0.5, 0.5, 1.);
    p.max_total_attempts = total;
    let g = guard(index, Direction::Rising, threshold);
    let (mut c, b) = job
        .begin_native_mna_adaptive_be_guard_localizer_v1(
            &mut permit,
            &s,
            &program,
            initial,
            p,
            g,
            LP {
                time_tolerance: width,
                max_localization_attempts: limit,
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
    let mut t = 0.;
    let mut x = [1., -2., 1.];
    let mut accepted = 0;
    let mut first = None;
    let mut historical = None;
    for (k, (&target, &half)) in targets.iter().zip(halves).enumerate() {
        assert_eq!(c.status(), LS::Ready);
        let prior = c.current().descriptor();
        let older = c.older().map(|o| o.descriptor());
        let old_h = c.next_h();
        let old_ceiling = c.ceiling_time_bits();
        let old_pending = c.pending_mid_cap_bits();
        let r = job
            .advance_native_mna_adaptive_be_guard_localizer_v1(
                &mut permit,
                &s,
                &program,
                &mut c,
                &NO,
            )
            .unwrap();
        let base = &r.guarded.controller;
        let ev = &r.guarded.guard;
        let loc = &r.localization;
        let plan = loc.plan.unwrap();
        assert_eq!(plan.work.authorized, 64);
        assert_eq!(plan.cap_time_bits, old_pending.or(old_ceiling));
        assert!(plan.stop_code.is_none());
        let decision = loc.decision.unwrap();
        assert_eq!(decision.work.authorized, 64);
        assert!(base.decision.is_some());
        assert_eq!(loc.status, c.status());
        assert_eq!(decision.proposed_status, c.status());
        assert_eq!(loc.ceiling_time_bits, c.ceiling_time_bits());
        assert_eq!(loc.pending_mid_cap_bits, c.pending_mid_cap_bits());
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
        let states = [x, [vm, -vm - im, im], [vf, -vf - fi, fi]];
        let coarse = [vf, -vf - ci, ci];
        let w = trial.worst.unwrap();
        near(f64::from_bits(w.coarse_bits), coarse[w.index as usize]);
        near(f64::from_bits(w.fine_bits), states[2][w.index as usize]);
        assert!(trial.publication.is_some() && trial.comparison.is_some());
        let n = if half == Some(0) { 2 } else { 3 };
        assert_eq!(ev.samples.iter().flatten().count(), n);
        for j in 0..n {
            let sm = ev.samples[j].unwrap();
            near(f64::from_bits(sm.value_bits), states[j][index as usize]);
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
                let ss = trial.steps[j].unwrap();
                assert_eq!(
                    (
                        sm.time_bits,
                        sm.lineage_id,
                        sm.x_owner_id,
                        sm.step_index,
                        sm.predecessor_lineage_id
                    ),
                    (
                        ss.time_bits,
                        ss.lineage_id,
                        ss.x_owner_id,
                        ss.step_index,
                        Some(ss.predecessor_lineage_id)
                    )
                );
            }
        }
        assert_eq!(
            ev.crossing.map(|z| (z.left_sample, z.right_sample)),
            half.map(|j| (j, j + 1))
        );
        let actual_first = ev
            .samples
            .iter()
            .flatten()
            .map(|z| f64::from_bits(z.value_bits))
            .collect::<Vec<_>>()
            .windows(2)
            .position(|z| crosses(z[0], z[1], g))
            .map(|j| j as u8);
        assert_eq!(actual_first, half);
        if let Some(j) = half {
            let j = j as usize;
            let br = decision.bracket.unwrap();
            assert_eq!(br.left, ev.samples[j].unwrap());
            assert_eq!(br.right, ev.samples[j + 1].unwrap());
            assert_eq!(br.width_upper_bits, (h / 2.).to_bits());
            assert_eq!(br.trial_midpoint_time_bits, mid.to_bits());
            assert_eq!(br.trial_target_time_bits, target.to_bits());
            historical = Some(br);
            first.get_or_insert(k as u64 + 1);
            assert_eq!(c.last_bracket(), historical);
            assert_eq!(c.ceiling_time_bits(), Some(br.right.time_bits));
            assert_eq!(c.current().descriptor(), prior);
            assert_eq!(c.older().map(|o| o.descriptor()), older);
            assert_eq!(c.next_h(), old_h);
            assert_eq!(base.status, Status::Stopped(Code::GuardCrossing));
            assert_eq!(base.outcome, Some(Outcome::Stopped(Code::GuardCrossing)));
            if c.status() == LS::Ready {
                assert_eq!(c.pending_mid_cap_bits(), Some(mid.to_bits()));
            }
        } else {
            accepted += 1;
            t = target;
            x = states[2];
            state(c.current().as_slice(), &x);
            state(c.older().unwrap().as_slice(), &states[1]);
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
        assert_eq!(
            (
                c.counters().issued,
                c.counters().completed,
                c.counters().accepted,
                c.counters().rejected
            ),
            (n, n, accepted, 0)
        );
        assert_eq!(c.localization_attempts(), first.map_or(0, |a| n - a));
        assert_eq!(loc.localization_attempts, c.localization_attempts());
    }
    if c.status() == LS::Ready {
        // genuine plan-only strict min stop
        let prior = c.current().descriptor();
        let count = c.counters();
        let r = job
            .advance_native_mna_adaptive_be_guard_localizer_v1(
                &mut permit,
                &s,
                &program,
                &mut c,
                &NO,
            )
            .unwrap();
        assert_eq!(r.localization.plan.unwrap().stop_code, Some(Code::MinStep));
        assert!(
            r.localization.decision.is_none()
                && r.guarded.controller.trial.is_none()
                && r.guarded.guard.crossing.is_none()
        );
        assert_eq!(c.current().descriptor(), prior);
        assert_eq!(c.counters(), count);
    }
    assert_eq!(c.status(), expected);
    assert_eq!(
        f64::from_bits(c.current().descriptor().state.time_bits),
        expected_current
    );
    state(c.current().as_slice(), &x);
    let work = ctx.snapshot().unwrap().work_spent;
    let prior = c.current().descriptor();
    let count = c.counters();
    let rep = job
        .advance_native_mna_adaptive_be_guard_localizer_v1(&mut permit, &s, &program, &mut c, &NO)
        .unwrap();
    assert_eq!(rep.localization.status, expected);
    assert!(
        rep.localization.plan.is_none()
            && rep.localization.decision.is_none()
            && rep.guarded.controller.trial.is_none()
            && rep.guarded.guard.samples.iter().all(Option::is_none)
    );
    assert_eq!(ctx.snapshot().unwrap().work_spent, work);
    assert_eq!(c.current().descriptor(), prior);
    assert_eq!(c.counters(), count);
    assert_eq!(c.last_bracket(), historical);
}
#[test]
fn actual_localized_last_allowed() {
    scenario(
        0,
        2.,
        1. / 32.,
        4,
        5,
        1. / 64.,
        &[0.5, 0.25, 0.125, 0.0625, 0.125],
        &[Some(0), Some(0), Some(1), None, Some(1)],
        LS::Localized,
        0.0625,
    )
}
#[test]
fn actual_crossing_disappears() {
    scenario(
        2,
        23. / 8.,
        1. / 32.,
        2,
        3,
        1. / 64.,
        &[0.5, 0.25, 0.5],
        &[Some(1), None, None],
        LS::RefinedIntervalClear,
        0.5,
    )
}
#[test]
fn actual_clear_prefix_at_limit() {
    scenario(
        0,
        2.,
        1. / 32.,
        3,
        100,
        1. / 64.,
        &[0.5, 0.25, 0.125, 0.0625],
        &[Some(0), Some(0), Some(1), None],
        LS::Stopped(Code::LocalizationLimit),
        0.0625,
    );
    scenario(
        2,
        23. / 8.,
        1. / 32.,
        1,
        100,
        1. / 64.,
        &[0.5, 0.25],
        &[Some(1), None],
        LS::Stopped(Code::LocalizationLimit),
        0.25,
    )
}
#[test]
fn zero_attempt_and_width_boundary() {
    scenario(
        0,
        2.,
        1. / 32.,
        0,
        100,
        1. / 64.,
        &[0.5],
        &[Some(0)],
        LS::Stopped(Code::LocalizationLimit),
        0.,
    );
    scenario(
        0,
        2.,
        0.25,
        0,
        1,
        1. / 64.,
        &[0.5],
        &[Some(0)],
        LS::Localized,
        0.,
    )
}
#[test]
fn inherited_attempt_and_min_stop() {
    scenario(
        0,
        2.,
        1. / 32.,
        10,
        1,
        1. / 64.,
        &[0.5],
        &[Some(0)],
        LS::Stopped(Code::AttemptLimit),
        0.,
    );
    scenario(
        0,
        2.,
        1. / 32.,
        10,
        100,
        0.2,
        &[0.5, 0.25],
        &[Some(0), Some(0)],
        LS::Stopped(Code::MinStep),
        0.,
    )
}

#[test]
fn guard_no_sample_on_real_estimator_rejection() {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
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
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let values = job.import_f64(&[1., 5.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&shape, &ord, &knots, &values, &NO)
        .unwrap();
    let guess = job.import_f64(&[1., -2., 1.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &shape,
            &guess,
            &program,
            0.,
            gm(3),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let prior = initial.descriptor();
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_guard_localizer_v1(
            &mut permit,
            &shape,
            &program,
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
        .advance_native_mna_adaptive_be_guard_localizer_v1(
            &mut permit,
            &shape,
            &program,
            &mut cursor,
            &NO,
        )
        .unwrap();
    assert!(r.localization.plan.is_some() && r.localization.decision.is_none());
    assert_eq!(r.localization.localization_attempts, 0);
    assert_eq!(r.guarded.controller.outcome, Some(Outcome::Rejected));
    let t = r.guarded.controller.trial.unwrap();
    assert!(t.publication.is_none() && t.comparison.is_some());
    let w = t.worst.unwrap();
    near(f64::from_bits(w.difference_upper_bits), 1.);
    assert!(f64::from_bits(w.difference_upper_bits) > f64::from_bits(w.threshold_lower_bits));
    assert!(
        r.guarded.guard.samples.iter().all(Option::is_none) && r.guarded.guard.crossing.is_none()
    );
    assert_eq!(cursor.current().descriptor(), prior);
    assert!(cursor.older().is_none());
    assert_eq!(cursor.status(), LS::Ready);
    assert_eq!(cursor.next_h(), 0.5);
    assert_eq!(
        (
            cursor.counters().issued,
            cursor.counters().completed,
            cursor.counters().accepted,
            cursor.counters().rejected
        ),
        (1, 1, 0, 1)
    );
}
#[test]
fn guard_no_sample_on_actual_lower_physical_failure() {
    let l = caps();
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let rr = job
        .import_u64(&[2, 1, 0, X, X, 0, 0, 1, X, X, 4, 0, 1, X, X], &NO)
        .unwrap()
        .0;
    let pp = job.import_f64(&[99., 1., 1., 0.], &NO).unwrap().0;
    let src = job.bind_native_mna_source_v1(1, &rr, &pp, &NO).unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&[0], &NO).unwrap().0;
    let knots = job.import_f64(&[0., 1.], &NO).unwrap().0;
    let values = job.import_f64(&[5., 1.], &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&shape, &ord, &knots, &values, &NO)
        .unwrap();
    let guess = job.import_f64(&[0., 5.], &NO).unwrap().0;
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &shape,
            &guess,
            &program,
            0.,
            gm(2),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let prior = initial.descriptor();
    let mut p = policy(2, 1., 0.125, 1., 1., 2.);
    p.tolerance.absolute_v = 2.;
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_guard_localizer_v1(
            &mut permit,
            &shape,
            &program,
            initial,
            p,
            guard(0, Direction::Rising, 0.5),
            LP {
                time_tolerance: 0.25,
                max_localization_attempts: 4,
            },
            &NO,
        )
        .unwrap();
    match job.advance_native_mna_adaptive_be_guard_localizer_v1(
        &mut permit,
        &shape,
        &program,
        &mut cursor,
        &NO,
    ) {
        Err(e) => {
            assert!(e.localization.plan.is_some() && e.localization.decision.is_none());
            assert_eq!(
                e.guarded.controller.stage,
                NativeMnaAdaptiveBeControllerStageV1::Trial
            );
            let NativeMnaAdaptiveBeControllerCauseV1::Trial { error } = e.guarded.controller.cause
            else {
                panic!("actual lower trial error")
            };
            assert_eq!(error.stage, NativeMnaAdaptiveBeStageV1::Fine);
            let NativeMnaAdaptiveBeCauseV1::Lower { error: lower } = error.cause else {
                panic!("actual strict lower error")
            };
            assert!(matches!(
                lower,
                NativeMnaDrivenAcceptanceErrorV1::Acceptance {
                    error: NativeMnaInitialAcceptanceErrorV1 {
                        stage: NativeMnaInitialAcceptanceStageV1::Physical,
                        cause: NativeMnaInitialAcceptanceCauseV1::Physical(
                            NativeMnaPhysicalAuditErrorV1 {
                                cause: NativeMnaPhysicalAuditCauseV1::Physics {
                                    code: NativeRlcPhysicsCodeV1::StorageLaw,
                                    ..
                                },
                                ..
                            }
                        ),
                        ..
                    },
                    ..
                }
            ));
            assert!(
                error.completed.steps[0].is_some()
                    && error.completed.steps[1].is_some()
                    && error.completed.steps[2].is_none()
            );
            assert!(
                e.guarded.guard.samples.iter().all(Option::is_none)
                    && e.guarded.guard.crossing.is_none()
            );
            assert_eq!(cursor.status(), LS::Stopped(Code::LowerFailure));
            assert_eq!(cursor.current().descriptor(), prior);
        }
        Ok(r) => {
            // Portable actual successful lower result: score genuine guards, never fake
            // the former platform's strict failure. RC midpoint ideal 1 (> threshold).
            assert_eq!(cursor.status(), LS::Ready);
            assert!(r.localization.decision.is_some());
            assert_eq!(cursor.pending_mid_cap_bits(), Some(0.5f64.to_bits()));
            assert_eq!(
                r.guarded
                    .guard
                    .crossing
                    .map(|c| (c.left_sample, c.right_sample)),
                Some((0, 1))
            );
            near(
                f64::from_bits(r.guarded.guard.samples[1].unwrap().value_bits),
                1.,
            );
            assert_eq!(cursor.current().descriptor(), prior);
        }
    }
}
fn equilibrium(n: u64, minstop: bool) {
    let l = if n > 1000 {
        ResourceLimitsV1 {
            resident_bytes: 1 << 30,
            work_credits: 100_000_000_000,
            payload_bytes: 512 << 20,
            ..caps()
        }
    } else {
        caps()
    };
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots(),
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let mut rr = Vec::new();
    let mut pp = Vec::new();
    let mut ord = Vec::new();
    for k in 0..n {
        rr.extend([0, k, n, X, X, 4, k, n, X, X, 2, n, k, X, X]);
        pp.extend([1., 1., 1., 99.]);
        ord.push(3 * k + 2);
    }
    for k in 1..n {
        rr.extend([0, k - 1, k, X, X]);
        pp.push(1.);
    }
    let records = job.import_u64(&rr, &NO).unwrap().0;
    drop(rr);
    let params = job.import_f64(&pp, &NO).unwrap().0;
    drop(pp);
    let src = job
        .bind_native_mna_source_v1(n, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let times = if minstop {
        vec![0., 0.0625, 1.]
    } else {
        vec![0., 1.]
    };
    let knots = job.import_f64(&times, &NO).unwrap().0;
    let values = job
        .import_f64(&vec![1.; times.len() * n as usize], &NO)
        .unwrap()
        .0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&shape, &ord, &knots, &values, &NO)
        .unwrap();
    let mut x = vec![1.; n as usize];
    x.resize(2 * n as usize, -0.);
    let guess = job.import_f64(&x, &NO).unwrap().0;
    drop(x);
    let (initial, _) = job
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            &shape,
            &guess,
            &program,
            0.,
            gm(2 * n),
            nonlinear(),
            &NO,
        )
        .unwrap();
    let prior = initial.descriptor();
    let g = NativeMnaAdaptiveBeGuardV1 {
        index: n,
        unit: Unit::Ampere,
        direction: Direction::Rising,
        threshold: -0.,
    };
    let (mut cursor, _) = job
        .begin_native_mna_adaptive_be_guard_localizer_v1(
            &mut permit,
            &shape,
            &program,
            initial,
            policy(2 * n, 1., 0.125, 0.5, 1., 0.75),
            g,
            LP {
                time_tolerance: 0.25,
                max_localization_attempts: 4,
            },
            &NO,
        )
        .unwrap();
    assert_eq!(cursor.guard().threshold.to_bits(), (-0.0f64).to_bits());
    let r = job
        .advance_native_mna_adaptive_be_guard_localizer_v1(
            &mut permit,
            &shape,
            &program,
            &mut cursor,
            &NO,
        )
        .unwrap();
    assert!(r.localization.plan.is_some());
    if minstop {
        assert!(r.localization.decision.is_none());
        assert_eq!(cursor.status(), LS::Stopped(Code::MinStep));
        assert!(
            r.guarded.controller.trial.is_none()
                && r.guarded.guard.samples.iter().all(Option::is_none)
                && r.guarded.guard.crossing.is_none()
        );
        assert_eq!(cursor.current().descriptor(), prior);
        assert_eq!(cursor.counters().issued, 0);
        return;
    }
    assert_eq!(r.localization.decision.unwrap().work.authorized, 64);
    assert_eq!(r.guarded.controller.outcome, Some(Outcome::Accepted));
    assert!(
        r.guarded.guard.crossing.is_none() && r.guarded.guard.samples.iter().all(Option::is_some)
    );
    assert_eq!(
        r.guarded.guard.samples[0].unwrap().value_bits,
        (-0.0f64).to_bits()
    );
    for v in r.guarded.guard.samples.into_iter().flatten() {
        assert_eq!(f64::from_bits(v.value_bits), 0.);
        assert_eq!(v.work.authorized, 32);
    }
    assert_eq!(
        r.guarded.controller.trial.unwrap().checked_coordinates,
        2 * n
    );
    for token in [cursor.older().unwrap(), cursor.current()] {
        let a = token.as_slice();
        assert!(
            a[..n as usize].iter().all(|x| *x == 1.) && a[n as usize..].iter().all(|x| *x == 0.)
        );
    }
    println!(
        "actual localizer equilibrium n={n} one branch samples, work {}",
        ctx.snapshot().unwrap().work_spent
    );
}
#[test]
fn guard_no_sample_on_no_trial_policy_stop() {
    equilibrium(1, true)
}
#[test]
fn guard_signed_zero_start_equality_clear() {
    equilibrium(3, false)
}
#[test]
#[ignore = "explicit true 100k connected localizer equilibrium, one coordinate guard"]
fn guard_100k_actual_connected() {
    equilibrium(100000, false)
}
