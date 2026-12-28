//! Independent public restarted GMRES, exact external rational residual scored separately.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
struct Case {
    label: &'static str,
    n: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    values: &'static [u64],
    rhs: &'static [u64],
    restart: u64,
    iterations: u64,
    success: bool,
}
const CASES: &[Case] = include!("fixtures/native-gmres-v1/table.rs");
fn limits(r: u64, w: u128, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn context() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits(32 << 20, 100_000_000, 2)),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 12,
            reservations: 4,
            pins: 24,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn policy(m: u64, k: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: m,
        max_iterations: k,
        relative_tolerance: 2f64.powi(-35),
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-12,
        pivot_tolerance: 1e-13,
    }
}
fn f64s(xs: &[u64]) -> Vec<f64> {
    xs.iter().copied().map(f64::from_bits).collect()
}
fn raw(xs: &[f64]) -> Vec<u64> {
    xs.iter().map(|v| v.to_bits()).collect()
}
#[test]
fn gmres_independent_rational_cases() {
    for c in CASES {
        let ctx = context();
        let j = ctx.open_job(limits(32 << 20, 100_000_000, 1), &NO).unwrap();
        let (p, _) = j.import_u64(c.ptr, &NO).unwrap();
        let (r, _) = j.import_u64(c.rows, &NO).unwrap();
        let (a, _) = j.import_f64(&f64s(c.values), &NO).unwrap();
        let (b, _) = j.import_f64(&f64s(c.rhs), &NO).unwrap();
        let v = j
            .validate_csc(
                CscShapeV1 {
                    rows: c.n,
                    cols: c.n,
                },
                &p,
                &r,
                &a,
                &NO,
            )
            .unwrap();
        let before = ctx.snapshot().unwrap();
        match j.gmres_csc(&v, &b, policy(c.restart, c.iterations), &NO) {
            Ok((x, q)) => {
                assert!(c.success, "{} invalid success", c.label);
                assert_eq!(q.n, c.n);
                assert_eq!(q.nnz, c.values.len() as u64);
                assert_eq!(q.restart, c.restart);
                assert_eq!(q.owner, x.owner_id());
                assert_ne!(q.owner, b.owner_id());
                let m = c.restart;
                let n = c.n;
                let s = (m + 2) * n + m * (m + 1) + 4 * m + 1;
                assert_eq!(q.lengths, [n, s]);
                assert_eq!(q.requested_bytes, [u128::from(8 * n), u128::from(8 * s)]);
                assert_eq!(q.actual_capacity_bytes[0], x.capacity_bytes());
                assert!(q.actual_capacity_bytes[1] >= 8 * s);
                assert_eq!(
                    q.distinct_input_bytes,
                    u128::from(
                        p.capacity_bytes()
                            + r.capacity_bytes()
                            + a.capacity_bytes()
                            + b.capacity_bytes()
                    )
                );
                assert!(q.progress.iterations <= c.iterations);
                assert!(q.progress.explicit_residuals >= 1);
                assert!(q.progress.matvecs >= q.progress.explicit_residuals);
                let reported = f64::from_bits(q.progress.residual_norm_bits.unwrap());
                let threshold = f64::from_bits(q.progress.tolerance_bits.unwrap());
                assert!(reported.is_finite() && reported <= threshold);
                assert_eq!(
                    q.work.prepaid,
                    q.work.authorized + u128::from(q.work.unused)
                );
                assert!(q.work.unused <= 4095);
                let after = ctx.snapshot().unwrap();
                assert_eq!(
                    after.committed_bytes,
                    before.committed_bytes + x.capacity_bytes()
                );
                assert_eq!(after.live_owners, before.live_owners + 1);
                assert_eq!(after.live_pin_slots, before.live_pin_slots + 1);
                let xs = raw(x.as_slice())
                    .iter()
                    .map(|w| format!("{w:016x}"))
                    .collect::<Vec<_>>()
                    .join(",");
                println!("GMRES SOLUTION {} {}", c.label, xs);
                drop(x);
                assert_eq!(
                    ctx.snapshot().unwrap().committed_bytes,
                    before.committed_bytes
                );
            }
            Err(GmresErrorV1::Numerical {
                code,
                progress,
                work,
                ..
            }) => {
                assert!(
                    !c.success,
                    "{} numerical refusal {code:?} {progress:?}",
                    c.label
                );
                assert!(matches!(
                    code,
                    GmresNumericalCodeV1::NoConvergence
                        | GmresNumericalCodeV1::Breakdown
                        | GmresNumericalCodeV1::Pivot
                ));
                assert!(progress.iterations <= c.iterations);
                assert_eq!(work.prepaid, work.authorized + u128::from(work.unused));
                println!("GMRES REFUSAL {} {code:?}", c.label);
                let after = ctx.snapshot().unwrap();
                assert_eq!(after.committed_bytes, before.committed_bytes);
                assert_eq!(after.live_owners, before.live_owners);
            }
            Err(e) => panic!("{} unexpected {e:?}", c.label),
        }
        assert_eq!(p.as_slice(), c.ptr);
        assert_eq!(r.as_slice(), c.rows);
        assert_eq!(raw(a.as_slice()), c.values);
        assert_eq!(raw(b.as_slice()), c.rhs);
        drop(b);
        drop(a);
        drop(r);
        drop(p);
        drop(j);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    }
}
#[test]
fn gmres_policy_authority_and_cap() {
    let ctx = context();
    let j = ctx.open_job(limits(32 << 20, 1_000_000, 1), &NO).unwrap();
    let (p, _) = j.import_u64(&[0, 1, 2], &NO).unwrap();
    let (r, _) = j.import_u64(&[0, 1], &NO).unwrap();
    let (a, _) = j.import_f64(&[2., 3.], &NO).unwrap();
    let (b, _) = j.import_f64(&[1., 2.], &NO).unwrap();
    let v = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &a, &NO)
        .unwrap();
    let before = ctx.snapshot().unwrap();
    let base = policy(2, 3);
    let nan = f64::from_bits(0x7ff8_0000_0000_0042);
    for (policy, field, need, cap, raw_word) in [
        (
            GmresPolicyV1 {
                max_iterations: 0,
                restart: 0,
                ..base
            },
            "MaxIterations",
            Some(1),
            Some(0),
            None,
        ),
        (
            GmresPolicyV1 { restart: 0, ..base },
            "Restart",
            Some(1),
            Some(0),
            None,
        ),
        (
            GmresPolicyV1 { restart: 3, ..base },
            "Restart",
            Some(3),
            Some(2),
            None,
        ),
        (
            GmresPolicyV1 {
                restart: 2,
                max_iterations: 1,
                ..base
            },
            "Restart",
            Some(2),
            Some(1),
            None,
        ),
        (
            GmresPolicyV1 {
                relative_tolerance: nan,
                absolute_tolerance: -1.,
                ..base
            },
            "RelativeTolerance",
            None,
            None,
            Some(nan.to_bits()),
        ),
        (
            GmresPolicyV1 {
                relative_tolerance: 1.,
                ..base
            },
            "RelativeTolerance",
            None,
            None,
            Some(1f64.to_bits()),
        ),
        (
            GmresPolicyV1 {
                absolute_tolerance: -1.,
                ..base
            },
            "AbsoluteTolerance",
            None,
            None,
            Some((-1f64).to_bits()),
        ),
        (
            GmresPolicyV1 {
                orthogonality_tolerance: 0.,
                ..base
            },
            "OrthogonalityTolerance",
            None,
            None,
            Some(0),
        ),
        (
            GmresPolicyV1 {
                breakdown_tolerance: f64::INFINITY,
                ..base
            },
            "BreakdownTolerance",
            None,
            None,
            Some(f64::INFINITY.to_bits()),
        ),
        (
            GmresPolicyV1 {
                pivot_tolerance: 1.,
                ..base
            },
            "PivotTolerance",
            None,
            None,
            Some(1f64.to_bits()),
        ),
    ] {
        match j.gmres_csc(&v, &b, policy, &NO) {
            Err(GmresErrorV1::Policy {
                field: f,
                need: n,
                cap: c,
                raw_word: r,
            }) => {
                assert_eq!(format!("{f:?}"), field);
                assert_eq!((n, c, r), (need, cap, raw_word));
            }
            Err(e) => panic!("{e:?}"),
            Ok(_) => panic!("invalid policy succeeded"),
        }
        assert_eq!(ctx.snapshot().unwrap(), before);
    }
    match j.gmres_csc(&v, &b, base, &YES) {
        Err(GmresErrorV1::Input {
            operand,
            code: GmresInputCodeV1::Ledger(e),
            need,
            cap,
        }) => {
            assert_eq!(format!("{operand:?}"), "Matrix");
            assert_eq!(e.code, ResourceLedgerCodeV1::Cancelled);
            assert_eq!((need, cap), (None, None));
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("entry cancellation succeeded"),
    }
    assert_eq!(ctx.snapshot().unwrap(), before);
    let s = (2 + 2) * 2 + 2 * (2 + 1) + 4 * 2 + 1;
    let floor = s + 7 * 2 + 8 * 2 + 3;
    let input = p.capacity_bytes() + r.capacity_bytes() + a.capacity_bytes() + b.capacity_bytes();
    let (pt, rt, at, bt) = (p.share(), r.share(), a.share(), b.share());
    drop(b);
    drop(a);
    drop(r);
    drop(p);
    drop(j);
    // Scratch+output aggregate requested; one-short capacity before numerical body.
    for (res, w, code) in [
        (
            input + 8 * (2 + s) - 1,
            1_000_000,
            ResourceLedgerCodeV1::ResidentLimit,
        ),
        (
            input + 8 * (2 + s),
            u128::from(floor - 1) + 16,
            ResourceLedgerCodeV1::WorkLimit,
        ),
    ] {
        let j = ctx.open_job(limits(res, w, 1), &NO).unwrap();
        let (p, r, a, b) = (
            j.pin_u64(&pt, &NO).unwrap(),
            j.pin_u64(&rt, &NO).unwrap(),
            j.pin_f64(&at, &NO).unwrap(),
            j.pin_f64(&bt, &NO).unwrap(),
        );
        let v = j
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &a, &NO)
            .unwrap();
        // Native initial floor is independent from measured validation tariff.
        let before = ctx.snapshot().unwrap();
        match j.gmres_csc(&v, &b, base, &NO) {
            Err(GmresErrorV1::Native {
                ledger,
                requested_bytes,
                actual_capacity_bytes,
                ..
            }) => {
                assert_eq!(ledger.code, code);
                assert_eq!(requested_bytes, [16, u128::from(8 * s)]);
                assert_eq!(actual_capacity_bytes, [None, None]);
            }
            Err(e) => panic!("{e:?}"),
            Ok(_) => panic!("one-short succeeded"),
        }
        assert_eq!(ctx.snapshot().unwrap(), before);
    }
}
