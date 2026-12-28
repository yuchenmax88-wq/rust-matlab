//! Independent synthetic sparse LLT numerical references. No solver or
//! certified-SPD claim. Malformed carriers refused at real ingress.
use super::super::sparse_symbolic_v1::{SparseOrderV1, SparseSymbolicLimitsV1, analyze};
use super::*;
use crate::value_foundation::{Endian, FloatPolicy};
enum Recipe {
    Literal,
    Diagonal(u64),
    Star(u64, u64, u64),
}
struct Input {
    m: u64,
    n: u64,
    recipe: Recipe,
    ptr: &'static [u64],
    rows: &'static [u64],
    raw: &'static [u64],
}
enum Maker {
    Canonical,
    Legacy,
    Dense,
    RejectIngress,
}
enum Order {
    Natural,
    Literal(&'static [u32]),
    Rotate(u32),
}
#[derive(Clone, Copy)]
struct ErrorExpected {
    code: &'static str,
    phase: LltPhaseV1,
    coords: LltCoordsV1,
    operation: Option<&'static str>,
    resource: Option<LltResourceV1>,
    raw: Option<u64>,
    mirror_raw: Option<u64>,
    original_raw: Option<u64>,
    expected: Option<u64>,
    actual: Option<u64>,
    need: Option<u64>,
    cap: Option<u64>,
    delta: Option<u64>,
}
enum QuoteExpected {
    Valid(&'static [u64]),
    Error(&'static ErrorExpected),
}
enum Expected {
    Success {
        scale: u64,
        threshold: u64,
        source_digest: &'static [u8; 32],
        factor_digest: &'static [u8; 32],
        words_sha: &'static [u8; 32],
    },
    Error(&'static ErrorExpected),
}
struct Case {
    label: &'static str,
    base: Input,
    source: Input,
    maker: Maker,
    order: Order,
    limits: SparseLltLimitsV1,
    plan_counts: &'static [u64],
    pattern_digest: &'static [u8; 32],
    plan_digest: &'static [u8; 32],
    quote: QuoteExpected,
    expected: Expected,
    progress: &'static [u64],
    scale: Option<u64>,
    threshold: Option<u64>,
}
fn exact<T>(v: Vec<T>) -> Vec<T> {
    v.into_boxed_slice().into_vec()
}
impl Input {
    fn buffers(&self) -> (Vec<u64>, Vec<u64>, Vec<u8>) {
        let n = self.n;
        let (p, r, w) = match self.recipe {
            Recipe::Literal => (self.ptr.to_vec(), self.rows.to_vec(), self.raw.to_vec()),
            Recipe::Diagonal(w) => ((0..=n).collect(), (0..n).collect(), vec![w; n as usize]),
            Recipe::Star(center, spoke, leaf) => {
                let p = std::iter::once(0)
                    .chain((0..n).map(|i| n + 2 * i))
                    .collect();
                let r = (0..n).chain((1..n).flat_map(|i| [0, i])).collect();
                let w = std::iter::once(center)
                    .chain(std::iter::repeat_n(spoke, (n - 1) as usize))
                    .chain((1..n).flat_map(|_| [spoke, leaf]))
                    .collect();
                (p, r, w)
            }
        };
        (
            exact(p),
            exact(r),
            exact(w.into_iter().flat_map(u64::to_le_bytes).collect()),
        )
    }
    fn canonical(&self) -> Handle {
        let (p, r, w) = self.buffers();
        Handle::csc_canonical([self.m, self.n], p, r, w).unwrap()
    }
}
fn compare_opt<T: std::fmt::Debug + PartialEq>(a: Option<T>, e: Option<T>, label: &str) {
    if e.is_some() {
        assert_eq!(a, e, "{label}");
    }
}
fn check_error(a: &SparseLltErrorV1, e: ErrorExpected, stage: LltStageV1, label: &str) {
    assert_eq!(
        (a.code, a.phase, a.stage),
        (e.code, e.phase, stage),
        "{label}"
    );
    let x = a.coords;
    let y = e.coords;
    for (actual, expected) in [
        (x.original_col, y.original_col),
        (x.original_row, y.original_row),
        (x.original_slot, y.original_slot),
        (x.mirror_slot, y.mirror_slot),
        (x.col, y.col),
        (x.row, y.row),
        (x.prior_col, y.prior_col),
        (x.prior_slot, y.prior_slot),
        (x.target_slot, y.target_slot),
        (x.word, y.word),
        (a.raw_word, e.raw),
        (a.mirror_raw_word, e.mirror_raw),
        (a.original_raw_word, e.original_raw),
        (a.expected, e.expected),
        (a.actual, e.actual),
        (a.need, e.need),
        (a.cap, e.cap),
        (a.requested_delta, e.delta),
    ] {
        compare_opt(actual, expected, label);
    }
    compare_opt(a.operation, e.operation, label);
    compare_opt(a.resource, e.resource, label);
}
fn check_progress(p: &LltProgressV1, c: &Case) {
    let actual = [
        p.rebind_ptr_completed,
        p.rebind_row_completed,
        p.raw_words_checked,
        p.scale_words_completed,
        p.original_diagonals_checked,
        p.mirror_comparisons_completed,
        p.mirror_steps,
        p.slots_prepared,
        p.source_maps_completed,
        p.normalization_attempts,
        p.normalization_completed,
        p.incident_reads_completed,
        p.product_attempts,
        p.products_completed,
        p.dot_add_attempts,
        p.dot_adds_completed,
        p.subtract_attempts,
        p.subtracts_completed,
        p.diagonal_checks,
        p.ratio_attempts,
        p.ratios_completed,
        p.sqrt_attempts,
        p.pivots_completed,
        p.divide_attempts,
        p.divides_completed,
        p.slots_written,
        p.columns_completed,
    ];
    assert_eq!(&actual, c.progress, "{}", c.label);
    assert_eq!(
        (p.scale_bits, p.threshold_bits),
        (c.scale, c.threshold),
        "{}",
        c.label
    );
    assert_eq!(p.dot_adds_completed, p.updates_completed, "{}", c.label);
}
fn run(c: &Case) {
    let flag = AtomicBool::new(false);
    let base = c.base.canonical();
    let order_buf = exact(match c.order {
        Order::Natural => Vec::new(),
        Order::Literal(x) => x.to_vec(),
        Order::Rotate(k) => (k..c.base.n as u32).chain(0..k).collect(),
    });
    let order = match c.order {
        Order::Natural => SparseOrderV1::Natural,
        _ => SparseOrderV1::Provided(&order_buf),
    };
    let (plan, _) = analyze(&base, order, SparseSymbolicLimitsV1::default(), &flag).unwrap();
    let pd = plan.descriptor();
    assert_eq!(&[pd.n, pd.m, pd.f, pd.u], c.plan_counts, "{}", c.label);
    assert_eq!(
        (&pd.pattern_digest, &pd.plan_digest),
        (c.pattern_digest, c.plan_digest),
        "{}",
        c.label
    );
    drop(base);
    let (p, r, w) = c.source.buffers();
    let axes = [c.source.m, c.source.n];
    let a = match c.maker {
        Maker::Canonical => Handle::csc_canonical(axes, p.clone(), r.clone(), w.clone()).unwrap(),
        Maker::Legacy => {
            let shape = Shape::new(&axes, Policy::default()).unwrap();
            let c = Csc::from_wire(
                shape,
                &p,
                &r,
                &w,
                Endian::Little,
                FloatPolicy::Finite,
                Policy::default(),
            )
            .unwrap();
            Handle(Arc::new(Value::SparseCsc(c)))
        }
        Maker::Dense => Handle::dense(axes, vec![1.; (axes[0] * axes[1]) as usize]).unwrap(),
        Maker::RejectIngress => {
            assert!(Handle::csc_canonical(axes, p, r, w).is_err(), "{}", c.label);
            return;
        }
    };
    let weak = Arc::downgrade(&a.0);
    let before = a
        .as_csc()
        .ok()
        .map(|(p, r, v)| (p.as_ptr(), r.as_ptr(), v.as_ptr()));
    let quote = factor_quote(&plan, &a);
    match &c.quote {
        QuoteExpected::Valid(e) => {
            let q = quote.as_ref().unwrap();
            assert_eq!(
                &[
                    q.n,
                    q.m,
                    q.f,
                    q.u,
                    q.source_owner_bytes,
                    q.plan_owner_bytes,
                    q.resident_bytes,
                    q.payload_bytes,
                    q.retained_factor_bytes,
                    q.work_floor,
                    q.work_upper_bound
                ],
                *e,
                "{}",
                c.label
            );
            assert_eq!(q.metadata_bytes, 8192);
        }
        QuoteExpected::Error(e) => {
            check_error(quote.as_ref().unwrap_err(), **e, LltStageV1::Quote, c.label)
        }
    }
    let result = factor(&plan, &a, c.limits, &flag);
    let mut keep = None;
    match &c.expected {
        Expected::Success {
            scale,
            threshold,
            source_digest,
            factor_digest,
            words_sha,
        } => {
            let (f, receipt) = result.unwrap_or_else(|e| panic!("{} {e}", c.label));
            let d = f.descriptor();
            assert_eq!((d.n, d.m, d.f, d.u), (pd.n, pd.m, pd.f, pd.u));
            assert_eq!(
                (d.algorithm, d.profile, d.order),
                (
                    "sparse-llt-left-looking-csc-v1",
                    "ordinary-f64-v1",
                    pd.order
                )
            );
            assert_eq!(
                (d.scale_bits, d.threshold_bits),
                (*scale, *threshold),
                "{}",
                c.label
            );
            assert_eq!(
                (
                    &d.pattern_digest,
                    &d.plan_digest,
                    &d.source_digest,
                    &d.factor_digest
                ),
                (
                    c.pattern_digest,
                    c.plan_digest,
                    *source_digest,
                    *factor_digest
                ),
                "{}",
                c.label
            );
            assert_eq!(f.factor_values().len() as u64, pd.f);
            let mut h = crate::content_digest::StreamSha::new();
            for v in f.factor_values() {
                h.update(&v.to_bits().to_le_bytes()).unwrap();
            }
            assert_eq!(&h.finish(), *words_sha, "{}", c.label);
            let (rp, ra) = f.retained_authorities();
            assert!(ra.same_handle(&a));
            assert_eq!(rp.permutation().0.as_ptr(), plan.permutation().0.as_ptr());
            assert_eq!(Some(&receipt.quote), quote.as_ref().ok());
            check_progress(&receipt.progress, c);
            assert_eq!(
                (
                    receipt.progress.peak_resident_bytes,
                    receipt.progress.current_resident_bytes
                ),
                (
                    receipt.quote.resident_bytes,
                    receipt.quote.retained_factor_bytes
                )
            );
            keep = Some(f);
        }
        Expected::Error(e) => {
            let error = result.unwrap_err();
            check_error(&error, **e, LltStageV1::Factor, c.label);
            check_progress(&error.progress, c);
            if e.phase == LltPhaseV1::Admission {
                assert_eq!(
                    (
                        error.progress.work,
                        error.progress.reserve_requests,
                        error.progress.raw_words_checked
                    ),
                    (0, 0, 0),
                    "{}",
                    c.label
                );
            }
        }
    }
    if let Some(old) = before {
        let (x, y, z) = a.as_csc().unwrap();
        assert_eq!((x.as_ptr(), y.as_ptr(), z.as_ptr()), old);
        assert_eq!(
            (x, y, z),
            (p.as_slice(), r.as_slice(), w.as_slice()),
            "{}",
            c.label
        );
    }
    drop(a);
    drop(plan);
    assert_eq!(weak.upgrade().is_some(), keep.is_some(), "{}", c.label);
    drop(keep);
    assert!(weak.upgrade().is_none(), "{}", c.label);
}
#[test]
fn public_numerical_reference_cases() {
    let cases: &[Case] = include!("sparse_llt_v1_public_table.rs");
    assert_eq!(cases.len(), 51);
    for c in cases {
        run(c);
    }
}
