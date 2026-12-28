// Independently authored synthetic resource oracle for A04-04b.
// Public synthetic contract tests: actual old normalized hook is the nested oracle.
// No held-out vectors, observer instrumentation, or malformed private authority.
use super::*;
use crate::matrix::chol_v1 as old;
use crate::runtime_foundation::views_runtime::host::{
    Handle,
    decomposition_v1::{
        self as dispatch, AggregateLimitsV1, AlgorithmV1, FactorHandleV1, ProfileV1,
        ResourceKindV1, SelectionV1,
    },
};
use std::sync::atomic::AtomicBool;

const METHOD: ConditionMethodV1 = ConditionMethodV1::HagerSignBasis5AlternatingOneNorm;
fn make_factor(a: &Handle, alg: AlgorithmV1) -> FactorHandleV1 {
    let sel = SelectionV1::new(alg, ProfileV1::OrdinaryF64V1).unwrap();
    dispatch::factor(
        sel,
        a,
        AggregateLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap()
    .0
}
fn n1() -> Handle {
    Handle::dense_f64_nd(&[1, 1], vec![f64::from_bits(1)]).unwrap()
}
fn n3_parent() -> (Handle, Handle) {
    // Most retained words are enormous, finite, non-visible poison. Both axes
    // reverse and skip: visible logical indices 0,1,2 map to parent 4,2,0.
    let mut words = vec![2_f64.powi(80); 25];
    let idx = [4, 2, 0];
    let ds = [16.0, 1.0, 4.0];
    for (j, &pj) in idx.iter().enumerate() {
        for (i, &pi) in idx.iter().enumerate() {
            words[pj * 5 + pi] = if i == j { ds[i] } else { 0.0 };
        }
    }
    let p = Handle::dense_f64_nd(&[5, 5], words).unwrap();
    let a = p
        .slice_nd(1, 5, 3, -2)
        .unwrap()
        .slice_nd(2, 5, 3, -2)
        .unwrap();
    (p, a)
}
fn exact_limits(q: &ConditionQuoteV1) -> AggregateLimitsV1 {
    let t = q.totals;
    AggregateLimitsV1 {
        resident_bytes: t.resident_bytes,
        work: t.work,
        payload_bytes: t.payload_bytes,
        response_bytes: t.response_bytes,
    }
}
fn zero() -> ConditionProgressV1 {
    ConditionProgressV1 {
        outer_polls: 0,
        source_affine_attempts: 0,
        source_affine_reads: 0,
        source_normalize_attempts: 0,
        source_normalized_words: 0,
        source_norm_add_attempts: 0,
        source_norm_adds: 0,
        source_columns_completed: 0,
        scratch_capacity_bytes: 0,
        fill_words_attempted: 0,
        fill_words_written: 0,
        fills_completed: 0,
        sign_words_attempted: 0,
        sign_words_written: 0,
        signs_completed: 0,
        witness_max_words: 0,
        witness_sum_words: 0,
        witnesses_completed: 0,
        adjoint_max_words: 0,
        adjoint_score_words: 0,
        adjoint_scores_completed: 0,
        witness_decisions: 0,
        stationary_decisions: 0,
        main_iterations_started: 0,
        main_iterations_completed: 0,
        hook_calls_started: 0,
        hook_calls_completed: 0,
        main_calls_completed: 0,
        adjoint_calls_completed: 0,
        alternating_calls_completed: 0,
        completed_hook_reserved_work: 0,
        completed_hook_boundary_words: 0,
        completed_hook_boundary_polls: 0,
        completed_hook_body_counts: old::CholCountsV1::default(),
    }
}
fn basic_quote(f: &FactorHandleV1, n: u64, owner: u64) -> ConditionQuoteV1 {
    let source = f.source_digest();
    let factor = f.factor_digest();
    let q = condition_quote(f, METHOD).unwrap();
    assert_eq!(condition_quote(f, METHOD).unwrap(), q);
    assert_eq!((f.source_digest(), f.factor_digest()), (source, factor));
    let s = n * (n + 1) / 2;
    let pairs = n * (n - 1) / 2;
    let c = n.div_ceil(256);
    let cc = (0..n).map(|i| i.div_ceil(256)).sum::<u64>();
    let h = 20 * pairs + 46 * n + 2 * cc + n + c + 2 + 512 + 64 * n;
    let outer = 35 + n * c + 30 * c;
    let b = owner + 8 * s + 8 * n;
    let w = 17 * n * n + 188 * n + 4096 + outer + 10 * h;
    assert_eq!((q.method, q.selection, q.n), (METHOD, f.selection(), n));
    assert_eq!(
        (
            q.source_retained_full_bytes,
            q.packed_bytes,
            q.scratch_bytes,
            q.metadata_bytes
        ),
        (owner, 8 * s, 8 * n, 4096)
    );
    assert_eq!(
        (
            q.source_affine,
            q.source_normalize,
            q.source_norm,
            q.source_column
        ),
        (8 * n * n, 5 * n * n, 4 * n * n, 4 * n)
    );
    assert_eq!(
        (
            q.probe_fill,
            q.sign_rewrite,
            q.witness_norm,
            q.adjoint_score
        ),
        (48 * n, 16 * n, 72 * n, 48 * n)
    );
    assert_eq!(
        (
            q.outer_poll,
            q.outer_metadata_work,
            q.max_applications,
            q.applications_work
        ),
        (outer, 4096, 10, 10 * h)
    );
    assert_eq!(
        (
            q.totals.resident_bytes,
            q.totals.payload_bytes,
            q.totals.work,
            q.totals.response_bytes
        ),
        (b, b + 4096, w, 0)
    );
    let p = q.per_application;
    assert_eq!(
        (
            p.n,
            p.dot_arithmetic,
            p.packed_term_cursor,
            p.x_term_address
        ),
        (n, 8 * pairs, 8 * pairs, 4 * pairs)
    );
    assert_eq!(
        (p.packed_row_setup, p.row_arithmetic, p.x_row_address),
        (24 * n, 12 * n, 8 * n)
    );
    assert_eq!(
        (
            p.body_poll,
            p.finite_check,
            p.boundary_poll,
            p.metadata,
            p.work
        ),
        (2 * n + 2 * cc, n, c + 2, 512 + 64 * n, h)
    );
    q
}
type TraceResult = (
    Result<(ConditionEstimateV1, ConditionReceiptV1), ConditionErrorV1>,
    Vec<ConditionEventV1>,
);
fn estimate_trace(f: &FactorHandleV1, l: AggregateLimitsV1, cut: Option<usize>) -> TraceResult {
    let mut trace = Vec::new();
    let r = estimate_with_probe(f, METHOD, l, &mut |e| {
        let i = trace.len();
        trace.push(e);
        cut == Some(i)
    });
    (r, trace)
}
fn admit_error(
    f: &FactorHandleV1,
    l: AggregateLimitsV1,
    kind: ResourceKindV1,
    need: u64,
    cap: u64,
    hard: bool,
) {
    let (r, t) = estimate_trace(f, l, None);
    let e = r.unwrap_err();
    assert_eq!(t, [ConditionEventV1::Entry]);
    let mut p = zero();
    p.outer_polls = 1;
    assert_eq!(e.progress, p);
    assert_eq!(
        (e.stage, e.phase, e.reason, e.resource, e.need, e.cap),
        (
            ConditionStageV1::Estimate,
            ConditionPhaseV1::Admission,
            if hard {
                ConditionReasonV1::LimitCapability
            } else {
                ConditionReasonV1::ResourceLimit
            },
            Some(kind),
            Some(need),
            Some(cap)
        )
    );
    assert_eq!(
        e.code,
        if hard {
            "R_A04_CONDITION_LIMIT_CAPABILITY"
        } else {
            "R_A04_CONDITION_RESOURCE_LIMIT"
        }
    );
    assert!(e.hook.is_none());
}
fn cap_controls(f: &FactorHandleV1, q: &ConditionQuoteV1) {
    let a = exact_limits(q);
    for (k, need) in [
        (ResourceKindV1::Resident, q.totals.resident_bytes),
        (ResourceKindV1::Work, q.totals.work),
        (ResourceKindV1::Payload, q.totals.payload_bytes),
    ] {
        for cap in [need - 1, 0] {
            let mut l = a;
            match k {
                ResourceKindV1::Resident => l.resident_bytes = cap,
                ResourceKindV1::Work => l.work = cap,
                ResourceKindV1::Payload => l.payload_bytes = cap,
                _ => unreachable!(),
            }
            admit_error(f, l, k, need, cap, false);
        }
    }
    for (k, cap) in [
        (ResourceKindV1::Resident, 8 * 1024 * 1024),
        (ResourceKindV1::Work, 40_000_000),
        (ResourceKindV1::Payload, 16 * 1024 * 1024),
        (ResourceKindV1::Response, 2 * 1024 * 1024),
    ] {
        let mut l = a;
        let need = cap + 1;
        match k {
            ResourceKindV1::Resident => l.resident_bytes = need,
            ResourceKindV1::Work => l.work = need,
            ResourceKindV1::Payload => l.payload_bytes = need,
            ResourceKindV1::Response => l.response_bytes = need,
        }
        admit_error(f, l, k, need, cap, true);
    }
    // Simultaneous shortages are ordered B/W/P/R; simultaneous invalid hard
    // caps precede exact quote and source checks, Entry cancellation wins all.
    let l = AggregateLimitsV1 {
        resident_bytes: 0,
        work: 0,
        payload_bytes: 0,
        response_bytes: 0,
    };
    admit_error(
        f,
        l,
        ResourceKindV1::Resident,
        q.totals.resident_bytes,
        0,
        false,
    );
    let l = AggregateLimitsV1 {
        resident_bytes: 8 * 1024 * 1024 + 1,
        work: 40_000_001,
        payload_bytes: 16 * 1024 * 1024 + 1,
        response_bytes: 2 * 1024 * 1024 + 1,
    };
    admit_error(
        f,
        l,
        ResourceKindV1::Resident,
        l.resident_bytes,
        8 * 1024 * 1024,
        true,
    );
    let (r, t) = estimate_trace(f, l, Some(0));
    let e = r.unwrap_err();
    assert_eq!(t, [ConditionEventV1::Entry]);
    let mut p = zero();
    p.outer_polls = 1;
    assert_eq!(
        (e.code, e.phase, e.reason, e.progress),
        (
            "R_CANCELLED",
            ConditionPhaseV1::Entry,
            ConditionReasonV1::Cancelled,
            p
        )
    );
}
#[test]
fn condition_resource_quote_caps_unsupported_and_affine() {
    let tiny = n1();
    let f1 = make_factor(&tiny, AlgorithmV1::DenseCholLltV1);
    let q1 = basic_quote(&f1, 1, 8);
    assert_eq!(
        (
            q1.totals.resident_bytes,
            q1.totals.payload_bytes,
            q1.totals.work
        ),
        (24, 4120, 10627)
    );
    cap_controls(&f1, &q1);
    let (p, a) = n3_parent();
    let f3 = make_factor(&a, AlgorithmV1::DenseCholLltV1);
    let q3 = basic_quote(&f3, 3, 200);
    assert_eq!(
        (
            q3.totals.resident_bytes,
            q3.totals.payload_bytes,
            q3.totals.work
        ),
        (272, 4368, 14001)
    );
    assert_eq!(a.array_descriptor().unwrap().strides[..2], [-2, -10]);
    assert_eq!(f3.scale().to_bits(), 16.0_f64.to_bits());
    assert!(f3.source_same_handle(&a));
    assert!(f3.source_shares_backing(&p));
    cap_controls(&f3, &q3);
    for alg in [
        AlgorithmV1::DenseLuPpSuffixV1,
        AlgorithmV1::DenseQrCpHouseholderV1,
    ] {
        let f = make_factor(&a, alg);
        let e = condition_quote(&f, METHOD).unwrap_err();
        assert_eq!(
            (e.code, e.reason, e.stage, e.phase, e.progress),
            (
                "R_A04_CONDITION_UNSUPPORTED",
                ConditionReasonV1::Unsupported,
                ConditionStageV1::Quote,
                ConditionPhaseV1::Admission,
                zero()
            )
        );
        let (r, t) = estimate_trace(&f, AggregateLimitsV1::default(), None);
        let e = r.unwrap_err();
        let mut p = zero();
        p.outer_polls = 1;
        assert_eq!(t, [ConditionEventV1::Entry]);
        assert_eq!(
            (e.code, e.reason, e.stage, e.phase, e.progress),
            (
                "R_A04_CONDITION_UNSUPPORTED",
                ConditionReasonV1::Unsupported,
                ConditionStageV1::Estimate,
                ConditionPhaseV1::Admission,
                p
            )
        );
    }
    println!("A04B_RESOURCE_CAPS|n1,n3-reversed-parent|metadata-quote,hard,one-short,unsupported");
}
fn map_event(e: old::NormalizedColumnEventV1) -> ConditionHookEventV1 {
    use old::NormalizedColumnEventV1 as O;
    match e {
        O::Entry => ConditionHookEventV1::Entry,
        O::InputChunk { start } => ConditionHookEventV1::InputChunk { start },
        O::BeforeBody => ConditionHookEventV1::BeforeBody,
        O::Body { phase, coords: c } => ConditionHookEventV1::Body {
            phase,
            coords: ConditionHookCoordsV1 {
                physical_word: c.physical_word,
                row: c.row,
                col: c.col,
                pivot: c.pivot,
                rhs_col: c.rhs_col,
                term: c.term,
            },
        },
    }
}
fn map_error(
    e: old::NormalizedColumnErrorV1,
) -> (ConditionReasonV1, &'static str, ConditionHookErrorV1) {
    use old::{NormalizedColumnBoundaryPhaseV1 as P, NormalizedColumnErrorV1 as O};
    let progress = |p: old::NormalizedColumnProgressV1| ConditionHookProgressV1 {
        checked_words: p.checked_words,
        boundary_polls: p.boundary_polls,
    };
    match e {
        O::Boundary(x) => {
            let phase = match x.phase {
                P::Entry => ConditionHookBoundaryPhaseV1::Entry,
                P::Admission => ConditionHookBoundaryPhaseV1::Admission,
                P::InputChunk => ConditionHookBoundaryPhaseV1::InputChunk,
                P::BeforeBody => ConditionHookBoundaryPhaseV1::BeforeBody,
            };
            (
                ConditionReasonV1::HookBoundary,
                x.code,
                ConditionHookErrorV1::Boundary(ConditionHookBoundaryErrorV1 {
                    code: x.code,
                    phase,
                    word: x.word,
                    raw_word: x.raw_word,
                    need: x.need,
                    cap: x.cap,
                    progress: progress(x.progress),
                }),
            )
        }
        O::Body { error, progress: p } => (
            ConditionReasonV1::HookBody,
            error.code,
            ConditionHookErrorV1::Body {
                error,
                progress: progress(p),
            },
        ),
    }
}
fn sum_counts(dst: &mut old::CholCountsV1, src: &old::CholCountsV1) {
    macro_rules! sum { ($a:expr,$b:expr,$($x:ident),+) => {$( $a.$x=$a.$x.checked_add($b.$x).unwrap(); )+}; }
    sum!(
        dst,
        src,
        owner_scan_words,
        visible_scan_words,
        affine_reads,
        diagonal_checks,
        symmetry_checks,
        normalization_attempts,
        normalized_words,
        diagonal_pivots,
        pivots_completed,
        factor_cells_completed,
        forward_rows_completed,
        backward_rows_completed,
        staged_columns,
        polls,
        source_hash_bytes,
        factor_hash_bytes,
        packed_capacity_bytes,
        x_capacity_bytes,
        output_adopt_scan_words,
        output_adoptions,
        mirror_reads,
        packed_cell_reads,
        packed_cell_writes,
        packed_dot_reads,
        factor_cursor_advances,
        packed_col_advances,
        forward_term_reads,
        backward_term_reads,
        forward_cursor_advances,
        backward_cursor_advances,
        forward_x_term_reads,
        backward_x_term_reads,
        forward_diagonal_reads,
        backward_diagonal_reads,
        backward_col_retreats
    );
    let a = &mut dst.arithmetic;
    let b = &src.arithmetic;
    sum!(
        a,
        b,
        normalize_divide,
        dot_product,
        dot_add,
        cell_subtract,
        diag_ratio,
        diag_sqrt,
        offdiag_divide,
        forward_product,
        forward_add,
        forward_numerator,
        forward_divide,
        backward_product,
        backward_add,
        backward_numerator,
        backward_divide
    );
}
struct Cut {
    event: ConditionEventV1,
    phase: ConditionPhaseV1,
    p: ConditionProgressV1,
    role: Option<ConditionRoleV1>,
    nested: Option<(ConditionReasonV1, &'static str, ConditionHookErrorV1)>,
}
struct Oracle<'a> {
    f: &'a FactorHandleV1,
    q: ConditionQuoteV1,
    p: ConditionProgressV1,
    cuts: Vec<Cut>,
}
impl Oracle<'_> {
    fn outer(
        &mut self,
        event: ConditionEventV1,
        phase: ConditionPhaseV1,
        role: Option<ConditionRoleV1>,
    ) {
        self.p.outer_polls += 1;
        self.cuts.push(Cut {
            event,
            phase,
            p: self.p,
            role,
            nested: None,
        });
    }
    fn start(&mut self) {
        use ConditionEventV1 as E;
        use ConditionPhaseV1 as P;
        self.outer(E::Entry, P::Entry, None);
        self.outer(E::Admitted, P::Admitted, None);
        let n = self.q.n;
        for j in 0..n {
            self.outer(E::SourceChunk { col: j, start: 0 }, P::SourceChunk, None);
            self.p.source_affine_attempts += n;
            self.p.source_affine_reads += n;
            self.p.source_normalize_attempts += n;
            self.p.source_normalized_words += n;
            self.p.source_norm_add_attempts += n;
            self.p.source_norm_adds += n;
            self.p.source_columns_completed += 1;
        }
        self.outer(E::BeforeAlloc, P::BeforeAlloc, None);
        self.p.scratch_capacity_bytes = 8 * n;
    }
    fn apply(&mut self, role: ConditionRoleV1, x: &[f64], y: &[f64]) {
        use ConditionEventV1 as E;
        use ConditionPhaseV1 as P;
        if !matches!(role, ConditionRoleV1::Adjoint { .. }) {
            self.outer(E::FillChunk { role, start: 0 }, P::FillChunk, Some(role));
            if matches!(role, ConditionRoleV1::Main { .. }) {
                self.p.main_iterations_started += 1;
            }
            self.p.fill_words_attempted += self.q.n;
            self.p.fill_words_written += self.q.n;
            self.p.fills_completed += 1;
        }
        self.outer(E::BeforeApply { role }, P::BeforeApply, Some(role));
        self.p.hook_calls_started += 1;
        let f = self.f.as_cholesky().unwrap();
        let h = self.q.per_application.work;
        let mut scratch = x.to_vec();
        let mut trace = Vec::new();
        let r = f
            .apply_normalized_column(&mut scratch, h, &mut |e| {
                trace.push(e);
                false
            })
            .unwrap();
        assert_eq!(
            scratch.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            y.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        );
        assert_eq!(r.reserved_work, h);
        for (i, e) in trace.into_iter().enumerate() {
            let mut v = x.to_vec();
            let mut k = 0;
            let er = f
                .apply_normalized_column(&mut v, h, &mut |_| {
                    let b = i == k;
                    k += 1;
                    b
                })
                .unwrap_err();
            assert_eq!(k, i + 1);
            self.cuts.push(Cut {
                event: E::Hook {
                    role,
                    event: map_event(e),
                },
                phase: P::Hook,
                p: self.p,
                role: Some(role),
                nested: Some(map_error(er)),
            });
        }
        self.p.hook_calls_completed += 1;
        match role {
            ConditionRoleV1::Main { .. } => self.p.main_calls_completed += 1,
            ConditionRoleV1::Adjoint { .. } => self.p.adjoint_calls_completed += 1,
            ConditionRoleV1::Alternating => self.p.alternating_calls_completed += 1,
        }
        self.p.completed_hook_reserved_work += r.reserved_work;
        self.p.completed_hook_boundary_words += u64::from(r.progress.checked_words);
        self.p.completed_hook_boundary_polls += u64::from(r.progress.boundary_polls);
        sum_counts(&mut self.p.completed_hook_body_counts, &r.body_counts);
        self.outer(E::AfterApply { role }, P::AfterApply, Some(role));
    }
    fn witness(&mut self, role: ConditionRoleV1) {
        use ConditionEventV1 as E;
        use ConditionPhaseV1 as P;
        self.outer(
            E::WitnessMaxChunk { role, start: 0 },
            P::WitnessMaxChunk,
            Some(role),
        );
        self.p.witness_max_words += self.q.n;
        self.outer(
            E::WitnessSumChunk { role, start: 0 },
            P::WitnessSumChunk,
            Some(role),
        );
        self.p.witness_sum_words += self.q.n;
        self.p.witnesses_completed += 1;
        self.outer(
            E::Decision {
                role,
                decision: ConditionDecisionV1::Witness,
            },
            P::Decision,
            Some(role),
        );
        self.p.witness_decisions += 1;
        if matches!(role, ConditionRoleV1::Main { .. }) {
            self.p.main_iterations_completed += 1;
        }
    }
    fn adjoint(&mut self, iteration: u64, x: &[f64], y: &[f64]) {
        use ConditionEventV1 as E;
        use ConditionPhaseV1 as P;
        let role = ConditionRoleV1::Adjoint { iteration };
        self.outer(
            E::SignChunk {
                iteration,
                start: 0,
            },
            P::SignChunk,
            Some(role),
        );
        self.p.sign_words_attempted += self.q.n;
        self.p.sign_words_written += self.q.n;
        self.p.signs_completed += 1;
        self.apply(role, x, y);
        self.outer(
            E::AdjointMaxChunk {
                iteration,
                start: 0,
            },
            P::AdjointMaxChunk,
            Some(role),
        );
        self.p.adjoint_max_words += self.q.n;
        self.outer(
            E::AdjointScoreChunk {
                iteration,
                start: 0,
            },
            P::AdjointScoreChunk,
            Some(role),
        );
        self.p.adjoint_score_words += self.q.n;
        self.p.adjoint_scores_completed += 1;
        self.outer(
            E::Decision {
                role,
                decision: ConditionDecisionV1::Stationary,
            },
            P::Decision,
            Some(role),
        );
        self.p.stationary_decisions += 1;
    }
}
fn check_case(f: &FactorHandleV1, a: &Handle, n: u64, owner: u64) {
    use ConditionEventV1 as E;
    use ConditionPhaseV1 as P;
    use ConditionRoleV1 as R;
    let q = basic_quote(f, n, owner);
    let l = exact_limits(&q);
    let source = f.source_digest();
    let factor = f.factor_digest();
    let mut o = Oracle {
        f,
        q,
        p: zero(),
        cuts: Vec::new(),
    };
    o.start();
    if n == 1 {
        o.apply(R::Main { iteration: 1 }, &[1.0], &[1.0]);
        o.witness(R::Main { iteration: 1 });
    } else {
        let u = 1.0 / 3.0;
        // Exact powers-of-two diagonal inverse: expected route independent of
        // estimator code. Uniform -> e_1, then stationary; safeguard smaller.
        o.apply(
            R::Main { iteration: 1 },
            &[u, u, u],
            &[u, 16.0 * u, 4.0 * u],
        );
        o.witness(R::Main { iteration: 1 });
        o.adjoint(1, &[1.0; 3], &[1.0, 16.0, 4.0]);
        o.apply(
            R::Main { iteration: 2 },
            &[0.0, 1.0, 0.0],
            &[0.0, 16.0, 0.0],
        );
        o.witness(R::Main { iteration: 2 });
        o.adjoint(2, &[1.0; 3], &[1.0, 16.0, 4.0]);
        o.apply(R::Alternating, &[1.0, -1.5, 2.0], &[1.0, -24.0, 8.0]);
        o.witness(R::Alternating);
    }
    o.outer(E::Finalize, P::Finalize, None);
    o.outer(E::Commit, P::Commit, None);
    let expected_t = o.cuts.iter().map(|c| c.event).collect::<Vec<_>>();
    let (r, t) = estimate_trace(f, l, None);
    let (res, receipt) = r.unwrap();
    assert_eq!(t, expected_t);
    assert_eq!(receipt.quote, q);
    assert_eq!(receipt.progress, o.p);
    let expected_mag = if n == 1 { 1.0 } else { 16.0 };
    assert_eq!(res.source_norm.finite_f64, Some(1.0));
    assert_eq!(res.inverse_norm_estimate.finite_f64, Some(expected_mag));
    assert_eq!(res.raw_condition_estimate.finite_f64, Some(expected_mag));
    assert_eq!(res.condition_estimate.finite_f64, Some(expected_mag));
    assert_eq!(
        res.reciprocal_condition_estimate.finite_f64,
        Some(1.0 / expected_mag)
    );
    assert!(!res.clamped_to_unity);
    assert_eq!(
        (
            res.source_digest,
            res.factor_digest,
            res.selection,
            res.method
        ),
        (source, factor, f.selection(), METHOD)
    );
    if n == 1 {
        assert_eq!(
            (
                res.main_stop,
                res.best_witness,
                res.best_main_iteration,
                res.main_iterations,
                res.applications
            ),
            (
                ConditionStopV1::Scalar,
                ConditionWitnessV1::Uniform,
                Some(1),
                1,
                1
            )
        );
    } else {
        assert_eq!(
            (
                res.main_stop,
                res.best_witness,
                res.best_main_iteration,
                res.main_iterations,
                res.applications
            ),
            (
                ConditionStopV1::Stationary,
                ConditionWitnessV1::Basis { index: 1 },
                Some(2),
                2,
                5
            )
        );
    }
    for (i, c) in o.cuts.iter().enumerate() {
        let (r, t) = estimate_trace(f, l, Some(i));
        let e = r.unwrap_err();
        assert_eq!(t, &expected_t[..i + 1], "cut {i}");
        assert_eq!(e.progress, c.p, "progress cut {i}");
        assert_eq!(e.phase, c.phase, "phase cut {i}");
        assert_eq!(e.event, Some(c.event), "event cut {i}");
        assert_eq!(e.stage, ConditionStageV1::Estimate);
        if let Some((reason, code, hook)) = &c.nested {
            assert_eq!(
                (&e.reason, e.code, &e.hook),
                (reason, *code, &Some(*hook)),
                "nested cut {i}"
            );
            assert_eq!(e.role, c.role);
        } else {
            assert_eq!(
                (e.code, e.reason, e.hook),
                ("R_CANCELLED", ConditionReasonV1::Cancelled, None)
            );
            // Outer role is separately carried for role-tagged events, and
            // no role for lifecycle/source events. R2 exact event retains
            // iteration for sign and adjoint score phases.
            if c.role.is_some() {
                assert_eq!(e.role, c.role);
            }
        }
        assert_eq!(f.source_digest(), source);
        assert_eq!(f.factor_digest(), factor);
        assert!(f.source_same_handle(a));
        assert_eq!(f.condition_status().name(), "not_estimated");
    }
    let (r, t) = estimate_trace(f, l, None);
    let (rr, rec) = r.unwrap();
    assert_eq!(t, expected_t);
    assert_eq!(rr, res);
    assert_eq!(rec.progress, o.p);
    println!(
        "A04B_RESOURCE_TRACE|n={n}|events={}|outer={}|nested={}|applications={}",
        o.cuts.len(),
        o.p.outer_polls,
        o.cuts.len() as u64 - o.p.outer_polls,
        o.p.hook_calls_completed
    );
}
#[test]
fn condition_resource_actual_all_cut_prefixes_and_rollback() {
    let a = n1();
    let f = make_factor(&a, AlgorithmV1::DenseCholLltV1);
    check_case(&f, &a, 1, 8);
    let (p, a) = n3_parent();
    let f = make_factor(&a, AlgorithmV1::DenseCholLltV1);
    let before = p
        .array_f64_span()
        .unwrap()
        .iter()
        .map(|x| x.to_bits())
        .collect::<Vec<_>>();
    check_case(&f, &a, 3, 200);
    assert_eq!(
        p.array_f64_span()
            .unwrap()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        before
    );
}
