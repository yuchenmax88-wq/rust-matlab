#![cfg(feature = "runtime-lu-condition-experimental")]
// Public synthetic reference. No test-only numerical entrypoint or instrumentation.
use common::{
    ConditionEvidenceV1, ConditionHookCoordsV1, ConditionMagnitudeV1, ConditionMethodV1,
    ConditionPhaseV1, ConditionReasonV1, ConditionRoleV1, ConditionStageV1, ConditionStopV1,
    ConditionWitnessV1,
};
use native::{LuCountsPrefixV1, LuPhaseV1, LuSolveCountsV1, LuStageV1};
use ruat::runtime_experimental::host::{
    Handle, condition_v1 as common, condition_v1::lu::*, decomposition_v1 as de,
    factor_v1 as native,
};
use std::sync::atomic::AtomicBool;

const METHOD: ConditionMethodV1 = ConditionMethodV1::HagerSignBasis5AlternatingOneNorm;
type Mag = (u64, i32, Option<u64>);
type Counts = [u64; 17];
struct Carrier {
    n: u64,
    parent: [u64; 2],
    offset: u64,
    strides: [i64; 2],
    view: bool,
    nonzero: &'static [(usize, u64)],
}
struct FactorFailure {
    code: &'static str,
    phase: LuPhaseV1,
    row: Option<u64>,
    col: Option<u64>,
    pivot: Option<u64>,
    operation: &'static str,
    raw: Option<u64>,
}
struct ExpectedProgress {
    common: [u64; 33],
    inverse: [u64; 4],
    transpose: [u64; 4],
    inverse_counts: Counts,
    transpose_counts: Counts,
}
struct EstimateGood {
    magnitudes: [Mag; 5],
    clamped: bool,
    witness: ConditionWitnessV1,
    iteration: Option<u64>,
    stop: ConditionStopV1,
    main: u64,
    applications: u64,
}
struct HookFailure {
    role: ConditionRoleV1,
    event: LuConditionEventV1,
    direction: LuConditionDirectionV1,
    code: &'static str,
    phase: &'static str,
    row: Option<u64>,
    pivot: Option<u64>,
    rhs_col: Option<u64>,
    term: Option<u64>,
    operation: &'static str,
    raw: u64,
    counts: Counts,
    boundary: [u64; 2],
}
enum EstimateOutcome {
    Computed(&'static EstimateGood),
    Refused(&'static HookFailure),
}
struct Factored {
    source: [u8; 32],
    factor: [u8; 32],
    scale: u64,
    eps: u64,
    progress: ExpectedProgress,
    outcome: EstimateOutcome,
}
enum Outcome {
    Factored(&'static Factored),
    FactorRefused(FactorFailure),
}
struct Case {
    label: &'static str,
    carrier: Carrier,
    outcome: Outcome,
}
include!("fixtures/runtime_lu_condition_v1_public_table.inc.rs");

fn carrier(c: &Carrier) -> (Handle, Handle, Vec<u64>) {
    let mut words = vec![0; (c.parent[0] * c.parent[1]) as usize];
    for &(i, w) in c.nonzero {
        assert_ne!(w, 0);
        words[i] = w;
    }
    let vals = words
        .iter()
        .copied()
        .map(f64::from_bits)
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .into_vec();
    let ptr = vals.as_ptr();
    let p = Handle::dense_f64_nd(&c.parent, vals).unwrap();
    assert_eq!(ptr, p.array_f64_span().unwrap().as_ptr());
    let mut a = p.clone();
    if c.view {
        let start = [c.offset % c.parent[0] + 1, c.offset / c.parent[0] + 1];
        let stride = [c.strides[0], c.strides[1] / c.parent[0] as i64];
        for j in 0..2 {
            if start[j] != 1 || stride[j] != 1 || c.n != c.parent[j] {
                a = a.slice_nd(j as u64 + 1, start[j], c.n, stride[j]).unwrap();
            }
        }
        if a.same_handle(&p) {
            a = a.reshape_nd(&[c.n, c.n]).unwrap();
        }
    }
    (a, p, words)
}
fn verify_source(c: &Carrier, a: &Handle, p: &Handle, w: &[u64]) {
    assert!(
        p.array_f64_span()
            .unwrap()
            .iter()
            .map(|v| v.to_bits())
            .eq(w.iter().copied())
    );
    assert!(a.shares_backing(p));
    assert_eq!(a.same_handle(p), !c.view);
    let d = a.array_descriptor().unwrap();
    assert_eq!(
        (
            d.rank,
            d.parent_rank,
            d.logical,
            d.offset_elements,
            d.read_only_view,
            d.backing_bytes
        ),
        (2, 2, c.n * c.n, c.offset, c.view, 8 * w.len() as u64)
    );
    assert_eq!(&d.axes[..2], &[c.n, c.n]);
    assert_eq!(&d.parent_axes[..2], &c.parent);
    assert_eq!(&d.strides[..2], &c.strides);
    for j in 0..c.n {
        for i in 0..c.n {
            let index = c.offset as i64 + i as i64 * c.strides[0] + j as i64 * c.strides[1];
            assert_eq!(
                a.array_f64_at(&[i + 1, j + 1]).unwrap().to_bits(),
                w[index as usize]
            );
        }
    }
}
fn verify_factor(f: &de::FactorHandleV1, e: &Factored, a: &Handle, p: &Handle) {
    let lu = f.as_lu().unwrap();
    assert_eq!(f.source_digest(), e.source);
    assert_eq!(f.factor_digest(), e.factor);
    assert_eq!(f.scale().to_bits(), e.scale);
    assert_eq!(lu.eps().to_bits(), e.eps);
    assert_eq!(f.condition_status(), de::ConditionStatusV1::NotEstimated);
    assert!(f.source_same_handle(a) && f.source_shares_backing(p));
    assert_eq!(lu.source_descriptor(), a.array_descriptor().unwrap());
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
fn transpose_counts(c: LuConditionTransposeCountsV1) -> Counts {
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
fn progress_words(p: &LuConditionProgressV1) -> [u64; 33] {
    [
        p.outer_polls,
        p.source_affine_attempts,
        p.source_affine_reads,
        p.source_normalize_attempts,
        p.source_normalized_words,
        p.source_norm_add_attempts,
        p.source_norm_adds,
        p.source_columns_completed,
        p.scratch_capacity_bytes,
        p.fill_words_attempted,
        p.fill_words_written,
        p.fills_completed,
        p.sign_words_attempted,
        p.sign_words_written,
        p.signs_completed,
        p.witness_max_words,
        p.witness_sum_words,
        p.witnesses_completed,
        p.adjoint_max_words,
        p.adjoint_score_words,
        p.adjoint_scores_completed,
        p.witness_decisions,
        p.stationary_decisions,
        p.main_iterations_started,
        p.main_iterations_completed,
        p.hook_calls_started,
        p.hook_calls_completed,
        p.main_calls_completed,
        p.adjoint_calls_completed,
        p.alternating_calls_completed,
        p.completed_hook_reserved_work,
        p.completed_hook_boundary_words,
        p.completed_hook_boundary_polls,
    ]
}
fn verify_progress(p: &LuConditionProgressV1, x: &ExpectedProgress) {
    assert_eq!(progress_words(p), x.common);
    let i = &p.completed_inverse;
    let t = &p.completed_transpose;
    assert_eq!(
        [i.calls, i.reserved_work, i.boundary_words, i.boundary_polls],
        x.inverse
    );
    assert_eq!(
        [t.calls, t.reserved_work, t.boundary_words, t.boundary_polls],
        x.transpose
    );
    assert_eq!(inverse_counts(i.body_counts), x.inverse_counts);
    assert_eq!(transpose_counts(t.body_counts), x.transpose_counts);
}
fn magnitude(m: ConditionMagnitudeV1) -> Mag {
    assert!((1.0..2.0).contains(&m.scaled.mantissa));
    if let Some(v) = m.finite_f64 {
        assert!(v.is_finite() && v > 0.0);
    }
    (
        m.scaled.mantissa.to_bits(),
        m.scaled.exponent2,
        m.finite_f64.map(f64::to_bits),
    )
}
fn verify_estimate(f: &de::FactorHandleV1, e: &LuConditionEstimateV1, x: &EstimateGood) {
    assert_eq!(
        (
            e.method,
            e.metric,
            e.evidence,
            e.selection,
            e.source_digest,
            e.factor_digest
        ),
        (
            METHOD,
            LuConditionMetricV1::OrdinaryF64OneNormGeneral,
            ConditionEvidenceV1::HeuristicNotCertificate,
            f.selection(),
            f.source_digest(),
            f.factor_digest()
        )
    );
    assert_eq!(
        [
            magnitude(e.source_norm),
            magnitude(e.inverse_norm_estimate),
            magnitude(e.raw_condition_estimate),
            magnitude(e.condition_estimate),
            magnitude(e.reciprocal_condition_estimate)
        ],
        x.magnitudes
    );
    assert_eq!(
        (
            e.clamped_to_unity,
            e.best_witness,
            e.best_main_iteration,
            e.main_stop,
            e.main_iterations,
            e.applications
        ),
        (
            x.clamped,
            x.witness,
            x.iteration,
            x.stop,
            x.main,
            x.applications
        )
    );
}
fn verify_failure(e: &LuConditionErrorV1, x: &HookFailure) {
    assert_eq!(
        (
            e.code, e.reason, e.stage, e.phase, e.role, e.event, e.raw_word
        ),
        (
            x.code,
            ConditionReasonV1::HookBody,
            ConditionStageV1::Estimate,
            ConditionPhaseV1::Hook,
            Some(x.role),
            Some(x.event),
            None
        )
    );
    match e.hook.unwrap() {
        LuConditionHookErrorV1::InverseBody {
            error: b,
            progress: p,
        } => {
            assert_eq!(x.direction, LuConditionDirectionV1::Inverse);
            assert_eq!(
                (
                    b.code,
                    b.stage,
                    format!("{:?}", b.phase),
                    b.row,
                    b.pivot,
                    b.rhs_col,
                    b.term,
                    b.operation,
                    b.raw_word,
                    b.physical_word,
                    b.col
                ),
                (
                    x.code,
                    LuStageV1::Solve,
                    x.phase.to_owned(),
                    x.row,
                    x.pivot,
                    x.rhs_col,
                    x.term,
                    Some(x.operation),
                    Some(x.raw),
                    None,
                    None
                )
            );
            let LuCountsPrefixV1::Solve(c) = b.counts_prefix else {
                panic!("expected native inverse solve counts");
            };
            assert_eq!(inverse_counts(c), x.counts);
            assert_eq!([p.checked_words, p.boundary_polls], x.boundary);
        }
        LuConditionHookErrorV1::TransposeBody {
            error: b,
            progress: p,
        } => {
            assert_eq!(x.direction, LuConditionDirectionV1::TransposeInverse);
            assert_eq!(
                (
                    b.code,
                    format!("{:?}", b.phase),
                    b.row,
                    b.pivot,
                    b.rhs_col,
                    b.term,
                    b.operation,
                    b.raw_word
                ),
                (
                    x.code,
                    x.phase.to_owned(),
                    x.row,
                    x.pivot,
                    x.rhs_col,
                    x.term,
                    Some(x.operation),
                    Some(x.raw)
                )
            );
            assert_eq!(transpose_counts(b.counts_prefix), x.counts);
            assert_eq!([p.checked_words, p.boundary_polls], x.boundary);
        }
        _ => panic!("arithmetic failure flattened or wrong native direction"),
    }
}
fn verify_quote(q: &LuConditionQuoteV1, c: &Carrier, f: &de::FactorHandleV1) {
    let n = c.n;
    let nn = n * n;
    let t = n * (n - 1) / 2;
    let chunk = n.div_ceil(256);
    let h = 32 * t + 102 * n + chunk + 1027;
    let outer = 35 + n * chunk + 30 * chunk;
    let ba = 8 * c.parent[0] * c.parent[1];
    let b = ba + 8 * nn + 16 * n;
    assert_eq!(
        (
            q.method,
            q.selection,
            q.n,
            q.source_retained_full_bytes,
            q.packed_bytes,
            q.pivot_bytes,
            q.scratch_bytes,
            q.metadata_bytes
        ),
        (METHOD, f.selection(), n, ba, 8 * nn, 8 * n, 8 * n, 4096)
    );
    assert_eq!(
        [
            q.source_affine,
            q.source_normalize,
            q.source_norm,
            q.source_column,
            q.probe_fill,
            q.sign_rewrite,
            q.witness_norm,
            q.adjoint_score,
            q.outer_poll,
            q.outer_metadata_work,
            q.max_applications,
            q.max_inverse_applications,
            q.max_transpose_applications,
            q.applications_work
        ],
        [
            8 * nn,
            5 * nn,
            4 * nn,
            4 * n,
            48 * n,
            16 * n,
            72 * n,
            48 * n,
            outer,
            4096,
            10,
            6,
            4,
            10 * h
        ]
    );
    for (p, d) in [
        (&q.per_inverse_application, LuConditionDirectionV1::Inverse),
        (
            &q.per_transpose_application,
            LuConditionDirectionV1::TransposeInverse,
        ),
    ] {
        assert_eq!(p.direction, d);
        assert_eq!(
            [
                p.n,
                p.pivot_metadata,
                p.swap_max,
                p.history_math,
                p.history_access,
                p.upper_dot_math,
                p.upper_dot_access,
                p.upper_cell_math,
                p.upper_cell_access,
                p.index_setup,
                p.body_poll,
                p.finite_check,
                p.boundary_poll,
                p.metadata,
                p.work
            ],
            [
                n,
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
                chunk + 3,
                1024 + 64 * n,
                h
            ]
        );
    }
    assert_eq!(
        [
            q.totals.resident_bytes,
            q.totals.work,
            q.totals.payload_bytes,
            q.totals.response_bytes
        ],
        [b, 17 * nn + 188 * n + outer + 4096 + 10 * h, b + 4096, 0]
    );
}
#[test]
fn ordinary_general_lu_condition_public_reference() {
    let flag = AtomicBool::new(false);
    let (mut computed, mut refused, mut factor_refused) = (0, 0, 0);
    for c in CASES {
        let (a, p, w) = carrier(&c.carrier);
        verify_source(&c.carrier, &a, &p, &w);
        let factor = native::factor(&a, native::LuLimitsV1::default(), &flag);
        match &c.outcome {
            Outcome::FactorRefused(x) => {
                let e = factor.expect_err(c.label);
                assert_eq!(
                    (
                        e.code,
                        e.stage,
                        e.phase,
                        e.row,
                        e.col,
                        e.pivot,
                        e.operation,
                        e.raw_word
                    ),
                    (
                        x.code,
                        LuStageV1::Factor,
                        x.phase,
                        x.row,
                        x.col,
                        x.pivot,
                        Some(x.operation),
                        x.raw
                    )
                );
                factor_refused += 1;
            }
            Outcome::Factored(x) => {
                let (f, _) = factor.expect(c.label);
                let f = de::FactorHandleV1::from(f);
                verify_factor(&f, x, &a, &p);
                // Old SPD API retains explicit rejection even under feature union.
                assert_eq!(
                    common::condition_quote(&f, METHOD).err().unwrap().reason,
                    ConditionReasonV1::Unsupported
                );
                let q = condition_quote(&f, METHOD).expect(c.label);
                verify_quote(&q, &c.carrier, &f);
                let cap = de::AggregateLimitsV1 {
                    resident_bytes: q.totals.resident_bytes,
                    work: q.totals.work,
                    payload_bytes: q.totals.payload_bytes,
                    response_bytes: q.totals.response_bytes,
                };
                let got = estimate(&f, METHOD, cap, &flag);
                match &x.outcome {
                    EstimateOutcome::Computed(e) => {
                        let (v, r) = got.as_ref().expect(c.label);
                        assert_eq!(r.quote, q);
                        verify_estimate(&f, v, e);
                        verify_progress(&r.progress, &x.progress);
                        computed += 1;
                    }
                    EstimateOutcome::Refused(e) => {
                        let err = got.as_ref().expect_err(c.label);
                        verify_failure(err, e);
                        verify_progress(&err.progress, &x.progress);
                        refused += 1;
                    }
                }
                assert_eq!(estimate(&f, METHOD, cap, &flag), got);
                verify_factor(&f, x, &a, &p);
            }
        }
        verify_source(&c.carrier, &a, &p, &w);
    }
    assert_eq!((computed, refused, factor_refused), (17, 3, 5));
}
