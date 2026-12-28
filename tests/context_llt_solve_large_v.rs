//! Supervised complete native sparse LLT factor and solve, independent raw and residual checks.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
use std::time::Instant;
static NO: AtomicBool = AtomicBool::new(false);
struct Large {
    n: u64,
    m: u64,
    f: u64,
    u: u128,
    scale: u64,
    threshold: u64,
    band: bool,
    patch: u64,
    energy16: u128,
    pattern: [u8; 32],
    plan: [u8; 32],
    source: [u8; 32],
    factor: [u8; 32],
}
const CASES: &[Large] = include!("fixtures/context-sparse-llt-solve-v1/large-table.rs");
fn run(x: &Large) {
    let n = x.n;
    let l = ResourceLimitsV1 {
        resident_bytes: 1024 * 1024 * 1024,
        work_credits: 2_000_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let c = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 13,
            reservations: 7,
            pins: 13,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t0 = Instant::now();
    let (ptr, rows, values) = if x.band {
        let mut p = Vec::with_capacity((n + 1) as usize);
        let mut rr = Vec::with_capacity(x.m as usize);
        let mut vv = Vec::with_capacity(x.m as usize);
        p.push(0);
        for k in 0..n {
            for i in k.saturating_sub(1)..(k + 2).min(n) {
                rr.push(i);
                vv.push(if i == k { 4. } else { -1. });
            }
            p.push(rr.len() as u64);
        }
        (
            j.import_u64(&p, &NO).unwrap().0,
            j.import_u64(&rr, &NO).unwrap().0,
            j.import_f64(&vv, &NO).unwrap().0,
        )
    } else {
        (
            j.allocate_u64_progression(n + 1, 0, 1, &NO).unwrap().0,
            j.allocate_u64_progression(n, 0, 1, &NO).unwrap().0,
            j.allocate_f64_fill(n, 2., &NO).unwrap().0,
        )
    };
    let view = j
        .validate_csc(CscShapeV1 { rows: n, cols: n }, &ptr, &rows, &values, &NO)
        .unwrap();
    let t1 = Instant::now();
    let (plan, sp) = j
        .analyze_sparse_symbolic(
            &view,
            ContextSparseOrderV1::Natural,
            ContextSparseIndexWidthV1::CompactU32,
            Some(x.f),
            Some(x.u),
            &NO,
        )
        .unwrap();
    let pd = plan.descriptor();
    assert_eq!((pd.n, pd.m, pd.f, pd.u), (n, x.m, x.f, x.u));
    assert_eq!(pd.pattern_digest, x.pattern);
    assert_eq!(pd.plan_digest, x.plan);
    let pp = j.pin_sparse_symbolic(&plan, &NO).unwrap();
    let before = c.snapshot().unwrap();
    let t2 = Instant::now();
    let (factor, r) = j.factor_sparse_llt(&view, &pp, &NO).unwrap();
    let t3 = Instant::now();
    let d = factor.descriptor();
    assert_eq!((d.n, d.m, d.f, d.u), (n, x.m, x.f, x.u));
    assert_eq!((d.scale_bits, d.threshold_bits), (x.scale, x.threshold));
    assert_eq!(
        (
            d.pattern_digest,
            d.plan_digest,
            d.source_digest,
            d.factor_digest
        ),
        (x.pattern, x.plan, x.source, x.factor)
    );
    assert_eq!(r.lengths, [x.f, n, n]);
    assert_eq!(r.initialized, r.lengths);
    assert_eq!(
        r.requested_bytes,
        [8 * u128::from(x.f), 8 * u128::from(n), 4 * u128::from(n)]
    );
    assert_eq!(r.completed[13], x.u);
    assert_eq!(r.completed[16], x.u);
    assert_eq!(r.completed[27], u128::from(x.f));
    assert_eq!(r.completed[28], u128::from(n));
    assert_eq!(
        r.work.prepaid,
        r.work.authorized + u128::from(r.work.unused)
    );
    assert!(r.work.unused <= 4095);
    if !x.band {
        assert_eq!(r.work.authorized, 16 * u128::from(n) + 24);
    }
    let after = c.snapshot().unwrap();
    let a = r.actual_capacity_bytes;
    assert_eq!(after.work_spent - before.work_spent, r.work.prepaid);
    assert_eq!(after.committed_bytes, before.committed_bytes + a[0]);
    assert_eq!(
        after.peak_resident_bytes,
        before
            .peak_resident_bytes
            .max(before.committed_bytes + a.iter().sum::<u64>())
    );
    assert_eq!(after.allocator_attempts - before.allocator_attempts, 3);
    assert_eq!(after.live_owners, 10);
    let pinned = j.pin_sparse_llt(&factor, &NO).unwrap();
    assert_eq!(pinned.descriptor(), d);
    assert!(
        pinned
            .source_ptr()
            .iter()
            .copied()
            .eq(ptr.as_slice().iter().copied())
    );
    assert!(
        pinned
            .source_rows()
            .iter()
            .copied()
            .eq(rows.as_slice().iter().copied())
    );
    assert!(
        pinned
            .source_values()
            .iter()
            .map(|v| v.to_bits())
            .eq(values.as_slice().iter().map(|v| v.to_bits()))
    );
    let fv = pinned.factor_values();
    assert_eq!(fv.len(), x.f as usize);
    let mut max_res = 0.0f64;
    match pinned.plan_arrays() {
        ContextSparseArraysV1::Compact {
            p,
            q,
            lptr,
            lrows,
            incptr,
            pairs,
        } => {
            for v in [p, q] {
                assert!(v.iter().copied().map(u64::from).eq(0..n));
            }
            if !x.band {
                assert!(ptr.as_slice().iter().copied().eq(0..=n));
                assert!(rows.as_slice().iter().copied().eq(0..n));
                assert!(values.as_slice().iter().all(|v| *v == 2.));
                assert!(lptr.iter().copied().map(u64::from).eq(0..=n));
                assert!(lrows.iter().copied().map(u64::from).eq(0..n));
                assert!(incptr.iter().all(|&v| v == 0));
                assert_eq!(incptr.len(), (n + 1) as usize);
                assert!(pairs.is_empty());
                assert!(fv.iter().all(|v| v.to_bits() == 1.0f64.to_bits()));
            } else {
                assert_eq!(lptr.len(), (n + 1) as usize);
                assert_eq!(incptr.len(), (n + 1) as usize);
                assert_eq!(lrows.len(), x.f as usize);
                assert_eq!(pairs.len(), 2 * (n - 1) as usize);
                let mut prev = 0.0f64;
                for k in 0..n {
                    let j = k as usize;
                    assert_eq!(lptr[j], (2 * k) as u32);
                    assert_eq!(lrows[2 * j], k as u32);
                    assert_eq!(incptr[j], k.saturating_sub(1) as u32);
                    let diag = fv[2 * j];
                    max_res = max_res.max((1.0 - diag * diag - prev * prev).abs());
                    if j > 0 {
                        assert_eq!(
                            &pairs[2 * (j - 1)..2 * j],
                            &[(j - 1) as u32, (2 * (j - 1) + 1) as u32]
                        );
                    }
                    if k + 1 < n {
                        assert_eq!(lrows[2 * j + 1], (k + 1) as u32);
                        prev = fv[2 * j + 1];
                        max_res = max_res.max((-0.25 - diag * prev).abs());
                    }
                }
                assert_eq!(lptr[n as usize], x.f as u32);
                assert_eq!(incptr[n as usize], (n - 1) as u32);
                assert!(max_res < 4e-15);
            }
        }
        _ => panic!("width"),
    }
    let t4 = Instant::now();
    fn reference_x(n: u64, j: u64, i: u64) -> f64 {
        if j == 0 {
            if i.is_multiple_of(2) { 1.25 } else { -2.5 }
        } else if i < n / 2 {
            0.5
        } else {
            -1.5
        }
    }
    let pcols = if x.band { 2 } else { 1 };
    let rhs = if x.band {
        let mut b = Vec::with_capacity((n * pcols) as usize);
        for jx in 0..pcols {
            for i in 0..n {
                let v = reference_x(n, jx, i);
                b.push(
                    4. * v
                        - if i > 0 { reference_x(n, jx, i - 1) } else { 0. }
                        - if i + 1 < n {
                            reference_x(n, jx, i + 1)
                        } else {
                            0.
                        },
                );
            }
        }
        j.import_f64(&b, &NO).unwrap().0
    } else {
        let (base, _) = j.allocate_f64_fill(n, 2.5, &NO).unwrap();
        let (rhs, _) = j
            .copy_f64_with_patch(
                &base,
                F64ElementRangeV1 { offset: 0, len: n },
                ScalarF64PatchV1 {
                    offset: x.patch,
                    len: x.patch,
                    value: -5.,
                },
                &NO,
            )
            .unwrap();
        drop(base);
        rhs
    };
    let before_solve = c.snapshot().unwrap();
    let t5 = Instant::now();
    let (solution, sr) = j.solve_sparse_llt(&pinned, &rhs, [n, pcols], &NO).unwrap();
    let t6 = Instant::now();
    let out = solution.as_slice();
    assert_eq!(out.len(), (n * pcols) as usize);
    assert_eq!(sr.requested_elements, n * pcols);
    assert_eq!(sr.initialized_elements, n * pcols);
    assert_eq!(
        sr.work.authorized,
        u128::from(5 * n + 2 * (x.f - n)) * u128::from(pcols)
    );
    assert_eq!(
        sr.work.prepaid,
        sr.work.authorized + u128::from(sr.work.unused)
    );
    assert!(sr.work.unused <= 4095);
    assert_eq!(
        sr.distinct_input_bytes,
        d.distinct_backing_bytes + u128::from(rhs.capacity_bytes())
    );
    let after_solve = c.snapshot().unwrap();
    assert_eq!(
        after_solve.work_spent - before_solve.work_spent,
        sr.work.prepaid
    );
    assert_eq!(
        after_solve.committed_bytes,
        before_solve.committed_bytes + sr.actual_capacity_bytes
    );
    assert_eq!(
        after_solve.peak_resident_bytes,
        before_solve
            .peak_resident_bytes
            .max(after_solve.committed_bytes)
    );
    assert_eq!(after_solve.live_owners, before_solve.live_owners + 1);
    assert_eq!(
        after_solve.allocator_attempts - before_solve.allocator_attempts,
        1
    );
    let mut residual = 0.0f64;
    let mut energy16 = 0u128;
    if !x.band {
        for (i, (&a, &b)) in out.iter().zip(rhs.as_slice()).enumerate() {
            let in_patch = (x.patch..2 * x.patch).contains(&(i as u64));
            let want = if in_patch { -2.5f64 } else { 1.25 };
            assert_eq!(a.to_bits(), want.to_bits());
            assert_eq!(b.to_bits(), (2. * want).to_bits());
            residual = residual.max((2. * a - b).abs());
            energy16 += if in_patch { 200 } else { 50 };
        }
        assert_eq!(residual, 0.);
        assert_eq!(energy16, x.energy16);
    } else {
        for jx in 0..pcols {
            let j0 = (jx * n) as usize;
            for i in 0..n {
                let k = j0 + i as usize;
                let a = out[k];
                let want = reference_x(n, jx, i);
                assert!((a - want).abs() < 1e-12);
                let ax = 4. * a
                    - if i > 0 { out[k - 1] } else { 0. }
                    - if i + 1 < n { out[k + 1] } else { 0. };
                let b0 = 4. * want
                    - if i > 0 { reference_x(n, jx, i - 1) } else { 0. }
                    - if i + 1 < n {
                        reference_x(n, jx, i + 1)
                    } else {
                        0.
                    };
                assert_eq!(rhs.as_slice()[k], b0);
                residual = residual.max((ax - b0).abs());
            }
        }
        assert!(residual < 1e-12);
    }
    // All factor/source owners are immutable and retained across solve.
    assert_eq!(pinned.descriptor(), d);
    if !x.band {
        assert!(
            pinned
                .factor_values()
                .iter()
                .all(|v| v.to_bits() == 1.0f64.to_bits())
        );
        assert!(pinned.source_values().iter().all(|v| *v == 2.));
    }
    let t7 = Instant::now();
    drop(solution);
    drop(rhs);
    println!(
        "S4_SCALE n={} cols={} band={} rhs_cap={} output_cap={} actual_peak={} total_work={} solve_work={:?} rhs_materialize_ms={} solve_ms={} solve_verify_ms={} residual_abs={:.17e} energy16={}",
        n,
        pcols,
        x.band,
        sr.rhs_backing_bytes,
        sr.actual_capacity_bytes,
        after_solve.peak_resident_bytes,
        after_solve.work_spent,
        sr.work,
        t5.duration_since(t4).as_millis(),
        t6.duration_since(t5).as_millis(),
        t7.duration_since(t6).as_millis(),
        residual,
        energy16
    );
    drop(pinned);
    drop(pp);
    drop(plan);
    drop(values);
    drop(rows);
    drop(ptr);
    drop(j);
    let retained = c.snapshot().unwrap();
    assert_eq!(retained.live_owners, 10);
    assert_eq!(retained.live_pin_slots, 0);
    assert_eq!(
        retained.committed_bytes,
        u64::try_from(d.distinct_backing_bytes).unwrap()
    );
    drop(factor);
    assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
    assert_eq!(c.snapshot().unwrap().live_owners, 0);
    println!(
        "S3_SCALE n={} m={} f={} u={} band={} source_cap={:?} symbolic_cap={:?} factor_cap={:?} peak={} retained={} total_work={} symbolic_work={:?} factor_work={:?} input_validate_ms={} symbolic_ms={} factor_ms={} verify_ms={} residual_abs={:.17e} factor_digest={:02x?}",
        n,
        x.m,
        x.f,
        x.u,
        x.band,
        &d.capacity_bytes[8..11],
        sp.actual_capacity_bytes,
        a,
        after.peak_resident_bytes,
        retained.committed_bytes,
        after.work_spent,
        sp.work,
        r.work,
        t1.duration_since(t0).as_millis(),
        t2.duration_since(t1).as_millis(),
        t3.duration_since(t2).as_millis(),
        t4.duration_since(t3).as_millis(),
        max_res,
        d.factor_digest
    );
}
#[test]
#[ignore = "supervised actual scale"]
fn actual_context_llt_solve_diag_100001() {
    run(&CASES[0]);
}
#[test]
#[ignore = "supervised actual scale"]
fn actual_context_llt_solve_diag_1m() {
    run(&CASES[1]);
}
#[test]
#[ignore = "supervised actual scale"]
fn actual_context_llt_solve_diag_10m() {
    run(&CASES[2]);
}
#[test]
#[ignore = "supervised actual scale"]
fn actual_context_llt_solve_band_100003() {
    run(&CASES[3]);
}
