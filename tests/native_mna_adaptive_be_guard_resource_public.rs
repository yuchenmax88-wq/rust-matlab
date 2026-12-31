//! Source-free independent resource/provenance gates for actual discrete state guard.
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
        minimum_h: 0.125,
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
use NativeMnaAdaptiveBeControllerStatusV1 as Status;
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
#[derive(Clone, Copy)]
struct ActualSample {
    desc: Desc,
    values: [f64; 3],
}
#[derive(Clone, Copy)]
struct Manual {
    knot: NativeMnaDriveNextKnotReceiptV1,
    trial: NativeMnaAdaptiveBeTrialReceiptV1,
    work: u128,
    attempts: u64,
    peak: u64,
    samples: [Option<ActualSample>; 3],
}
fn sample(t: &NativeMnaDrivenAcceptedStateV1<'_>) -> ActualSample {
    ActualSample {
        desc: t.descriptor(),
        values: t.as_slice().try_into().unwrap(),
    }
}
fn manual(reject: bool) -> Vec<Manual> {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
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
        for &target in if reject { &[1.][..] } else { &[0.5, 1.][..] } {
            let before = ctx.snapshot().unwrap();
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
            let mut samples = [Some(sample(&current)), None, None];
            match out {
                NativeMnaAdaptiveBeOutcomeV1::Accepted {
                    midpoint,
                    final_state,
                } => {
                    assert!(!reject);
                    samples[1] = Some(sample(&midpoint));
                    samples[2] = Some(sample(&final_state));
                    older = Some(midpoint);
                    current = final_state;
                }
                NativeMnaAdaptiveBeOutcomeV1::Rejected => assert!(reject),
            }
            let after = ctx.snapshot().unwrap();
            results.push(Manual {
                knot,
                trial,
                work: after.work_spent - before.work_spent,
                attempts: after.allocator_attempts - before.allocator_attempts,
                peak: after.peak_resident_bytes,
                samples,
            });
        }
        drop(current);
        drop(older);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    results
}
fn check_samples(
    r: NativeMnaAdaptiveBeGuardReceiptV1,
    m: &Manual,
    g: NativeMnaAdaptiveBeGuardV1,
    count: usize,
    cross: Option<(u8, u8)>,
) {
    assert!(r.validation.is_none());
    assert_eq!(r.samples.iter().flatten().count(), count);
    assert_eq!(r.crossing.map(|x| (x.left_sample, x.right_sample)), cross);
    for i in 0..3 {
        if i >= count {
            assert!(r.samples[i].is_none());
            continue;
        }
        let actual = r.samples[i].unwrap();
        let expected = m.samples[i].unwrap();
        let d = expected.desc.state;
        assert_eq!(
            (
                actual.lineage_id,
                actual.predecessor_lineage_id,
                actual.step_index,
                actual.time_bits,
                actual.x_owner_id
            ),
            (
                d.lineage_id,
                d.predecessor_lineage_id,
                d.step_index,
                d.time_bits,
                d.x_owner_id
            )
        );
        assert_eq!(
            actual.value_bits,
            expected.values[g.index as usize].to_bits()
        );
        assert_eq!(
            (
                actual.work.prepaid,
                actual.work.authorized,
                actual.work.unused,
                actual.work.actions
            ),
            (32, 32, 0, 1)
        );
    }
}
fn begin<'j>(
    j: &'j JobBudgetV1,
    permit: &mut NativeMnaAdaptiveBeGuardedControllerPermitV1,
    shape: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    p: NativeMnaAdaptiveBeControllerPolicyV1,
    g: NativeMnaAdaptiveBeGuardV1,
) -> NativeMnaAdaptiveBeGuardedControllerV1<'j> {
    let (initial, _) = j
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
    let d = initial.descriptor();
    let old = j.snapshot().unwrap();
    let (c, r) = j
        .begin_native_mna_adaptive_be_guarded_controller_v1(
            permit, shape, program, initial, p, g, &NO,
        )
        .unwrap();
    assert_eq!(
        (r.guard_validation.authorized, r.start.authorized),
        (64, 128)
    );
    assert_eq!(j.snapshot().unwrap().work_spent - old.work_spent, 192);
    assert_eq!(c.guard(), g);
    assert_eq!(c.current().descriptor(), d);
    assert!(c.older().is_none());
    c
}
#[test]
fn n4a_r_manual_real_guard_samples_first_second_clear_direction_and_units() {
    let m = manual(false);
    assert_eq!(m.len(), 2);
    let lanes = [
        (guard(0, D::Rising, 2.), 0, 2, Some((0, 1))),
        (guard(0, D::Rising, 4.), 0, 3, Some((1, 2))),
        (guard(0, D::Rising, 3.), 0, 2, Some((0, 1))), // exact right equality
        (guard(2, D::Rising, 2.), 0, 3, Some((1, 2))), // actual branch A coordinate
        (guard(0, D::Falling, 4.), 1, 2, Some((0, 1))), // prior accepted pair retained
        (guard(0, D::Rising, 6.), 2, 3, None),
        (guard(0, D::Rising, 1.), 2, 3, None), // starting equality is not crossing
    ];
    for (g, stop_at, last_count, cross) in lanes {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let p = policy(false);
            let mut cursor = begin(&j, &mut permit, &shape, &program, &guess, p, g);
            for (i, expected) in m.iter().enumerate() {
                let before = ctx.snapshot().unwrap();
                let prior = cursor.current().descriptor();
                let older = cursor
                    .older()
                    .map(NativeMnaDrivenAcceptedStateV1::descriptor);
                let base = live(&ctx);
                let h = cursor.next_h();
                let r = j
                    .advance_native_mna_adaptive_be_guarded_controller_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                let stopped = i == stop_at;
                let count = if stopped { last_count } else { 3 };
                check_samples(
                    r.guard,
                    expected,
                    g,
                    count,
                    if stopped { cross } else { None },
                );
                assert_eq!(r.controller.trial, Some(expected.trial));
                assert_eq!(r.controller.knot, Some(expected.knot));
                assert_eq!(r.controller.plan.unwrap().authorized, 64);
                assert_eq!(r.controller.candidates[0].unwrap().work.authorized, 32);
                assert_eq!(r.controller.decision.unwrap().authorized, 64);
                let a = ctx.snapshot().unwrap();
                assert_eq!(
                    a.work_spent - before.work_spent,
                    expected.work + 160 + 32 * count as u128
                );
                assert_eq!(
                    a.allocator_attempts - before.allocator_attempts,
                    expected.attempts
                );
                assert_eq!(a.peak_resident_bytes, expected.peak);
                let c = cursor.counters();
                assert_eq!(r.controller.counters, c);
                assert_eq!(
                    (c.issued, c.completed, c.accepted, c.rejected),
                    (
                        i as u64 + 1,
                        i as u64 + 1,
                        i as u64 + u64::from(!stopped),
                        0
                    )
                );
                if stopped {
                    assert_eq!(
                        r.controller.outcome,
                        Some(Outcome::Stopped(C::GuardCrossing))
                    );
                    assert_eq!(cursor.status(), Status::Stopped(C::GuardCrossing));
                    assert_eq!(cursor.current().descriptor(), prior);
                    assert_eq!(
                        cursor
                            .older()
                            .map(NativeMnaDrivenAcceptedStateV1::descriptor),
                        older
                    );
                    assert_eq!(cursor.next_h(), h);
                    assert_eq!(live(&ctx), base);
                    break;
                } else {
                    assert_eq!(r.controller.outcome, Some(Outcome::Accepted));
                    assert_eq!(
                        cursor.current().descriptor(),
                        expected.samples[2].unwrap().desc
                    );
                    assert_eq!(
                        cursor.older().unwrap().descriptor(),
                        expected.samples[1].unwrap().desc
                    );
                }
            }
            let before = ctx.snapshot().unwrap();
            let terminal = j
                .advance_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(terminal.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
            assert!(terminal.controller.trial.is_none() && terminal.controller.decision.is_none());
            assert_eq!(ctx.snapshot().unwrap(), before);
            if stop_at == 0 {
                // Genuine next explicit lower from the retained original consumes
                // different lineages; private guard candidates were never committed.
                let (current, older) = cursor.into_states();
                assert!(older.is_none());
                let (_, r) = j
                    .trial_native_mna_adaptive_be_v1(
                        permit.adaptive_mut(),
                        &shape,
                        &program,
                        &current,
                        0.25,
                        p.gmres,
                        p.nonlinear,
                        p.tolerance,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(r.steps[0].unwrap().lineage_id, 5);
                assert_eq!(r.steps[1].unwrap().lineage_id, 6);
                assert_eq!(r.steps[2].unwrap().lineage_id, 7);
            }
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4a_r_estimator_rejection_has_zero_guard_reads_work_and_no_new_owner() {
    let m = manual(true)[0];
    let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, program, guess, true);
        let p = policy(true);
        let g = guard(0, D::Rising, 2.);
        let mut cursor = begin(&j, &mut permit, &shape, &program, &guess, p, g);
        let old = ctx.snapshot().unwrap();
        let base = live(&ctx);
        let d = cursor.current().descriptor();
        let r = j
            .advance_native_mna_adaptive_be_guarded_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        assert_eq!(r.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
        assert_eq!(r.controller.trial, Some(m.trial));
        assert_eq!(r.controller.outcome, Some(Outcome::Rejected));
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - old.work_spent,
            m.work + 160
        );
        assert_eq!(
            ctx.snapshot().unwrap().allocator_attempts - old.allocator_attempts,
            m.attempts
        );
        assert_eq!(cursor.current().descriptor(), d);
        assert_eq!(live(&ctx), base);
        assert!(cursor.older().is_none());
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4a_r_invalid_guard_auth_before_validate_and_real_start_prefix() {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        slots(),
        &NO,
    )
    .unwrap();
    let (c2, mut foreign) = create_native_mna_adaptive_be_guarded_controller_context_v1(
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
        let fb = c2.snapshot().unwrap();
        let (t, e) = j
            .begin_native_mna_adaptive_be_guarded_controller_v1(
                &mut foreign,
                &shape,
                &program,
                token,
                p,
                guard(3, D::Rising, f64::NAN),
                &NO,
            )
            .unwrap_err();
        token = t;
        assert_eq!(token.descriptor(), d);
        assert_eq!(e.controller.stage, S::Entry);
        assert_eq!(e.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
        assert!(e.controller.active_work.is_none());
        assert_eq!(ctx.snapshot().unwrap(), before);
        assert_eq!(c2.snapshot().unwrap(), fb);
        let invalid = [
            (
                guard(3, D::Rising, f64::NAN),
                C::InvalidGuardCoordinate,
                Some(3),
            ),
            (
                NativeMnaAdaptiveBeGuardV1 {
                    unit: U::Ampere,
                    ..guard(0, D::Rising, f64::NAN)
                },
                C::InvalidGuardUnit,
                None,
            ),
            (
                guard(0, D::Rising, f64::INFINITY),
                C::InvalidGuardThreshold,
                Some(f64::INFINITY.to_bits()),
            ),
        ];
        for (g, code, raw_bits) in invalid {
            let old = ctx.snapshot().unwrap();
            let (t, e) = j
                .begin_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    token,
                    p,
                    g,
                    &NO,
                )
                .unwrap_err();
            token = t;
            assert_eq!(token.descriptor(), d);
            assert_eq!(e.controller.stage, S::GuardValidate);
            assert_eq!(
                e.controller.cause,
                NativeMnaAdaptiveBeControllerCauseV1::Input { code, raw_bits }
            );
            assert_eq!(e.controller.active_work.unwrap().authorized, 64);
            assert_eq!(e.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
            assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, 64);
            assert_eq!(
                ctx.snapshot().unwrap().allocator_attempts,
                old.allocator_attempts
            );
            assert_eq!(live(&ctx), base);
        }
        let old = ctx.snapshot().unwrap();
        let (t, e) = j
            .begin_native_mna_adaptive_be_guarded_controller_v1(
                &mut permit,
                &shape,
                &program,
                token,
                NativeMnaAdaptiveBeControllerPolicyV1 { end_time: 0., ..p },
                guard(0, D::Rising, -0.),
                &NO,
            )
            .unwrap_err();
        token = t;
        assert_eq!(token.descriptor(), d);
        assert_eq!(e.controller.stage, S::Start);
        assert_eq!(e.guard.validation.unwrap().authorized, 64);
        assert_eq!(e.controller.active_work.unwrap().authorized, 128);
        assert_eq!(ctx.snapshot().unwrap().work_spent - old.work_spent, 192);
        other
            .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - 63, &NO)
            .unwrap();
        let old = ctx.snapshot().unwrap();
        let (t, e) = j
            .begin_native_mna_adaptive_be_guarded_controller_v1(
                &mut permit,
                &shape,
                &program,
                token,
                p,
                guard(0, D::Rising, 2.),
                &NO,
            )
            .unwrap_err();
        assert_eq!(t.descriptor(), d);
        assert_eq!(e.controller.stage, S::GuardValidate);
        assert!(
            matches!(e.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        assert_eq!(e.controller.active_work.unwrap().authorized, 0);
        assert_eq!(e.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
        assert_eq!(ctx.snapshot().unwrap().work_spent, old.work_spent);
        assert_eq!(live(&ctx), base);
        drop(t);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
#[test]
fn n4a_r_exact_guard_reads_and_decision_one_short_after_true_lower() {
    let m = manual(false)[0];
    for lane in 0..5 {
        let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
            ResourceRequestV1::ExplicitV1(limits(2)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        let other = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let p = policy(false);
            let g = guard(0, D::Rising, if lane == 3 { 2. } else { 6. });
            let mut cursor = begin(&j, &mut permit, &shape, &program, &guess, p, g);
            let n = match lane {
                0 => 0,
                1 => 1,
                2 | 3 => 2,
                _ => 3,
            };
            let due = m.work + 96 + 32 * n as u128;
            let left = due + if lane < 3 { 31 } else { 63 };
            other
                .debit_work(LIMIT - ctx.snapshot().unwrap().work_spent - left, &NO)
                .unwrap();
            let before = ctx.snapshot().unwrap();
            let base = live(&ctx);
            let d = cursor.current().descriptor();
            let e = j
                .advance_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap_err();
            assert_eq!(
                e.controller.stage,
                if lane < 3 { S::GuardRead } else { S::Decision }
            );
            assert!(
                matches!(e.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert_eq!(e.controller.active_work.unwrap().authorized, 0);
            check_samples(
                e.guard,
                &m,
                g,
                n,
                if lane == 3 { Some((0, 1)) } else { None },
            );
            assert_eq!(e.controller.completed.trial, Some(m.trial));
            assert!(
                e.controller.completed.decision.is_none()
                    && e.controller.completed.outcome.is_none()
            );
            let c = cursor.counters();
            assert_eq!(
                (c.issued, c.completed, c.accepted, c.rejected),
                (1, 1, 0, 0)
            );
            assert_eq!(e.controller.completed.counters, c);
            assert_eq!(
                cursor.status(),
                Status::Stopped(if lane < 3 {
                    C::GuardFailure
                } else {
                    C::DecisionFailure
                })
            );
            assert_eq!(cursor.current().descriptor(), d);
            assert!(cursor.older().is_none());
            assert_eq!(live(&ctx), base);
            let after = ctx.snapshot().unwrap();
            assert_eq!(after.work_spent - before.work_spent, due);
            assert_eq!(
                after.allocator_attempts - before.allocator_attempts,
                m.attempts
            );
            assert_eq!(after.peak_resident_bytes, m.peak);
            let terminal = j
                .advance_native_mna_adaptive_be_guarded_controller_v1(
                    &mut permit,
                    &shape,
                    &program,
                    &mut cursor,
                    &NO,
                )
                .unwrap();
            assert_eq!(terminal.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
            assert_eq!(ctx.snapshot().unwrap(), after);
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4a_r_true_no_trial_knot_stop_and_guard_quote() {
    let base = quote_native_mna_adaptive_be_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
    )
    .unwrap();
    let q = quote_native_mna_adaptive_be_guarded_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
    )
    .unwrap();
    assert!(q.metadata.metadata_bytes >= base.metadata.metadata_bytes);
    let (ctx, mut permit) = create_native_mna_adaptive_be_guarded_controller_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, program, guess, false);
        let p = NativeMnaAdaptiveBeControllerPolicyV1 {
            minimum_h: 0.75,
            initial_h: 0.75,
            maximum_h: 1.,
            ..policy(false)
        };
        let mut cursor = begin(
            &j,
            &mut permit,
            &shape,
            &program,
            &guess,
            p,
            guard(0, D::Rising, -0.),
        );
        assert_eq!(cursor.guard().threshold.to_bits(), (-0f64).to_bits());
        let old = ctx.snapshot().unwrap();
        let knot = j
            .next_native_mna_drive_knot_v1(permit.drive_pwl(), &program, 0., &NO)
            .unwrap();
        let mid = ctx.snapshot().unwrap();
        let base = live(&ctx);
        let d = cursor.current().descriptor();
        let r = j
            .advance_native_mna_adaptive_be_guarded_controller_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        assert_eq!(r.guard, NativeMnaAdaptiveBeGuardReceiptV1::default());
        assert_eq!(r.controller.knot, Some(knot));
        assert!(r.controller.trial.is_none() && r.controller.decision.is_none());
        assert_eq!(r.controller.outcome, Some(Outcome::Stopped(C::MinStep)));
        assert_eq!(cursor.status(), Status::Stopped(C::MinStep));
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - mid.work_spent,
            mid.work_spent - old.work_spent + 64
        );
        assert_eq!(
            ctx.snapshot().unwrap().allocator_attempts,
            mid.allocator_attempts
        );
        assert_eq!(cursor.current().descriptor(), d);
        assert_eq!(live(&ctx), base);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
}
