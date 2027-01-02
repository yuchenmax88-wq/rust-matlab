//! Independent actual complex resource quote, logical words vs physical ownership.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        NativeOutputFormatV1, NativePresentationLimitsV1, calc_native_inputs_presented_json,
        calc_native_inputs_with_format_and_metadata_json,
    },
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const CODE: &str = "C=complex(A,B); D=C; X=real(D); Y=imag(C); E=complex(X,Y);";
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7e0-r-{}-{}",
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
impl Drop for Dir {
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
fn file(p: &Path, plane: usize) {
    let mut b = b"NVDENSE1".to_vec();
    for w in [257u64, 1]
        .into_iter()
        .chain((0..257).map(|i| words(i)[plane]))
    {
        b.extend(w.to_le_bytes());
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
fn field(s: &str, k: &str) -> u128 {
    let t = s
        .split_once(&format!("\"{k}\":"))
        .unwrap_or_else(|| panic!("missing {k}: {s}"))
        .1;
    let n = t.bytes().take_while(u8::is_ascii_digit).count();
    t[..n].parse().unwrap()
}
fn bits(s: &str, k: &str) -> Vec<u64> {
    s.split_once(&format!("\"{k}\":["))
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(|x| u64::from_str_radix(x.trim_matches('"'), 16).unwrap())
        .collect()
}
#[allow(clippy::result_large_err)] // Exercise the existing by-value public diagnostic.
fn run(
    code: &str,
    sel: &str,
    i: &[(&str, &Path)],
    out: Option<&Path>,
    format: NativeOutputFormatV1,
    l: ResourceLimitsV1,
    m: u64,
) -> Result<String, ruat::runtime_experimental::CalcDiagnostic> {
    calc_native_inputs_with_format_and_metadata_json(code, Some(sel), i, out, format, l, m, &NO)
}
#[test]
fn n7e0_r_distinct_and_shared_physical_owners_exact_tariff() {
    let d = Dir::new();
    let a = d.p("first.dense");
    let b = d.p("second.dense");
    let eq = d.p("equal-content.dense");
    file(&a, 0);
    file(&b, 1);
    file(&eq, 0);
    for (path, distinct, plane) in [(&b, true, 1), (&eq, true, 0), (&a, false, 0)] {
        let i = [("A", a.as_path()), ("B", path.as_path())];
        let count = if distinct { 2 } else { 1 };
        let r = 2056 * count;
        let w = 771 * count as u128 + 514;
        let l = lim(r, w, r, 0);
        let s = run(
            CODE,
            "E",
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            16 * 1024 * 1024,
        )
        .unwrap();
        assert!(s.contains("\"plan\":\"native-complex-f64-v1\""));
        assert!(s.contains("\"dtype\":\"complex128\""));
        assert_eq!(
            bits(&s, "real_bits"),
            (0..257).map(|i| words(i)[0]).collect::<Vec<_>>()
        );
        assert_eq!(
            bits(&s, "imag_bits"),
            (0..257).map(|i| words(i)[plane]).collect::<Vec<_>>()
        );
        for (k, v) in [
            ("complex_calls", 2),
            ("real_calls", 1),
            ("imag_calls", 1),
            ("resident_peak_bytes", r as u128),
            ("accepted_allocations", count as u128),
            ("work_spent", w),
            ("payload_spent", r as u128),
        ] {
            assert_eq!(field(&s, k), v, "{k}");
        }
        assert_eq!(field(&s, "response_bound_bytes"), 10919);
        let m = field(&s, "effective_metadata_bytes") as u64;
        for (l, k) in [
            (lim(r - 1, w, r, 0), "R_NATIVE_RESIDENT_LIMIT"),
            (lim(r, w - 1, r, 0), "R_NATIVE_WORK_LIMIT"),
            (lim(r, w, r - 1, 0), "R_NATIVE_PAYLOAD_LIMIT"),
        ] {
            let e = run(CODE, "E", &i, None, NativeOutputFormatV1::NvDense1, l, m).unwrap_err();
            assert_eq!((e.code, e.kernels_started), (k, 0));
        }
        let e = run(
            CODE,
            "E",
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            m - 1,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
        let mut p = NativePresentationLimitsV1::CLI;
        p.response_bytes = field(&s, "response_bound_bytes") as usize - 1;
        let e = calc_native_inputs_presented_json(
            CODE,
            Some("E"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            m,
            p,
            &NO,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R5_RESPONSE_RESOURCE", 0));
        p.response_bytes += 1;
        p.max_components = 513;
        assert!(
            calc_native_inputs_presented_json(
                CODE,
                Some("E"),
                &i,
                None,
                NativeOutputFormatV1::NvDense1,
                l,
                m,
                p,
                &NO
            )
            .is_err()
        );
        p.max_components = 514;
        assert_eq!(
            s,
            calc_native_inputs_presented_json(
                CODE,
                Some("E"),
                &i,
                None,
                NativeOutputFormatV1::NvDense1,
                l,
                m,
                p,
                &NO
            )
            .unwrap()
        );
    }
}
#[test]
fn n7e0_r_export_exact_physical_vs_logical_and_one_shorts() {
    let d = Dir::new();
    let a = d.p("first.dense");
    let b = d.p("second.dense");
    file(&a, 0);
    file(&b, 1);
    for (distinct, path) in [(true, &b), (false, &a)] {
        let count = if distinct { 2 } else { 1 };
        let r = 2056 * count;
        let w = 771 * count as u128 + 1546;
        let p = r + 4144;
        let l = lim(r, w, p, 4144);
        let i = [("A", a.as_path()), ("B", path.as_path())];
        let out = d.p(if distinct {
            "distinct.complex"
        } else {
            "shared.complex"
        });
        for (bad, k) in [
            (lim(r - 1, w, p, 4144), "R_NATIVE_RESIDENT_LIMIT"),
            (lim(r, w - 1, p, 4144), "R_NATIVE_WORK_LIMIT"),
            (lim(r, w, p - 1, 4144), "R_NATIVE_PAYLOAD_LIMIT"),
            (lim(r, w, p, 4143), "R_NATIVE_DISK_LIMIT"),
        ] {
            let e = run(
                CODE,
                "E",
                &i,
                Some(&out),
                NativeOutputFormatV1::NvCompl1,
                bad,
                16 * 1024 * 1024,
            )
            .unwrap_err();
            assert_eq!((e.code, e.kernels_started), (k, 0));
            assert!(!out.exists());
        }
        for (sel, fmt) in [
            ("E", NativeOutputFormatV1::NvDense1),
            ("X", NativeOutputFormatV1::NvCompl1),
        ] {
            let e = run(CODE, sel, &i, Some(&out), fmt, l, 16 * 1024 * 1024).unwrap_err();
            assert_eq!((e.code, e.kernels_started), ("R_NATIVE_OUTPUT_FORMAT", 0));
            assert!(!out.exists());
        }
        let s = run(
            CODE,
            "E",
            &i,
            Some(&out),
            NativeOutputFormatV1::NvCompl1,
            l,
            16 * 1024 * 1024,
        )
        .unwrap();
        assert_eq!(field(&s, "response_bound_bytes"), 2176);
        let mut expected = b"NVCOMPL1".to_vec();
        expected.extend([2, 0, 0, 0, 0, 0, 0, 0]);
        for x in [257u64, 1]
            .into_iter()
            .chain((0..257).map(|i| words(i)[0]))
            .chain((0..257).map(|i| words(i)[usize::from(distinct)]))
        {
            expected.extend(x.to_le_bytes());
        }
        assert_eq!(std::fs::read(&out).unwrap(), expected);
        for (k, v) in [
            ("resident_peak_bytes", r as u128),
            ("accepted_allocations", count as u128),
            ("work_spent", w),
            ("payload_spent", p as u128),
            ("disk_reserved_bytes", 4144),
        ] {
            assert_eq!(field(&s, k), v, "{k}");
        }
    }
}
