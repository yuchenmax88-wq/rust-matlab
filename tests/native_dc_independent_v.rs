//! Independent exact synthetic linear-DC MNA oracle; actual original-coordinate solution.
use ruat::physics::{NativeDcErrorV1, NativeDcStageV1, Physics};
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
    deck: &'static str,
    nodes: u64,
    unknowns: u64,
    nnz: u64,
    abs_tol: f64,
    expected: Expected,
}
const CASES: &[Case] = include!("fixtures/native-dc-v1/table.rs");
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 16 << 20,
        work_credits: 100_000_000,
        payload_bytes: 16 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn context() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 16,
            reservations: 8,
            pins: 24,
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
fn words(xs: &[f64]) -> String {
    xs.iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
#[test]
fn independent_exact_linear_dc() {
    for c in CASES {
        let ctx = context();
        let j = ctx.open_job(limits(), &NO).unwrap();
        let before_parse = ctx.snapshot().unwrap();
        let parsed = Physics::parse(c.deck);
        if c.label == "floating_pair" {
            match parsed {
                Err(e) => assert_eq!(
                    e.to_string(),
                    "P_FLOATING no voltage-reference path to G: A, B"
                ),
                Ok(_) => panic!("incumbent parser boundary changed"),
            }
            assert!(matches!(c.expected, Expected::Reject("Unanchored")));
            assert_eq!(ctx.snapshot().unwrap(), before_parse);
            println!("DC PARSER_PRECEDENCE floating_pair P_FLOATING");
            println!("DC REFUSAL floating_pair Unanchored");
            continue;
        }
        let p = parsed.unwrap_or_else(|e| panic!("{} invalid fixture parse {e}", c.label));
        match (
            &c.expected,
            p.solve_native_linear_dc_v1(&j, policy(c.unknowns, c.abs_tol), &NO),
        ) {
            (Expected::Good(expected, powers), Ok((out, r))) => {
                assert_eq!(r.node_count, c.nodes);
                assert_eq!(r.unknown_count, c.unknowns);
                assert_eq!(r.nnz, c.nnz);
                assert_eq!(out.len(), c.unknowns);
                assert_eq!(r.solver.owner, out.owner_id());
                assert_eq!(r.solver.n, c.unknowns);
                assert_eq!(r.solver.nnz, c.nnz);
                let need = [8 * (c.unknowns + 1), 8 * c.nnz, 8 * c.nnz, 8 * c.unknowns];
                assert!(
                    r.source_capacity_bytes
                        .iter()
                        .zip(need)
                        .all(|(a, b)| *a >= b)
                );
                assert!(r.assembly_work_credits > 0);
                for (&v, &w) in out.as_slice().iter().zip(expected.iter()) {
                    let x = f64::from_bits(w);
                    assert!(
                        v.is_finite() && (v - x).abs() <= 1e-11 * x.abs().max(1e-12),
                        "{} v={v:e} x={x:e}",
                        c.label
                    );
                }
                let wp = powers.map(f64::from_bits);
                let scale = wp.iter().fold(0f64, |s, v| s.max(v.abs())).max(1e-300);
                for (x, v) in wp.into_iter().zip([
                    r.source_delivered_w,
                    r.resistor_power_w,
                    r.controlled_power_w,
                ]) {
                    assert!(
                        v.is_finite() && (x - v).abs() <= 2e-11 * scale,
                        "{} power x={x:e} actual={v:e}",
                        c.label
                    );
                }
                assert!(r.power_balance_w.abs() <= 2e-11 * scale);
                assert!(r.max_kcl_a.is_finite() && r.max_kcl_a <= 1e-10);
                let snap = ctx.snapshot().unwrap();
                assert_eq!(snap.committed_bytes, out.capacity_bytes());
                assert_eq!(snap.live_owners, 1);
                assert_eq!(snap.live_pin_slots, 1);
                println!("DC SOLUTION {} {}", c.label, words(out.as_slice()));
                println!(
                    "DC AUDIT {} {:016x} {:016x} {:016x} {:016x} {:016x}",
                    c.label,
                    r.source_delivered_w.to_bits(),
                    r.resistor_power_w.to_bits(),
                    r.controlled_power_w.to_bits(),
                    r.max_kcl_a.to_bits(),
                    r.power_balance_w.to_bits()
                );
                drop(out);
            }
            (Expected::Reject(expected), Err(e)) => {
                match &e {
                    NativeDcErrorV1::Uniqueness { code, .. } => {
                        assert_eq!(format!("{code:?}"), *expected)
                    }
                    NativeDcErrorV1::Audit(_) => assert_eq!(*expected, "Audit"),
                    other => panic!("{} unexpected error {other:?}", c.label),
                }
                println!("DC REFUSAL {} {}", c.label, expected);
            }
            (_, Err(e)) => panic!("{} unexpected {e:?}", c.label),
            (_, Ok(_)) => panic!("{} invalid success", c.label),
        }
        let snap = ctx.snapshot().unwrap();
        assert_eq!(snap.committed_bytes, 0);
        assert_eq!(snap.live_owners, 0);
        assert_eq!(snap.live_pin_slots, 0);
    }
}
#[test]
fn native_dc_unsupported_and_cancel() {
    let ctx = context();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let model=Physics::parse("ruat-physics 2\ntime 0.1 s 0.1 s\nground G\nnode A\nresistor R A G 1 ohm\ncapacitor C A G 1 F 0 V\n").unwrap();
    let before = ctx.snapshot().unwrap();
    match model.solve_native_linear_dc_v1(&j, policy(1, 0.), &YES) {
        Err(NativeDcErrorV1::Ledger { stage, error }) => {
            assert_eq!(stage, NativeDcStageV1::Entry);
            assert_eq!(error.code, ResourceLedgerCodeV1::Cancelled);
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("cancelled accepted"),
    }
    assert_eq!(ctx.snapshot().unwrap(), before);
    match model.solve_native_linear_dc_v1(&j, policy(1, 0.), &NO) {
        Err(NativeDcErrorV1::Unsupported { device, label }) => {
            assert_eq!(device, "capacitor");
            assert_eq!(label, "C");
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("unsupported accepted"),
    }
    assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
}
