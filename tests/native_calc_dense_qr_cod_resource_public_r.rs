//! Actual primary COD dynamic rank, bounded resource, wire and publication.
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
const A: [f64; 12] = [0., 4., 0., 0., 0., 0., 2., 0., 0., 4., 0., 0.];
const B: [f64; 8] = [3., 4., 2., 0., -4., 8., -2., 0.];
const Z: [f64; 12] = [-0.; 12];
const ZB: [f64; 8] = [3., 4., 0., 0., 0., 0., 0., 2.];
const CODE: &str = "F=dense_qr_ranked(A); G=F; C=qr_cod_factor(A,G); D=C; P=qr_cod_solve(A,F,D,B); Q=P; X=qr_solution(P); R=qr_residual(Q); X2=qr_solution(Q); R2=qr_residual(P); out=X2+R2;";
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "ruat-n7d3b-r-{}-{}",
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
fn n7d3b_r_actual_cap_default_vs_explicit_and_exact_admission() {
    let d = Dir::new();
    let a = d.path("rank2-source.dense");
    let b = d.path("rhs-data.dense");
    file(&a, 4, 3, &A);
    file(&b, 4, 2, &B);
    let i = [("A", a.as_path()), ("B", b.as_path())];
    for (code, cap, res, work) in [
        (CODE.to_string(), 3, 536, 9227),
        (
            CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,2)"),
            2,
            496,
            8721,
        ),
    ] {
        let s = calc_native_inputs_json(&code, Some("out"), &i, None, lim(res, work, 160), &NO)
            .unwrap();
        assert!(s.contains("\"plan\":\"native-dense-qr-cod-v1\""));
        for (x, y) in bits(&s)
            .into_iter()
            .map(f64::from_bits)
            .zip([3.5, 4., 3.5, 5., 3., 5.])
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
            ("resident_peak_bytes", 496),
            ("accepted_allocations", 12),
            ("work_spent", 8721),
            ("payload_spent", 160),
        ] {
            assert_eq!(field(&s, k), v, "{k}");
        }
        let (f, c, q) = ops(&s);
        assert_eq!(field(f, "reserved_work"), 3476);
        assert_eq!(field(c, "rank_capacity"), cap);
        assert_eq!(field(c, "reserved_work"), 2800);
        assert_eq!(field(c, "stored_reads"), 10);
        assert_eq!(field(c, "implicit_zero_reads"), 2);
        assert!(!c.contains("\"secondary_receipt\":null"));
        assert_eq!(field(q, "reserved_work"), 2325);
        assert_eq!(field(q, "distinct_input_bytes"), 384);
        assert_eq!(field(q, "forward_rows_completed"), 4);
        assert_eq!(field(q, "back_rows_completed"), 0);
        assert_eq!(field(q, "cod_scatter_words"), 6);
        for (l, k) in [
            (lim(res - 1, work, 160), "R_NATIVE_RESIDENT_LIMIT"),
            (lim(res, work - 1, 160), "R_NATIVE_WORK_LIMIT"),
            (lim(res, work, 159), "R_NATIVE_PAYLOAD_LIMIT"),
        ] {
            let e = calc_native_inputs_json(&code, Some("out"), &i, None, l, &NO).unwrap_err();
            assert_eq!((e.code, e.kernels_started), (k, 0));
        }
        let m = field(&s, "effective_metadata_bytes") as u64;
        let e = calc_native_inputs_with_format_and_metadata_json(
            &code,
            Some("out"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            lim(res, work, 160),
            m - 1,
            &NO,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
        assert_eq!(
            s,
            calc_native_inputs_with_format_and_metadata_json(
                &code,
                Some("out"),
                &i,
                None,
                NativeOutputFormatV1::NvDense1,
                lim(res, work, 160),
                m,
                &NO
            )
            .unwrap()
        );
        let bound = usize::try_from(field(&s, "response_bound_bytes")).unwrap();
        let mut p = NativePresentationLimitsV1::CLI;
        p.response_bytes = bound - 1;
        let e = calc_native_inputs_presented_json(
            &code,
            Some("out"),
            &i,
            None,
            NativeOutputFormatV1::NvDense1,
            lim(res, work, 160),
            m,
            p,
            &NO,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R5_RESPONSE_RESOURCE", 0));
        p.response_bytes = bound;
        assert_eq!(
            s,
            calc_native_inputs_presented_json(
                &code,
                Some("out"),
                &i,
                None,
                NativeOutputFormatV1::NvDense1,
                lim(res, work, 160),
                m,
                p,
                &NO
            )
            .unwrap()
        );
    }
}
#[test]
fn n7d3b_r_actual_zero_cap_no_secondary_numeric_owner() {
    let d = Dir::new();
    let a = d.path("zero-source.dense");
    let b = d.path("zero-rhs.dense");
    file(&a, 4, 3, &Z);
    file(&b, 4, 2, &ZB);
    let i = [("A", a.as_path()), ("B", b.as_path())];
    let code = CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,0)");
    let s =
        calc_native_inputs_json(&code, Some("out"), &i, None, lim(416, 5679, 160), &NO).unwrap();
    assert_eq!(bits(&s), [5.0f64, 5., 5., 2., 2., 2.].map(f64::to_bits));
    for (k, v) in [
        ("qr_factor_calls", 1),
        ("cod_factor_calls", 1),
        ("cod_solve_calls", 1),
        ("resident_peak_bytes", 416),
        ("accepted_allocations", 9),
        ("work_spent", 5679),
        ("payload_spent", 160),
    ] {
        assert_eq!(field(&s, k), v);
    }
    let (_, c, q) = ops(&s);
    assert_eq!(field(c, "rank_capacity"), 0);
    assert_eq!(field(c, "reserved_work"), 64);
    assert!(c.contains("\"secondary\":null") && c.contains("\"secondary_receipt\":null"));
    assert!(q.contains("\"secondary\":null"));
    assert_eq!(field(q, "reserved_work"), 2019);
    for k in [
        "gather_words",
        "forward_rows_completed",
        "secondary_decisions",
        "copy_words",
        "cod_scatter_words",
        "back_rows_completed",
        "scatter_words",
    ] {
        assert_eq!(field(q, k), 0);
    }
    let s2 =
        calc_native_inputs_json(CODE, Some("out"), &i, None, lim(536, 9227, 160), &NO).unwrap();
    assert_eq!(field(&s2, "accepted_allocations"), 9);
    assert_eq!(field(&s2, "work_spent"), 5679);
    assert_eq!(field(&s2, "resident_peak_bytes"), 416);
    assert_eq!(field(ops(&s2).1, "rank_capacity"), 3);
}
#[test]
fn n7d3b_r_actual_rank_cap_wrong_source_and_scope_prefix_no_publication() {
    let d = Dir::new();
    let a = d.path("source-A.dense");
    let b = d.path("source-B.dense");
    let z = d.path("equal-distinct-A.dense");
    file(&a, 4, 3, &A);
    file(&z, 4, 3, &A);
    file(&b, 4, 2, &B);
    let out = d.path("never-published.nvdense");
    let mut l = lim(8192, 100000, 8192);
    l.disk_bytes = 8192;
    let code = CODE.replace("qr_cod_factor(A,G)", "qr_cod_factor(A,G,1)");
    let e = calc_native_inputs_json(
        &code,
        Some("out"),
        &[("A", a.as_path()), ("B", b.as_path())],
        Some(&out),
        l,
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_QR_COD");
    let j = e.json();
    assert!(
        j.contains("\"qr_detail\":")
            && j.contains("\"operation\":\"cod_factor\"")
            && j.contains("\"stage\":\"source\"")
            && j.contains("\"cod_stage\":\"factor\"")
            && j.contains("\"code\":\"rank_capacity\"")
    );
    assert_eq!(field(&j, "rank_capacity"), 1);
    assert_eq!(field(&j, "need"), 2);
    assert_eq!(field(&j, "cap"), 1);
    assert_eq!(field(&j, "qr_factor_calls"), 1);
    assert_eq!(field(&j, "cod_factor_calls"), 0);
    assert_eq!(field(&j, "cod_solve_calls"), 0);
    assert_eq!(field(&j, "reserved_work"), 0);
    assert!(!out.exists());
    let mut l0 = l;
    l0.disk_bytes = 0;
    let s =
        "F=dense_qr_ranked(A); C=qr_cod_factor(Z,F,0); P=qr_cod_solve(A,F,C,B); X=qr_solution(P);";
    let e = calc_native_inputs_json(
        s,
        Some("X"),
        &[("A", a.as_path()), ("B", b.as_path()), ("Z", z.as_path())],
        None,
        l0,
        &NO,
    )
    .unwrap_err();
    assert_eq!(e.code, "R_NATIVE_DENSE_QR_COD");
    let j = e.json();
    assert!(j.contains("wrong_source"));
    assert_eq!(field(&j, "reserved_work"), 0);
    assert_eq!(field(&j, "cod_factor_calls"), 0);
    for s in [
        "F=dense_qr_ranked(A); C=qr_cod_factor(A,F,2); Q=dense_qr_solve(A,F,B); P=qr_cod_solve(A,F,C,B); X=qr_solution(P);",
        "F=dense_qr_ranked(A); G=dense_qr(A); C=qr_cod_factor(A,F,2); P=qr_cod_solve(A,F,C,B); X=qr_solution(P);",
        "F=dense_qr_ranked(A); C=qr_cod_factor(A,F,2); P=qr_cod_solve(A,F,C,B); X=C;",
    ] {
        let e = calc_native_inputs_json(
            s,
            Some("X"),
            &[("A", a.as_path()), ("B", b.as_path())],
            None,
            l0,
            &NO,
        )
        .unwrap_err();
        assert_eq!(
            (e.code, e.kernels_started),
            ("R_NATIVE_DENSE_QR_COD_SCOPE", 0)
        );
    }
    for literal in [
        "+2",
        "-2",
        "2.0",
        "2e0",
        "1+1",
        "2*1",
        "K",
        "18446744073709551616",
        "4",
    ] {
        let s = CODE.replace(
            "qr_cod_factor(A,G)",
            &format!("qr_cod_factor(A,G,{literal})"),
        );
        let e = calc_native_inputs_json(
            &s,
            Some("out"),
            &[("A", a.as_path()), ("B", b.as_path())],
            None,
            l0,
            &NO,
        )
        .unwrap_err();
        assert_eq!(e.kernels_started, 0, "{literal}");
    }
}
