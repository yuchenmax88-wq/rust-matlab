use super::super::builder::{self, DraftDefinitionV1, DraftPieceV1, DraftSeqV1, DraftTapeV1};
use super::super::sealed::{self, VerifiedMixedPlanV1};
use super::*;
use crate::runtime_foundation::views_runtime::region_execution::observer::{
    self as region_observer, Counts,
};
use std::sync::Weak;

type Words = &'static [(&'static str, &'static [u64])];
struct Case {
    name: &'static str,
    graph: &'static str,
    mode: &'static str,
    max: u64,
    count: u64,
    share_ab: bool,
    share_nz: bool,
    external: &'static [u64],
    input: Words,
    output: Words,
    choices: &'static [bool],
    counts: &'static [(&'static str, u64)],
}
fn seq(p: impl IntoIterator<Item = DraftPieceV1>) -> DraftSeqV1 {
    let mut s = DraftSeqV1::new();
    for p in p {
        s.push(p).unwrap();
    }
    s
}
fn build(c: &Case) -> VerifiedMixedPlanV1 {
    let mut tape = DraftTapeV1::new();
    let (root, child, sp) = if c.graph == "M1" {
        let raws = [
            "% B0 (root)\nSaved=X; M=B; P=Z;",
            "% B2 (root)\nP=gemm_f64(H,X);",
            "% B4 (root, true arm)\nM=A;",
            "% B5 (root, false arm)\nM=B;",
            "% B8 (root)\nY=X;",
            "% F0 (child)\nR=gemm_f64(U,V);",
        ];
        let [a, b, y, n, e, f] = raws.map(|s| tape.numeric(s).unwrap());
        let branch = DraftPieceV1::if_else("P", "Z", seq([y]), seq([n])).unwrap();
        let call = DraftPieceV1::call("step", &["M", "X"], "X").unwrap();
        let repeat = DraftPieceV1::repeat("N", c.max, seq([b, branch, call])).unwrap();
        let view = c.mode != "owned";
        let sp = [
            ("A", [2, 2], 32, false),
            ("B", [2, 2], 32, false),
            ("H", [1, 2], 16, false),
            ("X", [2, 1], if view { 32 } else { 16 }, view),
            ("Z", [1, 1], 8, false),
            ("N", [1, 1], 8, false),
        ]
        .into_iter()
        .map(|(n, s, b, v)| InputSpec::dense(n, s, b, v))
        .collect::<Vec<_>>();
        (seq([a, repeat, e]), f, sp)
    } else {
        let f = tape.numeric("% child\r\nR = gemm_f64(V,U);\r\n").unwrap();
        let a = tape
            .numeric(if c.graph == "ALT-SPLIT" {
                "Saved = X;"
            } else {
                "Saved = X; P = Z;\r\n% pre tail"
            })
            .unwrap();
        let mut root = seq([a]);
        if c.graph == "ALT-SPLIT" {
            root.push(tape.numeric("P = Z;\r\n% pre tail").unwrap())
                .unwrap();
        }
        let b = tape.numeric("  P = gemm_f64(H, X); \r\n").unwrap();
        let e = tape.numeric("Y=X; % return root").unwrap();
        let branch = DraftPieceV1::if_else(
            "P",
            "Z",
            seq([DraftPieceV1::call("step", &["K", "X"], "X").unwrap()]),
            seq([DraftPieceV1::identity()]),
        )
        .unwrap();
        root.push(DraftPieceV1::repeat("N", c.max, seq([b, branch])).unwrap())
            .unwrap();
        root.push(e).unwrap();
        let sp = [
            ("H", [1, 3], 24),
            ("X", [3, 1], 24),
            ("K", [1, 1], 8),
            ("Z", [1, 1], 8),
            ("N", [1, 1], 8),
        ]
        .into_iter()
        .map(|(n, s, b)| InputSpec::dense(n, s, b, false))
        .collect::<Vec<_>>();
        (root, f, sp)
    };
    sealed::seal(
        builder::finish(
            tape,
            root,
            DraftDefinitionV1::new("step", &["U", "V"], "R", seq([child])).unwrap(),
            &sp,
        )
        .unwrap(),
    )
    .unwrap()
}
fn handle(axes: [u64; 2], bits: &[u64]) -> Handle {
    Handle::dense(axes, bits.iter().copied().map(f64::from_bits).collect()).unwrap()
}
fn bits(h: &Handle) -> Vec<u64> {
    h.as_f64().unwrap().iter().map(|x| x.to_bits()).collect()
}
fn inputs(c: &Case) -> (Vec<(String, Handle)>, Option<Handle>) {
    let mut v = c
        .input
        .iter()
        .map(|(n, b)| {
            let shape = match (c.graph, *n) {
                ("M1", "A" | "B") => [2, 2],
                ("M1", "H") => [1, 2],
                ("M1", "X") => [2, 1],
                (_, "H") => [1, 3],
                (_, "X") => [3, 1],
                _ => [1, 1],
            };
            (n.to_string(), handle(shape, b))
        })
        .collect::<Vec<_>>();
    let idx = |n: &str| v.iter().position(|(s, _)| s == n).unwrap();
    let z = idx("Z");
    let n = idx("N");
    let x = idx("X");
    if c.share_nz {
        v[n].1 = v[z].1.clone();
    }
    if c.share_ab {
        let a = v.iter().position(|(n, _)| n == "A").unwrap();
        let b = v.iter().position(|(n, _)| n == "B").unwrap();
        v[b].1 = v[a].1.clone();
    }
    let mut parent = None;
    match c.mode {
        "view-A2" => {
            let a = v.iter().position(|(n, _)| n == "A").unwrap();
            v[x].1 = v[a].1.column(2).unwrap();
        }
        "external-view2" => {
            let a = handle([2, 2], c.external);
            v[x].1 = a.column(2).unwrap();
            parent = Some(a);
        }
        _ => {}
    }
    for (n, h) in &v {
        assert_eq!(bits(h), c.input.iter().find(|(k, _)| *k == n).unwrap().1);
    }
    (v, parent)
}
struct Measure<T> {
    attempt: T,
    counters: SinkObservations,
    vm: Counts,
    probes: Vec<Probe>,
    weak: Vec<Weak<Value>>,
}
fn reset_measure() {
    take_sink_observations();
    region_observer::take();
    take_compiler_observations();
    take_source_ownership_count();
    take_control_issues();
}
fn finish_measure<T>(attempt: T, probes: Vec<Probe>, weak: Vec<Weak<Value>>) -> Measure<T> {
    let counters = take_sink_observations();
    let vm = region_observer::take();
    let (issues, lowers, _) = take_compiler_observations();
    assert_eq!((issues, lowers), (0, 0));
    assert_eq!(take_source_ownership_count(), 0);
    assert_eq!(take_control_issues(), 0);
    Measure {
        attempt,
        counters,
        vm,
        probes,
        weak,
    }
}
fn recorded(
    p: &VerifiedMixedPlanV1,
    v: &[(String, Handle)],
    stop: Option<usize>,
    l: JobLimits,
    ctl: ControlLimits,
) -> Measure<Attempt> {
    let mut probes = Vec::with_capacity(p.template().probe_rows as usize + 1);
    let mut weak = Vec::with_capacity((p.template().census.cuts * p.template().max_h) as usize);
    reset_measure();
    let a = run_verified(
        p,
        v,
        l,
        ctl,
        &mut |x| {
            assert!(probes.len() < probes.capacity());
            probes.push(x);
            stop == Some(probes.len())
        },
        &mut |header, refs| {
            // Independent callback examines actual borrowed roots; never the
            // runtime's live_numeric_backing or completed result inference.
            let mut live = 0;
            for (i, r) in refs.iter().enumerate() {
                if !refs[..i]
                    .iter()
                    .any(|p| Arc::ptr_eq(r.value, p.value) || r.value.shares_dense_backing(p.value))
                {
                    live += capacity(r.value).unwrap();
                }
                if !v.iter().any(|(_, h)| Arc::ptr_eq(&h.0, r.value)) {
                    assert!(weak.len() < weak.capacity());
                    weak.push(Arc::downgrade(r.value));
                }
            }
            assert_eq!(live, header.live_bytes);
        },
    );
    finish_measure(a, probes, weak)
}
fn quiet(
    p: &VerifiedMixedPlanV1,
    v: &[(String, Handle)],
    stop: Option<usize>,
    l: JobLimits,
    ctl: ControlLimits,
) -> Measure<QuietAttempt> {
    let mut probes = Vec::with_capacity(p.template().probe_rows as usize + 1);
    reset_measure();
    let a = run_quiet_verified(p, v, l, ctl, &mut |x| {
        assert!(probes.len() < probes.capacity());
        probes.push(x);
        stop == Some(probes.len())
    });
    finish_measure(a, probes, Vec::new())
}
fn optional_zero(o: SinkObservations) {
    assert_eq!(
        [
            o.record_initial,
            o.record_reserve,
            o.record_push,
            o.record_probe_rows,
            o.record_transition_rows,
            o.record_abort_rows,
            o.record_cuts,
            o.reference_arrays,
            o.alias_pair_checks,
            o.alias_rows,
            o.cut_headers,
            o.cut_callbacks,
            o.allocation_calls,
            o.row_capacity,
            o.cut_capacity,
            o.alias_capacity
        ],
        [0; 16]
    );
}
fn common(o: SinkObservations) -> [usize; 12] {
    [
        o.attempts,
        o.raw_admissions,
        o.verified_admissions,
        o.driver_calls,
        o.numeric_dispatches,
        o.probe_entries,
        o.transition_entries,
        o.cut_entries,
        o.live_calls,
        o.layout_checks,
        o.successful_cuts,
        o.cut_candidates,
    ]
}
fn compare_pair(a: &Measure<Attempt>, b: &Measure<QuietAttempt>, fixed: usize) {
    assert_eq!(a.probes, b.probes);
    assert_eq!(a.vm, b.vm);
    assert_eq!(common(a.counters), common(b.counters));
    assert_eq!(a.counters.cut_references, b.counters.cut_references);
    assert_eq!(a.attempt.evidence, b.attempt.evidence);
    optional_zero(b.counters);
    let t = &a.attempt.trace;
    let s = b.attempt.scalars;
    assert_eq!(s.rows, t.rows.len());
    assert_eq!(s.probes, a.probes.len());
    assert_eq!(
        s.transitions,
        t.rows
            .iter()
            .filter(|r| matches!(r, Row::Transition { .. }))
            .count()
    );
    assert_eq!(s.cuts, t.cuts.len());
    assert_eq!(s.references, t.aliases.len());
    assert_eq!(
        s.candidates,
        t.cuts
            .iter()
            .map(|c| c.count as usize - fixed)
            .sum::<usize>()
    );
    assert_eq!(
        (b.counters.live_calls, b.counters.layout_checks),
        (s.cuts, s.references)
    );
    assert_eq!(a.counters.record_initial, 1);
    assert_eq!(a.counters.record_push, s.rows);
    assert_eq!(
        (
            a.counters.cut_headers,
            a.counters.cut_callbacks,
            a.counters.alias_rows,
            a.counters.reference_arrays
        ),
        (s.cuts, s.cuts, s.references, s.cuts)
    );
    assert!(a.counters.row_capacity >= s.rows);
    if a.counters.driver_calls == 0 {
        assert_eq!(a.counters.allocation_calls, 1);
    } else {
        assert_eq!(a.counters.allocation_calls, 4);
    }
    match (&a.attempt.result, &b.attempt.result) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a.receipt, b.receipt);
            assert!(a.bindings.keys().eq(b.bindings.keys()));
            for (n, h) in &a.bindings {
                assert_eq!(bits(h), bits(&b.bindings[n]));
            }
        }
        (Err(a), Err(b)) => assert_eq!(a, b),
        _ => panic!("observation changed the result"),
    }
}
fn expected_values(
    c: &Case,
    a: &Measure<Attempt>,
    q: &Measure<QuietAttempt>,
    v: &[(String, Handle)],
) {
    let result = a.attempt.result.as_ref().unwrap();
    let r = &result.receipt;
    let p = r.progress;
    let st = r.storage;
    assert_eq!(result.bindings.len(), c.output.len());
    for (n, raw) in c.output {
        assert_eq!(bits(&result.bindings[*n]), *raw, "{} {n}", c.name);
    }
    assert_eq!(
        a.probes.iter().filter_map(|p| p.choice).collect::<Vec<_>>(),
        c.choices
    );
    let s = q.attempt.scalars;
    for &(key, want) in c.counts {
        let got = match key {
            "kernels" => p.kernels as u64,
            "regions" => p.regions as u64,
            "region_entries" => a.vm.entries as u64,
            "region_evals" => a.vm.evals as u64,
            "region_bindings" => a.vm.bindings as u64,
            "region_inserts" => a.vm.inserts as u64,
            "calls_started" => p.started as u64,
            "calls_returned" => p.returned as u64,
            "predicates" => p.predicates as u64,
            "latches" => p.latches,
            "max_depth" => p.max_depth as u64,
            "probes" => s.probes as u64,
            "transitions" => s.transitions as u64,
            "recorded_rows" => s.rows as u64,
            "census_cuts" => s.cuts as u64,
            "census_candidates" => s.candidates as u64,
            "recorded_aliases" => s.references as u64,
            "peak" => p.peak,
            "final_live" => p.final_live,
            "created_dense_buffers" => st.created_dense_buffers as u64,
            "created_dense_capacity" => st.created_dense_capacity,
            "gemm_calls" => st.gemm_calls as u64,
            "gemm_work" => st.gemm_work,
            "gemm_borrowed_bytes" => st.gemm_borrowed_bytes,
            "gemm_output_bytes" => st.gemm_output_bytes,
            "gemm_coeff_sum" => st.gemm_coeff_sum,
            _ => panic!("unknown frozen count {key}"),
        };
        assert_eq!(got, want, "{} {key}", c.name);
    }
    assert_eq!(
        (
            st.gemm_input_copy_bytes,
            st.view_numeric_bytes_copied,
            p.frame_copy_bytes,
            p.return_copy_bytes
        ),
        (0, 0, 0, 0)
    );
    for result in [result, q.attempt.result.as_ref().unwrap()] {
        let original = &v.iter().find(|(n, _)| n == "X").unwrap().1;
        assert!(result.bindings["Saved"].same_handle(original));
        assert!(result.bindings["X"].same_handle(&result.bindings["Y"]));
        if c.count == 0 {
            assert!(result.bindings["X"].same_handle(original));
            assert!(result.bindings["P"].same_handle(&v.iter().find(|(n, _)| n == "Z").unwrap().1));
        }
    }
}
fn roots(v: &[(String, Handle)]) -> usize {
    v.iter()
        .enumerate()
        .filter(|(i, (_, h))| !v[..*i].iter().any(|(_, p)| p.shares_backing(h)))
        .count()
}
fn release(
    a: Measure<Attempt>,
    b: Measure<QuietAttempt>,
    v: &[(String, Handle)],
    strong: &[usize],
) {
    let weak = a.weak;
    drop(a.attempt);
    drop(b.attempt);
    assert!(weak.iter().all(|w| w.upgrade().is_none()));
    for ((_, h), &count) in v.iter().zip(strong) {
        assert_eq!(Arc::strong_count(&h.0), count);
    }
}
#[test]
fn runtime_a03e0c_c7b1_public_numeric_modes() {
    assert_eq!(std::mem::size_of::<NoObservation>(), 0);
    for (i, c) in CASES.iter().enumerate() {
        let p = build(c);
        let (v, parent) = inputs(c);
        let source = Arc::strong_count(&p.core().source);
        let original = p.seal_id();
        let strong = v
            .iter()
            .map(|(_, h)| Arc::strong_count(&h.0))
            .collect::<Vec<_>>();
        let l = JobLimits::default();
        let ctl = ControlLimits::default();
        let (a, b) = if i % 2 == 0 {
            let a = recorded(&p, &v, None, l, ctl);
            let b = quiet(&p, &v, None, l, ctl);
            (a, b)
        } else {
            let b = quiet(&p, &v, None, l, ctl);
            let a = recorded(&p, &v, None, l, ctl);
            (a, b)
        };
        compare_pair(&a, &b, roots(&v));
        expected_values(c, &a, &b, &v);
        release(a, b, &v, &strong);
        assert_eq!(p.seal_id(), original);
        assert_eq!(Arc::strong_count(&p.core().source), source);
        if let Some(parent) = parent {
            assert_eq!(bits(&parent), c.external);
        }
    }
}
#[test]
fn runtime_a03e0c_c7b1_all_public_cancellation_prefixes() {
    for (label, n) in [("m1-zero", 39), ("m1-two", 155), ("m1-six", 387)] {
        let c = CASES.iter().find(|c| c.name == label).unwrap();
        let p = build(c);
        let (v, _) = inputs(c);
        let strong = v
            .iter()
            .map(|(_, h)| Arc::strong_count(&h.0))
            .collect::<Vec<_>>();
        let l = JobLimits::default();
        let ctl = ControlLimits::default();
        let stops: Vec<usize> = if n == 387 {
            vec![1, 2, 3, 39, 125, 187, 387]
        } else {
            (1..=n).collect()
        };
        for stop in stops {
            let a = recorded(&p, &v, Some(stop), l, ctl);
            let b = quiet(&p, &v, Some(stop), l, ctl);
            compare_pair(&a, &b, roots(&v));
            assert_eq!(a.probes.len(), stop);
            assert_eq!(a.attempt.result.as_ref().unwrap_err().code, "R_CANCELLED");
            release(a, b, &v, &strong);
        }
        let a = recorded(&p, &v, None, l, ctl);
        let b = quiet(&p, &v, None, l, ctl);
        compare_pair(&a, &b, roots(&v));
        expected_values(c, &a, &b, &v);
        release(a, b, &v, &strong);
    }
}
#[test]
fn runtime_a03e0c_c7b1_static_refusal_and_arithmetic_prefix() {
    let c = &CASES[1];
    let p = build(c);
    let (v, _) = inputs(c);
    let q = sealed::admit_verified(
        &p,
        &v,
        JobLimits::default(),
        ControlLimits::default(),
        &mut |_| false,
    )
    .unwrap()
    .quote;
    let exact = JobLimits {
        resident_bytes: q.backing,
        work: q.work,
        payload_bytes: q.payload,
        response_bytes: q.response,
    };
    let ctl = ControlLimits::default();
    for (l, code) in [
        (
            JobLimits {
                resident_bytes: exact.resident_bytes - 1,
                ..exact
            },
            "C6_BACKING_LIMIT",
        ),
        (
            JobLimits {
                work: exact.work - 1,
                ..exact
            },
            "C6_WORK_LIMIT",
        ),
        (
            JobLimits {
                payload_bytes: exact.payload_bytes - 1,
                ..exact
            },
            "C6_PAYLOAD_LIMIT",
        ),
    ] {
        let a = recorded(&p, &v, None, l, ctl);
        let b = quiet(&p, &v, None, l, ctl);
        compare_pair(&a, &b, roots(&v));
        assert_eq!(a.attempt.result.unwrap_err().code, code);
    }
    let mut bad = v.clone();
    let x = bad.iter().position(|(n, _)| n == "X").unwrap();
    let h = bad.iter().position(|(n, _)| n == "H").unwrap();
    bad[x].1 = Handle::dense([2, 1], vec![f64::MAX, f64::MAX]).unwrap();
    bad[h].1 = Handle::dense([1, 2], vec![2.0, 2.0]).unwrap();
    let a = recorded(&p, &bad, None, JobLimits::default(), ctl);
    let b = quiet(&p, &bad, None, JobLimits::default(), ctl);
    compare_pair(&a, &b, roots(&bad));
    assert_eq!(
        a.attempt.result.as_ref().unwrap_err().code,
        "R4_GEMM_NONFINITE_OUTPUT"
    );
}
// Frozen public synthetic oracle words copied from independently preregistered public-numeric.json.
const CASES: &[Case] = &[
    Case {
        name: "m1-zero",
        graph: "M1",
        mode: "owned",
        max: 6,
        count: 0,
        share_ab: false,
        share_nz: false,
        external: &[],
        input: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x4000000000000000u64, 0x0000000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x0000000000000000u64]),
        ],
        output: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x4000000000000000u64, 0x0000000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x0000000000000000u64]),
            ("Saved", &[0x4000000000000000u64, 0x0000000000000000u64]),
            (
                "M",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("P", &[0x0000000000000000u64]),
            ("Y", &[0x4000000000000000u64, 0x0000000000000000u64]),
        ],
        choices: &[],
        counts: &[
            ("kernels", 0u64),
            ("regions", 2u64),
            ("region_entries", 2u64),
            ("region_evals", 2u64),
            ("region_bindings", 2u64),
            ("region_inserts", 4u64),
            ("calls_started", 0u64),
            ("calls_returned", 0u64),
            ("predicates", 0u64),
            ("latches", 0u64),
            ("max_depth", 0u64),
            ("probes", 39u64),
            ("transitions", 10u64),
            ("recorded_rows", 49u64),
            ("census_cuts", 5u64),
            ("census_candidates", 59u64),
            ("recorded_aliases", 89u64),
            ("peak", 112u64),
            ("final_live", 112u64),
            ("created_dense_buffers", 0u64),
            ("created_dense_capacity", 0u64),
            ("gemm_calls", 0u64),
            ("gemm_work", 0u64),
            ("gemm_borrowed_bytes", 0u64),
            ("gemm_output_bytes", 0u64),
            ("gemm_coeff_sum", 0u64),
        ],
    },
    Case {
        name: "m1-two",
        graph: "M1",
        mode: "owned",
        max: 6,
        count: 2,
        share_ab: false,
        share_nz: false,
        external: &[],
        input: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x4000000000000000u64, 0x0000000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
        ],
        output: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0xbff0000000000000u64, 0xbff0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
            ("Saved", &[0x4000000000000000u64, 0x0000000000000000u64]),
            (
                "M",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("P", &[0x0000000000000000u64]),
            ("Y", &[0xbff0000000000000u64, 0xbff0000000000000u64]),
        ],
        choices: &[false, false],
        counts: &[
            ("kernels", 4u64),
            ("regions", 8u64),
            ("region_entries", 8u64),
            ("region_evals", 8u64),
            ("region_bindings", 8u64),
            ("region_inserts", 10u64),
            ("calls_started", 2u64),
            ("calls_returned", 2u64),
            ("predicates", 2u64),
            ("latches", 2u64),
            ("max_depth", 1u64),
            ("probes", 155u64),
            ("transitions", 48u64),
            ("recorded_rows", 203u64),
            ("census_cuts", 21u64),
            ("census_candidates", 261u64),
            ("recorded_aliases", 387u64),
            ("peak", 152u64),
            ("final_live", 136u64),
            ("created_dense_buffers", 4u64),
            ("created_dense_capacity", 48u64),
            ("gemm_calls", 4u64),
            ("gemm_work", 50u64),
            ("gemm_borrowed_bytes", 160u64),
            ("gemm_output_bytes", 48u64),
            ("gemm_coeff_sum", 32u64),
        ],
    },
    Case {
        name: "m1-six",
        graph: "M1",
        mode: "owned",
        max: 6,
        count: 6,
        share_ab: false,
        share_nz: false,
        external: &[],
        input: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x4000000000000000u64, 0x0000000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4018000000000000u64]),
        ],
        output: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x3fd0000000000000u64, 0x3fd0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4018000000000000u64]),
            ("Saved", &[0x4000000000000000u64, 0x0000000000000000u64]),
            (
                "M",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("P", &[0x0000000000000000u64]),
            ("Y", &[0x3fd0000000000000u64, 0x3fd0000000000000u64]),
        ],
        choices: &[false, false, true, true, true, false],
        counts: &[
            ("kernels", 12u64),
            ("regions", 20u64),
            ("region_entries", 20u64),
            ("region_evals", 20u64),
            ("region_bindings", 20u64),
            ("region_inserts", 22u64),
            ("calls_started", 6u64),
            ("calls_returned", 6u64),
            ("predicates", 6u64),
            ("latches", 6u64),
            ("max_depth", 1u64),
            ("probes", 387u64),
            ("transitions", 124u64),
            ("recorded_rows", 511u64),
            ("census_cuts", 53u64),
            ("census_candidates", 665u64),
            ("recorded_aliases", 983u64),
            ("peak", 152u64),
            ("final_live", 136u64),
            ("created_dense_buffers", 12u64),
            ("created_dense_capacity", 144u64),
            ("gemm_calls", 12u64),
            ("gemm_work", 150u64),
            ("gemm_borrowed_bytes", 480u64),
            ("gemm_output_bytes", 144u64),
            ("gemm_coeff_sum", 96u64),
        ],
    },
    Case {
        name: "m1-negzero-shared-nz",
        graph: "M1",
        mode: "owned",
        max: 6,
        count: 0,
        share_ab: false,
        share_nz: true,
        external: &[],
        input: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x8000000000000000u64, 0x4000000000000000u64]),
            ("Z", &[0x8000000000000000u64]),
            ("N", &[0x8000000000000000u64]),
        ],
        output: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x8000000000000000u64, 0x4000000000000000u64]),
            ("Z", &[0x8000000000000000u64]),
            ("N", &[0x8000000000000000u64]),
            ("Saved", &[0x8000000000000000u64, 0x4000000000000000u64]),
            (
                "M",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("P", &[0x8000000000000000u64]),
            ("Y", &[0x8000000000000000u64, 0x4000000000000000u64]),
        ],
        choices: &[],
        counts: &[
            ("kernels", 0u64),
            ("regions", 2u64),
            ("region_entries", 2u64),
            ("region_evals", 2u64),
            ("region_bindings", 2u64),
            ("region_inserts", 4u64),
            ("calls_started", 0u64),
            ("calls_returned", 0u64),
            ("predicates", 0u64),
            ("latches", 0u64),
            ("max_depth", 0u64),
            ("probes", 39u64),
            ("transitions", 10u64),
            ("recorded_rows", 49u64),
            ("census_cuts", 5u64),
            ("census_candidates", 59u64),
            ("recorded_aliases", 84u64),
            ("peak", 104u64),
            ("final_live", 104u64),
            ("created_dense_buffers", 0u64),
            ("created_dense_capacity", 0u64),
            ("gemm_calls", 0u64),
            ("gemm_work", 0u64),
            ("gemm_borrowed_bytes", 0u64),
            ("gemm_output_bytes", 0u64),
            ("gemm_coeff_sum", 0u64),
        ],
    },
    Case {
        name: "m1-shared-ab",
        graph: "M1",
        mode: "owned",
        max: 6,
        count: 2,
        share_ab: true,
        share_nz: false,
        external: &[],
        input: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x4000000000000000u64, 0x0000000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
        ],
        output: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x0000000000000000u64, 0xbff0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
            ("Saved", &[0x4000000000000000u64, 0x0000000000000000u64]),
            (
                "M",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("P", &[0x3ff0000000000000u64]),
            ("Y", &[0x0000000000000000u64, 0xbff0000000000000u64]),
        ],
        choices: &[false, false],
        counts: &[
            ("kernels", 4u64),
            ("regions", 8u64),
            ("region_entries", 8u64),
            ("region_evals", 8u64),
            ("region_bindings", 8u64),
            ("region_inserts", 10u64),
            ("calls_started", 2u64),
            ("calls_returned", 2u64),
            ("predicates", 2u64),
            ("latches", 2u64),
            ("max_depth", 1u64),
            ("probes", 155u64),
            ("transitions", 48u64),
            ("recorded_rows", 203u64),
            ("census_cuts", 21u64),
            ("census_candidates", 261u64),
            ("recorded_aliases", 366u64),
            ("peak", 120u64),
            ("final_live", 104u64),
            ("created_dense_buffers", 4u64),
            ("created_dense_capacity", 48u64),
            ("gemm_calls", 4u64),
            ("gemm_work", 50u64),
            ("gemm_borrowed_bytes", 160u64),
            ("gemm_output_bytes", 48u64),
            ("gemm_coeff_sum", 32u64),
        ],
    },
    Case {
        name: "m1-shared-view-A2",
        graph: "M1",
        mode: "view-A2",
        max: 6,
        count: 2,
        share_ab: false,
        share_nz: false,
        external: &[],
        input: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x3fe0000000000000u64, 0x3fe0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
        ],
        output: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0xbfc0000000000000u64, 0xbfd8000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
            ("Saved", &[0x3fe0000000000000u64, 0x3fe0000000000000u64]),
            (
                "M",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("P", &[0x3fd0000000000000u64]),
            ("Y", &[0xbfc0000000000000u64, 0xbfd8000000000000u64]),
        ],
        choices: &[false, false],
        counts: &[
            ("kernels", 4u64),
            ("regions", 8u64),
            ("region_entries", 8u64),
            ("region_evals", 8u64),
            ("region_bindings", 8u64),
            ("region_inserts", 10u64),
            ("calls_started", 2u64),
            ("calls_returned", 2u64),
            ("predicates", 2u64),
            ("latches", 2u64),
            ("max_depth", 1u64),
            ("probes", 155u64),
            ("transitions", 48u64),
            ("recorded_rows", 203u64),
            ("census_cuts", 21u64),
            ("census_candidates", 261u64),
            ("recorded_aliases", 366u64),
            ("peak", 136u64),
            ("final_live", 120u64),
            ("created_dense_buffers", 4u64),
            ("created_dense_capacity", 48u64),
            ("gemm_calls", 4u64),
            ("gemm_work", 50u64),
            ("gemm_borrowed_bytes", 160u64),
            ("gemm_output_bytes", 48u64),
            ("gemm_coeff_sum", 32u64),
        ],
    },
    Case {
        name: "m1-external-view2",
        graph: "M1",
        mode: "external-view2",
        max: 6,
        count: 1,
        share_ab: false,
        share_nz: false,
        external: &[
            0x4022000000000000u64,
            0xc008000000000000u64,
            0xc000000000000000u64,
            0x4010000000000000u64,
        ],
        input: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0xc000000000000000u64, 0x4010000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x3ff0000000000000u64]),
        ],
        output: &[
            (
                "A",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            (
                "B",
                &[
                    0x0000000000000000u64,
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("H", &[0x3ff0000000000000u64, 0x0000000000000000u64]),
            ("X", &[0x3ff0000000000000u64, 0x4008000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x3ff0000000000000u64]),
            ("Saved", &[0xc000000000000000u64, 0x4010000000000000u64]),
            (
                "M",
                &[
                    0x3fe0000000000000u64,
                    0xbfe0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3fe0000000000000u64,
                ],
            ),
            ("P", &[0xc000000000000000u64]),
            ("Y", &[0x3ff0000000000000u64, 0x4008000000000000u64]),
        ],
        choices: &[true],
        counts: &[
            ("kernels", 2u64),
            ("regions", 5u64),
            ("region_entries", 5u64),
            ("region_evals", 5u64),
            ("region_bindings", 5u64),
            ("region_inserts", 7u64),
            ("calls_started", 1u64),
            ("calls_returned", 1u64),
            ("predicates", 1u64),
            ("latches", 1u64),
            ("max_depth", 1u64),
            ("probes", 97u64),
            ("transitions", 29u64),
            ("recorded_rows", 126u64),
            ("census_cuts", 13u64),
            ("census_candidates", 160u64),
            ("recorded_aliases", 238u64),
            ("peak", 152u64),
            ("final_live", 152u64),
            ("created_dense_buffers", 2u64),
            ("created_dense_capacity", 24u64),
            ("gemm_calls", 2u64),
            ("gemm_work", 25u64),
            ("gemm_borrowed_bytes", 80u64),
            ("gemm_output_bytes", 24u64),
            ("gemm_coeff_sum", 16u64),
        ],
    },
    Case {
        name: "alt-call-two",
        graph: "ALT-SINGLE",
        mode: "owned",
        max: 2,
        count: 2,
        share_ab: false,
        share_nz: false,
        external: &[],
        input: &[
            (
                "H",
                &[
                    0x3ff0000000000000u64,
                    0x0000000000000000u64,
                    0x0000000000000000u64,
                ],
            ),
            (
                "X",
                &[
                    0xc010000000000000u64,
                    0x4000000000000000u64,
                    0x4018000000000000u64,
                ],
            ),
            ("K", &[0x3fe0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
        ],
        output: &[
            (
                "H",
                &[
                    0x3ff0000000000000u64,
                    0x0000000000000000u64,
                    0x0000000000000000u64,
                ],
            ),
            (
                "X",
                &[
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3ff8000000000000u64,
                ],
            ),
            ("K", &[0x3fe0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4000000000000000u64]),
            (
                "Saved",
                &[
                    0xc010000000000000u64,
                    0x4000000000000000u64,
                    0x4018000000000000u64,
                ],
            ),
            ("P", &[0xc000000000000000u64]),
            (
                "Y",
                &[
                    0xbff0000000000000u64,
                    0x3fe0000000000000u64,
                    0x3ff8000000000000u64,
                ],
            ),
        ],
        choices: &[true, true],
        counts: &[
            ("kernels", 4u64),
            ("regions", 6u64),
            ("region_entries", 6u64),
            ("region_evals", 6u64),
            ("region_bindings", 6u64),
            ("region_inserts", 7u64),
            ("calls_started", 2u64),
            ("calls_returned", 2u64),
            ("predicates", 2u64),
            ("latches", 2u64),
            ("max_depth", 1u64),
            ("census_cuts", 17u64),
            ("created_dense_buffers", 4u64),
            ("created_dense_capacity", 64u64),
            ("gemm_calls", 4u64),
            ("gemm_output_bytes", 64u64),
            ("peak", 128u64),
            ("final_live", 104u64),
        ],
    },
    Case {
        name: "alt-identity-max",
        graph: "ALT-SPLIT",
        mode: "owned",
        max: 6,
        count: 6,
        share_ab: false,
        share_nz: false,
        external: &[],
        input: &[
            (
                "H",
                &[
                    0x3ff0000000000000u64,
                    0x0000000000000000u64,
                    0x0000000000000000u64,
                ],
            ),
            (
                "X",
                &[
                    0x3ff0000000000000u64,
                    0xc008000000000000u64,
                    0x4000000000000000u64,
                ],
            ),
            ("K", &[0x3fe0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4018000000000000u64]),
        ],
        output: &[
            (
                "H",
                &[
                    0x3ff0000000000000u64,
                    0x0000000000000000u64,
                    0x0000000000000000u64,
                ],
            ),
            (
                "X",
                &[
                    0x3ff0000000000000u64,
                    0xc008000000000000u64,
                    0x4000000000000000u64,
                ],
            ),
            ("K", &[0x3fe0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4018000000000000u64]),
            (
                "Saved",
                &[
                    0x3ff0000000000000u64,
                    0xc008000000000000u64,
                    0x4000000000000000u64,
                ],
            ),
            ("P", &[0x3ff0000000000000u64]),
            (
                "Y",
                &[
                    0x3ff0000000000000u64,
                    0xc008000000000000u64,
                    0x4000000000000000u64,
                ],
            ),
        ],
        choices: &[false, false, false, false, false, false],
        counts: &[
            ("kernels", 6u64),
            ("regions", 9u64),
            ("region_entries", 9u64),
            ("region_evals", 9u64),
            ("region_bindings", 9u64),
            ("region_inserts", 9u64),
            ("calls_started", 0u64),
            ("calls_returned", 0u64),
            ("predicates", 6u64),
            ("latches", 6u64),
            ("max_depth", 0u64),
            ("census_cuts", 19u64),
            ("created_dense_buffers", 6u64),
            ("created_dense_capacity", 48u64),
            ("gemm_calls", 6u64),
            ("gemm_output_bytes", 48u64),
            ("peak", 88u64),
            ("final_live", 80u64),
        ],
    },
    Case {
        name: "alt-branch-flip",
        graph: "ALT-SPLIT",
        mode: "owned",
        max: 6,
        count: 5,
        share_ab: false,
        share_nz: false,
        external: &[],
        input: &[
            (
                "H",
                &[
                    0x3ff0000000000000u64,
                    0x0000000000000000u64,
                    0x0000000000000000u64,
                ],
            ),
            (
                "X",
                &[
                    0xc000000000000000u64,
                    0x4010000000000000u64,
                    0xbff0000000000000u64,
                ],
            ),
            ("K", &[0xbff0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4014000000000000u64]),
        ],
        output: &[
            (
                "H",
                &[
                    0x3ff0000000000000u64,
                    0x0000000000000000u64,
                    0x0000000000000000u64,
                ],
            ),
            (
                "X",
                &[
                    0x4000000000000000u64,
                    0xc010000000000000u64,
                    0x3ff0000000000000u64,
                ],
            ),
            ("K", &[0xbff0000000000000u64]),
            ("Z", &[0x0000000000000000u64]),
            ("N", &[0x4014000000000000u64]),
            (
                "Saved",
                &[
                    0xc000000000000000u64,
                    0x4010000000000000u64,
                    0xbff0000000000000u64,
                ],
            ),
            ("P", &[0x4000000000000000u64]),
            (
                "Y",
                &[
                    0x4000000000000000u64,
                    0xc010000000000000u64,
                    0x3ff0000000000000u64,
                ],
            ),
        ],
        choices: &[true, false, false, false, false],
        counts: &[
            ("kernels", 6u64),
            ("regions", 9u64),
            ("region_entries", 9u64),
            ("region_evals", 9u64),
            ("region_bindings", 9u64),
            ("region_inserts", 9u64),
            ("calls_started", 1u64),
            ("calls_returned", 1u64),
            ("predicates", 5u64),
            ("latches", 5u64),
            ("max_depth", 1u64),
            ("census_cuts", 21u64),
            ("created_dense_buffers", 6u64),
            ("created_dense_capacity", 64u64),
            ("gemm_calls", 6u64),
            ("gemm_output_bytes", 64u64),
            ("peak", 112u64),
            ("final_live", 104u64),
        ],
    },
];
