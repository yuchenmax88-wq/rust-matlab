//! Independent actual QR projections, both owners, old host counts and cap boundaries.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        NativeOutputFormatV1, calc_native_inputs_json,
        calc_native_inputs_with_format_and_metadata_json,
        host::{Handle, qr_v1 as old},
    },
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const A: [f64; 6] = [4., 0., 0., 0., 2., 0.];
const B: [f64; 6] = [4., 2., 3., 8., -2., -4.];
const X: [f64; 4] = [1., 1., 2., -1.];
const R: [f64; 2] = [3., 4.];
const CODE: &str = "F=dense_qr(A); G=F; P=dense_qr_solve(A,G,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P); out=X2+R2;";
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7d1-r-{}-{}",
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
fn hex(x: [u8; 32]) -> String {
    x.into_iter().map(|b| format!("{b:02x}")).collect()
}
macro_rules! fields{($s:expr,$c:expr,$($k:ident),+)=>{$(assert_eq!(field($s,stringify!($k)),u128::from($c.$k),"{}",stringify!($k));)+}}
fn counts(s: &str, c: old::QrCountsV1) {
    fields!(
        s,
        c,
        owner_scan_words,
        visible_scale_words,
        normalization_attempts,
        normalized_words,
        norm_calls,
        norm_max_words,
        norm_scaled_words,
        norm_zero_returns,
        candidate_norms,
        pivot_comparisons,
        full_column_swap_pairs,
        permutation_swaps,
        identity_reflectors,
        nontrivial_reflectors,
        pivots_completed,
        identity_applications_skipped,
        reflector_applications,
        back_rows_completed,
        scatter_words,
        staged_columns,
        polls,
        affine_reads,
        tail_zero_words,
        output_init_words,
        source_hash_bytes,
        factor_hash_bytes,
        packed_capacity_bytes,
        tau_capacity_bytes,
        perm_capacity_bytes,
        scratch_capacity_bytes,
        x_capacity_bytes,
        residual_capacity_bytes,
        output_adopt_scan_words,
        residual_adopt_scan_words,
        output_adoptions,
        residual_adoptions
    );
    fields!(
        s,
        c.arithmetic,
        normalize_divide,
        norm_divide,
        norm_square,
        norm_add,
        norm_sqrt,
        norm_rescale,
        rank_threshold,
        reflector_v0,
        reflector_tail_divide,
        reflector_tau_ratio,
        reflector_tau_subtract,
        reflector_dot_product,
        reflector_dot_add,
        reflector_gamma,
        reflector_head_subtract,
        reflector_tail_product,
        reflector_tail_subtract,
        residual_rescale,
        back_product,
        back_add,
        back_numerator,
        back_divide
    );
}
#[test]
fn n7d1_r_actual_pair_alias_projections_both_selected_and_legacy_receipt() {
    let d = Dir::new();
    let a = d.path("matrix-A.dense");
    let b = d.path("rhs-B.dense");
    file(&a, 3, 2, &A);
    file(&b, 3, 2, &B);
    let inputs = [("A", a.as_path()), ("B", b.as_path())];
    let s =
        calc_native_inputs_json(CODE, Some("out"), &inputs, None, lim(256, 4631, 96), &NO).unwrap();
    assert!(s.contains("\"plan\":\"native-dense-qr-v1\""));
    for (k, v) in [
        ("qr_factor_calls", 1),
        ("qr_solve_calls", 1),
        ("qr_solution_calls", 2),
        ("qr_residual_calls", 2),
        ("accepted_allocations", 9),
        ("resident_peak_bytes", 256),
        ("work_spent", 4631),
        ("payload_spent", 96),
    ] {
        assert_eq!(field(&s, k), v, "{k}");
    }
    assert_eq!(bits(&s), [4.0f64, 4., 6., 3.].map(f64::to_bits));
    let ops = s.split_once("\"qr_operations\":").unwrap().1;
    let f = ops.split_once("{\"kind\":\"factor\",").unwrap().1;
    let (f, r) = f.split_once("{\"kind\":\"solve\",").unwrap();
    assert_eq!(field(f, "reserved_work"), 2594);
    assert_eq!(field(r, "reserved_work"), 1961);
    assert_eq!(field(r, "distinct_input_bytes"), 176);
    assert!(f.contains("\"factor_capacity_bytes\":[48,16,16]"));
    assert!(r.contains("\"requested_bytes\":[24,32,16]"));
    assert!(r.contains("\"actual_capacity_bytes\":[24,32,16]"));
    let owner = |k: &str| {
        r.split_once(&format!("\"{k}\":"))
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0
            .to_owned()
    };
    assert_ne!(owner("output_owner_id"), owner("residual_owner_id"));
    let h = Handle::dense_f64_nd(&[3, 2], A.to_vec()).unwrap();
    let (factor, fr) = old::factor(&h, old::QrLimitsV1::default(), &NO).unwrap();
    assert!(f.contains(&format!(
        "\"source_digest\":\"{}\"",
        hex(factor.source_digest())
    )));
    assert!(f.contains(&format!(
        "\"factor_digest\":\"{}\"",
        hex(factor.factor_digest())
    )));
    counts(f, fr.counts);
    let h = Handle::dense_f64_nd(&[3, 2], B.to_vec()).unwrap();
    let ((x, y), sr) = factor.solve(&h, old::QrLimitsV1::default(), &NO).unwrap();
    assert_eq!(x.array_f64_span().unwrap(), &X);
    assert_eq!(y.array_f64_span().unwrap(), &R);
    counts(r, sr.counts);
    let base = "F=dense_qr(A); P=dense_qr_solve(A,F,B); X=qr_solution(P); R=qr_residual(P);";
    let repeat = "F=dense_qr(A); G=F; P=dense_qr_solve(A,G,B); Q=P; X=qr_solution(P); X2=qr_solution(Q); R=qr_residual(Q); R2=qr_residual(P);";
    for (name, want, work) in [("X", &X[..], 4595), ("R", &R[..], 4593)] {
        let first =
            calc_native_inputs_json(base, Some(name), &inputs, None, lim(248, work, 96), &NO)
                .unwrap();
        let second =
            calc_native_inputs_json(repeat, Some(name), &inputs, None, lim(248, work, 96), &NO)
                .unwrap();
        assert_eq!(
            bits(&first),
            want.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        assert_eq!(bits(&second), bits(&first));
        for k in [
            "accepted_allocations",
            "resident_peak_bytes",
            "work_spent",
            "payload_spent",
        ] {
            assert_eq!(field(&first, k), field(&second, k), "{k}");
        }
        assert_eq!(field(&first, "accepted_allocations"), 8);
        assert_eq!(field(&first, "resident_peak_bytes"), 248);
        assert_eq!(field(&first, "work_spent"), work);
        assert_eq!(field(&first, "payload_spent"), 96);
        assert_eq!(field(&first, "qr_solution_calls"), 1);
        assert_eq!(field(&second, "qr_solution_calls"), 2);
        assert_eq!(field(&first, "qr_residual_calls"), 1);
        assert_eq!(field(&second, "qr_residual_calls"), 2);
    }
    for (l, k) in [
        (lim(255, 4631, 96), "R_NATIVE_RESIDENT_LIMIT"),
        (lim(256, 4630, 96), "R_NATIVE_WORK_LIMIT"),
        (lim(256, 4631, 95), "R_NATIVE_PAYLOAD_LIMIT"),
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
        lim(256, 4631, 96),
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
            lim(256, 4631, 96),
            m,
            &NO
        )
        .unwrap()
    );
}
#[test]
fn n7d1_r_actual_wrong_source_and_opaque_scope_no_publish() {
    let d = Dir::new();
    let a = d.path("matrix-A.dense");
    let z = d.path("distinct-equal-A.dense");
    let b = d.path("rhs-B.dense");
    file(&a, 3, 2, &A);
    file(&z, 3, 2, &A);
    file(&b, 3, 2, &B);
    let out = d.path("result.nvdense");
    let inputs = [("A", a.as_path()), ("B", b.as_path()), ("Z", z.as_path())];
    let mut l = lim(8192, 100000, 8192);
    l.disk_bytes = 8192;
    let e = calc_native_inputs_json(
        "F=dense_qr(A); P=dense_qr_solve(A,F,B); Q=dense_qr_solve(Z,F,B); out=qr_solution(Q);",
        Some("out"),
        &inputs,
        Some(&out),
        l,
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_QR");
    let x = e.json();
    assert!(x.contains("WrongSource") || x.contains("wrong_source"));
    assert_eq!(field(&x, "qr_factor_calls"), 1);
    assert_eq!(field(&x, "qr_solve_calls"), 1);
    assert!(!out.exists());
    l.disk_bytes = 0;
    let inputs = [("A", a.as_path()), ("B", b.as_path())];
    for (source, name) in [
        ("F=dense_qr(A);", "F"),
        ("F=dense_qr(A); P=dense_qr_solve(A,F,B);", "P"),
        ("F=dense_qr(A); P=dense_qr_solve(A,F,B); out=P+P;", "out"),
    ] {
        let actual_inputs = if name == "F" {
            &inputs[..1]
        } else {
            &inputs[..]
        };
        let e =
            calc_native_inputs_json(source, Some(name), actual_inputs, None, l, &NO).unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_DENSE_QR_SCOPE", 0));
    }
}
