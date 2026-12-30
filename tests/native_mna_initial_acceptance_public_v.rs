//! Actual authenticated Initial acceptance; no elapsed-time advance, general
//! DAE parity, or performance claim. The scale gate is explicitly opt-in.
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
fn checked_receipt(
    state: &NativeMnaAcceptedStateV1<'_>,
    receipt: &NativeMnaInitialAcceptanceReceiptV1,
    expected_lineage: u64,
    t0: f64,
    pre: ResourceContextSnapshotV1,
    post: ResourceContextSnapshotV1,
    owner_delta: u32,
) {
    let desc = state.descriptor();
    assert_eq!(desc, receipt.state);
    assert_eq!(desc.method, NativeMnaEvaluationMethodV1::Initial);
    assert_eq!(desc.step_index, 0);
    assert_eq!(desc.lineage_id, expected_lineage);
    assert_eq!(desc.time_bits, t0.to_bits());
    assert_eq!(desc.h_bits, None);
    assert_eq!(desc.predecessor_lineage_id, None);
    assert_eq!(desc.x_owner_id, state.values().owner_id());
    assert_eq!(desc.capacity_bytes, state.values().capacity_bytes());
    assert_eq!(desc.source, receipt.physical.descriptor.source);
    assert_eq!(
        desc.structure_owner_ids,
        receipt.physical.descriptor.structure_owner_ids
    );
    assert_eq!(
        desc.branch_kind_owner_id,
        receipt.physical.descriptor.branch_kind_owner_id
    );
    assert_eq!(
        receipt.physical.descriptor,
        receipt.nonlinear.final_eval_descriptor
    );
    assert_eq!(receipt.nonlinear.final_x_owner_id, desc.x_owner_id);
    assert_eq!(receipt.initial_evaluation.coefficient_work, None);
    assert_eq!(receipt.physical.history_owner_ids, [None, None]);
    assert_eq!(receipt.physical.distinct_history_bytes, 0);
    assert!(receipt.physical.physical.energy.is_none());
    for w in [receipt.time_validation, receipt.publication] {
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
        128 + receipt.initial_evaluation.work.prepaid
            + paid_total(receipt.nonlinear.work)
            + receipt.physical.work.prepaid
    );
    assert_eq!(post.live_owners, pre.live_owners + owner_delta);
    assert_eq!(post.live_pin_slots, pre.live_pin_slots + owner_delta);
    assert_eq!(
        post.committed_bytes,
        pre.committed_bytes + u64::from(owner_delta) * desc.capacity_bytes
    );
    assert_eq!(post.payload_spent, pre.payload_spent);
    assert_eq!(post.pending_bytes, 0);
    assert_eq!(post.live_reservations, 0);
    assert_eq!(post.health, pre.health);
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

#[test]
fn public_initial_acceptance_adequate_corrected_and_strict_veto() {
    let (ctx, mut permit, limits) = context();
    let job = ctx.open_job(limits, &NO).unwrap();
    // A physical 1 Ω resistor to ground and a 2 A independent source
    // injecting current.  F=V-2, J=1, unique solution V=2. This scalar
    // exact correction is not a topology-dependent shortcut.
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
    let (guess, _) = job.import_f64(&[0.], &NO).unwrap();

    let before = ctx.snapshot().unwrap();
    let (a, ar) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &exact, -0., gmres(), policy(0.), &NO)
        .unwrap();
    checked_receipt(&a, &ar, 1, -0., before, ctx.snapshot().unwrap(), 0);
    assert_eq!(
        ar.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(ar.initial_evaluation.descriptor, ar.physical.descriptor);
    assert_eq!(a.values().owner_id(), exact.owner_id());
    assert_eq!(a.as_slice().as_ptr(), exact.as_slice().as_ptr());
    assert_eq!(ar.nonlinear.counts.directions_issued, 0);
    assert_eq!(ar.physical.physical.source_delivered_w, 4.);
    assert_eq!(ar.physical.physical.resistor_absorbed_w, 4.);

    let before = ctx.snapshot().unwrap();
    let (b, br) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &exact, 7.25, gmres(), policy(0.), &NO)
        .unwrap();
    checked_receipt(&b, &br, 2, 7.25, before, ctx.snapshot().unwrap(), 0);
    assert_eq!(a.values().owner_id(), b.values().owner_id());
    assert_ne!(a.descriptor().lineage_id, b.descriptor().lineage_id);
    assert_eq!(a.descriptor().time_bits, (-0_f64).to_bits());

    // A loose represented tolerance permits V=0 (F=-2) but actual
    // physical KCL is violated. This must not consume accepted lineage.
    let before = ctx.snapshot().unwrap();
    let error = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &guess, 8., gmres(), policy(3.), &NO)
        .unwrap_err();
    assert_eq!(error.stage, NativeMnaInitialAcceptanceStageV1::Physical);
    let NativeMnaInitialAcceptanceCauseV1::Physical(physical) = error.cause else {
        panic!("expected strict physical veto")
    };
    assert_eq!(physical.stage, NativeMnaPhysicalAuditStageV1::Kcl);
    assert!(matches!(
        physical.cause,
        NativeMnaPhysicalAuditCauseV1::Physics {
            code: NativeRlcPhysicsCodeV1::Kcl,
            ..
        }
    ));
    let checked = error.completed.nonlinear.unwrap();
    assert!(checked.initial_check.within_tolerance);
    assert_eq!(checked.counts.directions_issued, 0);
    assert!(error.completed.physical.is_none());
    let after = ctx.snapshot().unwrap();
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
    assert_eq!(
        after.work_spent - before.work_spent,
        64 + error.completed.initial_evaluation.unwrap().work.prepaid
            + paid_total(checked.work)
            + physical.work.prepaid
    );

    let before = ctx.snapshot().unwrap();
    let (c, cr) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &guess, 8., gmres(), policy(0.), &NO)
        .unwrap();
    checked_receipt(&c, &cr, 3, 8., before, ctx.snapshot().unwrap(), 1);
    assert_eq!(
        cr.disposition,
        NativeMnaInitialAcceptanceDispositionV1::MovedCorrected
    );
    assert_eq!(c.as_slice(), &[2.]);
    assert_eq!(guess.as_slice(), &[0.]);
    assert_ne!(c.values().owner_id(), guess.owner_id());
    assert_eq!(cr.nonlinear.counts.directions_completed, 1);
    assert_eq!(cr.nonlinear.counts.trials_completed, 1);
    assert_eq!(cr.physical.physical.source_delivered_w, 4.);
    assert_eq!(cr.physical.physical.resistor_absorbed_w, 4.);
    assert_eq!(cr.physical.physical.max_kcl_a, 0.);
    drop(c);
    drop(b);
    drop(a);
    drop(guess);
    drop(exact);
    drop(shape);
    drop(params);
    drop(records);
    no_resident(&ctx);
}
#[test]
#[ignore = "explicit 100k connected physical initial acceptance gate; run with --ignored"]
fn public_initial_acceptance_connected_100k_rc() {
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
    let pre = ctx.snapshot().unwrap();
    let (initial, receipt) = job
        .accept_native_mna_initial_v1(&mut permit, &shape, &guess, 1.25, gmres(), policy(0.), &NO)
        .unwrap();
    let after = ctx.snapshot().unwrap();
    checked_receipt(&initial, &receipt, 1, 1.25, pre, after, 0);
    assert_eq!(
        receipt.disposition,
        NativeMnaInitialAcceptanceDispositionV1::RepinnedAdequate
    );
    assert_eq!(initial.values().owner_id(), guess.owner_id());
    assert_eq!(initial.as_slice().as_ptr(), guess.as_slice().as_ptr());
    assert_eq!(receipt.nonlinear.counts.directions_issued, 0);
    assert_eq!(receipt.nonlinear.initial_check.checked_rows, U);
    assert_eq!(initial.as_slice().len(), U as usize);
    for (i, &v) in initial.as_slice()[..N as usize].iter().enumerate() {
        assert_eq!(v, if i % 2 == 0 { 1. } else { 2. });
    }
    assert!(initial.as_slice()[N as usize..].iter().all(|&x| x == 0.));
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
            a.inductor_stored_j,
            a.max_kcl_a,
            a.power_balance_w
        ),
        (power, power, 0., 0., stored, 0., 0., 0.)
    );
    assert!(a.max_storage_relative <= 64. * f64::EPSILON);
    assert!(a.max_kcl_relative <= 64. * f64::EPSILON);
    assert_eq!(
        receipt.physical.work.authorized,
        u128::from(272 * D + 3 * N + 1)
    );
    println!(
        "Initial acceptance: connected RC, nodes={N} devices={D} unknowns={U} power={power} W stored={stored} J lineage={} tracked_peak={} paid_delta={} (not time advancement or performance benchmark)",
        initial.descriptor().lineage_id,
        after.peak_resident_bytes,
        after.work_spent - pre.work_spent
    );
    drop(initial);
    drop(guess);
    drop(shape);
    drop(params);
    drop(records);
    no_resident(&ctx);
}
