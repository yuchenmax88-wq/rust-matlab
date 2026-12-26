use ruat::{
    Catalog,
    Interpolation::*,
    Model, Waveforms,
    validation::{Tolerance, observed_order},
};
use std::process::Command;
#[test]
fn metrics_are_reference_relative_and_finite() {
    let tol = Tolerance::new(0.01, 0.1).unwrap();
    let r = tol.compare(&[0.005, 111., 0.], &[0., 100., 0.]).unwrap();
    assert_eq!((r.failures, r.first_failure, r.worst), (1, Some(1), 1));
    assert_eq!(r.max_abs, 11.);
    assert!((r.rms - (121.000025_f64 / 3.).sqrt()).abs() < 1e-12);
    assert!(Tolerance::new(-1., 0.).is_err());
    assert!(tol.compare(&[], &[]).is_err());
    assert!(tol.compare(&[1.], &[f64::NAN]).is_err());
    assert!(tol.compare(&[1.], &[1., 2.]).is_err());
    assert!(!tol.passes(f64::INFINITY, 1.));
    assert!(observed_order(0., 1., 2.).is_err());
    assert!((observed_order(16., 1., 2.).unwrap() - 4.).abs() < 1e-12)
}
#[test]
fn nonuniform_time_and_strict_comparison() {
    let s = "time_s,sensor_1_mV,I_A\n0,0,5\n0.5,1,2\n2,4,0\n";
    let w = Waveforms::parse_csv(s).unwrap();
    let v = w.signal("sensor_1").unwrap();
    assert_eq!(v.unit(), "mV");
    assert_eq!(v.sample(1., Hold).unwrap(), 1.);
    assert_eq!(v.sample(1., Linear).unwrap(), 2.);
    assert_eq!(v.sample(2., Hold).unwrap(), 4.);
    assert_eq!(v.integral().unwrap(), 4.);
    assert_eq!(
        v.resample(&[0., 0.5, 1., 2.], Linear).unwrap(),
        vec![0., 1., 2., 4.]
    );
    for t in [-0.1, 2.1, f64::NAN] {
        assert!(v.sample(t, Linear).is_err())
    }
    for bad in [
        "time_s,x_V\n",
        "time_s,x_V,x_A\n0,0,0",
        "time_s,x_V\n0,1\n0,2",
        "time_s,x_V\n0,NaN",
        "time_s,x_V\n0,1,2",
        "time_s,x_V\n1,2\n0,1",
        "t,x_V\n0,1",
    ] {
        assert!(Waveforms::parse_csv(bad).is_err(), "{bad}")
    }
    let tol = Tolerance::new(0., 0.).unwrap();
    for other in [
        s.replace("mV", "V"),
        s.replace("0.5", "0.4"),
        s.replace("I_A", "J_A"),
    ] {
        assert!(
            w.compare(&Waveforms::parse_csv(&other).unwrap(), tol)
                .is_err()
        )
    }
}
#[test]
fn waveform_round_trip() {
    let run = ruat::Project::parse(include_str!("../projects/filter.ruat"))
        .unwrap()
        .run()
        .unwrap();
    let csv = ruat::report::csv(&run);
    let wave = Waveforms::parse_csv(&csv).unwrap();
    let direct = Waveforms::from_run(&run).unwrap();
    for (_, metrics) in direct
        .compare(&wave, Tolerance::new(0., 0.).unwrap())
        .unwrap()
    {
        assert_eq!(metrics.failures, 0)
    }
    assert_eq!(wave.signal("Vc").unwrap().sample(0., Linear).unwrap(), 0.);
}
#[test]
fn cli_comparison_and_sampling() {
    let dir = std::env::temp_dir().join(format!("ruat-signals-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let cli = |args: &[&str], code| {
        let o = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        let s = String::from_utf8(o.stdout).unwrap();
        assert_eq!(o.status.code(), Some(code), "{s}");
        s
    };
    std::fs::write(dir.join("expected.csv"), "time_s,x_V\n0,0\n1,2\n").unwrap();
    std::fs::write(dir.join("actual.csv"), "time_s,x_V\n0,0\n1,2.01\n").unwrap();
    assert!(cli(&["sample", "expected.csv", "x", "linear", "0.5"], 0).contains("\"value\":1"));
    assert!(cli(&["verify", "actual.csv", "expected.csv", "0", "0.01"], 0).contains("\"pass\""));
    assert!(
        cli(&["verify", "actual.csv", "expected.csv", "0.001", "0"], 1)
            .contains("\"first_failure\":1")
    );
    cli(&["verify", "actual.csv", "expected.csv", "-1", "0"], 2);
    cli(&["sample", "actual.csv", "x", "linear", "2.1"], 2);
    std::fs::write(
        dir.join("edge.csv"),
        "time_s,x_V\n-18014398509481984,18014398509481984\n1,0\n",
    )
    .unwrap();
    assert!(cli(&["sample", "edge.csv", "x", "linear", "0"], 0).contains("\"value\":1}"));
    assert!(
        cli(&["sample", "edge.csv", "x", "hold", "0"], 0).contains("\"value\":18014398509481984}")
    );
    std::fs::write(dir.join("tiny.csv"), "time_s,x_V\n0,0\n2,5e-324\n").unwrap();
    let tiny = cli(&["sample", "tiny.csv", "x", "linear", "1"], 2);
    assert!(tiny.contains("interpolation underflow") && !tiny.contains("\"value\""));
    for x in ["expected.csv", "actual.csv", "edge.csv", "tiny.csv"] {
        std::fs::remove_file(dir.join(x)).unwrap()
    }
    std::fs::remove_dir(dir).unwrap();
}
// Independent Taylor series of x'=v, v'=100(1-x²)v-x near the initial boundary layer.
// Coefficients include h^n, so there are no high powers of 100 at evaluation.
fn vdp_reference(h: f64, n: usize) -> [f64; 2] {
    let (mut a, mut b, mut square) = (vec![2.], vec![0.], vec![]);
    for k in 0..n {
        square.push((0..=k).map(|i| a[i] * a[k - i]).sum::<f64>());
        let conv = (0..=k).map(|i| square[i] * b[k - i]).sum::<f64>();
        let factor = h / (k + 1) as f64;
        a.push(factor * b[k]);
        b.push(factor * (100. * (b[k] - conv) - a[k]));
    }
    [a.iter().sum(), b.iter().sum()]
}
#[test]
fn van_der_pol_initial_layer_rk4_order() {
    let db = Catalog::parse("id\tvalue\tunit\tsource\nT0\t1\ts\tanalytic\n").unwrap();
    let mut errors = Vec::new();
    for n in [40, 80] {
        let dt = 0.01 / n as f64;
        let m = format!(
            "ruat 1\nstep {dt} {n}\nuse tau T0\nstate x 2 1\nstate v 0 1\nrate x = v/tau\nrate v = (100*(1-x*x)*v-x)/tau\ntrace x 1\ntrace v 1"
        );
        let r = Model::parse(&db, &m).unwrap().run().unwrap();
        let mut reference = [vec![], vec![]];
        for k in 0..=n {
            let t = k as f64 * dt;
            let y = vdp_reference(t, 64);
            let check = vdp_reference(t, 96);
            for i in 0..2 {
                assert!((y[i] - check[i]).abs() < 1e-15);
                reference[i].push(y[i]);
            }
        }
        let tol = Tolerance::new(1e-9, 0.).unwrap();
        for (trace, gold) in r.traces.iter().zip(&reference) {
            let m = tol.compare(&trace.values, gold).unwrap();
            assert_eq!(m.failures, 0, "{m:?}");
            if trace.name == "v" {
                errors.push(m.max_abs)
            }
        }
    }
    let p = observed_order(errors[0], errors[1], 2.).unwrap();
    println!("Van der Pol errors={errors:?} order={p}");
    assert!((3.8..4.2).contains(&p))
}

#[test]
fn signal_integral_matches_frozen_exact_fraction_reference() {
    fn words(s: &str) -> Vec<f64> {
        s.split_whitespace()
            .map(|x| f64::from_bits(u64::from_str_radix(x, 16).unwrap()))
            .collect()
    }
    let mut failures = Vec::new();
    for line in include_str!("fixtures/signal-integral-fraction-v1.txt").lines() {
        let p: Vec<_> = line.split('|').collect();
        assert_eq!(p.len(), 4);
        let w = Waveforms::new(
            words(p[1]),
            vec![ruat::Trace {
                name: "x".into(),
                unit: "V".into(),
                values: words(p[2]),
            }],
        )
        .unwrap();
        let got = w.signal("x").unwrap().integral();
        let matches = match p[3] {
            "range" => got.as_ref().err().is_some_and(|e| e == "integral overflow"),
            "underflow" => got
                .as_ref()
                .err()
                .is_some_and(|e| e == "integral underflow"),
            bits => got
                .as_ref()
                .is_ok_and(|x| x.to_bits() == u64::from_str_radix(bits, 16).unwrap()),
        };
        if !matches {
            failures.push(format!(
                "{} expected {}, got {:?}",
                p[0],
                p[3],
                got.map(|x| format!("{:016x}", x.to_bits()))
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches: {:?}",
        failures.len(),
        failures
    );
}

#[test]
fn signal_integral_preserves_the_legacy_range_guard_and_exact_prefix_bounds() {
    let integral = |time: Vec<f64>, values: Vec<f64>| {
        Waveforms::new(
            time,
            vec![ruat::Trace {
                name: "x".into(),
                unit: "V".into(),
                values,
            }],
        )
        .unwrap()
        .signal("x")
        .unwrap()
        .integral()
    };
    let max = f64::MAX;
    // Exact MAX+1 rounds to MAX; the shared data kernel retains that domain.
    assert_eq!(
        integral(vec![-1.0, max], vec![1.0; 2]).unwrap().to_bits(),
        max.to_bits()
    );
    // A legacy intermediate overflow remains a refusal even when the exact
    // value would round to MAX. Do not widen the old admitted range silently.
    assert_eq!(
        integral(
            vec![1.0, f64::from_bits(0x5feffffffc000000)],
            vec![f64::from_bits(0x5ff0000002000000); 2],
        )
        .unwrap_err(),
        "integral overflow"
    );
    // Each tiny time increment separately rounds away in the old accumulator;
    // the exact signed prefix is now checked.
    assert_eq!(
        integral(vec![-1.0, 0.0, 2.0_f64.powi(-54)], vec![max; 3])
            .unwrap()
            .to_bits(),
        max.to_bits()
    );
    assert_eq!(
        integral(
            vec![-1.0, 0.0, 2.0_f64.powi(-54), 2.0_f64.powi(-53)],
            vec![max; 4],
        )
        .unwrap_err(),
        "integral overflow"
    );
    assert_eq!(
        integral(
            vec![0.0, 1.0, 2.0, 4.0, 5.0],
            vec![-max, -max, max, max, -max],
        )
        .unwrap_err(),
        "integral overflow"
    );
    // The old Signal API bounded each step, not total covered time.
    assert_eq!(
        integral(vec![-max, 0.0, max], vec![0.0; 3])
            .unwrap()
            .to_bits(),
        0
    );
    for sign in [1.0, -1.0] {
        let tiny = sign * f64::from_bits(1);
        assert_eq!(
            integral(vec![0.0, 1.0], vec![0.0, tiny]).unwrap_err(),
            "integral underflow"
        );
        assert_eq!(
            integral(vec![0.0, 1.0, 2.0], vec![0.0, tiny, 0.0])
                .unwrap()
                .to_bits(),
            tiny.to_bits()
        );
    }
}

#[test]
fn signal_linear_interpolation_matches_frozen_rational_reference() {
    fn word(s: &str) -> f64 {
        f64::from_bits(u64::from_str_radix(s, 16).unwrap())
    }
    let mut failures = Vec::new();
    for line in include_str!("fixtures/signal-interpolation-fraction-v1.txt").lines() {
        let p: Vec<_> = line.split('|').collect();
        assert_eq!(p.len(), 7);
        let w = Waveforms::new(
            vec![word(p[1]), word(p[2])],
            vec![ruat::Trace {
                name: "x".into(),
                unit: "V".into(),
                values: vec![word(p[4]), word(p[5])],
            }],
        )
        .unwrap();
        let got = w.signal("x").unwrap().sample(word(p[3]), Linear);
        let actual = match got {
            Ok(x) => format!("{:016x}", x.to_bits()),
            Err(m) => m,
        };
        let expected = match p[6] {
            "underflow" => "interpolation underflow",
            "overflow" => "interpolation overflow",
            other => other,
        };
        if actual != expected {
            failures.push(format!("{} expected {expected}, found {actual}", p[0]));
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches: {:?}",
        failures.len(),
        failures
    );
}

#[test]
fn signal_linear_interpolation_preserves_signed_ties_range_and_batch_contract() {
    let max = f64::MAX;
    let tiny = f64::from_bits(1);
    let wave = |a, b, u, v| {
        Waveforms::new(
            vec![a, b],
            vec![ruat::Trace {
                name: "x".into(),
                unit: "V".into(),
                values: vec![u, v],
            }],
        )
        .unwrap()
    };
    let cases = [
        (
            -2f64.powi(54),
            1.,
            2f64.powi(54),
            1.,
            -1.,
            0xbc90000000000000,
        ),
        (
            -2f64.powi(54),
            0.,
            1.,
            2f64.powi(54),
            0.,
            0x3ff0000000000000,
        ),
        (0., tiny, max, 0., max, 1),
        (0., 1., 2., 0., 3. * tiny, 2),
        (0., 1., 2., 0., 5. * tiny, 2),
        (0., 1., 2., 0., -3. * tiny, 0x8000000000000002),
        (
            0.,
            1.,
            2.,
            f64::from_bits(0x3fffffffffffffff),
            2.,
            0x4000000000000000,
        ),
        (
            0.,
            1.,
            2.,
            f64::from_bits(0x000fffffffffffff),
            f64::MIN_POSITIVE,
            0x0010000000000000,
        ),
        (0., 1f64.next_up(), 2., 0., tiny, 1),
        (-max / 2., 0., max / 2., max, max, max.to_bits()),
        (0., 1., 3., 0., 1., 0x3fd5555555555555),
    ];
    for (a, t, b, u, v, want) in cases {
        assert_eq!(
            wave(a, b, u, v)
                .signal("x")
                .unwrap()
                .sample(t, Linear)
                .unwrap()
                .to_bits(),
            want
        );
    }
    for s in [tiny, -tiny] {
        let w = wave(0., 2., 0., s);
        let v = w.signal("x").unwrap();
        for t in [1., 1f64.next_down()] {
            assert_eq!(v.sample(t, Linear).unwrap_err(), "interpolation underflow");
        }
        assert_eq!(
            v.resample(&[0., 1., 2.], Linear).unwrap_err(),
            "interpolation underflow"
        );
        assert_eq!(v.sample(1., Hold).unwrap().to_bits(), 0);
        assert_eq!(v.sample(2., Linear).unwrap().to_bits(), s.to_bits());
    }
    let w = wave(0., 2., -0., -0.);
    let v = w.signal("x").unwrap();
    assert_eq!(v.sample(1., Linear).unwrap().to_bits(), 1 << 63);
    assert_eq!(v.sample(1., Hold).unwrap().to_bits(), 1 << 63);
    assert_eq!(v.sample(0., Linear).unwrap().to_bits(), 1 << 63);
    assert!(v.sample(f64::NAN, Linear).is_err());
    assert!(v.sample(-1., Linear).is_err());
    assert!(v.resample(&[1., 1.], Linear).is_err());
}

#[test]
fn signal_linear_interpolation_exact_64_and_65_bit_divisors() {
    let tiny = f64::from_bits(1);
    for n in [63, 64] {
        let end = 2f64.powi(n);
        for sign in [1., -1.] {
            let wave = Waveforms::new(
                vec![-1., end],
                vec![ruat::Trace {
                    name: "x".into(),
                    unit: "V".into(),
                    values: vec![-sign * tiny, sign * end * tiny],
                }],
            )
            .unwrap();
            let v = wave.signal("x").unwrap();
            for (t, want) in [
                (0., Some(0)),
                (0.5, None),
                (0.5f64.next_down(), None),
                (0.5f64.next_up(), Some(1)),
                (1.5, Some(2)),
                (2.5, Some(2)),
            ] {
                let got = v.sample(t, Linear);
                if let Some(bits) = want {
                    assert_eq!(
                        got.unwrap().to_bits(),
                        bits | if bits != 0 && sign < 0. { 1 << 63 } else { 0 }
                    );
                } else {
                    assert_eq!(got.unwrap_err(), "interpolation underflow");
                }
            }
            let wave = Waveforms::new(
                vec![-1., end],
                vec![ruat::Trace {
                    name: "x".into(),
                    unit: "V".into(),
                    values: vec![-sign, sign * end],
                }],
            )
            .unwrap();
            let v = wave.signal("x").unwrap();
            for t in [0., 0.5, 0.5f64.next_up(), 0.5f64.next_down(), 1.5, 2.5] {
                let expected = if t == 0. { 0. } else { sign * t };
                assert_eq!(v.sample(t, Linear).unwrap().to_bits(), expected.to_bits());
            }
        }
    }
}

#[test]
fn signal_linear_interpolation_exact_128_and_129_bit_duration() {
    let tiny = f64::from_bits(1);
    for n in [127, 128] {
        let end = 2f64.powi(n);
        let w = Waveforms::new(
            vec![-1., end],
            vec![ruat::Trace {
                name: "x".into(),
                unit: "V".into(),
                values: vec![-tiny, end * tiny],
            }],
        )
        .unwrap();
        let s = w.signal("x").unwrap();
        assert_eq!(s.sample(1., Linear).unwrap().to_bits(), 1);
        assert_eq!(
            s.sample(0.5, Linear).unwrap_err(),
            "interpolation underflow"
        );
    }
}
