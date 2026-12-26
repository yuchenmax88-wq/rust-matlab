use ruat::{CsrMatrix, Matrix, Workspace};
fn col(x: &[f64]) -> Matrix {
    Matrix::new(x.len(), 1, x.to_vec()).unwrap()
}
#[test]
fn canonical_csr_and_product() {
    let a = CsrMatrix::from_triplets(
        2,
        3,
        &[
            (1, 1, 1.),
            (0, 1, 2.),
            (0, 2, 9.),
            (0, 2, -9.),
            (1, 1, 2.),
            (1, 0, 4.),
        ],
    )
    .unwrap();
    assert_eq!(a.nnz(), 3);
    let d = Matrix::from_csv("0,2,0\n4,3,0").unwrap();
    assert_eq!(a.to_dense().unwrap(), d);
    assert_eq!(a.transpose().to_dense().unwrap(), d.transpose());
    let b = Matrix::from_csv("1,2\n3,4\n5,6").unwrap();
    assert_eq!(a.product(&b).unwrap(), d.product(&b).unwrap());
    assert!(a.product(&col(&[1., 2.])).is_err())
}
#[test]
fn poisson_residual_and_storage() {
    let n = 1000;
    let mut t = vec![];
    for i in 0..n {
        t.push((i, i, 2.));
        if i > 0 {
            t.push((i - 1, i, -1.));
            t.push((i, i - 1, -1.))
        }
    }
    let a = CsrMatrix::from_triplets(n, n, &t).unwrap();
    assert!(a.to_dense().is_err());
    assert!(a.storage_bytes() < n * n * 8 / 100);
    let b = col(&vec![1.; n]);
    let r = a.solve_cg(&b, 1e-10, 600).unwrap();
    assert!(r.iterations <= 500);
    assert!(r.relative_residual < 1e-10);
    for (i, &x) in r.solution.values().iter().enumerate() {
        assert!((x - ((i + 1) * (n - i)) as f64 / 2.).abs() < 1e-6)
    }
    assert!(a.solve_cg(&b, 1e-10, 10).is_err());
    assert!(a.solve_cg(&b, 1e-10, usize::MAX).is_err())
}
#[test]
fn cg_rejects_invalid_inputs_and_handles_scale() {
    for t in [&[(0, 1, 2.)][..], &[(0, 0, -2.), (1, 1, -1.)], &[]] {
        assert!(
            CsrMatrix::from_triplets(2, 2, t)
                .unwrap()
                .solve_cg(&col(&[1., 1.]), 1e-10, 2)
                .is_err()
        )
    }
    for t in [
        &[(2, 1, 1.)][..],
        &[(0, 0, f64::NAN)],
        &[(0, 1, f64::MAX), (0, 1, f64::MAX)],
    ] {
        assert!(CsrMatrix::from_triplets(2, 2, t).is_err())
    }
    assert!(CsrMatrix::from_triplets(usize::MAX, 2, &[]).is_err());
    for s in [1e-200, 1., 1e200] {
        let a = CsrMatrix::from_triplets(2, 2, &[(0, 0, s), (1, 1, s)]).unwrap();
        let r = a.solve_cg(&col(&[s, -s]), 1e-10, 2).unwrap();
        assert_eq!(r.solution, col(&[1., -1.]));
        assert_eq!(a.solve_cg(&col(&[0., 0.]), 1e-10, 2).unwrap().iterations, 0);
    }
}
#[test]
fn script_triplets_are_one_based() {
    let mut w = Workspace::default();
    w.eval(include_str!("../examples/sparse.m")).unwrap();
    for (&v, k) in w.get("x").unwrap().values().iter().zip([1., 2., 3.]) {
        assert!((v - k).abs() < 1e-12)
    }
    assert!(w.get("residual").unwrap().scalar().unwrap() < 1e-12);
    for bad in [
        "spmv([0 1 3],3,x)",
        "spmv([1 1.5 2],3,x)",
        "cg(T,3,[1 2 3])",
        "cg(T,3,1i)",
    ] {
        assert!(w.eval(bad).is_err())
    }
}
#[test]
fn cg_rejects_nonpositive_curvature_despite_positive_diagonal() {
    let a =
        CsrMatrix::from_triplets(2, 2, &[(0, 0, 1.), (0, 1, 2.), (1, 0, 2.), (1, 1, 1.)]).unwrap();
    let e = a.solve_cg(&col(&[1., -1.]), 1e-8, 2).unwrap_err();
    assert!(e.contains("curvature"));
}

#[test]
fn script_cg_equilibrates_scales_and_checks_original_rows() {
    let mut w = Workspace::default();
    // Frozen diagonal counterexample: a global residual alone used to
    // report the second entry as 1e-11 instead of its exact value 1.
    for input in [
        "x=cg([1 1 1;2 2 1e-11],2,[1;1e-11])",
        "x=cg([1 1 1e-11;2 2 1],2,[1e-11;1])",
        "x=cg([1 1 1e-200;2 2 1e200],2,[1e-200;1e200])",
        "x=cg([2 2 1e-11;1 1 1],2,[-1;1e-11])",
        // A genuinely coupled, severely row-scaled SPD system.
        "x=cg([1 1 2;1 2 1e-8;2 1 1e-8;2 2 2e-16],2,[2.00000001;1.00000002e-8])",
    ] {
        w.eval(input).unwrap();
        let target = if input.contains("[-1;") {
            [-1., 1.]
        } else {
            [1., 1.]
        };
        for (&value, expected) in w.get("x").unwrap().values().iter().zip(target) {
            assert!((value - expected).abs() <= if input.contains("2e-16") { 2e-8 } else { 1e-10 });
        }
    }
    // Reject nonsymmetric original data even when a scaling could hide it.
    assert!(
        w.eval("x=cg([1 1 1;2 2 1;1 2 0.1;2 1 0.2],2,[1;1])")
            .is_err()
    );
}

#[test]
fn script_cg_preserves_resolved_small_rhs_row() {
    let mut w = Workspace::default();
    w.eval("y=9; x=cg([1 1 2;1 2 1;2 1 1;2 2 2;3 3 1],3,[1;2;1e-12])")
        .unwrap();
    let x = w.get("x").unwrap();
    assert!((x.values()[0]).abs() < 1e-12 && (x.values()[1] - 1.).abs() < 1e-12);
    assert!((x.values()[2] - 1e-12).abs() <= 1e-22);
    // A separate invalid matrix must leave prior workspace values intact.
    let old = x.clone();
    assert!(
        w.eval("z=21; x=cg([1 1 1;2 2 1;1 2 2;2 1 2],2,[1;-1])")
            .is_err()
    );
    assert_eq!(w.get("x").unwrap(), &old);
    assert!(w.get("z").is_err());
}

#[test]
fn script_cg_preserves_representable_subnormal_original_rows() {
    let mut w = Workspace::default();
    for v in ["5e-324", "1e-320", "2e-308"] {
        w.eval(&format!("x=cg([1 1 {v}],1,[{v}])")).unwrap();
        assert_eq!(w.get("x").unwrap().scalar().unwrap(), 1.);
    }
}
