//! Independent resource and real legacy A04 comparison. Frozen before N7b1 E.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        NativeOutputFormatV1, calc_native_inputs_json,
        calc_native_inputs_with_format_and_metadata_json,
        host::{Handle, factor_v1 as legacy},
    },
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const A: [f64; 4] = [0., 1., 2., 1.]; // column-major, actual row pivot
const B: [f64; 4] = [2., 2., 4., 1.];
const C: [f64; 4] = [0., 2., -2., 1.];
const CODE: &str =
    "F=dense_lu(A); G=F; A2=A; X=dense_solve(A2,G,B); Y=dense_solve(A,F,C); out=X+Y;";
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7b1-r-{}-{}",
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
        for (name, values) in [("A", A), ("B", B), ("C", C)] {
            file(&self.path(name), values);
        }
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn file(p: &Path, values: [f64; 4]) {
    let mut b = b"NVDENSE1".to_vec();
    for w in [2u64, 2].into_iter().chain(values.map(f64::to_bits)) {
        b.extend(w.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn lim(resident: u64, work: u128, payload: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: 0,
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
fn hex(data: [u8; 32]) -> String {
    data.into_iter().map(|b| format!("{b:02x}")).collect()
}
fn bits(s: &str) -> Vec<u64> {
    s.split_once("\"bits\":[")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(|x| u64::from_str_radix(x.trim_matches('"'), 16).unwrap())
        .collect()
}
macro_rules! fields{
    ($s:expr,$c:expr,$($f:ident),+)=>{ $(assert_eq!(field($s,stringify!($f)),u128::from($c.$f),"{}",stringify!($f));)+ }
}
#[test]
fn n7b1_r_actual_one_factor_two_solves_and_legacy_exact_counts() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("A");
    let b = d.path("B");
    let c = d.path("C");
    let inputs = [("A", a.as_path()), ("B", b.as_path()), ("C", c.as_path())];
    let s =
        calc_native_inputs_json(CODE, Some("out"), &inputs, None, lim(240, 4993, 96), &NO).unwrap();
    assert!(s.contains("\"plan\":\"native-dense-lu-v1\""));
    for (k, v) in [
        ("dense_factor_calls", 1),
        ("dense_solve_calls", 2),
        ("input_owners", 3),
        ("accepted_allocations", 8),
        ("resident_peak_bytes", 240),
        ("work_spent", 4993),
        ("payload_spent", 96),
    ] {
        assert_eq!(field(&s, k), v, "{k}");
    }
    assert_eq!(bits(&s), [3.0f64, 1., 1., 1.].map(f64::to_bits));
    let ops = &s[s.find("\"dense_lu_operations\":").unwrap()..];
    let factor = ops.split_once("{\"kind\":\"factor\",").unwrap().1;
    let x = factor.split_once("{\"kind\":\"solve\",").unwrap();
    let y = x.1.split_once("{\"kind\":\"solve\",").unwrap();
    let (f, x, y) = (x.0, y.0, y.1);
    assert_eq!(field(f, "reserved_work"), 1595);
    assert_eq!(field(x, "reserved_work"), 1661);
    assert_eq!(field(y, "reserved_work"), 1661);
    for (k, record) in [(0, f), (1, x), (2, y)] {
        assert!(
            record.contains("\"factor_capacity_bytes\":[32,16]"),
            "{k}: {record}"
        );
        assert!(record.contains("\"algorithm\":\"dense-lu-pp-suffix-v1\""));
    }
    let owner_ids = |r: &str| -> String {
        r.split_once("\"factor_owner_ids\":")
            .unwrap()
            .1
            .split_once(']')
            .unwrap()
            .0
            .to_string()
    };
    assert_eq!(owner_ids(f), owner_ids(x));
    assert_eq!(owner_ids(f), owner_ids(y));
    assert!(x.contains("\"rhs_owner_shared_with_retained_a\":false"));
    assert!(y.contains("\"rhs_owner_shared_with_retained_a\":false"));
    assert_eq!(field(x, "distinct_input_bytes"), 112);
    assert_eq!(field(y, "distinct_input_bytes"), 112);
    // Genuine old host, with its original numeric ownership and full accepted fixture.
    let h = Handle::dense_f64_nd(&[2, 2], A.to_vec()).unwrap();
    let (old, fr) = legacy::factor(&h, legacy::LuLimitsV1::default(), &NO).unwrap();
    assert_eq!(fr.reserved_work, 1595);
    assert!(f.contains(&format!(
        "\"source_digest\":\"{}\"",
        hex(old.source_digest())
    )));
    assert!(f.contains(&format!(
        "\"factor_digest\":\"{}\"",
        hex(old.factor_digest())
    )));
    let q = fr.counts;
    fields!(
        f,
        q,
        full_source_scan_words,
        source_visible_scale_words,
        normalization_attempts,
        normalized_coefficients,
        pivot_search_comparisons,
        pivots_completed,
        pivot_active_growth_checks,
        pivot_suffix_swaps,
        multiplier_divisions,
        coefficient_products,
        coefficient_subtractions,
        coefficient_growth_checks,
        affine_reads,
        polls,
        source_hash_bytes,
        factor_hash_bytes,
        packed_capacity_bytes,
        pivot_capacity_bytes
    );
    assert_eq!(q.pivots_completed, 2);
    assert!(q.pivot_suffix_swaps > 0);
    for (record, rhs, expected) in [(x, B, [1., 1., -1., 2.]), (y, C, [2., 0., 2., -1.])] {
        let h = Handle::dense_f64_nd(&[2, 2], rhs.to_vec()).unwrap();
        let (o, sr) = old.solve(&h, legacy::LuLimitsV1::default(), &NO).unwrap();
        assert_eq!(o.array_f64_span().unwrap(), &expected);
        assert_eq!(sr.reserved_work, 1661);
        let q = sr.counts;
        fields!(
            record,
            q,
            full_rhs_scan_words,
            rhs_normalization_attempts,
            normalized_rhs_words,
            forward_pivots_completed,
            forward_row_swaps,
            forward_products,
            forward_subtractions,
            back_products,
            back_adds,
            back_numerator_subtractions,
            back_divisions,
            back_rows_completed,
            affine_reads,
            polls,
            output_capacity_bytes,
            output_adopt_finite_scan,
            output_adoptions
        );
        assert_eq!(q.output_adopt_finite_scan, 4);
        assert_eq!(q.output_adoptions, 1);
    }
    for (l, k) in [
        (lim(239, 4993, 96), "R_NATIVE_RESIDENT_LIMIT"),
        (lim(240, 4992, 96), "R_NATIVE_WORK_LIMIT"),
        (lim(240, 4993, 95), "R_NATIVE_PAYLOAD_LIMIT"),
    ] {
        let e = calc_native_inputs_json(CODE, Some("out"), &inputs, None, l, &NO).unwrap_err();
        assert_eq!((e.code, e.kernels_started), (k, 0));
    }
    let m = field(&s, "effective_metadata_bytes") as u64;
    let e = calc_native_inputs_with_format_and_metadata_json(
        CODE,
        Some("out"),
        &inputs,
        None,
        NativeOutputFormatV1::NvDense1,
        lim(240, 4993, 96),
        m - 1,
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
    let s2 = calc_native_inputs_with_format_and_metadata_json(
        CODE,
        Some("out"),
        &inputs,
        None,
        NativeOutputFormatV1::NvDense1,
        lim(240, 4993, 96),
        m,
        &NO,
    )
    .unwrap();
    assert_eq!(s, s2);
}
#[test]
fn n7b1_r_actual_source_rhs_same_owner_and_dedup() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("A");
    let s = calc_native_inputs_json(
        "F=dense_lu(A); out=dense_solve(A,F,B);",
        Some("out"),
        &[("A", &a), ("B", &a)],
        None,
        lim(112, 3272, 32),
        &NO,
    )
    .unwrap();
    assert_eq!(field(&s, "input_owners"), 1);
    assert_eq!(field(&s, "accepted_allocations"), 4);
    assert_eq!(field(&s, "resident_peak_bytes"), 112);
    assert_eq!(field(&s, "payload_spent"), 32);
    assert_eq!(field(&s, "work_spent"), 3272);
    assert!(s.contains("\"rhs_owner_shared_with_retained_a\":true"));
    assert_eq!(field(&s, "distinct_input_bytes"), 80);
    let w = bits(&s);
    assert_eq!(w.len(), 4);
    assert_eq!(f64::from_bits(w[0]), 1.);
    assert_eq!(f64::from_bits(w[1]), 0.);
    assert_eq!(f64::from_bits(w[2]), 0.);
    assert_eq!(f64::from_bits(w[3]), 1.);
}
#[test]
fn n7b1_r_actual_late_source_and_erasure_failure_no_file() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("A");
    let b = d.path("B");
    let c = d.path("C");
    let z = d.path("Z");
    std::fs::copy(&a, &z).unwrap();
    let target = d.path("out");
    let before = std::fs::read_dir(&d.0).unwrap().count();
    let mut l = lim(4096, 100_000, 4096);
    l.disk_bytes = 4096;
    let e = calc_native_inputs_json(
        "F=dense_lu(A); X=dense_solve(A,F,B); out=dense_solve(Z,F,C);",
        Some("out"),
        &[("A", &a), ("B", &b), ("C", &c), ("Z", &z)],
        Some(&target),
        l,
        &NO,
    )
    .unwrap_err();
    let js = e.json();
    assert_eq!(e.code, "R_NATIVE_DENSE_LU");
    assert!(
        js.contains("\"dense_lu_detail\":") && js.contains("\"stage\":\"source\""),
        "{js}"
    );
    assert!(
        js.contains("\"dense_factor_calls\":1") && js.contains("\"dense_solve_calls\":1"),
        "{js}"
    );
    assert!(!target.exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), before);
    file(&c, [f64::from_bits(1), 2., -2., 1.]);
    let e = calc_native_inputs_json(
        CODE,
        Some("out"),
        &[("A", &a), ("B", &b), ("C", &c)],
        Some(&target),
        l,
        &NO,
    )
    .unwrap_err();
    let js = e.json();
    assert_eq!(e.code, "R_NATIVE_DENSE_LU");
    for w in [
        "\"dense_factor_calls\":1",
        "\"dense_solve_calls\":1",
        "\"code\":\"R_A04_B_NORMALIZATION_ERASURE\"",
        "\"phase\":\"normalize_column\"",
        "\"raw_word_bits\":\"0000000000000000\"",
    ] {
        assert!(js.contains(w), "{w}: {js}");
    }
    assert!(!target.exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), before);
}
// Append inside integration prereg test file. Additive mixed-lane frozen scope.
#[test]
fn n7b1_r_dense_lu_mixed_csc_refused_before_any_kernel() {
    let d = Dir::new();
    d.fixture();
    let csc = d.path("S");
    let mut w = b"NVCSC001".to_vec();
    for v in [
        2u64,
        2,
        2,
        0,
        1,
        2,
        0,
        1,
        1.0f64.to_bits(),
        1.0f64.to_bits(),
    ] {
        w.extend(v.to_le_bytes());
    }
    std::fs::write(&csc, w).unwrap();
    let b = d.path("vec");
    let mut bytes = b"NVDENSE1".to_vec();
    for v in [2u64, 1, 1.0f64.to_bits(), 2.0f64.to_bits()] {
        bytes.extend(v.to_le_bytes());
    }
    std::fs::write(&b, bytes).unwrap();
    let a = d.path("A");
    let e = calc_native_inputs_json(
        "F=dense_lu(A); z=spmv(S,b); out=dense_solve(A,F,A);",
        Some("out"),
        &[("A", &a), ("S", &csc), ("b", &b)],
        None,
        lim(4096, 100_000, 4096),
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_DENSE_LU_SCOPE", 0));
}
