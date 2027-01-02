//! Independent actual ranked selected-column QR resource, rank wire and strict compatibility.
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
const A: [f64; 6] = [4., 0., 0., 4., 0., 0.];
const B: [f64; 6] = [4., 0., 3., 8., 0., -4.];
const Z: [f64; 12] = [-0., 0., 0., -0., 0., -0., 0., 0., 0., 0., -0., 0.];
const C: [f64; 8] = [3., 4., 0., 0., 0., 0., 0., 2.];
const CODE: &str = "F=dense_qr_ranked(A); G=F; P=dense_qr_solve(A,G,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P); out=X2+R2;";
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7d2-r-{}-{}",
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
fn file(p: &Path, m: u64, n: u64, v: &[f64]) {
    let mut x = b"NVDENSE1".to_vec();
    for w in [m, n].into_iter().chain(v.iter().map(|x| x.to_bits())) {
        x.extend(w.to_le_bytes());
    }
    std::fs::write(p, x).unwrap();
}
fn lim(res: u64, work: u128, payload: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: res,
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
fn bits(s: &str) -> Vec<u64> {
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
fn ops(s: &str) -> (&str, &str) {
    let f = s
        .split_once("\"qr_operations\":")
        .unwrap()
        .1
        .split_once("{\"kind\":\"factor\",")
        .unwrap()
        .1;
    f.split_once("{\"kind\":\"solve\",").unwrap()
}
#[test]
fn n7d2_r_actual_rank1_selected_column_receipt_and_one_shorts() {
    let d = Dir::new();
    let a = d.path("rank-one-A.dense");
    let b = d.path("rhs-B.dense");
    file(&a, 3, 2, &A);
    file(&b, 3, 2, &B);
    let inputs = [("A", a.as_path()), ("B", b.as_path())];
    let s =
        calc_native_inputs_json(CODE, Some("out"), &inputs, None, lim(256, 4839, 96), &NO).unwrap();
    assert!(s.contains("\"plan\":\"native-dense-qr-ranked-v2\""));
    assert_eq!(bits(&s), [4.0f64, 3., 6., 4.].map(f64::to_bits));
    for (k, v) in [
        ("qr_factor_calls", 1),
        ("qr_solve_calls", 1),
        ("qr_solution_calls", 2),
        ("qr_residual_calls", 2),
        ("resident_peak_bytes", 256),
        ("accepted_allocations", 9),
        ("work_spent", 4839),
        ("payload_spent", 96),
    ] {
        assert_eq!(field(&s, k), v);
    }
    let (f, r) = ops(&s);
    for z in [f, r] {
        assert!(z.contains("\"rank_policy\":\"cpqr-basic-truncation-v2\""));
        assert_eq!(field(z, "numerical_rank"), 1);
        assert!(z.contains("\"rank_reason\":\"threshold\""));
        assert!(z.contains("\"original_scale_bits\":\"4010000000000000\""));
        assert!(z.contains("\"stopping_pivot_norm_bits\":\"0000000000000000\""));
        assert!(z.contains(
            "\"source_digest\":\"584150557968ce932b010776392e6a4d0d8dbdbbf28ffa6ff3c251e887a88beb\""
        ));
        assert!(z.contains(
            "\"factor_digest\":\"de97b4dee2b27078fe9741c93d06b762636ccb39197e88f667f699982996148b\""
        ));
    }
    assert_eq!(field(f, "rank_tail_words"), 1);
    assert!(!r.contains("\"rank_tail_words\":"));
    assert_eq!(field(f, "pivots_completed"), 1);
    assert_eq!(field(f, "identity_reflectors"), 1);
    assert_eq!(field(f, "nontrivial_reflectors"), 0);
    assert_eq!(field(f, "reserved_work"), 2766);
    assert_eq!(field(r, "reserved_work"), 1997);
    assert_eq!(field(r, "back_rows_completed"), 2);
    assert_eq!(field(r, "scatter_words"), 2);
    assert_eq!(field(r, "output_init_words"), 4);
    assert_eq!(field(r, "output_adopt_scan_words"), 4);
    assert_eq!(field(r, "residual_adopt_scan_words"), 2);
    assert_eq!(field(r, "distinct_input_bytes"), 176);
    let x = calc_native_inputs_json(
        "F=dense_qr_ranked(A); P=dense_qr_solve(A,F,B); X=qr_solution(P);",
        Some("X"),
        &inputs,
        None,
        lim(248, 4803, 96),
        &NO,
    )
    .unwrap();
    assert_eq!(bits(&x), [1.0f64, 0., 2., 0.].map(f64::to_bits));
    for (l, k) in [
        (lim(255, 4839, 96), "R_NATIVE_RESIDENT_LIMIT"),
        (lim(256, 4838, 96), "R_NATIVE_WORK_LIMIT"),
        (lim(256, 4839, 95), "R_NATIVE_PAYLOAD_LIMIT"),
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
        lim(256, 4839, 96),
        m - 1,
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
    assert_eq!(
        s,
        calc_native_inputs_with_format_and_metadata_json(
            CODE,
            Some("out"),
            &inputs,
            None,
            NativeOutputFormatV1::NvDense1,
            lim(256, 4839, 96),
            m,
            &NO
        )
        .unwrap()
    );
    let e = calc_native_inputs_json(
        "F=dense_qr(A); P=dense_qr_solve(A,F,B); X=qr_solution(P);",
        Some("X"),
        &inputs,
        None,
        lim(4096, 100000, 4096),
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_QR");
    let js = e.json();
    assert!(js.contains("R_A04_QR_RANK_DEFICIENT"));
    assert!(!js.contains("rank_progress") && !js.contains("rank_policy"));
}
#[test]
fn n7d2_r_actual_rank0_signed_zero_no_inactive_work() {
    let d = Dir::new();
    let a = d.path("zero-scale-matrix.dense");
    let b = d.path("rhs-zero-scale.dense");
    file(&a, 4, 3, &Z);
    file(&b, 4, 2, &C);
    let inputs = [("A", a.as_path()), ("B", b.as_path())];
    let s = calc_native_inputs_json(CODE, Some("out"), &inputs, None, lim(416, 5819, 160), &NO)
        .unwrap();
    assert_eq!(bits(&s), [5.0f64, 5., 5., 2., 2., 2.].map(f64::to_bits));
    let (f, r) = ops(&s);
    for z in [f, r] {
        assert_eq!(field(z, "numerical_rank"), 0);
        assert!(z.contains("\"rank_reason\":\"zero-scale\""));
        assert!(z.contains("\"original_scale_bits\":\"0000000000000000\""));
        assert!(z.contains("\"scale_bits\":\"3ff0000000000000\""));
        assert!(z.contains("\"stopping_pivot_norm_bits\":\"0000000000000000\""));
        assert!(z.contains(
            "\"source_digest\":\"8fdcd0bd52cb5f9c640ade1443ab465e3b67cb763815d594be8c797b530987f4\""
        ));
        assert!(z.contains(
            "\"factor_digest\":\"4f7da1a00cda63ae8e6254182d2f5dbc5b2c15d49143048d431030702b39ee94\""
        ));
    }
    assert_eq!(field(f, "rank_tail_words"), 3);
    assert_eq!(field(f, "pivots_completed"), 0);
    assert_eq!(field(f, "reserved_work"), 3476);
    assert_eq!(field(r, "reserved_work"), 2223);
    for k in [
        "back_rows_completed",
        "scatter_words",
        "identity_applications_skipped",
        "reflector_applications",
        "back_product",
        "back_divide",
    ] {
        assert_eq!(field(r, k), 0, "{k}");
    }
    assert_eq!(field(r, "output_init_words"), 6);
    assert_eq!(field(r, "output_adopt_scan_words"), 6);
    assert_eq!(field(r, "residual_adopt_scan_words"), 2);
    let x = calc_native_inputs_json(
        "F=dense_qr_ranked(A); P=dense_qr_solve(A,F,B); X=qr_solution(P);",
        Some("X"),
        &inputs,
        None,
        lim(400, 5765, 160),
        &NO,
    )
    .unwrap();
    assert_eq!(bits(&x), vec![0; 6]);
}
#[test]
fn n7d2_r_actual_ranked_wrong_source_and_mixed_scope() {
    let d = Dir::new();
    let a = d.path("rank-one-A.dense");
    let z = d.path("equal-distinct-A.dense");
    let b = d.path("rhs-B.dense");
    file(&a, 3, 2, &A);
    file(&z, 3, 2, &A);
    file(&b, 3, 2, &B);
    let out = d.path("result.nvdense");
    let mut l = lim(8192, 100000, 8192);
    l.disk_bytes = 8192;
    let e = calc_native_inputs_json(
        "F=dense_qr_ranked(A); P=dense_qr_solve(A,F,B); Q=dense_qr_solve(Z,F,B); X=qr_solution(Q);",
        Some("X"),
        &[("A", a.as_path()), ("B", b.as_path()), ("Z", z.as_path())],
        Some(&out),
        l,
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_QR");
    let js = e.json();
    assert!(js.contains("wrong_source"));
    assert_eq!(field(&js, "qr_factor_calls"), 1);
    assert_eq!(field(&js, "qr_solve_calls"), 1);
    assert!(!out.exists());
    l.disk_bytes = 0;
    for source in [
        "F=dense_qr_ranked(A); G=dense_qr(A); X=qr_solution(dense_qr_solve(A,F,B));",
        "F=dense_qr(A); G=dense_qr_ranked(A); X=qr_solution(dense_qr_solve(A,G,B));",
    ] {
        let e = calc_native_inputs_json(
            source,
            Some("X"),
            &[("A", a.as_path()), ("B", b.as_path())],
            None,
            l,
            &NO,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_DENSE_QR_SCOPE", 0));
    }
}
