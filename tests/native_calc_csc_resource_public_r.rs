//! Independent actual primary CSC source/SpMV receipts and budget/alias boundaries.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        CalcDiagnostic, NativeOutputFormatV1, calc_native_inputs_json,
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
            "ruat-n7a1-r-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
const PTR: [u64; 5] = [0, 2, 2, 3, 5];
const ROW: [u64; 5] = [0, 2, 1, 0, 2];
const VAL: [f64; 5] = [2., -1., 3., 4., 0.5];
fn csc(p: &Path, ptr: &[u64], row: &[u64], val: &[f64]) {
    let mut b = b"NVCSC001".to_vec();
    for x in [3, 4, 5]
        .into_iter()
        .chain(ptr.iter().copied())
        .chain(row.iter().copied())
        .chain(val.iter().map(|v| v.to_bits()))
    {
        b.extend(x.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn dense(p: &Path) {
    let mut b = b"NVDENSE1".to_vec();
    for x in [4u64, 1]
        .into_iter()
        .chain([1.0f64, 2., -1., 4.].map(f64::to_bits))
    {
        b.extend(x.to_le_bytes());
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
// Exercise the exact typed public error, without an extra allocation.
#[allow(clippy::result_large_err)]
fn call(source: &str, a: &Path, b: &Path, l: ResourceLimitsV1) -> Result<String, CalcDiagnostic> {
    calc_native_inputs_json(source, Some("y"), &[("A", a), ("b", b)], None, l, &NO)
}
fn value(s: &str, k: &str) -> u128 {
    let t = s
        .split_once(&format!("\"{k}\":"))
        .unwrap_or_else(|| panic!("missing {k}: {s}"))
        .1;
    let n = t.bytes().take_while(u8::is_ascii_digit).count();
    t[..n].parse().unwrap()
}
fn words(s: &str) -> Vec<u64> {
    s.split_once("\"bits\":[")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(|w| u64::from_str_radix(w.trim_matches('"'), 16).unwrap())
        .collect()
}
fn exact(s: &str, owners: u128, alloc: u128, peak: u128, work: u128, payload: u128, calls: u128) {
    for (k, v) in [
        ("input_owners", owners),
        ("accepted_allocations", alloc),
        ("resident_peak_bytes", peak),
        ("work_spent", work),
        ("payload_spent", payload),
        ("spmv_calls", calls),
        ("spmv_work", 51 * calls),
    ] {
        assert_eq!(value(s, k), v, "{k}");
    }
    assert!(s.contains("\"plan\":\"native-csc-v1\""));
    assert_eq!(words(s), [18.0f64, -3., 1.].map(f64::to_bits));
}
#[test]
fn n7a1_r_exact_public_caps_and_receipt() {
    let d = Dir::new();
    let (a, b) = (d.path("A"), d.path("b"));
    csc(&a, &PTR, &ROW, &VAL);
    dense(&b);
    let l = limits(176, 135, 152);
    let s = call("y=spmv(A,b);", &a, &b, l).unwrap();
    exact(&s, 4, 5, 176, 135, 152, 1);
    assert!(s.contains("\"names\":[\"A\"]"));
    assert!(s.contains("\"shape\":[3,4],\"nnz\":5"));
    assert!(
        s.contains("\"capacity_bytes\":[40,40,40],\"validation_calls\":1,\"validation_work\":34")
    );
    for (bad, code) in [
        (limits(175, 135, 152), "R_NATIVE_RESIDENT_LIMIT"),
        (limits(176, 134, 152), "R_NATIVE_WORK_LIMIT"),
        (limits(176, 135, 151), "R_NATIVE_PAYLOAD_LIMIT"),
    ] {
        let e = call("y=spmv(A,b);", &a, &b, bad).unwrap_err();
        assert_eq!((e.code, e.stage, e.kernels_started), (code, "admission", 0));
    }
    let metadata = value(&s, "effective_metadata_bytes") as u64;
    let good = calc_native_inputs_with_format_and_metadata_json(
        "y=spmv(A,b);",
        Some("y"),
        &[("A", &a), ("b", &b)],
        None,
        NativeOutputFormatV1::NvDense1,
        l,
        metadata,
        &NO,
    )
    .unwrap();
    exact(&good, 4, 5, 176, 135, 152, 1);
    let e = calc_native_inputs_with_format_and_metadata_json(
        "y=spmv(A,b);",
        Some("y"),
        &[("A", &a), ("b", &b)],
        None,
        NativeOutputFormatV1::NvDense1,
        l,
        metadata - 1,
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
}
#[test]
fn n7a1_r_same_path_alias_triplet_and_distinct_equal_bytes() {
    let d = Dir::new();
    let (a, b, a2) = (d.path("A"), d.path("b"), d.path("A2"));
    csc(&a, &PTR, &ROW, &VAL);
    csc(&a2, &PTR, &ROW, &VAL);
    dense(&b);
    let code = "Alias=A;x=spmv(Alias,b);y=spmv(B,b);";
    for (other, own, alloc, peak, w, p, src) in
        [(&a, 4, 6, 200, 186, 152, 1), (&a2, 7, 9, 320, 255, 272, 2)]
    {
        let s = calc_native_inputs_json(
            code,
            Some("y"),
            &[("B", other), ("b", &b), ("A", &a)],
            None,
            limits(peak as u64, w, p as u64),
            &NO,
        )
        .unwrap();
        exact(&s, own, alloc, peak, w, p, 2);
        assert_eq!(s.matches("\"validation_work\":34").count(), src);
        assert_eq!(s.matches("\"validation_calls\":1").count(), src);
        let ids = s
            .split("\"owner_ids\":[")
            .skip(1)
            .map(|p| p.split_once(']').unwrap().0.to_string())
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), src);
        for id in &ids {
            assert_eq!(id.matches("\"generation\":").count(), 3);
        }
        if src == 1 {
            assert!(s.contains("\"names\":[\"A\",\"B\"]"));
        } else {
            assert!(s.contains("\"names\":[\"A\"]"));
            assert!(s.contains("\"names\":[\"B\"]"));
            assert_ne!(ids[0], ids[1]);
        }
    }
}
#[test]
fn n7a1_r_actual_malformed_typed_source_and_nonfinite() {
    let d = Dir::new();
    let (a, b) = (d.path("A"), d.path("b"));
    dense(&b);
    let l = limits(1024, 1000, 1024);
    for (ptr, row, val, operand, code, raw) in [
        ([1, 2, 2, 3, 5], ROW, VAL, "pointer", "pointer_start", 1),
        (PTR, [0, 0, 1, 0, 2], VAL, "row_index", "row_order", 0),
        (PTR, [0, 3, 1, 0, 2], VAL, "row_index", "row_range", 3),
        (
            PTR,
            ROW,
            [2., -1., 3., 4., -0.0],
            "values",
            "explicit_zero",
            (-0.0f64).to_bits(),
        ),
    ] {
        csc(&a, &ptr, &row, &val);
        let e = call("y=spmv(A,b);", &a, &b, l).unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.kernels_started),
            ("R_NATIVE_CSC_INPUT", "input", 0)
        );
        let j = e.json();
        assert!(j.contains(&format!("\"operand\":\"{operand}\"")));
        assert!(j.contains(&format!("\"code\":\"{code}\"")));
        assert!(j.contains(&format!("\"raw_bits\":\"{raw:016x}\"")));
    }
    csc(&a, &PTR, &ROW, &[2., -1., f64::INFINITY, 4., 0.5]);
    let e = call("y=spmv(A,b);", &a, &b, l).unwrap_err();
    assert_eq!(
        (e.code, e.input_offset, e.element_index, e.raw_bits),
        (
            "R_NATIVE_NONFINITE",
            Some(128),
            Some(2),
            Some(f64::INFINITY.to_bits())
        )
    );
    for suffix in [false, true] {
        csc(&a, &PTR, &ROW, &VAL);
        let mut raw = std::fs::read(&a).unwrap();
        if suffix {
            raw.push(0)
        } else {
            raw.pop();
        }
        std::fs::write(&a, raw).unwrap();
        let e = call("y=spmv(A,b);", &a, &b, l).unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_FILE_FORMAT", 0));
    }
}
#[test]
fn n7a1_r_dense_old_receipt_and_exact_caps_unchanged() {
    let d = Dir::new();
    let b = d.path("b");
    dense(&b);
    let s = calc_native_inputs_json(
        "y=scale_f64(b,-2);",
        Some("y"),
        &[("b", &b)],
        None,
        limits(64, 32, 32),
        &NO,
    )
    .unwrap();
    assert!(s.contains("\"plan\":\"native-dense-v1\""));
    assert!(!s.contains("\"csc_sources\""));
    assert!(!s.contains("\"spmv_calls\""));
    assert!(!s.contains("\"spmv_work\""));
    for (k, v) in [
        ("input_owners", 1),
        ("accepted_allocations", 2),
        ("resident_peak_bytes", 64),
        ("work_spent", 32),
        ("payload_spent", 32),
    ] {
        assert_eq!(value(&s, k), v);
    }
    assert_eq!(words(&s), [-2.0f64, -4., 2., -8.].map(f64::to_bits));
}
