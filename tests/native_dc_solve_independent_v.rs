//! Independent dynamic native MNA solve, original signed power and exact rational residual.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
enum Expected {
    Good(&'static [u64], [u64; 3]),
    Reject(&'static str),
}
struct Case {
    label: &'static str,
    n: u64,
    records: &'static [u64],
    parameters: &'static [u64],
    unknowns: u64,
    abs_tol: f64,
    zero_bounds: &'static [u64],
    expected: Expected,
}
const CASES: &[Case] = include!("fixtures/native-dc-solve-v2/table.rs");
fn limits(workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 64 << 20,
        work_credits: 1_000_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn context() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(2)),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 24,
            reservations: 12,
            pins: 32,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn policy(n: u64, abs: f64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n,
        max_iterations: 4 * n,
        relative_tolerance: 5e-15,
        absolute_tolerance: abs,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-13,
        pivot_tolerance: 1e-14,
    }
}
fn words(xs: &[f64]) -> Vec<u64> {
    xs.iter().map(|v| v.to_bits()).collect()
}
#[test]
fn independent_dynamic_mna() {
    for c in CASES {
        let ctx = context();
        let j = ctx.open_job(limits(1), &NO).unwrap();
        let (t, _) = j.import_u64(c.records, &NO).unwrap();
        let vals = c
            .parameters
            .iter()
            .copied()
            .map(f64::from_bits)
            .collect::<Vec<_>>();
        let (p, _) = j.import_f64(&vals, &NO).unwrap();
        let a = j
            .compile_linear_dc_v2(c.n, &t, &p, &NO)
            .unwrap_or_else(|e| panic!("{} D1 compile {e:?}", c.label));
        let cr = a.receipt();
        assert_eq!(cr.unknowns, c.unknowns);
        let (ptr, rows, raw, rhs) = {
            let v = a.canonical_csc(&NO).unwrap();
            (
                v.col_ptr().to_vec(),
                v.row_idx().to_vec(),
                words(v.values()),
                words(a.rhs().as_slice()),
            )
        };
        let before = ctx.snapshot().unwrap();
        match (
            &c.expected,
            j.solve_native_dc_v2(&a, policy(c.unknowns, c.abs_tol), &NO),
        ) {
            (Expected::Good(expected, powers), Ok((x, r))) => {
                assert_eq!((r.nodes, r.unknowns, r.nnz), (c.n, c.unknowns, cr.nnz));
                assert_eq!(r.source_owner_ids, cr.source_owner_ids);
                assert_eq!(r.compiled_owner_ids, cr.owner_ids);
                assert_ne!(r.normalized_owner_ids[0], cr.owner_ids[2]);
                assert_ne!(r.normalized_owner_ids[1], cr.owner_ids[3]);
                assert_eq!(r.solver.owner, x.owner_id());
                assert_eq!(r.solver.n, c.unknowns);
                assert_eq!(r.solver.nnz, cr.nnz);
                #[cfg(target_pointer_width = "64")]
                assert_eq!(
                    r.requested_bytes,
                    [
                        u128::from(c.n + 1) * 8,
                        u128::from(c.n + 1),
                        u128::from(c.unknowns) * 8,
                        u128::from(c.n + 1),
                        u128::from(cr.nnz) * 8,
                        u128::from(c.unknowns) * 8,
                        u128::from(c.unknowns) * 32,
                        u128::from(c.unknowns) * 8,
                        u128::from(c.n) * 8
                    ]
                );
                assert!(
                    r.actual_capacity_bytes
                        .iter()
                        .zip(r.requested_bytes)
                        .all(|(a, b)| u128::from(*a) >= b)
                );
                for w in [r.rank_normalize_work, r.audit_work, r.solver.work] {
                    assert_eq!(w.prepaid, w.authorized + u128::from(w.unused));
                    assert!(w.unused <= 4095);
                }
                assert_eq!(x.len(), c.unknowns);
                println!(
                    "D2 SOLUTION {} {}",
                    c.label,
                    words(x.as_slice())
                        .iter()
                        .map(|w| format!("{w:016x}"))
                        .collect::<Vec<_>>()
                        .join(",")
                );

                assert_eq!(c.zero_bounds.len(), expected.len());
                for ((&v, &w), &zero_bound) in
                    x.as_slice().iter().zip(expected.iter()).zip(c.zero_bounds)
                {
                    let w = f64::from_bits(w);
                    let tol = if w == 0. {
                        f64::from_bits(zero_bound)
                    } else {
                        1e-11 * w.abs().max(1e-12)
                    };
                    assert!(
                        v.is_finite() && (v - w).abs() <= tol,
                        "{} x={v:e} w={w:e}",
                        c.label
                    );
                }
                let wp = powers.map(f64::from_bits);
                let ps = wp.iter().fold(0f64, |s, v| s.max(v.abs())).max(1e-300);
                for (w, v) in wp.into_iter().zip([
                    r.source_delivered_w,
                    r.resistor_power_w,
                    r.controlled_power_w,
                ]) {
                    assert!(
                        (w - v).abs() <= 2e-11 * ps,
                        "{} physic w={w:e} v={v:e}",
                        c.label
                    );
                }
                assert!(r.power_balance_w.abs() <= 2e-11 * ps);
                assert!(r.max_kcl_a.is_finite() && r.max_kcl_a <= 1e-10);
                let after = ctx.snapshot().unwrap();
                assert_eq!(
                    after.committed_bytes,
                    before.committed_bytes + x.capacity_bytes()
                );
                assert_eq!(after.live_owners, before.live_owners + 1);
                assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
                println!(
                    "D2 AUDIT {} {:016x} {:016x} {:016x} {:016x} {:016x}",
                    c.label,
                    r.source_delivered_w.to_bits(),
                    r.resistor_power_w.to_bits(),
                    r.controlled_power_w.to_bits(),
                    r.max_kcl_a.to_bits(),
                    r.power_balance_w.to_bits()
                );
                drop(x);
            }
            (Expected::Reject(expected), Err(e)) => {
                match e {
                    NativeDcSolveErrorV2::Rank { code, .. } => {
                        assert_eq!(format!("{code:?}"), *expected, "{}", c.label)
                    }
                    NativeDcSolveErrorV2::Physics { stage, .. } => {
                        assert_eq!(*expected, "Audit");
                        assert_eq!(format!("{stage:?}"), "Audit");
                    }
                    other => panic!("{} unexpected refusal {other:?}", c.label),
                }
                println!("D2 REFUSAL {} {}", c.label, expected);
            }
            (_, Err(e)) => panic!("{} {e:?}", c.label),
            (_, Ok(_)) => panic!("{} false success", c.label),
        }
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.live_owners, before.live_owners);
        assert_eq!(after.live_pin_slots, before.live_pin_slots);
        let v = a.canonical_csc(&NO).unwrap();
        assert_eq!(v.col_ptr(), ptr);
        assert_eq!(v.row_idx(), rows);
        assert_eq!(words(v.values()), raw);
        assert_eq!(words(a.rhs().as_slice()), rhs);
        assert_eq!(t.as_slice(), c.records);
        assert_eq!(words(p.as_slice()), c.parameters);
        drop(a);
        drop(t);
        drop(p);
        drop(j);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    }
}
#[test]
fn d2_source_authority_and_cancel() {
    let ctx = context();
    let j = ctx.open_job(limits(1), &NO).unwrap();
    let (t, _) = j.import_u64(&[0, 0, 1, u64::MAX, u64::MAX], &NO).unwrap();
    let (p, _) = j.import_f64(&[1.], &NO).unwrap();
    let a = j.compile_linear_dc_v2(1, &t, &p, &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    match j.solve_native_dc_v2(&a, policy(1, 0.), &YES) {
        Err(NativeDcSolveErrorV2::Ledger { stage, error, .. }) => {
            assert_eq!(format!("{stage:?}"), "Entry");
            assert_eq!(error.code, ResourceLedgerCodeV1::Cancelled);
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("cancelled accepted"),
    }
    assert_eq!(ctx.snapshot().unwrap(), before);
    let j2 = ctx.open_job(limits(1), &NO).unwrap();
    match j2.solve_native_dc_v2(&a, policy(1, 0.), &NO) {
        Err(NativeDcSolveErrorV2::Input { operand, code }) => {
            assert_eq!(format!("{operand:?}"), "Topology");
            assert_eq!(format!("{code:?}"), "WrongJob");
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("wrong job accepted"),
    }
    let other = context();
    let f = other.open_job(limits(1), &NO).unwrap();
    match f.solve_native_dc_v2(&a, policy(1, 0.), &NO) {
        Err(NativeDcSolveErrorV2::Input { operand, code }) => {
            assert_eq!(format!("{operand:?}"), "Topology");
            assert_eq!(format!("{code:?}"), "ForeignContext");
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("foreign accepted"),
    }
}
