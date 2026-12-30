//! Public authentic Initial->Backward Euler acceptance, independent analytic
//! endpoint/storage-energy laws and actual ledger. No adaptive or BDF2
//! time advancement, general DAE parity or performance claim.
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
fn be_energy(r: &NativeMnaTransientAcceptanceReceiptV1) -> NativeRlcEnergyV1 {
    let Some(NativeRlcIntervalEnergyV1::BackwardEuler(e)) = r.physical.physical.energy else {
        panic!("missing actual BE energy")
    };
    assert_eq!(e.energy_balance_j, 0.);
    assert_eq!(e.reciprocal_mismatch_bound, 0.);
    assert!(e.energy_allowance_j.is_finite());
    assert!(e.max_storage_energy_defect_j <= e.energy_allowance_j);
    e
}
#[allow(clippy::too_many_arguments)] // explicit independently known time, lineage, resource delta
fn check_be(
    parent: &NativeMnaAcceptedStateV1<'_>,
    child: &NativeMnaAcceptedStateV1<'_>,
    r: &NativeMnaTransientAcceptanceReceiptV1,
    target: f64,
    h: f64,
    lineage: u64,
    pre: ResourceContextSnapshotV1,
    post: ResourceContextSnapshotV1,
    owner_delta: u32,
) {
    let d = child.descriptor();
    let p = parent.descriptor();
    assert_eq!(d, r.state);
    assert_eq!(d.lineage_id, lineage);
    assert_eq!(d.step_index, p.step_index + 1);
    assert_eq!(d.predecessor_lineage_id, Some(p.lineage_id));
    assert_eq!(d.time_bits, target.to_bits());
    assert_eq!(d.h_bits, Some(h.to_bits()));
    assert_eq!(d.method, NativeMnaEvaluationMethodV1::BackwardEuler);
    assert_eq!(d.source, p.source);
    assert_eq!(d.structure_owner_ids, p.structure_owner_ids);
    assert_eq!(d.branch_kind_owner_id, p.branch_kind_owner_id);
    assert_eq!(d.x_owner_id, child.values().owner_id());
    assert_eq!(d.capacity_bytes, child.values().capacity_bytes());
    assert_eq!(r.physical.descriptor, r.nonlinear.final_eval_descriptor);
    assert_eq!(r.physical.descriptor.x_owner_id, d.x_owner_id);
    let hist = [Some(parent.values().owner_id()), None];
    assert_eq!(r.physical.descriptor.history_owner_ids, hist);
    assert_eq!(r.physical.history_owner_ids, hist);
    assert_eq!(
        r.physical.distinct_history_bytes,
        u128::from(parent.values().capacity_bytes())
    );
    assert_eq!(r.initial_evaluation.descriptor.history_owner_ids, hist);
    assert_eq!(r.initial_evaluation.coefficient_work.unwrap().prepaid, 8);
    let coeff = r.physical.descriptor.discretization.unwrap();
    assert_eq!(coeff.h_bits, h.to_bits());
    assert_eq!(coeff.previous_h_bits, None);
    assert_eq!(coeff.ratio_bits, None);
    assert_eq!(
        r.physical.work.authorized,
        u128::from(336 * d.source.devices + 3 * d.source.nodes + 1)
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
        128 + 8
            + r.initial_evaluation.work.prepaid
            + paid_total(r.nonlinear.work)
            + r.physical.work.prepaid
    );
    assert_eq!(post.live_owners, pre.live_owners + owner_delta);
    assert_eq!(post.live_pin_slots, pre.live_pin_slots + owner_delta);
    assert_eq!(
        post.committed_bytes,
        pre.committed_bytes + u64::from(owner_delta) * child.values().capacity_bytes()
    );
    assert_eq!(post.payload_spent, pre.payload_spent);
    assert_eq!(post.pending_bytes, 0);
    assert_eq!(post.live_reservations, 0);
    assert_eq!(post.health, pre.health);
    assert_eq!(r.physical.physical.max_kcl_a, 0.);
    assert_eq!(r.physical.physical.power_balance_w, 0.);
}
#[test]
fn public_be_rc_exact_energy_branch_and_parent_drop() {
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Parallel grounded 1 ohm and 1 F with initial capacitor voltage 4 V.
    // KCL i_C=-v. BE h=1 gives v_new=v_old/2. All histories are true
    // accepted state pins, not raw arrays supplied to the BE facade.
    let mut raw = Vec::new();
    raw.extend(record(0, 0, 1));
    raw.extend(record(4, 0, 1));
    let (records, _) = job.import_u64(&raw, &NO).unwrap();
    let (params, _) = job.import_f64(&[1., 1., 4.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let (initial_guess, _) = job.import_f64(&[4., -4.], &NO).unwrap();
    let (next_guess, _) = job.import_f64(&[2., -2.], &NO).unwrap();
    let (last_guess, _) = job.import_f64(&[1., -1.], &NO).unwrap();
    let (initial, ir) = job
        .accept_native_mna_initial_v1(
            &mut permit,
            &shape,
            &initial_guess,
            -0.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    assert_eq!(initial.descriptor().lineage_id, 1);
    assert_eq!(initial.descriptor().time_bits, (-0_f64).to_bits());
    assert_eq!(ir.physical.physical.capacitor_stored_j, 8.);
    assert!(ir.physical.physical.energy.is_none());
    // Signed zeros compare equal. Failed target pays only the actual 64 time
    // validation and does not consume a lineage or create a trial owner.
    let before = ctx.snapshot().unwrap();
    let e = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            &next_guess,
            &initial,
            0.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap_err();
    assert_eq!(e.stage, NativeMnaInitialAcceptanceStageV1::ValidateTime);
    assert!(matches!(
        e.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::TargetTime,
            code: NativeMnaInitialAcceptanceCodeV1::NonIncreasingTime,
            raw_bits: Some(0),
        }
    ));
    assert_eq!(e.active_work.unwrap().prepaid, 64);
    assert!(e.completed.initial_evaluation.is_none());
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.work_spent - before.work_spent, 64);
    assert_eq!(
        (
            after.committed_bytes,
            after.live_owners,
            after.live_pin_slots,
            after.pending_bytes,
            after.live_reservations
        ),
        (
            before.committed_bytes,
            before.live_owners,
            before.live_pin_slots,
            0,
            0
        )
    );

    let before = ctx.snapshot().unwrap();
    let (child, r) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            &next_guess,
            &initial,
            1.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    check_be(
        &initial,
        &child,
        &r,
        1.,
        1.,
        2,
        before,
        ctx.snapshot().unwrap(),
        0,
    );
    assert_eq!(
        r.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(child.as_slice(), &[2., -2.]);
    assert_eq!(r.physical.physical.capacitor_stored_j, 2.);
    assert_eq!(r.physical.physical.resistor_absorbed_w, 4.);
    assert_eq!(r.physical.physical.capacitor_absorbed_w, -4.);
    let energy = be_energy(&r);
    // ΔE=(2²−4²)/2=-6 J, numerical BE damping=(2−4)²/2=2 J.
    assert_eq!(
        (
            energy.source_work_j,
            energy.resistor_work_j,
            energy.capacitor_change_j,
            energy.capacitor_be_damping_j
        ),
        (0., 4., -6., 2.)
    );

    let before = ctx.snapshot().unwrap();
    let (sibling, sr) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            &next_guess,
            &initial,
            1.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    check_be(
        &initial,
        &sibling,
        &sr,
        1.,
        1.,
        3,
        before,
        ctx.snapshot().unwrap(),
        0,
    );
    assert_eq!(sibling.values().owner_id(), child.values().owner_id());
    assert_ne!(
        sibling.descriptor().lineage_id,
        child.descriptor().lineage_id
    );
    assert_eq!(
        sibling.descriptor().predecessor_lineage_id,
        child.descriptor().predecessor_lineage_id
    );
    // Drop actual original parent and its separate imported guess; child
    // remains a genuine independent owner pin and can advance from lineage 2.
    drop(initial);
    drop(initial_guess);
    drop(next_guess);
    assert_eq!(child.as_slice(), &[2., -2.]);
    let before = ctx.snapshot().unwrap();
    let (grand, g) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            &last_guess,
            &child,
            2.,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    check_be(
        &child,
        &grand,
        &g,
        2.,
        1.,
        4,
        before,
        ctx.snapshot().unwrap(),
        0,
    );
    assert_eq!(grand.as_slice(), &[1., -1.]);
    let eg = be_energy(&g);
    assert_eq!(
        (
            eg.resistor_work_j,
            eg.capacitor_change_j,
            eg.capacitor_be_damping_j
        ),
        (1., -1.5, 0.5)
    );
    drop(grand);
    drop(sibling);
    drop(child);
    drop(last_guess);
    drop(shape);
    drop(params);
    drop(records);
    no_resident(&ctx);
}
#[test]
fn public_be_corrected_one_row() {
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // Exact scalar F=V-2 and J=1, genuine accepted Initial at V=2.
    // BE with supplied wrong V=0 must run one actual correction.
    let mut raw = Vec::new();
    raw.extend(record(0, 0, 1));
    raw.extend(record(2, 1, 0));
    let (records, _) = job.import_u64(&raw, &NO).unwrap();
    let (params, _) = job.import_f64(&[1., 2.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(1, &records, &params, &NO)
        .unwrap();
    let shape = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let (exact, _) = job.import_f64(&[2.], &NO).unwrap();
    let (wrong, _) = job.import_f64(&[0.], &NO).unwrap();
    let (root, _) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &exact, 10., gmres(), policy(0.), &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let (state, r) = job
        .accept_native_mna_be_v1(
            &mut permit,
            &shape,
            &wrong,
            &root,
            10.5,
            gmres(),
            policy(0.),
            &NO,
        )
        .unwrap();
    check_be(
        &root,
        &state,
        &r,
        10.5,
        0.5,
        2,
        before,
        ctx.snapshot().unwrap(),
        1,
    );
    assert_eq!(
        r.disposition,
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
    );
    assert_eq!(r.nonlinear.counts.directions_completed, 1);
    assert_eq!(r.nonlinear.counts.trials_completed, 1);
    assert_eq!(r.nonlinear.work.reevaluation_coefficient, 8);
    assert_eq!(state.as_slice(), &[2.]);
    assert_eq!(wrong.as_slice(), &[0.]);
    assert_ne!(state.values().owner_id(), wrong.owner_id());
    let e = be_energy(&r);
    assert_eq!((e.source_work_j, e.resistor_work_j), (2., 2.));
    drop(state);
    drop(root);
    drop(wrong);
    drop(exact);
    drop(shape);
    drop(params);
    drop(records);
    no_resident(&ctx);
}
#[test]
#[ignore = "explicit 100k connected physical BE acceptance gate; run with --ignored"]
fn public_be_acceptance_connected_100k_rc() {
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
    let pre = ctx.snapshot().unwrap();
    // Alias guess to the genuine parent pin. This exercises the contained job
    // lifetime: child output owns its pin, not a borrow of the prior state.
    let (child, receipt) = job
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
    let after = ctx.snapshot().unwrap();
    check_be(&initial, &child, &receipt, 2.25, 1., 2, pre, after, 0);
    assert_eq!(
        receipt.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(child.values().owner_id(), initial.values().owner_id());
    assert_eq!(child.as_slice().as_ptr(), initial.as_slice().as_ptr());
    assert_eq!(receipt.nonlinear.counts.directions_issued, 0);
    assert_eq!(receipt.nonlinear.initial_check.checked_rows, U);
    let a = receipt.physical.physical;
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
    let e = be_energy(&receipt);
    assert_eq!(
        (
            e.source_work_j,
            e.resistor_work_j,
            e.capacitor_change_j,
            e.inductor_change_j,
            e.capacitor_be_damping_j,
            e.inductor_be_damping_j
        ),
        (power, power, 0., 0., 0., 0.)
    );
    assert!(a.max_storage_relative <= 64. * f64::EPSILON);
    assert!(a.max_kcl_relative <= 64. * f64::EPSILON);
    let owner = child.values().owner_id();
    let pointer = child.as_slice().as_ptr();
    drop(initial);
    drop(guess);
    assert_eq!(child.values().owner_id(), owner);
    assert_eq!(child.as_slice().as_ptr(), pointer);
    for (i, &v) in child.as_slice()[..N as usize].iter().enumerate() {
        assert_eq!(v, if i % 2 == 0 { 1. } else { 2. });
    }
    assert!(child.as_slice()[N as usize..].iter().all(|&x| x == 0.));
    println!(
        "Connected RC BE accepted: nodes={N} devices={D} unknowns={U} power={power} W stored={stored} J lineage={} tracked_peak={} paid_delta={} (not adaptive/BDF2 or performance benchmark)",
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
