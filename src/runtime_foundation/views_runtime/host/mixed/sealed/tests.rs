use super::*;
use builder::{DraftDefinitionV1, DraftPieceV1, DraftSeqV1, DraftTapeV1};
use runtime::{Attempt, run_mixed, run_verified};

const M1: [&str; 6] = [
    "% B0 (root)\nSaved=X; M=B; P=Z;",
    "% B2 (root)\nP=gemm_f64(H,X);",
    "% B4 (root, true arm)\nM=A;",
    "% B5 (root, false arm)\nM=B;",
    "% B8 (root)\nY=X;",
    "% F0 (child)\nR=gemm_f64(U,V);",
];
const CRLF: [&str; 6] = [
    "% B0 (root)\r\nSaved=X; M=B; P=Z;",
    "% B2 (root)\r\nP = gemm_f64(H,X); % sense tail",
    "% B4 (root, true arm)\r\nM=A;;\r\n",
    "% B5 (root, false arm)\r\nM=B;\r\n% trailing comment",
    "% B8 (root)\r\nY=X % no semicolon",
    "% F0 (child)\r\nR=gemm_f64(U,V)",
];
const ALT: [&str; 4] = [
    "% child\r\nR = gemm_f64(V,U);\r\n",
    "Saved = X; P = Z;\r\n% pre tail",
    "  P = gemm_f64(H, X); \r\n",
    "Y=X; % return root",
];
fn seq(pieces: impl IntoIterator<Item = DraftPieceV1>) -> DraftSeqV1 {
    let mut s = DraftSeqV1::new();
    for p in pieces {
        s.push(p).unwrap();
    }
    s
}
fn specs(view: bool) -> Vec<InputSpec> {
    [
        ("A", [2, 2], 32, false),
        ("B", [2, 2], 32, false),
        ("H", [1, 2], 16, false),
        ("X", [2, 1], if view { 32 } else { 16 }, view),
        ("Z", [1, 1], 8, false),
        ("N", [1, 1], 8, false),
    ]
    .into_iter()
    .map(|(n, s, b, v)| InputSpec::dense(n, s, b, v))
    .collect()
}
fn m1(raw: &[&str; 6], max: u64, view: bool) -> IssuedRequestV1 {
    let mut t = DraftTapeV1::new();
    let [pre, sense, yes, no, post, child] = raw.map(|s| t.numeric(s).unwrap());
    let branch = DraftPieceV1::if_else("P", "Z", seq([yes]), seq([no])).unwrap();
    let call = DraftPieceV1::call("step", &["M", "X"], "X").unwrap();
    let repeat = DraftPieceV1::repeat("N", max, seq([sense, branch, call])).unwrap();
    builder::finish(
        t,
        seq([pre, repeat, post]),
        DraftDefinitionV1::new("step", &["U", "V"], "R", seq([child])).unwrap(),
        &specs(view),
    )
    .unwrap()
}
fn alt(raw: &[&str], split: bool, max: u64) -> IssuedRequestV1 {
    let mut t = DraftTapeV1::new();
    let child = t.numeric(raw[0]).unwrap();
    let a = t.numeric(raw[1]).unwrap();
    let mut root = seq([a]);
    if split {
        root.push(t.numeric(raw[2]).unwrap()).unwrap();
    }
    let sense = t.numeric(raw[if split { 3 } else { 2 }]).unwrap();
    let post = t.numeric(raw[if split { 4 } else { 3 }]).unwrap();
    let branch = DraftPieceV1::if_else(
        "P",
        "Z",
        seq([DraftPieceV1::call("step", &["K", "X"], "X").unwrap()]),
        seq([DraftPieceV1::identity()]),
    )
    .unwrap();
    root.push(DraftPieceV1::repeat("N", max, seq([sense, branch])).unwrap())
        .unwrap();
    root.push(post).unwrap();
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
    builder::finish(
        t,
        root,
        DraftDefinitionV1::new("step", &["U", "V"], "R", seq([child])).unwrap(),
        &sp,
    )
    .unwrap()
}
fn values(n: f64) -> Vec<(String, Handle)> {
    [
        ("A", [2, 2], vec![0.5, -0.5, 0.5, 0.5]),
        ("B", [2, 2], vec![0.0, -1.0, 0.5, 0.5]),
        ("H", [1, 2], vec![1.0, 0.0]),
        ("X", [2, 1], vec![2.0, 0.0]),
        ("Z", [1, 1], vec![0.0]),
        ("N", [1, 1], vec![n]),
    ]
    .into_iter()
    .map(|(n, s, v)| (n.to_owned(), Handle::dense(s, v).unwrap()))
    .collect()
}
fn reset() {
    take_compiler_observations();
    take_source_ownership_count();
    take_control_issues();
    crate::runtime_foundation::views_runtime::region_execution::observer::take();
}
fn no_compile(outer: usize) {
    assert_eq!(take_compiler_observations(), (0, 0, 0));
    assert_eq!(take_source_ownership_count(), 0);
    assert_eq!(take_control_issues(), outer);
    assert_eq!(
        crate::runtime_foundation::views_runtime::region_execution::observer::take(),
        Default::default()
    );
}
fn verified(issued: IssuedRequestV1) -> VerifiedMixedPlanV1 {
    let id = issued.request_id();
    let weak = Arc::downgrade(&issued.core().source);
    reset();
    let p = seal(issued).unwrap();
    no_compile(1);
    assert!(Arc::ptr_eq(&weak.upgrade().unwrap(), &p.core().source));
    assert_eq!(p.request_id(), id);
    assert_eq!(p.0.witness, Some(p.seal_id()));
    assert!(
        p.core()
            .plans
            .values()
            .all(|r| Arc::ptr_eq(&r.source, &p.core().source))
    );
    p
}
fn identity(issued: IssuedRequestV1, bytes: usize, digest: &str) -> VerifiedMixedPlanV1 {
    let p = verified(issued);
    assert_eq!(
        (p.seal_bytes(), hex(p.seal_id())),
        (bytes, digest.to_owned())
    );
    assert_eq!(outer_digest(&p.0).unwrap(), (p.seal_id(), bytes));
    p
}
#[test]
fn runtime_a03e0c_c7a2_all_frozen_outer_ids() {
    let p = identity(
        m1(&M1, 6, false),
        16825,
        "871c55078e9a940879a5c8c751b44c7b9a48e0ece392d5ccfd6c385fe69cec30",
    );
    let fresh = identity(
        m1(&M1, 6, false),
        16825,
        "871c55078e9a940879a5c8c751b44c7b9a48e0ece392d5ccfd6c385fe69cec30",
    );
    assert!(!Arc::ptr_eq(&p.core().source, &fresh.core().source));
    assert_eq!(p.fragments(), fresh.fragments());
    let clone = p.clone();
    assert!(Arc::ptr_eq(&clone.0, &p.0));
    let weak = Arc::downgrade(&p.core().source);
    drop(p);
    assert!(weak.upgrade().is_some());
    drop(clone);
    assert!(weak.upgrade().is_none());
    identity(
        m1(&M1, 0, false),
        16825,
        "445a17040151ef98a33ca020cd68848dd3d420efb263088e6cbf5f35935d325e",
    );
    identity(
        m1(&M1, 6, true),
        16825,
        "8ab977db23035cfb3fdee2961cf5e3a61bae0ee4ffa55829f157621b20a9a220",
    );
    identity(
        m1(&CRLF, 6, false),
        16825,
        "c0ca3756675ff113b97d534bc1ae4f39779b472b9272f3876638c97be24d151f",
    );
    let tail = format!("{}%{}", M1[5], "x".repeat(3933));
    let mut raw = M1;
    raw[5] = &tail;
    identity(
        m1(&raw, 0, false),
        16825,
        "04478e17e8d9da83c7e0281fea5d9f4b93fc3460f852a583d79f3090a44c87de",
    );
    identity(
        alt(&ALT, false, 2),
        12434,
        "2c1a9ade941fbaaf64275b62a873721d40438a58a336523910dfd529ab76fc76",
    );
    let single = [ALT[0], "Saved = X;\nP = Z;\r\n% pre tail", ALT[2], ALT[3]];
    let split = [ALT[0], "Saved = X;", "P = Z;\r\n% pre tail", ALT[2], ALT[3]];
    let a = identity(
        alt(&single, false, 2),
        12434,
        "49cdc8cf6fd5475d3186cbc93b1273bd35ef81ea6bdba4da464360c92e39c872",
    );
    let b = identity(
        alt(&split, true, 2),
        13613,
        "ce428e46be66b476f1d311e5b196159bf9fde41b7cd49b38cb151f628c262d90",
    );
    assert_eq!(a.core().source.as_bytes(), b.core().source.as_bytes());
    assert_ne!(a.seal_id(), b.seal_id());
    identity(
        alt(&split, true, 0),
        13613,
        "1ccce48a106a5f983f6ff171d31f68097ce2ebff71bf5a1b45e7b91923c1dcc6",
    );
}
fn legacy(p: &VerifiedMixedPlanV1) -> MixedPlan {
    compile_mixed(&p.core().source, &p.core().request, &p.core().specs).unwrap()
}
fn admit<'a>(p: &'a VerifiedMixedPlanV1, v: &[(String, Handle)]) -> M<Admission<'a>> {
    admit_verified(
        p,
        v,
        JobLimits::default(),
        ControlLimits::default(),
        &mut |_| false,
    )
}
fn limits(q: &MixedQuote) -> JobLimits {
    JobLimits {
        resident_bytes: q.backing,
        work: q.work,
        payload_bytes: q.payload,
        response_bytes: q.response,
    }
}
fn control_limits(q: &MixedQuote) -> ControlLimits {
    ControlLimits {
        visits: q.dynamic.visits,
        observer_rows: q.observer_rows,
        alias_cuts: q.census.cuts,
        live_slots: q.max_h,
        closure_passes: q.closure_limit,
    }
}
fn quote_case(
    p: &VerifiedMixedPlanV1,
    old: &MixedPlan,
    v: &[(String, Handle)],
    expected: (u64, u64, u64, u64),
) {
    reset();
    let a = admit(p, v).unwrap();
    no_compile(0);
    assert_eq!(
        (
            a.quote.ingress,
            a.quote.backing,
            a.quote.work,
            a.quote.payload
        ),
        expected
    );
    assert_eq!(a.quote.response, 0);
    let o = admit_mixed(
        old,
        v,
        JobLimits::default(),
        ControlLimits::default(),
        &mut |_| false,
    )
    .unwrap();
    assert_eq!(a.quote, o.quote);
    let l = limits(&a.quote);
    let ctl = control_limits(&a.quote);
    let proof = admit_verified(p, v, l, ctl, &mut |_| false).unwrap();
    assert_eq!(proof.quote, a.quote);
    for (name, code) in [
        (0, "C6_BACKING_LIMIT"),
        (1, "C6_WORK_LIMIT"),
        (2, "C6_PAYLOAD_LIMIT"),
    ] {
        let mut cap = l;
        match name {
            0 => cap.resident_bytes -= 1,
            1 => cap.work -= 1,
            _ => cap.payload_bytes -= 1,
        }
        assert_eq!(
            admit_verified(p, v, cap, ctl, &mut |_| false)
                .unwrap_err()
                .kind,
            code
        );
    }
    let mut ctl_short = ctl;
    ctl_short.visits -= 1;
    assert_eq!(
        admit_verified(p, v, l, ctl_short, &mut |_| false)
            .unwrap_err()
            .kind,
        "C6_CONTROL_LIMIT"
    );
    no_compile(0);
}
#[test]
fn runtime_a03e0c_c7a2_actual_fixed_backing_and_unchanged_quote() {
    let p = verified(m1(&M1, 6, false));
    let old = legacy(&p);
    assert_eq!(
        (
            p.template().ingress,
            p.template().backing,
            p.template().work,
            p.template().payload
        ),
        (0, 144, 129164, 414256)
    );
    let mut v = values(2.0);
    quote_case(&p, &old, &v, (112, 256, 129164, 414368));
    v[1].1 = v[0].1.clone();
    quote_case(&p, &old, &v, (80, 224, 129164, 414336));
    v[5].1 = v[4].1.clone();
    quote_case(&p, &old, &v, (72, 216, 129164, 414328));
    let p = verified(m1(&M1, 6, true));
    let old = legacy(&p);
    let mut v = values(0.0);
    quote_case(&p, &old, &v, (112, 256, 129164, 414368));
    v[3].1 = v[0].1.column(2).unwrap();
    quote_case(&p, &old, &v, (96, 240, 129164, 414352));
    v[3].1 = Handle::dense([2, 2], vec![0.5, -0.5, 0.5, 0.5])
        .unwrap()
        .column(2)
        .unwrap();
    quote_case(&p, &old, &v, (128, 272, 129164, 414384));
}
fn same_attempt(a: Attempt, b: Attempt) {
    assert_eq!(a.trace, b.trace);
    assert_eq!(a.evidence, b.evidence);
    match (a.result, b.result) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a.receipt, b.receipt);
            assert!(a.bindings.keys().eq(b.bindings.keys()));
            for (k, h) in &a.bindings {
                let x = h.as_f64().unwrap();
                let y = b.bindings[k].as_f64().unwrap();
                assert!(
                    x.iter()
                        .map(|x| x.to_bits())
                        .eq(y.iter().map(|x| x.to_bits()))
                );
            }
        }
        (Err(a), Err(b)) => assert_eq!(a, b),
        (a, b) => panic!("result mismatch {a:?} {b:?}"),
    }
}
#[test]
fn runtime_a03e0c_c7a2_same_real_driver_success_cancel_recovery() {
    let p = verified(m1(&M1, 6, false));
    let old = legacy(&p);
    for (n, stop) in [
        (0, None),
        (1, None),
        (2, None),
        (6, None),
        (6, Some(39)),
        (6, Some(125)),
        (6, Some(387)),
        (6, None),
    ] {
        let v = values(n as f64);
        let mut i = 0;
        let a = run_verified(
            &p,
            &v,
            JobLimits::default(),
            ControlLimits::default(),
            &mut |_| {
                i += 1;
                stop == Some(i)
            },
            &mut |_, _| {},
        );
        let mut j = 0;
        let b = run_mixed(
            &old,
            &v,
            JobLimits::default(),
            ControlLimits::default(),
            &mut |_| {
                j += 1;
                stop == Some(j)
            },
            &mut |_, _| {},
        );
        assert_eq!(i, j);
        assert_eq!(a.result.is_ok(), stop.is_none());
        same_attempt(a, b);
    }
}

fn fresh() -> VerifiedMixedPlanV1 {
    verified(m1(&M1, 6, false))
}
fn inner(p: &mut VerifiedMixedPlanV1) -> &mut VerifiedInnerV1 {
    Arc::get_mut(&mut p.0).unwrap()
}
fn reject_admission(p: &VerifiedMixedPlanV1, v: &[(String, Handle)], code: &str) {
    reset();
    let e = admit(p, v).unwrap_err();
    assert_eq!((e.kind, e.span, e.kernels_started), (code, ROOT, 0));
    no_compile(0);
}
#[test]
fn runtime_a03e0c_c7a2_current_numeric_then_original_then_outer() {
    let v = values(0.0);
    let good = fresh();
    let mut p = fresh();
    let x = inner(&mut p);
    let r = x.core.plans.values_mut().next().unwrap();
    r.source = Arc::from(r.source.as_ref());
    reject_admission(&p, &v, "C6_SOURCE");
    let mut p = fresh();
    inner(&mut p).core.digest[0] ^= 1;
    reject_admission(&p, &v, "C6_SOURCE");
    let mut p = fresh();
    inner(&mut p).core.plans.values_mut().next().unwrap().seal[0] ^= 1;
    reject_admission(&p, &v, "R_PLAN_IDENTITY");
    let mut p = fresh();
    let core = &mut inner(&mut p).core;
    core.plans.values_mut().next().unwrap().compiler_witness = None;
    core.plans.values_mut().next_back().unwrap().seal[0] ^= 1;
    reject_admission(&p, &v, "R_PLAN_IDENTITY");
    let mut p = fresh();
    {
        let r = inner(&mut p).core.plans.values_mut().next().unwrap();
        let i = r.inputs.iter().position(|(n, _)| n == "N").unwrap();
        let reg = r
            .inst
            .iter()
            .position(|ins| matches!(ins.op,Op::Input(j) if j==i))
            .unwrap();
        r.binds.iter_mut().find(|(n, _)| n == "P").unwrap().1 = reg;
    }
    reject_admission(&p, &v, "R_PLAN_IDENTITY");
    {
        let r = inner(&mut p).core.plans.values_mut().next().unwrap();
        r.seal = fingerprint(r);
    }
    reject_admission(&p, &v, "R_IR_COMPILER_WITNESS");
    {
        let r = inner(&mut p).core.plans.values_mut().next().unwrap();
        r.compiler_witness = Some(r.seal);
    }
    reject_admission(&p, &v, "C7_IDENTITY");
    {
        let x = inner(&mut p);
        (x.seal, x.seal_bytes) = outer_digest(x).unwrap();
    }
    reject_admission(&p, &v, "R_IR_CONTROL_WITNESS");
    reset();
    assert!(admit(&good, &v).is_ok());
    no_compile(0);
}
#[test]
fn runtime_a03e0c_c7a2_outer_binds_source_graph_guard_template_directory() {
    let v = values(0.0);
    for kind in 0..8 {
        let mut p = fresh();
        let x = inner(&mut p);
        match kind {
            0 => x.fragments[0].extent.end -= 1,
            1 => x.request_id[0] ^= 1,
            2 => x.guards.get_mut("X").unwrap().view = true,
            3 => x.template.zero.legacy_w ^= 1,
            4 => x.directory.predicate.1 ^= 1,
            5 => x.core.stat.graph.frames[0][0].edges[0].maps.swap(0, 1),
            6 => x.seal_bytes += 1,
            _ => x.core.stat.quotes.values_mut().next().unwrap().generated ^= 1,
        }
        reject_admission(&p, &v, "C7_IDENTITY");
    }
    let mut p = fresh();
    inner(&mut p).witness = None;
    reject_admission(&p, &v, "R_IR_CONTROL_WITNESS");
    let mut p = fresh();
    inner(&mut p).template.zero.backing = u64::MAX;
    reject_admission(&p, &v, "R_RESOURCE_OVERFLOW");
    let mut p = fresh();
    inner(&mut p).directory.count = "N".repeat(49);
    reject_admission(&p, &v, "C7_IDENTITY");
}
#[test]
fn runtime_a03e0c_c7a2_early_priority_and_seal_refusals() {
    let mut p = fresh();
    inner(&mut p).witness = None;
    let q = admit(&fresh(), &values(0.0)).unwrap().quote;
    let l = limits(&q);
    let v = values(-1.0);
    let mut invalid = l;
    invalid.work = WORK + 1;
    reset();
    assert_eq!(
        admit_verified(&p, &v, invalid, ControlLimits::default(), &mut |_| true)
            .unwrap_err()
            .kind,
        "R_CANCELLED"
    );
    assert_eq!(
        admit_verified(&p, &v, invalid, ControlLimits::default(), &mut |_| false)
            .unwrap_err()
            .kind,
        "R_A03B_CAPABILITY"
    );
    let mut invalid = l;
    invalid.resident_bytes -= 1;
    assert_eq!(
        admit_verified(
            &p,
            &v,
            invalid,
            ControlLimits::default(),
            &mut |phase| phase == StaticPhase::BeforeCount
        )
        .unwrap_err()
        .kind,
        "R_CANCELLED"
    );
    assert_eq!(
        admit_verified(&p, &v, invalid, ControlLimits::default(), &mut |_| false)
            .unwrap_err()
            .kind,
        "C6_COUNT"
    );
    let v = values(0.0);
    assert_eq!(
        admit_verified(
            &p,
            &v,
            invalid,
            ControlLimits::default(),
            &mut |phase| phase == StaticPhase::AfterCount
        )
        .unwrap_err()
        .kind,
        "R_CANCELLED"
    );
    assert_eq!(
        admit_verified(&p, &v, invalid, ControlLimits::default(), &mut |_| false)
            .unwrap_err()
            .kind,
        "C6_BACKING_LIMIT"
    );
    assert_eq!(
        admit_verified(&p, &v, l, ControlLimits::default(), &mut |_| false)
            .unwrap_err()
            .kind,
        "R_IR_CONTROL_WITNESS"
    );
    no_compile(0);

    let mut issued = m1(&M1, 6, false);
    issued.request_id[0] ^= 1;
    reset();
    assert_eq!(seal(issued).unwrap_err().kind, "C7_IDENTITY");
    no_compile(0);
    let mut issued = m1(&M1, 6, false);
    issued.preimage_bytes += 1;
    reset();
    assert_eq!(seal(issued).unwrap_err().kind, "C7_IDENTITY");
    no_compile(0);
    let mut issued = m1(&M1, 6, false);
    issued.fragments[0].extent.end -= 1;
    reset();
    let e = seal(issued).unwrap_err();
    assert_eq!(
        (e.kind, e.span, e.kernels_started),
        ("C7_SOURCE_MAP", ROOT, 0)
    );
    no_compile(0);
    let mut issued = m1(&M1, 6, false);
    issued.core.witness = Some([0; 32]);
    reset();
    assert_eq!(seal(issued).unwrap_err().kind, "C7_IDENTITY");
    no_compile(0);
    let mut issued = m1(&M1, 0, false);
    issued
        .core
        .plans
        .values_mut()
        .next_back()
        .unwrap()
        .compiler_witness = None;
    reset();
    assert_eq!(seal(issued).unwrap_err().kind, "R_IR_COMPILER_WITNESS");
    no_compile(0);
}
