#![cfg(feature = "runtime-condition-experimental")]
// Public synthetic numerical regression (independent exact Fraction and RNE oracle).
use ruat::runtime_experimental::host::{
    Handle, chol_v1 as chol, condition_v1::*, decomposition_v1 as de,
};
use std::sync::atomic::AtomicBool;

const METHOD: ConditionMethodV1 = ConditionMethodV1::HagerSignBasis5AlternatingOneNorm;
type Mag = (u64, i32, Option<u64>);
type Counts = [u32; 50];
struct Carrier {
    n: u64,
    parent: [u64; 2],
    offset: u64,
    strides: [i64; 2],
    view: bool,
    nonzero: &'static [(usize, u64)],
}
struct FactorFailure {
    row: u64,
    col: u64,
    op: &'static str,
    raw: u64,
    scale: u64,
    threshold: u64,
}
struct Applications {
    started: u64,
    completed: u64,
    main: u64,
    adjoint: u64,
    alternating: u64,
    work: u64,
    body_counts: Counts,
}
struct Expected {
    magnitudes: [Mag; 5],
    clamped: bool,
    witness: ConditionWitnessV1,
    iteration: Option<u64>,
    main_stop: ConditionStopV1,
    main_iterations: u64,
}
struct HookFailure {
    role: ConditionRoleV1,
    phase: chol::CholPhaseV1,
    row: u64,
    term: Option<u64>,
    operation: &'static str,
    raw: u64,
    counts: Counts,
}
enum EstimateOutcome {
    Computed(&'static Expected),
    Refused(&'static HookFailure),
}
struct Factored {
    source: &'static str,
    factor: &'static str,
    scale: u64,
    threshold: u64,
    progress: Applications,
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
use chol::CholPhaseV1;
include!("fixtures/runtime_condition_v1_public_table.inc.rs");

fn hx(w: [u8; 32]) -> String {
    w.iter().map(|b| format!("{b:02x}")).collect()
}
fn bits(h: &Handle) -> Vec<u64> {
    h.array_f64_span()
        .unwrap()
        .iter()
        .map(|v| v.to_bits())
        .collect()
}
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
fn verify_carrier(c: &Carrier, a: &Handle, p: &Handle, words: &[u64]) {
    assert_eq!(bits(p), words);
    assert!(a.shares_backing(p));
    assert_eq!(a.same_handle(p), !c.view);
    let d = a.array_descriptor().unwrap();
    assert_eq!(&d.axes[..2], &[c.n, c.n]);
    assert_eq!(&d.parent_axes[..2], &c.parent);
    assert_eq!(&d.strides[..2], &c.strides);
    assert_eq!(
        (
            d.rank,
            d.parent_rank,
            d.logical,
            d.offset_elements,
            d.read_only_view,
            d.backing_bytes
        ),
        (2, 2, c.n * c.n, c.offset, c.view, 8 * words.len() as u64)
    );
    for j in 0..c.n {
        for i in 0..c.n {
            let index = c.offset as i64 + i as i64 * c.strides[0] + j as i64 * c.strides[1];
            assert_eq!(
                a.array_f64_at(&[i + 1, j + 1]).unwrap().to_bits(),
                words[index as usize]
            );
        }
    }
}
fn verify_factor(f: &de::FactorHandleV1, e: &Factored, a: &Handle, p: &Handle) {
    let llt = f.as_cholesky().unwrap();
    assert_eq!(hx(f.source_digest()), e.source);
    assert_eq!(hx(f.factor_digest()), e.factor);
    assert_eq!(f.scale().to_bits(), e.scale);
    assert_eq!(llt.threshold().to_bits(), e.threshold);
    assert_eq!(f.condition_status(), de::ConditionStatusV1::NotEstimated);
    assert!(f.source_same_handle(a));
    assert!(f.source_shares_backing(p));
    assert_eq!(llt.source_descriptor(), a.array_descriptor().unwrap());
    assert!(llt.source_handle().same_handle(a));
}
fn counts_words(c: &chol::CholCountsV1) -> Counts {
    let a = &c.arithmetic;
    [
        c.owner_scan_words,
        c.visible_scan_words,
        c.affine_reads,
        c.diagonal_checks,
        c.symmetry_checks,
        c.normalization_attempts,
        c.normalized_words,
        c.diagonal_pivots,
        c.pivots_completed,
        c.factor_cells_completed,
        c.forward_rows_completed,
        c.backward_rows_completed,
        c.staged_columns,
        c.polls,
        c.source_hash_bytes,
        c.factor_hash_bytes,
        c.packed_capacity_bytes,
        c.x_capacity_bytes,
        c.output_adopt_scan_words,
        c.output_adoptions,
        c.mirror_reads,
        c.packed_cell_reads,
        c.packed_cell_writes,
        c.packed_dot_reads,
        c.factor_cursor_advances,
        c.packed_col_advances,
        c.forward_term_reads,
        c.backward_term_reads,
        c.forward_cursor_advances,
        c.backward_cursor_advances,
        c.forward_x_term_reads,
        c.backward_x_term_reads,
        c.forward_diagonal_reads,
        c.backward_diagonal_reads,
        c.backward_col_retreats,
        a.normalize_divide,
        a.dot_product,
        a.dot_add,
        a.cell_subtract,
        a.diag_ratio,
        a.diag_sqrt,
        a.offdiag_divide,
        a.forward_product,
        a.forward_add,
        a.forward_numerator,
        a.forward_divide,
        a.backward_product,
        a.backward_add,
        a.backward_numerator,
        a.backward_divide,
    ]
}
fn verify_progress(p: &ConditionProgressV1, x: &Applications, n: u64) {
    assert_eq!(
        [
            p.source_affine_attempts,
            p.source_affine_reads,
            p.source_normalize_attempts,
            p.source_normalized_words,
            p.source_norm_add_attempts,
            p.source_norm_adds,
            p.source_columns_completed,
            p.scratch_capacity_bytes,
        ],
        [n * n, n * n, n * n, n * n, n * n, n * n, n, 8 * n]
    );
    assert_eq!(
        [
            p.hook_calls_started,
            p.hook_calls_completed,
            p.main_calls_completed,
            p.adjoint_calls_completed,
            p.alternating_calls_completed,
            p.completed_hook_reserved_work,
            p.completed_hook_boundary_words,
            p.completed_hook_boundary_polls,
        ],
        [
            x.started,
            x.completed,
            x.main,
            x.adjoint,
            x.alternating,
            x.work,
            x.completed * n,
            x.completed * (n.div_ceil(256) + 2)
        ]
    );
    assert_eq!(counts_words(&p.completed_hook_body_counts), x.body_counts);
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
fn verify_estimate(f: &de::FactorHandleV1, e: ConditionEstimateV1, x: &Expected, calls: u64) {
    assert_eq!(e.method, METHOD);
    assert_eq!(e.metric, ConditionMetricV1::OrdinaryF64OneNormSpd);
    assert_eq!(e.evidence, ConditionEvidenceV1::HeuristicNotCertificate);
    assert_eq!(e.selection, f.selection());
    assert_eq!(e.source_digest, f.source_digest());
    assert_eq!(e.factor_digest, f.factor_digest());
    assert_eq!(
        [
            magnitude(e.source_norm),
            magnitude(e.inverse_norm_estimate),
            magnitude(e.raw_condition_estimate),
            magnitude(e.condition_estimate),
            magnitude(e.reciprocal_condition_estimate),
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
            x.main_stop,
            x.main_iterations,
            calls
        )
    );
}
fn verify_refused(e: &ConditionErrorV1, x: &HookFailure, n: u64) {
    assert_eq!(
        (e.code, e.reason, e.stage, e.phase, e.role),
        (
            "R_A04_CHOL_SOLVE_NONFINITE",
            ConditionReasonV1::HookBody,
            ConditionStageV1::Estimate,
            ConditionPhaseV1::Hook,
            Some(x.role)
        )
    );
    let ConditionHookErrorV1::Body { error, progress } = e.hook.unwrap() else {
        panic!("failure must preserve the actual native triangular-body diagnostic");
    };
    assert_eq!(
        (
            error.code,
            error.stage,
            error.phase,
            error.row,
            error.rhs_col,
            error.term,
            error.operation,
            error.raw_word
        ),
        (
            "R_A04_CHOL_SOLVE_NONFINITE",
            chol::CholStageV1::Solve,
            x.phase,
            Some(x.row),
            Some(0),
            x.term,
            Some(x.operation),
            Some(x.raw)
        )
    );
    assert_eq!(
        (
            error.physical_word,
            error.col,
            error.pivot,
            error.mirror_raw_word,
            error.scale_so_far,
            error.threshold_bits
        ),
        (None, None, None, None, None, None)
    );
    assert_eq!(counts_words(&error.counts_prefix), x.counts);
    assert_eq!(
        (
            u64::from(progress.checked_words),
            u64::from(progress.boundary_polls)
        ),
        (n, n.div_ceil(256) + 2)
    );
}
#[test]
fn ordinary_spd_condition_public_reference() {
    let cancel = AtomicBool::new(false);
    let (mut computed, mut hook_refused, mut factor_refused) = (0, 0, 0);
    for c in CASES {
        let (a, p, words) = carrier(&c.carrier);
        verify_carrier(&c.carrier, &a, &p, &words);
        let fact = chol::factor(&a, chol::CholLimitsV1::default(), &cancel);
        match &c.outcome {
            Outcome::FactorRefused(x) => {
                let e = fact.expect_err(c.label);
                assert_eq!(
                    (
                        e.code,
                        e.stage,
                        e.phase,
                        e.row,
                        e.col,
                        e.pivot,
                        e.operation,
                        e.raw_word,
                        e.scale_so_far,
                        e.threshold_bits
                    ),
                    (
                        "R_A04_CHOL_NEAR_PIVOT",
                        chol::CholStageV1::Factor,
                        CholPhaseV1::FactorCell,
                        Some(x.row),
                        Some(x.col),
                        Some(x.col),
                        Some(x.op),
                        Some(x.raw),
                        Some(x.scale),
                        Some(x.threshold)
                    )
                );
                factor_refused += 1;
            }
            Outcome::Factored(x) => {
                let (f, _) = fact.expect(c.label);
                let f = de::FactorHandleV1::from(f);
                verify_factor(&f, x, &a, &p);
                let q = condition_quote(&f, METHOD).expect(c.label);
                let limits = de::AggregateLimitsV1 {
                    resident_bytes: q.totals.resident_bytes,
                    work: q.totals.work,
                    payload_bytes: q.totals.payload_bytes,
                    response_bytes: q.totals.response_bytes,
                };
                let got = estimate(&f, METHOD, limits, &cancel);
                match &x.outcome {
                    EstimateOutcome::Computed(e) => {
                        let (v, r) = got.as_ref().expect(c.label);
                        assert_eq!(r.quote, q);
                        verify_estimate(&f, *v, e, x.progress.completed);
                        verify_progress(&r.progress, &x.progress, c.carrier.n);
                        computed += 1;
                    }
                    EstimateOutcome::Refused(e) => {
                        let er = got.as_ref().expect_err(c.label);
                        verify_refused(er, e, c.carrier.n);
                        verify_progress(&er.progress, &x.progress, c.carrier.n);
                        hook_refused += 1;
                    }
                }
                assert_eq!(estimate(&f, METHOD, limits, &cancel), got);
                verify_factor(&f, x, &a, &p);
            }
        }
        verify_carrier(&c.carrier, &a, &p, &words);
    }
    assert_eq!((computed, hook_refused, factor_refused), (13, 2, 1));
}
