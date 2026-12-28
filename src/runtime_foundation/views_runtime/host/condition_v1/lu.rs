//! Explicit LU-general one-norm heuristic using the existing Hager numerical bodies.
#![allow(clippy::result_large_err)]
use super::super::{
    decomposition_v1::{
        AggregateLimitsV1, AggregateTotalsV1, FactorHandleV1, ResourceKindV1, SelectionV1,
    },
    factor_native::BorrowReason,
    factor_v1::{DenseLuFactorV1, LuErrorV1, LuPhaseV1, LuSolveCountsV1},
};
use super::{
    ConditionDecisionV1, ConditionEvidenceV1, ConditionHookCoordsV1, ConditionMagnitudeV1,
    ConditionMethodV1, ConditionPhaseV1, ConditionPhaseV1 as Ph, ConditionReasonV1,
    ConditionReasonV1 as Why, ConditionRoleV1, ConditionRoleV1 as Role, ConditionStageV1,
    ConditionStopV1 as Stop, ConditionStopV1, ConditionWitnessV1 as Witness, ConditionWitnessV1,
    HARD, KINDS, ScaledMagnitudeV1, caps, magnitude, probe,
};
use crate::matrix::{
    factor_native::{NativeAffine, NormError, ReserveError, exact_reserve, normalize},
    factor_v1 as backend,
};
use backend::NormalizedLuDirectionV1 as BD;
use std::{
    cmp::Ordering,
    sync::atomic::{AtomicBool, Ordering as AtomicOrdering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuConditionMetricV1 {
    OrdinaryF64OneNormGeneral,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LuConditionEstimateV1 {
    pub method: ConditionMethodV1,
    pub metric: LuConditionMetricV1,
    pub evidence: ConditionEvidenceV1,
    pub selection: SelectionV1,
    pub source_digest: [u8; 32],
    pub factor_digest: [u8; 32],
    pub source_norm: ConditionMagnitudeV1,
    pub inverse_norm_estimate: ConditionMagnitudeV1,
    pub raw_condition_estimate: ConditionMagnitudeV1,
    pub condition_estimate: ConditionMagnitudeV1,
    pub reciprocal_condition_estimate: ConditionMagnitudeV1,
    pub clamped_to_unity: bool,
    pub best_witness: ConditionWitnessV1,
    pub best_main_iteration: Option<u64>, // 1-based, None for alternating
    pub main_stop: ConditionStopV1,
    pub main_iterations: u64,
    pub applications: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuConditionDirectionV1 {
    Inverse,
    TransposeInverse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuConditionHookChargeV1 {
    pub direction: LuConditionDirectionV1,
    pub n: u64,
    pub pivot_metadata: u64,
    pub swap_max: u64,
    pub history_math: u64,
    pub history_access: u64,
    pub upper_dot_math: u64,
    pub upper_dot_access: u64,
    pub upper_cell_math: u64,
    pub upper_cell_access: u64,
    pub index_setup: u64,
    pub body_poll: u64,
    pub finite_check: u64,
    pub boundary_poll: u64,
    pub metadata: u64,
    pub work: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuConditionQuoteV1 {
    pub method: ConditionMethodV1,
    pub selection: SelectionV1,
    pub n: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub pivot_bytes: u64,
    pub scratch_bytes: u64,
    pub metadata_bytes: u64,
    pub source_affine: u64,
    pub source_normalize: u64,
    pub source_norm: u64,
    pub source_column: u64,
    pub probe_fill: u64,
    pub sign_rewrite: u64,
    pub witness_norm: u64,
    pub adjoint_score: u64,
    pub outer_poll: u64,
    pub outer_metadata_work: u64,
    pub per_inverse_application: LuConditionHookChargeV1,
    pub per_transpose_application: LuConditionHookChargeV1,
    pub max_inverse_applications: u64,
    pub max_transpose_applications: u64,
    pub max_applications: u64,
    pub applications_work: u64,
    pub totals: AggregateTotalsV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuConditionTransposePhaseV1 {
    UpperTransposeRow,
    ReverseHistoryPivot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuConditionBoundaryPhaseV1 {
    Entry,
    Admission,
    Admitted,
    InputChunk,
    BeforeBody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuConditionHookEventV1 {
    Entry,
    Admitted,
    InputChunk {
        start: u64,
    },
    BeforeBody,
    InverseBody {
        phase: LuPhaseV1,
        coords: ConditionHookCoordsV1,
    },
    TransposeBody {
        phase: LuConditionTransposePhaseV1,
        coords: ConditionHookCoordsV1,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuConditionEventV1 {
    Entry,
    Admitted,
    SourceChunk {
        col: u64,
        start: u64,
    },
    BeforeAlloc,
    FillChunk {
        role: ConditionRoleV1,
        start: u64,
    },
    BeforeApply {
        role: ConditionRoleV1,
    },
    Hook {
        role: ConditionRoleV1,
        direction: LuConditionDirectionV1,
        event: LuConditionHookEventV1,
    },
    AfterApply {
        role: ConditionRoleV1,
    },
    WitnessMaxChunk {
        role: ConditionRoleV1,
        start: u64,
    },
    WitnessSumChunk {
        role: ConditionRoleV1,
        start: u64,
    },
    SignChunk {
        iteration: u64,
        start: u64,
    },
    AdjointMaxChunk {
        iteration: u64,
        start: u64,
    },
    AdjointScoreChunk {
        iteration: u64,
        start: u64,
    },
    Decision {
        role: ConditionRoleV1,
        decision: ConditionDecisionV1,
    },
    Finalize,
    Commit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LuConditionBoundaryProgressV1 {
    pub checked_words: u64,
    pub boundary_polls: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LuConditionTransposeCountsV1 {
    pub upper_products: u64,
    pub upper_adds: u64,
    pub upper_numerator_subtractions: u64,
    pub upper_divisions: u64,
    pub upper_rows_completed: u64,
    pub reverse_pivot_reads: u64,
    pub history_products: u64,
    pub history_subtractions: u64,
    pub reverse_row_swaps: u64,
    pub reverse_pivots_completed: u64,
    pub polls: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuConditionTransposeErrorV1 {
    pub code: &'static str,
    pub phase: LuConditionTransposePhaseV1,
    pub row: Option<u64>,
    pub pivot: Option<u64>,
    pub rhs_col: Option<u64>,
    pub term: Option<u64>,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub counts_prefix: LuConditionTransposeCountsV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuConditionBoundaryErrorV1 {
    pub direction: LuConditionDirectionV1,
    pub code: &'static str,
    pub phase: LuConditionBoundaryPhaseV1,
    pub word: Option<u64>,
    pub raw_word: Option<u64>,
    pub need: Option<u64>,
    pub cap: Option<u64>,
    pub progress: LuConditionBoundaryProgressV1,
}

#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuConditionHookErrorV1 {
    Boundary(LuConditionBoundaryErrorV1),
    InverseBody {
        error: LuErrorV1,
        progress: LuConditionBoundaryProgressV1,
    },
    TransposeBody {
        error: LuConditionTransposeErrorV1,
        progress: LuConditionBoundaryProgressV1,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LuConditionInverseCompletedV1 {
    pub calls: u64,
    pub reserved_work: u64,
    pub boundary_words: u64,
    pub boundary_polls: u64,
    pub body_counts: LuSolveCountsV1,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LuConditionTransposeCompletedV1 {
    pub calls: u64,
    pub reserved_work: u64,
    pub boundary_words: u64,
    pub boundary_polls: u64,
    pub body_counts: LuConditionTransposeCountsV1,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LuConditionProgressV1 {
    pub outer_polls: u64,
    pub source_affine_attempts: u64,
    pub source_affine_reads: u64,
    pub source_normalize_attempts: u64,
    pub source_normalized_words: u64,
    pub source_norm_add_attempts: u64,
    pub source_norm_adds: u64,
    pub source_columns_completed: u64,
    pub scratch_capacity_bytes: u64,
    pub fill_words_attempted: u64,
    pub fill_words_written: u64,
    pub fills_completed: u64,
    pub sign_words_attempted: u64,
    pub sign_words_written: u64,
    pub signs_completed: u64,
    pub witness_max_words: u64,
    pub witness_sum_words: u64,
    pub witnesses_completed: u64,
    pub adjoint_max_words: u64,
    pub adjoint_score_words: u64,
    pub adjoint_scores_completed: u64,
    pub witness_decisions: u64,
    pub stationary_decisions: u64,
    pub main_iterations_started: u64,
    pub main_iterations_completed: u64,
    pub hook_calls_started: u64,
    pub hook_calls_completed: u64,
    pub main_calls_completed: u64,
    pub adjoint_calls_completed: u64,
    pub alternating_calls_completed: u64,
    pub completed_hook_reserved_work: u64,
    pub completed_hook_boundary_words: u64,
    pub completed_hook_boundary_polls: u64,
    pub completed_inverse: LuConditionInverseCompletedV1,
    pub completed_transpose: LuConditionTransposeCompletedV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuConditionReceiptV1 {
    pub quote: LuConditionQuoteV1,
    pub progress: LuConditionProgressV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuConditionErrorV1 {
    pub code: &'static str,
    pub reason: ConditionReasonV1,
    pub stage: ConditionStageV1,
    pub phase: ConditionPhaseV1,
    pub event: Option<LuConditionEventV1>,
    pub method: ConditionMethodV1,
    pub selection: SelectionV1,
    pub resource: Option<ResourceKindV1>,
    pub need: Option<u64>,
    pub cap: Option<u64>,
    pub role: Option<ConditionRoleV1>,
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub index: Option<u64>,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub progress: LuConditionProgressV1,
    pub hook: Option<LuConditionHookErrorV1>,
}

type R<T> = Result<T, LuConditionErrorV1>;
use LuConditionDirectionV1 as D;
use LuConditionEstimateV1 as ConditionEstimateV1;
use LuConditionEventV1 as Ev;
use LuConditionReceiptV1 as ConditionReceiptV1;
struct Run {
    stage: ConditionStageV1,
    selection: SelectionV1,
    method: ConditionMethodV1,
    progress: LuConditionProgressV1,
}
impl Run {
    fn new(f: &FactorHandleV1, method: ConditionMethodV1, stage: ConditionStageV1) -> Self {
        Self {
            stage,
            selection: f.selection(),
            method,
            progress: Default::default(),
        }
    }
    fn err(&self, reason: Why, phase: Ph) -> LuConditionErrorV1 {
        LuConditionErrorV1 {
            code: reason.code(),
            reason,
            stage: self.stage,
            phase,
            event: None,
            method: self.method,
            selection: self.selection,
            resource: None,
            need: None,
            cap: None,
            role: None,
            row: None,
            col: None,
            index: None,
            operation: None,
            raw_word: None,
            progress: self.progress,
            hook: None,
        }
    }
    fn lane(
        &self,
        why: Why,
        event: Ev,
        i: u64,
        op: &'static str,
        raw: Option<u64>,
    ) -> LuConditionErrorV1 {
        let mut e = self.err(why, event.phase());
        e.event = Some(event);
        e.role = event.role();
        e.operation = Some(op);
        e.raw_word = raw;
        if let Ev::SourceChunk { col, .. } = event {
            e.row = Some(i);
            e.col = Some(col);
        } else {
            e.index = Some(i);
        }
        e
    }
    fn poll(&mut self, event: Ev, poll: &mut impl FnMut(Ev) -> bool) -> R<()> {
        self.progress.outer_polls += 1;
        if poll(event) {
            let mut e = self.err(Why::Cancelled, event.phase());
            e.event = Some(event);
            e.role = event.role();
            Err(e)
        } else {
            Ok(())
        }
    }
    fn resource(&self, why: Why, kind: ResourceKindV1, need: u64, cap: u64) -> LuConditionErrorV1 {
        let mut e = self.err(why, Ph::Admission);
        e.resource = Some(kind);
        e.need = Some(need);
        e.cap = Some(cap);
        e
    }
    fn hook_error(
        &self,
        error: backend::NormalizedLuColumnErrorV1,
        role: Option<Role>,
        event: Option<Ev>,
    ) -> LuConditionErrorV1 {
        use LuConditionHookErrorV1 as P;
        use backend::NormalizedLuColumnErrorV1 as B;
        let (reason, code, hook) = match error {
            B::Boundary(b) => (Why::HookBoundary, b.code, P::Boundary(map_boundary(b))),
            B::InverseBody { error, progress } => (
                Why::HookBody,
                error.code,
                P::InverseBody {
                    error,
                    progress: map_progress(progress),
                },
            ),
            B::TransposeBody { error, progress } => (
                Why::HookBody,
                error.code,
                P::TransposeBody {
                    error: map_transpose_error(error),
                    progress: map_progress(progress),
                },
            ),
        };
        let mut e = self.err(
            reason,
            if role.is_some() {
                Ph::Hook
            } else {
                Ph::Admission
            },
        );
        e.code = code;
        e.role = role;
        e.event = event;
        e.hook = Some(hook);
        e
    }
}
impl Ev {
    fn phase(self) -> Ph {
        match self {
            Ev::Entry => Ph::Entry,
            Ev::Admitted => Ph::Admitted,
            Ev::SourceChunk { .. } => Ph::SourceChunk,
            Ev::BeforeAlloc => Ph::BeforeAlloc,
            Ev::FillChunk { .. } => Ph::FillChunk,
            Ev::BeforeApply { .. } => Ph::BeforeApply,
            Ev::Hook { .. } => Ph::Hook,
            Ev::AfterApply { .. } => Ph::AfterApply,
            Ev::WitnessMaxChunk { .. } => Ph::WitnessMaxChunk,
            Ev::WitnessSumChunk { .. } => Ph::WitnessSumChunk,
            Ev::SignChunk { .. } => Ph::SignChunk,
            Ev::AdjointMaxChunk { .. } => Ph::AdjointMaxChunk,
            Ev::AdjointScoreChunk { .. } => Ph::AdjointScoreChunk,
            Ev::Decision { .. } => Ph::Decision,
            Ev::Finalize => Ph::Finalize,
            Ev::Commit => Ph::Commit,
        }
    }
    fn role(self) -> Option<Role> {
        match self {
            Ev::FillChunk { role, .. }
            | Ev::BeforeApply { role }
            | Ev::Hook { role, .. }
            | Ev::AfterApply { role }
            | Ev::WitnessMaxChunk { role, .. }
            | Ev::WitnessSumChunk { role, .. }
            | Ev::Decision { role, .. } => Some(role),
            Ev::SignChunk { iteration, .. }
            | Ev::AdjointMaxChunk { iteration, .. }
            | Ev::AdjointScoreChunk { iteration, .. } => Some(Role::Adjoint { iteration }),
            _ => None,
        }
    }
}
impl std::fmt::Display for LuConditionErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for LuConditionErrorV1 {}
fn map_direction(d: BD) -> D {
    match d {
        BD::Inverse => D::Inverse,
        BD::TransposeInverse => D::TransposeInverse,
    }
}
fn map_phase(p: backend::LuTransposePhaseV1) -> LuConditionTransposePhaseV1 {
    match p {
        backend::LuTransposePhaseV1::UpperTransposeRow => {
            LuConditionTransposePhaseV1::UpperTransposeRow
        }
        backend::LuTransposePhaseV1::ReverseHistoryPivot => {
            LuConditionTransposePhaseV1::ReverseHistoryPivot
        }
    }
}
fn map_progress(p: backend::NormalizedLuColumnProgressV1) -> LuConditionBoundaryProgressV1 {
    LuConditionBoundaryProgressV1 {
        checked_words: p.checked_words,
        boundary_polls: p.boundary_polls,
    }
}
fn map_boundary(b: backend::NormalizedLuBoundaryErrorV1) -> LuConditionBoundaryErrorV1 {
    use LuConditionBoundaryPhaseV1 as P;
    use backend::NormalizedLuBoundaryPhaseV1 as B;
    LuConditionBoundaryErrorV1 {
        direction: map_direction(b.direction),
        code: b.code,
        phase: match b.phase {
            B::Entry => P::Entry,
            B::Admission => P::Admission,
            B::Admitted => P::Admitted,
            B::InputChunk => P::InputChunk,
            B::BeforeBody => P::BeforeBody,
        },
        word: b.word,
        raw_word: b.raw_word,
        need: b.need,
        cap: b.cap,
        progress: map_progress(b.progress),
    }
}
fn map_coords(c: backend::Coords) -> ConditionHookCoordsV1 {
    ConditionHookCoordsV1 {
        physical_word: c.physical_word,
        row: c.row,
        col: c.col,
        pivot: c.pivot,
        rhs_col: c.rhs_col,
        term: c.term,
    }
}
fn map_event(e: backend::NormalizedLuColumnEventV1) -> LuConditionHookEventV1 {
    use LuConditionHookEventV1 as P;
    use backend::NormalizedLuColumnEventV1 as B;
    match e {
        B::Entry => P::Entry,
        B::Admitted => P::Admitted,
        B::InputChunk { start } => P::InputChunk { start },
        B::BeforeBody => P::BeforeBody,
        B::InverseBody { phase, coords } => P::InverseBody {
            phase,
            coords: map_coords(coords),
        },
        B::TransposeBody { phase, coords } => P::TransposeBody {
            phase: map_phase(phase),
            coords: map_coords(coords),
        },
    }
}
fn map_transpose_counts(t: backend::LuTransposeCountsV1) -> LuConditionTransposeCountsV1 {
    LuConditionTransposeCountsV1 {
        upper_products: t.upper_products,
        upper_adds: t.upper_adds,
        upper_numerator_subtractions: t.upper_numerator_subtractions,
        upper_divisions: t.upper_divisions,
        upper_rows_completed: t.upper_rows_completed,
        reverse_pivot_reads: t.reverse_pivot_reads,
        history_products: t.history_products,
        history_subtractions: t.history_subtractions,
        reverse_row_swaps: t.reverse_row_swaps,
        reverse_pivots_completed: t.reverse_pivots_completed,
        polls: t.polls,
    }
}
fn map_transpose_error(t: backend::LuTransposeErrorV1) -> LuConditionTransposeErrorV1 {
    LuConditionTransposeErrorV1 {
        code: t.code,
        phase: map_phase(t.phase),
        row: t.row,
        pivot: t.pivot,
        rhs_col: t.rhs_col,
        term: t.term,
        operation: t.operation,
        raw_word: t.raw_word,
        counts_prefix: map_transpose_counts(t.counts_prefix),
    }
}
fn map_charge(q: backend::NormalizedLuColumnQuoteV1) -> LuConditionHookChargeV1 {
    LuConditionHookChargeV1 {
        direction: map_direction(q.direction),
        n: q.n,
        pivot_metadata: q.pivot_metadata,
        swap_max: q.swap_max,
        history_math: q.history_math,
        history_access: q.history_access,
        upper_dot_math: q.upper_dot_math,
        upper_dot_access: q.upper_dot_access,
        upper_cell_math: q.upper_cell_math,
        upper_cell_access: q.upper_cell_access,
        index_setup: q.index_setup,
        body_poll: q.body_poll,
        finite_check: q.finite_check,
        boundary_poll: q.boundary_poll,
        metadata: q.metadata,
        work: q.work,
    }
}
fn admit(c: &Run, why: Why, need: [u64; 4], cap: [u64; 4]) -> R<()> {
    for i in 0..4 {
        if need[i] > cap[i] {
            return Err(c.resource(why, KINDS[i], need[i], cap[i]));
        }
    }
    Ok(())
}
fn needs(q: &LuConditionQuoteV1) -> [u64; 4] {
    [
        q.totals.resident_bytes,
        q.totals.work,
        q.totals.payload_bytes,
        q.totals.response_bytes,
    ]
}
fn price<'a>(
    c: &Run,
    f: &'a FactorHandleV1,
) -> R<(LuConditionQuoteV1, &'a DenseLuFactorV1, NativeAffine<'a>)> {
    let err = |r| c.err(r, Ph::Admission);
    let f = f.as_lu().ok_or_else(|| err(Why::Unsupported))?;
    let (a, d, actual_capacities) = f.condition_source().map_err(|e| {
        err(match e {
            BorrowReason::Type => Why::Identity,
            BorrowReason::Layout => Why::Layout,
            BorrowReason::Shape => Why::Shape,
            BorrowReason::ResourceOverflow => Why::ResourceOverflow,
        })
    })?;
    let n = u64::try_from(a.rows).map_err(|_| err(Why::ResourceOverflow))?;
    let overflow = || err(Why::ResourceOverflow);
    let square = n.checked_mul(n).ok_or_else(overflow)?;
    if n == 0 || square > 100000 {
        return Err(err(Why::Shape));
    }
    let owner = u64::try_from(a.owner.len())
        .ok()
        .and_then(|v| v.checked_mul(8))
        .ok_or_else(overflow)?;
    if d != f.source_descriptor()
        || d.backing_bytes != owner
        || f.shape() != [n, n]
        || !f.scale().is_finite()
        || f.scale() <= 0.0
    {
        return Err(err(Why::Identity));
    }
    let qi = f
        .normalized_lu_column_price(BD::Inverse)
        .map_err(|b| c.hook_error(b.into(), None, None))?;
    let qt = f
        .normalized_lu_column_price(BD::TransposeInverse)
        .map_err(|b| c.hook_error(b.into(), None, None))?;
    let packed = square.checked_mul(8).ok_or_else(overflow)?;
    let pivots = n.checked_mul(8).ok_or_else(overflow)?;
    if qi.n != n
        || qt.n != n
        || qi.direction != BD::Inverse
        || qt.direction != BD::TransposeInverse
        || actual_capacities != (packed, pivots)
    {
        return Err(err(Why::Identity));
    }
    // n <=316: each individual group below is bounded by n^2 * 72 < 7.2M.
    let scratch = 8 * n;
    let resident = owner
        .checked_add(packed)
        .and_then(|v| v.checked_add(pivots))
        .and_then(|v| v.checked_add(scratch))
        .ok_or_else(overflow)?;
    let payload = resident.checked_add(4096).ok_or_else(overflow)?;
    let chunks = n.div_ceil(256);
    let outer = 35 + n * chunks + 30 * chunks;
    let applications = qi
        .work
        .checked_mul(6)
        .and_then(|v| qt.work.checked_mul(4).and_then(|w| v.checked_add(w)))
        .ok_or_else(overflow)?;
    let work = (17 * square + 188 * n + 4096 + outer)
        .checked_add(applications)
        .ok_or_else(overflow)?;
    let quote = LuConditionQuoteV1 {
        method: c.method,
        selection: c.selection,
        n,
        source_retained_full_bytes: owner,
        packed_bytes: packed,
        pivot_bytes: pivots,
        scratch_bytes: scratch,
        metadata_bytes: 4096,
        source_affine: 8 * square,
        source_normalize: 5 * square,
        source_norm: 4 * square,
        source_column: 4 * n,
        probe_fill: 48 * n,
        sign_rewrite: 16 * n,
        witness_norm: 72 * n,
        adjoint_score: 48 * n,
        outer_poll: outer,
        outer_metadata_work: 4096,
        per_inverse_application: map_charge(qi),
        per_transpose_application: map_charge(qt),
        max_inverse_applications: 6,
        max_transpose_applications: 4,
        max_applications: 10,
        applications_work: applications,
        totals: AggregateTotalsV1 {
            resident_bytes: resident,
            work,
            payload_bytes: payload,
            response_bytes: 0,
        },
    };
    Ok((quote, f, a))
}
pub fn condition_quote(
    factor: &FactorHandleV1,
    method: ConditionMethodV1,
) -> R<LuConditionQuoteV1> {
    let c = Run::new(factor, method, ConditionStageV1::Quote);
    let (q, _, _) = price(&c, factor)?;
    admit(&c, Why::ResourceLimit, needs(&q), HARD)?;
    Ok(q)
}
fn merge_inverse(a: &mut LuSolveCountsV1, b: &LuSolveCountsV1) -> Option<()> {
    a.full_rhs_scan_words = a.full_rhs_scan_words.checked_add(b.full_rhs_scan_words)?;
    a.rhs_normalization_attempts = a
        .rhs_normalization_attempts
        .checked_add(b.rhs_normalization_attempts)?;
    a.normalized_rhs_words = a.normalized_rhs_words.checked_add(b.normalized_rhs_words)?;
    a.forward_pivots_completed = a
        .forward_pivots_completed
        .checked_add(b.forward_pivots_completed)?;
    a.forward_row_swaps = a.forward_row_swaps.checked_add(b.forward_row_swaps)?;
    a.forward_products = a.forward_products.checked_add(b.forward_products)?;
    a.forward_subtractions = a.forward_subtractions.checked_add(b.forward_subtractions)?;
    a.back_products = a.back_products.checked_add(b.back_products)?;
    a.back_adds = a.back_adds.checked_add(b.back_adds)?;
    a.back_numerator_subtractions = a
        .back_numerator_subtractions
        .checked_add(b.back_numerator_subtractions)?;
    a.back_divisions = a.back_divisions.checked_add(b.back_divisions)?;
    a.back_rows_completed = a.back_rows_completed.checked_add(b.back_rows_completed)?;
    a.affine_reads = a.affine_reads.checked_add(b.affine_reads)?;
    a.polls = a.polls.checked_add(b.polls)?;
    a.output_capacity_bytes = a
        .output_capacity_bytes
        .checked_add(b.output_capacity_bytes)?;
    a.output_adopt_finite_scan = a
        .output_adopt_finite_scan
        .checked_add(b.output_adopt_finite_scan)?;
    a.output_adoptions = a.output_adoptions.checked_add(b.output_adoptions)?;
    Some(())
}
fn merge_transpose(
    a: &mut LuConditionTransposeCountsV1,
    b: &LuConditionTransposeCountsV1,
) -> Option<()> {
    a.upper_products = a.upper_products.checked_add(b.upper_products)?;
    a.upper_adds = a.upper_adds.checked_add(b.upper_adds)?;
    a.upper_numerator_subtractions = a
        .upper_numerator_subtractions
        .checked_add(b.upper_numerator_subtractions)?;
    a.upper_divisions = a.upper_divisions.checked_add(b.upper_divisions)?;
    a.upper_rows_completed = a.upper_rows_completed.checked_add(b.upper_rows_completed)?;
    a.reverse_pivot_reads = a.reverse_pivot_reads.checked_add(b.reverse_pivot_reads)?;
    a.history_products = a.history_products.checked_add(b.history_products)?;
    a.history_subtractions = a.history_subtractions.checked_add(b.history_subtractions)?;
    a.reverse_row_swaps = a.reverse_row_swaps.checked_add(b.reverse_row_swaps)?;
    a.reverse_pivots_completed = a
        .reverse_pivots_completed
        .checked_add(b.reverse_pivots_completed)?;
    a.polls = a.polls.checked_add(b.polls)?;
    Some(())
}
fn inverse_counts_ok(b: &LuSolveCountsV1, n: u64, t: u64) -> bool {
    *b == LuSolveCountsV1 {
        forward_pivots_completed: n,
        forward_row_swaps: b.forward_row_swaps,
        forward_products: t,
        forward_subtractions: t,
        back_products: t,
        back_adds: t,
        back_numerator_subtractions: n,
        back_divisions: n,
        back_rows_completed: n,
        polls: 2 * n,
        ..Default::default()
    } && b.forward_row_swaps < n
}
fn transpose_counts_ok(b: &LuConditionTransposeCountsV1, n: u64, t: u64) -> bool {
    *b == LuConditionTransposeCountsV1 {
        upper_products: t,
        upper_adds: t,
        upper_numerator_subtractions: n,
        upper_divisions: n,
        upper_rows_completed: n,
        reverse_pivot_reads: n,
        history_products: t,
        history_subtractions: t,
        reverse_row_swaps: b.reverse_row_swaps,
        reverse_pivots_completed: n,
        polls: 2 * n,
    } && b.reverse_row_swaps < n
}
// Before any complete state is changed, validate and stage only one direction group.
fn merge_complete(
    p: &mut LuConditionProgressV1,
    q: &LuConditionQuoteV1,
    role: Role,
    direction: D,
    receipt: backend::NormalizedLuColumnReceiptV1,
) -> Option<()> {
    let (charge, limit) = match direction {
        D::Inverse => (&q.per_inverse_application, q.max_inverse_applications),
        D::TransposeInverse => (&q.per_transpose_application, q.max_transpose_applications),
    };
    let n = q.n;
    let t = n.checked_mul(n.checked_sub(1)?)? / 2;
    if map_direction(receipt.direction) != direction
        || charge.direction != direction
        || receipt.reserved_work != charge.work
        || receipt.progress.checked_words != n
        || receipt.progress.boundary_polls != n.div_ceil(256) + 3
    {
        return None;
    }
    let total_calls = p.hook_calls_completed.checked_add(1)?;
    let total_work = p
        .completed_hook_reserved_work
        .checked_add(receipt.reserved_work)?;
    let total_words = p
        .completed_hook_boundary_words
        .checked_add(receipt.progress.checked_words)?;
    let total_polls = p
        .completed_hook_boundary_polls
        .checked_add(receipt.progress.boundary_polls)?;
    if total_calls > q.max_applications || total_work > q.applications_work {
        return None;
    }
    let (main, adjoint, alternating) = match role {
        Role::Main { .. } => (
            p.main_calls_completed.checked_add(1)?,
            p.adjoint_calls_completed,
            p.alternating_calls_completed,
        ),
        Role::Adjoint { .. } => (
            p.main_calls_completed,
            p.adjoint_calls_completed.checked_add(1)?,
            p.alternating_calls_completed,
        ),
        Role::Alternating => (
            p.main_calls_completed,
            p.adjoint_calls_completed,
            p.alternating_calls_completed.checked_add(1)?,
        ),
    };
    if main > 5 || adjoint > 4 || alternating > 1 {
        return None;
    }
    // Verify existing complete-state balances and actual current direction.
    let inv = p.completed_inverse.calls;
    let trans = p.completed_transpose.calls;
    if inv.checked_add(trans)? != p.hook_calls_completed
        || p.completed_inverse
            .reserved_work
            .checked_add(p.completed_transpose.reserved_work)?
            != p.completed_hook_reserved_work
        || p.completed_inverse
            .boundary_words
            .checked_add(p.completed_transpose.boundary_words)?
            != p.completed_hook_boundary_words
        || p.completed_inverse
            .boundary_polls
            .checked_add(p.completed_transpose.boundary_polls)?
            != p.completed_hook_boundary_polls
        || p.main_calls_completed
            .checked_add(p.alternating_calls_completed)?
            != inv
        || p.adjoint_calls_completed != trans
    {
        return None;
    }
    match (direction, receipt.body_counts) {
        (D::Inverse, backend::NormalizedLuBodyCountsV1::Inverse(b)) => {
            if !inverse_counts_ok(&b, n, t) {
                return None;
            }
            let mut next = p.completed_inverse;
            next.calls = next.calls.checked_add(1)?;
            next.reserved_work = next.reserved_work.checked_add(receipt.reserved_work)?;
            next.boundary_words = next
                .boundary_words
                .checked_add(receipt.progress.checked_words)?;
            next.boundary_polls = next
                .boundary_polls
                .checked_add(receipt.progress.boundary_polls)?;
            if next.calls > limit
                || next.reserved_work > limit.checked_mul(charge.work)?
                || next.calls != main.checked_add(alternating)?
                || trans != adjoint
            {
                return None;
            }
            merge_inverse(&mut next.body_counts, &b)?;
            p.completed_inverse = next;
        }
        (D::TransposeInverse, backend::NormalizedLuBodyCountsV1::TransposeInverse(b)) => {
            let b = map_transpose_counts(b);
            if !transpose_counts_ok(&b, n, t) {
                return None;
            }
            let mut next = p.completed_transpose;
            next.calls = next.calls.checked_add(1)?;
            next.reserved_work = next.reserved_work.checked_add(receipt.reserved_work)?;
            next.boundary_words = next
                .boundary_words
                .checked_add(receipt.progress.checked_words)?;
            next.boundary_polls = next
                .boundary_polls
                .checked_add(receipt.progress.boundary_polls)?;
            if next.calls > limit
                || next.reserved_work > limit.checked_mul(charge.work)?
                || next.calls != adjoint
                || inv != main.checked_add(alternating)?
            {
                return None;
            }
            merge_transpose(&mut next.body_counts, &b)?;
            p.completed_transpose = next;
        }
        _ => return None,
    }
    p.hook_calls_completed = total_calls;
    p.completed_hook_reserved_work = total_work;
    p.completed_hook_boundary_words = total_words;
    p.completed_hook_boundary_polls = total_polls;
    p.main_calls_completed = main;
    p.adjoint_calls_completed = adjoint;
    p.alternating_calls_completed = alternating;
    Some(())
}
fn hook(
    c: &mut Run,
    f: &DenseLuFactorV1,
    q: &LuConditionQuoteV1,
    x: &mut [f64],
    role: Role,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<()> {
    c.poll(Ev::BeforeApply { role }, poll)?;
    c.progress.hook_calls_started += 1;
    let (direction, bd, charge, limit, completed, role_admitted) = match role {
        Role::Main { .. } => (
            D::Inverse,
            BD::Inverse,
            &q.per_inverse_application,
            q.max_inverse_applications,
            c.progress.completed_inverse.calls,
            c.progress.main_calls_completed < 5,
        ),
        Role::Alternating => (
            D::Inverse,
            BD::Inverse,
            &q.per_inverse_application,
            q.max_inverse_applications,
            c.progress.completed_inverse.calls,
            c.progress.alternating_calls_completed < 1,
        ),
        Role::Adjoint { .. } => (
            D::TransposeInverse,
            BD::TransposeInverse,
            &q.per_transpose_application,
            q.max_transpose_applications,
            c.progress.completed_transpose.calls,
            c.progress.adjoint_calls_completed < 4,
        ),
    };
    if !role_admitted
        || completed >= limit
        || c.progress.hook_calls_completed >= q.max_applications
        || charge.direction != direction
    {
        return Err(c.err(Why::Invariant, Ph::Hook));
    }
    let mut last = None;
    let receipt = f
        .apply_normalized_lu_column(bd, x, charge.work, &mut |e| {
            let event = Ev::Hook {
                role,
                direction,
                event: map_event(e),
            };
            last = Some(event);
            poll(event)
        })
        .map_err(|e| c.hook_error(e, Some(role), last))?;
    merge_complete(&mut c.progress, q, role, direction, receipt)
        .ok_or_else(|| c.err(Why::Invariant, Ph::Hook))?;
    c.poll(Ev::AfterApply { role }, poll)
}
// The six shared condition bodies are the same macros used by the legacy SPD
// entry. Names below are observers and typed wrap/delegate hooks, not numerical copies.
fn source_norm(
    c: &mut Run,
    a: &NativeAffine<'_>,
    scale: f64,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<ScaledMagnitudeV1> {
    super::condition_source_norm_body!(c, a, scale, poll)
}
fn fill(
    c: &mut Run,
    x: &mut Vec<f64>,
    n: usize,
    w: Witness,
    role: Role,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<f64> {
    super::condition_fill_body!(c, x, n, w, role, poll, i, x[i],)
}
fn signs(c: &mut Run, x: &mut [f64], iteration: u64, poll: &mut impl FnMut(Ev) -> bool) -> R<()> {
    super::condition_signs_body!(c, x, iteration, poll)
}
fn rho(
    c: &mut Run,
    x: &[f64],
    den: f64,
    role: Role,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<ScaledMagnitudeV1> {
    super::condition_rho_body!(c, x, den, role, poll)
}
fn score(
    c: &mut Run,
    x: &[f64],
    w: Witness,
    iteration: u64,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<(u64, f64)> {
    super::condition_score_body!(c, x, w, iteration, poll)
}
pub fn estimate(
    factor: &FactorHandleV1,
    method: ConditionMethodV1,
    limits: AggregateLimitsV1,
    cancel: &AtomicBool,
) -> R<(LuConditionEstimateV1, LuConditionReceiptV1)> {
    estimate_with_probe(factor, method, limits, &mut |_| {
        cancel.load(AtomicOrdering::Acquire)
    })
}
pub(super) fn estimate_with_probe(
    factor: &FactorHandleV1,
    method: ConditionMethodV1,
    limits: AggregateLimitsV1,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<(LuConditionEstimateV1, LuConditionReceiptV1)> {
    super::condition_estimate_body!(
        factor,
        method,
        limits,
        poll,
        seen,
        iteration,
        seen[iteration as usize - 1],
        LuConditionMetricV1::OrdinaryF64OneNormGeneral,
    )
}

// Logical role envelope, not hardware stack/RSS. Distinct price, nested,
// merge, success and error states; never allocate diagnostic metadata.
use std::mem::size_of;
const ACTIVE_ROLES: usize = size_of::<Run>()
    + size_of::<LuConditionQuoteV1>()
    + size_of::<NativeAffine<'static>>()
    + size_of::<super::super::array_value::DenseArrayDescriptorV1>()
    + size_of::<Vec<f64>>()
    + size_of::<[Option<u64>; 5]>()
    + size_of::<Option<(ScaledMagnitudeV1, Witness, Option<u64>)>>()
    + size_of::<Option<ScaledMagnitudeV1>>()
    + 2 * size_of::<Option<Ev>>()
    + 256;
const _: () = assert!(ACTIVE_ROLES <= 2048);
const _: () = assert!(ACTIVE_ROLES + 2048 <= 4096);
const _: () = assert!(
    ACTIVE_ROLES + size_of::<LuConditionEstimateV1>() + size_of::<LuConditionReceiptV1>() <= 4096
);
const _: () = assert!(
    ACTIVE_ROLES
        + size_of::<LuConditionErrorV1>()
        + size_of::<backend::NormalizedLuColumnErrorV1>()
        <= 4096
);
const MERGE_GROUP: usize =
    if size_of::<LuConditionInverseCompletedV1>() >= size_of::<LuConditionTransposeCompletedV1>() {
        size_of::<LuConditionInverseCompletedV1>()
    } else {
        size_of::<LuConditionTransposeCompletedV1>()
    };
const _: () = assert!(
    ACTIVE_ROLES
        + size_of::<backend::NormalizedLuColumnReceiptV1>()
        + MERGE_GROUP
        + size_of::<LuSolveCountsV1>()
        + size_of::<backend::LuTransposeCountsV1>()
        + 128
        <= 4096
);
const PRICE_ROLES: usize = size_of::<Run>()
    + 2 * size_of::<backend::NormalizedLuColumnQuoteV1>()
    + size_of::<LuConditionQuoteV1>()
    + size_of::<NativeAffine<'static>>()
    + size_of::<super::super::array_value::DenseArrayDescriptorV1>()
    + 256;
const _: () = assert!(
    PRICE_ROLES
        + size_of::<LuConditionErrorV1>()
        + size_of::<backend::NormalizedLuBoundaryErrorV1>()
        <= 4096
);

#[cfg(test)]
mod resource_regression_tests;
