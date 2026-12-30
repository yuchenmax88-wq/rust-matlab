//! Genuine 100k nonlinear mixed sparse diagonal damped trial.
//! Analytic ordinary represented merit evidence, not convergence/rank/speed.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
#[test]
fn independent_d2_100k_nonlinear_continuation_v() {
    const N: u64 = 100_000;
    const HIGH: u64 = 54_048;
    const PAYLOAD: u64 = 16_000_000;
    // Genuine explicit admission caps for this one test, not product fixed maxima.
    let l = ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 650_000_000,
        payload_bytes: 32 << 20,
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
    let injection = |i: u64| if i < HIGH { 10.0f64 } else { 5.0f64 };
    let mut rr = Vec::with_capacity(15 * N as usize);
    let mut pp = Vec::with_capacity(4 * N as usize);
    // Actual R to ground + diode Is=NVT=1 to ground + injected current
    // (from ground to each node). All 100k node equations nonzero at x0;
    // reverse actual node order exercises structural sort.
    for i in (0..N).rev() {
        rr.extend([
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
        pp.extend([1., 1., 1., injection(i)]);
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
            ar.source.nodes,
            ar.source.devices,
            ar.source.unknowns,
            ar.terms,
            ar.structural_nnz,
            ar.max_col_len
        ),
        (N, 3 * N, N, 2 * N, N, 1)
    );
    let ev = j.evaluate_native_mna_v1(&a, &x, &NO).unwrap();
    let er = ev.receipt();
    assert_eq!(
        er.descriptor.coordinate_storage,
        NativeMnaCoordinateStorageV1::BorrowedStructure
    );
    assert_eq!(
        (er.descriptor.structural_nnz, er.descriptor.numeric_nnz),
        (N, N)
    );
    for i in 0..N as usize {
        assert_eq!(ev.col_ptr().as_slice()[i], i as u64);
        assert_eq!(ev.row_idx().as_slice()[i], i as u64);
        assert_eq!(
            ev.residual().as_slice()[i].to_bits(),
            (-injection(i as u64)).to_bits()
        );
        assert_eq!(ev.residual_sum_error().as_slice()[i].to_bits(), 0);
        assert_eq!(ev.jacobian_values().as_slice()[i].to_bits(), 2f64.to_bits());
    }
    assert_eq!(ev.col_ptr().as_slice()[N as usize], N);
    let before = ctx.snapshot().unwrap();
    // Actual normalized J=I, normalized b_j=5 or2.5. Sum(b_j^2)
    // = (2.5)^2*(4*54048+45952)=(1280)^2; normalized basis entries
    // 1/256 or1/512 are exact dyadics, actual restart1 diagonal step exact.
    let solver = GmresPolicyV1 {
        restart: 1,
        max_iterations: 1,
        relative_tolerance: 2e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    };
    let policy = NativeMnaCorrectionPolicyV1 {
        direction_profile: NativeMnaDirectionProfileV1::Unprojected,
        damping: 0.5,
        acceptance: NativeMnaCorrectionAcceptanceV1::StrictRepresentedDescent(
            NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
        ),
    };
    let (candidate, r) = j
        .correct_native_mna_once_v1(&ev, solver, policy, &NO)
        .unwrap();
    assert_eq!(r.input, er.descriptor);
    assert_eq!(r.candidate_owner_id, candidate.owner_id());
    assert_eq!(r.reevaluation.descriptor.x_owner_id, candidate.owner_id());
    assert_eq!(r.reevaluation.descriptor.structure_owner_ids, ar.owner_ids);
    assert_eq!(r.solver.progress.iterations, 1);
    assert_eq!(r.solver.progress.rhs_norm_bits, Some(1280f64.to_bits()));
    assert_eq!(r.solver.progress.residual_norm_bits, Some(0));
    let scale = r.candidate_scale.expect("true lambda0.5 native scale");
    assert_eq!(scale.prepaid, 4 * u128::from(N));
    assert_ne!(scale.owner_id, candidate.owner_id());
    assert!(scale.actual_capacity_bytes >= 8 * N);
    let NativeMnaTrialAcceptanceReceiptV1::AcceptedForContinuation(merit) = r.acceptance else {
        panic!("descent only; not convergence")
    };
    assert_eq!(merit.checked_rows, N);
    assert_eq!(merit.work.prepaid, 36 * u128::from(N) + 128);
    assert_eq!(merit.bounds.old_lower_bits, [10f64.to_bits(), 0]);
    assert_eq!(merit.bounds.old_upper_bits, [10f64.to_bits(), 0]);
    let ml = f64::from_bits(merit.bounds.new_lower_bits[0]);
    let mu = f64::from_bits(merit.bounds.new_upper_bits[0]);
    assert!(
        3.6 < ml && ml <= mu && mu < 4.,
        "actual nonzero strictly descending residual"
    );
    assert_eq!(merit.bounds.new_lower_bits[1], 0);
    assert_eq!(merit.bounds.new_upper_bits[1], 0);
    for i in 0..N {
        assert_eq!(
            candidate.as_slice()[i as usize].to_bits(),
            (injection(i) * 0.25).to_bits()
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
    // Independent separately paid real evaluation of the actual returned
    // candidate. MP150-digit F=v+expm1(v)-I (reference raw rounded once);
    // ordinary D1a law + accumulation error allowance, not law certification.
    const REF: [u64; 2] = [0x400d75bf64c782ec, 0xbff4278e249e0a20]; // F(2.5,10), F(1.25,5)
    let check = j.evaluate_native_mna_v1(&a, &candidate, &NO).unwrap();
    for i in 0..N as usize {
        let f = check.residual().as_slice()[i];
        let err = check.residual_sum_error().as_slice()[i];
        let expected = f64::from_bits(REF[usize::from(i >= HIGH as usize)]);
        let bound = 128.
            * f64::EPSILON
            * (f.abs() + 2. * injection(i as u64) + candidate.as_slice()[i].abs())
            + err;
        assert!((f - expected).abs() <= bound, "row {i}");
    }
    drop(check);
    let replay_dropped = ctx.snapshot().unwrap();
    assert_eq!(
        (
            replay_dropped.committed_bytes,
            replay_dropped.pending_bytes,
            replay_dropped.live_owners,
            replay_dropped.live_reservations,
            replay_dropped.live_pin_slots
        ),
        (
            after.committed_bytes,
            after.pending_bytes,
            after.live_owners,
            after.live_reservations,
            after.live_pin_slots
        )
    );
    println!(
        "D2 actual nonlinear continuation n={N} records={} packed_parameters={} T={} S={} J={} rhs_norm=1280 lambda=0.5 merit_old=10 merit_new={}..{} actual_peak_native_bytes={} actual_work_spent={} payload={}",
        3 * N,
        4 * N,
        ar.terms,
        ar.structural_nnz,
        er.descriptor.numeric_nnz,
        ml,
        mu,
        replay_dropped.peak_resident_bytes,
        replay_dropped.work_spent,
        replay_dropped.payload_spent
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
    drop(a); /* source only borrows pins; its final use ended above. */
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
