//! Public explicit-defect integration: one coupled refinement and a connected
//! 131,072-node sparse solve. No timing claim or physical time-step acceptance.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;

static NO: AtomicBool = AtomicBool::new(false);

fn context(limits: ResourceLimitsV1) -> ResourceContextV1 {
    create_resource_context_v1(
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
    .unwrap()
}

fn gmres(max_iterations: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: 1,
        max_iterations,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}

fn policy(profile: NativeMnaDirectionProfileV1, absolute_a: f64) -> NativeMnaCorrectionPolicyV1 {
    NativeMnaCorrectionPolicyV1 {
        direction_profile: profile,
        damping: 1.,
        acceptance: NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(
            NativeMnaCorrectionToleranceV1 {
                absolute_a,
                absolute_v: 0.,
            },
        ),
    }
}

fn live(s: ResourceContextSnapshotV1) -> (u64, u64, u32, u32, u32) {
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_reservations,
        s.live_pin_slots,
    )
}

fn accepted(r: &NativeMnaCorrectionReceiptV1, n: u64) -> NativeMnaCorrectionVerifyReceiptV1 {
    assert_eq!(r.original_audit.checked_rows, n);
    let NativeMnaTrialAcceptanceReceiptV1::WithinRepresentedTolerance(v) = r.acceptance else {
        panic!("wrong final acceptance");
    };
    assert_eq!(v.checked_rows, n);
    assert_eq!(v.max_volt_upper_bits, 0);
    v
}

// This is only used for broad, independent dyadic ratio bounds on the
// small analytic circuit. The actual solver compares symbolic endpoints.
fn ratio(w: GmresDefectRatioWitnessV1) -> f64 {
    if w.numerator_mantissa == 0 {
        0.
    } else {
        (w.numerator_mantissa as f64 / w.denominator_mantissa as f64)
            * 2f64.powi(w.numerator_exponent - w.denominator_exponent)
    }
}

#[test]
fn public_defect_refines_nearzero_coupled_dc() {
    let limits = ResourceLimitsV1 {
        resident_bytes: 16 << 20,
        work_credits: 2_000_000,
        payload_bytes: 1 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = context(limits);
    let job = ctx.open_job(limits, &NO).unwrap();
    // Independent analytic circuit: R=1 to ground on each node and
    // R=2^50 between nodes. J=[1+q,-q;-q,1+q], b=[1+q,-q].
    // Exact solution is [1,0]; an initial global one-step GMRES may
    // accept a nearzero second component even though its local row
    // defect is order-one relative to that row's physical terms.
    let q = 2f64.powi(-50);
    let (records, _) = job
        .import_u64(
            &[
                0,
                0,
                2,
                u64::MAX,
                u64::MAX, // R to ground
                0,
                1,
                2,
                u64::MAX,
                u64::MAX, // R to ground
                0,
                0,
                1,
                u64::MAX,
                u64::MAX, // coupled R
                2,
                2,
                0,
                u64::MAX,
                u64::MAX, // injected b0
                2,
                2,
                1,
                u64::MAX,
                u64::MAX, // injected b1
            ],
            &NO,
        )
        .unwrap();
    let (params, _) = job
        .import_f64(&[1., 1., 2f64.powi(50), 1. + q, -q], &NO)
        .unwrap();
    let (x, _) = job.import_f64(&[0., 0.], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(2, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let evaluation = job.evaluate_native_mna_v1(&structure, &x, &NO).unwrap();
    let desc = evaluation.receipt().descriptor;
    assert_eq!(evaluation.col_ptr().as_slice(), &[0, 2, 4]);
    assert_eq!(evaluation.row_idx().as_slice(), &[0, 1, 0, 1]);
    assert_eq!(
        evaluation.jacobian_values().as_slice(),
        &[1. + q, -q, -q, 1. + q]
    );
    assert_eq!(evaluation.residual().as_slice(), &[-(1. + q), q]);
    assert_eq!(evaluation.residual_sum_error().as_slice(), &[0., 0.]);
    let before = ctx.snapshot().unwrap();

    // A generous explicit *final F(x) tolerance* must not weaken the
    // original-coordinate linear audit. The ordinary profile still fails
    // precisely that audit, rather than acquiring a hidden refinement.
    let tol = 2f64.powi(-40);
    let err = match job.correct_native_mna_once_v1(
        &evaluation,
        gmres(2),
        policy(NativeMnaDirectionProfileV1::Unprojected, tol),
        &NO,
    ) {
        Ok(_) => panic!("ordinary nearzero row unexpectedly passed"),
        Err(e) => e,
    };
    assert_eq!(err.stage, NativeMnaCorrectionStageV1::OriginalAudit);
    let NativeMnaCorrectionCauseV1::OriginalAudit {
        error,
        solver_prefix,
    } = err.cause
    else {
        panic!("expected actual original row audit failure");
    };
    assert!(matches!(
        error,
        NativeMnaCorrectionAuditErrorV1::Residual {
            row: 1,
            unit: NativeMnaResidualUnitV1::Ampere,
            ..
        }
    ));
    assert_eq!(solver_prefix.progress.iterations, 1);
    assert_eq!(solver_prefix.projection, None);
    assert_eq!(solver_prefix.defect_refinement, None);
    assert_eq!(live(ctx.snapshot().unwrap()), live(before));

    let (candidate, r) = job
        .correct_native_mna_once_v1(
            &evaluation,
            gmres(2),
            policy(
                NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement,
                tol,
            ),
            &NO,
        )
        .unwrap();
    let proof = r.defect_refinement.expect("selected actual defect receipt");
    assert_eq!(proof.status, GmresExactDefectStatusV1::Refined);
    assert_eq!(proof.plan_length, 13); // 2n+1+2z
    assert_eq!(proof.plan_requested_bytes, 104);
    assert!(proof.plan_actual_capacity_bytes >= 104);
    assert_eq!(proof.initial_progress.iterations, 1);
    assert_eq!(proof.correction_progress.unwrap().iterations, 2);
    assert_eq!(r.solver.progress.iterations, 2);
    assert!(proof.changed_columns > 0);
    assert!(proof.rechecked);
    assert_eq!(proof.current_bounds.lower.row, 1);
    assert!(ratio(proof.current_bounds.lower) > 0.25);
    let improved = proof
        .proposed_bounds
        .expect("actual proposed original probe");
    assert!(ratio(improved.upper) < 2f64.powi(-46));
    assert!(ratio(improved.upper) < ratio(proof.current_bounds.lower));
    assert_eq!(
        r.solver.progress.residual_norm_bits,
        Some(proof.final_normalized_residual_bits)
    );
    assert!(
        f64::from_bits(proof.final_normalized_residual_bits)
            <= f64::from_bits(proof.initial_progress.tolerance_bits.unwrap())
    );
    assert_eq!(
        r.solver.progress.rhs_norm_bits,
        proof.initial_progress.rhs_norm_bits
    );
    assert_eq!(r.projection, None);
    assert_eq!(r.input, desc);
    assert_eq!(r.candidate_owner_id, candidate.owner_id());
    assert_eq!(r.reevaluation.descriptor.x_owner_id, candidate.owner_id());
    let v = accepted(&r, 2);
    assert!(f64::from_bits(v.max_ampere_upper_bits) <= tol);
    // Analytic solution is [1,0]; local correction reaches order q²
    // accuracy on the nearzero component, not merely global 2e-14.
    assert!((candidate.as_slice()[0] - 1.).abs() <= 2f64.powi(-50));
    assert!(candidate.as_slice()[1].abs() <= 2f64.powi(-90));
    assert_eq!(x.as_slice(), &[0., 0.]);
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.live_owners, before.live_owners + 1);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + candidate.capacity_bytes()
    );
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(after.payload_spent, before.payload_spent);
    drop(candidate);
    assert_eq!(live(ctx.snapshot().unwrap()), live(before));
    drop(evaluation);
    drop(structure);
    drop(x);
    drop(params);
    drop(records);
    assert_eq!(live(ctx.snapshot().unwrap()), (0, 0, 0, 0, 0));
}

#[test]
#[ignore = "actual 131072-node connected sparse scale; run explicitly with --ignored --exact"]
fn public_defect_131072_connected_cycle() {
    const N: u64 = 131_072;
    const Z: u64 = 3 * N;
    const D: u64 = 2 * N + N / 2;
    const PAYLOAD: u64 = 48 * D + 8 * N;
    let limits = ResourceLimitsV1 {
        resident_bytes: 256 << 20,
        work_credits: 3_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = context(limits);
    let job = ctx.open_job(limits, &NO).unwrap();

    // One globally connected cycle with a shunt R=.5Ω per node and
    // next-neighbor R=1Ω. J=4I−adjacency, including the wraparound.
    // Periodic w=[1,0,-1,0] has zero sum of neighbors at *every* row,
    // including nonzero opposing terms at the zero rows. Jw=4w.
    // Signed current injection b=4w, normalized A=J/4, normalized b=w.
    // ||w||=sqrt(N/2)=256, all one-step GMRES arithmetic is dyadic.
    let want = |i: u64| match i % 4 {
        0 => 1.,
        2 => -1.,
        _ => 0.,
    };
    let (records, params) = {
        let mut rr = Vec::with_capacity((5 * D) as usize);
        let mut pp = Vec::with_capacity(D as usize);
        // Reverse authored record order exercises the real sparse compiler.
        for i in (0..N).rev() {
            rr.extend([0, i, N, u64::MAX, u64::MAX]);
            pp.push(0.5);
            rr.extend([0, i, (i + 1) % N, u64::MAX, u64::MAX]);
            pp.push(1.);
            if i % 2 == 0 {
                rr.extend([2, N, i, u64::MAX, u64::MAX]);
                pp.push(4. * want(i));
            }
        }
        assert_eq!(rr.len(), (5 * D) as usize);
        assert_eq!(pp.len(), D as usize);
        (
            job.import_u64(&rr, &NO).unwrap().0,
            job.import_f64(&pp, &NO).unwrap().0,
        )
    };
    let (x, _) = job.import_f64(&vec![0.; N as usize], &NO).unwrap();
    let source = job
        .bind_native_mna_source_v1(N, &records, &params, &NO)
        .unwrap();
    let structure = job.compile_native_mna_structure_v1(&source, &NO).unwrap();
    let sr = structure.receipt();
    assert_eq!(
        (sr.source.unknowns, sr.source.devices, sr.structural_nnz),
        (N, D, Z)
    );
    assert_eq!(sr.max_col_len, 3);
    let evaluation = job.evaluate_native_mna_v1(&structure, &x, &NO).unwrap();
    let desc = evaluation.receipt().descriptor;
    assert_eq!(desc.numeric_nnz, Z);
    assert_eq!(desc.numeric_coordinate_owner_ids, sr.owner_ids);
    let ptr = evaluation.col_ptr().as_slice();
    let rows = evaluation.row_idx().as_slice();
    let values = evaluation.jacobian_values().as_slice();
    for i in 0..N {
        let col = i as usize;
        assert_eq!(ptr[col], 3 * i);
        let mut expected = [(i + N - 1) % N, i, (i + 1) % N];
        expected.sort_unstable();
        assert_eq!(&rows[3 * col..3 * col + 3], &expected);
        for (k, row) in expected.into_iter().enumerate() {
            assert_eq!(values[3 * col + k], if row == i { 4. } else { -1. });
        }
        assert_eq!(evaluation.residual().as_slice()[col], -4. * want(i));
        assert_eq!(evaluation.residual_sum_error().as_slice()[col], 0.);
    }
    assert_eq!(ptr[N as usize], Z);
    let before = ctx.snapshot().unwrap();
    assert_eq!(before.payload_spent, PAYLOAD);
    let (candidate, r) = job
        .correct_native_mna_once_v1(
            &evaluation,
            gmres(1),
            policy(
                NativeMnaDirectionProfileV1::ExactOriginalDefectRefinement,
                0.,
            ),
            &NO,
        )
        .unwrap();
    let proof = r.defect_refinement.expect("actual selected proof");
    assert_eq!(proof.status, GmresExactDefectStatusV1::AlreadyAdequate);
    assert_eq!(proof.initial_progress.iterations, 1);
    assert_eq!(r.solver.progress.iterations, 1);
    assert_eq!(r.solver.progress.rhs_norm_bits, Some(256f64.to_bits()));
    assert_eq!(proof.correction_progress, None);
    assert_eq!(proof.proposed_bounds, None);
    assert_eq!(proof.changed_columns, 0);
    assert!(!proof.rechecked);
    assert_eq!(proof.final_normalized_residual_bits, 0);
    assert_eq!(r.solver.progress.residual_norm_bits, Some(0));
    assert_eq!(proof.plan_length, 2 * N + 1 + 2 * Z);
    assert_eq!(
        proof.plan_requested_bytes,
        8 * u128::from(proof.plan_length)
    );
    assert!(u128::from(proof.plan_actual_capacity_bytes) >= proof.plan_requested_bytes);
    // Exact original defect is zero, D=8 on row0 and D=2 at zero
    // rows. Equal zero ratios retain the genuine first-row witness.
    let zero = GmresDefectRatioWitnessV1 {
        row: 0,
        numerator_mantissa: 0,
        numerator_exponent: 0,
        denominator_mantissa: 1 << 52,
        denominator_exponent: -49,
    };
    assert_eq!(proof.current_bounds.lower, zero);
    assert_eq!(proof.current_bounds.upper, zero);
    // Actual plan L+10n+9z; one current probe 2624n+256z.
    assert_eq!(proof.authorized_delta, 3437 * u128::from(N) + 1);
    assert!(proof.actions_delta > N as u128);
    assert!(r.solver.work.authorized > proof.authorized_delta);
    assert_eq!(r.projection, None);
    assert_eq!(r.input, desc);
    assert_eq!(r.candidate_owner_id, candidate.owner_id());
    assert_eq!(r.reevaluation.descriptor.x_owner_id, candidate.owner_id());
    assert_eq!(accepted(&r, N).max_ampere_upper_bits, 0);
    for i in 0..N as usize {
        assert_eq!(candidate.as_slice()[i], want(i as u64));
        assert_eq!(x.as_slice()[i].to_bits(), 0);
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.live_owners, before.live_owners + 1);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + candidate.capacity_bytes()
    );
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(after.payload_spent, PAYLOAD);
    assert!(after.peak_resident_bytes <= limits.resident_bytes);
    println!(
        "N1c2b connected cycle: nodes={N} J_nnz={Z} exact plan={} actual plan bytes={} proof authorized={} proof actions={} peak native bytes={}",
        proof.plan_length,
        proof.plan_actual_capacity_bytes,
        proof.authorized_delta,
        proof.actions_delta,
        after.peak_resident_bytes
    );
    drop(candidate);
    assert_eq!(live(ctx.snapshot().unwrap()), live(before));
    drop(evaluation);
    drop(structure);
    drop(x);
    drop(params);
    drop(records);
    let final_s = ctx.snapshot().unwrap();
    assert_eq!(live(final_s), (0, 0, 0, 0, 0));
    assert_eq!(final_s.payload_spent, PAYLOAD);
}
