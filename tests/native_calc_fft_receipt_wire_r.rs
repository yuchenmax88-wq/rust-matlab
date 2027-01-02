//! Actual public typed FFT receipt and error wire authentic order/kept prefix.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{CalcDiagnostic, calc_native_inputs_json},
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
static NO: AtomicBool = AtomicBool::new(false);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e2-wire-r-{}-{}",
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
fn file(p: &Path, words: &[f64]) {
    let mut b = b"NVDENSE1".to_vec();
    b.extend((words.len() as u64).to_le_bytes());
    b.extend(1u64.to_le_bytes());
    for w in words {
        b.extend(w.to_bits().to_le_bytes())
    }
    std::fs::write(p, b).unwrap();
}
fn lim(r: u64, w: u128, p: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: 0,
        workers: 1,
    }
}
fn f(s: &str, k: &str) -> u128 {
    let t = s.split_once(&format!("\"{k}\":")).unwrap().1;
    t[..t.bytes().take_while(u8::is_ascii_digit).count()]
        .parse()
        .unwrap()
}
fn ids<'a>(s: &'a str, k: &str) -> Vec<&'a str> {
    s.split_once(&format!("\"{k}\":["))
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split_inclusive('}')
        .map(|x| x.trim_matches(','))
        .filter(|x| !x.is_empty())
        .collect()
}
#[test]
fn n7e2_r_actual_two_fft_receipts_distinct_owners_no_fake_reuse() {
    let d = Dir::new();
    let a = d.p("real.dense");
    file(&a, &[1., 2., 3., 4.]);
    // source one owner, construct diagonal shares it, FFT and IFFT each
    // allocate two real fresh outputs retained in actual SSA, no hidden scratch.
    let s = calc_native_inputs_json(
        "C=complex(A,A); F=fft(C); G=ifft(F); X=real(G); Y=imag(G);",
        Some("G"),
        &[("A", a.as_path())],
        None,
        lim(160, 308, 32),
        &NO,
    )
    .unwrap();
    assert_eq!(f(&s, "accepted_allocations"), 5);
    assert_eq!(f(&s, "resident_peak_bytes"), 160);
    assert_eq!(f(&s, "work_spent"), 308);
    for (k, v) in [
        ("complex_calls", 1),
        ("real_calls", 1),
        ("imag_calls", 1),
        ("fft_calls", 1),
        ("ifft_calls", 1),
    ] {
        assert_eq!(f(&s, k), v);
    }
    let rows = s.split_once("\"fft_operations\":").unwrap().1;
    let (forward, reverse) = rows.split_once("{\"direction\":\"inverse\"").unwrap();
    assert!(forward.contains("\"direction\":\"forward\""));
    assert!(forward.contains("\"input_dtype\":\"complex128\""));
    assert!(reverse.contains("\"input_dtype\":\"complex128\""));
    let src = ids(forward, "source_owner_ids");
    let out = ids(forward, "output_owner_ids");
    let in2 = ids(reverse, "source_owner_ids");
    let out2 = ids(reverse, "output_owner_ids");
    assert_eq!(src.len(), 2);
    assert_eq!(src[0], src[1]);
    assert_eq!(out.len(), 2);
    assert_ne!(out[0], out[1]);
    assert!(!out.contains(&src[0]));
    assert_eq!(in2, out);
    assert_eq!(out2.len(), 2);
    assert_ne!(out2[0], out2[1]);
    assert!(out2.iter().all(|x| !out.contains(x) && !src.contains(x)));
    for (row, w, q) in [(forward, 128, 0), (reverse, 160, 4)] {
        for (k, v) in [
            ("n", 4),
            ("reserved_work", w),
            ("paid_work", w),
            ("copied_pairs", 4),
            ("twiddles", 3),
            ("butterflies", 4),
            ("normalized_pairs", q),
            ("adoption_words", 8),
        ] {
            assert_eq!(f(row, k), v);
        }
    }
}
#[test]
fn n7e2_r_actual_fft_error_wire_no_fake_compile_detail() {
    let d = Dir::new();
    let a = d.p("overflow.dense");
    file(&a, &[f64::MAX, f64::MAX]);
    let e: CalcDiagnostic = calc_native_inputs_json(
        "F=fft(A);",
        Some("F"),
        &[("A", a.as_path())],
        None,
        lim(48, 100, 16),
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.stage), ("R_NATIVE_FFT_NONFINITE", "execute"));
    // Actual typed lower details are the precise failed operation prefix.
    let json = e.json();
    assert!(json.len() <= 2048);
    assert!(json.contains(r#""fft_detail":{"direction":"forward","input_dtype":"f64","n":2,"phase":"butterfly","site":{"stage_length":2,"j":0,"block":0,"offset":0,"plane":0},"cause":"nonfinite","raw_bits":"7ff0000000000000","ledger":null,"counts":{"copied_pairs":2,"twiddles":1,"butterflies":0,"normalized_pairs":0,"adoption_words":0},"paid_work":34}"#));
    let b = d.p("length.dense");
    file(&b, &[1., 2., 3.]);
    let e = calc_native_inputs_json(
        "F=fft(A);",
        Some("F"),
        &[("A", b.as_path())],
        None,
        lim(1000, 1000, 1000),
        &NO,
    )
    .unwrap_err();
    assert_eq!(
        (e.code, e.stage, e.kernels_started),
        ("R_NATIVE_FFT_LENGTH", "compile", 0)
    );
    assert!(!e.json().contains("fft_detail"));
}
