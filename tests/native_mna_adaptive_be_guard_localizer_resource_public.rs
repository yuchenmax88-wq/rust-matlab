//! N4b source-free independent actual lower/guard localization resource gates.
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
use NativeMnaAdaptiveBeControllerCodeV1 as C;
use NativeMnaAdaptiveBeControllerOutcomeV1 as Outcome;
use NativeMnaAdaptiveBeControllerStageV1 as S;
use NativeMnaAdaptiveBeGuardDirectionV1 as D;
use NativeMnaAdaptiveBeUnitV1 as U;
type Desc = NativeMnaDrivenAcceptedStateDescriptorV1;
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
type LR = NativeMnaAdaptiveBeGuardLocalizerAdvanceReceiptV1;
type Sample = NativeMnaAdaptiveBeGuardSampleV1;
fn loc(tol: f64, attempts: u64) -> LP {
    LP {
        time_tolerance: tol,
        max_localization_attempts: attempts,
    }
}
#[derive(Clone, Copy)]
struct Data {
    d: Desc,
    bits: u64,
}
fn data(t: &NativeMnaDrivenAcceptedStateV1<'_>, g: NativeMnaAdaptiveBeGuardV1) -> Data {
    Data {
        d: t.descriptor(),
        bits: t.as_slice()[g.index as usize].to_bits(),
    }
}
#[derive(Clone, Copy)]
struct Manual {
    knot: NativeMnaDriveNextKnotReceiptV1,
    trial: NativeMnaAdaptiveBeTrialReceiptV1,
    samples: [Option<Data>; 3],
    cross: Option<(u8, u8)>,
    work: u128,
    attempts: u64,
    peak: u64,
}
const RISING_TARGETS: [f64; 5] = [0.5, 0.25, 0.125, 0.0625, 0.125];
const CLEAR_TARGETS: [f64; 3] = [0.5, 0.25, 0.5];
fn manual(g: NativeMnaAdaptiveBeGuardV1, targets: &[f64], reject: bool) -> Vec<Manual> {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let mut results = Vec::new();
    {
        fixture!(j, shape, program, guess, reject);
        let p = policy(reject);
        let (mut current, _) = j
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
        let mut older = None;
        for &target in targets {
            let old = ctx.snapshot().unwrap();
            let knot = j
                .next_native_mna_drive_knot_v1(
                    permit.drive_pwl(),
                    &program,
                    f64::from_bits(current.descriptor().state.time_bits),
                    &NO,
                )
                .unwrap();
            let (out, trial) = j
                .trial_native_mna_adaptive_be_v1(
                    permit.adaptive_mut(),
                    &shape,
                    &program,
                    &current,
                    target,
                    p.gmres,
                    p.nonlinear,
                    p.tolerance,
                    &NO,
                )
                .unwrap();
            let mut samples = [None; 3];
            let mut cross = None;
            match out {
                NativeMnaAdaptiveBeOutcomeV1::Accepted {
                    midpoint,
                    final_state,
                } => {
                    let a = [data(&current, g), data(&midpoint, g), data(&final_state, g)];
                    samples[0] = Some(a[0]);
                    for i in 1..3 {
                        samples[i] = Some(a[i]);
                        let left = f64::from_bits(a[i - 1].bits);
                        let right = f64::from_bits(a[i].bits);
                        if match g.direction {
                            D::Rising => left < g.threshold && right >= g.threshold,
                            D::Falling => left > g.threshold && right <= g.threshold,
                        } {
                            cross = Some((i as u8 - 1, i as u8));
                            break;
                        }
                    }
                    if cross.is_none() {
                        older = Some(midpoint);
                        current = final_state;
                    }
                }
                NativeMnaAdaptiveBeOutcomeV1::Rejected => assert!(reject),
            }
            let a = ctx.snapshot().unwrap();
            results.push(Manual {
                knot,
                trial,
                samples,
                cross,
                work: a.work_spent - old.work_spent,
                attempts: a.allocator_attempts - old.allocator_attempts,
                peak: a.peak_resident_bytes,
            });
        }
        drop(current);
        drop(older);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    results
}
#[allow(clippy::too_many_arguments)] // Independent fixture retains explicit policies and authorities.
fn begin<'j>(
    j: &'j JobBudgetV1,
    permit: &mut NativeMnaAdaptiveBeGuardLocalizerPermitV1,
    shape: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    p: NativeMnaAdaptiveBeControllerPolicyV1,
    g: NativeMnaAdaptiveBeGuardV1,
    l: LP,
) -> NativeMnaAdaptiveBeGuardLocalizerV1<'j> {
    let (token, _) = j
        .accept_native_mna_driven_initial_v1(
            permit.adaptive_mut().driven_mut(),
            shape,
            guess,
            program,
            0.,
            p.gmres,
            p.nonlinear,
            &NO,
        )
        .unwrap();
    let old = j.snapshot().unwrap();
    let d = token.descriptor();
    let (c, r) = j
        .begin_native_mna_adaptive_be_guard_localizer_v1(
            permit, shape, program, token, p, g, l, &NO,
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
    assert_eq!(j.snapshot().unwrap().work_spent - old.work_spent, 256);
    assert_eq!(c.current().descriptor(), d);
    assert!(c.older().is_none());
    assert_eq!(c.status(), LS::Ready);
    assert_eq!(c.localization_attempts(), 0);
    c
}
fn assert_guard(r: NativeMnaAdaptiveBeGuardReceiptV1, m: &Manual) {
    assert!(r.validation.is_none());
    assert_eq!(r.crossing.map(|c| (c.left_sample, c.right_sample)), m.cross);
    for i in 0..3 {
        match (r.samples[i], m.samples[i]) {
            (Some(a), Some(b)) => {
                let d = b.d.state;
                assert_eq!(
                    (
                        a.lineage_id,
                        a.predecessor_lineage_id,
                        a.step_index,
                        a.time_bits,
                        a.x_owner_id,
                        a.value_bits
                    ),
                    (
                        d.lineage_id,
                        d.predecessor_lineage_id,
                        d.step_index,
                        d.time_bits,
                        d.x_owner_id,
                        b.bits
                    )
                );
                assert_eq!(
                    (a.work.prepaid, a.work.authorized, a.work.actions),
                    (32, 32, 1)
                );
            }
            (None, None) => {}
            _ => panic!("manufactured/omitted actual sample"),
        }
    }
}
fn width(a: Sample, b: Sample) -> u64 {
    (f64::from_bits(b.time_bits) - f64::from_bits(a.time_bits)).to_bits()
}
fn check_round(r: &LR, m: &Manual, old_cap: Option<u64>, resume: bool) {
    assert_eq!(r.guarded.controller.knot, Some(m.knot));
    assert_eq!(r.guarded.controller.trial, Some(m.trial));
    assert_eq!(r.guarded.controller.plan.unwrap().authorized, 64);
    assert_eq!(
        r.guarded.controller.candidates[0].unwrap().work.authorized,
        32
    );
    assert_eq!(r.guarded.controller.decision.unwrap().authorized, 64);
    assert_guard(r.guarded.guard, m);
    let plan = r.localization.plan.unwrap();
    assert_eq!(
        (
            plan.work.authorized,
            plan.cap_time_bits,
            plan.resume,
            plan.stop_code
        ),
        (64, old_cap, resume, None)
    );
    assert!(r.localization.validation.is_none());
    if m.samples[0].is_none() {
        assert!(r.localization.decision.is_none());
        return;
    }
    let d = r.localization.decision.unwrap();
    assert_eq!(d.work.authorized, 64);
    if let Some((a, b)) = m.cross {
        let left = r.guarded.guard.samples[a as usize].unwrap();
        let right = r.guarded.guard.samples[b as usize].unwrap();
        let x = d.bracket.unwrap();
        assert_eq!(
            (x.left, x.right, x.width_upper_bits),
            (left, right, width(left, right))
        );
        let grid = m.trial.grid.unwrap();
        assert_eq!(
            (x.trial_midpoint_time_bits, x.trial_target_time_bits),
            (grid.midpoint_time_bits, grid.target_time_bits)
        );
    } else {
        assert!(d.bracket.is_none());
    }
}
#[test]
fn n4b_r_actual_same_predecessor_refinement_and_superseded_old_crossing_clear() {
    let lanes = [
        (
            guard(0, D::Rising, 2.),
            &RISING_TARGETS[..],
            loc(0.03125, 4),
            LS::Localized,
        ),
        (
            guard(2, D::Rising, 23. / 8.),
            &CLEAR_TARGETS[..],
            loc(0.03125, 2),
            LS::RefinedIntervalClear,
        ),
    ];
    for (g, targets, l, final_status) in lanes {
        let m = manual(g, targets, false);
        assert!(m[0].cross.is_some());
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
            let mut cursor = begin(&j, &mut permit, &shape, &program, &guess, p, g, l);
            let mut cap = None;
            let mut ceiling = None;
            let mut resume = false;
            let mut accepted = 0;
            let mut remembered = None;
            for (i, e) in m.iter().enumerate() {
                let before = ctx.snapshot().unwrap();
                let live0 = live(&ctx);
                let prior = cursor.current().descriptor();
                let prior_older = cursor
                    .older()
                    .map(NativeMnaDrivenAcceptedStateV1::descriptor);
                let r = j
                    .advance_native_mna_adaptive_be_guard_localizer_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                check_round(&r, e, cap, resume);
                let read_count = e.samples.iter().flatten().count() as u128;
                let after = ctx.snapshot().unwrap();
                assert_eq!(
                    after.work_spent - before.work_spent,
                    e.work + 288 + 32 * read_count
                );
                assert_eq!(
                    after.allocator_attempts - before.allocator_attempts,
                    e.attempts
                );
                assert_eq!(after.peak_resident_bytes, e.peak);
                if e.cross.is_some() {
                    assert_eq!(
                        r.guarded.controller.outcome,
                        Some(Outcome::Stopped(C::GuardCrossing))
                    );
                    assert_eq!(cursor.current().descriptor(), prior);
                    assert_eq!(
                        cursor
                            .older()
                            .map(NativeMnaDrivenAcceptedStateV1::descriptor),
                        prior_older
                    );
                    assert_eq!(live(&ctx), live0);
                    let b = r.localization.decision.unwrap().bracket.unwrap();
                    ceiling = Some(b.right.time_bits);
                    remembered = Some(b);
                    cap = if i + 1 == m.len() {
                        None
                    } else {
                        Some(b.trial_midpoint_time_bits)
                    };
                    resume = true;
                } else {
                    accepted += 1;
                    assert_eq!(r.guarded.controller.outcome, Some(Outcome::Accepted));
                    assert_eq!(cursor.current().descriptor(), e.samples[2].unwrap().d);
                    assert_eq!(
                        cursor.older().unwrap().descriptor(),
                        e.samples[1].unwrap().d
                    );
                    cap = ceiling;
                    resume = false;
                }
                let c = cursor.counters();
                assert_eq!(
                    (c.issued, c.completed, c.accepted, c.rejected),
                    (i as u64 + 1, i as u64 + 1, accepted, 0)
                );
                assert_eq!(cursor.localization_attempts(), i as u64);
                assert_eq!(r.localization.localization_attempts, i as u64);
                assert_eq!(cursor.last_bracket(), remembered);
                assert_eq!(cursor.ceiling_time_bits(), ceiling);
                assert_eq!(r.localization.ceiling_time_bits, ceiling);
                if e.cross.is_some() {
                    assert_eq!(cursor.pending_mid_cap_bits(), cap);
                } else {
                    assert!(cursor.pending_mid_cap_bits().is_none());
                }
                if i + 1 < m.len() {
                    assert_eq!(cursor.status(), LS::Ready);
                } else {
                    assert_eq!(cursor.status(), final_status);
                }
                assert_eq!(r.localization.status, cursor.status());
            }
            assert_eq!(cursor.status(), final_status);
            if final_status == LS::RefinedIntervalClear {
                assert_eq!(
                    cursor.current().descriptor().state.time_bits,
                    0.5f64.to_bits()
                );
                assert_eq!(cursor.counters().accepted, 2);
                let b = cursor.last_bracket().unwrap();
                assert!(f64::from_bits(b.right.value_bits) >= g.threshold);
                assert!(cursor.current().as_slice()[2] < g.threshold); // prior sign is historical only
            } else {
                assert_eq!(
                    cursor.current().descriptor().state.time_bits,
                    0.0625f64.to_bits()
                );
                assert_eq!(cursor.counters().accepted, 1);
            }
            let before = ctx.snapshot().unwrap();
            let terminal = j
                .advance_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(terminal.localization.status, final_status);
            assert!(
                terminal.localization.plan.is_none() && terminal.localization.decision.is_none()
            );
            assert_eq!(
                terminal.guarded.guard,
                NativeMnaAdaptiveBeGuardReceiptV1::default()
            );
            assert!(terminal.guarded.controller.trial.is_none());
            assert_eq!(ctx.snapshot().unwrap(), before);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4b_r_true_first_crossing_limit_and_minimum_plan_stop() {
    for lane in 0..3 {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let mut p = policy(false);
            if lane == 1 {
                p.minimum_h = 0.5;
            }
            if lane == 2 {
                p.max_total_attempts = 1;
            }
            let g = guard(0, D::Rising, 2.);
            let l = loc(0.03125, if lane == 0 { 0 } else { 5 });
            let mut cursor = begin(&j, &mut permit, &shape, &program, &guess, p, g, l);
            let prior = cursor.current().descriptor();
            let old = live(&ctx);
            let r = j
                .advance_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(
                r.guarded.controller.outcome,
                Some(Outcome::Stopped(C::GuardCrossing))
            );
            assert_eq!(cursor.localization_attempts(), 0);
            assert_eq!(cursor.current().descriptor(), prior);
            assert_eq!(live(&ctx), old);
            if lane == 1 {
                assert_eq!(cursor.status(), LS::Ready);
                let before = ctx.snapshot().unwrap();
                let r = j
                    .advance_native_mna_adaptive_be_guard_localizer_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(r.localization.plan.unwrap().stop_code, Some(C::MinStep));
                assert!(!r.localization.plan.unwrap().resume);
                assert!(r.guarded.controller.trial.is_none());
                assert_eq!(ctx.snapshot().unwrap().work_spent - before.work_spent, 64);
                assert_eq!(
                    ctx.snapshot().unwrap().allocator_attempts,
                    before.allocator_attempts
                );
            }
            let want = match lane {
                0 => C::LocalizationLimit,
                1 => C::MinStep,
                _ => C::AttemptLimit,
            };
            assert_eq!(cursor.status(), LS::Stopped(want));
            assert!(cursor.last_bracket().is_some());
            assert_eq!(cursor.current().descriptor(), prior);
            assert_eq!(live(&ctx), old);
            let before = ctx.snapshot().unwrap();
            let t = j
                .advance_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(t.localization.status, LS::Stopped(want));
            assert!(t.localization.plan.is_none() && t.localization.decision.is_none());
            assert_eq!(ctx.snapshot().unwrap(), before);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4b_r_estimator_rejected_has_local_plan_only_and_no_local_decision() {
    let g = guard(0, D::Rising, 2.);
    let m = manual(g, &[1.], true)[0];
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, program, guess, true);
        let mut cursor = begin(
            &j,
            &mut permit,
            &shape,
            &program,
            &guess,
            policy(true),
            g,
            loc(0.03125, 2),
        );
        let old = ctx.snapshot().unwrap();
        let prior = cursor.current().descriptor();
        let base = live(&ctx);
        let r = j
            .advance_native_mna_adaptive_be_guard_localizer_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        check_round(&r, &m, None, false);
        assert_eq!(r.guarded.controller.outcome, Some(Outcome::Rejected));
        assert_eq!(r.localization.status, LS::Ready);
        assert_eq!(r.localization.localization_attempts, 0);
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - old.work_spent,
            m.work + 224
        );
        assert_eq!(
            ctx.snapshot().unwrap().allocator_attempts - old.allocator_attempts,
            m.attempts
        );
        assert_eq!(cursor.current().descriptor(), prior);
        assert_eq!(live(&ctx), base);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4b_r_invalid_localizer_validation_foreign_and_guard_start_prefix() {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let (fc, mut foreign) = create_native_mna_adaptive_be_guard_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let other = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, program, guess, false);
        let p = policy(false);
        let g = guard(0, D::Rising, 2.);
        let (mut token, _) = j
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
        let before = ctx.snapshot().unwrap();
        let fb = fc.snapshot().unwrap();
        let (t, e) = j
            .begin_native_mna_adaptive_be_guard_localizer_v1(
                &mut foreign,
                &shape,
                &program,
                token,
                p,
                g,
                loc(f64::NAN, 0),
                &NO,
            )
            .unwrap_err();
        token = t;
        assert_eq!(e.guarded.controller.stage, S::Entry);
        assert!(e.localization.validation.is_none());
        assert_eq!(ctx.snapshot().unwrap(), before);
        assert_eq!(fc.snapshot().unwrap(), fb);
        for tol in [0., -0., f64::INFINITY, f64::NAN] {
            let old = ctx.snapshot().unwrap();
            let (t, e) = j
                .begin_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    token,
                    p,
                    g,
                    loc(tol, 0),
                    &NO,
                )
                .unwrap_err();
            token = t;
            assert_eq!(token.descriptor(), d);
            assert_eq!(e.guarded.controller.stage, S::LocalizerValidate);
            assert_eq!(
                e.guarded.controller.cause,
                NativeMnaAdaptiveBeControllerCauseV1::Input {
                    code: C::InvalidLocalizationWidth,
                    raw_bits: Some(tol.to_bits())
                }
            );
            assert_eq!(e.guarded.controller.active_work.unwrap().authorized, 64);
            assert!(e.localization.validation.is_none());
            assert_eq!(
                e.guarded.guard,
                NativeMnaAdaptiveBeGuardReceiptV1::default()
            );
            assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, 64);
            assert_eq!(live(&ctx), base);
        }
        let old = ctx.snapshot().unwrap();
        let (t, e) = j
            .begin_native_mna_adaptive_be_guard_localizer_v1(
                &mut permit,
                &shape,
                &program,
                token,
                p,
                guard(3, D::Rising, 2.),
                loc(0.03125, 0),
                &NO,
            )
            .unwrap_err();
        token = t;
        assert_eq!(e.guarded.controller.stage, S::GuardValidate);
        assert_eq!(e.localization.validation.unwrap().authorized, 64);
        assert!(e.guarded.guard.validation.is_none());
        assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, 128);
        assert_eq!(token.descriptor(), d);
        let old = ctx.snapshot().unwrap();
        let (t, e) = j
            .begin_native_mna_adaptive_be_guard_localizer_v1(
                &mut permit,
                &shape,
                &program,
                token,
                NativeMnaAdaptiveBeControllerPolicyV1 { end_time: 0., ..p },
                g,
                loc(0.03125, 0),
                &NO,
            )
            .unwrap_err();
        token = t;
        assert_eq!(e.guarded.controller.stage, S::Start);
        assert_eq!(e.localization.validation.unwrap().authorized, 64);
        assert_eq!(e.guarded.guard.validation.unwrap().authorized, 64);
        assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, 256);
        other
            .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - 63, &NO)
            .unwrap();
        let old = ctx.snapshot().unwrap();
        let (t, e) = j
            .begin_native_mna_adaptive_be_guard_localizer_v1(
                &mut permit,
                &shape,
                &program,
                token,
                p,
                g,
                loc(0.03125, 0),
                &NO,
            )
            .unwrap_err();
        assert_eq!(t.descriptor(), d);
        assert_eq!(e.guarded.controller.stage, S::LocalizerValidate);
        assert_eq!(e.guarded.controller.active_work.unwrap().authorized, 0);
        assert!(e.localization.validation.is_none());
        assert_eq!(ctx.snapshot().unwrap(), old);
        assert_eq!(live(&ctx), base);
        drop(t);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4b_r_local_plan_local_decision_and_base_decision_one_short_real_lower() {
    // The second actual attempt is a crossing in the rising lane, clear
    // in the alternate-grid current lane. Either must retain the actual
    // old pair if the final base Decision has not sealed.
    for lane in 0..5 {
        let g = if lane >= 3 {
            guard(2, D::Rising, 23. / 8.)
        } else {
            guard(0, D::Rising, 2.)
        };
        let m = manual(g, &[0.5, 0.25], false);
        let next = m[1];
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
            ResourceRequestV1::ExplicitV1(limits(2)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        let other = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let mut cursor = begin(
                &j,
                &mut permit,
                &shape,
                &program,
                &guess,
                policy(false),
                g,
                loc(0.03125, 6),
            );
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
            let old_bracket = cursor.last_bracket();
            let old_ceiling = cursor.ceiling_time_bits();
            let old_cap = cursor.pending_mid_cap_bits();
            let old_desc = cursor.current().descriptor();
            let live0 = live(&ctx);
            let n = next.samples.iter().flatten().count() as u128;
            let before_local = next.work + 64 + 96 + 32 * n;
            let due = match lane {
                0 => 0,
                1 | 3 => before_local,
                _ => before_local + 64,
            };
            other
                .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - due - 63, &NO)
                .unwrap();
            let old = ctx.snapshot().unwrap();
            let e = j
                .advance_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap_err();
            let stage = match lane {
                0 => S::LocalizationPlan,
                1 | 3 => S::LocalizationDecision,
                _ => S::Decision,
            };
            assert_eq!(e.guarded.controller.stage, stage);
            assert!(
                matches!(e.guarded.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert_eq!(e.guarded.controller.active_work.unwrap().authorized, 0);
            assert_eq!(cursor.current().descriptor(), old_desc);
            assert!(cursor.older().is_none());
            assert_eq!(live(&ctx), live0);
            assert_eq!(cursor.last_bracket(), old_bracket);
            assert_eq!(cursor.pending_mid_cap_bits(), old_cap);
            assert_eq!(cursor.ceiling_time_bits(), old_ceiling);
            assert_eq!(e.localization.pending_mid_cap_bits, old_cap);
            assert_eq!(e.localization.ceiling_time_bits, old_ceiling);
            let c = cursor.counters();
            assert_eq!(
                (c.issued, c.completed, c.accepted, c.rejected),
                (
                    if lane == 0 { 1 } else { 2 },
                    if lane == 0 { 1 } else { 2 },
                    0,
                    0
                )
            );
            assert_eq!(
                e.localization.localization_attempts,
                if lane == 0 { 0 } else { 1 }
            );
            if lane == 0 {
                assert!(e.localization.plan.is_none() && e.localization.decision.is_none());
                assert_eq!(cursor.status(), LS::Stopped(C::LocalizationPlanFailure));
            } else {
                assert_eq!(e.guarded.controller.completed.trial, Some(next.trial));
                assert_guard(e.guarded.guard, &next);
                assert!(e.guarded.controller.completed.decision.is_none());
                assert!(e.localization.plan.unwrap().resume);
                if lane == 1 || lane == 3 {
                    assert!(e.localization.decision.is_none());
                    assert_eq!(cursor.status(), LS::Stopped(C::LocalizationDecisionFailure));
                } else {
                    assert_eq!(e.localization.decision.unwrap().work.authorized, 64);
                    assert_eq!(cursor.status(), LS::Stopped(C::DecisionFailure));
                }
            }
            let a = ctx.snapshot().unwrap();
            assert_eq!(a.work_spent - old.work_spent, due);
            assert_eq!(
                a.allocator_attempts - old.allocator_attempts,
                if lane == 0 { 0 } else { next.attempts }
            );
            assert_eq!(
                a.peak_resident_bytes,
                if lane == 0 {
                    old.peak_resident_bytes
                } else {
                    next.peak
                }
            );
            let t = j
                .advance_native_mna_adaptive_be_guard_localizer_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert!(t.localization.plan.is_none() && t.localization.decision.is_none());
            assert_eq!(ctx.snapshot().unwrap(), a);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
