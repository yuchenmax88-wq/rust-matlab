use super::super::native_program::{ControlPhase, set_control_probe, set_function_compile_probe};
use super::*;
use crate::runtime_foundation::views_runtime::host::native_array_v1::NativeArrayHandleV1;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-c2-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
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
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
struct Guards;
impl Drop for Guards {
    fn drop(&mut self) {
        set_control_probe(None);
        set_function_compile_probe(None);
        set_probe(None);
    }
}
fn limit(b: u64, w: u128, p: u64, d: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: b,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: d,
        workers: 1,
    }
}
fn dense(p: &Path, n: u64, m: u64, x: &[f64]) {
    let mut b = b"NVDENSE1".to_vec();
    b.extend(n.to_le_bytes());
    b.extend(m.to_le_bytes());
    for v in x {
        b.extend(v.to_bits().to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn value(t: &str, k: &str) -> u128 {
    let key = format!("\"{k}\":");
    let s = t
        .split_once(&key)
        .unwrap_or_else(|| panic!("missing {k} {t}"))
        .1;
    let end = s.bytes().take_while(u8::is_ascii_digit).count();
    s[..end].parse().unwrap()
}
fn record(s: &mut NativeReplSession, q: &str) -> String {
    match s.submit(q, &AtomicBool::new(false)).unwrap() {
        TypedReplReply::Record(t) => t,
        v => panic!("{v:?}"),
    }
}
fn snapshot(s: &NativeReplSession) -> ResourceContextSnapshotV1 {
    s.context.snapshot().unwrap()
}
fn owner(
    s: &NativeReplSession,
    n: &str,
) -> crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1 {
    NativeArrayHandleV1::from_value(&s.session.bindings[n])
        .unwrap()
        .descriptor()
        .owner
}
fn clean(s: &NativeReplSession) {
    let a = snapshot(s);
    assert_eq!(
        (
            a.pending_bytes,
            a.disk_reserved,
            a.active_jobs,
            a.live_reservations,
            a.live_pin_slots,
            a.workers_held
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
fn context_price(l: ResourceLimitsV1, owners: u32, pins: u32) -> u64 {
    let slots = LedgerSlotsV1 {
        jobs: 1,
        owners,
        reservations: 1,
        pins,
        metadata_bytes: 256 * 1024 * 1024,
    };
    let q = quote_native_program_context_v1(ResourceRequestV1::ExplicitV1(l), slots).unwrap();
    assert_eq!(q.metadata.shell_bytes, 16384);
    assert_eq!(
        q.metadata.metadata_bytes,
        q.metadata.table_bytes + 16384 + 256 * u64::from(owners)
    );
    q.metadata.metadata_bytes
}

#[derive(Clone, Copy)]
struct Case {
    label: &'static str,
    source: &'static str,
    n: Option<f64>,
    b: bool,
    result: [f64; 3],
    peak: u64,
    owners: u32,
    work: u128,
    payload: u64,
    q: u64,
    actual_work: u128,
    program_work: u128,
    alloc: u128,
    kernels: u128,
    entries: u128,
    completed: u128,
    depth: u128,
    control_work: u128,
    repeats: u128,
    iterations: u128,
    reads: u128,
}
const CASES: &[Case] = &[
    Case {
        label: "eight_formal_same_owner",
        source: "function R=f(X1,X2,X3,X4,X5,X6,X7,X8);R=X8;end;Y=call(f,A,A,A,A,A,A,A,A);",
        n: None,
        b: false,
        result: [2.0, -4.0, 8.0],
        peak: 24,
        owners: 1,
        work: 14,
        payload: 24,
        q: 669001,
        actual_work: 14,
        program_work: 2,
        alloc: 1,
        kernels: 0,
        entries: 1,
        completed: 1,
        depth: 1,
        control_work: 2,
        repeats: 0,
        iterations: 0,
        reads: 0,
    },
    Case {
        label: "cold_only_huge_nested",
        source: "function R=f(X,N);R=X;repeat(N,18446744073709551615);repeat(N,18446744073709551615);R=scale_f64(R,2);end;end;end;Y=A;repeat(N,0);Y=call(f,Y,N);end;",
        n: Some(0.0),
        b: false,
        result: [2.0, -4.0, 8.0],
        peak: 32,
        owners: 2,
        work: 17,
        payload: 32,
        q: 771731,
        actual_work: 17,
        program_work: 2,
        alloc: 2,
        kernels: 0,
        entries: 0,
        completed: 0,
        depth: 0,
        control_work: 2,
        repeats: 1,
        iterations: 0,
        reads: 1,
    },
    Case {
        label: "id_alias",
        source: "function R=id(X);R=X;end;Y=call(id,A);",
        n: None,
        b: false,
        result: [2.0, -4.0, 8.0],
        peak: 24,
        owners: 1,
        work: 14,
        payload: 24,
        q: 290854,
        actual_work: 14,
        program_work: 2,
        alloc: 1,
        kernels: 0,
        entries: 1,
        completed: 1,
        depth: 1,
        control_work: 2,
        repeats: 0,
        iterations: 0,
        reads: 0,
    },
    Case {
        label: "two_local_scale",
        source: "function R=f(X);T=scale_f64(X,2);R=scale_f64(T,3);end;Y=call(f,A);",
        n: None,
        b: false,
        result: [12.0, -24.0, 48.0],
        peak: 72,
        owners: 3,
        work: 38,
        payload: 24,
        q: 367938,
        actual_work: 38,
        program_work: 26,
        alloc: 3,
        kernels: 2,
        entries: 1,
        completed: 1,
        depth: 1,
        control_work: 2,
        repeats: 0,
        iterations: 0,
        reads: 0,
    },
    Case {
        label: "shift_alias",
        source: "function R=f(X,Z);T=scale_f64(X,2);R=Z;end;Y=call(f,A,A);Y=call(f,A,B);",
        n: None,
        b: true,
        result: [1.0, 3.0, 5.0],
        peak: 72,
        owners: 3,
        work: 49,
        payload: 48,
        q: 550983,
        actual_work: 49,
        program_work: 28,
        alloc: 4,
        kernels: 2,
        entries: 2,
        completed: 2,
        depth: 1,
        control_work: 4,
        repeats: 0,
        iterations: 0,
        reads: 0,
    },
    Case {
        label: "nested_local_owner",
        source: "function R=f(X);T=scale_f64(X,2);R=call(g,T);end;function R=g(X);U=scale_f64(X,3);R=scale_f64(U,4);end;Y=call(f,A);",
        n: None,
        b: false,
        result: [48.0, -96.0, 192.0],
        peak: 96,
        owners: 4,
        work: 52,
        payload: 24,
        q: 702579,
        actual_work: 52,
        program_work: 40,
        alloc: 4,
        kernels: 3,
        entries: 2,
        completed: 2,
        depth: 2,
        control_work: 4,
        repeats: 0,
        iterations: 0,
        reads: 0,
    },
    Case {
        label: "cold_first_live",
        source: "function R=f(X);R=scale_f64(X,2);end;Y=A;repeat(N,0);Y=call(f,Y);end;Y=call(f,Y);",
        n: Some(0.0),
        b: false,
        result: [4.0, -8.0, 16.0],
        peak: 56,
        owners: 3,
        work: 31,
        payload: 32,
        q: 557649,
        actual_work: 31,
        program_work: 16,
        alloc: 3,
        kernels: 1,
        entries: 1,
        completed: 1,
        depth: 1,
        control_work: 4,
        repeats: 1,
        iterations: 0,
        reads: 1,
    },
    Case {
        label: "cold_only",
        source: "function R=f(X);R=scale_f64(X,2);end;Y=A;repeat(N,0);Y=call(f,Y);end;",
        n: Some(0.0),
        b: false,
        result: [2.0, -4.0, 8.0],
        peak: 32,
        owners: 2,
        work: 17,
        payload: 32,
        q: 434245,
        actual_work: 17,
        program_work: 2,
        alloc: 2,
        kernels: 0,
        entries: 0,
        completed: 0,
        depth: 0,
        control_work: 2,
        repeats: 1,
        iterations: 0,
        reads: 1,
    },
    Case {
        label: "repeat10001",
        source: "function R=f(X);R=scale_f64(X,-1);end;Y=A;repeat(N,10001);Y=call(f,Y);end;",
        n: Some(10001.0),
        b: false,
        result: [-2.0, 4.0, -8.0],
        peak: 80,
        owners: 4,
        work: 150032,
        payload: 32,
        q: 435530,
        actual_work: 150032,
        program_work: 150017,
        alloc: 10003,
        kernels: 10001,
        entries: 10001,
        completed: 10001,
        depth: 1,
        control_work: 30005,
        repeats: 1,
        iterations: 10001,
        reads: 1,
    },
];
const DEEP: &str = "function R=f1(X); R=call(f2,X); end;\nfunction R=f2(X); R=call(f3,X); end;\nfunction R=f3(X); R=call(f4,X); end;\nfunction R=f4(X); R=call(f5,X); end;\nfunction R=f5(X); R=call(f6,X); end;\nfunction R=f6(X); R=call(f7,X); end;\nfunction R=f7(X); R=call(f8,X); end;\nfunction R=f8(X); R=call(f9,X); end;\nfunction R=f9(X); R=call(f10,X); end;\nfunction R=f10(X); R=call(f11,X); end;\nfunction R=f11(X); R=call(f12,X); end;\nfunction R=f12(X); R=call(f13,X); end;\nfunction R=f13(X); R=call(f14,X); end;\nfunction R=f14(X); R=call(f15,X); end;\nfunction R=f15(X); R=call(f16,X); end;\nfunction R=f16(X); R=call(f17,X); end;\nfunction R=f17(X); R=call(f18,X); end;\nfunction R=f18(X); R=call(f19,X); end;\nfunction R=f19(X); R=call(f20,X); end;\nfunction R=f20(X); R=call(f21,X); end;\nfunction R=f21(X); R=call(f22,X); end;\nfunction R=f22(X); R=call(f23,X); end;\nfunction R=f23(X); R=call(f24,X); end;\nfunction R=f24(X); R=call(f25,X); end;\nfunction R=f25(X); R=call(f26,X); end;\nfunction R=f26(X); R=call(f27,X); end;\nfunction R=f27(X); R=call(f28,X); end;\nfunction R=f28(X); R=call(f29,X); end;\nfunction R=f29(X); R=call(f30,X); end;\nfunction R=f30(X); R=call(f31,X); end;\nfunction R=f31(X); R=call(f32,X); end;\nfunction R=f32(X); R=call(f33,X); end;\nfunction R=f33(X); R=X; end;\nBad=UNKNOWN; Y=call(f1,A);\n";
fn inputs(d: &Dir, c: Case, poison: bool) -> Vec<(&'static str, PathBuf)> {
    let a = d.path("a");
    dense(&a, 3, 1, &[if poison { f64::NAN } else { 2. }, -4., 8.]);
    let mut files = vec![("A", a)];
    if c.b {
        let b = d.path("b");
        dense(&b, 3, 1, &[1., 3., 5.]);
        files.push(("B", b));
    }
    if let Some(n) = c.n {
        let p = d.path("n");
        dense(&p, 1, 1, &[n]);
        files.push(("N", p));
    }
    files
}
fn fresh(
    c: Case,
    files: &[(&'static str, PathBuf)],
    l: ResourceLimitsV1,
    m: u64,
) -> Result<String, CalcDiagnostic> {
    let named: Vec<_> = files.iter().map(|(n, p)| (*n, p.as_path())).collect();
    super::super::run_named(
        c.source,
        Some("Y"),
        &named,
        None,
        NativeOutputFormatV1::NvDense1,
        l,
        m,
        &AtomicBool::new(false),
    )
}
fn expect_compile(c: Case, events: &[(usize, Span)]) {
    let n = if c.label == "nested_local_owner" {
        2
    } else {
        1
    };
    assert_eq!(events.len(), n, "{} compile count", c.label);
    for (i, span) in events {
        let start = c.source.match_indices("function ").nth(*i).unwrap().0;
        if c.label == "cold_only_huge_nested" {
            assert_eq!(
                *span,
                Span {
                    start,
                    end: c.source.find(";Y=A").unwrap()
                }
            );
        } else {
            assert_eq!(
                *span,
                Span {
                    start,
                    end: c.source[start..].find(";end").unwrap() + start + 4
                }
            );
        }
    }
    let ids: std::collections::BTreeSet<_> = events.iter().map(|(i, _)| *i).collect();
    assert_eq!(ids, (0..n).collect());
}
#[test]
fn c2_r_fresh_all_frozen_cases_and_caps() {
    for &c in CASES {
        let d = Dir::new();
        let files = inputs(&d, c, false);
        let l = limit(c.peak, c.work, c.payload, 0);
        let m = context_price(l, c.owners, 2) + c.q;
        let compiled = Arc::new(Mutex::new(Vec::new()));
        let cc = compiled.clone();
        set_function_compile_probe(Some(Box::new(move |i, s| cc.lock().unwrap().push((i, s)))));
        let max = Arc::new(Mutex::new((0u32, 0u64)));
        let mc = max.clone();
        let count = compiled.clone();
        set_control_probe(Some(Box::new(move |e, ctx, _| {
            assert_eq!(
                count.lock().unwrap().len(),
                if c.label == "nested_local_owner" {
                    2
                } else {
                    1
                },
                "compile during run"
            );
            let a = ctx.snapshot().unwrap();
            let mut m = mc.lock().unwrap();
            m.0 = m.0.max(a.live_owners);
            m.1 = m.1.max(a.committed_bytes + a.pending_bytes);
            if e.call_depth.is_none() {
                assert_eq!(e.function, None);
            }
        })));
        let g = Guards;
        let t = fresh(c, &files, l, m).unwrap_or_else(|e| panic!("{} {e:?}", c.label));
        drop(g);
        expect_compile(c, &compiled.lock().unwrap());
        assert_eq!(
            *max.lock().unwrap(),
            (c.owners, c.peak),
            "{} actual peak",
            c.label
        );
        for (k, v) in [
            ("work_spent", c.actual_work),
            ("kernels_started", c.kernels),
            ("accepted_allocations", c.alloc),
            ("resident_peak_bytes", c.peak.into()),
            ("payload_spent", c.payload.into()),
            ("program_metadata_bytes", c.q.into()),
            ("effective_metadata_bytes", m.into()),
            ("work_bound_credits", c.work),
            ("resident_bound_bytes", c.peak.into()),
            ("owner_bound_slots", c.owners.into()),
            ("call_entries", c.entries),
            ("call_completed", c.completed),
            ("max_call_depth", c.depth),
            ("work_credits", c.control_work),
            ("repeat_entries", c.repeats),
            ("repeat_iterations_started", c.iterations),
            ("repeat_iterations_completed", c.iterations),
            ("scalar_reads", c.reads),
        ] {
            assert_eq!(value(&t, k), v, "{} {k}", c.label);
        }
        let words = format!(
            "\"bits\":[{}]",
            c.result
                .iter()
                .map(|v| format!("\"{:016x}\"", v.to_bits()))
                .collect::<Vec<_>>()
                .join(",")
        );
        assert!(t.contains(&words), "{} result", c.label);
        let poison = inputs(&d, c, true);
        for (cap, metadata, code) in [
            (
                limit(c.peak - 1, c.work, c.payload, 0),
                m,
                "R_NATIVE_RESIDENT_LIMIT",
            ),
            (
                limit(c.peak, c.work - 1, c.payload, 0),
                m,
                "R_NATIVE_WORK_LIMIT",
            ),
            (
                limit(c.peak, c.work, c.payload - 1, 0),
                m,
                "R_NATIVE_PAYLOAD_LIMIT",
            ),
            (l, m - 1, "R_NATIVE_METADATA_LIMIT"),
        ] {
            let e = fresh(c, &poison, cap, metadata).unwrap_err();
            assert_eq!((e.code, e.kernels_started), (code, 0), "{}", c.label);
        }
        println!("C2 R fresh {} PASS", c.label);
    }
}
fn backing(s: &NativeReplSession, n: &str) -> NativeArrayHandleV1 {
    NativeArrayHandleV1::from_value(&s.session.bindings[n]).unwrap()
}
fn session(d: &Dir, c: Case, l: ResourceLimitsV1, m: u64) -> NativeReplSession {
    let files = inputs(d, c, false);
    let pairs: Vec<_> = files.iter().map(|(n, p)| (*n, p.as_path())).collect();
    NativeReplSession::new(l, c.owners, m, 8192, &pairs, &AtomicBool::new(false)).unwrap()
}
#[test]
fn c2_r_persistent_real_alias_and_metadata() {
    for label in [
        "eight_formal_same_owner",
        "id_alias",
        "shift_alias",
        "cold_only",
        "cold_only_huge_nested",
        "cold_first_live",
    ] {
        let c = *CASES.iter().find(|x| x.label == label).unwrap();
        let d = Dir::new();
        let l = limit(c.peak, 100000, c.payload, 0);
        let ctx = context_price(l, c.owners, 3);
        let mut s = session(&d, c, l, ctx + c.q);
        let before = snapshot(&s);
        let original = backing(&s, if c.b { "B" } else { "A" });
        let t = record(&mut s, c.source);
        assert_eq!(value(&t, "program_metadata_bytes"), c.q.into());
        assert_eq!(value(&t, "operation_work_spent"), c.program_work);
        if label != "cold_first_live" {
            assert!(
                backing(&s, "Y").same_backing(&original),
                "{label} true alias"
            );
        }
        assert_eq!(snapshot(&s).metadata_bytes, before.metadata_bytes);
        drop(original);
        clean(&s);
        let mut s = session(&d, c, l, ctx + c.q - 1);
        let before = snapshot(&s);
        let old = owner(&s, "A");
        let events = Arc::new(Mutex::new(Vec::new()));
        let a = events.clone();
        set_probe(Some(Box::new(move |e, _, _| a.lock().unwrap().push(e))));
        let g = Guards;
        let e = s.submit(c.source, &AtomicBool::new(false)).unwrap_err();
        drop(g);
        assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
        assert_eq!(snapshot(&s), before);
        assert_eq!(owner(&s, "A"), old);
        assert!(!s.session.bindings.contains_key("Y"));
        assert!(!events.lock().unwrap().iter().any(|e| matches!(
            e,
            SessionEvent::BeforeRequestJob | SessionEvent::AfterRequestJob
        )));
        clean(&s);
        println!("C2 R persistent {label} PASS");
    }
}
#[test]
fn c2_r_nested_all_twelve_cancel_cuts() {
    use ControlPhase::*;
    let c = *CASES
        .iter()
        .find(|x| x.label == "nested_local_owner")
        .unwrap();
    let cuts = [
        (
            BeforeCallDispatch,
            Span {
                start: 103,
                end: 114,
            },
            Span { start: 0, end: 48 },
            0u8,
            0usize,
            0u128,
            24u64,
            1u32,
        ),
        (
            AfterCallDebit,
            Span {
                start: 103,
                end: 114,
            },
            Span { start: 0, end: 48 },
            0u8,
            0usize,
            1u128,
            24u64,
            1u32,
        ),
        (
            AfterCallPush,
            Span {
                start: 103,
                end: 114,
            },
            Span { start: 0, end: 48 },
            1u8,
            0usize,
            1u128,
            24u64,
            1u32,
        ),
        (
            BeforeCallDispatch,
            Span { start: 33, end: 44 },
            Span {
                start: 49,
                end: 102,
            },
            1u8,
            1usize,
            13u128,
            48u64,
            2u32,
        ),
        (
            AfterCallDebit,
            Span { start: 33, end: 44 },
            Span {
                start: 49,
                end: 102,
            },
            1u8,
            1usize,
            14u128,
            48u64,
            2u32,
        ),
        (
            AfterCallPush,
            Span { start: 33, end: 44 },
            Span {
                start: 49,
                end: 102,
            },
            2u8,
            1usize,
            14u128,
            48u64,
            2u32,
        ),
        (
            BeforeReturn,
            Span { start: 33, end: 44 },
            Span {
                start: 49,
                end: 102,
            },
            2u8,
            3usize,
            38u128,
            96u64,
            4u32,
        ),
        (
            AfterReturnDebit,
            Span { start: 33, end: 44 },
            Span {
                start: 49,
                end: 102,
            },
            2u8,
            3usize,
            39u128,
            96u64,
            4u32,
        ),
        (
            AfterCallPop,
            Span { start: 33, end: 44 },
            Span {
                start: 49,
                end: 102,
            },
            1u8,
            3usize,
            39u128,
            72u64,
            3u32,
        ),
        (
            BeforeReturn,
            Span {
                start: 103,
                end: 114,
            },
            Span { start: 0, end: 48 },
            1u8,
            3usize,
            39u128,
            72u64,
            3u32,
        ),
        (
            AfterReturnDebit,
            Span {
                start: 103,
                end: 114,
            },
            Span { start: 0, end: 48 },
            1u8,
            3usize,
            40u128,
            72u64,
            3u32,
        ),
        (
            AfterCallPop,
            Span {
                start: 103,
                end: 114,
            },
            Span { start: 0, end: 48 },
            0u8,
            3usize,
            40u128,
            48u64,
            2u32,
        ),
    ];
    for (i, (phase, node, fun, depth, k, paid, bytes, owners)) in cuts.into_iter().enumerate() {
        let d = Dir::new();
        let l = limit(c.peak, 10000, c.payload, 0);
        let mut s = session(&d, c, l, 2_000_000);
        let prior = snapshot(&s);
        let old = backing(&s, "A");
        let seen = Arc::new(Mutex::new(Vec::new()));
        let a = seen.clone();
        set_control_probe(Some(Box::new(move |e, ctx, cancel| {
            if e.phase == phase && e.node == node {
                let ss = ctx.snapshot().unwrap();
                assert_eq!(
                    (e.function, e.call_depth, e.kernels_started),
                    (Some(fun), Some(depth), k)
                );
                assert_eq!(
                    (e.operand, e.operand_span, e.iteration, e.raw_bits),
                    (None, None, None, None)
                );
                assert_eq!(
                    (
                        ss.work_spent - prior.work_spent,
                        ss.committed_bytes,
                        ss.live_owners
                    ),
                    (paid, bytes, owners)
                );
                a.lock()
                    .unwrap()
                    .push(ss.accepted_allocations - prior.accepted_allocations);
                cancel.store(true, Ordering::Release);
            }
        })));
        let g = Guards;
        let e = s.submit(c.source, &AtomicBool::new(false)).unwrap_err();
        drop(g);
        assert_eq!((e.code, e.kernels_started), ("R_CANCELLED", k), "cut {i}");
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0], k as u64);
        let after = snapshot(&s);
        assert_eq!(
            (
                after.work_spent - prior.work_spent,
                after.accepted_allocations - prior.accepted_allocations
            ),
            (paid, seen[0])
        );
        assert_eq!(
            (
                after.committed_bytes,
                after.live_owners,
                after.payload_spent
            ),
            (24, 1, prior.payload_spent)
        );
        assert!(backing(&s, "A").same_backing(&old));
        assert!(!s.session.bindings.contains_key("Y"));
        clean(&s);
        let t = record(&mut s, c.source);
        assert_eq!(value(&t, "operation_work_spent"), 40);
        assert_eq!(value(&t, "call_completed"), 2);
        assert!(backing(&s, "A").same_backing(&old));
        assert_eq!(snapshot(&s).committed_bytes, 48);
        clean(&s);
        println!("C2 R cut {i} PASS");
    }
}
#[test]
fn c2_r_depth_precedes_unknown_and_ingress() {
    let c = Case {
        source: DEEP,
        ..CASES[0]
    };
    let d = Dir::new();
    let files = inputs(&d, c, true);
    let l = limit(8192, 1000000, 24, 0);
    let count = Arc::new(Mutex::new(0usize));
    let copy = count.clone();
    set_function_compile_probe(Some(Box::new(move |_, _| *copy.lock().unwrap() += 1)));
    let g = Guards;
    let e = fresh(c, &files, l, 256 * 1024 * 1024).unwrap_err();
    drop(g);
    assert_eq!(
        (e.code, e.stage, e.start, e.end, e.kernels_started),
        ("R_CONTROL_DEPTH", "compile", 1275, 1279, 0)
    );
    assert_eq!(*count.lock().unwrap(), 0);
    let mut s = session(&d, c, l, 256 * 1024 * 1024);
    let before = snapshot(&s);
    let old = backing(&s, "A");
    let events = Arc::new(Mutex::new(Vec::new()));
    let a = events.clone();
    let copy = count.clone();
    set_function_compile_probe(Some(Box::new(move |_, _| *copy.lock().unwrap() += 1)));
    set_probe(Some(Box::new(move |e, _, _| a.lock().unwrap().push(e))));
    let g = Guards;
    let e = s.submit(DEEP, &AtomicBool::new(false)).unwrap_err();
    drop(g);
    assert_eq!(
        (e.code, e.stage, e.start, e.end, e.kernels_started),
        ("R_CONTROL_DEPTH", "compile", 1275, 1279, 0)
    );
    assert_eq!(*count.lock().unwrap(), 0);
    assert_eq!(snapshot(&s), before);
    assert!(backing(&s, "A").same_backing(&old));
    assert!(!s.session.bindings.contains_key("Y"));
    assert!(!events.lock().unwrap().iter().any(|e| matches!(
        e,
        SessionEvent::BeforeRequestJob | SessionEvent::AfterRequestJob
    )));
    clean(&s);
}
#[test]
fn c2_r_max_width_metadata_independent_of_dynamic_bound() {
    let old = *CASES.iter().find(|c| c.label == "repeat10001").unwrap();
    // Frozen equal-width MAX comparison: actual N remains 10001.
    let c = Case {
        source: "function R=f(X);R=scale_f64(X,-1);end;Y=A;repeat(N,99999);Y=call(f,Y);end;",
        work: 1500002,
        ..old
    };
    let d = Dir::new();
    let files = inputs(&d, c, false);
    let l = limit(c.peak, c.work, c.payload, 0);
    let m = context_price(l, c.owners, 2) + c.q;
    let compiled = Arc::new(Mutex::new(Vec::new()));
    let cc = compiled.clone();
    set_function_compile_probe(Some(Box::new(move |i, s| cc.lock().unwrap().push((i, s)))));
    let g = Guards;
    let t = fresh(c, &files, l, m).unwrap();
    drop(g);
    expect_compile(c, &compiled.lock().unwrap());
    assert_eq!(value(&t, "program_metadata_bytes"), 435530);
    assert_eq!(value(&t, "work_bound_credits"), 1500002);
    assert_eq!(value(&t, "work_spent"), 150032);
    assert_eq!(value(&t, "call_completed"), 10001);
}
