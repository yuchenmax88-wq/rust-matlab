//! Independent genuine A04 lower Cholesky + primary exact resources; frozen before E.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        NativeOutputFormatV1, calc_native_inputs_json,
        calc_native_inputs_with_format_and_metadata_json,
        host::{Handle, chol_v1 as legacy},
    },
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const A: [f64; 4] = [4., 2., 2., 2.]; // actual full SPD, scale4, exact normalized lower [1,.5,.5]
const B: [f64; 4] = [6., 4., 0., 2.];
const C: [f64; 4] = [8., 4., 6., 2.];
const CODE: &str =
    "F=dense_chol(A); G=F; A2=A; X=dense_chol_solve(A2,G,B); Y=dense_chol_solve(A,F,C); out=X+Y;";
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7c1-r-{}-{}",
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
        for (name, values) in [
            ("matrix-A.dense", A),
            ("rhs-B.dense", B),
            ("rhs-C.dense", C),
        ] {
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
macro_rules! fields{($s:expr,$c:expr,$($k:ident),+)=>{$(assert_eq!(field($s,stringify!($k)),u128::from($c.$k),"{}",stringify!($k));)+}}
fn counts(s: &str, c: legacy::CholCountsV1) {
    fields!(
        s,
        c,
        owner_scan_words,
        visible_scan_words,
        affine_reads,
        diagonal_checks,
        symmetry_checks,
        normalization_attempts,
        normalized_words,
        diagonal_pivots,
        pivots_completed,
        factor_cells_completed,
        forward_rows_completed,
        backward_rows_completed,
        staged_columns,
        polls,
        source_hash_bytes,
        factor_hash_bytes,
        packed_capacity_bytes,
        x_capacity_bytes,
        output_adopt_scan_words,
        output_adoptions,
        mirror_reads,
        packed_cell_reads,
        packed_cell_writes,
        packed_dot_reads,
        factor_cursor_advances,
        packed_col_advances,
        forward_term_reads,
        backward_term_reads,
        forward_cursor_advances,
        backward_cursor_advances,
        forward_x_term_reads,
        backward_x_term_reads,
        forward_diagonal_reads,
        backward_diagonal_reads,
        backward_col_retreats
    );
    fields!(
        s,
        c.arithmetic,
        normalize_divide,
        dot_product,
        dot_add,
        cell_subtract,
        diag_ratio,
        diag_sqrt,
        offdiag_divide,
        forward_product,
        forward_add,
        forward_numerator,
        forward_divide,
        backward_product,
        backward_add,
        backward_numerator,
        backward_divide
    );
}
#[test]
fn n7c1_r_actual_one_factor_two_solves_and_exact_legacy_counts() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("matrix-A.dense");
    let b = d.path("rhs-B.dense");
    let c = d.path("rhs-C.dense");
    let inputs = [("A", a.as_path()), ("B", b.as_path()), ("C", c.as_path())];
    let s =
        calc_native_inputs_json(CODE, Some("out"), &inputs, None, lim(216, 6276, 96), &NO).unwrap();
    assert!(s.contains("\"plan\":\"native-dense-chol-v1\""));
    for (k, v) in [
        ("chol_factor_calls", 1),
        ("chol_solve_calls", 2),
        ("input_owners", 3),
        ("accepted_allocations", 7),
        ("resident_peak_bytes", 216),
        ("work_spent", 6276),
        ("payload_spent", 96),
    ] {
        assert_eq!(field(&s, k), v, "{k}");
    }
    assert_eq!(bits(&s), [3.0f64, 1., 1., 1.].map(f64::to_bits));
    let ops = &s[s.find("\"chol_operations\":").unwrap()..];
    let f = ops.split_once("{\"kind\":\"factor\",").unwrap().1;
    let x = f.split_once("{\"kind\":\"solve\",").unwrap();
    let y = x.1.split_once("{\"kind\":\"solve\",").unwrap();
    let (f, x, y) = (x.0, y.0, y.1);
    assert_eq!(field(f, "reserved_work"), 2278);
    assert_eq!(field(x, "reserved_work"), 1961);
    assert_eq!(field(y, "reserved_work"), 1961);
    let ids = |r: &str| -> String {
        r.split_once("\"factor_owner_ids\":")
            .unwrap()
            .1
            .split_once(']')
            .unwrap()
            .0
            .to_string()
    };
    assert_eq!(ids(f), ids(x));
    assert_eq!(ids(f), ids(y));
    assert_eq!(ids(f).matches("\"generation\":").count(), 1);
    for record in [f, x, y] {
        assert!(record.contains("\"factor_capacity_bytes\":[24]"));
        assert!(record.contains("\"algorithm\":\"dense-chol-llt-v1\""));
    }
    for record in [x, y] {
        assert!(record.contains("\"rhs_owner_shared_with_retained_a\":false"));
        assert_eq!(field(record, "distinct_input_bytes"), 88);
    }
    let h = Handle::dense_f64_nd(&[2, 2], A.to_vec()).unwrap();
    let (old, fr) = legacy::factor(&h, legacy::CholLimitsV1::default(), &NO).unwrap();
    assert_eq!(fr.reserved_work, 2278);
    assert_eq!(fr.counts.polls, 19);
    assert!(f.contains(&format!(
        "\"source_digest\":\"{}\"",
        hex(old.source_digest())
    )));
    assert!(f.contains(&format!(
        "\"factor_digest\":\"{}\"",
        hex(old.factor_digest())
    )));
    assert!(f.contains(&format!(
        "\"scale_bits\":\"{:016x}\"",
        old.scale().to_bits()
    )));
    assert!(f.contains(&format!(
        "\"threshold_bits\":\"{:016x}\"",
        old.threshold().to_bits()
    )));
    counts(f, fr.counts);
    for (record, rhs, expected) in [(x, B, [1., 1., -1., 2.]), (y, C, [2., 0., 2., -1.])] {
        let h = Handle::dense_f64_nd(&[2, 2], rhs.to_vec()).unwrap();
        let (o, sr) = old.solve(&h, legacy::CholLimitsV1::default(), &NO).unwrap();
        assert_eq!(o.array_f64_span().unwrap(), &expected);
        assert_eq!(sr.reserved_work, 1961);
        assert_eq!(sr.counts.polls, 21);
        counts(record, sr.counts);
    }
    for (l, k) in [
        (lim(215, 6276, 96), "R_NATIVE_RESIDENT_LIMIT"),
        (lim(216, 6275, 96), "R_NATIVE_WORK_LIMIT"),
        (lim(216, 6276, 95), "R_NATIVE_PAYLOAD_LIMIT"),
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
        lim(216, 6276, 96),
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
        lim(216, 6276, 96),
        m,
        &NO,
    )
    .unwrap();
    assert_eq!(s, s2);
}
#[test]
fn n7c1_r_actual_source_rhs_alias_and_same_owner() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("matrix-A.dense");
    let s = calc_native_inputs_json(
        "F=dense_chol(A); out=dense_chol_solve(A,F,B);",
        Some("out"),
        &[("A", &a), ("B", &a)],
        None,
        lim(88, 4255, 32),
        &NO,
    )
    .unwrap();
    for (k, v) in [
        ("input_owners", 1),
        ("accepted_allocations", 3),
        ("resident_peak_bytes", 88),
        ("payload_spent", 32),
        ("work_spent", 4255),
        ("distinct_input_bytes", 56),
    ] {
        assert_eq!(field(&s, k), v, "{k}");
    }
    assert!(s.contains("\"rhs_owner_shared_with_retained_a\":true"));
    let w = bits(&s);
    assert_eq!(w.len(), 4);
    for (i, x) in w.into_iter().enumerate() {
        assert_eq!(f64::from_bits(x), if i == 0 || i == 3 { 1. } else { 0. });
    }
}
#[test]
fn n7c1_r_actual_late_wrong_source_and_lower_errors_never_publish() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("matrix-A.dense");
    let b = d.path("rhs-B.dense");
    let c = d.path("rhs-C.dense");
    let z = d.path("equal-owner-distinct.dense");
    std::fs::copy(&a, &z).unwrap();
    let out = d.path("result.nvdense");
    let n = std::fs::read_dir(&d.0).unwrap().count();
    let mut l = lim(4096, 100_000, 4096);
    l.disk_bytes = 4096;
    let e = calc_native_inputs_json(
        "F=dense_chol(A); X=dense_chol_solve(A,F,B); out=dense_chol_solve(Z,F,C);",
        Some("out"),
        &[("A", &a), ("B", &b), ("C", &c), ("Z", &z)],
        Some(&out),
        l,
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_CHOL");
    let js = e.json();
    for w in [
        "\"stage\":\"source\"",
        "\"code\":\"wrong_source\"",
        "\"chol_factor_calls\":1",
        "\"chol_solve_calls\":1",
    ] {
        assert!(js.contains(w), "{js}");
    }
    assert!(!out.exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), n);
    file(&c, [f64::from_bits(1), 4., 6., 2.]);
    let e = calc_native_inputs_json(
        CODE,
        Some("out"),
        &[("A", &a), ("B", &b), ("C", &c)],
        Some(&out),
        l,
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_CHOL");
    let js = e.json();
    for w in [
        "\"stage\":\"lower\"",
        "\"chol_factor_calls\":1",
        "\"chol_solve_calls\":1",
        "\"phase\":\"normalize_chunk\"",
        "\"raw_word_bits\":\"0000000000000000\"",
    ] {
        assert!(js.contains(w), "{js}");
    }
    let h = Handle::dense_f64_nd(&[2, 2], A.to_vec()).unwrap();
    let (f, _) = legacy::factor(&h, legacy::CholLimitsV1::default(), &NO).unwrap();
    let h = Handle::dense_f64_nd(&[2, 2], vec![f64::from_bits(1), 4., 6., 2.]).unwrap();
    let old = f
        .solve(&h, legacy::CholLimitsV1::default(), &NO)
        .err()
        .unwrap();
    assert!(js.contains(&format!("\"code\":\"{}\"", old.code)));
    assert_eq!(old.raw_word, Some(0));
    counts(
        js.split_once("\"counts_prefix\":").unwrap().1,
        old.counts_prefix,
    );
    assert!(!out.exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), n);
    // Actual old asymmetry diagnosis preserves both raw values and real prefix.
    file(&a, [4., 2., 3., 2.]);
    let e = calc_native_inputs_json(
        "F=dense_chol(A); out=dense_chol_solve(A,F,B);",
        Some("out"),
        &[("A", &a), ("B", &b)],
        Some(&out),
        l,
        &NO,
    )
    .unwrap_err();
    let js = e.json();
    assert_eq!(e.code, "R_NATIVE_DENSE_CHOL");
    let old = legacy::factor(
        &Handle::dense_f64_nd(&[2, 2], vec![4., 2., 3., 2.]).unwrap(),
        legacy::CholLimitsV1::default(),
        &NO,
    )
    .err()
    .unwrap();
    assert!(js.contains(&format!("\"code\":\"{}\"", old.code)));
    assert_eq!(old.mirror_raw_word, Some(3.0f64.to_bits()));
    for (key, w) in [
        ("raw_word_bits", old.raw_word),
        ("mirror_raw_word_bits", old.mirror_raw_word),
        ("scale_so_far_bits", old.scale_so_far),
        ("threshold_bits", old.threshold_bits),
    ] {
        assert!(
            js.contains(&format!("\"{key}\":\"{:016x}\"", w.unwrap())),
            "{js}"
        );
    }
    counts(
        js.split_once("\"counts_prefix\":").unwrap().1,
        old.counts_prefix,
    );
    assert!(!out.exists());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), n);
}
#[test]
fn n7c1_r_mixed_dense_lu_chol_refuses_before_pay() {
    let d = Dir::new();
    d.fixture();
    let a = d.path("matrix-A.dense");
    let b = d.path("rhs-B.dense");
    let e = calc_native_inputs_json(
        "F=dense_chol(A); L=dense_lu(A); out=dense_chol_solve(A,F,B);",
        Some("out"),
        &[("A", &a), ("B", &b)],
        None,
        lim(4096, 100_000, 4096),
        &NO,
    )
    .unwrap_err();
    assert_eq!(
        (e.code, e.kernels_started),
        ("R_NATIVE_DENSE_CHOL_SCOPE", 0)
    );
}
