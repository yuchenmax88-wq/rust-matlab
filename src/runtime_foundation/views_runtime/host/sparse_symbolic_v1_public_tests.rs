//! Synthetic independent graph references for the experimental sparse
//! structural plan. No numeric SPD or solve claim; malformed authorities are
//! rejected at their genuine ingress, not fabricated.
use super::*;
use crate::value_foundation::{Endian, FloatPolicy};
enum Recipe {
    Literal,
    Star,
    Diagonal,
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
    Dense,
    RejectIngress,
}
enum Order {
    Natural,
    Literal(&'static [u32]),
    Rotate(u32),
}
enum QuoteExpectation {
    Success(&'static [u64]),
    Error(&'static str),
}
enum Expected {
    Success {
        counts: &'static [u64],
        pattern: &'static [u8; 32],
        plan: &'static [u8; 32],
        arrays: &'static [&'static [u8; 32]],
    },
    Error {
        code: &'static str,
        phase: SymbolicPhaseV1,
        col: Option<u64>,
        row: Option<u64>,
        slot: Option<u64>,
        word: Option<u64>,
        raw: Option<u64>,
        need: Option<u64>,
        cap: Option<u64>,
    },
}
struct Case {
    label: &'static str,
    input: Input,
    maker: Maker,
    order: Order,
    limits: SparseSymbolicLimitsV1,
    quote: QuoteExpectation,
    expected: Expected,
}
fn exact<T>(v: Vec<T>) -> Vec<T> {
    v.into_boxed_slice().into_vec()
}
fn digest(words: impl Iterator<Item = u32>) -> [u8; 32] {
    let mut hash = crate::content_digest::StreamSha::new();
    for w in words {
        hash.update(&w.to_le_bytes()).unwrap();
    }
    hash.finish()
}
impl Input {
    fn buffers(&self) -> (Vec<u64>, Vec<u64>, Vec<u8>) {
        let n = self.n;
        let (p, r, v) = match self.recipe {
            Recipe::Literal => (self.ptr.to_vec(), self.rows.to_vec(), self.raw.to_vec()),
            Recipe::Diagonal => (
                (0..=n).collect(),
                (0..n).collect(),
                vec![1.0_f64.to_bits(); n as usize],
            ),
            Recipe::Star => {
                let p = std::iter::once(0)
                    .chain((0..n).map(|i| n + 2 * i))
                    .collect();
                let r: Vec<u64> = (0..n).chain((1..n).flat_map(|i| [0, i])).collect();
                let v = vec![1.0_f64.to_bits(); r.len()];
                (p, r, v)
            }
        };
        (
            exact(p),
            exact(r),
            exact(v.into_iter().flat_map(u64::to_le_bytes).collect()),
        )
    }
}
fn check_optional(actual: Option<u64>, expected: Option<u64>, label: &str) {
    if expected.is_some() {
        assert_eq!(actual, expected, "{label}");
    }
}
fn run(c: &Case) {
    let (ptr, rows, raw) = c.input.buffers();
    let shape = [c.input.m, c.input.n];
    let a = match c.maker {
        Maker::RejectIngress => {
            assert!(
                Handle::csc_canonical(shape, ptr, rows, raw).is_err(),
                "{}",
                c.label
            );
            return;
        }
        Maker::Canonical => Handle::csc_canonical(shape, ptr.clone(), rows.clone(), raw.clone())
            .unwrap_or_else(|e| panic!("{} {e}", c.label)),
        Maker::Dense => Handle::dense(shape, vec![1.0; (shape[0] * shape[1]) as usize]).unwrap(),
    };
    let p = exact(match c.order {
        Order::Natural => Vec::new(),
        Order::Literal(xs) => xs.to_vec(),
        Order::Rotate(shift) => (shift..c.input.n as u32).chain(0..shift).collect(),
    });
    let order = match c.order {
        Order::Natural => SparseOrderV1::Natural,
        _ => SparseOrderV1::Provided(&p),
    };
    let kind = match order {
        SparseOrderV1::Natural => SparseOrderKindV1::Natural,
        SparseOrderV1::Provided(_) => SparseOrderKindV1::Provided,
    };
    match &c.quote {
        QuoteExpectation::Success(xs) => {
            let q = analyze_quote(&a, order).unwrap();
            assert_eq!(
                &[
                    q.n,
                    q.m,
                    q.source_owner_bytes,
                    q.permutation_owner_bytes,
                    q.phase1_resident_bytes,
                    q.fill_lower_bound,
                    q.mathematical_fill_upper_bound,
                    q.hard_limits.max_fill
                ],
                *xs,
                "{}",
                c.label
            );
            assert_eq!(q.order, kind);
        }
        QuoteExpectation::Error(code) => {
            let e = analyze_quote(&a, order).unwrap_err();
            assert_eq!(
                (e.code, e.stage, e.phase),
                (*code, SymbolicStageV1::Quote, SymbolicPhaseV1::Admission),
                "{}",
                c.label
            );
        }
    }
    let weak = Arc::downgrade(&a.0);
    let before = a
        .as_csc()
        .ok()
        .map(|(p, r, v)| (p.as_ptr(), r.as_ptr(), v.as_ptr()));
    let mut retained = None;
    let got = analyze(&a, order, c.limits, &AtomicBool::new(false));
    match &c.expected {
        Expected::Success {
            counts,
            pattern,
            plan,
            arrays,
        } => {
            let (actual, receipt) = got.unwrap_or_else(|e| panic!("{} {e}", c.label));
            let d = actual.descriptor();
            assert_eq!(
                &[
                    d.n,
                    d.m,
                    d.f,
                    d.u,
                    d.retained_plan_bytes,
                    receipt.phase2_resident_bytes,
                    receipt.phase3_resident_bytes,
                    receipt.progress.hash_header_bytes,
                    receipt.progress.hash_feed_bytes,
                    receipt.progress.hash_compression_blocks
                ],
                *counts,
                "{}",
                c.label
            );
            assert_eq!(
                (d.order, d.pattern_digest, d.plan_digest),
                (kind, **pattern, **plan),
                "{}",
                c.label
            );
            let (p, q) = actual.permutation();
            let (lp, lr) = actual.factor_pattern();
            let (ip, pairs) = actual.row_incidence();
            let hashes = [
                digest(p.iter().copied()),
                digest(q.iter().copied()),
                digest(lp.iter().copied()),
                digest(lr.iter().copied()),
                digest(ip.iter().copied()),
                digest(pairs.iter().flatten().copied()),
            ];
            for (actual, expected) in hashes.iter().zip(*arrays) {
                assert_eq!(actual, *expected, "{}", c.label);
            }
            let (sp, sr) = actual.original_pattern();
            assert!(
                sp.iter().map(|&x| u64::from(x)).eq(ptr.iter().copied()),
                "{}",
                c.label
            );
            assert!(
                sr.iter().map(|&x| u64::from(x)).eq(rows.iter().copied()),
                "{}",
                c.label
            );
            retained = Some(actual);
        }
        Expected::Error {
            code,
            phase,
            col,
            row,
            slot,
            word,
            raw,
            need,
            cap,
        } => {
            let e = got.unwrap_err();
            assert_eq!(
                (e.code, e.stage, e.phase),
                (*code, SymbolicStageV1::Analyze, *phase),
                "{}",
                c.label
            );
            for (actual, expected) in [
                (e.coords.col, *col),
                (e.coords.row, *row),
                (e.coords.slot, *slot),
                (e.coords.word, *word),
                (e.raw_word, *raw),
                (e.need, *need),
                (e.cap, *cap),
            ] {
                check_optional(actual, expected, c.label);
            }
            if *code == "R_A04_SPS_MISSING_DIAGONAL" {
                assert_eq!(e.coords.row, None);
            }
        }
    }
    if let Some(before) = before {
        let (p, r, v) = a.as_csc().unwrap();
        assert_eq!((p.as_ptr(), r.as_ptr(), v.as_ptr()), before);
        assert_eq!((p, r, v), (ptr.as_slice(), rows.as_slice(), raw.as_slice()));
    }
    drop(a);
    assert!(weak.upgrade().is_none(), "{}", c.label);
    if let Some(plan) = retained {
        assert_eq!(plan.descriptor().n, c.input.n);
    }
}
#[test]
fn public_structural_reference_cases() {
    let cases: &[Case] = include!("sparse_symbolic_v1_public_table.rs");
    assert_eq!(cases.len(), 66);
    for c in cases {
        run(c);
    }
}
#[test]
fn public_legacy_wire_explicit_zero_refuses_symbolic() {
    // The old wire carrier admits signed zeros. The new symbolic boundary
    // must independently check raw values, not rely on strict CSC ingress.
    for word in [0_u64, (-0.0_f64).to_bits()] {
        let shape = Shape::new(&[1, 1], Policy::default()).unwrap();
        let c = Csc::from_wire(
            shape,
            &[0, 1],
            &[0],
            &word.to_le_bytes(),
            Endian::Little,
            FloatPolicy::Finite,
            Policy::default(),
        )
        .unwrap();
        let a = Handle(Arc::new(Value::SparseCsc(c)));
        assert_eq!(a.as_csc().unwrap().2, word.to_le_bytes());
        assert!(analyze_quote(&a, SparseOrderV1::Natural).is_ok());
        let e = analyze(
            &a,
            SparseOrderV1::Natural,
            SparseSymbolicLimitsV1::default(),
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert_eq!(
            (e.code, e.phase, e.coords.word, e.raw_word),
            (
                "R_A04_SPS_STRUCTURE",
                SymbolicPhaseV1::Raw,
                Some(0),
                Some(word)
            )
        );
    }
}

#[test]
fn independent_s2a_new_graph_corpus_legacy_adapter() {
    let cases: &[Case] = include!("s2a_v_table.rs");
    assert_eq!(cases.len(), 36);
    for c in cases {
        run(c);
    }
}
