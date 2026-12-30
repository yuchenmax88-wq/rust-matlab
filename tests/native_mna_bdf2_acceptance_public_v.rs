//! Public actual accepted Initial->BE->BDF2 lineage and energy checks.
//! Explicit bounded numerical cases, no adaptive/LTE/general DAE claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn context() -> (
    ResourceContextV1,
    NativeMnaTransientPermitV1,
    ResourceLimitsV1,
) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 512 << 20,
        work_credits: 2_000_000_000,
        payload_bytes: 64 << 20,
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
    let request = ResourceRequestV1::ExplicitV1(limits);
    let _quote = quote_native_mna_transient_context_v1(request, slots).unwrap();
    let (ctx, permit) = create_native_mna_transient_context_v1(request, slots, &NO).unwrap();
    (ctx, permit, limits)
}
fn record(tag: u64, from: u64, to: u64) -> [u64; 5] {
    [tag, from, to, u64::MAX, u64::MAX]
}
fn gmres() -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 1,
        max_iterations: 1,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn policy(tolerance: f64) -> NativeMnaNonlinearPolicyV1 {
    NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: tolerance,
            absolute_v: tolerance,
        },
        scales: NativeMnaMeritScaleV1 {
            scale_a: 1.,
            scale_v: 1.,
        },
        initial_damping: 1.,
        minimum_damping: 0.5,
        max_accepted_iterations: 1,
        max_backtracks_per_direction: 1,
    }
}
fn paid_total(w: NativeMnaNonlinearWorkV1) -> u128 {
    [
        w.validate,
        w.initial_check,
        w.direction_schedule,
        w.original_csc,
        w.negative_rhs,
        w.normalization,
        w.normalized_csc,
        w.solver,
        w.original_audit,
        w.trial_schedule,
        w.candidate_scale,
        w.candidate_add,
        w.reevaluation_coefficient,
        w.reevaluation,
        w.decision,
    ]
    .into_iter()
    .sum()
}
fn no_resident(ctx: &ResourceContextV1) {
    let s = ctx.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
}
#[allow(clippy::too_many_arguments)] // independently known target, h, lineage, actual ledger
fn check_bdf2(
    prev: &NativeMnaAcceptedStateV1<'_>,
    older: &NativeMnaAcceptedStateV1<'_>,
    child: &NativeMnaAcceptedStateV1<'_>,
    proof: &NativeMnaBdf2AcceptanceReceiptV1,
    target: f64,
    h: f64,
    lineage: u64,
    pre: ResourceContextSnapshotV1,
    post: ResourceContextSnapshotV1,
) {
    let r = &proof.acceptance;
    let d = child.descriptor();
    let p = prev.descriptor();
    let o = older.descriptor();
    let prior = p.h_bits.unwrap();
    let fixed = h.to_bits() == prior;
    let coefficient = if fixed { 16 } else { 24 };
    assert_eq!(d, r.state);
    assert_eq!(d.lineage_id, lineage);
    assert_eq!(d.step_index, p.step_index + 1);
    assert_eq!(p.predecessor_lineage_id, Some(o.lineage_id));
    assert_eq!(o.step_index + 1, p.step_index);
    assert_eq!(proof.previous_lineage_id, p.lineage_id);
    assert_eq!(proof.older_lineage_id, o.lineage_id);
    assert_eq!(d.predecessor_lineage_id, Some(p.lineage_id));
    assert_eq!(d.time_bits, target.to_bits());
    assert_eq!(d.h_bits, Some(h.to_bits()));
    assert_eq!(d.method, NativeMnaEvaluationMethodV1::Bdf2);
    assert_eq!(d.source, p.source);
    assert_eq!(d.structure_owner_ids, p.structure_owner_ids);
    assert_eq!(d.branch_kind_owner_id, p.branch_kind_owner_id);
    assert_eq!(d.x_owner_id, child.values().owner_id());
    assert_eq!(d.capacity_bytes, child.values().capacity_bytes());
    assert_eq!(r.physical.descriptor, r.nonlinear.final_eval_descriptor);
    assert_eq!(r.physical.descriptor.x_owner_id, d.x_owner_id);
    let history = [
        Some(prev.values().owner_id()),
        Some(older.values().owner_id()),
    ];
    assert_eq!(r.physical.descriptor.history_owner_ids, history);
    assert_eq!(r.physical.history_owner_ids, history);
    let bytes = u128::from(prev.values().capacity_bytes())
        + if history[0] == history[1] {
            0
        } else {
            u128::from(older.values().capacity_bytes())
        };
    assert_eq!(r.physical.distinct_history_bytes, bytes);
    assert_eq!(r.initial_evaluation.descriptor.history_owner_ids, history);
    assert_eq!(
        r.initial_evaluation.coefficient_work.unwrap().prepaid,
        coefficient
    );
    let coeff = r.physical.descriptor.discretization.unwrap();
    assert_eq!(coeff.h_bits, h.to_bits());
    assert_eq!(coeff.previous_h_bits, Some(prior));
    assert!(coeff.ratio_bits.is_some());
    let tariff = if fixed { 656 } else { 528 };
    assert_eq!(
        r.physical.work.authorized,
        u128::from(tariff * d.source.devices + 3 * d.source.nodes + 1)
    );
    for w in [r.time_validation, r.publication] {
        assert_eq!(
            (
                w.prepaid,
                w.authorized,
                w.unused,
                w.actions,
                w.refills,
                w.barriers
            ),
            (64, 64, 0, 1, 1, 1)
        );
    }
    assert_eq!(
        post.work_spent - pre.work_spent,
        128 + coefficient
            + r.initial_evaluation.work.prepaid
            + paid_total(r.nonlinear.work)
            + r.physical.work.prepaid
    );
    // All cases in this public smoke deliberately supply exact adequate
    // candidate values. The accepted owner is repinned, never copied.
    assert_eq!(
        r.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(r.nonlinear.counts.directions_issued, 0);
    assert_eq!(post.live_owners, pre.live_owners);
    assert_eq!(post.live_pin_slots, pre.live_pin_slots);
    assert_eq!(post.committed_bytes, pre.committed_bytes);
    assert_eq!(post.payload_spent, pre.payload_spent);
    assert_eq!(post.pending_bytes, 0);
    assert_eq!(post.live_reservations, 0);
    assert_eq!(post.health, pre.health);
    assert_eq!(r.physical.physical.max_kcl_a, 0.);
    assert_eq!(r.physical.physical.power_balance_w, 0.);
}
fn fixed_energy(proof: &NativeMnaBdf2AcceptanceReceiptV1) -> NativeRlcBdf2EnergyV1 {
    let Some(NativeRlcIntervalEnergyV1::Bdf2(e)) = proof.acceptance.physical.physical.energy else {
        panic!("expected genuine fixed BDF2 energy")
    };
    assert_eq!(e.energy_balance_j, 0.);
    assert_eq!(e.reciprocal_mismatch_bound, 0.);
    assert!(e.energy_allowance_j.is_finite());
    assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
    assert!(e.max_g_identity_defect_j <= e.energy_allowance_j);
    e
}
#[test]
fn public_bdf2_rc_exact_and_genuine_pair_authority() {
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // R=C=1 to ground, initial v=5 and iC=-5.
    // BE h=1: v1=2.5. BDF2 h=1: (3 v2-4 v1+v0)/2 = -v2,
    // hence v2=1 exactly. No imported raw history reaches acceptance.
    let mut raw = Vec::new();
    raw.extend(record(0, 0, 1));
    raw.extend(record(4, 0, 1));
    let (records, _) = job.import_u64(&raw, &NO).unwrap();
    let (params, _) = job.import_f64(&[1., 1., 5.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let (g0, _) = job.import_f64(&[5., -5.], &NO).unwrap();
    let (g1, _) = job.import_f64(&[2.5, -2.5], &NO).unwrap();
    let (g2, _) = job.import_f64(&[1., -1.], &NO).unwrap();
    let (g3, _) = job.import_f64(&[0.5, -0.5], &NO).unwrap();
    let (older, _) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &g0, 0., gmres(), policy(0.), &NO)
        .unwrap();
    let (sibling, _) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &g0, 0., gmres(), policy(0.), &NO)
        .unwrap();
    assert_eq!(older.descriptor().lineage_id, 1);
    assert_eq!(sibling.descriptor().lineage_id, 2);
    assert_eq!(older.values().owner_id(), sibling.values().owner_id());
    assert_eq!(older.as_slice().as_ptr(), sibling.as_slice().as_ptr());
    let (previous, be) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            &g1,
            &older,
            1.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    assert_eq!(previous.descriptor().lineage_id, 3);
    assert_eq!(previous.descriptor().predecessor_lineage_id, Some(1));
    assert_eq!(be.physical.physical.capacitor_stored_j, 3.125);
    // The false older sibling is byte-/owner-identical to the genuine
    // older, but not the predecessor lineage. Pair authority precedes time.
    let before = ctx.snapshot().unwrap();
    let error = job
        .accept_native_mna_bdf2_v1(
            &mut permit,
            &shape,
            &g2,
            &previous,
            &sibling,
            f64::NAN,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Bind);
    assert!(matches!(
        error.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::OlderState,
            code: NativeMnaInitialAcceptanceCodeV1::WrongPredecessor,
            ..
        }
    ));
    assert!(error.active_work.is_none());
    assert!(error.completed.time_validation.is_none());
    assert_eq!(ctx.snapshot().unwrap(), before);
    let before = ctx.snapshot().unwrap();
    let (child, proof) = job
        .accept_native_mna_bdf2_v1(
            &mut permit,
            &shape,
            &g2,
            &previous,
            &older,
            2.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    check_bdf2(
        &previous,
        &older,
        &child,
        &proof,
        2.,
        1.,
        4,
        before,
        ctx.snapshot().unwrap(),
    );
    assert_eq!(child.as_slice(), &[1., -1.]);
    assert_eq!(
        proof
            .acceptance
            .physical
            .descriptor
            .discretization
            .unwrap()
            .ratio_bits,
        Some(1f64.to_bits())
    );
    let e = fixed_energy(&proof);
    assert_eq!(
        (
            e.resistor_work_j,
            e.capacitor_change_j,
            e.capacitor_discrete_defect_j,
            e.capacitor_g_change_j,
            e.capacitor_g_dissipation_j
        ),
        (1., -21. / 8., 13. / 8., -5. / 4., 1. / 4.)
    );
    assert_eq!(proof.acceptance.physical.physical.capacitor_stored_j, 0.5);
    drop(older);
    drop(previous);
    drop(sibling);
    drop(g0);
    drop(g1);
    drop(g2);
    assert_eq!(child.as_slice(), &[1., -1.]);
    // Genuine BDF2 accepted parent may subsequently be advanced by BE.
    let (next, r) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            &g3,
            &child,
            3.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    assert_eq!(next.descriptor().lineage_id, 5);
    assert_eq!(next.descriptor().step_index, 3);
    assert_eq!(next.descriptor().predecessor_lineage_id, Some(4));
    assert_eq!(next.as_slice(), &[0.5, -0.5]);
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = r.physical.physical.energy else {
        panic!("missing BE energy")
    };
    assert_eq!(
        (
            e.resistor_work_j,
            e.capacitor_change_j,
            e.capacitor_be_damping_j,
            e.energy_balance_j
        ),
        (0.25, -0.375, 0.125, 0.)
    );
    drop(next);
    drop(child);
    drop(g3);
    drop(shape);
    drop(params);
    drop(records);
    no_resident(&ctx);
}
#[test]
fn public_bdf2_unequal_raw_steps_with_aliased_histories() {
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Equilibrium at 2 V, C=1, R=1, source injected 2 A;
    // all three genuine accepted times use exactly the same numeric owner.
    let mut raw = Vec::new();
    raw.extend(record(0, 0, 1));
    raw.extend(record(2, 1, 0));
    raw.extend(record(4, 0, 1));
    let (records, _) = job.import_u64(&raw, &NO).unwrap();
    let (params, _) = job.import_f64(&[1., 2., 1., 2.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let (guess, _) = job.import_f64(&[2., 0.], &NO).unwrap();
    let (older, _) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &guess, 1.25, gmres(), policy(0.), &NO)
        .unwrap();
    let (previous, _) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            older.values(),
            &older,
            2.25,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let (child, proof) = job
        .accept_native_mna_bdf2_v1(
            &mut permit,
            &shape,
            previous.values(),
            &previous,
            &older,
            2.75,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    check_bdf2(
        &previous,
        &older,
        &child,
        &proof,
        2.75,
        0.5,
        3,
        before,
        ctx.snapshot().unwrap(),
    );
    assert_eq!(
        proof
            .acceptance
            .physical
            .descriptor
            .discretization
            .unwrap()
            .ratio_bits,
        Some(0.5f64.to_bits())
    );
    assert_eq!(child.values().owner_id(), previous.values().owner_id());
    assert_eq!(previous.values().owner_id(), older.values().owner_id());
    assert_eq!(
        proof.acceptance.physical.distinct_history_bytes,
        u128::from(child.values().capacity_bytes())
    );
    let Some(NativeRlcIntervalEnergyV1::VariableBdf2(e)) =
        proof.acceptance.physical.physical.energy
    else {
        panic!("unequal raw h must use variable BDF2 energy")
    };
    assert_eq!(
        (
            e.source_work_j,
            e.resistor_work_j,
            e.capacitor_change_j,
            e.capacitor_discrete_defect_j,
            e.energy_balance_j
        ),
        (2., 2., 0., 0., 0.)
    );
    let owner = child.values().owner_id();
    drop(previous);
    drop(older);
    drop(guess);
    assert_eq!(child.values().owner_id(), owner);
    assert_eq!(child.as_slice(), &[2., 0.]);
    drop(child);
    drop(shape);
    drop(params);
    drop(records);
    no_resident(&ctx);
}
#[test]
#[ignore = "explicit 100k connected physical BDF2 acceptance gate; run with --ignored"]
fn public_bdf2_acceptance_connected_100k_rc() {
    const N: u64 = 100_000;
    const D: u64 = 3 * N - 1;
    const U: u64 = 2 * N;
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Each adjacent resistor (1 Ω) has 1 V difference. Every
    // node has a grounded 1 F capacitor initially at its voltage
    // and one appropriately signed ground-connected current source.
    let mut topology = Vec::with_capacity((5 * D) as usize);
    let mut parameters = Vec::with_capacity((4 * N - 1) as usize);
    for i in 0..N - 1 {
        topology.extend(record(0, i, i + 1));
        parameters.push(1.);
    }
    for i in 0..N {
        let v = if i % 2 == 0 { 1. } else { 2. };
        let degree = if i == 0 || i == N - 1 { 1. } else { 2. };
        topology.extend(record(2, i, N));
        parameters.push(if i % 2 == 0 { degree } else { -degree });
        topology.extend(record(4, i, N));
        parameters.extend([1., v]);
    }
    let (records, _) = job.import_u64(&topology, &NO).unwrap();
    let (params, _) = job.import_f64(&parameters, &NO).unwrap();
    drop(topology);
    drop(parameters);
    let source = job
        .bind_native_mna_source_v1(N, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = shape.receipt();
    assert_eq!(
        (sr.source.nodes, sr.source.devices, sr.source.unknowns),
        (N, D, U)
    );
    // Prove real connected off-diagonal structural contacts rather than
    // count a diagonal-only problem as large connected system.
    let ptr = shape.col_ptr().as_slice();
    let rows = shape.row_idx().as_slice();
    for i in 1..N as usize - 1 {
        let contacts = &rows[ptr[i] as usize..ptr[i + 1] as usize];
        assert!(contacts.binary_search(&((i - 1) as u64)).is_ok());
        assert!(contacts.binary_search(&((i + 1) as u64)).is_ok());
    }
    let mut state = vec![0.; U as usize];
    for (i, v) in state[..N as usize].iter_mut().enumerate() {
        *v = if i % 2 == 0 { 1. } else { 2. };
    }
    let (guess, _) = job.import_f64(&state, &NO).unwrap();
    drop(state);
    let (initial, ir) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &guess, 1.25, gmres(), policy(0.), &NO)
        .unwrap();
    assert_eq!(initial.descriptor().lineage_id, 1);
    assert!(ir.physical.physical.energy.is_none());
    let (previous, _) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            initial.values(),
            &initial,
            2.25,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    let pre = ctx.snapshot().unwrap();
    let (child, proof) = job
        .accept_native_mna_bdf2_v1(
            &mut permit,
            &shape,
            previous.values(),
            &previous,
            &initial,
            3.25,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    let after = ctx.snapshot().unwrap();
    check_bdf2(&previous, &initial, &child, &proof, 3.25, 1., 3, pre, after);
    assert_eq!(child.values().owner_id(), previous.values().owner_id());
    assert_eq!(previous.values().owner_id(), initial.values().owner_id());
    assert_eq!(child.as_slice().as_ptr(), initial.as_slice().as_ptr());
    assert_eq!(proof.acceptance.nonlinear.initial_check.checked_rows, U);
    let a = proof.acceptance.physical.physical;
    let power = (N - 1) as f64;
    let stored = (N / 2) as f64 * (0.5 + 2.);
    assert_eq!(
        (
            a.source_delivered_w,
            a.resistor_absorbed_w,
            a.capacitor_absorbed_w,
            a.inductor_absorbed_w,
            a.capacitor_stored_j,
            a.inductor_stored_j
        ),
        (power, power, 0., 0., stored, 0.)
    );
    let e = fixed_energy(&proof);
    assert_eq!(
        (
            e.source_work_j,
            e.resistor_work_j,
            e.capacitor_change_j,
            e.inductor_change_j,
            e.capacitor_discrete_defect_j,
            e.inductor_discrete_defect_j
        ),
        (power, power, 0., 0., 0., 0.)
    );
    assert_eq!(
        (
            e.capacitor_g_change_j,
            e.inductor_g_change_j,
            e.capacitor_g_dissipation_j,
            e.inductor_g_dissipation_j
        ),
        (0., 0., 0., 0.)
    );
    assert!(a.max_storage_relative <= 64. * f64::EPSILON);
    assert!(a.max_kcl_relative <= 64. * f64::EPSILON);
    let owner = child.values().owner_id();
    let pointer = child.as_slice().as_ptr();
    drop(previous);
    drop(initial);
    drop(guess);
    assert_eq!(child.values().owner_id(), owner);
    assert_eq!(child.as_slice().as_ptr(), pointer);
    for (i, &v) in child.as_slice()[..N as usize].iter().enumerate() {
        assert_eq!(v, if i % 2 == 0 { 1. } else { 2. });
    }
    assert!(child.as_slice()[N as usize..].iter().all(|&x| x == 0.));
    println!(
        "Connected RC BDF2 accepted: nodes={N} devices={D} unknowns={U} power={power} W stored={stored} J lineage={} tracked_peak={} paid_delta={} (not adaptive/general DAE or performance benchmark)",
        child.descriptor().lineage_id,
        after.peak_resident_bytes,
        after.work_spent - pre.work_spent
    );
    drop(child);
    drop(shape);
    drop(params);
    drop(records);
    no_resident(&ctx);
}
