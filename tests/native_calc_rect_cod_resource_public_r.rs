//! Independent primary rectangular COD admission and real lower receipt.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::{
    resource_context_v1::ResourceLimitsV1,
    runtime_experimental::{
        NativeOutputFormatV1, NativePresentationLimitsV1, calc_native_inputs_json,
        calc_native_inputs_presented_json, calc_native_inputs_with_format_and_metadata_json,
    },
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
const A: [f64; 6] = [4., 0., 4., 0., 0., 2.];
const A1: [f64; 6] = [4., 0., 4., 0., 0., 0.];
const B: [f64; 4] = [4., 2., 8., -2.];
const B0: [f64; 4] = [3., 4., 0., 2.];
const CODE: &str = "F=dense_qr_ranked(A); G=F; C=qr_cod_factor(A,G); D=C; P=qr_cod_solve(A,F,D,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P);";
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7d4b-r-{}-{}",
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
fn file(p: &Path, m: u64, n: u64, v: &[f64]) {
    let mut b = b"NVDENSE1".to_vec();
    for w in [m, n].into_iter().chain(v.iter().map(|x| x.to_bits())) {
        b.extend(w.to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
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
fn ops(s: &str) -> (&str, &str, &str) {
    let x = s.split_once("\"qr_operations\":").unwrap().1;
    let (a, b) = x.split_once("{\"kind\":\"cod_factor\",").unwrap();
    let (b, c) = b.split_once("{\"kind\":\"cod_solve\",").unwrap();
    (a, b, c)
}
#[test]
fn n7d4b_r_actual_wide_static_scratch_upper_exact_and_lower_peak() {
    let d = Dir::new();
    let a = d.p("rank2-source.dense");
    let b = d.p("rhs-data.dense");
    file(&a, 2, 3, &A);
    file(&b, 2, 2, &B);
    let i = [("A", a.as_path()), ("B", b.as_path())];
    let s = calc_native_inputs_json(CODE, Some("X2"), &i, None, lim(344, 7867, 80), &NO).unwrap();
    assert!(s.contains("\"plan\":\"native-dense-qr-cod-v1\""));
    for (x, y) in bits(&s)
        .into_iter()
        .map(f64::from_bits)
        .zip([0.5, 0.5, 1., 1., 1., -1.])
    {
        assert!((x - y).abs() < 2e-14);
    }
    for (k, v) in [
        ("qr_factor_calls", 1),
        ("qr_solve_calls", 0),
        ("cod_factor_calls", 1),
        ("cod_solve_calls", 1),
        ("qr_solution_calls", 2),
        ("qr_residual_calls", 2),
        ("resident_peak_bytes", 344),
        ("accepted_allocations", 11),
        ("work_spent", 7867),
        ("payload_spent", 80),
    ] {
        assert_eq!(field(&s, k), v, "{k}");
    }
    let (f, c, q) = ops(&s);
    assert!(f.contains("\"rank_reason\":\"full-row-rank\""));
    assert_eq!(field(f, "numerical_rank"), 2);
    assert_eq!(field(f, "rank_tail_words"), 1);
    assert_eq!(field(f, "reserved_work"), 2876);
    assert_eq!(field(c, "rank_capacity"), 2);
    assert_eq!(field(c, "reserved_work"), 2794);
    assert_eq!(
        (field(c, "stored_reads"), field(c, "implicit_zero_reads")),
        (10, 2)
    );
    assert_eq!(field(q, "reserved_work"), 2161);
    assert_eq!(field(q, "scratch_capacity_bytes"), 24);
    assert_eq!(field(q, "distinct_input_bytes"), 256);
    assert_eq!(field(q, "copy_words"), 6);
    assert_eq!(field(q, "cod_scatter_words"), 6);
    // This selected-X peak occurs during scratch+pair preparation, not a
    // later compound result. The old m-only quote would wrongly admit343.
    for (l, k) in [
        (lim(343, 7867, 80), "R_NATIVE_RESIDENT_LIMIT"),
        (lim(344, 7866, 80), "R_NATIVE_WORK_LIMIT"),
        (lim(344, 7867, 79), "R_NATIVE_PAYLOAD_LIMIT"),
    ] {
        let e = calc_native_inputs_json(CODE, Some("X2"), &i, None, l, &NO).unwrap_err();
        assert_eq!((e.code, e.kernels_started), (k, 0));
    }
    let explicit = CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,2)");
    let ex =
        calc_native_inputs_json(&explicit, Some("X2"), &i, None, lim(344, 7867, 80), &NO).unwrap();
    assert_eq!(
        (
            bits(&ex),
            field(&ex, "work_spent"),
            field(ops(&ex).1, "rank_capacity")
        ),
        (bits(&s), 7867, 2)
    );
    let m = field(&s, "effective_metadata_bytes") as u64;
    let e = calc_native_inputs_with_format_and_metadata_json(
        CODE,
        Some("X2"),
        &i,
        None,
        NativeOutputFormatV1::NvDense1,
        lim(344, 7867, 80),
        m - 1,
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
    assert_eq!(
        s,
        calc_native_inputs_with_format_and_metadata_json(
            CODE,
            Some("X2"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            lim(344, 7867, 80),
            m,
            &NO
        )
        .unwrap()
    );
    let mut p = NativePresentationLimitsV1::CLI;
    p.response_bytes = usize::try_from(field(&s, "response_bound_bytes")).unwrap() - 1;
    let e = calc_native_inputs_presented_json(
        CODE,
        Some("X2"),
        &i,
        None,
        NativeOutputFormatV1::NvDense1,
        lim(344, 7867, 80),
        m,
        p,
        &NO,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R5_RESPONSE_RESOURCE", 0));
    p.response_bytes += 1;
    assert_eq!(
        s,
        calc_native_inputs_presented_json(
            CODE,
            Some("X2"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            lim(344, 7867, 80),
            m,
            p,
            &NO
        )
        .unwrap()
    );
    let compound = format!("{CODE} out=X2+R2;");
    let co =
        calc_native_inputs_json(&compound, Some("out"), &i, None, lim(368, 7921, 80), &NO).unwrap();
    assert_eq!(bits(&co), bits(&s));
    assert_eq!(
        (
            field(&co, "resident_peak_bytes"),
            field(&co, "work_spent"),
            field(&co, "accepted_allocations")
        ),
        (368, 7921, 12)
    );
}
#[test]
fn n7d4b_r_actual_wide_rank1_and_zero_upper_vs_real_spent() {
    let d = Dir::new();
    let a = d.p("rank-variable.dense");
    let b = d.p("rhs-variable.dense");
    let i = [("A", a.as_path()), ("B", b.as_path())];
    file(&a, 2, 3, &A1);
    file(&b, 2, 2, &B);
    let one = CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,1)");
    for (code, res, work, cap) in [(&one, 304, 7462, 1), (&CODE.to_string(), 344, 7867, 2)] {
        let s =
            calc_native_inputs_json(code, Some("X2"), &i, None, lim(res, work, 80), &NO).unwrap();
        assert_eq!(
            (
                field(&s, "resident_peak_bytes"),
                field(&s, "work_spent"),
                field(&s, "accepted_allocations")
            ),
            (304, 7462, 11)
        );
        let (f, c, q) = ops(&s);
        assert_eq!(field(f, "numerical_rank"), 1);
        assert!(f.contains("\"rank_reason\":\"threshold\""));
        assert_eq!(field(c, "rank_capacity"), cap);
        assert_eq!(
            (
                field(c, "reserved_work"),
                field(q, "reserved_work"),
                field(q, "scratch_capacity_bytes")
            ),
            (2465, 2085, 24)
        );
    }
    file(&a, 2, 3, &[-0.; 6]);
    file(&b, 2, 2, &B0);
    let zero = CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,0)");
    for (code, res, work, cap) in [(&zero, 256, 4907, 0), (&CODE.to_string(), 344, 7867, 2)] {
        let s =
            calc_native_inputs_json(code, Some("X2"), &i, None, lim(res, work, 80), &NO).unwrap();
        assert_eq!(bits(&s), [0; 6]);
        assert_eq!(
            (
                field(&s, "resident_peak_bytes"),
                field(&s, "work_spent"),
                field(&s, "accepted_allocations")
            ),
            (256, 4907, 8)
        );
        let (f, c, q) = ops(&s);
        assert_eq!(field(f, "numerical_rank"), 0);
        assert_eq!(field(c, "rank_capacity"), cap);
        assert!(c.contains("\"secondary_receipt\":null"));
        assert_eq!(
            (
                field(c, "reserved_work"),
                field(q, "reserved_work"),
                field(q, "scratch_capacity_bytes"),
                field(q, "copy_words")
            ),
            (64, 1931, 16, 0)
        );
    }
}
#[test]
fn n7d4b_r_actual_wide_file_carrier_and_one_shorts() {
    let d = Dir::new();
    let a = d.p("source-file.dense");
    let b = d.p("rhs-file.dense");
    let out = d.p("selected-out.dense");
    file(&a, 2, 3, &A);
    file(&b, 2, 2, &B);
    let i = [("A", a.as_path()), ("B", b.as_path())];
    let mut l = lim(344, 7882, 152);
    l.disk_bytes = 72;
    for (ww, pp, dd, k) in [
        (7881, 152, 72, "R_NATIVE_WORK_LIMIT"),
        (7882, 151, 72, "R_NATIVE_PAYLOAD_LIMIT"),
        (7882, 152, 71, "R_NATIVE_DISK_LIMIT"),
    ] {
        let mut q = l;
        q.work_credits = ww;
        q.payload_bytes = pp;
        q.disk_bytes = dd;
        let e = calc_native_inputs_json(CODE, Some("X2"), &i, Some(&out), q, &NO).unwrap_err();
        assert_eq!((e.code, e.kernels_started), (k, 0));
        assert!(!out.exists());
    }
    let s = calc_native_inputs_json(CODE, Some("X2"), &i, Some(&out), l, &NO).unwrap();
    assert_eq!(
        (
            field(&s, "resident_peak_bytes"),
            field(&s, "work_spent"),
            field(&s, "payload_spent")
        ),
        (344, 7882, 152)
    );
    let raw = std::fs::read(&out).unwrap();
    assert_eq!(&raw[..8], b"NVDENSE1");
    assert_eq!(raw.len(), 72);
    let (words, tail) = raw[24..].as_chunks::<8>();
    assert!(tail.is_empty());
    let vals = words.iter().copied().map(f64::from_le_bytes);
    for (x, y) in vals.zip([0.5, 0.5, 1., 1., 1., -1.]) {
        assert!((x - y).abs() < 2e-14);
    }
}
#[test]
fn n7d4b_r_actual_wide_non_cod_refusals_and_cap_prefix() {
    let d = Dir::new();
    let a = d.p("source.dense");
    let b = d.p("rhs.dense");
    file(&a, 2, 3, &A);
    file(&b, 2, 2, &B);
    let l = lim(32768, 100000, 32768);
    let i = [("A", a.as_path()), ("B", b.as_path())];
    for code in [
        "F=dense_qr(A); P=dense_qr_solve(A,F,B); X=qr_solution(P);",
        "F=dense_qr_ranked(A); P=dense_qr_solve(A,F,B); X=qr_solution(P);",
    ] {
        let e = calc_native_inputs_json(code, Some("X"), &i, None, l, &NO).unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_DENSE_QR_SHAPE", 0));
        assert_eq!(e.start, 2);
        assert_eq!(e.end, code.find(';').unwrap());
    }
    let over = CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,3)");
    let e = calc_native_inputs_json(&over, Some("X2"), &i, None, l, &NO).unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_DENSE_QR_SHAPE", 0));
    let short = CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,1)");
    let e = calc_native_inputs_json(&short, Some("X2"), &i, None, l, &NO).unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_QR_COD");
    let x = e.json();
    assert!(x.contains("\"code\":\"rank_capacity\""));
    assert_eq!(
        (
            field(&x, "need"),
            field(&x, "cap"),
            field(&x, "reserved_work"),
            field(&x, "qr_factor_calls"),
            field(&x, "cod_factor_calls")
        ),
        (2, 1, 0, 1, 0)
    );
}
