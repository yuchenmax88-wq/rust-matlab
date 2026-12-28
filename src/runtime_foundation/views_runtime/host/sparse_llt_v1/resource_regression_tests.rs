// Public synthetic resource regression, independent frozen 01b R2 expectation literals.
#![allow(clippy::result_large_err)]
use super::super::sparse_symbolic_v1 as symbolic;
use super::*;
use crate::value_foundation::{Endian, FloatPolicy};
use std::sync::Arc;
type A = LltAllocationV1;
type G = LltWorkGroupV1;
type K = LltEventKindV1;
type P = LltPhaseV1;
#[derive(Clone, Copy)]
struct ExpectedState {
    main: [u64; 12],
    data: [u64; 35],
    groups: [u64; LLT_WORK_GROUP_COUNT],
    last_capacity: Option<u64>,
    scale: Option<u64>,
    eps: Option<u64>,
}
#[derive(Clone, Copy)]
struct ExpectedCut {
    phase: P,
    kind: K,
    state: ExpectedState,
}
#[derive(Clone, Copy)]
struct ExpectedResult {
    source: [u8; 32],
    factor: [u8; 32],
    scale: u64,
    eps: u64,
    values: &'static [u64],
}
#[derive(Clone, Copy)]
struct ExpectedError {
    reason: &'static str,
    phase: P,
    need: Option<u64>,
    cap: Option<u64>,
    delta: Option<u64>,
    op: Option<&'static str>,
    raw: Option<u64>,
    mirror: Option<u64>,
    actual: Option<u64>,
    expected: Option<u64>,
    coords: LltCoordsV1,
}
struct ExpectedFixture {
    name: &'static str,
    quote: SparseLltQuoteV1,
    caps: [u64; 3],
    plan_ptr: &'static [u64],
    plan_rows: &'static [u64],
    plan_order: &'static [u32],
    source_ptr: &'static [u64],
    source_rows: &'static [u64],
    source_bits: &'static [u64],
    result: Option<ExpectedResult>,
    error: Option<ExpectedError>,
    final_state: ExpectedState,
    cuts: &'static [ExpectedCut],
}
include!("resource_regression_data.rs");
fn limits(f: &ExpectedFixture) -> SparseLltLimitsV1 {
    SparseLltLimitsV1 {
        resident_bytes: f.caps[0],
        work: f.caps[1],
        payload_bytes: f.caps[2],
    }
}
fn state(p: &LltProgressV1, s: ExpectedState, label: &str) {
    assert_eq!(
        [
            p.work,
            p.polls,
            p.current_resident_bytes,
            p.peak_resident_bytes,
            p.reserve_requests,
            p.successful_reserves,
            p.scratch_drops,
            p.source_owner_bytes,
            p.plan_owner_bytes,
            p.packed_capacity_bytes,
            p.dot_capacity_bytes,
            p.mark_capacity_bytes
        ],
        s.main,
        "{label}: primary/owner progress"
    );
    assert_eq!(
        (
            p.requested_capacity_bytes,
            p.actual_capacity_bytes,
            p.scale_bits,
            p.threshold_bits
        ),
        (s.last_capacity, s.last_capacity, s.scale, s.eps),
        "{label}: capacity/scale"
    );
    assert_eq!(
        [
            p.rebind_ptr_completed,
            p.rebind_row_completed,
            p.raw_words_checked,
            p.scale_words_completed,
            p.original_diagonals_checked,
            p.mirror_comparisons_completed,
            p.mirror_steps,
            p.hash_header_bytes,
            p.hash_feed_bytes,
            p.hash_compression_blocks,
            p.init_values,
            p.init_dot,
            p.init_mark,
            p.slots_prepared,
            p.source_maps_completed,
            p.normalization_attempts,
            p.normalization_completed,
            p.incident_reads_completed,
            p.product_attempts,
            p.products_completed,
            p.dot_add_attempts,
            p.dot_adds_completed,
            p.updates_completed,
            p.subtract_attempts,
            p.subtracts_completed,
            p.diagonal_checks,
            p.ratio_attempts,
            p.ratios_completed,
            p.sqrt_attempts,
            p.sqrts_completed,
            p.divide_attempts,
            p.divides_completed,
            p.pivots_completed,
            p.slots_written,
            p.columns_completed
        ],
        s.data,
        "{label}: exact semantic progress"
    );
    assert_eq!(p.work_groups, s.groups, "{label}: work group ledger");
}
fn canonical(n: u64, ptr: &[u64], row: &[u64], values: &[u64]) -> Handle {
    let bytes: Vec<_> = values
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .into_vec();
    Handle::csc_canonical([n, n], ptr.to_vec(), row.to_vec(), bytes).unwrap()
}
fn star(n: usize) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let mut ptr = vec![0];
    let mut row = Vec::new();
    let mut v = Vec::new();
    for j in 0..n {
        if j == 0 {
            for i in 0..n {
                row.push(i as u64);
                v.push(if i == 0 {
                    ((n + 1) as f64).to_bits()
                } else {
                    (-1.0_f64).to_bits()
                });
            }
        } else {
            row.extend([0, j as u64]);
            v.extend([(-1.0_f64).to_bits(), 2.0_f64.to_bits()]);
        }
        ptr.push(row.len() as u64);
    }
    (ptr, row, v)
}
fn input(f: &ExpectedFixture) -> (SparseSymbolicPlanV1, Handle) {
    let q = &f.quote;
    let n = q.n;
    let (pp, pr, sp, sr, sv, order) = if !f.plan_ptr.is_empty() {
        (
            f.plan_ptr.to_vec(),
            f.plan_rows.to_vec(),
            f.source_ptr.to_vec(),
            f.source_rows.to_vec(),
            f.source_bits.to_vec(),
            f.plan_order.to_vec(),
        )
    } else if f.name.starts_with("star-") {
        let (ptr, rows, val) = star(n as usize);
        let order = if f.name.starts_with("star-leaf") {
            (1..n as u32).chain(std::iter::once(0)).collect()
        } else {
            Vec::new()
        };
        (ptr.clone(), rows.clone(), ptr, rows, val, order)
    } else {
        let ptr: Vec<_> = (0..=n).collect();
        let rows: Vec<_> = (0..n).collect();
        let v = vec![1.0_f64.to_bits(); n as usize];
        let p = if q.order == symbolic::SparseOrderKindV1::Provided {
            (0..n as u32).collect()
        } else {
            Vec::new()
        };
        (ptr.clone(), rows.clone(), ptr, rows, v, p)
    };
    let base = canonical(n, &pp, &pr, &vec![1.0_f64.to_bits(); pr.len()]);
    let base_weak = Arc::downgrade(&base.0);
    let ord = if q.order == symbolic::SparseOrderKindV1::Provided {
        symbolic::SparseOrderV1::Provided(&order)
    } else {
        symbolic::SparseOrderV1::Natural
    };
    let (plan, _) = symbolic::analyze(
        &base,
        ord,
        symbolic::SparseSymbolicLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    drop(base);
    assert!(
        base_weak.upgrade().is_none(),
        "symbolic plan retained source"
    );
    let d = plan.descriptor();
    assert_eq!(
        (d.n, d.m, d.f, d.u, d.retained_plan_bytes, d.order),
        (n, q.m, q.f, q.u, q.plan_owner_bytes, q.order)
    );
    let a = if f.name.starts_with("legacy-") {
        let sh = Shape::new(&[n, n], Policy::default()).unwrap();
        let bytes: Vec<_> = sv.iter().flat_map(|v| v.to_le_bytes()).collect();
        // Existing genuine legacy wire ingress accepts explicit signed zeros.
        let c = Csc::from_wire(
            sh,
            &sp,
            &sr,
            &bytes,
            Endian::Little,
            FloatPolicy::Finite,
            Policy::default(),
        )
        .unwrap();
        Handle(Arc::new(Value::SparseCsc(c)))
    } else {
        canonical(n, &sp, &sr, &sv)
    };
    assert_eq!(a.descriptor().unwrap().backing_bytes, q.source_owner_bytes);
    (plan, a)
}
fn quote(f: &ExpectedFixture, plan: &SparseSymbolicPlanV1, a: &Handle) {
    let actual = factor_quote(plan, a);
    if f.quote.work_floor > f.quote.hard_limits.work {
        let e = actual.unwrap_err();
        assert_eq!(
            (
                e.code,
                e.stage,
                e.phase,
                e.resource,
                e.need,
                e.cap,
                e.requested_delta,
                e.progress.work,
                e.progress.polls
            ),
            (
                "R_A04_SPLLT_WORK_LIMIT",
                LltStageV1::Quote,
                P::Admission,
                Some(LltResourceV1::Work),
                Some(f.quote.work_floor),
                Some(f.quote.hard_limits.work),
                Some(f.quote.work_floor),
                0,
                0
            )
        );
    } else {
        assert_eq!(actual.unwrap(), f.quote, "{} exact metadata quote", f.name);
    }
}
fn plan_pointers(plan: &SparseSymbolicPlanV1) -> [*const u32; 7] {
    let a = plan.numeric_authority();
    [
        a.source_ptr.as_ptr(),
        a.source_rows.as_ptr(),
        a.p.as_ptr(),
        a.q.as_ptr(),
        a.lptr.as_ptr(),
        a.lrows.as_ptr(),
        a.incident_ptr.as_ptr(),
    ]
}
type Actual = Result<(SparseLltFactorV1, SparseLltReceiptV1), SparseLltErrorV1>;
fn trace(f: &ExpectedFixture, plan: &SparseSymbolicPlanV1, a: &Handle, cut: Option<u64>) -> Actual {
    let source_refs = Arc::strong_count(&a.0);
    let plan_ptrs = plan_pointers(plan);
    let source = a.as_csc().unwrap();
    let src_ptr = (source.0.as_ptr(), source.1.as_ptr(), source.2.as_ptr());
    let mut next = 0;
    let mut canceled = None;
    let result = factor_with_probe(plan, a, limits(f), &mut |e, p| {
        let pending = if e.kind == K::Commit { 1 } else { 0 };
        assert_eq!(
            Arc::strong_count(&a.0),
            source_refs + pending,
            "{} source cloned before pending",
            f.name
        );
        if next < f.cuts.len() && f.cuts[next].state.main[1] == p.polls {
            let x = f.cuts[next];
            assert_eq!(
                (e.phase, e.kind),
                (x.phase, x.kind),
                "{} cut {}",
                f.name,
                p.polls
            );
            state(p, x.state, f.name);
            next += 1;
        }
        if cut == Some(p.polls - 1) {
            canceled = Some((e, *p));
            true
        } else {
            false
        }
    });
    if let Some((event, p)) = canceled {
        let e = result.as_ref().unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.phase, e.event, e.coords, e.progress),
            (
                "R_CANCELLED",
                LltStageV1::Factor,
                event.phase,
                Some(event),
                event.coords,
                p
            )
        );
    } else {
        assert_eq!(next, f.cuts.len(), "{} missing expected cuts", f.name);
    }
    let pending = usize::from(result.is_ok());
    assert_eq!(plan_pointers(plan), plan_ptrs);
    assert_eq!(Arc::strong_count(&a.0), source_refs + pending);
    let src = a.as_csc().unwrap();
    assert_eq!((src.0.as_ptr(), src.1.as_ptr(), src.2.as_ptr()), src_ptr);
    result
}
fn verify_success(f: &ExpectedFixture, r: Actual) -> SparseLltFactorV1 {
    let (x, rec) = r.unwrap();
    let e = f.result.unwrap();
    state(&rec.progress, f.final_state, f.name);
    assert_eq!(rec.quote, f.quote);
    let desc = x.descriptor();
    assert_eq!(
        (
            desc.source_digest,
            desc.factor_digest,
            desc.scale_bits,
            desc.threshold_bits,
            desc.retained_factor_bytes
        ),
        (
            e.source,
            e.factor,
            e.scale,
            e.eps,
            f.quote.retained_factor_bytes
        )
    );
    assert_eq!(
        (
            desc.algorithm,
            desc.profile,
            desc.order,
            desc.n,
            desc.m,
            desc.f,
            desc.u
        ),
        (
            ALGORITHM,
            PROFILE,
            f.quote.order,
            f.quote.n,
            f.quote.m,
            f.quote.f,
            f.quote.u
        )
    );
    if !e.values.is_empty() {
        assert_eq!(
            x.factor_values()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            e.values,
            "{} packed raw bits",
            f.name
        );
    } else if f.quote.n == 100_000 {
        assert_eq!(x.factor_values().len(), 100_000);
        assert!(
            x.factor_values()
                .iter()
                .all(|v| v.to_bits() == 1.0_f64.to_bits())
        );
    }
    x
}
fn verify_failure(f: &ExpectedFixture, r: Actual) {
    let e = r.unwrap_err();
    let x = f.error.unwrap();
    let expected = f.final_state;
    assert_eq!(
        (
            e.code,
            e.stage,
            e.phase,
            e.need,
            e.cap,
            e.requested_delta,
            e.operation,
            e.raw_word,
            e.mirror_raw_word,
            e.expected,
            e.actual
        ),
        (
            format!("R_A04_SPLLT_{}", x.reason).as_str(),
            LltStageV1::Factor,
            x.phase,
            x.need,
            x.cap,
            x.delta,
            x.op,
            x.raw,
            x.mirror,
            x.expected,
            x.actual
        ),
        "{} refusal",
        f.name
    );
    state(&e.progress, expected, f.name);
    let a = e.coords;
    let b = x.coords;
    // Compare independent semantically known coordinates (additional diagnostic fields are allowed).
    macro_rules! known {($($id:ident),*)=>{$(if b.$id.is_some(){assert_eq!(a.$id,b.$id,"{} coordinate {}",f.name,stringify!($id));})*};}
    known!(
        original_col,
        original_row,
        original_slot,
        mirror_slot,
        col,
        row,
        prior_col,
        prior_slot,
        target_slot,
        word
    );
    if x.reason == "NORMALIZATION_ERASURE" {
        assert_eq!(
            e.original_raw_word,
            Some(f.source_bits[b.original_slot.unwrap() as usize])
        );
    }
}
#[test]
fn llt_resource_public_tiny_and_all_cuts() {
    for f in PUBLIC_FIXTURES.iter().filter(|f| {
        !f.name.starts_with("star-")
            && ![
                "-exact",
                "-resident-1",
                "-payload-1",
                "-work-1",
                "-floor-1",
                "-hard-all",
                "-all-zero",
            ]
            .iter()
            .any(|x| f.name.ends_with(x))
    }) {
        let (plan, a) = input(f);
        quote(f, &plan, &a);
        let source_weak = Arc::downgrade(&a.0);
        let raw = a.as_csc().unwrap();
        let raw_before = (raw.0.to_vec(), raw.1.to_vec(), raw.2.to_vec());
        let r = trace(f, &plan, &a, None);
        let result = if f.result.is_some() {
            Some(verify_success(f, r))
        } else {
            verify_failure(f, r);
            None
        };
        for c in f.cuts {
            let e = trace(f, &plan, &a, Some(c.state.main[1] - 1)).unwrap_err();
            assert_eq!(e.code, "R_CANCELLED");
            let retry = trace(f, &plan, &a, None);
            if let Some(x) = &result {
                let y = verify_success(f, retry);
                assert_eq!(y.descriptor(), x.descriptor());
            } else {
                verify_failure(f, retry);
            }
        }
        assert_eq!(
            a.as_csc().unwrap(),
            (&raw_before.0[..], &raw_before.1[..], &raw_before.2[..])
        );
        if let Some(x) = result {
            let y = x.clone();
            let factor_weak = Arc::downgrade(&x.0);
            assert!(Arc::ptr_eq(&x.0, &y.0));
            assert!(x.retained_authorities().1.same_handle(&a));
            assert_eq!(
                plan_pointers(x.retained_authorities().0),
                plan_pointers(&plan)
            );
            drop(a);
            drop(plan);
            assert!(source_weak.upgrade().is_some());
            drop(x);
            drop(y);
            assert!(source_weak.upgrade().is_none());
            assert!(factor_weak.upgrade().is_none());
        }
    }
}
#[test]
fn llt_resource_public_caps_and_star() {
    for f in PUBLIC_FIXTURES.iter().filter(|f| {
        f.name.starts_with("star-")
            || [
                "-exact",
                "-resident-1",
                "-payload-1",
                "-work-1",
                "-floor-1",
                "-hard-all",
                "-all-zero",
            ]
            .iter()
            .any(|x| f.name.ends_with(x))
    }) {
        let (plan, a) = input(f);
        quote(f, &plan, &a);
        let r = trace(f, &plan, &a, None);
        if f.result.is_some() {
            verify_success(f, r);
        } else {
            verify_failure(f, r);
        }
    }
}
#[test]
fn llt_resource_public_large() {
    for f in LARGE_FIXTURES {
        let (plan, a) = input(f);
        quote(f, &plan, &a);
        let r = trace(f, &plan, &a, None);
        if f.result.is_none() {
            verify_failure(f, r);
            continue;
        }
        let x = verify_success(f, r);
        if f.name.ends_with("-exact") {
            continue;
        }
        for c in f.cuts.iter().filter(|c| {
            matches!(c.kind, K::BeforeAlloc(_) | K::BeforePublish | K::Commit)
                || matches!(
                    (c.phase, c.kind),
                    (P::HashSource, K::Begin) | (P::Numeric, K::Begin) | (P::HashFactor, K::Begin)
                )
        }) {
            let e = trace(f, &plan, &a, Some(c.state.main[1] - 1)).unwrap_err();
            assert_eq!(e.code, "R_CANCELLED");
        }
        let y = verify_success(f, trace(f, &plan, &a, None));
        assert_eq!(y.descriptor(), x.descriptor());
    }
}
#[test]
fn llt_resource_public_revision_and_type() {
    let f = PUBLIC_FIXTURES
        .iter()
        .find(|f| f.name == "scalar-provided")
        .unwrap();
    let (plan, a) = input(f);
    let x = verify_success(f, trace(f, &plan, &a, None));
    let b = canonical(1, &[0, 1], &[0], &[4.0_f64.to_bits()]);
    let (y, _) = factor(
        &plan,
        &b,
        SparseLltLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_ne!(x.descriptor().source_digest, y.descriptor().source_digest);
    assert_ne!(x.descriptor().factor_digest, y.descriptor().factor_digest);
    assert!(x.retained_authorities().1.same_handle(&a));
    assert!(y.retained_authorities().1.same_handle(&b));
    let dense = Handle::dense_f64_nd(&[1, 1], vec![1.]).unwrap();
    let e = factor_quote(&plan, &dense).unwrap_err();
    assert_eq!(e.code, "R_A04_SPLLT_TYPE");
    assert_eq!(e.stage, LltStageV1::Quote);
}
