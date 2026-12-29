//! P2 actual production-linked benchmark; C2 frozen comparator only.
#![allow(dead_code, unexpected_cfgs)]
#[path = "native_gemm_p2_core/c2.rs"]
mod c2;
use ruat::runtime_experimental::{
    FastGemmBackendV1 as Backend, GemmExecutionProfileV2 as Profile, native_gemm_p2_core_bench,
};
use std::{fs, hint::black_box, path::Path, time::Instant};
#[derive(Default)]
struct Probe {
    before: u64,
    after: u64,
    terms: u128,
}
impl c2::Monitor for Probe {
    type Error = ();
    #[inline]
    fn before(&mut self, s: c2::GemmCoreSpanV1) -> Result<(), ()> {
        self.before += 1;
        self.terms += s.elements as u128;
        Ok(())
    }
    #[inline]
    fn after(&mut self, _: c2::GemmCoreSpanV1) {
        self.after += 1;
    }
}
fn old<T>(r: Result<T, c2::Error<()>>) -> T {
    match r {
        Ok(v) => v,
        Err(c2::Error::Kernel(e)) => panic!("C2 kernel {e:?}"),
        Err(c2::Error::Meter(())) => panic!("C2 meter"),
    }
}
fn baseline(
    m: usize,
    k: usize,
    n: usize,
    a: &[f64],
    b: &[f64],
) -> (Vec<f64>, u128, u128, u64, u64, u128) {
    let mut meter = Probe::default();
    let mut out = Vec::with_capacity(m.checked_mul(n).unwrap());
    let start = Instant::now();
    let p = c2::GemmCorePlanV1::new(m, k, n).unwrap();
    old(c2::scan_inputs(p, black_box(a), black_box(b), &mut meter));
    old(c2::initialize(p, &mut out, &mut meter));
    let t = Instant::now();
    old(c2::multiply_into(p, a, b, &mut out, &mut meter));
    let math = t.elapsed().as_nanos();
    old(c2::finalize(p, &mut out, &mut meter));
    let whole = start.elapsed().as_nanos();
    black_box(&out);
    assert_eq!(meter.before, meter.after);
    (out, math, whole, meter.before, meter.after, meter.terms)
}
fn read(path: &str) -> Vec<f64> {
    let b = fs::read(path).unwrap();
    let (words, remainder) = b.as_chunks::<8>();
    assert!(remainder.is_empty());
    words.iter().map(|x| f64::from_le_bytes(*x)).collect()
}
fn write(path: &Path, x: &[f64]) {
    use std::io::{BufWriter, Write};
    let mut f = BufWriter::new(fs::File::create(path).unwrap());
    for v in x {
        f.write_all(&v.to_le_bytes()).unwrap();
    }
    f.flush().unwrap();
}
#[derive(Clone, Copy, Debug)]
enum Mode {
    C2,
    Current,
    ScalarFma,
    V3,
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert_eq!(a.len(), 7, "M K N a.raw b.raw output-dir");
    let (m, k, n) = (
        a[1].parse().unwrap(),
        a[2].parse().unwrap(),
        a[3].parse().unwrap(),
    );
    let x = read(&a[4]);
    let y = read(&a[5]);
    let dir = Path::new(&a[6]);
    assert!(dir.is_dir());
    let modes = [Mode::C2, Mode::Current, Mode::ScalarFma, Mode::V3];
    for trial in 0..7 {
        for idx in 0..4 {
            let mode = modes[if trial % 2 == 0 { idx } else { 3 - idx }];
            let (out, math, whole, before, after, paid, actual) = match mode {
                Mode::C2 => {
                    let (o, t, w, b, a, p) = baseline(m, k, n, &x, &y);
                    (o, t, w, b, a, p, "c2-ordinary")
                }
                _ => {
                    let profile = match mode {
                        Mode::Current => Profile::OrdinaryF64V1,
                        Mode::ScalarFma => Profile::OrdinaryFastFmaV1 {
                            backend: Backend::ScalarFma,
                        },
                        Mode::V3 => Profile::OrdinaryFastFmaV1 {
                            backend: Backend::X86V3Fma,
                        },
                        Mode::C2 => unreachable!(),
                    };
                    let r = native_gemm_p2_core_bench(m, k, n, &x, &y, profile)
                        .expect("actual core execution");
                    let actual = r.actual.label();
                    assert_eq!(
                        actual,
                        match mode {
                            Mode::Current => "ordinary-nonfused",
                            Mode::ScalarFma => "scalar-fma",
                            Mode::V3 => "x86-v3-fma",
                            Mode::C2 => unreachable!(),
                        }
                    );
                    (
                        r.output,
                        r.math_ns,
                        r.whole_ns,
                        r.before,
                        r.after,
                        r.paid_terms,
                        actual,
                    )
                }
            };
            assert_eq!(before, after);
            assert!(out.iter().all(|v| v.is_finite()));
            if trial >= 2 {
                write(&dir.join(format!("{}-{:?}.raw", trial - 2, mode)), &out);
                println!(
                    "{{\"pair\":{},\"mode\":\"{:?}\",\"actual\":\"{}\",\"math_ns\":{},\"whole_ns\":{},\"before\":{},\"after\":{},\"paid_terms\":{},\"output_words\":{}}}",
                    trial - 2,
                    mode,
                    actual,
                    math,
                    whole,
                    before,
                    after,
                    paid,
                    out.len()
                );
            }
        }
    }
}
