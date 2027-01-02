//! Independent actual native FFT physical ownership/admission tariff.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        CalcDiagnostic, NativeOutputFormatV1, NativePresentationLimitsV1,
        calc_native_inputs_presented_json, calc_native_inputs_with_format_and_metadata_json,
    },
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e2-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn p(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn file(p: &Path, n: u64, c: bool, axes: &[u64]) {
    let mut b = if c {
        b"NVCOMPL1".to_vec()
    } else {
        b"NVARRAY1".to_vec()
    };
    b.push(axes.len() as u8);
    b.extend([0; 7]);
    for &a in axes {
        b.extend(a.to_le_bytes())
    }
    for plane in 0..if c { 2 } else { 1 } {
        for i in 0..n {
            let x = if i == 0 {
                if plane == 0 { 1f64 } else { 2f64 }
            } else {
                0f64
            };
            b.extend(x.to_bits().to_le_bytes());
        }
    }
    std::fs::write(p, b).unwrap();
}
fn lim(r: u64, w: u128, p: u64, d: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: d,
        workers: 1,
    }
}
fn f(s: &str, k: &str) -> u128 {
    let t = s
        .split_once(&format!("\"{k}\":"))
        .unwrap_or_else(|| panic!("missing {k}: {s}"))
        .1;
    t[..t.bytes().take_while(u8::is_ascii_digit).count()]
        .parse()
        .unwrap()
}
fn bits(s: &str, k: &str) -> Vec<u64> {
    s.split_once(&format!("\"{k}\":["))
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| u64::from_str_radix(s.trim_matches('"'), 16).unwrap())
        .collect()
}
#[allow(clippy::result_large_err)] // Exercise the existing public by-value diagnostic.
fn run(
    src: &str,
    sel: &str,
    i: &[(&str, &Path)],
    o: Option<&Path>,
    fmt: NativeOutputFormatV1,
    l: ResourceLimitsV1,
    m: u64,
) -> Result<String, CalcDiagnostic> {
    calc_native_inputs_with_format_and_metadata_json(src, Some(sel), i, o, fmt, l, m, &NO)
}
#[test]
fn n7e2_r_actual_fft_512_distinct_real_same_owner_exact_work_and_caps() {
    let d = Dir::new();
    let real = d.p("real.array");
    let complex = d.p("complex.array");
    file(&real, 512, false, &[512, 1]);
    file(&complex, 512, true, &[512, 1]);
    for (code, path, r, w, p, owners, imag) in [
        ("F=fft(A);", &real, 12288, 58364, 4096, 3, 0.),
        ("F=fft(A);", &complex, 16384, 60412, 8192, 4, 2.),
        (
            "C=complex(A,A); F=fft(C);",
            &real,
            12288,
            58876,
            4096,
            3,
            1.,
        ),
        ("F=ifft(A);", &complex, 16384, 64508, 8192, 4, 2. / 512.),
    ] {
        let i = [("A", path.as_path())];
        let l = lim(r, w, p, 0);
        let s = run(
            code,
            "F",
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            16 * 1024 * 1024,
        )
        .unwrap();
        assert!(s.contains("\"plan\":\"native-complex-fft-radix2-v1\""));
        for (k, v) in [
            ("resident_peak_bytes", r as u128),
            ("work_spent", w),
            ("payload_spent", p as u128),
            ("accepted_allocations", owners),
        ] {
            assert_eq!(f(&s, k), v, "{code}/{k}");
        }
        let re = if code.starts_with("F=ifft") {
            1. / 512.
        } else {
            1.
        };
        assert!(
            bits(&s, "real_bits")
                .iter()
                .all(|x| f64::from_bits(*x) == re)
        );
        assert!(
            bits(&s, "imag_bits")
                .iter()
                .all(|x| f64::from_bits(*x) == imag)
        );
        assert_eq!(f(&s, "response_bound_bytes"), 22273);
        let m = f(&s, "effective_metadata_bytes") as u64;
        for (bad, k) in [
            (lim(r - 1, w, p, 0), "R_NATIVE_RESIDENT_LIMIT"),
            (lim(r, w - 1, p, 0), "R_NATIVE_WORK_LIMIT"),
            (lim(r, w, p - 1, 0), "R_NATIVE_PAYLOAD_LIMIT"),
        ] {
            let e = run(code, "F", &i, None, NativeOutputFormatV1::NvDense1, bad, m).unwrap_err();
            assert_eq!((e.code, e.kernels_started), (k, 0));
        }
        let e = run(
            code,
            "F",
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            m - 1,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
        let mut pr = NativePresentationLimitsV1::CLI;
        pr.response_bytes = f(&s, "response_bound_bytes") as usize - 1;
        let e = calc_native_inputs_presented_json(
            code,
            Some("F"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            m,
            pr,
            &NO,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R5_RESPONSE_RESOURCE", 0));
        pr.response_bytes += 1;
        pr.max_components = 1023;
        assert_eq!(
            calc_native_inputs_presented_json(
                code,
                Some("F"),
                &i,
                None,
                NativeOutputFormatV1::NvDense1,
                l,
                m,
                pr,
                &NO
            )
            .unwrap_err()
            .code,
            "R5_RESPONSE_RESOURCE"
        );
        pr.max_components = 1024;
        assert_eq!(
            calc_native_inputs_presented_json(
                code,
                Some("F"),
                &i,
                None,
                NativeOutputFormatV1::NvDense1,
                l,
                m,
                pr,
                &NO
            )
            .unwrap(),
            s
        );
    }
}
#[test]
fn n7e2_r_actual_fft_binary_output_and_shape_length_refusal() {
    let d = Dir::new();
    let a = d.p("complex.array");
    file(&a, 512, true, &[1, 512]);
    let out = d.p("out.complex");
    let i = [("A", a.as_path())];
    let l = lim(16384, 62464, 16416, 8224);
    let s = run(
        "F=fft(A); X=real(F); Y=imag(F);",
        "F",
        &i,
        Some(&out),
        NativeOutputFormatV1::NvCompl1,
        l,
        16 * 1024 * 1024,
    )
    .unwrap();
    assert_eq!(
        (
            f(&s, "resident_peak_bytes"),
            f(&s, "work_spent"),
            f(&s, "payload_spent"),
            f(&s, "disk_reserved_bytes")
        ),
        (16384, 62464, 16416, 8224)
    );
    assert_eq!(f(&s, "response_bound_bytes"), 3840);
    let raw = std::fs::read(&out).unwrap();
    assert_eq!(raw.len(), 8224);
    assert_eq!(&raw[..8], b"NVCOMPL1");
    assert_eq!(&raw[16..24], &1u64.to_le_bytes());
    assert_eq!(&raw[24..32], &512u64.to_le_bytes());
    let (words, remainder) = raw[32..].as_chunks::<8>();
    assert!(remainder.is_empty());
    for (i, w) in words.iter().enumerate() {
        assert_eq!(
            f64::from_bits(u64::from_le_bytes(*w)),
            if i < 512 { 1. } else { 2. }
        );
    }
    let bad = d.p("bad.array");
    for (n, axes, k) in [
        (6, vec![6, 1], "R_NATIVE_FFT_LENGTH"),
        (4, vec![2, 2], "R_NATIVE_FFT_SHAPE"),
        (4, vec![1, 1, 4], "R_NATIVE_FFT_SHAPE"),
    ] {
        file(&bad, n, true, &axes);
        let e = run(
            "F=fft(A);",
            "F",
            &[("A", bad.as_path())],
            None,
            NativeOutputFormatV1::NvDense1,
            lim(100000, 100000, 100000, 0),
            16 * 1024 * 1024,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), (k, 0));
    }
}
