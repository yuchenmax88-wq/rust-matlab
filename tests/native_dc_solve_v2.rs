#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::physics::NativeDcRankCodeV1;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
const X: u64 = u64::MAX;
fn limits(b: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: b,
        work_credits: w,
        payload_bytes: 100_000_000,
        disk_bytes: 0,
        workers: 1,
    }
}
fn ctx(b: u64, w: u128, c: &AtomicBool) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(ResourceLimitsV1 {
            workers: 2,
            ..limits(b, w)
        }),
        LedgerSlotsV1 {
            jobs: 4,
            owners: 24,
            reservations: 16,
            pins: 24,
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
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-10, "{a} != {b}");
}
const MIXED: [u64; 30] = [
    0, 0, 2, X, X, 0, 1, 2, X, X, 0, 0, 1, X, X, 1, 0, 2, X, X, 1, 1, 0, X, X, 2, 2, 1, X, X,
];
const PARAMS: [f64; 6] = [2., 4., 1., 10., 2., 1.];
#[test]
fn native_mixed_solution_rank_and_physical_audit() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (r, _) = j.import_u64(&MIXED, &c).unwrap();
    let (p, _) = j.import_f64(&PARAMS, &c).unwrap();
    let a = j.compile_linear_dc_v2(2, &r, &p, &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let other = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    assert!(matches!(
        other.solve_native_dc_v2(&a, policy(4), &c).err().unwrap(),
        NativeDcSolveErrorV2::Input {
            operand: NativeDcSolveOperandV2::Topology,
            code: NativeDcSolveInputCodeV2::WrongJob
        }
    ));
    drop(other);
    let (x, z) = j.solve_native_dc_v2(&a, policy(4), &c).unwrap();
    for (&v, w) in x.as_slice().iter().zip([10., 12., -7., -4.]) {
        close(v, w);
    }
    close(z.resistor_power_w, 90.);
    close(z.source_delivered_w, 90.);
    close(z.power_balance_w, 0.);
    close(z.max_kcl_a, 0.);
    assert_eq!(z.source_owner_ids, a.receipt().source_owner_ids);
    assert_eq!(z.compiled_owner_ids, a.receipt().owner_ids);
    assert_eq!(z.actual_capacity_bytes, [24, 3, 32, 3, 80, 32, 128, 32, 16]);
    let after = ctx.snapshot().unwrap();
    assert_eq!(
        after.committed_bytes,
        before.committed_bytes + x.capacity_bytes()
    );
    assert_eq!(after.pending_bytes, 0);
    println!(
        "D2 actual mixed {z:?}, metadata {:?}",
        MNA_SOLVE_METADATA_ROLES_V2
    );
    drop(x);
    assert_eq!(
        ctx.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
}
#[test]
fn dynamic_vccs_and_tiny_signal() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (r, _) = j
        .import_u64(
            &[0, 0, 2, X, X, 0, 1, 2, X, X, 3, 1, 2, 0, 2, 2, 2, 0, X, X],
            &c,
        )
        .unwrap();
    let (p, _) = j.import_f64(&[1., 1., 0.25, 1.], &c).unwrap();
    let a = j.compile_linear_dc_v2(2, &r, &p, &c).unwrap();
    let (x, z) = j.solve_native_dc_v2(&a, policy(2), &c).unwrap();
    close(x.as_slice()[0], 1.);
    close(x.as_slice()[1], -0.25);
    close(z.controlled_power_w, -0.0625);
    close(z.resistor_power_w, 1.0625);
    close(z.source_delivered_w, 1.);
    drop(x);
    drop(a);
    let (r, _) = j.import_u64(&[0, 0, 1, X, X, 2, 1, 0, X, X], &c).unwrap();
    let (p, _) = j.import_f64(&[1e15, 1e-15], &c).unwrap();
    let a = j.compile_linear_dc_v2(1, &r, &p, &c).unwrap();
    let (x, z) = j.solve_native_dc_v2(&a, policy(1), &c).unwrap();
    close(x.as_slice()[0], 1.);
    assert!((z.resistor_power_w - 1e-15).abs() < 1e-29);
}
#[test]
fn singular_and_unknown_proof_refuse_before_solver() {
    let c = AtomicBool::new(false);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    for (nodes, records, params, code, index) in [
        (
            1,
            vec![1, 0, 1, X, X, 1, 0, 1, X, X],
            vec![0., 0.],
            NativeDcRankCodeV1::VoltageLoop,
            1,
        ),
        (
            1,
            vec![0, 0, 1, X, X, 3, 0, 1, 0, 1],
            vec![1., -1.],
            NativeDcRankCodeV1::Unanchored,
            0,
        ),
        (
            2,
            vec![0, 0, 1, X, X, 0, 1, 2, X, X],
            vec![1e-20, 1e20],
            NativeDcRankCodeV1::Unanchored,
            0,
        ),
        (
            2,
            vec![0, 0, 2, X, X, 0, 1, 2, X, X, 3, 1, 2, 0, 2],
            vec![1., 1., 2.],
            NativeDcRankCodeV1::NodalDominance,
            0,
        ),
    ] {
        let (r, _) = j.import_u64(&records, &c).unwrap();
        let (p, _) = j.import_f64(&params, &c).unwrap();
        let a = j.compile_linear_dc_v2(nodes, &r, &p, &c).unwrap();
        let before = ctx.snapshot().unwrap();
        let e = j
            .solve_native_dc_v2(&a, policy(a.receipt().unknowns), &c)
            .err()
            .unwrap();
        assert!(
            matches!(e,NativeDcSolveErrorV2::Rank{code:c,index:i,..} if c==code&&i==index),
            "{e:?}"
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
    }
}
#[test]
fn actual_audit_resident_cap_and_false_convergence_reject() {
    let c = AtomicBool::new(false);
    let context = ctx(1327, 1_000_000, &c);
    let j = context.open_job(limits(1327, 1_000_000), &c).unwrap();
    let (r, _) = j.import_u64(&MIXED, &c).unwrap();
    let (p, _) = j.import_f64(&PARAMS, &c).unwrap();
    let a = j.compile_linear_dc_v2(2, &r, &p, &c).unwrap();
    let before = context.snapshot().unwrap();
    let e = j.solve_native_dc_v2(&a, policy(4), &c).err().unwrap();
    assert!(
        matches!(e,NativeDcSolveErrorV2::Native{stage:NativeDcSolveStageV2::Audit,phase:GroupPhaseV1::Admission,error,..} if error.code==ResourceLedgerCodeV1::ResidentLimit&&error.need==Some(1328)&&error.cap==Some(1327)),
        "{e:?}"
    );
    let after = context.snapshot().unwrap();
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.pending_bytes, 0);
    let ctx = ctx(1_000_000, 1_000_000, &c);
    let j = ctx.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (r, _) = j
        .import_u64(&[1, 0, 1, X, X, 2, 1, 0, X, X, 0, 0, 1, X, X], &c)
        .unwrap();
    let (p, _) = j.import_f64(&[1., 1., 1.], &c).unwrap();
    let a = j.compile_linear_dc_v2(1, &r, &p, &c).unwrap();
    let before = ctx.snapshot().unwrap();
    let mut p = policy(1);
    p.relative_tolerance = 0.9;
    let e = j.solve_native_dc_v2(&a, p, &c).err().unwrap();
    assert!(
        matches!(e,NativeDcSolveErrorV2::Physics{stage:NativeDcSolveStageV2::Audit,ref message,..} if message.contains("P_SOLVE_RESIDUAL")),
        "{e:?}"
    );
    let after = ctx.snapshot().unwrap();
    assert_eq!(after.committed_bytes, before.committed_bytes);
    assert_eq!(after.pending_bytes, 0);
}
