//! Standalone public N1c1 projection coverage: actual 100,000 independent
//! grounded DC nodes plus one analytic two-coordinate BE inductor control.
//! No physical-state acceptance/time advance or performance claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn policy(profile: NativeMnaDirectionProfileV1) -> NativeMnaCorrectionPolicyV1 {
    NativeMnaCorrectionPolicyV1 {
        direction_profile: profile,
        damping: 1.,
        acceptance: NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(
            NativeMnaCorrectionToleranceV1 {
                absolute_a: 0.,
                absolute_v: 0.,
            },
        ),
    }
}
fn gmres(max_iterations: u64, absolute_tolerance: f64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 1,
        max_iterations,
        relative_tolerance: 2e-14,
        absolute_tolerance,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn verify_zero(r: &NativeMnaCorrectionReceiptV1, n: u64) {
    assert_eq!(r.original_audit.checked_rows, n);
    let NativeMnaTrialAcceptanceReceiptV1::WithinRepresentedTolerance(v) = r.acceptance else {
        panic!("not represented tolerance")
    };
    assert_eq!(v.checked_rows, n);
    assert_eq!((v.max_ampere_upper_bits, v.max_volt_upper_bits), (0, 0));
}

#[test]
fn public_selected_exact_projection_100k_grounded_nodes() {
    const N: u64 = 100_000;
    const HIGH: u64 = 54_048;
    const PAYLOAD: u64 = 104 * N;
    let limits = ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 700_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    // R=1, current injection 1 or 2. J=I and b has squared norm
    // 4*54,048+45,952 = 262,144 = 512², so the one real GMRES
    // direction is exact. Reverse records exercise genuine sparse sorting.
    let want = |i: u64| if i < HIGH { 2.0f64 } else { 1.0f64 };
    let (records, _) = {
        let mut v = Vec::with_capacity(10 * N as usize);
        for i in (0..N).rev() {
            v.extend([0, i, N, u64::MAX, u64::MAX, 2, N, i, u64::MAX, u64::MAX]);
        }
        job.import_u64(&v, &NO).unwrap()
    };
    let (parameters, _) = {
        let mut v = Vec::with_capacity(2 * N as usize);
        for i in (0..N).rev() {
            v.extend([1., want(i)]);
        }
        job.import_f64(&v, &NO).unwrap()
    };
    let (x, _) = job.import_f64(&vec![0.; N as usize], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(N, &records, &parameters, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = structure.receipt();
    assert_eq!(
        (sr.source.unknowns, sr.source.devices, sr.structural_nnz),
        (N, 2 * N, N)
    );
    let evaluation = job.evaluate_native_mna_v1(&structure, &x, &NO).unwrap();
    let desc = evaluation.receipt().descriptor;
    assert_eq!(desc.numeric_coordinate_owner_ids, sr.owner_ids);
    assert_eq!(desc.numeric_nnz, N);
    for i in 0..N as usize {
        assert_eq!(evaluation.col_ptr().as_slice()[i], i as u64);
        assert_eq!(evaluation.row_idx().as_slice()[i], i as u64);
        assert_eq!(evaluation.jacobian_values().as_slice()[i], 1.);
        assert_eq!(evaluation.residual().as_slice()[i], -want(i as u64));
        assert_eq!(evaluation.residual_sum_error().as_slice()[i], 0.);
    }
    assert_eq!(evaluation.col_ptr().as_slice()[N as usize], N);
    let base = ctx.snapshot().unwrap();
    assert_eq!(base.payload_spent, PAYLOAD);
    // First the unchanged explicit unprojected public path; release its
    // output before running the selected proof against the SAME input.
    let (ordinary, old) = job
        .correct_native_mna_once_v1(
            &evaluation,
            gmres(1, 0.),
            policy(NativeMnaDirectionProfileV1::Unprojected),
            &NO,
        )
        .unwrap();
    assert_eq!(old.projection, None);
    assert_eq!(old.solver.progress.iterations, 1);
    verify_zero(&old, N);
    for (i, &v) in ordinary.as_slice().iter().enumerate() {
        assert_eq!(v.to_bits(), want(i as u64).to_bits());
    }
    drop(ordinary);
    let prior = ctx.snapshot().unwrap();
    assert_eq!(prior.committed_bytes, base.committed_bytes);
    assert_eq!(prior.live_owners, base.live_owners);
    assert_eq!(prior.live_pin_slots, base.live_pin_slots);
    assert_eq!(prior.pending_bytes, base.pending_bytes);
    assert_eq!(prior.live_reservations, base.live_reservations);

    let (selected, result) = job
        .correct_native_mna_once_v1(
            &evaluation,
            gmres(1, 0.),
            policy(NativeMnaDirectionProfileV1::ExactOriginalSingleton),
            &NO,
        )
        .unwrap();
    assert_eq!(result.input, desc);
    assert_eq!(result.candidate_owner_id, selected.owner_id());
    assert_eq!(
        result.reevaluation.descriptor.x_owner_id,
        selected.owner_id()
    );
    let proof = result.projection.expect("explicit selected proof");
    assert_eq!(
        proof.algorithm,
        GmresExactProjectionAlgorithmV1::ExactOriginalSingletonV1
    );
    // All rows force one distinct coordinate. One sweep: initial n,
    // row init 2n, count/propose columns 2n, two slot passes 16n,
    // each proof writes one column n, finish 1. No changed bits/recheck.
    let proof_work = 22 * u128::from(N) + 1;
    let proof_actions = 5 * u128::from(N) + 2 * u128::from(N.div_ceil(256)) + 1;
    assert_eq!(
        (proof.sweeps, proof.proved_columns, proof.changed_columns),
        (1, N, 0)
    );
    assert_eq!(
        (proof.authorized_delta, proof.actions_delta),
        (proof_work, proof_actions)
    );
    assert!(!proof.rechecked);
    assert_eq!(proof.final_normalized_residual_bits, 0);
    assert_eq!(result.solver.progress, old.solver.progress);
    assert_eq!(result.solver.progress.rhs_norm_bits, Some(512f64.to_bits()));
    assert_eq!(result.solver.progress.residual_norm_bits, Some(0));
    assert_eq!(
        result.solver.work.authorized,
        old.solver.work.authorized + proof_work
    );
    assert_eq!(
        result.solver.work.actions,
        old.solver.work.actions + proof_actions
    );
    assert_eq!(result.solver.work.barriers, old.solver.work.barriers);
    assert_eq!(result.solver.lengths, old.solver.lengths);
    assert_eq!(result.solver.lengths, [N, 3 * N + 7]);
    assert_eq!(result.solver.requested_bytes, old.solver.requested_bytes);
    // Proof inputs are actually pinned unnormalized J and the genuine
    // -F owner, deduplicated with common canonical coordinates. No new
    // numerical allocation: the existing -F pin simply lives longer.
    assert_eq!(
        result.solver.distinct_input_bytes,
        u128::from(evaluation.col_ptr().capacity_bytes())
            + u128::from(evaluation.row_idx().capacity_bytes())
            + u128::from(result.normalization.actual_capacity_bytes[1])
            + u128::from(result.normalization.actual_capacity_bytes[2])
            + u128::from(evaluation.jacobian_values().capacity_bytes())
            + u128::from(result.negative_rhs.actual_capacity_bytes)
    );
    assert_eq!(
        old.solver.distinct_input_bytes,
        u128::from(evaluation.col_ptr().capacity_bytes())
            + u128::from(evaluation.row_idx().capacity_bytes())
            + u128::from(old.normalization.actual_capacity_bytes[1])
            + u128::from(old.normalization.actual_capacity_bytes[2])
    );
    verify_zero(&result, N);
    for (i, &v) in selected.as_slice().iter().enumerate() {
        assert_eq!(v.to_bits(), want(i as u64).to_bits());
        assert_eq!(x.as_slice()[i].to_bits(), 0);
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        after.accepted_allocations - prior.accepted_allocations,
        prior.accepted_allocations - base.accepted_allocations
    );
    assert_eq!(after.live_owners, prior.live_owners + 1);
    assert_eq!(after.live_pin_slots, prior.live_pin_slots + 1);
    assert_eq!(
        after.committed_bytes,
        prior.committed_bytes + selected.capacity_bytes()
    );
    assert_eq!(after.payload_spent, PAYLOAD);
    assert!(after.peak_resident_bytes <= limits.resident_bytes);
    drop(selected);
    let done = ctx.snapshot().unwrap();
    assert_eq!(
        (
            done.committed_bytes,
            done.pending_bytes,
            done.live_owners,
            done.live_reservations,
            done.live_pin_slots
        ),
        (
            base.committed_bytes,
            base.pending_bytes,
            base.live_owners,
            base.live_reservations,
            base.live_pin_slots
        )
    );
    drop(evaluation);
    drop(structure);
    drop(x);
    drop(parameters);
    drop(records);
    let end = ctx.snapshot().unwrap();
    assert_eq!(
        (
            end.committed_bytes,
            end.pending_bytes,
            end.live_owners,
            end.live_reservations,
            end.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(end.payload_spent, PAYLOAD);
}

#[test]
fn public_selected_projection_be_inductor_tiny_anchor_changed_recheck() {
    let limits = ResourceLimitsV1 {
        resident_bytes: 8 << 20,
        work_credits: 1_000_000,
        payload_bytes: 4096,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 64,
            reservations: 32,
            pins: 64,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    // L=1, h=1, previous i=1, I entering from ground eps=2^-52.
    // Fcenter=[-eps,+1] at x=0; J=[0 1; 1 -1], both row scales=1.
    // Force the *explicit* normalized tolerance to admit zero initial
    // direction (norm b=1 within atol=2); the strict original center
    // audit must independently reject that direction. Selected exact
    // projection proves i=eps first, then v=eps-1 exactly next sweep.
    // This is not a claim that loose GMRES tolerance certifies physics.
    let eps = f64::EPSILON;
    let (records, _) = job
        .import_u64(
            &[5, 0, 1, u64::MAX, u64::MAX, 2, 1, 0, u64::MAX, u64::MAX],
            &NO,
        )
        .unwrap();
    let (parameters, _) = job.import_f64(&[1., 0., eps], &NO).unwrap();
    let (x, _) = job.import_f64(&[0., 0.], &NO).unwrap();
    let (previous, _) = job.import_f64(&[17., 1.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(1, &records, &parameters, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let e = job
        .evaluate_native_mna_mode_v1(
            &structure,
            &x,
            NativeMnaEvaluationModeV1::BackwardEuler {
                h: 1.,
                previous: &previous,
            },
            &NO,
        )
        .unwrap();
    assert_eq!(e.col_ptr().as_slice(), &[0, 1, 3]);
    assert_eq!(e.row_idx().as_slice(), &[1, 0, 1]);
    assert_eq!(e.jacobian_values().as_slice(), &[1., 1., -1.]);
    assert_eq!(e.residual().as_slice(), &[-eps, 1.]);
    assert_eq!(e.row_unit(0), Some(NativeMnaResidualUnitV1::Ampere));
    assert_eq!(e.row_unit(1), Some(NativeMnaResidualUnitV1::Volt));
    let base = ctx.snapshot().unwrap();
    let Err(err) = job.correct_native_mna_once_v1(
        &e,
        gmres(2, 2.),
        policy(NativeMnaDirectionProfileV1::Unprojected),
        &NO,
    ) else {
        panic!("zero direction must fail original audit")
    };
    assert_eq!(err.stage, NativeMnaCorrectionStageV1::OriginalAudit);
    let NativeMnaCorrectionCauseV1::OriginalAudit {
        error,
        solver_prefix,
    } = err.cause
    else {
        panic!("wrong audit cause")
    };
    assert!(matches!(
        error,
        NativeMnaCorrectionAuditErrorV1::Residual {
            row: 0,
            unit: NativeMnaResidualUnitV1::Ampere,
            ..
        }
    ));
    assert_eq!(solver_prefix.projection, None);
    assert_eq!(solver_prefix.progress.iterations, 0);
    let prior = ctx.snapshot().unwrap();
    assert_eq!(
        (
            prior.committed_bytes,
            prior.live_owners,
            prior.live_pin_slots,
            prior.pending_bytes,
            prior.live_reservations
        ),
        (
            base.committed_bytes,
            base.live_owners,
            base.live_pin_slots,
            base.pending_bytes,
            base.live_reservations
        )
    );
    let (candidate, r) = job
        .correct_native_mna_once_v1(
            &e,
            gmres(2, 2.),
            policy(NativeMnaDirectionProfileV1::ExactOriginalSingleton),
            &NO,
        )
        .unwrap();
    assert_eq!(candidate.as_slice(), &[eps - 1., eps]);
    assert_eq!(previous.as_slice(), &[17., 1.]);
    assert_eq!(x.as_slice(), &[0., 0.]);
    let proof = r.projection.unwrap();
    assert_eq!(
        (proof.sweeps, proof.proved_columns, proof.changed_columns),
        (2, 2, 2)
    );
    // n=2,z=3. Unknown slots U_s=(3,1), one proof per sweep.
    assert_eq!((proof.authorized_delta, proof.actions_delta), (102, 25));
    assert!(proof.rechecked);
    assert_eq!(proof.final_normalized_residual_bits, 0);
    assert_eq!(r.solver.progress.iterations, 0);
    assert_eq!(
        r.solver.progress.matvecs,
        solver_prefix.progress.matvecs + 1
    );
    assert_eq!(
        r.solver.progress.explicit_residuals,
        solver_prefix.progress.explicit_residuals + 1
    );
    assert_eq!(r.solver.progress.residual_norm_bits, Some(0));
    // Recheck tariff 5n+8z+1=35, actions=zero1+columns2+entry
    // groups2+subtract2+norm3=10, in same solver meter.
    assert_eq!(
        r.solver.work.authorized,
        solver_prefix.work.authorized + 102 + 35
    );
    assert_eq!(r.solver.work.actions, solver_prefix.work.actions + 25 + 10);
    verify_zero(&r, 2);
    assert_eq!(
        r.reevaluation.descriptor.history_owner_ids,
        [Some(previous.owner_id()), None]
    );
    drop(candidate);
    let done = ctx.snapshot().unwrap();
    assert_eq!(
        (
            done.committed_bytes,
            done.live_owners,
            done.live_pin_slots,
            done.pending_bytes,
            done.live_reservations
        ),
        (
            base.committed_bytes,
            base.live_owners,
            base.live_pin_slots,
            base.pending_bytes,
            base.live_reservations
        )
    );
    drop(e);
    drop(structure);
    drop(previous);
    drop(x);
    drop(parameters);
    drop(records);
    let end = ctx.snapshot().unwrap();
    assert_eq!(
        (
            end.committed_bytes,
            end.live_owners,
            end.live_pin_slots,
            end.pending_bytes,
            end.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
}
