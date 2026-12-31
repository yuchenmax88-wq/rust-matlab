//! Post-implementation independent N4d1 scale diagnostic: true connected MNA
//! with 50k non-ground capacitors, a changing guard and explicit Event handoff.
//! No timing, continuous-event or general convergence claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const N: u64 = 100_000;
const HIGH: u64 = 54_048;
const U: u64 = 150_000;
const D: u64 = 404_054;
const X: u64 = u64::MAX;
fn q(i: u64) -> i32 {
    if i < HIGH { 2 } else { 1 }
}
fn offset(i: u64) -> i32 {
    if i.is_multiple_of(2) { 1 } else { 0 }
}
fn prev(i: u64) -> u64 {
    (i + N - 1) % N
}
fn next(i: u64) -> u64 {
    (i + 1) % N
}
// Exactly authored conductances as eighth-Siemens sums of actual
// power-of-two resistors (not rounded reciprocals of 7/8 or 5/4).
fn edge8(i: u64) -> u32 {
    if i == HIGH - 1 || i == N - 1 {
        2
    } else if i < HIGH - 1 {
        if i.is_multiple_of(2) { 7 } else { 1 }
    } else {
        4
    }
}
fn shunt8(i: u64) -> u32 {
    16 - edge8(prev(i)) - edge8(i)
}
fn resistors(raw: &mut Vec<u64>, par: &mut Vec<f64>, a: u64, b: u64, g8: u32) {
    for bit in 0..5 {
        let weight = 1 << bit;
        if g8 & weight != 0 {
            raw.extend([0, a, b, X, X]);
            par.push(8. / f64::from(weight));
        }
    }
}
fn v2(i: u64, s2: i32) -> i32 {
    2 * offset(i) + s2 * q(i)
}
fn drive16(i: u64, s2: i32) -> i32 {
    16 * v2(i, s2) - (edge8(prev(i)) as i32) * v2(prev(i), s2) - (edge8(i) as i32) * v2(next(i), s2)
}
fn solution(s2: i32) -> Vec<f64> {
    let mut v: Vec<_> = (0..N).map(|i| f64::from(v2(i, s2)) / 2.).collect();
    v.resize(U as usize, 0.);
    v
}
fn check_state(x: &[f64], s2: i32) {
    assert_eq!(x.len(), U as usize);
    for (i, &v) in x[..N as usize].iter().enumerate() {
        assert_eq!(v, f64::from(v2(i as u64, s2)) / 2., "node {i}");
    }
    assert!(x[N as usize..].iter().all(|i| *i == 0.));
    for i in (0..N as usize).step_by(2) {
        assert_eq!(x[i] - x[i + 1], 1.);
    }
}
fn physical(p: NativeMnaPhysicalReceiptV1, power: f64, h: Option<f64>) {
    assert_eq!(p.source_delivered_w, power);
    assert_eq!(p.resistor_absorbed_w, power);
    assert_eq!(p.capacitor_absorbed_w, 0.);
    assert_eq!(p.inductor_absorbed_w, 0.);
    assert_eq!(p.capacitor_stored_j, 25_000.);
    assert_eq!(p.inductor_stored_j, 0.);
    assert_eq!(p.max_kcl_a, 0.);
    assert_eq!(p.max_kcl_relative, 0.);
    assert_eq!(p.max_storage_relative, 0.);
    assert_eq!(p.power_balance_w, 0.);
    if let Some(h) = h {
        let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = p.energy else {
            panic!("actual BE audit required")
        };
        assert_eq!(e.source_work_j, power * h);
        assert_eq!(e.resistor_work_j, power * h);
        assert_eq!(e.capacitor_change_j, 0.);
        assert_eq!(e.capacitor_be_damping_j, 0.);
        assert_eq!(e.energy_balance_j, 0.);
    } else {
        assert_eq!(p.energy, None);
    }
}

#[test]
#[ignore = "explicit 100k connected checked endpoint, transition and fresh clear macro"]
fn transition_scale_connected_100k_actual_two_commits_and_fresh_macro() {
    let l = ResourceLimitsV1 {
        resident_bytes: 1 << 30,
        work_credits: 100_000_000_000,
        payload_bytes: 512 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: 1_000_000,
    };
    let (ctx, mut permit) = create_native_mna_adaptive_be_guard_transition_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        slots,
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(l, &NO).unwrap();
    let mut raw = Vec::with_capacity((5 * D) as usize);
    let mut par = Vec::with_capacity((D + N / 2) as usize);
    let mut ord = Vec::with_capacity(N as usize);
    // Proof of exact eigenvector before any production calculation.
    assert_eq!(
        (0..N).map(|i| i64::from(q(i).pow(2))).sum::<i64>(),
        512 * 512
    );
    for i in 0..N {
        assert_eq!(
            16 * q(i) - (edge8(prev(i)) as i32) * q(prev(i)) - (edge8(i) as i32) * q(next(i)),
            8 * q(i)
        );
        resistors(&mut raw, &mut par, i, next(i), edge8(i));
        resistors(&mut raw, &mut par, i, N, shunt8(i));
    }
    for i in (0..N).step_by(2) {
        assert_eq!(q(i), q(i + 1));
        raw.extend([4, i, i + 1, X, X]);
        par.extend([1., 1.]);
    }
    for i in 0..N {
        ord.push((raw.len() / 5) as u64);
        raw.extend([2, N, i, X, X]);
        par.push(0.); // real drive overrides this authored value
    }
    assert_eq!(raw.len(), (5 * D) as usize);
    let records = job.import_u64(&raw, &NO).unwrap().0;
    let params = job.import_f64(&par, &NO).unwrap().0;
    drop(raw);
    drop(par);
    let source = job
        .bind_native_mna_source_v1(N, &records, &params, &NO)
        .unwrap();
    let s = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = s.receipt();
    assert_eq!(
        (sr.source.nodes, sr.source.devices, sr.source.unknowns),
        (N, D, U)
    );
    let ptr = s.col_ptr().as_slice();
    let rows = s.row_idx().as_slice();
    for i in 0..N {
        let col = &rows[ptr[i as usize] as usize..ptr[i as usize + 1] as usize];
        assert!(col.binary_search(&prev(i)).is_ok());
        assert!(col.binary_search(&next(i)).is_ok());
    }
    assert!(s.branch_kinds().unwrap().as_slice().iter().all(|&v| v == 4));
    let ord = job.import_u64(&ord, &NO).unwrap().0;
    let ts = job.import_f64(&[0., 0.5], &NO).unwrap().0;
    let mut table = Vec::with_capacity(2 * N as usize);
    for s2 in [2, 10] {
        table.extend((0..N).map(|i| f64::from(drive16(i, s2)) / 16.));
    }
    let table = job.import_f64(&table, &NO).unwrap().0;
    let (program, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &table, &NO)
        .unwrap();
    // Right program is a genuine new owner roster, constant algebraic scale3.
    let mut right_table = Vec::with_capacity(2 * N as usize);
    for _ in 0..2 {
        right_table.extend((0..N).map(|i| f64::from(drive16(i, 6)) / 16.));
    }
    let right_table = job.import_f64(&right_table, &NO).unwrap().0;
    let (right, _) = job
        .bind_native_mna_drive_program_v1(&s, &ord, &ts, &right_table, &NO)
        .unwrap();
    let g0 = job.import_f64(&solution(2), &NO).unwrap().0;
    // Independent exact OLD fine guess, not fabricated accepted history:
    // forces a real new q-direction under right S3 rather than adequate repin.
    let event_guess = job.import_f64(&solution(4), &NO).unwrap().0;
    // Row-normalized J diag max=2 on KCL rows. With direction [q,0],
    // C rows vanish (same q on both terminals), A[q,0]=[q/2,0].
    // Norm of [q,0]=512, so the real one-step GMRES is expected exact.
    let gm = GmresPolicyV1 {
        restart: 1,
        max_iterations: 1,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    };
    let nl = NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 0.,
            absolute_v: 0.,
        },
        scales: NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 1,
        max_backtracks_per_direction: 0,
    };
    let (initial, ir) = job
        .accept_native_mna_driven_initial_v1(
            permit
                .endpoint_event_mut()
                .endpoint_mut()
                .adaptive_mut()
                .driven_mut(),
            &s,
            &g0,
            &program,
            0.,
            gm,
            nl,
            &NO,
        )
        .unwrap();
    check_state(initial.as_slice(), 2);
    physical(ir.acceptance.physical.physical, 516_192., None);
    let prior = initial.descriptor();
    drop(g0);
    let policy = NativeMnaAdaptiveBeControllerPolicyV1 {
        minimum_h: 1. / 64.,
        initial_h: 1. / 8.,
        maximum_h: 1. / 2.,
        end_time: 1. / 2.,
        max_total_attempts: 1,
        max_consecutive_rejections: 1,
        gmres: gm,
        nonlinear: nl,
        tolerance: NativeMnaAdaptiveBeToleranceV1 {
            absolute_v: 1. / 8.,
            absolute_a: 1.,
            relative: 0.,
        },
    };
    let guard = NativeMnaAdaptiveBeGuardV1 {
        index: N - 1,
        unit: NativeMnaAdaptiveBeUnitV1::Voltage,
        direction: NativeMnaAdaptiveBeGuardDirectionV1::Rising,
        threshold: 7. / 4.,
    };
    let (mut c, _) = job
        .begin_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_event_mut().endpoint_mut(),
            &s,
            &program,
            initial,
            policy,
            guard,
            NativeMnaAdaptiveBeGuardLocalizerPolicyV1 {
                time_tolerance: 1. / 16.,
                max_localization_attempts: 0,
            },
            &NO,
        )
        .unwrap();
    let pre = ctx.snapshot().unwrap();
    let r = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_event_mut().endpoint_mut(),
            &s,
            &program,
            &mut c,
            &NO,
        )
        .unwrap();
    assert_eq!(
        r.status,
        NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1::EndpointReady
    );
    assert_eq!(
        r.localizer
            .guarded
            .guard
            .crossing
            .map(|e| (e.left_sample, e.right_sample)),
        Some((1, 2))
    );
    let samples = r.localizer.guarded.guard.samples.map(Option::unwrap);
    assert_eq!(
        samples.map(|z| z.value_bits),
        [1f64.to_bits(), 1.5f64.to_bits(), 2f64.to_bits()]
    );
    assert_eq!(
        samples.map(|z| z.time_bits),
        [
            0f64.to_bits(),
            (1f64 / 16.).to_bits(),
            (1f64 / 8.).to_bits()
        ]
    );
    let bracket = c.last_bracket().unwrap();
    assert_eq!(bracket.left, samples[1]);
    assert_eq!(bracket.right, samples[2]);
    assert_eq!(bracket.width_upper_bits, (1f64 / 16.).to_bits());
    let t = r.localizer.guarded.controller.trial.unwrap();
    assert_eq!(t.checked_coordinates, U);
    assert!(t.publication.is_some() && t.comparison.is_some());
    let steps = t.steps.map(Option::unwrap);
    // Real correction (not merely an adequate static endpoint), at all
    // three accepted lower BE solves. Fine and coarse coincide for this
    // independently designed storage equilibrium under a varying algebraic drive.
    for (i, step) in steps.iter().enumerate() {
        assert_eq!(
            step.sample_kind,
            NativeMnaAdaptiveBeSampleKindV1::Interpolated
        );
        assert_eq!((step.lower_knot_index, step.upper_knot_index), (0, 1));
        assert_eq!(
            step.disposition,
            NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
        );
        assert_eq!(step.nonlinear_counts.directions_completed, 1);
        assert_eq!(step.nonlinear_counts.accepted_iterations, 1);
        let (p, h) = if i == 1 {
            (920_896., 1. / 16.)
        } else {
            (1_456_672., if i == 0 { 1. / 8. } else { 1. / 16. })
        };
        physical(step.physical, p, Some(h));
    }
    let held = c.pending_endpoint().unwrap();
    check_state(held.midpoint_as_slice(), 3);
    check_state(held.endpoint_as_slice(), 4);
    check_state(c.current().as_slice(), 2);
    assert_eq!(c.current().descriptor(), prior);
    assert!(c.older().is_none());
    let md = held.midpoint_descriptor();
    let fd = held.endpoint_descriptor();
    assert_eq!(
        (md.state.lineage_id, fd.state.lineage_id),
        (steps[1].lineage_id, steps[2].lineage_id)
    );
    assert_eq!(
        (
            md.state.predecessor_lineage_id,
            fd.state.predecessor_lineage_id
        ),
        (Some(prior.state.lineage_id), Some(md.state.lineage_id))
    );
    assert_eq!((md.state.step_index, fd.state.step_index), (1, 2));
    assert_eq!(
        (md.state.x_owner_id, fd.state.x_owner_id),
        (steps[1].x_owner_id, steps[2].x_owner_id)
    );
    assert_eq!(
        (
            held.midpoint_values().owner_id(),
            held.endpoint_values().owner_id()
        ),
        (md.state.x_owner_id, fd.state.x_owner_id)
    );
    assert_eq!(
        (md.program, fd.program),
        (program.descriptor(), program.descriptor())
    );
    let retained = r.retained.unwrap();
    assert_eq!(
        (retained.midpoint_lineage_id, retained.endpoint_lineage_id),
        (md.state.lineage_id, fd.state.lineage_id)
    );
    assert_eq!(
        (retained.midpoint_owner_id, retained.endpoint_owner_id),
        (md.state.x_owner_id, fd.state.x_owner_id)
    );
    assert_ne!(steps[0].x_owner_id, md.state.x_owner_id);
    assert_ne!(steps[0].x_owner_id, fd.state.x_owner_id);
    assert_eq!(
        (md.state.time_bits, fd.state.time_bits),
        (samples[1].time_bits, samples[2].time_bits)
    );
    assert_eq!(
        (md.state.h_bits, fd.state.h_bits),
        (Some((1f64 / 16.).to_bits()), Some((1f64 / 16.).to_bits()))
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
    assert_eq!(post.live_pin_slots, pre.live_pin_slots + 2);
    assert_eq!(
        post.committed_bytes,
        pre.committed_bytes
            + held.midpoint_values().capacity_bytes()
            + held.endpoint_values().capacity_bytes()
    );
    assert_eq!(post.live_reservations, pre.live_reservations);
    let rep = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_event_mut().endpoint_mut(),
            &s,
            &program,
            &mut c,
            &NO,
        )
        .unwrap();
    assert!(rep.retained.is_none() && rep.localizer.guarded.controller.trial.is_none());
    assert_eq!(ctx.snapshot().unwrap().work_spent, post.work_spent);
    // Consume the ACTUAL checked pair, never manufacture a token from
    // the independent coordinates. The fine's unchanged C state is the
    // actual prior for the common Event residual/physical audit.
    let before = ctx.snapshot().unwrap();
    let mut fresh = transition(
        &job,
        &mut permit,
        &s,
        &event_guess,
        &program,
        &right,
        c,
        gm,
        nl,
        bracket,
        prior,
        md,
        fd,
    );
    check_state(fresh.current().as_slice(), 6);
    check_state(event_guess.as_slice(), 4);
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        after.committed_bytes
            + prior.state.capacity_bytes
            + md.state.capacity_bytes
            + fd.state.capacity_bytes,
        before.committed_bytes + fresh.current().values().capacity_bytes()
    );
    assert_eq!(after.live_owners + 3, before.live_owners + 1);
    assert_eq!(after.live_pin_slots + 3, before.live_pin_slots + 1);
    assert_eq!(before.live_reservations, after.live_reservations);
    assert_eq!(before.pending_bytes, after.pending_bytes);
    assert!(after.work_spent > before.work_spent);
    fresh_macro(&ctx, &job, &mut permit, &s, &right, &mut fresh);
    println!(
        "Scale N4d1: {N} connected nodes / {D} real components / {U} unknowns, genuine Event and fresh start, subsequent explicit full macro, 25kJ unchanged C storage, source/resistor 2921440 W"
    );
}

// Isolate the large consuming Result from setup, without changing a test
// thread stack size or constructing any alternative numerical authority.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn transition<'j>(
    job: &'j JobBudgetV1,
    permit: &mut NativeMnaAdaptiveBeGuardTransitionPermitV1,
    s: &NativeMnaStructureV1<'j>,
    guess: &PinnedF64V1<'j>,
    old: &NativeMnaDriveProgramV1<'_, 'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    cursor: NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>,
    gm: GmresPolicyV1,
    nl: NativeMnaNonlinearPolicyV1,
    bracket: NativeMnaAdaptiveBeGuardLocalizerBracketV1,
    prior: NativeMnaDrivenAcceptedStateDescriptorV1,
    md: NativeMnaDrivenAcceptedStateDescriptorV1,
    fd: NativeMnaDrivenAcceptedStateDescriptorV1,
) -> NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j> {
    let plan = NativeMnaAdaptiveBeGuardTransitionPlanV1 {
        event_gmres: gm,
        event_nonlinear: nl,
        restart_policy: NativeMnaAdaptiveBeControllerPolicyV1 {
            minimum_h: 1. / 64.,
            initial_h: 1. / 8.,
            maximum_h: 1. / 8.,
            end_time: 1. / 4.,
            max_total_attempts: 1,
            max_consecutive_rejections: 1,
            gmres: gm,
            nonlinear: nl,
            tolerance: NativeMnaAdaptiveBeToleranceV1 {
                absolute_v: 1. / 8.,
                absolute_a: 1.,
                relative: 0.,
            },
        },
        restart_guard: NativeMnaAdaptiveBeGuardV1 {
            index: N - 1,
            unit: NativeMnaAdaptiveBeUnitV1::Voltage,
            direction: NativeMnaAdaptiveBeGuardDirectionV1::Rising,
            threshold: 4.,
        },
        restart_localization_policy: NativeMnaAdaptiveBeGuardLocalizerPolicyV1 {
            time_tolerance: 1. / 16.,
            max_localization_attempts: 0,
        },
    };
    let (fresh, r) = job
        .transition_native_mna_adaptive_be_guard_endpoint_event_v1(
            permit, s, guess, old, right, cursor, plan, &NO,
        )
        .unwrap();
    assert_eq!(r.plan, plan);
    let b = r.restart;
    assert_eq!(
        (
            b.validation.authorized,
            b.guarded.guard_validation.authorized,
            b.guarded.start.authorized
        ),
        (64, 64, 128)
    );
    for w in [b.validation, b.guarded.guard_validation, b.guarded.start] {
        assert_eq!(w.authorized, w.prepaid);
        assert_eq!(w.unused, 0);
        assert_eq!(w.actions, 1);
    }
    assert_eq!(
        fresh.status(),
        NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1::Ready
    );
    assert_eq!(fresh.next_h(), 1. / 8.);
    assert_eq!(fresh.guard(), plan.restart_guard);
    let k = fresh.counters();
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
    assert!(
        fresh.older().is_none()
            && fresh.pending_endpoint().is_none()
            && fresh.last_bracket().is_none()
            && fresh.ceiling_time_bits().is_none()
            && fresh.pending_mid_cap_bits().is_none()
    );
    let ev = fresh.current();
    let r = r.event;
    assert_eq!(r.bracket, bracket);
    assert_eq!(r.event.previous_program, old.descriptor());
    assert_eq!(r.event.acceptance.program, right.descriptor());
    assert_ne!(
        old.descriptor().drive_owner_ids,
        right.descriptor().drive_owner_ids
    );
    let d = ev.descriptor();
    let a = r.event.acceptance.acceptance;
    assert_eq!(d.program, right.descriptor());
    assert_eq!(d.state, a.state);
    assert_eq!(d.state.method, NativeMnaEvaluationMethodV1::Event);
    assert_eq!(d.state.time_bits, fd.state.time_bits);
    assert_eq!(d.state.time_bits, (1f64 / 8.).to_bits());
    assert_eq!(d.state.h_bits, None);
    assert_eq!(d.state.lineage_id, fd.state.lineage_id + 1);
    assert_eq!(d.state.predecessor_lineage_id, Some(fd.state.lineage_id));
    assert_eq!(d.state.step_index, fd.state.step_index + 1);
    assert_eq!(d.state.x_owner_id, ev.values().owner_id());
    assert_ne!(d.state.x_owner_id, prior.state.x_owner_id);
    assert_ne!(d.state.x_owner_id, md.state.x_owner_id);
    assert_ne!(d.state.x_owner_id, fd.state.x_owner_id);
    assert_ne!(d.state.x_owner_id, guess.owner_id());
    assert_eq!(
        a.disposition,
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
    );
    assert_eq!(a.nonlinear.counts.directions_completed, 1);
    assert_eq!(a.nonlinear.counts.accepted_iterations, 1);
    assert_eq!(a.initial_evaluation.descriptor.x_owner_id, guess.owner_id());
    assert_eq!(
        a.initial_evaluation.descriptor.mode,
        NativeMnaEvaluationMethodV1::Event
    );
    let history = [Some(fd.state.x_owner_id), None];
    assert_eq!(a.initial_evaluation.descriptor.history_owner_ids, history);
    assert_eq!(a.physical.history_owner_ids, history);
    assert_eq!(
        a.physical.distinct_history_bytes,
        u128::from(fd.state.capacity_bytes)
    );
    assert_eq!(a.initial_evaluation.descriptor.discretization, None);
    assert_eq!(a.initial_evaluation.coefficient_work, None);
    assert_eq!(a.physical.descriptor, a.nonlinear.final_eval_descriptor);
    assert_eq!(a.physical.descriptor.discretization, None);
    assert_eq!(a.physical.descriptor.x_owner_id, d.state.x_owner_id);
    assert_eq!(a.physical.physical.energy, None);
    physical(a.physical.physical, 2_921_440., None);
    assert_eq!(a.time_validation.authorized, 64);
    assert_eq!(a.publication.authorized, 64);
    let NativeMnaDrivePwlReceiptV1::Interpolated(sample) = r.event.acceptance.sample else {
        panic!("real interpolated right row required")
    };
    assert_eq!(sample.descriptor.program, right.descriptor());
    assert_eq!(sample.descriptor.target_time_bits, fd.state.time_bits);
    assert_eq!(
        (
            sample.descriptor.lower_knot_index,
            sample.descriptor.upper_knot_index
        ),
        (0, 1)
    );
    assert_eq!(sample.initialized_values, N);
    fresh
}

// One explicit caller advance after the transition. No correction is needed
// on constant S3, but all three BE lower transactions must genuinely occur.
#[inline(never)]
fn fresh_macro<'j>(
    ctx: &ResourceContextV1,
    job: &'j JobBudgetV1,
    permit: &mut NativeMnaAdaptiveBeGuardTransitionPermitV1,
    s: &NativeMnaStructureV1<'j>,
    right: &NativeMnaDriveProgramV1<'_, 'j>,
    fresh: &mut NativeMnaAdaptiveBeGuardEndpointLocalizerV1<'j>,
) {
    let event = fresh.current().descriptor();
    assert_eq!(event.state.method, NativeMnaEvaluationMethodV1::Event);
    let before = ctx.snapshot().unwrap();
    let r = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_event_mut().endpoint_mut(),
            s,
            right,
            fresh,
            &NO,
        )
        .unwrap();
    assert_eq!(
        r.status,
        NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1::Finished
    );
    assert_eq!(
        r.localizer.guarded.controller.outcome,
        Some(NativeMnaAdaptiveBeControllerOutcomeV1::Accepted)
    );
    assert!(
        r.retained.is_none()
            && fresh.pending_endpoint().is_none()
            && fresh.last_bracket().is_none()
    );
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
            (1f64 / 4.).to_bits(),
            (1f64 / 16.).to_bits()
        )
    );
    assert!(t.publication.is_some() && t.comparison.is_some());
    assert_eq!(t.checked_coordinates, U);
    let st = t.steps.map(Option::unwrap);
    assert_eq!(
        (
            st[0].predecessor_lineage_id,
            st[1].predecessor_lineage_id,
            st[2].predecessor_lineage_id
        ),
        (
            event.state.lineage_id,
            event.state.lineage_id,
            st[1].lineage_id
        )
    );
    assert_eq!(
        (st[0].lineage_id, st[1].lineage_id, st[2].lineage_id),
        (
            event.state.lineage_id + 1,
            event.state.lineage_id + 2,
            event.state.lineage_id + 3
        )
    );
    assert_eq!(
        (st[0].step_index, st[1].step_index, st[2].step_index),
        (
            event.state.step_index + 1,
            event.state.step_index + 1,
            event.state.step_index + 2
        )
    );
    for (k, step) in st.iter().enumerate() {
        assert_eq!(
            step.disposition,
            NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
        );
        assert_eq!(step.nonlinear_counts.directions_issued, 0);
        assert_eq!(step.nonlinear_counts.accepted_iterations, 0);
        assert_eq!(step.x_owner_id, event.state.x_owner_id);
        let h = if k == 0 { 1. / 8. } else { 1. / 16. };
        physical(step.physical, 2_921_440., Some(h));
    }
    let sm = r.localizer.guarded.guard.samples.map(Option::unwrap);
    assert_eq!(sm.map(|x| x.value_bits), [3f64.to_bits(); 3]);
    assert_eq!(
        sm.map(|x| x.time_bits),
        [
            (1f64 / 8.).to_bits(),
            (3f64 / 16.).to_bits(),
            (1f64 / 4.).to_bits()
        ]
    );
    assert_eq!(
        (sm[0].lineage_id, sm[1].lineage_id, sm[2].lineage_id),
        (event.state.lineage_id, st[1].lineage_id, st[2].lineage_id)
    );
    assert!(r.localizer.guarded.guard.crossing.is_none());
    let older = fresh.older().unwrap();
    let current = fresh.current();
    check_state(older.as_slice(), 6);
    check_state(current.as_slice(), 6);
    assert_eq!(
        (
            older.descriptor().state.lineage_id,
            current.descriptor().state.lineage_id
        ),
        (st[1].lineage_id, st[2].lineage_id)
    );
    assert_eq!(
        older.descriptor().state.method,
        NativeMnaEvaluationMethodV1::BackwardEuler
    );
    assert_eq!(
        current.descriptor().state.method,
        NativeMnaEvaluationMethodV1::BackwardEuler
    );
    assert_eq!(
        older.descriptor().state.h_bits,
        Some((1f64 / 16.).to_bits())
    );
    assert_eq!(
        current.descriptor().state.h_bits,
        Some((1f64 / 16.).to_bits())
    );
    assert_eq!(
        (older.values().owner_id(), current.values().owner_id()),
        (event.state.x_owner_id, event.state.x_owner_id)
    );
    assert_eq!(current.descriptor().program, right.descriptor());
    let k = fresh.counters();
    assert_eq!(
        (k.issued, k.completed, k.accepted, k.rejected),
        (1, 1, 1, 0)
    );
    let after = ctx.snapshot().unwrap();
    // Adequate state aliases actual Event owner (not fabricated new owners).
    assert_eq!(
        (
            after.committed_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations
        ),
        (
            before.committed_bytes,
            before.live_owners,
            before.live_pin_slots,
            before.live_reservations
        )
    );
    assert!(after.work_spent > before.work_spent);
    let rep = job
        .advance_native_mna_adaptive_be_guard_endpoint_localizer_v1(
            permit.endpoint_event_mut().endpoint_mut(),
            s,
            right,
            fresh,
            &NO,
        )
        .unwrap();
    assert!(rep.retained.is_none() && rep.localizer.guarded.controller.trial.is_none());
    assert_eq!(ctx.snapshot().unwrap().work_spent, after.work_spent);
}
