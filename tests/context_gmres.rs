#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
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
            owners: 10,
            reservations: 8,
            pins: 10,
            metadata_bytes: 1_000_000,
        },
        c,
    )
    .unwrap()
}
fn policy(restart: u64, max_iterations: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart,
        max_iterations,
        relative_tolerance: 1e-12,
        absolute_tolerance: 0.0,
        orthogonality_tolerance: 1e-8,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
#[test]
fn general_nonsymmetric_restarted_and_independent_true_residual() {
    let c = AtomicBool::new(false);
    let context = ctx(1_000_000, 1_000_000, &c);
    let j = context.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (p, _) = j.import_u64(&[0, 2, 5, 7], &c).unwrap();
    let (r, _) = j.import_u64(&[0, 1, 0, 1, 2, 1, 2], &c).unwrap();
    let (v, _) = j.import_f64(&[4., -2., 1., 3., 1., 1., 2.], &c).unwrap();
    let (b, _) = j.import_f64(&[2., -5., 4.], &c).unwrap();
    let a = j
        .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &p, &r, &v, &c)
        .unwrap();
    let before = context.snapshot().unwrap();
    let (x, rec) = j.gmres_csc(&a, &b, policy(2, 50), &c).unwrap();
    let z = x.as_slice();
    assert_eq!(z.len(), 3);
    for (got, expected) in z.iter().zip([1., -2., 3.]) {
        assert!((got - expected).abs() < 1e-10, "{got} vs {expected}");
    }
    let residual = [
        2. - (4. * z[0] + z[1]),
        -5. - (-2. * z[0] + 3. * z[1] + z[2]),
        4. - (z[1] + 2. * z[2]),
    ];
    let norm = residual.iter().map(|v| v * v).sum::<f64>().sqrt();
    assert!(norm <= f64::from_bits(rec.progress.tolerance_bits.unwrap()));
    assert!(
        f64::from_bits(rec.progress.residual_norm_bits.unwrap())
            <= f64::from_bits(rec.progress.tolerance_bits.unwrap())
    );
    assert!(rec.progress.cycles > 1);
    assert_eq!(rec.lengths, [3, 27]);
    assert_eq!(rec.actual_capacity_bytes, [24, 216]);
    let after = context.snapshot().unwrap();
    assert_eq!(after.committed_bytes, before.committed_bytes + 24);
    assert_eq!(after.accepted_allocations, before.accepted_allocations + 2);
    assert_eq!(after.pending_bytes, 0);
    assert_eq!(after.work_spent - before.work_spent, rec.work.prepaid);
    assert_eq!(a.values(), [4., -2., 1., 3., 1., 1., 2.]);
    assert_eq!(b.as_slice(), [2., -5., 4.]);
    println!(
        "nonsym iterations={} cycles={} matvecs={} residual={norm:e} authorized={} actual_caps={:?} roles={:?}",
        rec.progress.iterations,
        rec.progress.cycles,
        rec.progress.matvecs,
        rec.work.authorized,
        rec.actual_capacity_bytes,
        GMRES_METADATA_ROLES_V2
    );
}
#[test]
fn indefinite_singular_consistent_inconsistent_and_zero_rhs() {
    let c = AtomicBool::new(false);
    for (ptr, rows, vals, b, expected) in [
        (
            vec![0, 1, 2],
            vec![1, 0],
            vec![1., 1.],
            vec![2., 3.],
            Some([3., 2.]),
        ),
        (
            vec![0, 1, 1],
            vec![0],
            vec![1.],
            vec![2., 0.],
            Some([2., 0.]),
        ),
        (vec![0, 1, 1], vec![0], vec![1.], vec![2., 1.], None),
        (
            vec![0, 1, 2],
            vec![1, 0],
            vec![1., 1.],
            vec![0., 0.],
            Some([0., 0.]),
        ),
    ] {
        let context = ctx(1_000_000, 1_000_000, &c);
        let j = context.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
        let (p, _) = j.import_u64(&ptr, &c).unwrap();
        let (r, _) = j.import_u64(&rows, &c).unwrap();
        let (v, _) = j.import_f64(&vals, &c).unwrap();
        let (bv, _) = j.import_f64(&b, &c).unwrap();
        let a = j
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &c)
            .unwrap();
        let before = context.snapshot().unwrap();
        match expected {
            Some(e) => {
                let (x, rec) = j.gmres_csc(&a, &bv, policy(2, 4), &c).unwrap();
                for (a, b) in x.as_slice().iter().zip(e) {
                    assert!((a - b).abs() < 1e-11);
                }
                assert!(rec.progress.explicit_residuals >= 1);
                if b == [0., 0.] {
                    assert_eq!(rec.progress.iterations, 0);
                    assert_eq!(rec.progress.matvecs, 1);
                    assert_eq!(rec.progress.residual_norm_bits, Some(0));
                }
            }
            None => {
                let e = j
                    .gmres_csc(&a, &bv, policy(2, 4), &c)
                    .err()
                    .expect("inconsistent must not succeed");
                assert!(
                    matches!(
                        e,
                        GmresErrorV1::Numerical {
                            code: GmresNumericalCodeV1::Breakdown
                                | GmresNumericalCodeV1::Pivot
                                | GmresNumericalCodeV1::NoConvergence,
                            ..
                        }
                    ),
                    "{e:?}"
                );
                assert_eq!(
                    context.snapshot().unwrap().committed_bytes,
                    before.committed_bytes
                );
                assert_eq!(context.snapshot().unwrap().pending_bytes, 0);
            }
        }
    }
}
#[test]
fn true_work_resident_policy_cancel_and_nonfinite_refusals() {
    let c = AtomicBool::new(false);
    let context = ctx(1_000_000, 1_000_000, &c);
    let j = context.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (p, _) = j.import_u64(&[0, 2, 4], &c).unwrap();
    let (r, _) = j.import_u64(&[0, 1, 0, 1], &c).unwrap();
    let (v, _) = j.import_f64(&[f64::MAX; 4], &c).unwrap();
    let (b, _) = j.import_f64(&[1., 1.], &c).unwrap();
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &c)
        .unwrap();
    let before = context.snapshot().unwrap();
    assert!(matches!(
        j.gmres_csc(&a, &b, policy(0, 2), &c),
        Err(GmresErrorV1::Policy {
            field: GmresPolicyFieldV1::Restart,
            ..
        })
    ));
    assert_eq!(context.snapshot().unwrap(), before);
    c.store(true, Ordering::Release);
    assert!(
        matches!(j.gmres_csc(&a,&b,policy(2,2),&c),Err(GmresErrorV1::Input{code:GmresInputCodeV1::Ledger(e),..}) if e.code==ResourceLedgerCodeV1::Cancelled)
    );
    c.store(false, Ordering::Release);
    let err = j
        .gmres_csc(&a, &b, policy(2, 2), &c)
        .err()
        .expect("actual sparse add overflow");
    assert!(
        matches!(err,GmresErrorV1::Spmv{error:SpmvErrorV1::Input(e),..} if e.operation==Some(SpmvArithmeticOpV1::Add)&&e.row==Some(0)&&e.column==Some(1)&&e.slot==Some(2)&&e.raw_word==Some(f64::INFINITY.to_bits())),
        "{err:?}"
    );
    assert_eq!(
        context.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
    // Explicit sparse workspace cap one byte short, no new reserves.
    // n=2,m=2 ⇒ S=23, total payload200, true input bytes104.
    let context = ctx(303, 10000, &c);
    let j = context.open_job(limits(303, 10000), &c).unwrap();
    let (p, _) = j.import_u64(&[0, 2, 4], &c).unwrap();
    let (r, _) = j.import_u64(&[0, 1, 0, 1], &c).unwrap();
    let (v, _) = j.import_f64(&[4., 1., 1., 3.], &c).unwrap();
    let (b, _) = j.import_f64(&[1., 2.], &c).unwrap();
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &c)
        .unwrap();
    let before = context.snapshot().unwrap();
    let e = j
        .gmres_csc(&a, &b, policy(2, 2), &c)
        .err()
        .expect("capacity");
    assert!(
        matches!(e,GmresErrorV1::Native{phase:GroupPhaseV1::Admission,ledger,..} if ledger.code==ResourceLedgerCodeV1::ResidentLimit&&ledger.need==Some(304)&&ledger.cap==Some(303)),
        "{e:?}"
    );
    assert_eq!(context.snapshot().unwrap(), before);
}
#[test]
fn iteration_limit_and_orthogonality_guard_do_not_publish_estimates() {
    let c = AtomicBool::new(false);
    let context = ctx(1_000_000, 1_000_000, &c);
    let j = context.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
    let (p, _) = j.import_u64(&[0, 2, 5, 7], &c).unwrap();
    let (r, _) = j.import_u64(&[0, 1, 0, 1, 2, 1, 2], &c).unwrap();
    let (v, _) = j.import_f64(&[4., -2., 1., 3., 1., 1., 2.], &c).unwrap();
    let (b, _) = j.import_f64(&[2., -5., 4.], &c).unwrap();
    let a = j
        .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &p, &r, &v, &c)
        .unwrap();
    let before = context.snapshot().unwrap();
    let e = j
        .gmres_csc(&a, &b, policy(1, 1), &c)
        .err()
        .expect("one iteration insufficient");
    assert!(
        matches!(e,GmresErrorV1::Numerical{code:GmresNumericalCodeV1::NoConvergence,progress,..} if progress.iterations==1&&progress.explicit_residuals==2),
        "{e:?}"
    );
    assert_eq!(
        context.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
    let mut p = policy(2, 50);
    p.orthogonality_tolerance = 1e-30;
    let e = j
        .gmres_csc(&a, &b, p, &c)
        .err()
        .expect("strict orthogonality guard");
    assert!(
        matches!(
            e,
            GmresErrorV1::Numerical {
                code: GmresNumericalCodeV1::Orthogonality,
                ..
            }
        ),
        "{e:?}"
    );
    assert_eq!(
        context.snapshot().unwrap().committed_bytes,
        before.committed_bytes
    );
}

#[test]
fn true_initial_floor_job_work_cap_before_any_native_attempt() {
    let c = AtomicBool::new(false);
    let context = ctx(1_000_000, 1_000_000, &c);
    let (pt, rt, vt, bt) = {
        let j = context.open_job(limits(1_000_000, 1_000_000), &c).unwrap();
        let (p, _) = j.import_u64(&[0, 2, 4], &c).unwrap();
        let (r, _) = j.import_u64(&[0, 1, 0, 1], &c).unwrap();
        let (v, _) = j.import_f64(&[4., 1., 1., 3.], &c).unwrap();
        let (b, _) = j.import_f64(&[1., 2.], &c).unwrap();
        (p.share(), r.share(), v.share(), b.share())
    };
    let j = context.open_job(limits(1_000_000, 95), &c).unwrap();
    let p = j.pin_u64(&pt, &c).unwrap();
    let r = j.pin_u64(&rt, &c).unwrap();
    let v = j.pin_f64(&vt, &c).unwrap();
    let b = j.pin_f64(&bt, &c).unwrap();
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &c)
        .unwrap();
    assert_eq!(j.snapshot().unwrap().work_spent, 24);
    let before = context.snapshot().unwrap();
    let e = j
        .gmres_csc(&a, &b, policy(2, 2), &c)
        .err()
        .expect("one-short floor");
    assert!(
        matches!(e,GmresErrorV1::Native{phase:GroupPhaseV1::Admission,ledger,..} if ledger.code==ResourceLedgerCodeV1::WorkLimit&&ledger.layer==Some(ResourceLedgerLayerV1::Job)&&ledger.need==Some(96)&&ledger.cap==Some(95)),
        "{e:?}"
    );
    assert_eq!(context.snapshot().unwrap(), before);
}
