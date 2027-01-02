//! Independent user-facing exact resource and transaction boundaries.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        NativeOutputFormatV1, calc_native_inputs_json,
        calc_native_inputs_with_format_and_metadata_json,
    },
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7a2-public-r-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
    fn fixture(&self) {
        file(
            &self.path("A"),
            b"NVCSC001",
            [2, 2, 4, 0, 2, 4, 0, 1, 0, 1]
                .into_iter()
                .chain([1.0f64, 1., 2., 1.].map(f64::to_bits)),
        );
        for (name, a) in [("b", [3.0f64, 2.]), ("c", [0.0f64, 1.])] {
            file(
                &self.path(name),
                b"NVDENSE1",
                [2, 1].into_iter().chain(a.map(f64::to_bits)),
            );
        }
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn file(p: &Path, tag: &[u8], words: impl IntoIterator<Item = u64>) {
    let mut b = tag.to_vec();
    for w in words {
        b.extend(w.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn limits(resident: u64, work: u128, payload: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: 0,
        workers: 1,
    }
}
const CODE: &str =
    "F=csc_lu(A,4,1,0); G=F; A2=A; x=csc_solve(A2,G,b,1,0); y=csc_solve(A,F,c,1,0); out=x+y;";
fn field(s: &str, k: &str) -> u128 {
    let t = s
        .split_once(&format!("\"{k}\":"))
        .unwrap_or_else(|| panic!("missing {k}: {s}"))
        .1;
    let n = t.bytes().take_while(u8::is_ascii_digit).count();
    t[..n].parse().unwrap()
}
#[test]
fn n7a2_r_actual_public_alias_exact_peak_and_admission_caps() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("A");
    let b = d.path("b");
    let c = d.path("c");
    let inputs = [("A", a.as_path()), ("b", b.as_path()), ("c", c.as_path())];
    for certified in [false, true] {
        let code = if certified {
            CODE.to_string()
        } else {
            CODE.replace("A,4,1,0", "A,4,0,0")
        };
        let s = calc_native_inputs_json(
            &code,
            Some("out"),
            &inputs,
            None,
            limits(480, 100_000, 120),
            &NO,
        )
        .unwrap();
        assert!(s.contains("\"plan\":\"native-csc-lu-v1\""));
        for (k, v) in [
            ("factor_calls", 1),
            ("solve_calls", 2),
            ("input_owners", 5),
            ("accepted_allocations", if certified { 14 } else { 13 }),
            ("resident_peak_bytes", 480),
            ("payload_spent", 120),
        ] {
            assert_eq!(field(&s, k), v, "{k}");
        }
        let paid = s
            .split("\"prepaid\":")
            .skip(1)
            .map(|t| {
                t[..t.bytes().take_while(u8::is_ascii_digit).count()]
                    .parse::<u128>()
                    .unwrap()
            })
            .sum::<u128>();
        assert_eq!(field(&s, "work_spent"), paid + 82); // input 50+12, rank2 add18, present2.
        let ids = s
            .split("\"factor_owner_ids\":")
            .skip(1)
            .map(|t| t.split_once(']').unwrap().0)
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 3);
        assert_eq!(ids[0], ids[1]);
        assert_eq!(ids[0], ids[2]);
        for (l, k) in [
            (limits(479, 100_000, 120), "R_NATIVE_RESIDENT_LIMIT"),
            (limits(480, 100_000, 119), "R_NATIVE_PAYLOAD_LIMIT"),
            (limits(480, 253, 120), "R_NATIVE_WORK_LIMIT"),
        ] {
            let e = calc_native_inputs_json(&code, Some("out"), &inputs, None, l, &NO).unwrap_err();
            assert_eq!((e.code, e.kernels_started), (k, 0));
        }
        let m = field(&s, "effective_metadata_bytes") as u64;
        let e = calc_native_inputs_with_format_and_metadata_json(
            &code,
            Some("out"),
            &inputs,
            None,
            NativeOutputFormatV1::NvDense1,
            limits(480, 100_000, 120),
            m - 1,
            &NO,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
        let s2 = calc_native_inputs_with_format_and_metadata_json(
            &code,
            Some("out"),
            &inputs,
            None,
            NativeOutputFormatV1::NvDense1,
            limits(480, 100_000, 120),
            m,
            &NO,
        )
        .unwrap();
        assert_eq!(field(&s2, "work_spent"), field(&s, "work_spent"));
    }
}
#[test]
fn n7a2_r_actual_late_wrong_source_never_publishes_file() {
    let d = Dir::new();
    d.fixture();
    std::fs::copy(d.path("A"), d.path("B-distinct-source.csc")).unwrap();
    let a = d.path("A");
    let b = d.path("b");
    let c = d.path("c");
    let z = d.path("B-distinct-source.csc");
    let out = d.path("out");
    let inputs = [
        ("A", a.as_path()),
        ("B", z.as_path()),
        ("b", b.as_path()),
        ("c", c.as_path()),
    ];
    let code = "F=csc_lu(A,4,1,0); x=csc_solve(A,F,b,1,0); out=csc_solve(B,F,c,1,0);";
    let mut l = limits(4096, 100_000, 4096);
    l.disk_bytes = 4096;
    let before = std::fs::read_dir(&d.0).unwrap().count();
    let e = calc_native_inputs_json(code, Some("out"), &inputs, Some(&out), l, &NO).unwrap_err();
    let js = e.json();
    for n in [
        "\"operation\":\"solve\"",
        "\"factor_calls\":1",
        "\"solve_calls\":1",
        "\"code\":\"wrong_source\"",
    ] {
        assert!(js.contains(n), "{js}");
    }
    assert!(!out.exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), before);
}
