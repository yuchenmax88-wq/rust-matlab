//! Standalone genuine 100k diagonal correction, independently dyadic-exact.
//! Not a dense matrix or a measured MATLAB comparison; real native owners.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
#[test]
fn independent_n0c_100k_diagonal_correction_v() {
    const N: u64 = 100_000;
    const N2: u64 = 54_048; // 4*N2+(N-N2)=262144=512²
    const PAYLOAD: u64 = 10_400_000;
    let l = ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 350_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    let want = |i: u64| if i < N2 { 2.0f64 } else { 1.0f64 };
    // All 100k actual equations have nonzero RHS. R=1Ω at every node;
    // independent current enters each from ground. Reverse topology forces
    // genuine symbolic sorting; no dense or sparse-to-dense conversion.
    let mut rr = Vec::with_capacity(10 * N as usize);
    let mut pp = Vec::with_capacity(2 * N as usize);
    for i in (0..N).rev() {
        rr.extend([0, i, N, u64::MAX, u64::MAX, 2, N, i, u64::MAX, u64::MAX]);
        pp.extend([1., want(i)]);
    }
    let (t, _) = j.import_u64(&rr, &NO).unwrap();
    let (m, _) = j.import_f64(&pp, &NO).unwrap();
    drop(rr);
    drop(pp);
    let (x, _) = j.import_f64(&vec![0.; N as usize], &NO).unwrap();
    assert_eq!(ctx.snapshot().unwrap().payload_spent, PAYLOAD);
    let src = j.bind_native_mna_source_v1(N, &t, &m, &NO).unwrap();
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ar = a.receipt();
    assert_eq!(
        (
            ar.source.unknowns,
            ar.source.devices,
            ar.terms,
            ar.structural_nnz,
            ar.max_col_len
        ),
        (N, 2 * N, N, N, 1)
    );
    for i in 0..N {
        assert_eq!(a.col_ptr().as_slice()[i as usize], i);
        assert_eq!(a.row_idx().as_slice()[i as usize], i);
    }
    assert_eq!(a.col_ptr().as_slice()[N as usize], N);
    let ev = j.evaluate_native_mna_v1(&a, &x, &NO).unwrap();
    let er = ev.receipt();
    assert_eq!(
        (er.descriptor.structural_nnz, er.descriptor.numeric_nnz),
        (N, N)
    );
    assert_eq!(
        er.descriptor.coordinate_storage,
        NativeMnaCoordinateStorageV1::BorrowedStructure
    );
    for i in 0..N {
        assert_eq!(
            ev.residual().as_slice()[i as usize].to_bits(),
            (-want(i)).to_bits()
        );
        assert_eq!(ev.residual_sum_error().as_slice()[i as usize].to_bits(), 0);
        assert_eq!(
            ev.jacobian_values().as_slice()[i as usize].to_bits(),
            1f64.to_bits()
        );
    }
    let before = ctx.snapshot().unwrap();
    let policy = GmresPolicyV1 {
        restart: 1,
        max_iterations: 1,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    };
    // Exact final tolerances are achievable: normalized J=I, positive RHS
    // norm512 with every normalized basis component exact dyadic, Arnoldi and
    // one-step reconstruction exact, no synthetic zero or arbitrary tolerance.
    let tol = NativeMnaCorrectionToleranceV1 {
        absolute_a: 0.,
        absolute_v: 0.,
    };
    let (candidate, r) = j
        .correct_native_mna_once_v1(
            &ev,
            policy,
            NativeMnaCorrectionPolicyV1 {
                direction_profile: NativeMnaDirectionProfileV1::Unprojected,
                damping: 1.,
                acceptance: NativeMnaCorrectionAcceptanceV1::RepresentedTolerance(tol),
            },
            &NO,
        )
        .unwrap();
    assert_eq!(r.input, er.descriptor);
    assert_eq!(r.candidate_owner_id, candidate.owner_id());
    assert_eq!(r.reevaluation.descriptor.x_owner_id, candidate.owner_id());
    assert_eq!(r.reevaluation.descriptor.structure_owner_ids, ar.owner_ids);
    assert_eq!(r.solver.progress.iterations, 1);
    assert_eq!(r.solver.progress.rhs_norm_bits, Some(512f64.to_bits()));
    assert_eq!(r.solver.progress.residual_norm_bits, Some(0));
    assert_eq!(r.original_audit.checked_rows, N);
    assert_eq!(r.candidate_scale, None);
    let NativeMnaTrialAcceptanceReceiptV1::WithinRepresentedTolerance(verification) = r.acceptance
    else {
        panic!("wrong acceptance")
    };
    assert_eq!(verification.checked_rows, N);
    assert_eq!(verification.max_ampere_upper_bits, 0);
    assert_eq!(verification.max_volt_upper_bits, 0);
    for i in 0..N {
        assert_eq!(
            candidate.as_slice()[i as usize].to_bits(),
            want(i).to_bits()
        );
        assert_eq!(x.as_slice()[i as usize].to_bits(), 0);
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.live_owners, before.live_owners + 1);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
    assert_eq!(after.pending_bytes, before.pending_bytes);
    assert_eq!(after.live_reservations, before.live_reservations);
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + candidate.capacity_bytes()
    );
    assert_eq!(after.payload_spent, PAYLOAD);
    assert!(after.peak_resident_bytes <= l.resident_bytes);
    // All actual temporary normalization/solver/audit/reeval pins have been dropped.
    println!(
        "N0c actual diagonal n={N} sources={} T={} S={} K={} GMRES iterations={} rhs_norm=512 final_KCL=0 peak_native_bytes={} actual_work_spent={} payload_spent={}",
        2 * N,
        ar.terms,
        ar.structural_nnz,
        er.descriptor.numeric_nnz,
        r.solver.progress.iterations,
        after.peak_resident_bytes,
        after.work_spent,
        after.payload_spent
    );
    drop(candidate);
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
            before.committed_bytes,
            before.pending_bytes,
            before.live_owners,
            before.live_reservations,
            before.live_pin_slots
        )
    );
    drop(ev);
    drop(a); /* source only borrows input pins; its final use ended above. */
    drop(x);
    drop(m);
    drop(t);
    let final_s = ctx.snapshot().unwrap();
    assert_eq!(
        (
            final_s.committed_bytes,
            final_s.pending_bytes,
            final_s.live_owners,
            final_s.live_reservations,
            final_s.live_pin_slots
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(final_s.payload_spent, PAYLOAD);
}
