//! Public scoped nonlinear controller evidence: actual retained direction,
//! complete rejection, continuation, and honest represented tolerance.
//! No exact-law, physical convergence, rank or performance claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);

fn gmres(restart: u64, iterations: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart,
        max_iterations: iterations,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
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

#[test]
fn public_nonlinear_controller_100k_one_direction_two_trials() {
    const N: u64 = 100_000;
    const HIGH: u64 = 54_048;
    const PAYLOAD: u64 = 16_000_000;
    let limits = ResourceLimitsV1 {
        resident_bytes: 96 << 20,
        work_credits: 1_200_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        reservations: 48,
        pins: 128,
        metadata_bytes: u64::MAX,
    };
    let (ctx, mut permit) =
        create_native_mna_nonlinear_context_v1(ResourceRequestV1::ExplicitV1(limits), slots, &NO)
            .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    let injection = |i: u64| if i < HIGH { 10.0 } else { 5.0 };
    let mut topology = Vec::with_capacity(15 * N as usize);
    let mut params = Vec::with_capacity(4 * N as usize);
    // Same genuine normalized J=I, b=5/2.5 exact dyadic construction as
    // public D2 scale proof. All 100k nonlinear rows active, reverse order.
    for i in (0..N).rev() {
        topology.extend([
            0,
            i,
            N,
            u64::MAX,
            u64::MAX,
            6,
            i,
            N,
            u64::MAX,
            u64::MAX,
            2,
            N,
            i,
            u64::MAX,
            u64::MAX,
        ]);
        params.extend([1., 1., 1., injection(i)]);
    }
    let (records, _) = job.import_u64(&topology, &NO).unwrap();
    let (parameters, _) = job.import_f64(&params, &NO).unwrap();
    drop(topology);
    drop(params);
    let (x, _) = job.import_f64(&vec![0.; N as usize], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(N, &records, &parameters, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = structure.receipt();
    assert_eq!(
        (
            sr.source.nodes,
            sr.source.devices,
            sr.structural_nnz,
            sr.terms
        ),
        (N, 3 * N, N, 2 * N)
    );
    let current = job.evaluate_native_mna_v1(&structure, &x, &NO).unwrap();
    assert_eq!(current.receipt().descriptor.numeric_nnz, N);
    for i in 0..N as usize {
        assert_eq!(current.residual().as_slice()[i], -injection(i as u64));
        assert_eq!(current.jacobian_values().as_slice()[i], 2.);
        assert_eq!(current.residual_sum_error().as_slice()[i], 0.);
    }
    let before = ctx.snapshot().unwrap();
    assert_eq!(before.payload_spent, PAYLOAD);
    let policy = NativeMnaNonlinearPolicyV1 {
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
        max_backtracks_per_direction: 1,
    };
    // Full δ at high injection is 5: F=5+expm1(5)-10 > 10.
    // Half δ is 2.5: F=2.5+expm1(2.5)-10 ~=3.68249, strict
    // descent but not tolerance zero. Exactly one direction, not a second
    // solve on backtrack. Limit must be an error, not partial convergence.
    let error = job
        .solve_native_mna_v1(&mut permit, &current, gmres(1, 1), policy, &NO)
        .unwrap_err();
    assert_eq!(error.stage, NativeMnaNonlinearStageV1::DirectionSchedule);
    assert!(matches!(
        error.cause,
        NativeMnaNonlinearCauseV1::Limit {
            code: NativeMnaNonlinearLimitCodeV1::IterationLimit,
            lambda_bits: None,
            work: None
        }
    ));
    assert_eq!(
        error.counts,
        NativeMnaNonlinearCountsV1 {
            directions_issued: 1,
            directions_completed: 1,
            trials_issued: 2,
            trials_completed: 2,
            accepted_iterations: 1,
            rejected_trials: 1
        }
    );
    let initial = error.initial_check.unwrap();
    assert!(!initial.within_tolerance);
    assert_eq!(initial.checked_rows, N);
    assert_eq!(initial.max_ampere_upper_bits, 10f64.to_bits());
    let final_trial = error.last_completed_decision.unwrap();
    assert_eq!(
        final_trial.outcome,
        NativeMnaNonlinearDecisionOutcomeV1::AcceptedForContinuation
    );
    assert_eq!(final_trial.checked_rows, N);
    assert_eq!(final_trial.bounds.old_lower_bits, [10f64.to_bits(), 0]);
    assert_eq!(final_trial.bounds.old_upper_bits, [10f64.to_bits(), 0]);
    let lo = f64::from_bits(final_trial.bounds.new_lower_bits[0]);
    let hi = f64::from_bits(final_trial.bounds.new_upper_bits[0]);
    assert!(3.6 < lo && lo <= hi && hi < 4.);
    assert_eq!(final_trial.bounds.new_lower_bits[1], 0);
    assert_eq!(final_trial.bounds.new_upper_bits[1], 0);
    let w = error.work;
    assert_eq!(w.validate, 128);
    assert_eq!(w.initial_check, 20 * u128::from(N));
    assert_eq!(w.direction_schedule, 64);
    assert_eq!(w.trial_schedule, 256);
    assert_eq!(w.candidate_scale, 4 * u128::from(N));
    assert_eq!(w.candidate_add, 14 * u128::from(N));
    assert_eq!(w.original_audit, 296 * u128::from(N));
    assert_eq!(w.decision, 2 * (44 * u128::from(N) + 128));
    assert_eq!(final_trial.work.prepaid, 44 * u128::from(N) + 128);
    assert!(w.solver > 0 && w.reevaluation > 0);
    let after = ctx.snapshot().unwrap();
    // Exclusive test: all actual helper calls completed; this cheap limit
    // has no partial operation. Independently reconcile actual charged delta.
    assert_eq!(after.work_spent - before.work_spent, paid_total(w));
    assert_eq!(
        (
            after.committed_bytes,
            after.pending_bytes,
            after.live_owners,
            after.live_reservations,
            after.live_pin_slots
        ),
        (
            before.committed_bytes,
            before.pending_bytes,
            before.live_owners,
            before.live_reservations,
            before.live_pin_slots
        )
    );
    assert_eq!(after.payload_spent, PAYLOAD);
    assert!(after.peak_resident_bytes <= limits.resident_bytes);
    assert!(x.as_slice().iter().all(|&v| v == 0.));
    // Actual resource snapshot, not a speed or estimated capacity claim.
    println!(
        "D3c n={N} actual directions={} trials={} reject={} accepted={} residual_lower={lo} residual_upper={hi} actual_work={} actual_peak_native_bytes={} payload={}",
        error.counts.directions_completed,
        error.counts.trials_completed,
        error.counts.rejected_trials,
        error.counts.accepted_iterations,
        paid_total(w),
        after.peak_resident_bytes,
        after.payload_spent
    );
    drop(current);
    drop(structure);
    drop(x);
    drop(parameters);
    drop(records);
    let done = ctx.snapshot().unwrap();
    assert_eq!(
        (
            done.committed_bytes,
            done.pending_bytes,
            done.live_owners,
            done.live_reservations,
            done.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
}

#[test]
fn public_nonlinear_controller_coupled_tolerance_and_initial_root() {
    let limits = ResourceLimitsV1 {
        resident_bytes: 1_000_000,
        work_credits: 1_000_000,
        payload_bytes: 1_000_000,
        disk_bytes: 0,
        workers: 1,
    };
    let slots = LedgerSlotsV1 {
        jobs: 2,
        owners: 64,
        reservations: 24,
        pins: 64,
        metadata_bytes: 1_000_000,
    };
    let (ctx, mut permit) =
        create_native_mna_nonlinear_context_v1(ResourceRequestV1::ExplicitV1(limits), slots, &NO)
            .unwrap();
    let job = ctx.open_job(limits, &NO).unwrap();
    let na = u64::MAX;
    // Both nonlinear nodes share a real cross conductance, so J contains
    // actual off-diagonal entries and the solve is not independent scalars.
    let (r, _) = job
        .import_u64(
            &[
                0, 0, 2, na, na, 0, 1, 2, na, na, 6, 0, 2, na, na, 6, 1, 2, na, na, 0, 0, 1, na,
                na, 2, 2, 0, na, na, 2, 2, 1, na, na,
            ],
            &NO,
        )
        .unwrap();
    let (p, _) = job
        .import_f64(&[1., 1., 1., 1., 1., 1., 1., 1., 1.], &NO)
        .unwrap();
    let (x, _) = job.import_f64(&[0., 0.], &NO).unwrap();
    let src = job.bind_native_mna_source_v1(2, &r, &p, &NO).unwrap();
    let st = job.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ev = job.evaluate_native_mna_v1(&st, &x, &NO).unwrap();
    assert_eq!(ev.jacobian_values().as_slice(), &[3., -1., -1., 3.]);
    let policy = NativeMnaNonlinearPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        tolerance: NativeMnaCorrectionToleranceV1 {
            absolute_a: 0.15,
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
    let before = ctx.snapshot().unwrap();
    let result = job
        .solve_native_mna_v1(&mut permit, &ev, gmres(2, 4), policy, &NO)
        .unwrap();
    let NativeMnaNonlinearOutcomeV1::WithinRepresentedTolerance { iterate, receipt } = result
    else {
        panic!("actual coupled tolerance")
    };
    assert_eq!(receipt.counts.directions_completed, 1);
    assert_eq!(receipt.counts.accepted_iterations, 1);
    for &v in iterate.as_slice() {
        assert!((v - 0.5).abs() < 1e-12);
    }
    let decision = receipt.final_decision.unwrap();
    assert_eq!(
        decision.outcome,
        NativeMnaNonlinearDecisionOutcomeV1::WithinRepresentedTolerance
    );
    let hi = f64::from_bits(decision.bounds.new_upper_bits[0]);
    assert!(0.14 < hi && hi <= 0.15);
    assert_eq!(receipt.final_x_owner_id, iterate.owner_id());
    assert_eq!(
        ctx.snapshot().unwrap().work_spent - before.work_spent,
        paid_total(receipt.work)
    );
    let fresh = job.evaluate_native_mna_v1(&st, &iterate, &NO).unwrap();
    let before_initial = ctx.snapshot().unwrap();
    let receipt = match job
        .solve_native_mna_v1(&mut permit, &fresh, gmres(2, 4), policy, &NO)
        .unwrap()
    {
        NativeMnaNonlinearOutcomeV1::InitialWithinRepresentedTolerance { receipt } => receipt,
        _ => panic!("actual initial tolerance"),
    };
    assert_eq!(receipt.counts, NativeMnaNonlinearCountsV1::default());
    assert_eq!(receipt.final_x_owner_id, iterate.owner_id());
    assert_eq!(receipt.work.initial_check, 40);
    assert_eq!(
        ctx.snapshot().unwrap().work_spent - before_initial.work_spent,
        paid_total(receipt.work)
    );
    drop(fresh);
    drop(iterate);
    assert_eq!(x.as_slice(), &[0., 0.]);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
}
