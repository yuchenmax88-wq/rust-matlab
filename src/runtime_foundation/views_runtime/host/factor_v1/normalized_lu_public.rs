// Public synthetic numerical regression of the private normalized LU action.
// Uses the original factor and its existing test-only raw witness; no public API.
use super::*;
use backend::{
    LuTransposeCountsV1, LuTransposePhaseV1, NormalizedLuBodyCountsV1, NormalizedLuBoundaryPhaseV1,
    NormalizedLuColumnErrorV1, NormalizedLuColumnEventV1, NormalizedLuColumnProgressV1,
    NormalizedLuDirectionV1,
};

type Counts = [u64; 17];
struct FailureSpec {
    code: &'static str,
    phase: &'static str,
    word: Option<u64>,
    row: Option<u64>,
    pivot: Option<u64>,
    rhs_col: Option<u64>,
    term: Option<u64>,
    operation: Option<&'static str>,
    raw: u64,
}
struct Cut {
    index: usize,
    phase: &'static str,
    scratch_sha: [u8; 32],
    counts: Counts,
    progress: [u64; 2],
}
struct Action {
    direction: NormalizedLuDirectionV1,
    input: &'static [u64],
    scratch: &'static [u64],
    counts: Counts,
    progress: [u64; 2],
    work: u64,
    error: Option<FailureSpec>,
    event_count: usize,
    event_sha: [u8; 32],
    cuts: &'static [Cut],
}
struct ReferenceCase {
    label: &'static str,
    a: Carrier,
    factor: FExpect,
    actions: &'static [Action],
}
include!("normalized_lu_public_table.inc.rs");

fn identity_words(n: usize) -> &'static [u64] {
    // Compact synthetic recipe, avoiding many thousands of literal zeros.
    let mut raw = vec![0; n * n];
    for i in 0..n {
        raw[i * n + i] = 1.0f64.to_bits();
    }
    Box::leak(raw.into_boxed_slice())
}
fn inverse_counts(c: LuSolveCountsV1) -> Counts {
    [
        c.full_rhs_scan_words,
        c.rhs_normalization_attempts,
        c.normalized_rhs_words,
        c.forward_pivots_completed,
        c.forward_row_swaps,
        c.forward_products,
        c.forward_subtractions,
        c.back_products,
        c.back_adds,
        c.back_numerator_subtractions,
        c.back_divisions,
        c.back_rows_completed,
        c.affine_reads,
        c.polls,
        c.output_capacity_bytes,
        c.output_adopt_finite_scan,
        c.output_adoptions,
    ]
}
fn transpose_counts(c: LuTransposeCountsV1) -> Counts {
    [
        c.upper_products,
        c.upper_adds,
        c.upper_numerator_subtractions,
        c.upper_divisions,
        c.upper_rows_completed,
        c.reverse_pivot_reads,
        c.history_products,
        c.history_subtractions,
        c.reverse_row_swaps,
        c.reverse_pivots_completed,
        c.polls,
        0,
        0,
        0,
        0,
        0,
        0,
    ]
}
fn error_counts(e: LuErrorV1) -> Counts {
    let LuCountsPrefixV1::Solve(c) = e.counts_prefix else {
        panic!("expected unchanged old solve diagnostic");
    };
    inverse_counts(c)
}
fn progress(p: NormalizedLuColumnProgressV1) -> [u64; 2] {
    [p.checked_words, p.boundary_polls]
}
fn event_bytes(ev: NormalizedLuColumnEventV1, out: &mut Vec<u8>) {
    use NormalizedLuColumnEventV1::*;
    let (tag, start, c) = match ev {
        Entry => (1, None, Coords::default()),
        Admitted => (2, None, Coords::default()),
        InputChunk { start } => (3, Some(start), Coords::default()),
        BeforeBody => (4, None, Coords::default()),
        InverseBody { phase, coords } => (
            match phase {
                LuPhaseV1::ForwardPivot => 5,
                LuPhaseV1::BackRow => 6,
                _ => panic!("unexpected old phase in normalized action"),
            },
            None,
            coords,
        ),
        TransposeBody { phase, coords } => (
            match phase {
                LuTransposePhaseV1::UpperTransposeRow => 7,
                LuTransposePhaseV1::ReverseHistoryPivot => 8,
            },
            None,
            coords,
        ),
    };
    out.push(tag);
    for w in [
        start,
        c.physical_word,
        c.row,
        c.col,
        c.pivot,
        c.rhs_col,
        c.term,
    ] {
        out.extend_from_slice(&w.unwrap_or(u64::MAX).to_le_bytes());
    }
}
fn verify_failure(e: NormalizedLuColumnErrorV1, a: &Action) {
    let x = a.error.as_ref().unwrap();
    match e {
        NormalizedLuColumnErrorV1::Boundary(b) => {
            assert_eq!(
                (
                    b.direction,
                    b.code,
                    format!("{:?}", b.phase),
                    b.word,
                    b.raw_word,
                    b.need,
                    b.cap
                ),
                (
                    a.direction,
                    x.code,
                    x.phase.to_owned(),
                    x.word,
                    Some(x.raw),
                    None,
                    None
                )
            );
            assert_eq!(progress(b.progress), a.progress);
            assert_eq!(a.counts, [0; 17]);
        }
        NormalizedLuColumnErrorV1::InverseBody {
            error: e,
            progress: p,
        } => {
            assert_eq!(
                (
                    e.code,
                    e.stage,
                    format!("{:?}", e.phase),
                    e.row,
                    e.pivot,
                    e.rhs_col,
                    e.term,
                    e.operation,
                    e.raw_word,
                    e.physical_word,
                    e.col
                ),
                (
                    x.code,
                    LuStageV1::Solve,
                    x.phase.to_owned(),
                    x.row,
                    x.pivot,
                    x.rhs_col,
                    x.term,
                    x.operation,
                    Some(x.raw),
                    None,
                    None
                )
            );
            assert_eq!(error_counts(e), a.counts);
            assert_eq!(progress(p), a.progress);
        }
        NormalizedLuColumnErrorV1::TransposeBody {
            error: e,
            progress: p,
        } => {
            assert_eq!(
                (
                    e.code,
                    format!("{:?}", e.phase),
                    e.row,
                    e.pivot,
                    e.rhs_col,
                    e.term,
                    e.operation,
                    e.raw_word
                ),
                (
                    x.code,
                    x.phase.to_owned(),
                    x.row,
                    x.pivot,
                    x.rhs_col,
                    x.term,
                    x.operation,
                    Some(x.raw)
                )
            );
            assert_eq!(transpose_counts(e.counts_prefix), a.counts);
            assert_eq!(progress(p), a.progress);
        }
    }
}
fn verify_cancel(
    e: NormalizedLuColumnErrorV1,
    direction: NormalizedLuDirectionV1,
    ev: NormalizedLuColumnEventV1,
    cut: &Cut,
) {
    use NormalizedLuBoundaryPhaseV1 as P;
    use NormalizedLuColumnEventV1::*;
    match (ev, e) {
        (ev, NormalizedLuColumnErrorV1::Boundary(b)) => {
            let (ph, w) = match ev {
                Entry => (P::Entry, None),
                Admitted => (P::Admitted, None),
                InputChunk { start } => (P::InputChunk, Some(start)),
                BeforeBody => (P::BeforeBody, None),
                _ => panic!("body cancellation flattened"),
            };
            assert_eq!(
                (
                    b.direction,
                    b.code,
                    b.phase,
                    b.word,
                    b.raw_word,
                    b.need,
                    b.cap
                ),
                (direction, "R_CANCELLED", ph, w, None, None, None)
            );
            assert_eq!(format!("{:?}", b.phase), cut.phase);
            assert_eq!(progress(b.progress), cut.progress);
            assert_eq!(cut.counts, [0; 17]);
        }
        (
            InverseBody { phase, coords },
            NormalizedLuColumnErrorV1::InverseBody {
                error: e,
                progress: p,
            },
        ) => {
            assert_eq!(
                (
                    e.code,
                    e.stage,
                    e.phase,
                    e.row,
                    e.pivot,
                    e.rhs_col,
                    e.term,
                    e.operation,
                    e.raw_word,
                    e.physical_word,
                    e.col
                ),
                (
                    "R_CANCELLED",
                    LuStageV1::Solve,
                    phase,
                    coords.row,
                    coords.pivot,
                    coords.rhs_col,
                    coords.term,
                    None,
                    None,
                    coords.physical_word,
                    coords.col
                )
            );
            assert_eq!(format!("{:?}", e.phase), cut.phase);
            assert_eq!(error_counts(e), cut.counts);
            assert_eq!(progress(p), cut.progress);
        }
        (
            TransposeBody { phase, coords },
            NormalizedLuColumnErrorV1::TransposeBody {
                error: e,
                progress: p,
            },
        ) => {
            assert_eq!(
                (
                    e.code,
                    e.phase,
                    e.row,
                    e.pivot,
                    e.rhs_col,
                    e.term,
                    e.operation,
                    e.raw_word
                ),
                (
                    "R_CANCELLED",
                    phase,
                    coords.row,
                    coords.pivot,
                    coords.rhs_col,
                    coords.term,
                    None,
                    None
                )
            );
            assert_eq!(format!("{:?}", e.phase), cut.phase);
            assert_eq!(transpose_counts(e.counts_prefix), cut.counts);
            assert_eq!(progress(p), cut.progress);
        }
        _ => panic!("incorrect cancellation direction"),
    }
}
#[test]
fn normalized_lu_reference_public() {
    let flag = AtomicBool::new(false);
    let (mut factors, mut factor_refusals, mut ok, mut bad) = (0, 0, 0, 0);
    for c in cases() {
        let mut bank = BTreeMap::new();
        let a = carrier(&c.a, &mut bank);
        let q = fq(&a);
        let (f, r, x) = match c.factor {
            FExpect::Bad(x) => {
                bad_eq(
                    factor(&a, fl(&q), &flag).expect_err(c.label),
                    x,
                    LuStageV1::Factor,
                );
                assert!(c.actions.is_empty());
                factor_refusals += 1;
                continue;
            }
            FExpect::Ok(x) => {
                let (f, r) = factor(&a, fl(&q), &flag).expect(c.label);
                good_f(&f, &a, &q, &r, x);
                factors += 1;
                (f, r, x)
            }
        };
        for z in c.actions {
            let quote = f.normalized_lu_column_price(z.direction).expect(c.label);
            assert_eq!(
                (quote.direction, quote.n, quote.work),
                (z.direction, f.n(), z.work)
            );
            let n = f.n();
            let t = n * (n - 1) / 2;
            let chunks = n.div_ceil(256);
            assert_eq!(
                [
                    quote.pivot_metadata,
                    quote.swap_max,
                    quote.history_math,
                    quote.history_access,
                    quote.upper_dot_math,
                    quote.upper_dot_access,
                    quote.upper_cell_math,
                    quote.upper_cell_access,
                    quote.index_setup,
                    quote.body_poll,
                    quote.finite_check,
                    quote.boundary_poll,
                    quote.metadata
                ],
                [
                    8 * n,
                    3 * n,
                    4 * t,
                    12 * t,
                    4 * t,
                    12 * t,
                    4 * n,
                    12 * n,
                    8 * n,
                    2 * n,
                    n,
                    chunks + 3,
                    1024 + 64 * n
                ]
            );
            let mut scratch = exact_words(z.input);
            let mut events = Vec::new();
            let actual =
                f.apply_normalized_lu_column(z.direction, &mut scratch, z.work, &mut |ev| {
                    events.push(ev);
                    false
                });
            let mut encoded = Vec::new();
            for &ev in &events {
                event_bytes(ev, &mut encoded);
            }
            assert_eq!(events.len(), z.event_count, "{}", c.label);
            assert_eq!(sha256(&encoded), z.event_sha, "{}", c.label);
            assert!(
                scratch
                    .iter()
                    .map(|v| v.to_bits())
                    .eq(z.scratch.iter().copied()),
                "{}",
                c.label
            );
            match (&z.error, actual) {
                (None, Ok(rr)) => {
                    assert_eq!(
                        (rr.direction, rr.reserved_work, progress(rr.progress)),
                        (z.direction, z.work, z.progress)
                    );
                    let count = match (z.direction, rr.body_counts) {
                        (
                            NormalizedLuDirectionV1::Inverse,
                            NormalizedLuBodyCountsV1::Inverse(c),
                        ) => inverse_counts(c),
                        (
                            NormalizedLuDirectionV1::TransposeInverse,
                            NormalizedLuBodyCountsV1::TransposeInverse(c),
                        ) => transpose_counts(c),
                        _ => panic!("completed direction mismatch"),
                    };
                    assert_eq!(count, z.counts);
                    ok += 1;
                }
                (Some(_), Err(e)) => {
                    verify_failure(e, z);
                    bad += 1;
                }
                _ => panic!("{} success/refusal mismatch", c.label),
            }
            for cut in z.cuts {
                let mut retry = exact_words(z.input);
                let mut seen = Vec::new();
                let error = f
                    .apply_normalized_lu_column(z.direction, &mut retry, z.work, &mut |ev| {
                        seen.push(ev);
                        seen.len() == cut.index + 1
                    })
                    .err()
                    .unwrap();
                assert_eq!(seen, &events[..=cut.index]);
                verify_cancel(error, z.direction, events[cut.index], cut);
                assert_eq!(sha256_f64_le(&retry).unwrap(), cut.scratch_sha);
            }
            let mut retry = exact_words(z.input);
            assert_eq!(
                f.apply_normalized_lu_column(z.direction, &mut retry, z.work, &mut |_| false),
                actual
            );
            assert!(
                retry
                    .iter()
                    .map(|v| v.to_bits())
                    .eq(z.scratch.iter().copied())
            );
            good_f(&f, &a, &q, &r, x);
            assert_eq!(
                sha256_f64_le(bank[c.a.owner].array_f64_span().unwrap()).unwrap(),
                c.a.physical_sha
            );
        }
    }
    assert_eq!((factors, factor_refusals, ok, bad), (19, 5, 48, 16));
}
#[test]
fn normalized_lu_preserves_legacy_forward_before_back_and_factor_cap() {
    let flag = AtomicBool::new(false);
    let c = legacy_discriminator();
    let mut bank = BTreeMap::new();
    let a = carrier(&c.a, &mut bank);
    let q = fq(&a);
    let (f, r) = factor(&a, fl(&q), &flag).unwrap();
    let FExpect::Ok(x) = c.f else { panic!() };
    good_f(&f, &a, &q, &r, x);
    let z = &c.solves[0];
    let b = carrier(&z.b, &mut bank);
    let sq = sq(&f, &a, &b);
    let mut events = Vec::new();
    let err = f
        .solve_with_probe(&b, sl(&sq), &mut |ph, coords| {
            events.push((ph, coords));
            false
        })
        .err()
        .unwrap();
    let SExpect::Bad(x) = z.s else { panic!() };
    bad_eq(err, x, LuStageV1::Solve);
    assert_eq!(err.phase, LuPhaseV1::ForwardPivot);
    assert_eq!(err.rhs_col, Some(1));
    assert!(!events.iter().any(|(phase, _)| *phase == LuPhaseV1::BackRow));
    let c = adjacent_cap();
    let mut bank = BTreeMap::new();
    let a = carrier(&c, &mut bank);
    assert_eq!(fp(262, 262 * 262).1, 40_061_265);
    assert_eq!(factor_quote(&a).err().unwrap().code, "R_A04_WORK_LIMIT");
    let e = factor(&a, LuLimitsV1::default(), &flag).err().unwrap();
    assert_eq!(
        (e.code, e.phase),
        ("R_A04_WORK_LIMIT", LuPhaseV1::Admission)
    );
}
