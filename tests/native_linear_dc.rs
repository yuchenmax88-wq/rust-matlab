#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::physics::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::{AtomicBool, Ordering};
fn limits(resident: u64, work: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: 2_000_000,
        disk_bytes: 0,
        workers: 1,
    }
}
fn ctx(resident: u64, work: u128, c: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(resident, work)),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 12,
            reservations: 8,
            pins: 12,
            metadata_bytes: 1_000_000,
        },
        c,
    )
    .unwrap()
}
fn policy(n: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: n,
        max_iterations: 4 * n,
        relative_tolerance: 1e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-8,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn deck(lines: &str) -> Physics {
    Physics::parse(&format!(
        "ruat-physics 2\ntime 1 ms 2 ms\nground G\n{lines}"
    ))
    .unwrap()
}
fn close(v: f64, w: f64) {
    assert!((v - w).abs() < 1e-10, "{v} vs {w}");
}
fn zero_retained(ctx: &ResourceContextV1, job: &JobBudgetV1, original: u64) {
    let s = ctx.snapshot().unwrap();
    assert_eq!(s.committed_bytes, original);
    assert_eq!(s.pending_bytes, 0);
    let j = job.snapshot().unwrap();
    assert_eq!(j.distinct_pins, 0);
    assert_eq!(j.live_reservations, 0);
}
#[test]
fn mixed_floating_and_grounded_voltage_current_sources() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let original = ctx.snapshot().unwrap().committed_bytes;
    let a = deck(
        "node A\nnode B\nvoltage Va A G 10 V\nvoltage Vb B A 2 V\ncurrent Feed G B 1 A\nresistor Ra A G 2 ohm\nresistor Rb B G 4 ohm\nresistor Rab A B 1 ohm\n",
    );
    let (x, r) = a.solve_native_linear_dc_v1(&j, policy(4), &c).unwrap();
    for (&v, w) in x.as_slice().iter().zip([10., 12., -7., -4.]) {
        close(v, w);
    }
    close(r.resistor_power_w, 90.);
    close(r.source_delivered_w, 90.);
    close(r.power_balance_w, 0.);
    close(r.max_kcl_a, 0.);
    assert_eq!(r.source_capacity_bytes, [40, 80, 80, 32]);
    assert_eq!(r.nnz, 10);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        original + x.capacity_bytes()
    );
    assert_eq!(j.snapshot().unwrap().distinct_pins, 1);
    let (n, m) = (4_u128, 10_u128);
    let compile = 256 + 64 * 8;
    let eval = 1024 + 128 * n + 256 * 6;
    let rank = 64 * (n + 6 + m);
    let normalize = 16 * n + 64 * m;
    assert_eq!(
        r.assembly_work_credits,
        compile + 2 * eval + rank + normalize
    );
    println!("mixed receipt {r:?}");
    drop(x);
    zero_retained(&ctx, &j, original);
}
#[test]
fn nonsymmetric_vccs_and_scope_proof() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let original = ctx.snapshot().unwrap().committed_bytes;
    let a = deck(
        "node A\nnode B\ncurrent Feed G A 1 A\nresistor Ra A G 1 ohm\nresistor Rb B G 1 ohm\nvoltage-controlled-current Gm B G A G 250 mS\n",
    );
    let (x, r) = a.solve_native_linear_dc_v1(&j, policy(2), &c).unwrap();
    close(x.as_slice()[0], 1.);
    close(x.as_slice()[1], -0.25);
    close(r.source_delivered_w, 1.);
    close(r.resistor_power_w, 1.0625);
    close(r.controlled_power_w, -0.0625);
    close(r.power_balance_w, 0.);
    drop(x);
    zero_retained(&ctx, &j, original);
    let b = deck(
        "node A\nnode B\ncurrent Feed G A 1 A\nresistor Ra A G 1 ohm\nresistor Rb B G 1 ohm\nvoltage-controlled-current Gm B G A G 2 S\n",
    );
    let e = b
        .solve_native_linear_dc_v1(&j, policy(2), &c)
        .err()
        .unwrap();
    assert_eq!(
        e,
        NativeDcErrorV1::Uniqueness {
            code: NativeDcRankCodeV1::NodalDominance,
            index: Some(0)
        }
    );
    zero_retained(&ctx, &j, original);
}
#[test]
fn no_false_zero_rank_or_unsupported() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let original = ctx.snapshot().unwrap().committed_bytes;
    let a = deck("node A\nvoltage Va A G 0 V\nvoltage Vb A G 0 V\n");
    let e = a
        .solve_native_linear_dc_v1(&j, policy(3), &c)
        .err()
        .unwrap();
    assert_eq!(
        e,
        NativeDcErrorV1::Uniqueness {
            code: NativeDcRankCodeV1::VoltageLoop,
            index: Some(1)
        }
    );
    let b = deck("node A\nresistor R A G 1 ohm\nvoltage-controlled-current Gm A G A G -1 S\n");
    let e = b
        .solve_native_linear_dc_v1(&j, policy(1), &c)
        .err()
        .unwrap();
    assert_eq!(
        e,
        NativeDcErrorV1::Uniqueness {
            code: NativeDcRankCodeV1::Unanchored,
            index: Some(0)
        }
    );
    let d = deck("node A\nresistor R A G 1 ohm\ncapacitor C A G 1 uF 0 V\n");
    let e = d
        .solve_native_linear_dc_v1(&j, policy(2), &c)
        .err()
        .unwrap();
    assert!(matches!(
        e,
        NativeDcErrorV1::Unsupported {
            device: "capacitor",
            ..
        }
    ));
    zero_retained(&ctx, &j, original);
}
#[test]
fn physical_audit_before_output_commit_and_caps() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let original = ctx.snapshot().unwrap().committed_bytes;
    let a = deck("node A\nvoltage Va A G 1 V\ncurrent Feed G A 1 A\nresistor R A G 1 ohm\n");
    let mut p = policy(1);
    p.relative_tolerance = 0.9;
    let e = a.solve_native_linear_dc_v1(&j, p, &c).err().unwrap();
    assert!(
        matches!(e,NativeDcErrorV1::Audit(ref msg) if msg.contains("P_SOLVE_RESIDUAL")),
        "{e:?}"
    );
    zero_retained(&ctx, &j, original);
    c.store(true, Ordering::SeqCst);
    assert!(matches!(
        a.solve_native_linear_dc_v1(&j, policy(2), &c)
            .err()
            .unwrap(),
        NativeDcErrorV1::Ledger {
            stage: NativeDcStageV1::Entry,
            ..
        }
    ));
    c.store(false, Ordering::SeqCst);
    drop(j);
    let k = ctx.open_job(limits(1_000_000, 1), &c).unwrap();
    assert!(matches!(
        a.solve_native_linear_dc_v1(&k, policy(2), &c)
            .err()
            .unwrap(),
        NativeDcErrorV1::Ledger {
            stage: NativeDcStageV1::Compile,
            ..
        }
    ));
    zero_retained(&ctx, &k, original);
}

#[test]
fn tiny_physical_signal_and_lost_anchoring_refusal() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let original = ctx.snapshot().unwrap().committed_bytes;
    let a = deck("node N\ncurrent Feed G N 1e-15 A\nresistor R N G 1e15 ohm\n");
    let (x, r) = a.solve_native_linear_dc_v1(&j, policy(1), &c).unwrap();
    close(x.as_slice()[0], 1.);
    assert!(r.resistor_power_w > 0.0 && (r.resistor_power_w - 1e-15).abs() < 1e-29);
    drop(x);
    let a = deck("node A\nnode B\nresistor Link A B 1e-20 ohm\nresistor Ground B G 1e20 ohm\n");
    let e = a
        .solve_native_linear_dc_v1(&j, policy(2), &c)
        .err()
        .unwrap();
    assert!(
        matches!(
            e,
            NativeDcErrorV1::Uniqueness {
                code: NativeDcRankCodeV1::Unanchored,
                ..
            }
        ),
        "{e:?}"
    );
    zero_retained(&ctx, &j, original);
}

#[test]
fn actual_native_resident_cap_one_short_reclaims_assembled_sources() {
    let c = AtomicBool::new(false);
    let ctx = ctx(751, 1_000_000, &c);
    let j = ctx.open_job(limits(751, 1_000_000), &c).unwrap();
    let original = ctx.snapshot().unwrap().committed_bytes;
    let a = deck(
        "node A\nnode B\nvoltage Va A G 10 V\nvoltage Vb B A 2 V\ncurrent Feed G B 1 A\nresistor Ra A G 2 ohm\nresistor Rb B G 4 ohm\nresistor Rab A B 1 ohm\n",
    );
    let e = a
        .solve_native_linear_dc_v1(&j, policy(4), &c)
        .err()
        .unwrap();
    assert!(
        matches!(e,NativeDcErrorV1::Solve(GmresErrorV1::Native{phase:GroupPhaseV1::Admission,ledger,..}) if ledger.code==ResourceLedgerCodeV1::ResidentLimit&&ledger.need==Some(752)&&ledger.cap==Some(751)),
        "{e:?}"
    );
    zero_retained(&ctx, &j, original);
    let s = ctx.snapshot().unwrap();
    assert_eq!(s.allocator_attempts, 4);
    assert_eq!(s.accepted_allocations, 4);
}
