//! 100k true mixed resistor+ordinary Shockley diode sparse diagonal.
//! Independent high precision references; no solver, rank or speed claim.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
#[test]
fn independent_d1a_100k_mixed_diode_v() {
    const N: u64 = 100_000;
    const PAYLOAD: u64 = 11_200_000;
    const Q: [f64; 4] = [-1., -0.5, 0.5, 1.];
    // MP 150-digit references, rounded to nearest binary64 only for comparison:
    // I=expm1(q), g=exp(q), F=q+I, J=1+g. No product/runtime source used.
    const REF: [[u64; 4]; 4] = [
        [
            0xbfe43a54e4e98864,
            0x3fd78b56362cef38,
            0xbffa1d2a7274c432,
            0x3ff5e2d58d8b3bce,
        ],
        [
            0xbfd92e9a0720d3ec,
            0x3fe368b2fc6f960a,
            0xbfec974d039069f6,
            0x3ff9b4597e37cb05,
        ],
        [
            0x3fe4c2531c3c0d38,
            0x3ffa61298e1e069c,
            0x3ff261298e1e069c,
            0x40053094c70f034e,
        ],
        [
            0x3ffb7e151628aed3,
            0x4005bf0a8b145769,
            0x4005bf0a8b145769,
            0x400dbf0a8b145769,
        ],
    ];
    let l = ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 250_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 64,
            reservations: 40,
            pins: 96,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(l, &NO).unwrap();
    // Two actual source records per node, R first then diode (each reverse
    // ordered by node). Actual packed parameter owner has 3 words per node.
    let mut rr = Vec::with_capacity(10 * N as usize);
    let mut pp = Vec::with_capacity(3 * N as usize);
    for i in (0..N).rev() {
        rr.extend([0, i, N, u64::MAX, u64::MAX, 6, i, N, u64::MAX, u64::MAX]);
        pp.extend([1., 1., 1.]);
    }
    let (t, _) = j.import_u64(&rr, &NO).unwrap();
    let (p, _) = j.import_f64(&pp, &NO).unwrap();
    drop(rr);
    drop(pp);
    let iterate = (0..N).map(|i| Q[i as usize % 4]).collect::<Vec<_>>();
    let (x, _) = j.import_f64(&iterate, &NO).unwrap();
    drop(iterate);
    let source_base = ctx.snapshot().unwrap();
    assert_eq!(source_base.payload_spent, PAYLOAD);
    let src = j.bind_native_mna_source_v1(N, &t, &p, &NO).unwrap();
    assert_eq!(
        (
            src.receipt().descriptor.nodes,
            src.receipt().descriptor.devices,
            src.receipt().descriptor.unknowns
        ),
        (N, 2 * N, N)
    );
    let a = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    let ar = a.receipt();
    assert_eq!((ar.terms, ar.structural_nnz, ar.max_col_len), (2 * N, N, 1));
    for i in 0..N {
        assert_eq!(a.col_ptr().as_slice()[i as usize], i);
        assert_eq!(a.row_idx().as_slice()[i as usize], i);
    }
    assert_eq!(a.col_ptr().as_slice()[N as usize], N);
    let baseline = ctx.snapshot().unwrap();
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
    assert_eq!(ev.col_ptr().owner_id(), a.col_ptr().owner_id());
    assert_eq!(ev.row_idx().owner_id(), a.row_idx().owner_id());
    assert_eq!(er.descriptor.x_owner_id, x.owner_id());
    let mut max_f = 0f64;
    let mut max_j = 0f64;
    let mut max_ferr = 0f64;
    for i in 0..N as usize {
        let q = Q[i % 4];
        let [i0, g0, f0, j0] = REF[i % 4].map(f64::from_bits);
        let (f, jj, e) = (
            ev.residual().as_slice()[i],
            ev.jacobian_values().as_slice()[i],
            ev.residual_sum_error().as_slice()[i],
        );
        assert!(f.is_finite() && jj.is_finite() && e.is_finite() && e >= 0.);
        assert!(jj > 1.);
        assert_eq!(x.as_slice()[i].to_bits(), q.to_bits());
        let sf = q.abs() + i0.abs();
        let sj = 1. + g0;
        let ef = (f - f0).abs();
        let ej = (jj - j0).abs();
        max_f = max_f.max(ef / sf);
        max_j = max_j.max(ej / sj);
        max_ferr = max_ferr.max(e);
        // Ordinary law accuracy + actual summation error. Recovered current/slope
        // additionally have one subtraction; compare their reference at this
        // moderate noncancelling bias with conservative 128EPS scale allowance.
        assert!(ef <= 128. * f64::EPSILON * sf + e, "row {i} F");
        assert!(ej <= 128. * f64::EPSILON * sj, "row {i} J");
        assert!(
            ((f - q) - i0).abs() <= 128. * f64::EPSILON * sf + e,
            "row {i} diode current"
        );
        assert!(
            ((jj - 1.) - g0).abs() <= 128. * f64::EPSILON * sj,
            "row {i} diode conductance"
        );
        assert!(e <= 2. * f64::EPSILON * sf, "row {i} summation-only bound");
    }
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.payload_spent, PAYLOAD);
    assert!(after.peak_resident_bytes <= l.resident_bytes);
    assert_eq!(after.live_owners, baseline.live_owners + 3);
    assert_eq!(after.live_pin_slots, baseline.live_pin_slots + 3);
    assert_eq!(
        (after.pending_bytes, after.live_reservations),
        (baseline.pending_bytes, baseline.live_reservations)
    );
    assert_eq!(
        after.committed_bytes,
        baseline.committed_bytes
            + ev.residual().capacity_bytes()
            + ev.residual_sum_error().capacity_bytes()
            + ev.jacobian_values().capacity_bytes()
    );
    println!(
        "D1a scale mixed nonlinear n={N} records={} parameters={} T={} S={} K={} max_scaled_F={max_f:e} max_scaled_J={max_j:e} max_F_sum_error={max_ferr:e} actual_caps={:?} peak_native_bytes={} work_spent={} payload={}",
        2 * N,
        3 * N,
        ar.terms,
        ar.structural_nnz,
        er.descriptor.numeric_nnz,
        er.actual_capacity_bytes,
        after.peak_resident_bytes,
        after.work_spent,
        after.payload_spent
    );
    drop(ev);
    let dropped = ctx.snapshot().unwrap();
    assert_eq!(
        (
            dropped.committed_bytes,
            dropped.pending_bytes,
            dropped.live_owners,
            dropped.live_reservations,
            dropped.live_pin_slots
        ),
        (
            baseline.committed_bytes,
            baseline.pending_bytes,
            baseline.live_owners,
            baseline.live_reservations,
            baseline.live_pin_slots
        )
    );
    drop(a); /* source only borrows pins; its final use ended above. */
    drop(x);
    drop(p);
    drop(t);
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
