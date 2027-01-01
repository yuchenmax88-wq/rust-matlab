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
    assert_eq!(r.audit, NativeCscLuAuditEvidenceV1::Rounded { row: 0, ratio_bits: 0 });
    assert_eq!(r.progress.audited_rows, 1);
    drop(x);
    let low_tol = f64::from_bits((1023_u64 - 55) << 52);
    let high_tol = f64::from_bits((1023_u64 - 54) << 52);
    for tol in [0., low_tol] {
        let before = ctx.snapshot().unwrap();
        let e = j
            .solve_native_csc_lu_v1(&a, &f, &b, solve_policy(Audit::ExactComponentwise, tol), &NO)
            .err()
            .unwrap();
        assert_eq!(e.stage, NativeCscLuStageV1::AuditRows);
        assert_eq!(e.site.row, Some(0));
        let Cause::Residual { evidence, tolerance_bits } = e.cause else {
            panic!("expected actual original residual refusal")
        };
        assert_eq!(tolerance_bits, tol.to_bits());
        check_exact_bounds(evidence);
        let NativeCscLuProgressV1::Solve(q) = e.progress else {
            panic!("actual solve progress")
        };
        assert_eq!((q.forward_rows, q.backward_rows, q.audit_terms, q.audited_rows), (1, 1, 1, 0));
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
