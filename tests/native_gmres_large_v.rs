//! Opt-in true nonsymmetric band and scalable diagonal GMRES with independent residual.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
use std::time::Instant;
static NO: AtomicBool = AtomicBool::new(false);
fn x_true(n: u64, i: u64, band: bool) -> f64 {
    if band {
        ((i % 11) as f64 - 5.) / 4.
    } else if (n / 3..2 * (n / 3)).contains(&i) {
        -2.5
    } else {
        1.25
    }
}
fn rhs_truth(n: u64, i: u64, band: bool) -> f64 {
    let x = x_true(n, i, band);
    if !band {
        return 2. * x;
    }
    let l = if i > 0 { x_true(n, i - 1, band) } else { 0. };
    let r = if i + 1 < n {
        x_true(n, i + 1, band)
    } else {
        0.
    };
    4. * x - l + 0.5 * r
}
fn run(n: u64, band: bool) {
    let limits = ResourceLimitsV1 {
        resident_bytes: 1024 * 1024 * 1024,
        work_credits: 2_000_000_000,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 8,
            reservations: 4,
            pins: 12,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits, &NO).unwrap();
    let t0 = Instant::now();
    let (p, r, a) = if band {
        let mut ptr = vec![0];
        let mut rows = Vec::with_capacity((3 * n - 2) as usize);
        let mut vals = Vec::with_capacity((3 * n - 2) as usize);
        for col in 0..n {
            if col > 0 {
                rows.push(col - 1);
                vals.push(0.5);
            }
            rows.push(col);
            vals.push(4.);
            if col + 1 < n {
                rows.push(col + 1);
                vals.push(-1.);
            }
            ptr.push(rows.len() as u64);
        }
        (
            j.import_u64(&ptr, &NO).unwrap().0,
            j.import_u64(&rows, &NO).unwrap().0,
            j.import_f64(&vals, &NO).unwrap().0,
        )
    } else {
        (
            j.allocate_u64_progression(n + 1, 0, 1, &NO).unwrap().0,
            j.allocate_u64_progression(n, 0, 1, &NO).unwrap().0,
            j.allocate_f64_fill(n, 2., &NO).unwrap().0,
        )
    };
    let v = j
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &p, &r, &a, &NO)
        .unwrap();
    let b = if band {
        let b = (0..n).map(|i| rhs_truth(n, i, true)).collect::<Vec<_>>();
        j.import_f64(&b, &NO).unwrap().0
    } else {
        let base = j.allocate_f64_fill(n, 2.5, &NO).unwrap().0;
        let b = j
            .copy_f64_with_patch(
                &base,
                F64ElementRangeV1 { offset: 0, len: n },
                ScalarF64PatchV1 {
                    offset: n / 3,
                    len: n / 3,
                    value: -5.,
                },
                &NO,
            )
            .unwrap()
            .0;
        drop(base);
        b
    };
    let setup = Instant::now();
    let before = ctx.snapshot().unwrap();
    let m = if band { 3 } else { 1 };
    let rt = 2f64.powi(-35);
    let policy = GmresPolicyV1 {
        restart: m,
        max_iterations: if band { 120 } else { 4 },
        relative_tolerance: rt,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-9,
        breakdown_tolerance: 1e-12,
        pivot_tolerance: 1e-13,
    };
    let (x, rc) = j.gmres_csc(&v, &b, policy, &NO).unwrap();
    let done = Instant::now();
    assert_eq!(rc.n, n);
    assert_eq!(rc.nnz, if band { 3 * n - 2 } else { n });
    assert_eq!(rc.restart, m);
    let scratch = (m + 2) * n + m * (m + 1) + 4 * m + 1;
    assert_eq!(rc.lengths, [n, scratch]);
    assert_eq!(
        rc.requested_bytes,
        [u128::from(8 * n), u128::from(8 * scratch)]
    );
    assert_eq!(rc.actual_capacity_bytes[0], x.capacity_bytes());
    assert!(rc.actual_capacity_bytes[1] >= 8 * scratch);
    assert_eq!(rc.owner, x.owner_id());
    assert_ne!(rc.owner, b.owner_id());
    assert_eq!(
        rc.work.prepaid,
        rc.work.authorized + u128::from(rc.work.unused)
    );
    assert!(rc.work.unused <= 4095);
    assert!(rc.progress.iterations <= policy.max_iterations && rc.progress.explicit_residuals >= 1);
    let mut residual2 = 0.;
    let mut rhs2 = 0.;
    let mut error2 = 0.;
    let mut energy = 0.;
    let mut truthenergy = 0.;
    let mut maxres = 0f64;
    let mut maxerr = 0f64;
    for i in 0..n {
        let truth = x_true(n, i, band);
        let bi = rhs_truth(n, i, band);
        assert_eq!(b.as_slice()[i as usize].to_bits(), bi.to_bits());
        let xi = x.as_slice()[i as usize];
        assert!(xi.is_finite());
        // Independent row oracle, not engine CSC traversal or Krylov code.
        let ai = if band {
            let l = if i > 0 {
                x.as_slice()[(i - 1) as usize]
            } else {
                0.
            };
            let r = if i + 1 < n {
                x.as_slice()[(i + 1) as usize]
            } else {
                0.
            };
            4. * xi - l + 0.5 * r
        } else {
            2. * xi
        };
        let resid = bi - ai;
        let err = xi - truth;
        residual2 += resid * resid;
        rhs2 += bi * bi;
        error2 += err * err;
        maxres = maxres.max(resid.abs());
        maxerr = maxerr.max(err.abs());
        energy += xi * xi;
        truthenergy += truth * truth;
    }
    let rel = (residual2 / rhs2).sqrt();
    assert!(rel <= rt * 1.01, "independent residual {rel} > {rt}");
    assert!(
        f64::from_bits(rc.progress.residual_norm_bits.unwrap())
            <= f64::from_bits(rc.progress.tolerance_bits.unwrap())
    );
    // Only these manufactured matrices are known strictly diagonally dominant.
    // Matrix infinity inverse bound: 1/2 for diagonal, 1/2.5 for band.
    assert!(maxerr <= maxres / (if band { 2.5 } else { 2. }) + 2e-14);
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + x.capacity_bytes()
    );
    assert_eq!(after.live_owners, before.live_owners + 1);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
    // Actual immutable source arrays independently checked.
    let mut slot = 0usize;
    for col in 0..n {
        assert_eq!(p.as_slice()[col as usize], slot as u64);
        if band && col > 0 {
            assert_eq!((r.as_slice()[slot], a.as_slice()[slot]), (col - 1, 0.5));
            slot += 1;
        }
        assert_eq!(
            (r.as_slice()[slot], a.as_slice()[slot]),
            (col, if band { 4. } else { 2. })
        );
        slot += 1;
        if band && col + 1 < n {
            assert_eq!((r.as_slice()[slot], a.as_slice()[slot]), (col + 1, -1.));
            slot += 1;
        }
    }
    assert_eq!(p.as_slice()[n as usize], slot as u64);
    let expected_peak = before.committed_bytes + rc.actual_capacity_bytes.iter().sum::<u64>();
    assert_eq!(
        after.peak_resident_bytes,
        before.peak_resident_bytes.max(expected_peak)
    );
    println!(
        "GMRES_SCALE n={n} band={band} m={m} nnz={} iterations={} cycles={} explicit={} matvecs={} relative_residual={rel:.17e} max_residual={maxres:.17e} max_error={maxerr:.17e} error_norm={:.17e} energy={energy:.17e} truth_energy={truthenergy:.17e} actual_output_bytes={} scratch_bytes={} peak={} retained={} work_authorized={} work_prepaid={} unused={} context_work={} setup_ms={} solve_ms={}",
        rc.nnz,
        rc.progress.iterations,
        rc.progress.cycles,
        rc.progress.explicit_residuals,
        rc.progress.matvecs,
        error2.sqrt(),
        rc.actual_capacity_bytes[0],
        rc.actual_capacity_bytes[1],
        after.peak_resident_bytes,
        after.committed_bytes,
        rc.work.authorized,
        rc.work.prepaid,
        rc.work.unused,
        after.work_spent,
        setup.duration_since(t0).as_millis(),
        done.duration_since(setup).as_millis()
    );
    drop(x);
    drop(b);
    drop(a);
    drop(r);
    drop(p);
    drop(j);
    assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
    assert_eq!(ctx.snapshot().unwrap().live_pin_slots, 0);
}
#[test]
#[ignore = "supervised Linux cloud actual nonsymmetric band"]
fn gmres_band_100003() {
    run(100_003, true);
}
#[test]
#[ignore = "supervised Linux cloud actual 1M"]
fn gmres_diagonal_1m() {
    run(1_000_000, false);
}
#[test]
#[ignore = "supervised Linux cloud actual 10M"]
fn gmres_diagonal_10m() {
    run(10_000_000, false);
}
