// Independent public synthetic LU general condition resource regression.
// No held-out vectors, intrusive observers or malformed private authority.
// Exact count oracle is derived from the frozen public contract and synthetic witnesses.
use super::super as spd;
use super::*;
use crate::runtime_foundation::views_runtime::host::{
    Handle,
    decomposition_v1::{
        self as dispatch, AggregateLimitsV1, AlgorithmV1, FactorHandleV1, ProfileV1,
        ResourceKindV1, SelectionV1,
    },
    factor_v1::{LuCountsPrefixV1, LuErrorV1, LuPhaseV1, LuSolveCountsV1, LuStageV1},
};
use std::sync::{Arc, atomic::AtomicBool};
type E = LuConditionEventV1;
type P = ConditionPhaseV1;
type D = LuConditionDirectionV1;
type H = LuConditionHookEventV1;
type BP = LuConditionBoundaryPhaseV1;
type RP = ConditionRoleV1;
type Why = ConditionReasonV1;
const METHOD: ConditionMethodV1 = ConditionMethodV1::HagerSignBasis5AlternatingOneNorm;
fn factor(a: &Handle, alg: AlgorithmV1) -> FactorHandleV1 {
    dispatch::factor(
        SelectionV1::new(alg, ProfileV1::OrdinaryF64V1).unwrap(),
        a,
        AggregateLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap()
    .0
}
fn lu(a: &Handle) -> FactorHandleV1 {
    factor(a, AlgorithmV1::DenseLuPpSuffixV1)
}
fn n1() -> Handle {
    Handle::dense_f64_nd(&[1, 1], vec![f64::from_bits(1)]).unwrap()
}
fn n4() -> (Handle, Handle) {
    let m = [
        0., 1., 3., 2., 2., 0., 1., 5., 1., 4., 1., 0., 1., -1., 2., 1.,
    ];
    let mut words = vec![2_f64.powi(80); 49];
    for (j, col) in m.as_chunks::<4>().0.iter().enumerate() {
        for (i, &v) in col.iter().enumerate() {
            words[(6 - 2 * j) * 7 + 6 - 2 * i] = v;
        }
    }
    let p = Handle::dense_f64_nd(&[7, 7], words).unwrap();
    let a = p
        .slice_nd(1, 7, 4, -2)
        .unwrap()
        .slice_nd(2, 7, 4, -2)
        .unwrap();
    (p, a)
}
fn limits(q: &LuConditionQuoteV1) -> AggregateLimitsV1 {
    AggregateLimitsV1 {
        resident_bytes: q.totals.resident_bytes,
        work: q.totals.work,
        payload_bytes: q.totals.payload_bytes,
        response_bytes: q.totals.response_bytes,
    }
}
fn quote(f: &FactorHandleV1, n: u64, owner: u64) -> LuConditionQuoteV1 {
    let q = condition_quote(f, METHOD).unwrap();
    let t = n * (n - 1) / 2;
    let c = n.div_ceil(256);
    let h = 32 * t + 102 * n + c + 1027;
    let outer = 35 + (n + 30) * c;
    let b = owner + 8 * n * n + 16 * n;
    assert_eq!((q.method, q.selection, q.n), (METHOD, f.selection(), n));
    assert_eq!(
        (
            q.source_retained_full_bytes,
            q.packed_bytes,
            q.pivot_bytes,
            q.scratch_bytes,
            q.metadata_bytes
        ),
        (owner, 8 * n * n, 8 * n, 8 * n, 4096)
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
            q.max_inverse_applications,
            q.max_transpose_applications,
            q.applications_work
        ),
        (outer, 4096, 10, 6, 4, 10 * h)
    );
    assert_eq!(
        (
            q.totals.resident_bytes,
            q.totals.payload_bytes,
            q.totals.work,
            q.totals.response_bytes
        ),
        (b, b + 4096, 17 * n * n + 188 * n + 4096 + outer + 10 * h, 0)
    );
    for (d, v) in [
        (D::Inverse, q.per_inverse_application),
        (D::TransposeInverse, q.per_transpose_application),
    ] {
        assert_eq!(
            v,
            LuConditionHookChargeV1 {
                direction: d,
                n,
                pivot_metadata: 8 * n,
                swap_max: 3 * n,
                history_math: 4 * t,
                history_access: 12 * t,
                upper_dot_math: 4 * t,
                upper_dot_access: 12 * t,
                upper_cell_math: 4 * n,
                upper_cell_access: 12 * n,
                index_setup: 8 * n,
                body_poll: 2 * n,
                finite_check: n,
                boundary_poll: c + 3,
                metadata: 1024 + 64 * n,
                work: h
            }
        );
    }
    q
}
type Trace = (
    Result<(LuConditionEstimateV1, LuConditionReceiptV1), LuConditionErrorV1>,
    Vec<E>,
);
fn trace(f: &FactorHandleV1, a: &Handle, l: AggregateLimitsV1, cut: Option<usize>) -> Trace {
    let refs = Arc::strong_count(&a.0);
    let digest = (f.source_digest(), f.factor_digest());
    let mut seen = Vec::new();
    let r = estimate_with_probe(f, METHOD, l, &mut |event| {
        assert_eq!(
            Arc::strong_count(&a.0),
            refs,
            "source Arc cloned during estimate"
        );
        let stop = cut == Some(seen.len());
        seen.push(event);
        stop
    });
    assert_eq!(Arc::strong_count(&a.0), refs);
    assert_eq!((f.source_digest(), f.factor_digest()), digest);
    (r, seen)
}
fn cap(
    f: &FactorHandleV1,
    a: &Handle,
    l: AggregateLimitsV1,
    k: ResourceKindV1,
    need: u64,
    cap: u64,
    hard: bool,
) {
    let (r, t) = trace(f, a, l, None);
    assert_eq!(t, [E::Entry]);
    let e = r.unwrap_err();
    let p = LuConditionProgressV1 {
        outer_polls: 1,
        ..Default::default()
    };
    assert_eq!(
        (e.phase, e.reason, e.resource, e.need, e.cap, e.progress),
        (
            P::Admission,
            if hard {
                Why::LimitCapability
            } else {
                Why::ResourceLimit
            },
            Some(k),
            Some(need),
            Some(cap),
            p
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
    assert_eq!((e.event, e.role, e.hook), (None, None, None));
}
fn caps(f: &FactorHandleV1, a: &Handle, q: &LuConditionQuoteV1) {
    let exact = limits(q);
    for (k, n) in [
        (ResourceKindV1::Resident, q.totals.resident_bytes),
        (ResourceKindV1::Work, q.totals.work),
        (ResourceKindV1::Payload, q.totals.payload_bytes),
    ] {
        for v in [n - 1, 0] {
            let mut l = exact;
            match k {
                ResourceKindV1::Resident => l.resident_bytes = v,
                ResourceKindV1::Work => l.work = v,
                ResourceKindV1::Payload => l.payload_bytes = v,
                _ => unreachable!(),
            }
            cap(f, a, l, k, n, v, false);
        }
    }
    for (k, v) in [
        (ResourceKindV1::Resident, 8 * 1024 * 1024),
        (ResourceKindV1::Work, 40_000_000),
        (ResourceKindV1::Payload, 16 * 1024 * 1024),
        (ResourceKindV1::Response, 2 * 1024 * 1024),
    ] {
        let mut l = exact;
        match k {
            ResourceKindV1::Resident => l.resident_bytes = v + 1,
            ResourceKindV1::Work => l.work = v + 1,
            ResourceKindV1::Payload => l.payload_bytes = v + 1,
            ResourceKindV1::Response => l.response_bytes = v + 1,
        }
        cap(f, a, l, k, v + 1, v, true);
    }
    let l = AggregateLimitsV1 {
        resident_bytes: 0,
        work: 0,
        payload_bytes: 0,
        response_bytes: 0,
    };
    cap(
        f,
        a,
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
    cap(
        f,
        a,
        l,
        ResourceKindV1::Resident,
        l.resident_bytes,
        8 * 1024 * 1024,
        true,
    );
    let (r, t) = trace(f, a, l, Some(0));
    assert_eq!(t, [E::Entry]);
    let e = r.unwrap_err();
    assert_eq!(
        (e.reason, e.code, e.phase, e.event, e.progress),
        (
            Why::Cancelled,
            "R_CANCELLED",
            P::Entry,
            Some(E::Entry),
            LuConditionProgressV1 {
                outer_polls: 1,
                ..Default::default()
            }
        )
    );
}
#[test]
fn c2_resource_public_quote_caps_unsupported_and_owner() {
    let a = n1();
    let f = lu(&a);
    let q = quote(&f, 1, 8);
    assert_eq!(q.totals.work, 15667);
    caps(&f, &a, &q);
    let (p, a) = n4();
    let f = lu(&a);
    let q = quote(&f, 4, 392);
    assert_eq!(q.totals.work, 21469);
    caps(&f, &a, &q);
    assert!(f.source_shares_backing(&p));
    assert!(f.source_same_handle(&a));
    assert_eq!(f.scale(), 5.);
    let before = spd::condition_quote(&f, METHOD).unwrap_err();
    assert_eq!(before.reason, Why::Unsupported);
    let old = spd::estimate(
        &f,
        METHOD,
        AggregateLimitsV1::default(),
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert_eq!(old.reason, Why::Unsupported);
    for alg in [
        AlgorithmV1::DenseCholLltV1,
        AlgorithmV1::DenseQrCpHouseholderV1,
    ] {
        let a = n1();
        let f = factor(&a, alg);
        let e = condition_quote(&f, METHOD).unwrap_err();
        assert_eq!(
            (e.reason, e.stage, e.phase, e.progress),
            (
                Why::Unsupported,
                ConditionStageV1::Quote,
                P::Admission,
                Default::default()
            )
        );
        let (r, t) = trace(&f, &a, AggregateLimitsV1::default(), None);
        assert_eq!(t, [E::Entry]);
        let e = r.unwrap_err();
        assert_eq!(
            (e.reason, e.progress),
            (
                Why::Unsupported,
                LuConditionProgressV1 {
                    outer_polls: 1,
                    ..Default::default()
                }
            )
        );
        let bad = AggregateLimitsV1 {
            work: 40_000_001,
            ..Default::default()
        };
        cap(
            &f,
            &a,
            bad,
            ResourceKindV1::Work,
            40_000_001,
            40_000_000,
            true,
        );
    }
}
fn coord(row: Option<u64>, pivot: Option<u64>) -> ConditionHookCoordsV1 {
    ConditionHookCoordsV1 {
        physical_word: None,
        row,
        col: None,
        pivot,
        rhs_col: Some(0),
        term: None,
    }
}
fn inv(n: u64, piv: &[u64], f: u64, b: u64, polls: u64) -> LuSolveCountsV1 {
    let t = f * (n - 1) - f * f.saturating_sub(1) / 2;
    let u = b * b.saturating_sub(1) / 2;
    LuSolveCountsV1 {
        forward_pivots_completed: f,
        forward_row_swaps: piv
            .iter()
            .take(f as usize)
            .enumerate()
            .filter(|(k, p)| **p != *k as u64)
            .count() as u64,
        forward_products: t,
        forward_subtractions: t,
        back_products: u,
        back_adds: u,
        back_numerator_subtractions: b,
        back_divisions: b,
        back_rows_completed: b,
        polls,
        ..Default::default()
    }
}
fn trans(n: u64, piv: &[u64], u: u64, r: u64, polls: u64) -> LuConditionTransposeCountsV1 {
    let t = u * u.saturating_sub(1) / 2;
    let h = r * r.saturating_sub(1) / 2;
    LuConditionTransposeCountsV1 {
        upper_products: t,
        upper_adds: t,
        upper_numerator_subtractions: u,
        upper_divisions: u,
        upper_rows_completed: u,
        reverse_pivot_reads: r,
        history_products: h,
        history_subtractions: h,
        reverse_row_swaps: piv
            .iter()
            .enumerate()
            .skip((n - r) as usize)
            .filter(|(k, p)| **p != *k as u64)
            .count() as u64,
        reverse_pivots_completed: r,
        polls,
    }
}
macro_rules! addfields{($a:expr,$b:expr,$($i:ident),+)=>{$($a.$i+=$b.$i;)+}}
fn addinv(a: &mut LuSolveCountsV1, b: LuSolveCountsV1) {
    addfields!(
        a,
        b,
        forward_pivots_completed,
        forward_row_swaps,
        forward_products,
        forward_subtractions,
        back_products,
        back_adds,
        back_numerator_subtractions,
        back_divisions,
        back_rows_completed,
        polls
    );
}
fn addtrans(a: &mut LuConditionTransposeCountsV1, b: LuConditionTransposeCountsV1) {
    addfields!(
        a,
        b,
        upper_products,
        upper_adds,
        upper_numerator_subtractions,
        upper_divisions,
        upper_rows_completed,
        reverse_pivot_reads,
        history_products,
        history_subtractions,
        reverse_row_swaps,
        reverse_pivots_completed,
        polls
    );
}
#[derive(Clone)]
struct Cut {
    event: E,
    phase: P,
    role: Option<RP>,
    p: LuConditionProgressV1,
    nested: Option<LuConditionHookErrorV1>,
}
struct Oracle {
    q: LuConditionQuoteV1,
    p: LuConditionProgressV1,
    cuts: Vec<Cut>,
    piv: Vec<u64>,
}
impl Oracle {
    fn outer(&mut self, event: E, phase: P, role: Option<RP>) {
        self.p.outer_polls += 1;
        self.cuts.push(Cut {
            event,
            phase,
            role,
            p: self.p,
            nested: None,
        });
    }
    fn setup(&mut self) {
        self.outer(E::Entry, P::Entry, None);
        self.outer(E::Admitted, P::Admitted, None);
        let n = self.q.n;
        for col in 0..n {
            for start in (0..n).step_by(256) {
                self.outer(E::SourceChunk { col, start }, P::SourceChunk, None);
                let len = (n - start).min(256);
                self.p.source_affine_attempts += len;
                self.p.source_affine_reads += len;
                self.p.source_normalize_attempts += len;
                self.p.source_normalized_words += len;
                self.p.source_norm_add_attempts += len;
                self.p.source_norm_adds += len;
            }
            self.p.source_columns_completed += 1;
        }
        self.outer(E::BeforeAlloc, P::BeforeAlloc, None);
        self.p.scratch_capacity_bytes = 8 * n;
    }
    fn nested(&mut self, role: RP, d: D, event: H, err: LuConditionHookErrorV1) {
        self.cuts.push(Cut {
            event: E::Hook {
                role,
                direction: d,
                event,
            },
            phase: P::Hook,
            role: Some(role),
            p: self.p,
            nested: Some(err),
        });
    }
    fn apply(&mut self, role: RP) {
        let n = self.q.n;
        let c = n.div_ceil(256);
        if let RP::Adjoint { iteration } = role {
            for start in (0..n).step_by(256) {
                self.outer(E::SignChunk { iteration, start }, P::SignChunk, Some(role));
                let len = (n - start).min(256);
                self.p.sign_words_attempted += len;
                self.p.sign_words_written += len;
            }
            self.p.signs_completed += 1;
        } else {
            for start in (0..n).step_by(256) {
                self.outer(E::FillChunk { role, start }, P::FillChunk, Some(role));
                if start == 0 && matches!(role, RP::Main { .. }) {
                    self.p.main_iterations_started += 1;
                }
                let len = (n - start).min(256);
                self.p.fill_words_attempted += len;
                self.p.fill_words_written += len;
            }
            self.p.fills_completed += 1;
        }
        self.outer(E::BeforeApply { role }, P::BeforeApply, Some(role));
        self.p.hook_calls_started += 1;
        let d = if matches!(role, RP::Adjoint { .. }) {
            D::TransposeInverse
        } else {
            D::Inverse
        };
        let mut boundaries = vec![
            (H::Entry, BP::Entry, 0, None),
            (H::Admitted, BP::Admitted, 0, None),
        ];
        for start in (0..n).step_by(256) {
            boundaries.push((H::InputChunk { start }, BP::InputChunk, start, Some(start)));
        }
        boundaries.push((H::BeforeBody, BP::BeforeBody, n, None));
        for (i, (event, phase, checked_words, word)) in boundaries.into_iter().enumerate() {
            let progress = LuConditionBoundaryProgressV1 {
                checked_words,
                boundary_polls: i as u64 + 1,
            };
            self.nested(
                role,
                d,
                event,
                LuConditionHookErrorV1::Boundary(LuConditionBoundaryErrorV1 {
                    direction: d,
                    code: "R_CANCELLED",
                    phase,
                    word,
                    raw_word: None,
                    need: None,
                    cap: None,
                    progress,
                }),
            );
        }
        let progress = LuConditionBoundaryProgressV1 {
            checked_words: n,
            boundary_polls: c + 3,
        };
        for k in 0..2 * n {
            if d == D::Inverse {
                let (phase, coords) = if k < n {
                    (LuPhaseV1::ForwardPivot, coord(None, Some(k)))
                } else {
                    (LuPhaseV1::BackRow, coord(Some(2 * n - 1 - k), None))
                };
                let error = LuErrorV1 {
                    code: "R_CANCELLED",
                    stage: LuStageV1::Solve,
                    phase,
                    physical_word: None,
                    row: coords.row,
                    col: None,
                    pivot: coords.pivot,
                    rhs_col: Some(0),
                    term: None,
                    operation: None,
                    raw_word: None,
                    counts_prefix: LuCountsPrefixV1::Solve(inv(
                        n,
                        &self.piv,
                        k.min(n),
                        k.saturating_sub(n),
                        k + 1,
                    )),
                };
                self.nested(
                    role,
                    d,
                    H::InverseBody { phase, coords },
                    LuConditionHookErrorV1::InverseBody { error, progress },
                );
            } else {
                let (phase, coords) = if k < n {
                    (
                        LuConditionTransposePhaseV1::UpperTransposeRow,
                        coord(Some(k), None),
                    )
                } else {
                    (
                        LuConditionTransposePhaseV1::ReverseHistoryPivot,
                        coord(None, Some(2 * n - 1 - k)),
                    )
                };
                let error = LuConditionTransposeErrorV1 {
                    code: "R_CANCELLED",
                    phase,
                    row: coords.row,
                    pivot: coords.pivot,
                    rhs_col: Some(0),
                    term: None,
                    operation: None,
                    raw_word: None,
                    counts_prefix: trans(n, &self.piv, k.min(n), k.saturating_sub(n), k + 1),
                };
                self.nested(
                    role,
                    d,
                    H::TransposeBody { phase, coords },
                    LuConditionHookErrorV1::TransposeBody { error, progress },
                );
            }
        }
        let h = if d == D::Inverse {
            let h = self.q.per_inverse_application.work;
            let a = &mut self.p.completed_inverse;
            a.calls += 1;
            a.reserved_work += h;
            a.boundary_words += n;
            a.boundary_polls += c + 3;
            addinv(&mut a.body_counts, inv(n, &self.piv, n, n, 2 * n));
            h
        } else {
            let h = self.q.per_transpose_application.work;
            let a = &mut self.p.completed_transpose;
            a.calls += 1;
            a.reserved_work += h;
            a.boundary_words += n;
            a.boundary_polls += c + 3;
            addtrans(&mut a.body_counts, trans(n, &self.piv, n, n, 2 * n));
            h
        };
        self.p.hook_calls_completed += 1;
        self.p.completed_hook_reserved_work += h;
        self.p.completed_hook_boundary_words += n;
        self.p.completed_hook_boundary_polls += c + 3;
        match role {
            RP::Main { .. } => self.p.main_calls_completed += 1,
            RP::Adjoint { .. } => self.p.adjoint_calls_completed += 1,
            RP::Alternating => self.p.alternating_calls_completed += 1,
        }
        self.outer(E::AfterApply { role }, P::AfterApply, Some(role));
        if let RP::Adjoint { iteration } = role {
            for start in (0..n).step_by(256) {
                self.outer(
                    E::AdjointMaxChunk { iteration, start },
                    P::AdjointMaxChunk,
                    Some(role),
                );
                self.p.adjoint_max_words += (n - start).min(256);
            }
            for start in (0..n).step_by(256) {
                self.outer(
                    E::AdjointScoreChunk { iteration, start },
                    P::AdjointScoreChunk,
                    Some(role),
                );
                self.p.adjoint_score_words += (n - start).min(256);
            }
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
        } else {
            for start in (0..n).step_by(256) {
                self.outer(
                    E::WitnessMaxChunk { role, start },
                    P::WitnessMaxChunk,
                    Some(role),
                );
                self.p.witness_max_words += (n - start).min(256);
            }
            for start in (0..n).step_by(256) {
                self.outer(
                    E::WitnessSumChunk { role, start },
                    P::WitnessSumChunk,
                    Some(role),
                );
                self.p.witness_sum_words += (n - start).min(256);
            }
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
            if matches!(role, RP::Main { .. }) {
                self.p.main_iterations_completed += 1;
            }
        }
    }
    fn end(&mut self) {
        self.outer(E::Finalize, P::Finalize, None);
        self.outer(E::Commit, P::Commit, None);
    }
}
fn oracle(q: LuConditionQuoteV1, piv: Vec<u64>, roles: &[RP]) -> Oracle {
    let mut o = Oracle {
        q,
        p: Default::default(),
        cuts: Vec::new(),
        piv,
    };
    o.setup();
    for &r in roles {
        o.apply(r);
    }
    o.end();
    o
}
fn compare(f: &FactorHandleV1, a: &Handle, o: &Oracle, all: bool) {
    let l = limits(&o.q);
    let (r, t) = trace(f, a, l, None);
    let success = r.unwrap();
    let expected = o.cuts.iter().map(|c| c.event).collect::<Vec<_>>();
    assert_eq!(t, expected);
    assert_eq!(success.1.quote, o.q);
    assert_eq!(success.1.progress, o.p);
    let cuts: Vec<_> = if all {
        (0..expected.len()).collect()
    } else {
        expected
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                E::SourceChunk { col: 0, start: 256 }
                | E::BeforeAlloc
                | E::FillChunk { start: 256, .. }
                | E::Hook {
                    event: H::InputChunk { start: 256 },
                    ..
                }
                | E::Commit => Some(i),
                _ => None,
            })
            .collect()
    };
    for i in cuts {
        let c = &o.cuts[i];
        let (r, t) = trace(f, a, l, Some(i));
        assert_eq!(t, &expected[..=i]);
        let e = r.unwrap_err();
        let reason = match c.nested {
            None => Why::Cancelled,
            Some(LuConditionHookErrorV1::Boundary(_)) => Why::HookBoundary,
            Some(_) => Why::HookBody,
        };
        assert_eq!(
            (
                e.reason, e.code, e.phase, e.event, e.role, e.progress, e.hook
            ),
            (
                reason,
                "R_CANCELLED",
                c.phase,
                Some(c.event),
                c.role,
                c.p,
                c.nested
            )
        );
        if all {
            let (r, t) = trace(f, a, l, None);
            assert_eq!(r.unwrap(), success);
            assert_eq!(t, expected);
        }
    }
}
#[test]
fn c2_resource_public_all_cuts_n1_n4() {
    let a = n1();
    let f = lu(&a);
    let q = quote(&f, 1, 8);
    let o = oracle(q, vec![0], &[RP::Main { iteration: 1 }]);
    assert_eq!((o.p.outer_polls, o.cuts.len()), (12, 18));
    compare(&f, &a, &o, true);
    let (p, a) = n4();
    let f = lu(&a);
    let q = quote(&f, 4, 392);
    // Exact rational normalized inverse witness path: Uniform rho375/332,
    // adjoint selects basis0, rho585/83, second adjoint stationary score1;
    // alternating rho3955/1494 loses. Pivots 2,3,3,3 from independent C1 public factor.
    let ptr = p.array_f64_span().unwrap().as_ptr();
    let bits: Vec<_> = p
        .array_f64_span()
        .unwrap()
        .iter()
        .map(|x| x.to_bits())
        .collect();
    let o = oracle(
        q,
        vec![2, 3, 3, 3],
        &[
            RP::Main { iteration: 1 },
            RP::Adjoint { iteration: 1 },
            RP::Main { iteration: 2 },
            RP::Adjoint { iteration: 2 },
            RP::Alternating,
        ],
    );
    assert_eq!((o.p.outer_polls, o.cuts.len()), (39, 99));
    compare(&f, &a, &o, true);
    assert_eq!(p.array_f64_span().unwrap().as_ptr(), ptr);
    assert_eq!(
        p.array_f64_span()
            .unwrap()
            .iter()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>(),
        bits
    );
}
#[test]
fn c2_resource_public_large_genuine_second_chunks() {
    for n in [260usize, 261] {
        let mut a = vec![0.; n * n];
        for (i, col) in a.chunks_exact_mut(n).enumerate() {
            col[i] = 1.;
        }
        let a = Handle::dense_f64_nd(&[n as u64, n as u64], a).unwrap();
        let f = lu(&a);
        let q = quote(&f, n as u64, 8 * (n * n) as u64);
        // I: uniform witness, one adjoint stationary, alternating equal; actual 3 applications.
        let o = oracle(
            q,
            (0..n as u64).collect(),
            &[
                RP::Main { iteration: 1 },
                RP::Adjoint { iteration: 1 },
                RP::Alternating,
            ],
        );
        compare(&f, &a, &o, false);
    }
}
