use ruat::{Catalog, Matrix, Model, Run};
const DATA: &str = include_str!("../data/catalog.tsv");
const RC: &str = include_str!("../projects/rc.ruat");
const RL: &str = include_str!("../projects/rl.ruat");
const RLC: &str = include_str!("../projects/rlc.ruat");
fn run(input: &str) -> Run {
    Model::parse(&Catalog::parse(DATA).unwrap(), input)
        .unwrap()
        .run()
        .unwrap()
}
fn compare(run: &Run, expected_len: usize, idx: usize, limit: f64, f: impl Fn(f64) -> f64) {
    let v = &run.traces[idx].values;
    assert_eq!(v.len(), expected_len);
    assert_eq!(run.status(), "pass");
    let err = v
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let d = (x - f(i as f64 * run.dt)).abs();
            assert!(d.is_finite());
            d
        })
        .fold(0.0_f64, f64::max);
    println!(
        "{} {} samples max_abs={err:e} {}",
        run.traces[idx].name,
        v.len(),
        run.traces[idx].unit
    );
    assert!(err < limit)
}
#[test]
fn rc_full_curve() {
    let a = run(RC);
    compare(&a, 501, 0, 1e-8, |t| -5. * (-1000. * t).exp_m1());
    compare(&a, 501, 1, 1e-11, |t| 0.005 * (-1000. * t).exp());
}
#[test]
fn rl_full_curve() {
    let a = run(RL);
    compare(&a, 501, 0, 1e-9, |t| -1.2 * (-200. * t).exp_m1());
    compare(&a, 501, 1, 1e-8, |t| 12. * (-200. * t).exp());
}
#[test]
fn rlc_full_curve() {
    let a = run(RLC);
    let w = 960000_f64.sqrt();
    compare(&a, 3001, 0, 1e-8, |t| {
        5. * (1. - (-200. * t).exp() * ((w * t).cos() + 200. / w * (w * t).sin()))
    });
    compare(&a, 3001, 1, 1e-9, |t| {
        500. / w * (-200. * t).exp() * (w * t).sin()
    });
}
#[test]
fn coupled_order_independent() {
    let a = run(RLC);
    let b = run(&RLC.replace(
        "rate I = VL / L\nrate Vc = I / C",
        "rate Vc = I / C\nrate I = VL / L",
    ));
    assert_eq!(a.traces[0].values, b.traces[0].values);
}
#[test]
fn fourth_order() {
    fn error(n: usize) -> f64 {
        let code = RC.replace("1e-5 500", &format!("{} {n}", 0.001 / n as f64));
        let x = run(code.split("check").next().unwrap());
        (x.traces[0].values[n] - 5. * (1. - (-1_f64).exp())).abs()
    }
    let ratio = error(16) / error(32);
    println!("step-halving ratio {ratio}");
    assert!((15.0..17.5).contains(&ratio));
}
#[test]
fn nonautonomous_and_precedence() {
    let a = run(
        "ruat 1\nstep 0.01 100\nstate x 0 s\nuse R R1k\nuse C C1u\nrate x = 2 * t / (R*C) - 2 + 3e0\ntrace x s",
    );
    assert!((a.traces[0].values[100] - 1001.).abs() < 1e-9);
    assert_eq!(a.status(), "unchecked");
}
#[test]
fn new_references_required_after_part_change() {
    let db = Catalog::parse(&format!("{DATA}R2k\t2000\tohm\tfixture\n")).unwrap();
    let m = Model::parse(&db, &RC.replace("R1k", "R2k")).unwrap();
    assert_eq!(m.run().unwrap().status(), "fail");
}

#[test]
fn matrix_contractions_round_the_complete_component_only() {
    let a = Matrix::new(1, 3, vec![1e16, 1., -1e16]).unwrap();
    assert_eq!(
        a.product(&Matrix::new(3, 1, vec![1.; 3]).unwrap())
            .unwrap()
            .values(),
        &[1.]
    );
    let dot = |x: Vec<f64>, y: Vec<f64>| {
        Matrix::new(1, x.len(), x)
            .unwrap()
            .product(&Matrix::new(y.len(), 1, y).unwrap())
    };
    let m = f64::MAX;
    let u = f64::from_bits(1);
    assert_eq!(
        dot(vec![m, m, 1.], vec![2., -2., 1.]).unwrap().values(),
        &[1.]
    );
    assert!(dot(vec![m, 1.], vec![1., 1.]).is_err());
    assert!(dot(vec![u, 0.], vec![0.5, 2.]).is_err());
    assert_eq!(dot(vec![u, u], vec![0.5, 0.5]).unwrap().values(), &[u]);
    assert_eq!(dot(vec![m, m], vec![1., -1.]).unwrap().values(), &[0.]);
    let small = 2f64.powi(-27);
    assert_eq!(
        dot(vec![1. + small, -1.], vec![1. - small, 1.])
            .unwrap()
            .values(),
        &[-small * small]
    );
    let c = |r, n, x, y| {
        ruat::Numeric::complex(Matrix::new(r, n, x).unwrap(), Matrix::new(r, n, y).unwrap())
            .unwrap()
    };
    let z = c(1, 2, vec![u, 0.], vec![u, 0.])
        .binary("*", c(2, 1, vec![0.5, 0.], vec![-0.5, 0.]))
        .unwrap();
    assert_eq!(z.real().values(), &[u]);
    assert_eq!(z.imaginary().unwrap().values(), &[0.]);
}

#[test]
fn matrix_contractions_keep_input_shape_and_full_product_resource_limits() {
    let f = |m, n| Matrix::new(m, n, vec![1.; m * n]).unwrap();
    // Maximum possible legal work is strictly below the public 40M cap:
    // (m*k)*(k*n)*(m*n) <= 100000^3. All three shapes must fit separately.
    assert_eq!(f(316, 316).product(&f(316, 316)).unwrap().values()[0], 316.);
    assert!(f(317, 1).product(&f(1, 316)).is_err());
    assert!(f(3, 2).product(&f(3, 4)).is_err());
    let mut ws = ruat::Workspace::default();
    ws.eval("guard=17;").unwrap();
    let old = ws.json();
    let history = ws.history().to_vec();
    assert!(
        ws.eval("guard=0; result=[1.7976931348623157e308 1]*[1;1];")
            .is_err()
    );
    assert_eq!(ws.json(), old);
    assert_eq!(ws.history(), history);
}

#[test]
fn native_guard_recovers_fixture_without_changing_unguarded_physics_or_workspace_on_failure() {
    let n = 128;
    let a = ruat::Matrix::new(
        n,
        n,
        (0..n * n)
            .map(|q| {
                let (i, j) = (q / n, q % n);
                if i == j || j == n - 1 {
                    1.
                } else if i > j {
                    -1.
                } else {
                    0.
                }
            })
            .collect(),
    )
    .unwrap();
    let b =
        ruat::Matrix::new(n, 1, a.values().chunks(n).map(|r| r.iter().sum()).collect()).unwrap();
    let mut w = ruat::Workspace::default();
    w.insert("A", a.clone()).unwrap();
    w.insert("b", b.clone()).unwrap();
    w.eval("x=A\\b;").unwrap();
    assert!(w.get("x").unwrap().values().iter().all(|&v| v == 1.));
    // Legacy direct lower-layer driver not replaced by the script guard.
    assert!(a.solve(&b).is_ok());
    let old = w.json();
    let h = w.history().to_vec();
    assert!(w.eval("z=12; bad=[1 1;1 1]\\[1;1];").is_err());
    assert_eq!(w.json(), old);
    assert_eq!(w.history(), h);
}

#[test]
fn tall_script_zero_design_rows_cannot_change_minimizer_or_erase_observations() {
    let mut w = ruat::Workspace::default();
    w.eval("A=[0 0;1 0;0 1]; B=[1e250 -1e250;2 -3;4 5]; X=A\\B; E=B-A*X;")
        .unwrap();
    assert_eq!(w.get("X").unwrap().values(), &[2., -3., 4., 5.]);
    assert_eq!(
        w.get("E").unwrap().values(),
        &[1e250, -1e250, 0., 0., 0., 0.]
    );
    w.eval("Z=complex(A,A)\\complex(B,B);").unwrap();
    let z = w.numeric("Z").unwrap();
    for (&actual, expected) in z.real().values().iter().zip([2., -3., 4., 5.]) {
        assert!((actual - expected).abs() < 1e-13);
    }
    assert!(
        z.imaginary()
            .unwrap()
            .values()
            .iter()
            .all(|v| v.abs() < 1e-13)
    );
}

#[test]
fn tall_script_preserves_original_rows_for_rank_and_keeps_nonzero_design_coefficients() {
    let mut w = ruat::Workspace::default();
    let s = 2f64.powi(-100);
    w.insert("A", Matrix::new(3, 1, vec![1., s, 0.]).unwrap())
        .unwrap();
    w.insert(
        "B",
        Matrix::new(3, 1, vec![2., s.recip(), 2f64.powi(900)]).unwrap(),
    )
    .unwrap();
    w.eval("X=A\\B;").unwrap();
    assert_eq!(w.get("X").unwrap().values(), &[3.]);
    let mut a = vec![0.; 24];
    a[0] = 1.;
    a[3] = 2f64.powi(-45);
    w.insert("A", Matrix::new(12, 2, a).unwrap()).unwrap();
    let old = w.json();
    assert!(
        w.eval("B=ones(12,1); X=A\\B;")
            .unwrap_err()
            .contains("rank deficient")
    );
    assert_eq!(old, w.json());
}

#[test]
fn single_regressor_projects_weak_nonzero_rows_and_cancelling_rhs() {
    let mut w = ruat::Workspace::default();
    w.eval("V=[1e16 1;1 -1e16;-1e16 1e16]; X=ones(3,1)\\V;")
        .unwrap();
    assert_eq!(w.get("X").unwrap().values(), &[1. / 3., 1. / 3.]);
    let s = 2f64.powi(-900);
    w.insert("a", Matrix::new(2, 1, vec![s, 1.]).unwrap())
        .unwrap();
    w.insert(
        "b",
        Matrix::new(2, 2, vec![s.recip(), -s.recip(), 2., 2.]).unwrap(),
    )
    .unwrap();
    w.eval("X=a\\b; Z=complex(a,a)\\complex(b,-b);").unwrap();
    assert_eq!(w.get("X").unwrap().values(), &[3., 1.]);
    let z = w.numeric("Z").unwrap();
    assert_eq!(z.real().values(), &[0., 0.]);
    assert_eq!(z.imaginary().unwrap().values(), &[-3., -1.]);
}
#[test]
fn single_regressor_rounds_the_ratio_once_and_rejects_unrepresentable_solutions_atomically() {
    let mut w = ruat::Workspace::default();
    let u = f64::from_bits(1);
    for (a, b, want) in [
        (vec![f64::MAX; 2], vec![f64::MAX; 2], Some(1.)),
        (vec![u; 2], vec![u; 2], Some(1.)),
        (vec![2.; 2], vec![u, 2. * u], Some(u)),
        (vec![2.; 2], vec![u, u], None),
        (vec![1., 2f64.powi(-65)], vec![f64::MAX; 2], None),
    ] {
        w.insert("a", Matrix::new(2, 1, a).unwrap()).unwrap();
        w.insert("b", Matrix::new(2, 1, b).unwrap()).unwrap();
        let old = w.json();
        let x = w.eval("X=a\\b;");
        if let Some(y) = want {
            x.unwrap();
            assert_eq!(w.get("X").unwrap().values(), &[y]);
        } else {
            assert!(x.is_err());
            assert_eq!(w.json(), old);
        }
    }
}
