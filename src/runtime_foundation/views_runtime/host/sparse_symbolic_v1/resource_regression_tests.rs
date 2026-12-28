// Independent frozen public R1 resource regression.
// No intrusive observers, private source constructors or held-out fixtures.
use super::*;
use std::sync::Arc;
type A = SymbolicAllocationV1;
type G = WorkGroupV1;
type K = SymbolicEventKindV1;
type P = SymbolicPhaseV1;
#[derive(Clone, Copy)]
struct ExpectedState {
    main: [u64; 9],
    data: [u64; 18],
    groups: [u64; WORK_GROUP_COUNT],
}
#[derive(Clone, Copy)]
struct ExpectedCut {
    phase: P,
    kind: K,
    state: ExpectedState,
}
#[derive(Clone, Copy)]
struct ExpectedResult {
    f: u64,
    u: u64,
    r: [u64; 3],
    retained: u64,
    pattern: [u8; 32],
    plan: [u8; 32],
    p: &'static [u32],
    q: &'static [u32],
    source_ptr: &'static [u32],
    source_rows: &'static [u32],
    lptr: &'static [u32],
    lrow: &'static [u32],
    iptr: &'static [u32],
    pairs: &'static [[u32; 2]],
}
#[derive(Clone, Copy)]
struct ExpectedError {
    reason: &'static str,
    phase: P,
    need: Option<u64>,
    cap: Option<u64>,
    delta: Option<u64>,
}
struct ExpectedFixture {
    name: &'static str,
    n: u64,
    m: u64,
    owner: u64,
    order_owner: u64,
    caps: [u64; 4],
    final_state: ExpectedState,
    result: Option<ExpectedResult>,
    error: Option<ExpectedError>,
    cuts: &'static [ExpectedCut],
}
include!("resource_regression_data.rs");
fn limits(f: &ExpectedFixture) -> SparseSymbolicLimitsV1 {
    SparseSymbolicLimitsV1 {
        resident_bytes: f.caps[0],
        work: f.caps[1],
        payload_bytes: f.caps[2],
        max_fill: f.caps[3],
    }
}
fn state(p: &SymbolicProgressV1, s: ExpectedState, label: &str) {
    assert_eq!(
        [
            p.work,
            p.polls,
            p.fill_lower_bound,
            p.counted_fill,
            p.current_resident_bytes,
            p.peak_resident_bytes,
            p.reserve_requests,
            p.successful_reserves,
            p.scratch_drops
        ],
        s.main,
        "{label}: primary progress"
    );
    assert_eq!(
        [
            p.pointer_pairs_checked,
            p.source_rows_checked,
            p.raw_words_checked,
            p.mirrors_found,
            p.diagonals_found,
            p.permutation_words_written,
            p.permutation_words_verified,
            p.parent_words_verified,
            p.count_unique_completed,
            p.emit_unique_completed,
            p.copied_source_words,
            p.l_rows_verified,
            p.incidence_counts_completed,
            p.incidence_writes_completed,
            p.incidence_pairs_verified,
            p.hash_header_bytes,
            p.hash_feed_bytes,
            p.hash_compression_blocks
        ],
        s.data,
        "{label}: semantic progress"
    );
    assert_eq!(p.work_groups, s.groups, "{label}: exact work group ledger");
}
fn canonical(n: usize, cols: &[Vec<u64>]) -> Handle {
    let m = cols.iter().map(Vec::len).sum::<usize>();
    let mut ptr = Vec::with_capacity(n + 1);
    let mut row = Vec::with_capacity(m);
    let mut raw = Vec::with_capacity(8 * m);
    ptr.push(0);
    for col in cols {
        for &i in col {
            row.push(i);
            raw.extend_from_slice(&1.0_f64.to_le_bytes());
        }
        ptr.push(row.len() as u64);
    }
    Handle::csc_canonical([n as u64, n as u64], ptr, row, raw).unwrap()
}
fn graph(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<u64>> {
    let mut c = (0..n).map(|j| vec![j as u64]).collect::<Vec<_>>();
    for &(i, j) in edges {
        c[i].push(j as u64);
        c[j].push(i as u64);
    }
    for v in &mut c {
        v.sort_unstable();
        v.dedup();
    }
    c
}
fn input(f: &ExpectedFixture) -> (Handle, Option<Vec<u32>>) {
    let name = f.name;
    let n = f.n as usize;
    let perm_spare = name == "cycle-perm-provided-spare";
    let (cols, order) = if name == "invalid-mirror-wins-diag" {
        (vec![vec![1], vec![1]], None)
    } else if name == "invalid-earlier-diag" {
        (vec![vec![1], vec![0, 1], vec![1, 2]], None)
    } else if name == "invalid-perm-duplicate" {
        (graph(n, &[(0, 1)]), Some(vec![2, 2, 0]))
    } else if name == "invalid-perm-range" {
        (graph(n, &[(0, 1)]), Some(vec![2, 3, 0]))
    } else if name == "invalid-perm-length" || name == "hard-cap-wins-perm-length" {
        (graph(n, &[(0, 1)]), Some(vec![2, 0]))
    } else if name.starts_with("chain-perm") {
        (graph(n, &[(0, 1), (1, 2)]), Some(vec![2, 0, 1]))
    } else if name.starts_with("cycle-") {
        (
            graph(n, &[(0, 1), (1, 2), (2, 3), (3, 0)]),
            if perm_spare {
                Some(vec![2, 0, 3, 1])
            } else {
                None
            },
        )
    } else if name == "disconnected" {
        (graph(n, &[(0, 2)]), None)
    } else if name == "triangle" {
        (graph(n, &[(0, 1), (1, 2), (0, 2)]), None)
    } else if name.starts_with("star-") {
        (graph(n, &(1..n).map(|i| (0, i)).collect::<Vec<_>>()), None)
    } else if name == "scalar-provided-spare" {
        (graph(n, &[]), Some(vec![0]))
    } else if name.starts_with("provided-identity") {
        (graph(n, &[]), Some((0..n as u32).collect()))
    } else {
        (graph(n, &[]), None)
    };
    let a = canonical(n, &cols);
    let p = order.map(|v| {
        let mut p = Vec::with_capacity((f.order_owner / 4) as usize);
        p.extend(v);
        assert_eq!(p.capacity() as u64 * 4, f.order_owner);
        p
    });
    assert_eq!(a.descriptor().unwrap().backing_bytes, f.owner);
    (a, p)
}
fn order(p: &Option<Vec<u32>>) -> SparseOrderV1<'_> {
    p.as_ref()
        .map_or(SparseOrderV1::Natural, SparseOrderV1::Provided)
}
fn check_quote(f: &ExpectedFixture, a: &Handle, p: &Option<Vec<u32>>) {
    if f.name.contains("perm-length") {
        return;
    }
    let q = analyze_quote(a, order(p)).unwrap();
    assert_eq!(
        (
            q.n,
            q.m,
            q.source_owner_bytes,
            q.permutation_owner_bytes,
            q.phase1_resident_bytes,
            q.fill_lower_bound,
            q.mathematical_fill_upper_bound
        ),
        (
            f.n,
            f.m,
            f.owner,
            f.order_owner,
            f.owner + f.order_owner + 20 * f.n,
            f.n,
            f.n * (f.n + 1) / 2
        )
    );
    assert_eq!(q.hard_limits, SparseSymbolicLimitsV1::default());
    assert_eq!(
        q.order,
        if p.is_some() {
            SparseOrderKindV1::Provided
        } else {
            SparseOrderKindV1::Natural
        }
    );
}
type Actual = Result<(SparseSymbolicPlanV1, SymbolicReceiptV1), SymbolicErrorV1>;
fn trace(
    f: &ExpectedFixture,
    a: &Handle,
    p: &Option<Vec<u32>>,
    cancel: Option<u64>,
    verify: bool,
) -> Actual {
    let refs = Arc::strong_count(&a.0);
    let buffers = a.as_csc().unwrap();
    let ptrs = (buffers.0.as_ptr(), buffers.1.as_ptr(), buffers.2.as_ptr());
    let perm_ptr = p.as_ref().map(|v| v.as_ptr());
    let mut next = 0;
    let mut cancel_event = None;
    let result = analyze_with_probe(a, order(p), limits(f), &mut |e, progress| {
        assert_eq!(
            Arc::strong_count(&a.0),
            refs,
            "{}: source reference cloned",
            f.name
        );
        if verify && next < f.cuts.len() && f.cuts[next].state.main[1] == progress.polls {
            let c = f.cuts[next];
            assert_eq!(
                (e.phase, e.kind),
                (c.phase, c.kind),
                "{} cut {}",
                f.name,
                progress.polls
            );
            state(progress, c.state, f.name);
            next += 1;
        }
        if cancel == Some(progress.polls - 1) {
            cancel_event = Some((e, *progress));
            true
        } else {
            false
        }
    });
    assert_eq!(Arc::strong_count(&a.0), refs);
    let b = a.as_csc().unwrap();
    assert_eq!((b.0.as_ptr(), b.1.as_ptr(), b.2.as_ptr()), ptrs);
    assert_eq!(p.as_ref().map(|v| v.as_ptr()), perm_ptr);
    if let Some((ev, pr)) = cancel_event {
        let e = result.as_ref().unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.phase, e.event, e.progress),
            (
                "R_CANCELLED",
                SymbolicStageV1::Analyze,
                ev.phase,
                Some(ev),
                pr
            ),
            "{} cancelled prefix",
            f.name
        );
    } else if verify {
        assert_eq!(next, f.cuts.len(), "{} missing expected cut", f.name);
    }
    result
}
fn success(f: &ExpectedFixture, r: Actual) -> SparseSymbolicPlanV1 {
    let (plan, receipt) = r.unwrap();
    let x = f.result.unwrap();
    state(&receipt.progress, f.final_state, f.name);
    assert_eq!(
        (
            receipt.n,
            receipt.m,
            receipt.f,
            receipt.u,
            receipt.phase2_resident_bytes,
            receipt.phase3_resident_bytes,
            receipt.retained_plan_bytes,
            receipt.resident_bytes,
            receipt.payload_bytes,
            receipt.response_bytes
        ),
        (
            f.n,
            f.m,
            x.f,
            x.u,
            x.r[1],
            x.r[2],
            x.retained,
            f.final_state.main[5],
            f.final_state.main[5] + 4096,
            0
        )
    );
    let desc = plan.descriptor();
    assert_eq!(
        (
            desc.n,
            desc.m,
            desc.f,
            desc.u,
            desc.retained_plan_bytes,
            desc.pattern_digest,
            desc.plan_digest
        ),
        (f.n, f.m, x.f, x.u, x.retained, x.pattern, x.plan)
    );
    assert_eq!(
        (desc.algorithm, desc.pattern_kind),
        (ALGORITHM, PATTERN_KIND)
    );
    if f.n <= 16 {
        assert_eq!(plan.permutation(), (x.p, x.q));
        assert_eq!(plan.factor_pattern(), (x.lptr, x.lrow));
        assert_eq!(plan.original_pattern(), (x.source_ptr, x.source_rows));
        assert_eq!(plan.row_incidence(), (x.iptr, x.pairs));
    } else {
        let (p, q) = plan.permutation();
        let (lptr, lrow) = plan.factor_pattern();
        let (iptr, pairs) = plan.row_incidence();
        assert_eq!(p.len(), f.n as usize);
        assert_eq!(q, p);
        assert_eq!(lrow, p);
        assert_eq!(lptr.len(), p.len() + 1);
        assert!(lptr.iter().enumerate().all(|(i, &v)| i == v as usize));
        assert!(iptr.iter().all(|&v| v == 0));
        assert!(pairs.is_empty());
    }
    plan
}
fn failure(f: &ExpectedFixture, r: Actual) {
    let e = r.unwrap_err();
    let x = f.error.unwrap();
    // Root-reviewed R1 clarification: attempted dynamic fill entry is delta 1,
    // not six work credits. Preflight minFill has no attempted increment.
    // Original independent JSON and all arithmetic/counter expectations unchanged.
    let expected_delta = if x.reason == "FILL_LIMIT" && x.phase == P::Count {
        Some(1)
    } else {
        x.delta
    };
    assert_eq!(
        (e.code, e.stage, e.phase, e.need, e.cap, e.requested_delta),
        (
            format!("R_A04_SPS_{}", x.reason).as_str(),
            SymbolicStageV1::Analyze,
            x.phase,
            x.need,
            x.cap,
            expected_delta
        ),
        "{} refusal",
        f.name
    );
    // On refusal we still compare independent charged action ledger and actual semantic prefix.
    state(&e.progress, f.final_state, f.name);
    if f.name.starts_with("star-800") {
        assert_eq!((e.coords.col, e.coords.row), (Some(774), Some(49)));
    }
    if f.name.starts_with("star-512") && x.reason == "FILL_LIMIT" {
        assert_eq!((e.coords.col, e.coords.row), (Some(446), Some(253)));
    }
    if f.name.starts_with("star-32") {
        assert_eq!((e.coords.col, e.coords.row), (Some(31), Some(30)));
    }
}
#[test]
fn sparse_resource_regression_tiny_and_all_cuts() {
    for f in PUBLIC_FIXTURES
        .iter()
        .filter(|f| f.result.is_some() && !f.name.ends_with("-exact"))
    {
        let (a, p) = input(f);
        check_quote(f, &a, &p);
        let weak = Arc::downgrade(&a.0);
        let before = a.as_csc().unwrap();
        let raw_before = (before.0.to_vec(), before.1.to_vec(), before.2.to_vec());
        let plan = success(f, trace(f, &a, &p, None, true));
        let cloned = plan.clone();
        assert!(Arc::ptr_eq(&plan.0, &cloned.0));
        for cut in f.cuts {
            let err = trace(f, &a, &p, Some(cut.state.main[1] - 1), true).unwrap_err();
            assert_eq!(err.code, "R_CANCELLED");
            let retry = success(f, trace(f, &a, &p, None, true));
            assert_eq!(retry.descriptor(), plan.descriptor());
        }
        assert_eq!(
            a.as_csc().unwrap(),
            (&raw_before.0[..], &raw_before.1[..], &raw_before.2[..])
        );
        drop(a);
        drop(p);
        assert!(weak.upgrade().is_none());
        assert_eq!(cloned.descriptor(), plan.descriptor());
        assert_eq!(cloned.factor_pattern(), plan.factor_pattern());
    }
}
#[test]
fn sparse_resource_regression_caps_and_star_prefixes() {
    for f in PUBLIC_FIXTURES
        .iter()
        .filter(|f| f.error.is_some() || f.name.ends_with("-exact"))
    {
        let (a, p) = input(f);
        let r = trace(f, &a, &p, None, true);
        if f.error.is_some() {
            failure(f, r);
        } else {
            success(f, r);
        }
    }
}
#[test]
fn sparse_resource_regression_large() {
    for f in LARGE_FIXTURES {
        let (a, p) = input(f);
        check_quote(f, &a, &p);
        let r = trace(f, &a, &p, None, true);
        if f.error.is_some() {
            failure(f, r);
            continue;
        }
        let plan = success(f, r);
        if f.name.ends_with("-exact") {
            continue;
        }
        for cut in f.cuts.iter().filter(|c| {
            matches!(
                c.kind,
                K::BeforeFillAdmission | K::AfterFillAdmission | K::BeforePublish | K::Commit
            ) || matches!(
                (c.phase, c.kind),
                (P::HashPattern, K::Begin) | (P::HashPlan, K::Begin)
            )
        }) {
            let e = trace(f, &a, &p, Some(cut.state.main[1] - 1), true).unwrap_err();
            assert_eq!(e.code, "R_CANCELLED");
        }
        let retry = success(f, trace(f, &a, &p, None, true));
        assert_eq!(retry.descriptor(), plan.descriptor());
    }
}
#[test]
fn sparse_resource_regression_quote_type_shape_and_commit() {
    let dense = Handle::dense_f64_nd(&[1, 1], vec![1.]).unwrap();
    let e = analyze_quote(&dense, SparseOrderV1::Natural).unwrap_err();
    assert_eq!(e.code, "R_A04_SPS_TYPE");
    assert_eq!(e.stage, SymbolicStageV1::Quote);
    let f = PUBLIC_FIXTURES.iter().find(|f| f.name == "scalar").unwrap();
    let (a, p) = input(f);
    let flag = AtomicBool::new(false);
    let r = analyze_with_probe(&a, order(&p), limits(f), &mut |e, _| {
        if e.kind == K::Commit {
            flag.store(true, Ordering::Release);
        }
        false
    })
    .unwrap();
    assert!(flag.load(Ordering::Acquire));
    assert_eq!(r.0.descriptor().f, 1);
}
