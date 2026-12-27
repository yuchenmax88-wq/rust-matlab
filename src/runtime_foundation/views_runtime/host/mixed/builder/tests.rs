use super::*;
use crate::runtime_foundation::trusted_compare::{Comparison, compare_numeric_structure};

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
const M1_SHA: &str = "b14b188efa8c4379c1556e5ae6a94b4c4197a39a407a38421b828c087ba11aab";
const ALT_SHA: &str = "0d3e9095b3abad05ebef39cdb993ddcce0ca9337520eb8aa3d80c86e9eb70387";
const SAME_SHA: &str = "14ada4660d6d59c6ee0ddcd0cd436ab746dea7169e10408fae32bbcc98b26694";
const M1_RANGES: [(usize, usize, usize, usize); 6] = [
    (0, 3, 12, 30),
    (3, 1, 43, 59),
    (4, 1, 82, 86),
    (5, 1, 110, 114),
    (6, 1, 127, 131),
    (7, 1, 145, 161),
];
const CRLF_RANGES: [(usize, usize, usize, usize); 6] = [
    (0, 3, 13, 31),
    (3, 1, 45, 63),
    (4, 1, 100, 104),
    (5, 1, 132, 136),
    (6, 1, 170, 173),
    (7, 1, 203, 218),
];
fn seq(pieces: impl IntoIterator<Item = DraftPieceV1>) -> C7Result<DraftSeqV1> {
    let mut s = DraftSeqV1::new();
    for p in pieces {
        s.push(p)?;
    }
    Ok(s)
}
fn m1_specs() -> Vec<InputSpec> {
    [
        ("A", [2, 2], 32),
        ("B", [2, 2], 32),
        ("H", [1, 2], 16),
        ("X", [2, 1], 16),
        ("Z", [1, 1], 8),
        ("N", [1, 1], 8),
    ]
    .into_iter()
    .map(|(n, s, b)| InputSpec::dense(n, s, b, false))
    .collect()
}
fn alt_specs() -> Vec<InputSpec> {
    [
        ("H", [1, 3], 24),
        ("X", [3, 1], 24),
        ("K", [1, 1], 8),
        ("Z", [1, 1], 8),
        ("N", [1, 1], 8),
    ]
    .into_iter()
    .map(|(n, s, b)| InputSpec::dense(n, s, b, false))
    .collect()
}
fn m1_draft<'a>(
    raw: &[&'a str; 6],
    max: u64,
    swap: bool,
) -> C7Result<(DraftTapeV1<'a>, DraftSeqV1, DraftDefinitionV1)> {
    let mut tape = DraftTapeV1::new();
    let a = tape.numeric(raw[0])?;
    let b = tape.numeric(raw[1])?;
    let c = tape.numeric(raw[2])?;
    let d = tape.numeric(raw[3])?;
    let e = tape.numeric(raw[4])?;
    let f = tape.numeric(raw[5])?;
    let (yes, no) = if swap { (d, c) } else { (c, d) };
    let branch = DraftPieceV1::if_else("P", "Z", seq([yes])?, seq([no])?)?;
    let call = DraftPieceV1::call("step", &["M", "X"], "X")?;
    let repeat = DraftPieceV1::repeat("N", max, seq([b, branch, call])?)?;
    Ok((
        tape,
        seq([a, repeat, e])?,
        DraftDefinitionV1::new("step", &["U", "V"], "R", seq([f])?)?,
    ))
}
fn build_m1(
    raw: &[&str; 6],
    max: u64,
    swap: bool,
    specs: &[InputSpec],
) -> C7Result<IssuedRequestV1> {
    let (tape, root, child) = m1_draft(raw, max, swap)?;
    finish(tape, root, child, specs)
}
fn build_alt(raw: &[&str], split: bool, max: u64) -> C7Result<IssuedRequestV1> {
    let mut t = DraftTapeV1::new();
    let f = t.numeric(raw[0])?;
    let a = t.numeric(raw[1])?;
    let mut root = seq([a])?;
    if split {
        root.push(t.numeric(raw[2])?)?;
    }
    let b = t.numeric(raw[if split { 3 } else { 2 }])?;
    let c = t.numeric(raw[if split { 4 } else { 3 }])?;
    let branch = DraftPieceV1::if_else(
        "P",
        "Z",
        seq([DraftPieceV1::call("step", &["K", "X"], "X")?])?,
        seq([DraftPieceV1::identity()])?,
    )?;
    root.push(DraftPieceV1::repeat("N", max, seq([b, branch])?)?)?;
    root.push(c)?;
    finish(
        t,
        root,
        DraftDefinitionV1::new("step", &["U", "V"], "R", seq([f])?)?,
        &alt_specs(),
    )
}
fn range((first, count, start, end): (usize, usize, usize, usize)) -> Range {
    Range {
        first,
        count,
        span: Span { start, end },
    }
}
// Independently specified ordinary ranges in the old request, not recovered
// from the new tape map or a new compiled core.
fn old_m1(rows: [(usize, usize, usize, usize); 6], max: u64, swap: bool) -> Request {
    let [a, b, c, d, e, f] = rows.map(range);
    let (yes, no) = if swap { (d, c) } else { (c, d) };
    Request {
        root: vec![
            Piece::Numeric(a),
            Piece::Loop {
                count: "N".into(),
                max,
                body: vec![
                    Piece::Numeric(b),
                    Piece::If {
                        left: "P".into(),
                        right: "Z".into(),
                        yes: vec![Piece::Numeric(yes)],
                        no: vec![Piece::Numeric(no)],
                    },
                    Piece::Call {
                        callee: "step".into(),
                        args: vec!["M".into(), "X".into()],
                        target: "X".into(),
                    },
                ],
            },
            Piece::Numeric(e),
        ],
        child: Definition {
            name: "step".into(),
            formals: vec!["U".into(), "V".into()],
            ret: "R".into(),
            body: vec![f],
        },
    }
}
fn old_alt(max: u64, split: bool) -> Request {
    let mut root = if split {
        vec![
            Piece::Numeric(range((1, 1, 30, 40))),
            Piece::Numeric(range((2, 1, 41, 47))),
        ]
    } else {
        vec![Piece::Numeric(range((1, 2, 30, 47)))]
    };
    root.push(Piece::Loop {
        count: "N".into(),
        max,
        body: vec![
            Piece::Numeric(range((3, 1, 62, 81))),
            Piece::If {
                left: "P".into(),
                right: "Z".into(),
                yes: vec![Piece::Call {
                    callee: "step".into(),
                    args: vec!["K".into(), "X".into()],
                    target: "X".into(),
                }],
                no: vec![Piece::Identity],
            },
        ],
    });
    root.push(Piece::Numeric(range((4, 1, 85, 89))));
    Request {
        root,
        child: Definition {
            name: "step".into(),
            formals: vec!["U".into(), "V".into()],
            ret: "R".into(),
            body: vec![range((0, 1, 9, 27))],
        },
    }
}
fn raw_tape(raw: &[&str]) -> String {
    let mut tape = String::new();
    for f in raw {
        tape.push_str(f);
        tape.push('\n');
    }
    tape
}
fn reset() {
    take_compiler_observations();
    take_source_ownership_count();
    take_control_issues();
    crate::runtime_foundation::views_runtime::region_execution::observer::take();
}
fn observe() -> ((usize, usize, usize), usize, usize) {
    assert_eq!(
        crate::runtime_foundation::views_runtime::region_execution::observer::take(),
        Default::default()
    );
    (
        take_compiler_observations(),
        take_source_ownership_count(),
        take_control_issues(),
    )
}
fn no_issue() {
    assert_eq!(observe(), ((0, 0, 0), 0, 0));
}
fn exact_core(a: &MixedPlan, b: &MixedPlan) {
    assert_eq!(a.source.as_bytes(), b.source.as_bytes());
    assert_eq!(a.digest, b.digest);
    assert_eq!(a.specs, b.specs);
    assert_eq!(a.request, b.request);
    assert!(a.stat.equivalent(&b.stat));
    assert!(a.plans.keys().eq(b.plans.keys()));
    let mut c = Comparison::default();
    for (i, p) in &a.plans {
        assert_eq!(p.version, 7);
        assert!(Arc::ptr_eq(&p.source, &a.source));
        assert_eq!(p.source_digest, a.digest);
        assert_eq!(p.compiler_witness, Some(p.seal));
        compare_numeric_structure(p, &b.plans[i], Policy::default(), "C7a1 ordinary", &mut c)
            .unwrap();
    }
    c.finish().unwrap();
    assert_eq!(a.seal, [0; 32]);
    assert_eq!(a.witness, None);
    assert_eq!(b.witness, Some(b.seal));
    assert_eq!(Arc::strong_count(&a.source), a.plans.len() + 1);
    assert!(!Arc::ptr_eq(&a.source, &b.source));
}
fn check(
    issued: IssuedRequestV1,
    raw: &[&str],
    req: &Request,
    specs: &[InputSpec],
    frozen: (&str, usize, &str),
    census: (usize, usize, usize, usize, usize, usize, usize),
) -> IssuedRequestV1 {
    let (issues, lowers, inst, binds, blocks, edges, maps) = census;
    assert_eq!(observe(), ((issues, lowers, 0), 1, 0));
    let old_tape = raw_tape(raw);
    let a = issued.core();
    assert_eq!(a.source.as_ref(), old_tape);
    assert_eq!(hex(a.digest), frozen.2);
    assert_eq!(hex(issued.request_id()), frozen.0);
    assert_eq!(issued.preimage_bytes(), frozen.1);
    assert_eq!(
        (
            a.plans.len(),
            a.plans.values().map(|p| p.inst.len()).sum::<usize>(),
            a.plans.values().map(|p| p.binds.len()).sum::<usize>()
        ),
        (issues, inst, binds)
    );
    assert_eq!(
        (
            a.stat.graph.iter().count(),
            a.stat.graph.iter().map(|b| b.edges.len()).sum::<usize>(),
            a.stat
                .graph
                .iter()
                .flat_map(|b| &b.edges)
                .map(|e| e.maps.len())
                .sum::<usize>()
        ),
        (blocks, edges, maps)
    );
    let mut start = 0;
    assert_eq!(issued.fragments().len(), raw.len());
    for (ordinal, f) in raw.iter().enumerate() {
        let end = start + f.len();
        let extent = Span { start, end };
        let separator = Span {
            start: end,
            end: end + 1,
        };
        assert_eq!(issued.fragments()[ordinal], Fragment { ordinal, extent });
        assert_eq!(&a.source[start..end], *f);
        assert_eq!(a.source.as_bytes()[end], b'\n');
        assert_eq!(
            issued.map_span(extent),
            Some(MappedSpan::Raw {
                fragment: ordinal,
                local: Span {
                    start: 0,
                    end: f.len()
                },
                combined: extent
            })
        );
        assert_eq!(
            issued.map_span(separator),
            Some(MappedSpan::Synthetic {
                fragment: ordinal,
                combined: separator
            })
        );
        assert_eq!(
            issued.map_span(Span {
                start: end - 1,
                end: end + 1
            }),
            None
        );
        start = end + 1;
    }
    assert_eq!(start, old_tape.len());
    assert_eq!(issued.map_span(ROOT), None);
    assert_eq!(issued.map_span(Span { start, end: start }), None);
    assert_eq!(
        issued.map_span(Span {
            start,
            end: start + 1
        }),
        None
    );
    let old = compile_mixed(&old_tape, req, specs).unwrap();
    assert_eq!(observe(), ((issues, lowers, 0), 1, 1));
    exact_core(issued.core(), &old);
    let weak = Arc::downgrade(&old.source);
    drop(old);
    assert!(weak.upgrade().is_none());
    println!(
        "C7A1_E|{}|{}|{}|{issues}|{lowers}|{inst}|{binds}|{blocks}|{edges}|{maps}",
        old_tape.len(),
        frozen.2,
        frozen.0
    );
    issued
}
fn release(p: IssuedRequestV1) {
    let weak = Arc::downgrade(&p.core().source);
    drop(p);
    assert!(weak.upgrade().is_none());
}
const M1_CENSUS: (usize, usize, usize, usize, usize, usize, usize) = (6, 12, 46, 8, 12, 13, 105);
const ALT_CENSUS: (usize, usize, usize, usize, usize, usize, usize) = (4, 9, 23, 5, 11, 12, 76);

#[test]
fn runtime_a03e0c_c7a1_m1_request_identity_and_exact_core() {
    reset();
    let sp = m1_specs();
    let normal = check(
        build_m1(&M1, 6, false, &sp).unwrap(),
        &M1,
        &old_m1(M1_RANGES, 6, false),
        &sp,
        (
            "20fa3a9c746a3e913620789e096d2a13e096c086488b1536fa4b1db22e410e2a",
            588,
            M1_SHA,
        ),
        M1_CENSUS,
    );
    let fresh = build_m1(&M1, 6, false, &sp).unwrap();
    assert_eq!(observe(), ((6, 12, 0), 1, 0));
    assert_eq!(fresh.request_id(), normal.request_id());
    assert!(!Arc::ptr_eq(&normal.core().source, &fresh.core().source));
    assert!(
        fresh
            .core()
            .plans
            .iter()
            .all(|(i, p)| p.seal == normal.core().plans[i].seal)
    );
    release(fresh);
    release(normal);
    release(check(
        build_m1(&M1, 0, false, &sp).unwrap(),
        &M1,
        &old_m1(M1_RANGES, 0, false),
        &sp,
        (
            "188051f649e38aaf3252ae2a0531179256aa797a1cd37edb4dfceca019082272",
            588,
            M1_SHA,
        ),
        M1_CENSUS,
    ));
    let mut reversed = m1_specs();
    reversed.reverse();
    release(check(
        build_m1(&M1, 6, false, &reversed).unwrap(),
        &M1,
        &old_m1(M1_RANGES, 6, false),
        &reversed,
        (
            "603105e7e93a2053accca195166c03522b6deecef9ef403a54e0477cf7844462",
            588,
            M1_SHA,
        ),
        M1_CENSUS,
    ));
    let mut view = m1_specs();
    view[3] = InputSpec::dense("X", [2, 1], 16, true);
    release(check(
        build_m1(&M1, 6, false, &view).unwrap(),
        &M1,
        &old_m1(M1_RANGES, 6, false),
        &view,
        (
            "de11de75f23a65d6ed4847e4fb608552adb212a6a0d358027f5c2109878222ea",
            588,
            M1_SHA,
        ),
        M1_CENSUS,
    ));
    release(check(
        build_m1(&M1, 6, true, &sp).unwrap(),
        &M1,
        &old_m1(M1_RANGES, 6, true),
        &sp,
        (
            "9ddc7cccf4f1e9cab0509827cea76020850bfee14d0b5ed004a8014a306671df",
            588,
            M1_SHA,
        ),
        M1_CENSUS,
    ));
    no_issue();
}
#[test]
fn runtime_a03e0c_c7a1_exact_raw_crlf_eof_and_tape_cap() {
    reset();
    let sp = m1_specs();
    let p = check(
        build_m1(&CRLF, 6, false, &sp).unwrap(),
        &CRLF,
        &old_m1(CRLF_RANGES, 6, false),
        &sp,
        (
            "b51038f86c4168cfca90e85adbd4303919cc7c9c1e26342ff2d0c8bbf4a9bb97",
            645,
            "1424f3238fdb159dc52a9aa7031461fd6adfcb356676e35825e4913f1851d135",
        ),
        M1_CENSUS,
    );
    for (span, fragment, local) in [
        (Span { start: 49, end: 62 }, 1, Span { start: 17, end: 30 }),
        (
            Span {
                start: 205,
                end: 218,
            },
            5,
            Span { start: 16, end: 29 },
        ),
    ] {
        assert_eq!(
            p.map_span(span),
            Some(MappedSpan::Raw {
                fragment,
                local,
                combined: span
            })
        );
    }
    release(p);
    let mut tail = M1[5].to_owned();
    tail.push('%');
    tail.push_str(&"x".repeat(3933));
    let mut raw = M1;
    raw[5] = &tail;
    assert_eq!(raw_tape(&raw).len(), MAX_TAPE);
    release(check(
        build_m1(&raw, 0, false, &sp).unwrap(),
        &raw,
        &old_m1(M1_RANGES, 0, false),
        &sp,
        (
            "41f2ace36f31b00ae214b0c75d4d0f826362f1e6fac8089d86c215a4a8e6b78a",
            4522,
            "284f09a19264f3422b5ac34b802b7f26ec777064337eb13fe8529a6840ce4894",
        ),
        M1_CENSUS,
    ));
    no_issue();
}
#[test]
fn runtime_a03e0c_c7a1_child_first_and_same_tape_distinct_request() {
    reset();
    let sp = alt_specs();
    release(check(
        build_alt(&ALT, false, 2).unwrap(),
        &ALT,
        &old_alt(2, false),
        &sp,
        (
            "a076efc6cf94a1f1edc5f90df3c4baee4d0f41f9808a8db36414a01d016509f0",
            472,
            ALT_SHA,
        ),
        ALT_CENSUS,
    ));
    release(check(
        build_alt(&ALT, false, 0).unwrap(),
        &ALT,
        &old_alt(0, false),
        &sp,
        (
            "a3cf826a227ff09133c7c80d7eea23f312ea75a6d96aca195ffa0b059d51505a",
            472,
            ALT_SHA,
        ),
        ALT_CENSUS,
    ));
    let single = [ALT[0], "Saved = X;\nP = Z;\r\n% pre tail", ALT[2], ALT[3]];
    let split = [ALT[0], "Saved = X;", "P = Z;\r\n% pre tail", ALT[2], ALT[3]];
    let a = check(
        build_alt(&single, false, 2).unwrap(),
        &single,
        &old_alt(2, false),
        &sp,
        (
            "d3e96682c3323a59e68bb378d0e51979428e59db9208b5888c18a74d21bb8dcd",
            472,
            SAME_SHA,
        ),
        ALT_CENSUS,
    );
    let b = check(
        build_alt(&split, true, 2).unwrap(),
        &split,
        &old_alt(2, true),
        &sp,
        (
            "c45e172ce1de162c6a0aeb2ecf97a224b82d1792ed15ff610b58643ccfe55982",
            485,
            SAME_SHA,
        ),
        (5, 9, 29, 5, 12, 13, 82),
    );
    assert_eq!(a.core().source.as_bytes(), b.core().source.as_bytes());
    assert_eq!(a.core().digest, b.core().digest);
    assert_ne!(a.request_id(), b.request_id());
    assert_ne!(a.core().plans[&1].seal, b.core().plans[&1].seal);
    release(a);
    release(b);
    no_issue();
}

fn refused<T>(result: C7Result<T>, code: &str) -> C7Failure {
    let e = result.err().expect("draft refusal");
    assert_eq!(e.failure.kind, code);
    assert_eq!(e.failure.kernels_started, 0);
    e
}
fn root_refused<T>(result: C7Result<T>, code: &str) {
    let e = refused(result, code);
    assert_eq!(e.failure.span, ROOT);
    assert_eq!(e.origin, None);
    no_issue();
}
#[test]
fn runtime_a03e0c_c7a1_bounded_registration_and_metadata() {
    reset();
    let mut t = DraftTapeV1::new();
    let p = t.numeric("X=X;").unwrap();
    let DraftPiece::Numeric(p) = p.piece else {
        panic!("numeric token")
    };
    assert_eq!(p.ordinal, 0);
    root_refused(t.numeric(""), "C7_FRAGMENT");
    root_refused(t.numeric("非"), "C7_FRAGMENT");
    let oversize = "é".repeat(MAX_TAPE);
    root_refused(t.numeric(&oversize), "C7_LIMIT");
    assert_eq!((t.raw.len(), t.bytes), (1, 5));
    let q = t.numeric("Y=X;").unwrap();
    let DraftPiece::Numeric(q) = q.piece else {
        panic!("numeric token")
    };
    assert_eq!(q.ordinal, 1);
    assert!(Arc::ptr_eq(&p.brand, &q.brand));

    let cap = "x".repeat(MAX_TAPE - 1);
    let mut t = DraftTapeV1::new();
    t.numeric(&cap).unwrap();
    root_refused(t.numeric("x"), "C7_LIMIT");
    assert_eq!((t.raw.len(), t.bytes), (1, MAX_TAPE));
    let mut t = DraftTapeV1::new();
    for i in 0..MAX_BLOCKS {
        let p = t.numeric("X").unwrap();
        let DraftPiece::Numeric(p) = p.piece else {
            panic!("numeric token")
        };
        assert_eq!(p.ordinal, i);
    }
    root_refused(t.numeric("X"), "C7_LIMIT");
    let mut s = DraftSeqV1::new();
    for _ in 0..MAX_BLOCKS {
        s.push(DraftPieceV1::identity()).unwrap();
    }
    root_refused(s.push(DraftPieceV1::identity()), "C7_LIMIT");
    assert_eq!(s.pieces.len(), MAX_BLOCKS);

    root_refused(
        DraftPieceV1::call(&"a".repeat(49), &["X"], "X"),
        "C7_PROFILE",
    );
    root_refused(
        DraftPieceV1::call("step", &["X"; MAX_SLOTS + 1], "X"),
        "C7_LIMIT",
    );
    root_refused(
        DraftPieceV1::repeat("N", 65, seq([DraftPieceV1::identity()]).unwrap()),
        "C7_LIMIT",
    );
    root_refused(
        DraftDefinitionV1::new(
            "step",
            &["U"],
            "R",
            seq([DraftPieceV1::identity()]).unwrap(),
        ),
        "C7_PROFILE",
    );
    let mut specs = m1_specs();
    specs[0] = InputSpec::coo("A", [2, 2], 2);
    root_refused(build_m1(&M1, 6, false, &specs), "C7_PROFILE");

    let mut tail = M1[5].to_owned();
    tail.push('%');
    tail.push_str(&"x".repeat(3934));
    let mut raw = M1;
    raw[5] = &tail;
    assert_eq!(raw_tape(&raw).len(), MAX_TAPE + 1);
    root_refused(build_m1(&raw, 0, false, &m1_specs()), "C7_LIMIT");
}
fn token(p: &mut DraftPieceV1) -> &mut FragmentToken {
    let DraftPiece::Numeric(t) = &mut p.piece else {
        panic!("numeric token")
    };
    t
}
#[test]
fn runtime_a03e0c_c7a1_brand_and_exact_consumption() {
    reset();
    let (t, mut root, child) = m1_draft(&M1, 6, false).unwrap();
    let mut foreign = DraftTapeV1::new();
    let mut f = foreign.numeric(M1[0]).unwrap();
    assert_eq!(token(&mut f).ordinal, 0);
    // Same ordinal, distinct owner: consuming the foreign piece must fail.
    root.pieces[0] = f;
    root_refused(finish(t, root, child, &m1_specs()), "C7_BRAND");
    let (t, mut root, child) = m1_draft(&M1, 6, false).unwrap();
    let x = token(&mut root.pieces[0]);
    x.brand = Arc::clone(&foreign.brand);
    x.ordinal = usize::MAX;
    root_refused(finish(t, root, child, &m1_specs()), "C7_BRAND");
    let (t, mut root, child) = m1_draft(&M1, 6, false).unwrap();
    token(&mut root.pieces[2]).ordinal = 0;
    root_refused(finish(t, root, child, &m1_specs()), "C7_FRAGMENT_USE");
    let (t, mut root, child) = m1_draft(&M1, 6, false).unwrap();
    token(&mut root.pieces[0]).ordinal = usize::MAX;
    root_refused(finish(t, root, child, &m1_specs()), "C7_FRAGMENT_USE");
    let (mut t, root, child) = m1_draft(&M1, 6, false).unwrap();
    let unused = t.numeric("Y=Y;").unwrap();
    root_refused(finish(t, root, child, &m1_specs()), "C7_FRAGMENT_USE");
    drop(unused);
    // Corrupt only private cached metadata: census the actual tree rather
    // than allowing a misleading small cache to bypass the final bounds.
    let (t, mut root, child) = m1_draft(&M1, 6, false).unwrap();
    root.pieces
        .extend((0..MAX_BLOCKS).map(|_| DraftPieceV1::identity()));
    root.stats = DraftStats::default();
    root_refused(finish(t, root, child, &m1_specs()), "C7_LIMIT");
}
#[test]
fn runtime_a03e0c_c7a1_actual_parser_failure_mapping_and_partition() {
    reset();
    for comment in ["% no statement", " \t\r\n;;;"] {
        let mut raw = M1;
        raw[0] = comment;
        root_refused(build_m1(&raw, 6, false, &m1_specs()), "C7_FRAGMENT");
    }
    let mut raw = M1;
    raw[0] = "Saved = ";
    let e = refused(build_m1(&raw, 6, false, &m1_specs()), "R_EXPR");
    assert_eq!(e.failure.span, Span { start: 8, end: 9 });
    assert_eq!(
        e.origin,
        Some(MappedSpan::Synthetic {
            fragment: 0,
            combined: e.failure.span
        })
    );
    no_issue();
    raw[5] = "R=gemm_f64(U,V);@";
    let local = Span {
        start: raw[5].len() - 1,
        end: raw[5].len(),
    };
    let start = raw[..5].iter().map(|s| s.len() + 1).sum::<usize>();
    let e = refused(build_m1(&raw, 6, false, &m1_specs()), "R_LEX_UNSUPPORTED");
    assert_eq!(
        e.failure.span,
        Span {
            start: start + local.start,
            end: start + local.end
        }
    );
    assert_eq!(
        e.origin,
        Some(MappedSpan::Raw {
            fragment: 5,
            local,
            combined: e.failure.span
        })
    );
    no_issue();

    let f = [
        Fragment {
            ordinal: 0,
            extent: Span { start: 0, end: 3 },
        },
        Fragment {
            ordinal: 1,
            extent: Span { start: 4, end: 7 },
        },
    ];
    let valid = [
        Span { start: 0, end: 1 },
        Span { start: 1, end: 3 },
        Span { start: 4, end: 7 },
    ];
    assert_eq!(
        partition(&valid, &f).unwrap(),
        [range((0, 2, 0, 3)), range((2, 1, 4, 7))]
    );
    for bad in [
        vec![Span { start: 2, end: 4 }],
        vec![Span { start: 3, end: 4 }],
        vec![Span { start: 8, end: 9 }],
        vec![Span { start: 1, end: 1 }],
        vec![Span { start: 0, end: 2 }, Span { start: 1, end: 3 }],
        vec![Span { start: 4, end: 7 }, Span { start: 0, end: 3 }],
    ] {
        let e = refused(partition(&bad, &f), "C7_SOURCE_MAP");
        assert_eq!(e.failure.span, *bad.last().unwrap());
        assert_eq!(e.origin, None);
    }
    root_refused(partition(&valid[..2], &f), "C7_FRAGMENT");
    let mut bad_map = f;
    bad_map[1].extent.start = 2;
    root_refused(partition(&valid, &bad_map), "C7_SOURCE_MAP");
    assert_eq!(map_span(&f, ROOT), None);
    assert_eq!(map_span(&f, Span { start: 2, end: 4 }), None);
    assert_eq!(map_span(&f, Span { start: 8, end: 8 }), None);
    assert_eq!(map_span(&f, Span { start: 8, end: 9 }), None);
    no_issue();
}
#[test]
fn runtime_a03e0c_c7a1_max_zero_still_compiles_cold_child() {
    reset();
    for (child, code) in [
        ("% F0 (child)\nR=gemm_f64(V,U);", "R4_GEMM_SHAPE"),
        ("% F0 (child)\nR=gemm_f64(A,V);", "R_UNKNOWN_NAME"),
        ("% F0 (child)\nR=gemm_f64(U,U);", "C6_CARRY"),
    ] {
        let mut raw = M1;
        raw[5] = child;
        let sp = m1_specs();
        let e = refused(build_m1(&raw, 0, false, &sp), code);
        let new_counts = observe();
        let old = compile_mixed(&raw_tape(&raw), &old_m1(M1_RANGES, 0, false), &sp).unwrap_err();
        let old_counts = observe();
        assert_eq!(e.failure, old);
        assert_eq!(new_counts, old_counts);
        assert_eq!((new_counts.0.2, new_counts.2), (0, 0));
        assert_eq!(new_counts.1, 1);
        // Preserve actual ordinary failure spans, not a guessed fragment offset.
        let expected = match code {
            "R4_GEMM_SHAPE" => Some(MappedSpan::Raw {
                fragment: 5,
                local: Span { start: 15, end: 28 },
                combined: Span {
                    start: 147,
                    end: 160,
                },
            }),
            "R_UNKNOWN_NAME" => Some(MappedSpan::Raw {
                fragment: 5,
                local: Span { start: 24, end: 25 },
                combined: Span {
                    start: 156,
                    end: 157,
                },
            }),
            _ => None,
        };
        assert_eq!(e.origin, expected);
        println!("C7A1_E_COLD|{code}|{new_counts:?}|{:?}", e.failure.span);
    }
    no_issue();
}
