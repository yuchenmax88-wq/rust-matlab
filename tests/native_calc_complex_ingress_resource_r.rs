//! Independent actual complex input group admission and wire/physical alias accounting.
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
static SEQ: AtomicU64 = AtomicU64::new(0);
struct D(PathBuf);
impl D {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e1-r-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn p(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for D {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn words(i: u64) -> [u64; 2] {
    [
        if i.is_multiple_of(7) { 1 << 63 } else { i },
        if i.is_multiple_of(5) {
            0
        } else {
            (i as f64 - 128.).to_bits()
        },
    ]
}
fn file(p: &Path, bad: Option<u64>) -> Vec<u8> {
    let mut b = b"NVCOMPL1".to_vec();
    b.extend([2, 0, 0, 0, 0, 0, 0, 0]);
    for w in [257u64, 1].into_iter().chain((0..514).map(|i| {
        if Some(i) == bad {
            0x7ff8_0000_0000_0042
        } else {
            words(i % 257)[(i / 257) as usize]
        }
    })) {
        b.extend(w.to_le_bytes())
    }
    std::fs::write(p, &b).unwrap();
    b
}
fn l(r: u64, w: u128, p: u64, d: u64) -> ResourceLimitsV1 {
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
fn n7e1_r_actual_alias_only_no_fake_compute_and_one_shorts() {
    let d = D::new();
    let a = d.p("a.complex");
    let bytes = file(&a, None);
    let i = [("C", a.as_path())];
    let src = "Z=C;";
    let lim = l(4112, 2056, 4112, 0);
    let s = run(
        src,
        "Z",
        &i,
        None,
        NativeOutputFormatV1::NvDense1,
        lim,
        16 * 1024 * 1024,
    )
    .unwrap();
    assert!(s.contains("\"plan\":\"native-complex-f64-v1\""));
    for (k, v) in [
        ("complex_calls", 0),
        ("real_calls", 0),
        ("imag_calls", 0),
        ("kernels_started", 0),
        ("accepted_allocations", 2),
        ("input_owners", 2),
        ("resident_peak_bytes", 4112),
        ("work_spent", 2056),
        ("payload_spent", 4112),
        ("response_bound_bytes", 10919),
    ] {
        assert_eq!(f(&s, k), v, "{k}")
    }
    for plane in 0..2 {
        assert_eq!(
            bits(&s, if plane == 0 { "real_bits" } else { "imag_bits" }),
            (0..257).map(|i| words(i)[plane]).collect::<Vec<_>>()
        )
    }
    let m = f(&s, "effective_metadata_bytes") as u64;
    for (bad, k) in [
        (l(4111, 2056, 4112, 0), "R_NATIVE_RESIDENT_LIMIT"),
        (l(4112, 2055, 4112, 0), "R_NATIVE_WORK_LIMIT"),
        (l(4112, 2056, 4111, 0), "R_NATIVE_PAYLOAD_LIMIT"),
    ] {
        let e = run(src, "Z", &i, None, NativeOutputFormatV1::NvDense1, bad, m).unwrap_err();
        assert_eq!((e.code, e.kernels_started), (k, 0));
    }
    let e = run(
        src,
        "Z",
        &i,
        None,
        NativeOutputFormatV1::NvDense1,
        lim,
        m - 1,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
    let mut p = NativePresentationLimitsV1::CLI;
    p.response_bytes = 10918;
    let e = calc_native_inputs_presented_json(
        src,
        Some("Z"),
        &i,
        None,
        NativeOutputFormatV1::NvDense1,
        lim,
        m,
        p,
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R5_RESPONSE_RESOURCE", 0));
    p.response_bytes = 10919;
    p.max_components = 513;
    assert_eq!(
        calc_native_inputs_presented_json(
            src,
            Some("Z"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            lim,
            m,
            p,
            &NO
        )
        .unwrap_err()
        .code,
        "R5_RESPONSE_RESOURCE"
    );
    p.max_components = 514;
    assert_eq!(
        s,
        calc_native_inputs_presented_json(
            src,
            Some("Z"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            lim,
            m,
            p,
            &NO
        )
        .unwrap()
    );
    let out = d.p("roundtrip.complex");
    let s = run(
        src,
        "Z",
        &i,
        Some(&out),
        NativeOutputFormatV1::NvCompl1,
        l(4112, 3088, 8256, 4144),
        16 * 1024 * 1024,
    )
    .unwrap();
    assert_eq!(std::fs::read(out).unwrap(), bytes);
    for (k, v) in [
        ("work_spent", 3088),
        ("payload_spent", 8256),
        ("disk_reserved_bytes", 4144),
        ("response_bound_bytes", 2176),
        ("accepted_allocations", 2),
        ("complex_calls", 0),
    ] {
        assert_eq!(f(&s, k), v);
    }
}
#[test]
fn n7e1_r_actual_unused_root_same_path_and_equal_file_not_same_owner() {
    let d = D::new();
    let a = d.p("first.complex");
    let b = d.p("equal-content.complex");
    file(&a, None);
    file(&b, None);
    for (path, pairs) in [(&a, 1u64), (&b, 2u64)] {
        let i = [("C", a.as_path()), ("D", path.as_path())];
        let r = 4112 * pairs;
        let w = 1542 * pairs as u128 + 257;
        let s = run(
            "X=real(C);",
            "X",
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            l(r, w, r, 0),
            16 * 1024 * 1024,
        )
        .unwrap();
        for (k, v) in [
            ("complex_calls", 0),
            ("real_calls", 1),
            ("imag_calls", 0),
            ("input_owners", 2 * pairs as u128),
            ("accepted_allocations", 2 * pairs as u128),
            ("resident_peak_bytes", r as u128),
            ("work_spent", w),
            ("payload_spent", r as u128),
        ] {
            assert_eq!(f(&s, k), v);
        }
        assert_eq!(
            bits(&s, "bits"),
            (0..257).map(|i| words(i)[0]).collect::<Vec<_>>()
        );
        assert_eq!(
            run(
                "X=real(C);",
                "X",
                &i,
                None,
                NativeOutputFormatV1::NvDense1,
                l(r - 1, w, r, 0),
                16 * 1024 * 1024
            )
            .unwrap_err()
            .code,
            "R_NATIVE_RESIDENT_LIMIT"
        );
    }
    // genuine recompose and swapped projection order
    let i = [("C", a.as_path())];
    let s = run(
        "X=real(C); Y=imag(C); E=complex(Y,X);",
        "E",
        &i,
        None,
        NativeOutputFormatV1::NvDense1,
        l(4112, 2056, 4112, 0),
        16 * 1024 * 1024,
    )
    .unwrap();
    assert_eq!(
        bits(&s, "real_bits"),
        (0..257).map(|i| words(i)[1]).collect::<Vec<_>>()
    );
    assert_eq!(
        bits(&s, "imag_bits"),
        (0..257).map(|i| words(i)[0]).collect::<Vec<_>>()
    );
    for (k, v) in [
        ("complex_calls", 1),
        ("real_calls", 1),
        ("imag_calls", 1),
        ("accepted_allocations", 2),
    ] {
        assert_eq!(f(&s, k), v);
    }
}
#[test]
fn n7e1_r_actual_global_imag_nonfinite_and_format_mismatch() {
    let d = D::new();
    let a = d.p("bad.complex");
    let out = d.p("never-created.complex");
    file(&a, Some(513));
    let i = [("C", a.as_path())];
    let e = run(
        "Z=C;",
        "Z",
        &i,
        Some(&out),
        NativeOutputFormatV1::NvDense1,
        l(4112, 3088, 8256, 4144),
        16 * 1024 * 1024,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_OUTPUT_FORMAT", 0));
    let e = run(
        "Z=C;",
        "Z",
        &i,
        Some(&out),
        NativeOutputFormatV1::NvCompl1,
        l(4112, 3088, 8256, 4144),
        16 * 1024 * 1024,
    )
    .unwrap_err();
    assert_eq!(
        (
            e.code,
            e.kernels_started,
            e.element_index,
            e.input_offset,
            e.raw_bits
        ),
        (
            "R_NATIVE_NONFINITE",
            0,
            Some(513),
            Some(4136),
            Some(0x7ff8_0000_0000_0042)
        )
    );
    assert!(!out.exists());
}
