//! Independent public synthetic ordinary sparse LLT multi-RHS references.
//! Invalid private owners are not fabricated in release regressions.
use super::super::super::sparse_symbolic_v1::{SparseOrderV1, SparseSymbolicLimitsV1, analyze};
use super::super::{SparseLltLimitsV1, factor};
use super::*;
use crate::value_foundation::{Endian, FloatPolicy};
use std::collections::BTreeMap;
enum Recipe {
    Literal,
    Diagonal(u64),
    Star(u64, u64, u64),
}
struct Source {
    n: u64,
    recipe: Recipe,
    ptr: &'static [u64],
    rows: &'static [u64],
    raw: &'static [u64],
}
enum Order {
    Natural,
    Literal(&'static [u32]),
    Rotate(u32),
}
enum Maker {
    Dense,
    View,
    Sparse,
    RejectOwner,
    OldWireInert,
    RejectShape,
    RejectCapacity,
}
struct Rhs {
    axes: &'static [u64],
    parent: &'static [u64],
    strides: &'static [i64],
    offset: u64,
    raw: &'static [u64],
    len: usize,
    repeat: bool,
    maker: Maker,
}
struct ErrorExpected {
    code: &'static str,
    phase: LltSolvePhaseV1,
    coords: LltSolveCoordsV1,
    operation: Option<&'static str>,
    resource: Option<LltSolveResourceV1>,
    raw: Option<u64>,
    original_raw: Option<u64>,
    need: Option<u64>,
    cap: Option<u64>,
    delta: Option<u64>,
}
enum QuoteExpected {
    Valid(&'static [u64]),
    Error(&'static ErrorExpected),
}
enum Expected {
    Success(&'static [u8; 32]),
    Error(&'static ErrorExpected),
}
struct Case {
    label: &'static str,
    group: &'static str,
    source: Source,
    order: Order,
    rhs: Rhs,
    limits: SparseLltSolveLimitsV1,
    factor_counts: &'static [u64],
    pattern: &'static [u8; 32],
    plan: &'static [u8; 32],
    source_digest: &'static [u8; 32],
    factor_digest: &'static [u8; 32],
    factor_raw: &'static [u8; 32],
    quote: QuoteExpected,
    expected: Expected,
    progress: &'static [u64],
}
fn exact<T>(v: Vec<T>) -> Vec<T> {
    v.into_boxed_slice().into_vec()
}
fn digest(xs: impl Iterator<Item = f64>) -> [u8; 32] {
    let mut h = crate::content_digest::StreamSha::new();
    for x in xs {
        h.update(&x.to_bits().to_le_bytes()).unwrap();
    }
    h.finish()
}
impl Source {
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
}
impl Rhs {
    fn owner(&self) -> Vec<f64> {
        if self.repeat {
            exact(
                (0..self.len)
                    .map(|i| f64::from_bits(self.raw[i % self.raw.len()]))
                    .collect(),
            )
        } else {
            assert_eq!(self.len, self.raw.len());
            exact(self.raw.iter().copied().map(f64::from_bits).collect())
        }
    }
    fn create(&self) -> Option<Handle> {
        let v = self.owner();
        match self.maker {
            Maker::Dense => Some(Handle::dense_f64_nd(self.axes, v).unwrap()),
            Maker::View => {
                let a = Handle::dense_f64_nd(self.parent, v).unwrap();
                let n = self.parent[0];
                let r = self.offset % n;
                let c = self.offset / n;
                assert_eq!(self.strides[1] % (n as i64), 0);
                Some(
                    a.slice_nd(1, r + 1, self.axes[0], self.strides[0])
                        .unwrap()
                        .slice_nd(2, c + 1, self.axes[1], self.strides[1] / n as i64)
                        .unwrap(),
                )
            }
            Maker::Sparse => Some(
                Handle::csc_canonical(
                    [self.axes[0], self.axes[1]],
                    vec![0, 2],
                    vec![0, 1],
                    v.into_iter()
                        .flat_map(|x| x.to_bits().to_le_bytes())
                        .collect(),
                )
                .unwrap(),
            ),
            Maker::OldWireInert => {
                let shape = Shape::new(self.axes, Policy::default()).unwrap();
                let raw: Vec<_> = v
                    .into_iter()
                    .flat_map(|x| x.to_bits().to_le_bytes())
                    .collect();
                let d = Dense::from_wire(
                    shape,
                    DType::F64,
                    &raw,
                    Endian::Little,
                    FloatPolicy::InertBits,
                    Policy::default(),
                )
                .unwrap();
                Some(Handle(Arc::new(Value::dense(d))))
            }
            Maker::RejectOwner => {
                assert!(Handle::dense_f64_nd(self.parent, v).is_err());
                None
            }
            Maker::RejectShape => {
                assert!(Handle::dense_f64_nd(self.axes, v).is_err());
                None
            }
            Maker::RejectCapacity => {
                let mut spare = Vec::with_capacity(v.len() + 1);
                spare.extend(v);
                assert!(Handle::dense_f64_nd(self.axes, spare).is_err());
                None
            }
        }
    }
}
fn compare_opt<T: std::fmt::Debug + PartialEq>(a: Option<T>, e: Option<T>, label: &str) {
    if e.is_some() {
        assert_eq!(a, e, "{label}");
    }
}
fn check_error(a: &SparseLltSolveErrorV1, e: &ErrorExpected, stage: LltSolveStageV1, label: &str) {
    assert_eq!(
        (a.code, a.phase, a.stage),
        (e.code, e.phase, stage),
        "{label}"
    );
    let x = a.coords;
    let y = e.coords;
    for (actual, expected) in [
        (x.rhs, y.rhs),
        (x.original_row, y.original_row),
        (x.permuted_row, y.permuted_row),
        (x.prior_row, y.prior_row),
        (x.term_slot, y.term_slot),
        (x.csc_slot, y.csc_slot),
        (x.output_word, y.output_word),
        (a.raw_word, e.raw),
        (a.original_raw_word, e.original_raw),
        (a.need, e.need),
        (a.cap, e.cap),
        (a.requested_delta, e.delta),
    ] {
        compare_opt(actual, expected, label);
    }
    if a.phase != LltSolvePhaseV1::NormalizeColumn || x.physical_word.is_some() {
        compare_opt(x.physical_word, y.physical_word, label);
    }
    compare_opt(a.operation, e.operation, label);
    compare_opt(a.resource, e.resource, label);
}
fn dir(p: &LltSolveDirectionProgressV1) -> [u64; 12] {
    [
        p.row_setups_completed,
        p.product_attempts,
        p.products_completed,
        p.add_attempts,
        p.adds_completed,
        p.terms_completed,
        p.subtract_attempts,
        p.subtracts_completed,
        p.divide_attempts,
        p.divides_completed,
        p.stores,
        p.rows_completed,
    ]
}
fn check_progress(p: &LltSolveProgressV1, c: &Case) {
    let mut actual = vec![
        p.physical_words_checked,
        p.normalization_attempts,
        p.normalization_completed,
        p.output_initialized,
        p.columns_completed,
        p.adoption_attempts,
        p.adoption_completed,
    ];
    actual.extend(dir(&p.forward));
    actual.extend(dir(&p.backward));
    assert_eq!(actual, c.progress, "{}", c.label);
}
fn order_value(o: &Order, n: u64) -> Vec<u32> {
    exact(match o {
        Order::Natural => Vec::new(),
        Order::Literal(x) => x.to_vec(),
        Order::Rotate(k) => (*k..n as u32).chain(0..*k).collect(),
    })
}
fn run(c: &Case, pool: &mut BTreeMap<&'static str, SparseLltFactorV1>) {
    let flag = AtomicBool::new(false);
    let (p, r, w) = c.source.buffers();
    let f = pool.entry(c.group).or_insert_with(|| {
        let a = Handle::csc_canonical([c.source.n, c.source.n], p.clone(), r.clone(), w.clone())
            .unwrap();
        let order_buf = order_value(&c.order, c.source.n);
        let order = match c.order {
            Order::Natural => SparseOrderV1::Natural,
            _ => SparseOrderV1::Provided(&order_buf),
        };
        let (plan, _) = analyze(&a, order, SparseSymbolicLimitsV1::default(), &flag).unwrap();
        factor(&plan, &a, SparseLltLimitsV1::default(), &flag)
            .unwrap()
            .0
    });
    let d = f.descriptor();
    assert_eq!(
        &[
            d.n,
            d.m,
            d.f,
            d.u,
            d.scale_bits,
            d.threshold_bits,
            d.retained_factor_bytes
        ],
        c.factor_counts,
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
        (c.pattern, c.plan, c.source_digest, c.factor_digest),
        "{}",
        c.label
    );
    assert_eq!(
        &digest(f.factor_values().iter().copied()),
        c.factor_raw,
        "{}",
        c.label
    );
    let (plan, source) = f.retained_authorities();
    assert_eq!(
        source.as_csc().unwrap(),
        (p.as_slice(), r.as_slice(), w.as_slice())
    );
    let old_factor_ptr = f.factor_values().as_ptr();
    let old_plan_ptr = plan.permutation().0.as_ptr();
    let Some(b) = c.rhs.create() else {
        return;
    };
    let old_rhs = b.0.array_backing(Policy::default()).ok().map(|(v, d)| {
        assert!(
            v.iter()
                .map(|v| v.to_bits())
                .eq(c.rhs.owner().iter().map(|v| v.to_bits()))
        );
        (v.as_ptr(), d)
    });
    let weak = Arc::downgrade(&b.0);
    let q = solve_quote(f, &b);
    match &c.quote {
        QuoteExpected::Valid(e) => {
            let q = q.as_ref().unwrap();
            assert_eq!(
                &[
                    q.n,
                    q.p,
                    q.f,
                    q.d,
                    q.q,
                    q.h,
                    q.factor_retained_bytes,
                    q.rhs_owner_bytes,
                    q.output_bytes,
                    q.resident_bytes,
                    q.payload_bytes,
                    q.work_floor,
                    q.work_upper_bound
                ],
                *e,
                "{}",
                c.label
            );
            assert_eq!(q.factor, d);
            assert_eq!(q.rhs.axes[..2], *c.rhs.axes);
            assert_eq!(q.rhs.offset_elements, c.rhs.offset);
            assert_eq!(q.rhs.strides[..2], *c.rhs.strides);
            assert_eq!(q.rhs.backing_bytes, 8 * c.rhs.len as u64);
        }
        QuoteExpected::Error(e) => {
            check_error(q.as_ref().unwrap_err(), e, LltSolveStageV1::Quote, c.label)
        }
    }
    let got = solve(f, &b, c.limits, &flag);
    let mut keep = None;
    match &c.expected {
        Expected::Success(expected) => {
            let (x, receipt) = got.unwrap_or_else(|e| panic!("{} {e}", c.label));
            assert_eq!(Some(&receipt.quote), q.as_ref().ok());
            check_progress(&receipt.progress, c);
            let desc = x.array_descriptor().unwrap();
            let vals = x.array_f64_span().unwrap();
            assert_eq!(desc.axes[..2], *c.rhs.axes);
            assert_eq!(desc.strides[..2], [1, c.rhs.axes[0] as i64]);
            assert_eq!(desc.offset_elements, 0);
            assert!(!desc.read_only_view);
            assert_eq!(desc.backing_bytes, 8 * vals.len() as u64);
            assert_eq!(&digest(vals.iter().copied()), *expected, "{}", c.label);
            assert!(!x.shares_backing(&b));
            keep = Some(x);
        }
        Expected::Error(e) => {
            let a = got.unwrap_err();
            check_error(&a, e, LltSolveStageV1::Solve, c.label);
            check_progress(&a.progress, c);
        }
    }
    if let Some((ptr, old)) = old_rhs {
        let (v, d) = b.0.array_backing(Policy::default()).unwrap();
        assert_eq!(v.as_ptr(), ptr);
        assert_eq!(
            (d.shape, d.strides, d.offset, d.capacity),
            (old.shape, old.strides, old.offset, old.capacity)
        );
        assert!(
            v.iter()
                .map(|v| v.to_bits())
                .eq(c.rhs.owner().iter().map(|v| v.to_bits()))
        );
    }
    drop(b);
    assert!(weak.upgrade().is_none(), "output retained RHS");
    drop(keep);
    assert_eq!(f.descriptor(), d);
    assert_eq!(f.factor_values().as_ptr(), old_factor_ptr);
    assert_eq!(&digest(f.factor_values().iter().copied()), c.factor_raw);
    let (p2, a2) = f.retained_authorities();
    assert_eq!(p2.permutation().0.as_ptr(), old_plan_ptr);
    assert_eq!(
        a2.as_csc().unwrap(),
        (p.as_slice(), r.as_slice(), w.as_slice())
    );
}
#[test]
fn public_solve_numerical_reference_cases() {
    let cases: &[Case] = include!("sparse_llt_solve_v1_public_table.rs");
    assert_eq!(cases.len(), 46);
    let mut pool = BTreeMap::new();
    for c in cases {
        run(c, &mut pool);
    }
}
