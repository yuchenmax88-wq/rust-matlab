//! Frozen independent synthetic reference. Native test only; no Python,
//! network, third-party simulator, or external fixtures at test runtime.
use ruat::physics::Physics;

const CASE: &str = include_str!("../validation/fixtures/g2_mixed_m1/case.physics");
const REFERENCE: &str = include_str!("../validation/fixtures/g2_mixed_m1/reference.csv");
const LABELS: [&str; 6] = ["L", "Rs", "C", "D", "R", "F"];
const ENDS: [(&str, &str); 6] = [
    ("X", "G"),
    ("X", "G"),
    ("Y", "G"),
    ("Y", "G"),
    ("X", "Y"),
    ("X", "G"),
];
type Sample = [f64; 13];

fn finite(s: &str) -> f64 {
    let v = s.parse::<f64>().unwrap();
    assert!(v.is_finite());
    v
}
fn reference() -> Vec<Sample> {
    let mut lines = REFERENCE.lines();
    assert_eq!(
        lines.next().unwrap(),
        "time_s,L_V,Rs_V,C_V,D_V,R_V,F_V,L_A,Rs_A,C_A,D_A,R_A,F_A",
    );
    let out: Vec<Sample> = lines
        .map(|l| {
            l.split(',')
                .map(finite)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect();
    assert_eq!(out.len(), 2001);
    for (k, row) in out.iter().enumerate() {
        assert_eq!(row[0], k as f64 / 2_000_000.);
    }
    out
}

fn sample(n: usize, reverse: bool) -> Vec<Sample> {
    let dt = match n {
        500 => "2e-6",
        1000 => "1e-6",
        2000 => "5e-7",
        _ => unreachable!(),
    };
    let mut lines = CASE.lines();
    let mut header: Vec<_> = lines.by_ref().take(5).map(str::to_owned).collect();
    header[1] = format!("time {dt} s 0.001 s");
    let mut branches: Vec<_> = lines.map(str::to_owned).collect();
    if reverse {
        branches.reverse();
    }
    header.extend(branches);
    let model = Physics::parse(&header.join("\n")).unwrap();
    let run = model.simulate().unwrap();
    assert!(run.json().contains("\"status\":\"unchecked\""));
    assert_eq!(run.waves.time().len(), n + 1);
    let data = run.audit_csv();
    assert_eq!(
        data.lines().next().unwrap(),
        "time_s,kind,label,a,b,c,voltage_V,voltage_b_V,current_a_A,current_b_A,current_c_A,power_absorbed_W"
    );
    let mut rows = vec![[0.; 13]; n + 1];
    let mut counts = [0; 6];
    let mut recorded_time: Vec<Option<u64>> = vec![None; n + 1];
    for line in data.lines().skip(1) {
        let r: Vec<_> = line.split(',').collect();
        assert_eq!(r.len(), 12);
        if r[1] != "branch" {
            continue;
        }
        let j = LABELS.iter().position(|&l| l == r[2]).unwrap();
        assert_eq!((r[3], r[4]), ENDS[j]);
        let k = counts[j];
        let t = finite(r[0]);
        assert!(t >= 0.);
        let nominal = k as f64 / (1000 * n) as f64;
        assert!(t.to_bits().abs_diff(nominal.to_bits()) <= 8);
        if let Some(previous) = recorded_time[k] {
            assert_eq!(previous, t.to_bits());
        } else {
            recorded_time[k] = Some(t.to_bits());
            rows[k][0] = t;
        }
        let v = finite(r[6]);
        let i = finite(r[8]);
        let power = finite(r[11]);
        assert!((v * i - power).abs() <= 2e-12);
        rows[k][j + 1] = v;
        rows[k][j + 7] = i;
        counts[j] += 1;
    }
    assert_eq!(counts, [n + 1; 6]);
    rows
}

fn screen(row: &Sample, expected: &Sample) -> bool {
    (1..13).all(|j| {
        let abs_budget = if j < 7 { 0.00015 } else { 0.00002 };
        (row[j] - expected[j]).abs() <= abs_budget + 0.002 * expected[j].abs()
    })
}

#[test]
fn mixed_m1_frozen_scipy_waveform_conservation_and_convergence() {
    let expected = reference();
    assert!(expected.iter().any(|r| r[4] < -0.08));
    assert!(expected.iter().any(|r| r[10] > 0.005));
    assert!(expected.iter().any(|r| r[12] < 0.) && expected.iter().any(|r| r[12] > 0.));
    let mut prev: Option<[[f64; 2]; 2]> = None;
    for n in [500, 1000, 2000] {
        let all = [sample(n, false), sample(n, true)];
        let mut errors = [[0_f64; 2]; 2];
        for (order, rows) in all.iter().enumerate() {
            let mut integrated = 0.;
            let mut last_p = 0.;
            for (k, row) in rows.iter().enumerate() {
                let reference = &expected[k * (2000 / n)];
                assert!(row[0].to_bits().abs_diff(reference[0].to_bits()) <= 8);
                if n == 2000 {
                    assert!(screen(row, reference), "order {order}, sample {k}");
                }
                errors[order][0] = errors[order][0].max((row[3] - reference[3]).abs());
                errors[order][1] = errors[order][1].max((row[7] - reference[7]).abs());
                let [il, irs, ic, id, ir, iff] = <[f64; 6]>::try_from(&row[7..]).unwrap();
                for kcl in [
                    il + irs + ir + iff,
                    ic + id - ir,
                    -(il + irs + ic + id + iff),
                ] {
                    assert!(kcl.abs() <= 2e-11);
                }
                let e = 0.5e-5 * row[3] * row[3] + 0.5e-3 * il * il;
                let p = 3. * ir * ir + 1000. * irs * irs + row[4] * id + row[6] * iff;
                if k != 0 {
                    integrated += (p + last_p) * 0.5 / (1000 * n) as f64;
                }
                last_p = p;
                let e0 = 0.5e-5 * 0.6 * 0.6 + 0.5e-3 * 0.02 * 0.02;
                if n == 2000 {
                    assert!((e - e0 + integrated).abs() <= 5e-10 + 0.003 * e0);
                }
            }
            if let Some(prior) = prev {
                for j in 0..2 {
                    assert!(
                        prior[order][j] >= 2.4 * errors[order][j]
                            || (prior[order][j] < 1e-12 && errors[order][j] < 1e-12)
                    );
                }
            }
        }
        for (a, b) in all[0].iter().zip(&all[1]) {
            for j in 1..13 {
                assert!((a[j] - b[j]).abs() <= if j < 7 { 1e-11 } else { 1e-12 });
            }
        }
        prev = Some(errors);
    }
}

#[test]
fn m1_checker_rejects_mid_sample_error_and_bad_unit() {
    let expected = reference();
    let mut wrong = expected[1000];
    wrong[8] += 0.001;
    assert!(!screen(&wrong, &expected[1000]));
    let wrong = CASE.replace("0.005 S", "0.005 V");
    assert!(Physics::parse(&wrong).and_then(|p| p.simulate()).is_err());
}
