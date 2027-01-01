//! Independent N6a1 reusable nonsymmetric sparse LU numerical prereg.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const NIL: u64 = u64::MAX;
type Profile = NativeCscLuProfileV1;
type Scaling = NativeCscLuScalingV1;
type Audit = NativeCscLuAuditV1;
type Rank = NativeCscLuRankEvidenceV1;
type Code = NativeCscLuFailureCodeV1;
type Cause = NativeCscLuCauseV1;
fn limits() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 512 << 20,
        work_credits: 4_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn ctx() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits()),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 96,
            reservations: 48,
            pins: 128,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap()
}
fn policy(profile: Profile, scaling: Scaling, cap: u64) -> NativeCscLuPolicyV1 {
    NativeCscLuPolicyV1 {
        backend: NativeCscLuBackendV1::NativeRowPivotV1,
        profile,
        scaling,
        fill_slots: cap,
    }
}
fn solve_policy(audit: Audit, tol: f64) -> NativeCscLuSolvePolicyV1 {
    NativeCscLuSolvePolicyV1 {
        audit,
        relative_tolerance_bits: tol.to_bits(),
    }
}
fn clean(before: ResourceContextSnapshotV1, after: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            after.live_owners,
            after.live_pin_slots,
            after.live_reservations,
            after.pending_bytes,
            after.committed_bytes,
            after.payload_spent
        ),
        (
            before.live_owners,
            before.live_pin_slots,
            before.live_reservations,
            before.pending_bytes,
            before.committed_bytes,
            before.payload_spent
        )
    );
}
fn factor_identity(
    f: &NativeCscLuFactorV1<'_>,
    r: &NativeCscLuFactorReceiptV1,
    a: &CanonicalCscViewV1<'_>,
    p: NativeCscLuPolicyV1,
    n: u64,
    z: u64,
    fill: u64,
) {
    let d = f.descriptor();
    assert_eq!(d, r.descriptor);
    assert_eq!(d.source, a.descriptor());
    assert_eq!(d.policy, p);
    assert_eq!(
        (d.placements, d.fill_insertions, d.pivots),
        (z + fill, fill, n)
    );
    assert_eq!(
        d.rank,
        if p.profile == Profile::CertifiedPivots {
            Rank::ProvenNonSingular { pivots: n }
        } else {
            Rank::NumericalOnly { pivots: n }
        }
    );
    let c = p.fill_slots;
    assert_eq!(
        r.lengths,
        [
            4 * n + 4 * c,
            c,
            if p.scaling == Scaling::None {
                4 * n
            } else {
                6 * n
            },
            if p.profile == Profile::CertifiedPivots {
                2 * c
            } else {
                0
            }
        ]
    );
    assert_eq!(r.requested_bytes, r.lengths.map(|v| 8 * u128::from(v)));
    assert_eq!(r.progress.initialized, r.lengths);
    assert_eq!(r.progress.ingested, z);
    assert_eq!(r.progress.pivots, n);
    assert_eq!(r.progress.fill_insertions, fill);
    for i in 0..4 {
        if r.lengths[i] == 0 {
            assert_eq!(r.actual_capacity_bytes[i], None)
        } else {
            assert!(u128::from(r.actual_capacity_bytes[i].unwrap()) >= r.requested_bytes[i]);
        }
    }
    assert_eq!(
        d.factor_capacity_bytes,
        [
            r.actual_capacity_bytes[0].unwrap(),
            r.actual_capacity_bytes[1].unwrap()
        ]
    );
    assert_ne!(d.factor_owner_ids[0], d.factor_owner_ids[1]);
    assert_eq!(f.index_words().len() as u64, r.lengths[0]);
    assert_eq!(f.factor_values().len() as u64, c);
    assert!(
        f.index_words()[(4 * n + 4 * d.placements) as usize..]
            .iter()
            .all(|v| *v == NIL)
    );
    assert!(
        f.factor_values()[d.placements as usize..]
            .iter()
            .all(|v| v.to_bits() == 0)
    );
}
fn coord(f: &NativeCscLuFactorV1<'_>, n: usize, k: usize) -> (u64, u64, f64) {
    let i = &f.index_words()[4 * n + 4 * k..4 * n + 4 * k + 4];
    (i[0], i[1], f.factor_values()[k])
}
fn map(f: &NativeCscLuFactorV1<'_>, n: usize) -> Vec<Vec<f64>> {
    let mut a = vec![vec![0.; n]; n];
    let mut seen = vec![vec![false; n]; n];
    for k in 0..f.descriptor().placements as usize {
        let (i, j, v) = coord(f, n, k);
        assert!(i < n as u64 && j < n as u64);
        assert!(!seen[i as usize][j as usize]);
        seen[i as usize][j as usize] = true;
        a[i as usize][j as usize] = v;
    }
    a
}
fn exact_pa_eq_lu(f: &NativeCscLuFactorV1<'_>, a: &[Vec<f64>], n: usize) {
    let lu = map(f, n);
    let w = f.index_words();
    let perm = &w[n..2 * n];
    for i in 0..n {
        let r = perm[i] as usize;
        let shift = w[3 * n + r] as i64 as i32;
        assert!(r < n);
        for j in 0..n {
            let l = (0..n)
                .map(|k| {
                    let p = if i == k {
                        1.
                    } else if i > k {
                        lu[r][k]
                    } else {
                        0.
                    };
                    let q = if j >= k { lu[perm[k] as usize][j] } else { 0. };
                    p * q
                })
                .sum::<f64>();
            assert_eq!(a[r][j] * 2_f64.powi(shift), l, "P D A = LU row {i},col {j}");
        }
    }
}
fn zero_audit(a: NativeCscLuAuditEvidenceV1) {
    match a {
        NativeCscLuAuditEvidenceV1::Rounded { row, ratio_bits } => {
            assert_eq!(row, 0);
            assert_eq!(f64::from_bits(ratio_bits), 0.);
        }
        NativeCscLuAuditEvidenceV1::Exact { lower, upper } => {
            assert_eq!(lower.row, 0);
            assert_eq!(upper.row, 0);
            assert_eq!(lower.numerator_mantissa, 0);
            assert_eq!(upper.numerator_mantissa, 0);
        }
    }
}
fn check_solve(
    j: &JobBudgetV1,
    a: &CanonicalCscViewV1<'_>,
    f: &NativeCscLuFactorV1<'_>,
    rhs: &[f64],
    want: &[f64],
    audit: Audit,
) {
    let b = j.import_f64(rhs, &NO).unwrap().0;
    let d = f.descriptor();
    let p = solve_policy(audit, 0.);
    let (x, r) = j.solve_native_csc_lu_v1(a, f, &b, p, &NO).unwrap();
    assert_eq!(r.factor, d);
    assert_eq!(f.descriptor(), d);
    assert_eq!(r.rhs_owner_id, b.owner_id());
    assert_eq!(r.output_owner_id, x.owner_id());
    assert_ne!(x.owner_id(), b.owner_id());
    assert_eq!(r.policy, p);
    assert_eq!(x.as_slice(), want);
    assert_eq!(b.as_slice(), rhs);
    zero_audit(r.audit);
    let n = want.len() as u64;
    let z = a.descriptor().nnz;
    assert_eq!(r.lengths, [n, 2 * n + 1 + 2 * z]);
    assert_eq!(r.requested_bytes, r.lengths.map(|v| 8 * u128::from(v)));
    assert_eq!(r.progress.forward_rows, n);
    assert_eq!(r.progress.backward_rows, n);
    assert_eq!(r.progress.forward_visits, d.placements);
    assert_eq!(r.progress.backward_visits, d.placements);
    assert_eq!(r.progress.audited_rows, n);
    assert_eq!(r.progress.audit_terms, z);
}
#[test]
fn original_non_wcdd_and_row_swap_repeated_actual_rhs() {
    for (ptr, rows, vals, mat, perm, rhs, sol) in [
        (
            vec![0, 2, 4],
            vec![0, 1, 0, 1],
            vec![1., 1., 2., 1.],
            vec![vec![1., 2.], vec![1., 1.]],
            vec![0, 1],
            vec![vec![3., 2.], vec![0., 1.]],
            vec![vec![1., 1.], vec![2., -1.]],
        ),
        (
            vec![0, 1, 3],
            vec![1, 0, 1],
            vec![1., 2., 1.],
            vec![vec![0., 2.], vec![1., 1.]],
            vec![1, 0],
            vec![vec![2., 2.]],
            vec![vec![1., 1.]],
        ),
    ] {
        let ctx = ctx();
        let j = ctx.open_job(limits(), &NO).unwrap();
        let p = j.import_u64(&ptr, &NO).unwrap().0;
        let rr = j.import_u64(&rows, &NO).unwrap().0;
        let vv = j.import_f64(&vals, &NO).unwrap().0;
        let a = j
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &rr, &vv, &NO)
            .unwrap();
        if ptr[1] == 2 {
            assert!(matches!(
                j.certify_native_csc_rank_v1(&a, &NO).unwrap().outcome,
                NativeCscRankOutcomeV1::Unproven { .. }
            ));
        }
        for profile in [Profile::OrdinaryF64, Profile::CertifiedPivots] {
            let pol = policy(profile, Scaling::None, vals.len() as u64);
            let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
            factor_identity(&f, &r, &a, pol, 2, vals.len() as u64, 0);
            assert_eq!(&f.index_words()[2..4], perm.as_slice());
            exact_pa_eq_lu(&f, &mat, 2);
            let before = f.factor_values().to_vec();
            let index = f.index_words().to_vec();
            for (b, x) in rhs.iter().zip(&sol) {
                for audit in [Audit::RoundedComponentwise, Audit::ExactComponentwise] {
                    check_solve(&j, &a, &f, b, x, audit);
                }
            }
            assert_eq!(f.factor_values(), before.as_slice());
            assert_eq!(f.index_words(), index.as_slice());
            assert_eq!(vv.as_slice(), vals.as_slice());
            assert_eq!(p.as_slice(), ptr.as_slice());
            assert_eq!(rr.as_slice(), rows.as_slice());
        }
    }
}
#[test]
fn true_fill_limit_and_scale_safe_exact_dyadic() {
    let ctx = ctx();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let ptr = [0, 2, 4, 7, 9];
    let rows = [0, 1, 0, 1, 0, 2, 3, 2, 3];
    let vals = [1., 1., 2., 1., 0.25, 1., 1., 2., 1.];
    let p = j.import_u64(&ptr, &NO).unwrap().0;
    let rr = j.import_u64(&rows, &NO).unwrap().0;
    let vv = j.import_f64(&vals, &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 4, cols: 4 }, &p, &rr, &vv, &NO)
        .unwrap();
    for profile in [Profile::OrdinaryF64, Profile::CertifiedPivots] {
        let before = ctx.snapshot().unwrap();
        let e = j
            .factor_native_csc_lu_v1(&a, policy(profile, Scaling::None, 9), &NO)
            .err()
            .unwrap();
        assert_eq!(e.stage, NativeCscLuStageV1::InsertFill);
        assert!(matches!(
            e.cause,
            Cause::Input {
                code: Code::FillLimit,
                need: Some(10),
                cap: Some(9),
                ..
            }
        ));
        assert_eq!(e.site.row, Some(1));
        assert_eq!(e.site.column, Some(2));
        clean(before, ctx.snapshot().unwrap());
        let pol = policy(profile, Scaling::None, 10);
        let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
        factor_identity(&f, &r, &a, pol, 4, 9, 1);
        assert_eq!(coord(&f, 4, 9), (1, 2, -0.25));
        exact_pa_eq_lu(
            &f,
            &[
                vec![1., 2., 0.25, 0.],
                vec![1., 1., 0., 0.],
                vec![0., 0., 1., 2.],
                vec![0., 0., 1., 1.],
            ],
            4,
        );
        check_solve(
            &j,
            &a,
            &f,
            &[3.25, 2., 3., 2.],
            &[1.; 4],
            Audit::ExactComponentwise,
        );
    }
    let p = j.import_u64(&[0, 2, 4], &NO).unwrap().0;
    let rr = j.import_u64(&[0, 1, 0, 1], &NO).unwrap().0;
    let l = 2_f64.powi(600);
    let s = 2_f64.powi(-600);
    let vv = j.import_f64(&[l, s, 2. * l, s], &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &rr, &vv, &NO)
        .unwrap();
    let pol = policy(Profile::CertifiedPivots, Scaling::ExactPowerOfTwoRows, 4);
    let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    factor_identity(&f, &r, &a, pol, 2, 4, 0);
    assert_eq!(&f.index_words()[2..4], &[1, 0]);
    assert_eq!(&f.index_words()[6..8], &[(-601_i64) as u64, 600]);
    exact_pa_eq_lu(&f, &[vec![l, 2. * l], vec![s, s]], 2);
    check_solve(
        &j,
        &a,
        &f,
        &[3. * l, 2. * s],
        &[1., 1.],
        Audit::ExactComponentwise,
    );
}
#[test]
fn exact_singular_vs_interval_unproven_never_false_rank() {
    let ctx = ctx();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let p = j.import_u64(&[0, 2, 4], &NO).unwrap().0;
    let rr = j.import_u64(&[0, 1, 0, 1], &NO).unwrap().0;
    for (values, expected) in [
        ([1., 1., 2., 2.], Code::SingularZeroColumn),
        ([3., 1., 3., 1.], Code::UnprovenPivot),
    ] {
        let vv = j.import_f64(&values, &NO).unwrap().0;
        let a = j
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &rr, &vv, &NO)
            .unwrap();
        for profile in [Profile::OrdinaryF64, Profile::CertifiedPivots] {
            let before = ctx.snapshot().unwrap();
            let e = j
                .factor_native_csc_lu_v1(&a, policy(profile, Scaling::None, 4), &NO)
                .err()
                .unwrap();
            let want = if profile == Profile::OrdinaryF64 {
                Code::NumericalPivotUnavailable
            } else {
                expected
            };
            assert_eq!(e.site.column, Some(1));
            assert!(matches!(e.cause,Cause::Numeric{code,..}if code==want));
            let NativeCscLuProgressV1::Factor(q) = e.progress else {
                panic!("actual factor progress")
            };
            assert_eq!(q.pivots, 1);
            clean(before, ctx.snapshot().unwrap());
        }
    }
    // Nonsingular exact determinant 3 ULP; conservative interval may refuse,
    // but never classify singular. If certified success, exact rank is true.
    let vals = [3., 1., 3., f64::from_bits(1_f64.to_bits() + 1)];
    let vv = j.import_f64(&vals, &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &rr, &vv, &NO)
        .unwrap();
    match j.factor_native_csc_lu_v1(&a, policy(Profile::CertifiedPivots, Scaling::None, 4), &NO) {
        Ok((f, r)) => factor_identity(
            &f,
            &r,
            &a,
            policy(Profile::CertifiedPivots, Scaling::None, 4),
            2,
            4,
            0,
        ),
        Err(e) => assert!(matches!(
            e.cause,
            Cause::Numeric {
                code: Code::UnprovenPivot,
                ..
            }
        )),
    }
}
#[test]
fn true_center_zero_certified_nonzero_fill_and_exact_scaling_clamp() {
    let ctx = ctx();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let t = 2_f64.powi(-600);
    assert_eq!(t * t, 0.);
    let p = j.import_u64(&[0, 2, 3, 5], &NO).unwrap().0;
    let rr = j.import_u64(&[0, 1, 1, 0, 2], &NO).unwrap().0;
    let vv = j.import_f64(&[1., t, 1., t, 1.], &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 3, cols: 3 }, &p, &rr, &vv, &NO)
        .unwrap();
    let pol = policy(Profile::OrdinaryF64, Scaling::None, 5);
    let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    factor_identity(&f, &r, &a, pol, 3, 5, 0);
    check_solve(&j, &a, &f, &[0.; 3], &[0.; 3], Audit::RoundedComponentwise);
    let pol = policy(Profile::CertifiedPivots, Scaling::None, 6);
    let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    factor_identity(&f, &r, &a, pol, 3, 5, 1);
    let (i, jj, v) = coord(&f, 3, 5);
    assert_eq!((i, jj, v), (1, 2, 0.));
    check_solve(&j, &a, &f, &[0.; 3], &[0.; 3], Audit::ExactComponentwise);
    let min = f64::from_bits(1);
    let p = j.import_u64(&[0, 1, 3], &NO).unwrap().0;
    let rr = j.import_u64(&[0, 0, 1], &NO).unwrap().0;
    let vv = j.import_f64(&[f64::MAX, min, 1.], &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &rr, &vv, &NO)
        .unwrap();
    let pol = policy(Profile::CertifiedPivots, Scaling::ExactPowerOfTwoRows, 3);
    let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    factor_identity(&f, &r, &a, pol, 2, 3, 0);
    assert_eq!(&f.index_words()[6..8], &[0, 0]);
    assert_eq!(map(&f, 2)[0], [f64::MAX, min]);
    // Min-subnormal diagonal can scale exactly to 1, but applying the same
    // scale to MAX RHS must be rejected before any output commit.
    let p = j.import_u64(&[0, 1], &NO).unwrap().0;
    let rr = j.import_u64(&[0], &NO).unwrap().0;
    let vv = j.import_f64(&[min], &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 1, cols: 1 }, &p, &rr, &vv, &NO)
        .unwrap();
    let pol = policy(Profile::CertifiedPivots, Scaling::ExactPowerOfTwoRows, 1);
    let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    factor_identity(&f, &r, &a, pol, 1, 1, 0);
    assert_eq!(f.index_words()[3], 1074);
    let b = j.import_f64(&[f64::MAX], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let e = j
        .solve_native_csc_lu_v1(&a, &f, &b, solve_policy(Audit::ExactComponentwise, 0.), &NO)
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        Cause::Numeric {
            code: Code::ScaleArithmetic,
            ..
        }
    ));
    clean(before, ctx.snapshot().unwrap());
    assert_eq!(f.descriptor(), r.descriptor);
    check_solve(&j, &a, &f, &[min], &[1.], Audit::ExactComponentwise);
}
#[test]
fn original_source_identity_even_equal_bytes_and_failure_reuse() {
    let ctx = ctx();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let p = j.import_u64(&[0, 2, 4], &NO).unwrap().0;
    let rr = j.import_u64(&[0, 1, 0, 1], &NO).unwrap().0;
    let vv = j.import_f64(&[1., 1., 2., 1.], &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &rr, &vv, &NO)
        .unwrap();
    let pol = policy(Profile::CertifiedPivots, Scaling::None, 4);
    let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    let other = j.import_f64(vv.as_slice(), &NO).unwrap().0;
    let a2 = j
        .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &rr, &other, &NO)
        .unwrap();
    let b = j.import_f64(&[3., 2.], &NO).unwrap().0;
    let before = ctx.snapshot().unwrap();
    let e = j
        .solve_native_csc_lu_v1(
            &a2,
            &f,
            &b,
            solve_policy(Audit::ExactComponentwise, 0.),
            &NO,
        )
        .err()
        .unwrap();
    assert!(matches!(
        e.cause,
        Cause::Input {
            code: Code::WrongSource,
            ..
        }
    ));
    assert_eq!(e.work.authorized, 0);
    clean(before, ctx.snapshot().unwrap());
    assert_eq!(f.descriptor(), r.descriptor);
    check_solve(
        &j,
        &a,
        &f,
        b.as_slice(),
        &[1., 1.],
        Audit::ExactComponentwise,
    );
}
#[test]
#[ignore = "actual connected 100k real nonsymmetric factor with 49,999 fill slots and repeated original audits"]
fn connected_100k_certified_factor_two_real_rhs() {
    const N: u64 = 100_000;
    const Z: u64 = 249_999;
    const C: u64 = 299_998;
    let ctx = ctx();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let mut ptr = Vec::new();
    let mut rows = Vec::new();
    let mut vals = Vec::new();
    ptr.push(0);
    for col in 0..N {
        let block = col / 2;
        let r = 2 * block;
        if col % 2 == 0 && r > 0 {
            rows.push(r - 2);
            vals.push(0.25);
        }
        rows.extend([r, r + 1]);
        vals.extend(if col % 2 == 0 { [1., 1.] } else { [2., 1.] });
        ptr.push(rows.len() as u64);
    }
    assert_eq!(rows.len() as u64, Z);
    let p = j.import_u64(&ptr, &NO).unwrap().0;
    let rr = j.import_u64(&rows, &NO).unwrap().0;
    let vv = j.import_f64(&vals, &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: N, cols: N }, &p, &rr, &vv, &NO)
        .unwrap();
    let pol = policy(Profile::CertifiedPivots, Scaling::None, C);
    let (f, r) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    factor_identity(&f, &r, &a, pol, N, Z, 49_999);
    let w = f.index_words();
    assert!(w[N as usize..2 * N as usize].iter().copied().eq(0..N));
    for k in 0..49_999 {
        assert_eq!(
            coord(&f, N as usize, Z as usize + k),
            (2 * k as u64 + 1, 2 * k as u64 + 2, -0.25)
        );
    }
    for kind in [0, 1] {
        let mut b = Vec::new();
        let mut x = Vec::new();
        for i in 0..N / 2 {
            if kind == 0 {
                b.extend([if i + 1 == N / 2 { 3. } else { 3.25 }, 2.]);
                x.extend([1., 1.]);
            } else {
                b.extend([if i + 1 == N / 2 { 0. } else { 0.5 }, 1.]);
                x.extend([2., -1.]);
            }
        }
        check_solve(&j, &a, &f, &b, &x, Audit::ExactComponentwise);
    }
    assert_eq!(f.descriptor(), r.descriptor);
    assert_eq!(vv.as_slice(), vals.as_slice());
    assert_eq!(p.as_slice(), ptr.as_slice());
    assert_eq!(rr.as_slice(), rows.as_slice());
}
#[test]
fn exact_nonzero_original_residual_distinct_from_rounded_observation() {
    // Exact independent ratio: RN(1/3)=6004799503160661*2^-54;
    // original A*x=1-2^-54, so |b-A*x|/(|b|+|A*x|)=1/(2^55-1).
    // Rounded accumulation sees A*x=1 and reports zero, not a proof.
    fn cmp_reference(w: NativeCscLuRatioV1) -> std::cmp::Ordering {
        assert_eq!(w.row, 0);
        assert!(((1_u64 << 52)..(1_u64 << 53)).contains(&w.numerator_mantissa));
        assert!(((1_u64 << 52)..(1_u64 << 53)).contains(&w.denominator_mantissa));
        let shift = w.numerator_exponent - w.denominator_exponent;
        assert!((-60..=-50).contains(&shift));
        let left = u128::from(w.numerator_mantissa) * ((1_u128 << 55) - 1);
        let right = u128::from(w.denominator_mantissa) << (-shift as u32);
        left.cmp(&right)
    }
    fn check_exact_bounds(e: NativeCscLuAuditEvidenceV1) {
        let NativeCscLuAuditEvidenceV1::Exact { lower, upper } = e else {
            panic!("expected actual exact residual interval")
        };
        assert!(!cmp_reference(lower).is_gt());
        assert!(!cmp_reference(upper).is_lt());
    }
    let ctx = ctx();
    let j = ctx.open_job(limits(), &NO).unwrap();
    let p = j.import_u64(&[0, 1], &NO).unwrap().0;
    let rr = j.import_u64(&[0], &NO).unwrap().0;
    let vv = j.import_f64(&[3.], &NO).unwrap().0;
    let a = j
        .validate_csc(CscShapeV1 { rows: 1, cols: 1 }, &p, &rr, &vv, &NO)
        .unwrap();
    let pol = policy(Profile::CertifiedPivots, Scaling::None, 1);
    let (f, fr) = j.factor_native_csc_lu_v1(&a, pol, &NO).unwrap();
    factor_identity(&f, &fr, &a, pol, 1, 1, 0);
    let b = j.import_f64(&[1.], &NO).unwrap().0;
    let xbits = 0x3fd5_5555_5555_5555;
    let rpol = solve_policy(Audit::RoundedComponentwise, 0.);
    let (x, r) = j.solve_native_csc_lu_v1(&a, &f, &b, rpol, &NO).unwrap();
    assert_eq!(x.as_slice()[0].to_bits(), xbits);
    assert_eq!(r.factor, fr.descriptor);
    assert_eq!(r.rhs_owner_id, b.owner_id());
    assert_eq!(r.output_owner_id, x.owner_id());
    assert_eq!(
        r.audit,
        NativeCscLuAuditEvidenceV1::Rounded {
            row: 0,
            ratio_bits: 0
        }
    );
    assert_eq!(r.progress.audited_rows, 1);
    drop(x);
    let low_tol = f64::from_bits((1023_u64 - 55) << 52);
    let high_tol = f64::from_bits((1023_u64 - 54) << 52);
    for tol in [0., low_tol] {
        let before = ctx.snapshot().unwrap();
        let e = j
            .solve_native_csc_lu_v1(
                &a,
                &f,
                &b,
                solve_policy(Audit::ExactComponentwise, tol),
                &NO,
            )
            .err()
            .unwrap();
        assert_eq!(e.stage, NativeCscLuStageV1::AuditRows);
        assert_eq!(e.site.row, Some(0));
        let Cause::Residual {
            evidence,
            tolerance_bits,
        } = e.cause
        else {
            panic!("expected actual original residual refusal")
        };
        assert_eq!(tolerance_bits, tol.to_bits());
        check_exact_bounds(evidence);
        let NativeCscLuProgressV1::Solve(q) = e.progress else {
            panic!("actual solve progress")
        };
        assert_eq!(
            (
                q.forward_rows,
                q.backward_rows,
                q.audit_terms,
                q.audited_rows
            ),
            (1, 1, 1, 0)
        );
        clean(before, ctx.snapshot().unwrap());
        assert_eq!(f.descriptor(), fr.descriptor);
    }
    let epol = solve_policy(Audit::ExactComponentwise, high_tol);
    let (x, r) = j.solve_native_csc_lu_v1(&a, &f, &b, epol, &NO).unwrap();
    assert_eq!(x.as_slice()[0].to_bits(), xbits);
    assert_eq!(r.factor, fr.descriptor);
    assert_eq!(r.rhs_owner_id, b.owner_id());
    assert_eq!(r.output_owner_id, x.owner_id());
    assert_eq!(r.policy, epol);
    assert_eq!(r.progress.audit_terms, 1);
    assert_eq!(r.progress.audited_rows, 1);
    check_exact_bounds(r.audit);
    assert_eq!(f.descriptor(), fr.descriptor);
    assert_eq!(f.factor_values(), &[3.]);
    assert_eq!(b.as_slice(), &[1.]);
    assert_eq!(vv.as_slice(), &[3.]);
}
