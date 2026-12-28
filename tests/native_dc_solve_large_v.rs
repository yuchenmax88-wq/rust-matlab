//! Opt-in genuine dynamic nonsymmetric DC compiler then original-coordinate solve.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
use std::time::Instant;
static NO: AtomicBool = AtomicBool::new(false);
const S: u64 = u64::MAX;
fn truth(i: u64) -> f64 {
    1. + (i % 11) as f64 / 4.
}
fn rhs(n: u64, i: u64) -> f64 {
    let diag = if i == 0 || i + 1 == n { 1.5 } else { 2. };
    let low = if i > 0 { truth(i - 1) } else { 0. };
    let high = if i + 1 < n { truth(i + 1) } else { 0. };
    diag * truth(i) - 0.5 * low - 0.375 * high
}
#[test]
#[ignore = "supervised actual 100k non-symmetric dynamic native linear DC"]
fn dynamic_nonsymmetric_dc_100003() {
    let n = 100_003u64;
    let device_count = 4 * n - 2;
    let limits = ResourceLimitsV1 {
        resident_bytes: 1024 * 1024 * 1024,
        work_credits: 4_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 24,
            reservations: 12,
            pins: 32,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap();
    let j = ctx.open_job(limits, &NO).unwrap();
    let t0 = Instant::now();
    let mut records = Vec::with_capacity((5 * device_count) as usize);
    let mut params = Vec::with_capacity(device_count as usize);
    let mut emit = |r: [u64; 5], p: f64| {
        records.extend(r);
        params.push(p);
    };
    for i in 0..n {
        emit([0, i, n, S, S], 1.);
    }
    for i in 0..n - 1 {
        emit([0, i, i + 1, S, S], 2.);
    }
    for i in 0..n - 1 {
        emit([3, i, n, i + 1, n], 0.125);
    }
    for i in 0..n {
        emit([2, n, i, S, S], rhs(n, i));
    }
    let (t, _) = j.import_u64(&records, &NO).unwrap();
    let (p, _) = j.import_f64(&params, &NO).unwrap();
    drop(records);
    drop(params);
    let a = j.compile_linear_dc_v2(n, &t, &p, &NO).unwrap();
    let cr = a.receipt();
    let t1 = Instant::now();
    assert_eq!(
        (
            cr.nodes,
            cr.unknowns,
            cr.devices,
            cr.voltage_sources,
            cr.terms,
            cr.nnz
        ),
        (n, n, device_count, 0, 6 * n - 5, 3 * n - 2)
    );
    let v = a.canonical_csc(&NO).unwrap();
    let mut slot = 0usize;
    for col in 0..n {
        assert_eq!(v.col_ptr()[col as usize], slot as u64);
        // Column c: upper (-3/8) is row c-1, lower (-1/2) row c+1.
        if col > 0 {
            assert_eq!((v.row_idx()[slot], v.values()[slot]), (col - 1, -0.375));
            slot += 1;
        }
        assert_eq!(
            (v.row_idx()[slot], v.values()[slot]),
            (col, if col == 0 || col + 1 == n { 1.5 } else { 2. })
        );
        slot += 1;
        if col + 1 < n {
            assert_eq!((v.row_idx()[slot], v.values()[slot]), (col + 1, -0.5));
            slot += 1;
        }
        assert_eq!(a.rhs().as_slice()[col as usize], rhs(n, col));
    }
    assert_eq!(v.col_ptr()[n as usize], slot as u64);
    let before = ctx.snapshot().unwrap();
    let policy = GmresPolicyV1 {
        restart: 4,
        max_iterations: 200,
        relative_tolerance: 1e-15,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-9,
        breakdown_tolerance: 1e-13,
        pivot_tolerance: 1e-14,
    };
    let (x, r) = j.solve_native_dc_v2(&a, policy, &NO).unwrap();
    let t2 = Instant::now();
    assert_eq!(r.source_owner_ids, cr.source_owner_ids);
    assert_eq!(r.compiled_owner_ids, cr.owner_ids);
    assert_eq!(r.solver.owner, x.owner_id());
    let mut residual2 = 0.;
    let mut rhs2 = 0.;
    let mut maxres = 0f64;
    let mut maxerr = 0f64;
    let mut source = 0.;
    let mut resistor = 0.;
    let mut control = 0.;
    let mut true_source = 0.;
    let mut true_resistor = 0.;
    let mut true_control = 0.;
    for i in 0..n {
        let xi = x.as_slice()[i as usize];
        let l = if i > 0 {
            x.as_slice()[(i - 1) as usize]
        } else {
            0.
        };
        let h = if i + 1 < n {
            x.as_slice()[(i + 1) as usize]
        } else {
            0.
        };
        let d = if i == 0 || i + 1 == n { 1.5 } else { 2. };
        let b = rhs(n, i);
        let residual = b - (d * xi - 0.5 * l - 0.375 * h);
        residual2 += residual * residual;
        rhs2 += b * b;
        maxres = maxres.max(residual.abs());
        maxerr = maxerr.max((xi - truth(i)).abs());
        source += xi * b;
        resistor += xi * xi;
        true_source += truth(i) * b;
        true_resistor += truth(i) * truth(i);
        if i + 1 < n {
            resistor += 0.5 * (xi - h) * (xi - h);
            control += 0.125 * xi * h;
            let q = truth(i + 1);
            true_resistor += 0.5 * (truth(i) - q) * (truth(i) - q);
            true_control += 0.125 * truth(i) * q;
        }
    }
    let rel = (residual2 / rhs2).sqrt();
    assert!(rel < 2e-14);
    assert!(maxerr < 2e-12);
    for (actual, independent) in [
        (r.source_delivered_w, source),
        (r.resistor_power_w, resistor),
        (r.controlled_power_w, control),
    ] {
        assert!((actual - independent).abs() <= 2e-11 * independent.abs().max(1.));
    }
    assert!((true_source - true_resistor - true_control).abs() <= 1e-10);
    assert!(r.power_balance_w.abs() <= 2e-11 * source.abs());
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + x.capacity_bytes()
    );
    assert_eq!(after.live_owners, before.live_owners + 1);
    assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
    let v2 = a.canonical_csc(&NO).unwrap();
    let mut slot = 0usize;
    for col in 0..n {
        assert_eq!(v2.col_ptr()[col as usize], slot as u64);
        if col > 0 {
            assert_eq!((v2.row_idx()[slot], v2.values()[slot]), (col - 1, -0.375));
            slot += 1;
        }
        assert_eq!(
            (v2.row_idx()[slot], v2.values()[slot]),
            (col, if col == 0 || col + 1 == n { 1.5 } else { 2. })
        );
        slot += 1;
        if col + 1 < n {
            assert_eq!((v2.row_idx()[slot], v2.values()[slot]), (col + 1, -0.5));
            slot += 1;
        }
        assert_eq!(a.rhs().as_slice()[col as usize], rhs(n, col));
    }
    assert_eq!(v2.col_ptr()[n as usize], slot as u64);
    let mut record = 0usize;
    for i in 0..n {
        assert_eq!(&t.as_slice()[5 * record..5 * record + 5], &[0, i, n, S, S]);
        assert_eq!(p.as_slice()[record], 1.);
        record += 1;
    }
    for i in 0..n - 1 {
        assert_eq!(
            &t.as_slice()[5 * record..5 * record + 5],
            &[0, i, i + 1, S, S]
        );
        assert_eq!(p.as_slice()[record], 2.);
        record += 1;
    }
    for i in 0..n - 1 {
        assert_eq!(
            &t.as_slice()[5 * record..5 * record + 5],
            &[3, i, n, i + 1, n]
        );
        assert_eq!(p.as_slice()[record], 0.125);
        record += 1;
    }
    for i in 0..n {
        assert_eq!(&t.as_slice()[5 * record..5 * record + 5], &[2, n, i, S, S]);
        assert_eq!(p.as_slice()[record], rhs(n, i));
        record += 1;
    }
    assert_eq!(record as u64, device_count);
    println!(
        "D2_SCALE nodes={n} devices={device_count} terms={} nnz={} residual={rel:.17e} max_residual={maxres:.17e} max_error={maxerr:.17e} source={source:.17e} resistor={resistor:.17e} controlled={control:.17e} audited_balance={:.17e} audited_kcl={:.17e} iterations={} actual_capacities={:?} peak={} retained={} work={} compile_ms={} solve_ms={}",
        cr.terms,
        cr.nnz,
        r.power_balance_w,
        r.max_kcl_a,
        r.solver.progress.iterations,
        r.actual_capacity_bytes,
        after.peak_resident_bytes,
        after.committed_bytes,
        after.work_spent,
        t1.duration_since(t0).as_millis(),
        t2.duration_since(t1).as_millis()
    );
    drop(x);
    drop(a);
    drop(t);
    drop(p);
    drop(j);
    assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
}
