//! N4c2a prereg: independent actual lower/guard endpoint resource gates.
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
use NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1 as LS;
type LP = NativeMnaAdaptiveBeGuardLocalizerPolicyV1;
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
}
fn manual(
    g: NativeMnaAdaptiveBeGuardV1,
    targets: &[f64],
    p: NativeMnaAdaptiveBeControllerPolicyV1,
    reject: bool,
) -> Vec<Manual> {
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let mut results = Vec::new();
    {
        fixture!(j, shape, program, guess, false);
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
            });
        }
        drop(current);
        drop(older);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    results
}
// This fixture mirrors the explicit real authority/policy arguments of the public begin API.
#[allow(clippy::too_many_arguments)]
fn begin<'j>(
    j: &'j JobBudgetV1,
    permit: &mut NativeMnaAdaptiveBeGuardEndpointLocalizerPermitV1,
    shape: &NativeMnaStructureV1<'j>,
    program: &NativeMnaDriveProgramV1<'_, 'j>,
    guess: &PinnedF64V1<'j>,
    p: NativeMnaAdaptiveBeControllerPolicyV1,
    g: NativeMnaAdaptiveBeGuardV1,
    l: LP,
) -> NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j> {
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
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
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
    assert!(c.pending_endpoint().is_none());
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
fn endpoint_policy(h: f64, attempts: u64, reject: bool) -> NativeMnaAdaptiveBeControllerPolicyV1 {
    let mut p = policy(false);
    p.initial_h = h;
    p.maximum_h = h;
    p.max_total_attempts = attempts;
    if reject {
        p.tolerance.absolute_a = 0.0001;
    }
    p
}
fn fee(m: &Manual) -> u128 {
    // Real lower plus one local plan, base plan/grid and decision, plus actual
    // guard reads and local decision only on estimator acceptance.
    m.work
        + 64
        + 64
        + 32
        + 64
        + 32 * m.samples.iter().flatten().count() as u128
        + if m.samples[0].is_some() { 64 } else { 0 }
}
#[test]
fn n4c2a_r_true_fine_pair_first_leg_replay_disappearance_and_caps() {
    // (coordinate,threshold,h,local-width,max-local,max-global,actual target list,status)
    let lanes = [
        (0, 2., 0.125, 0.0625, 0, 1, &[0.125][..], LS::EndpointReady),
        (
            0,
            1.5,
            0.125,
            0.0625,
            1,
            2,
            &[0.125, 0.0625][..],
            LS::EndpointReady,
        ),
        (
            0,
            1.5,
            0.125,
            0.0625,
            0,
            8,
            &[0.125][..],
            LS::Stopped(C::LocalizationLimit),
        ),
        (
            0,
            1.5,
            0.125,
            0.0625,
            4,
            1,
            &[0.125][..],
            LS::Stopped(C::AttemptLimit),
        ),
        (
            2,
            27. / 16.,
            0.5,
            0.25,
            1,
            2,
            &[0.5, 0.25][..],
            LS::RefinedIntervalClear,
        ),
    ];
    for (index, threshold, h, width, local_cap, total, targets, expected) in lanes {
        let g = guard(index, D::Rising, threshold);
        let p = endpoint_policy(h, total, false);
        let m = manual(g, targets, p, false);
        let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
            ResourceRequestV1::ExplicitV1(limits(1)),
            slots(),
            &NO,
        )
        .unwrap();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        {
            fixture!(j, shape, program, guess, false);
            let mut cursor = begin(
                &j,
                &mut permit,
                &shape,
                &program,
                &guess,
                p,
                g,
                loc(width, local_cap),
            );
            let prior = cursor.current().descriptor();
            let base = live(&ctx);
            let mut cap = None;
            let mut resume = false;
            let mut historical = None;
            for (i, mm) in m.iter().enumerate() {
                let before = ctx.snapshot().unwrap();
                let r = j
                    .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                assert_eq!(r.status, cursor.status());
                assert_eq!(r.localizer.guarded.controller.trial, Some(mm.trial));
                assert_eq!(r.localizer.guarded.controller.knot, Some(mm.knot));
                assert_eq!(r.localizer.guarded.controller.plan.unwrap().authorized, 64);
                assert_eq!(
                    r.localizer.guarded.controller.candidates[0]
                        .unwrap()
                        .work
                        .authorized,
                    32
                );
                assert_eq!(
                    r.localizer.guarded.controller.decision.unwrap().authorized,
                    64
                );
                let plan = r.localizer.localization.plan.unwrap();
                assert_eq!(
                    (plan.work.authorized, plan.cap_time_bits, plan.resume),
                    (64, cap, resume)
                );
                assert_guard(r.localizer.guarded.guard, mm);
                let after = ctx.snapshot().unwrap();
                assert_eq!(after.work_spent - before.work_spent, fee(mm));
                assert_eq!(
                    after.allocator_attempts - before.allocator_attempts,
                    mm.attempts
                );
                assert_eq!(
                    after.allocator_returns - before.allocator_returns,
                    mm.attempts
                );
                if r.status == LS::EndpointReady {
                    let held = cursor.pending_endpoint().unwrap();
                    let rr = r.retained.unwrap();
                    let gm = r.localizer.guarded.guard.samples[1].unwrap();
                    let gf = r.localizer.guarded.guard.samples[2].unwrap();
                    assert_eq!(
                        (
                            held.midpoint_descriptor().state.lineage_id,
                            held.endpoint_descriptor().state.lineage_id,
                            held.midpoint_values().owner_id(),
                            held.endpoint_values().owner_id()
                        ),
                        (gm.lineage_id, gf.lineage_id, gm.x_owner_id, gf.x_owner_id)
                    );
                    assert_eq!(
                        (
                            rr.midpoint_lineage_id,
                            rr.endpoint_lineage_id,
                            rr.midpoint_owner_id,
                            rr.endpoint_owner_id
                        ),
                        (gm.lineage_id, gf.lineage_id, gm.x_owner_id, gf.x_owner_id)
                    );
                    assert_eq!(held.midpoint_descriptor().program, program.descriptor());
                    assert_eq!(held.endpoint_descriptor().program, program.descriptor());
                    assert_eq!(
                        held.endpoint_descriptor().state.predecessor_lineage_id,
                        Some(gm.lineage_id)
                    );
                    assert_eq!(
                        held.midpoint_descriptor().state.predecessor_lineage_id,
                        Some(prior.state.lineage_id)
                    );
                    assert_eq!(cursor.current().descriptor(), prior);
                    assert!(cursor.older().is_none());
                    assert_eq!(
                        live(&ctx),
                        (
                            base.0
                                + held.midpoint_values().capacity_bytes()
                                + held.endpoint_values().capacity_bytes(),
                            base.1,
                            base.2 + 2,
                            base.3 + 2,
                            base.4
                        )
                    );
                    if index == 0 && threshold == 2. {
                        assert_eq!(held.midpoint_as_slice(), &[1.5, -83. / 32., 35. / 32.]);
                        assert_eq!(held.endpoint_as_slice(), &[2., -103. / 32., 39. / 32.]);
                    } else {
                        assert_eq!(held.midpoint_as_slice(), &[1.25, -293. / 128., 133. / 128.]);
                        assert_eq!(held.endpoint_as_slice(), &[1.5, -331. / 128., 139. / 128.]);
                        assert_ne!(held.endpoint_as_slice()[2], 35. / 32.);
                    }
                } else {
                    assert!(r.retained.is_none() && cursor.pending_endpoint().is_none());
                    if mm.cross.is_some() {
                        assert_eq!(live(&ctx), base);
                        assert_eq!(cursor.current().descriptor(), prior);
                        assert!(cursor.older().is_none());
                    }
                    if mm.cross.is_none() {
                        assert_eq!(cursor.current().as_slice()[2], 13. / 8.);
                        assert_eq!(cursor.older().unwrap().as_slice()[2], 5. / 4.);
                        assert_eq!(cursor.last_bracket(), historical);
                    }
                }
                if mm.cross.is_some() {
                    historical = cursor.last_bracket();
                }
                if i + 1 < targets.len() {
                    assert_eq!(cursor.status(), LS::Ready);
                }
                cap = cursor.pending_mid_cap_bits().or(cursor.ceiling_time_bits());
                resume = mm.cross.is_some();
            }
            assert_eq!(cursor.status(), expected);
            assert_eq!(cursor.counters().issued, targets.len() as u64);
            assert_eq!(cursor.counters().completed, targets.len() as u64);
            if expected == LS::EndpointReady {
                assert_eq!(cursor.counters().accepted, 0);
                let before = ctx.snapshot().unwrap();
                let d = cursor.pending_endpoint().unwrap().endpoint_descriptor();
                let r = j
                    .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                        &mut permit,
                        &shape,
                        &program,
                        &mut cursor,
                        &NO,
                    )
                    .unwrap();
                assert!(r.retained.is_none());
                assert_eq!(r.status, LS::EndpointReady);
                assert_eq!(ctx.snapshot().unwrap(), before);
                {
                    let ord2 = j.import_u64(&[0], &NO).unwrap().0;
                    let times2 = j.import_f64(&[0., 0.5, 1., 2.], &NO).unwrap().0;
                    let vals2 = j.import_f64(&[1., 5., 1., 1.], &NO).unwrap().0;
                    let (wrong, _) = j
                        .bind_native_mna_drive_program_v1(&shape, &ord2, &times2, &vals2, &NO)
                        .unwrap();
                    let before_wrong = ctx.snapshot().unwrap();
                    let e = j
                        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                            &mut permit,
                            &shape,
                            &wrong,
                            &mut cursor,
                            &NO,
                        )
                        .unwrap_err();
                    assert_eq!(e.localizer.guarded.controller.stage, S::Bind);
                    assert_eq!(e.status, LS::EndpointReady);
                    assert_eq!(cursor.pending_endpoint().unwrap().endpoint_descriptor(), d);
                    assert_eq!(ctx.snapshot().unwrap(), before_wrong);
                }
                let (old, older, pend) = cursor.into_parts();
                assert_eq!(old.descriptor(), prior);
                assert!(older.is_none());
                let pp = pend.unwrap();
                assert_eq!(pp.endpoint_descriptor(), d);
                drop(pp);
                assert_eq!(live(&ctx), base);
                drop(old);
            } else {
                drop(cursor);
            }
        }
        assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    }
}
#[test]
fn n4c2a_r_base_decision_one_short_and_estimator_reject() {
    let g = guard(0, D::Rising, 2.);
    let p = endpoint_policy(0.125, 1, false);
    let m = manual(g, &[0.125], p, false)[0];
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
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
            p,
            g,
            loc(0.0625, 0),
        );
        let prior = cursor.current().descriptor();
        let base = live(&ctx);
        other
            .debit_work(
                LIMIT - ctx.snapshot().unwrap().work_spent - fee(&m) + 1,
                &NO,
            )
            .unwrap();
        let before = ctx.snapshot().unwrap();
        let e = j
            .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap_err();
        assert_eq!(e.localizer.guarded.controller.stage, S::Decision);
        assert!(
            matches!(e.localizer.guarded.controller.cause,NativeMnaAdaptiveBeControllerCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
        );
        assert_eq!(
            e.localizer
                .guarded
                .controller
                .active_work
                .unwrap()
                .authorized,
            0
        );
        assert_eq!(
            e.localizer.localization.decision.unwrap().proposed_status,
            NativeMnaAdaptiveBeGuardLocalizerStatusV1::Localized
        );
        assert_eq!(
            e.localizer.guarded.controller.completed.trial,
            Some(m.trial)
        );
        assert_guard(e.localizer.guarded.guard, &m);
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - before.work_spent,
            fee(&m) - 64
        );
        assert!(cursor.pending_endpoint().is_none());
        assert_eq!(cursor.current().descriptor(), prior);
        assert_eq!(live(&ctx), base);
    }
    assert_eq!(live(&ctx), (0, 0, 0, 0, 0));
    let p = endpoint_policy(0.125, 1, true);
    let m = manual(g, &[0.125], p, true)[0];
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(
        ResourceRequestV1::ExplicitV1(limits(1)),
        slots(),
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    {
        fixture!(j, shape, program, guess, false);
        let mut cursor = begin(
            &j,
            &mut permit,
            &shape,
            &program,
            &guess,
            p,
            g,
            loc(0.0625, 1),
        );
        let base = live(&ctx);
        let before = ctx.snapshot().unwrap();
        let r = j
            .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
                &mut permit,
                &shape,
                &program,
                &mut cursor,
                &NO,
            )
            .unwrap();
        assert!(r.retained.is_none() && cursor.pending_endpoint().is_none());
        assert_eq!(r.localizer.guarded.guard.samples, [None; 3]);
        assert!(r.localizer.localization.decision.is_none());
        assert_eq!(cursor.counters().rejected, 1);
        assert_eq!(live(&ctx), base);
        assert_eq!(
            ctx.snapshot().unwrap().work_spent - before.work_spent,
            fee(&m)
        );
    }
}
#[test]
fn n4c2a_r_metadata_exact_and_one_short() {
    let req = ResourceRequestV1::ExplicitV1(limits(1));
    let q = quote_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(req, slots()).unwrap();
    let mut s = slots();
    s.metadata_bytes = q.metadata.metadata_bytes;
    assert!(create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(req, s, &NO).is_ok());
    s.metadata_bytes -= 1;
    assert!(
        matches!(create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1(req,s,&NO),Err(e)if e.code==ResourceLedgerCodeV1::MetadataLimit)
    );
}
