use ruat::{Matrix, Numeric, Workspace};
fn lane(s: &str) -> Vec<f64> {
    s.split(',')
        .map(|x| f64::from_bits(u64::from_str_radix(x, 16).unwrap()))
        .collect()
}
fn output(w: &Workspace) -> Vec<u64> {
    let a = w.numeric("Y").unwrap();
    a.real()
        .values()
        .iter()
        .zip(a.imaginary().unwrap().values())
        .flat_map(|(r, i)| [r.to_bits(), i.to_bits()])
        .collect()
}
#[test]
fn native_fft_frozen_reference_and_refusal_profile() {
    let mut accepted = 0;
    let mut refused = 0;
    for (case, line) in include_str!("../validation/fft-native/vectors.tsv")
        .lines()
        .enumerate()
    {
        let f = line.split('\t').collect::<Vec<_>>();
        let n = f[0].parse::<usize>().unwrap();
        let a = lane(f[2]);
        let b = lane(f[3]);
        let (r, c) = if case % 2 == 0 { (1, n) } else { (n, 1) };
        let mut w = Workspace::default();
        w.insert_numeric(
            "A",
            Numeric::complex(
                Matrix::new(r, c, a.clone()).unwrap(),
                Matrix::new(r, c, b.clone()).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
        w.eval("keep=17;").unwrap();
        let before = w.encode();
        let res = w.eval(if f[1] == "1" {
            "keep=0;Y=ifft(A);"
        } else {
            "keep=0;Y=fft(A);"
        });
        let analytic = f[4] == "ERR"
            && f[1] == "0"
            && a.iter().all(|&x| x == 1e300)
            && b[0].to_bits() == 1
            && b[1..].iter().all(|&x| x == 0.);
        if f[4] == "ERR" && !analytic {
            assert!(res.is_err(), "case {case}");
            assert_eq!(w.encode(), before);
            refused += 1;
            continue;
        }
        res.unwrap_or_else(|e| panic!("case {case}: {e}"));
        assert_eq!(w.numeric("Y").unwrap().dims(), (r, c));
        let expect = if analytic {
            (0..n)
                .flat_map(|k| {
                    [
                        if k == 0 {
                            (a[0] * n as f64).to_bits()
                        } else {
                            0
                        },
                        1,
                    ]
                })
                .collect()
        } else {
            f[4].split(';')
                .flat_map(lane)
                .map(f64::to_bits)
                .collect::<Vec<_>>()
        };
        assert_eq!(output(&w), expect, "case {case}");
        accepted += 1;
    }
    assert_eq!((accepted, refused), (63, 7));
}
#[test]
fn native_fft_larger_decimal110_holdouts() {
    let mut count = 0;
    let mut bins = 0;
    for line in include_str!("../validation/fft-native/radix2_holdouts.tsv").lines() {
        let f = line.split('\t').collect::<Vec<_>>();
        let n = f[0].parse::<usize>().unwrap();
        let mut w = Workspace::default();
        w.insert_numeric(
            "A",
            Numeric::complex(
                Matrix::new(n, 1, lane(f[2])).unwrap(),
                Matrix::new(n, 1, lane(f[3])).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
        w.eval(if f[1] == "1" {
            "Y=ifft(A);"
        } else {
            "Y=fft(A);"
        })
        .unwrap();
        assert_eq!(w.numeric("Y").unwrap().dims(), (n, 1));
        assert_eq!(
            output(&w),
            lane(f[4]).iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        count += 1;
        bins += n;
    }
    assert_eq!((count, bins), (10, 3968));
}
#[test]
fn native_fft_shape_rollback_budget_shadow_and_serialization() {
    let mut w = Workspace::default();
    w.eval("A=[1 0 0 0];Y=fft(A);Z=ifft(Y);Q=fft(-0);keep=17;")
        .unwrap();
    assert_eq!(
        output(&w),
        vec![
            1f64.to_bits(),
            0,
            1f64.to_bits(),
            0,
            1f64.to_bits(),
            0,
            1f64.to_bits(),
            0
        ]
    );
    assert_eq!(w.numeric("Z").unwrap().real().values(), &[1., 0., 0., 0.]);
    assert!(w.numeric("Z").unwrap().imaginary().is_some());
    assert_eq!(w.numeric("Q").unwrap().real().values()[0].to_bits(), 0);
    assert_eq!(Workspace::parse(&w.encode()).unwrap().encode(), w.encode());
    let before = w.encode();
    for x in [
        "fft([1 2;3 4])",
        "fft([1 2 3])",
        "fft(ones(1,2048))",
        "fft(A,4)",
        "fft()",
        "ifft(A,1)",
        "ifft([5e-324 0])",
    ] {
        assert!(w.eval(&format!("keep=0;Y={x};")).is_err(), "{x}");
        assert_eq!(w.encode(), before);
    }
    assert!(w.eval("keep=0;A=ones(1,1024);Y=fft(A);Z=fft(A);").is_err());
    assert_eq!(w.encode(), before);
    w.eval("fft=[11 12];ifft=[13;14];a=fft(2);b=ifft(2);")
        .unwrap();
    assert_eq!(w.get("a").unwrap().values(), &[12.]);
    assert_eq!(w.get("b").unwrap().values(), &[14.]);
}

#[test]
fn native_fft_cli_exact_and_refusal() {
    use std::{fs, process::Command};
    let dir = std::env::temp_dir().join(format!(
        "ruat-fft-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("ok.m"), "Y=fft(complex([1 2 -3 4],[0 1 2 -1]));").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .current_dir(&dir)
        .args(["calc", "ok.m", "ok"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let w = Workspace::parse(&fs::read_to_string(dir.join("ok/workspace.ruws")).unwrap()).unwrap();
    assert_eq!(
        output(&w),
        [4., 2., 6., 0., -8., 2., 2., -4.].map(f64::to_bits)
    );
    fs::write(dir.join("bad.m"), "a=17;Y=ifft([5e-324 0]);").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ruat"))
        .current_dir(&dir)
        .args(["calc", "bad.m", "bad"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!dir.join("bad/workspace.ruws").exists());
    fs::remove_dir_all(dir).unwrap();
}
