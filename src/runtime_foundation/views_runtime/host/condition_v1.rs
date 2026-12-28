//! Explicit heuristic SPD one-norm condition estimate; not a certificate.
#![allow(clippy::result_large_err)]
use super::{
    chol_v1::{CholCountsV1, CholErrorV1, CholPhaseV1, DenseCholeskyFactorV1},
    decomposition_v1::{
        AggregateLimitsV1, AggregateTotalsV1, FactorHandleV1, ResourceKindV1, SelectionV1,
    },
    factor_native::BorrowReason,
};
use crate::matrix::{
    chol_v1 as backend,
    factor_native::{NativeAffine, NormError, ReserveError, exact_reserve, normalize},
    factor_v1::{MAX_PAYLOAD, MAX_RESIDENT, MAX_RESPONSE, MAX_WORK},
};
use std::{
    cmp::Ordering,
    sync::atomic::{AtomicBool, Ordering as AtomicOrdering},
};
mod magnitude;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionMethodV1 {
    HagerSignBasis5AlternatingOneNorm,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionMetricV1 {
    OrdinaryF64OneNormSpd,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionEvidenceV1 {
    HeuristicNotCertificate,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionWitnessV1 {
    Uniform,
    Basis { index: u64 },
    Alternating,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionStopV1 {
    Scalar,
    NoIncrease,
    Limit,
    Stationary,
    Cycle,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaledMagnitudeV1 {
    pub mantissa: f64,
    pub exponent2: i32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConditionMagnitudeV1 {
    pub scaled: ScaledMagnitudeV1,
    pub finite_f64: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConditionEstimateV1 {
    pub method: ConditionMethodV1,
    pub metric: ConditionMetricV1,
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
pub struct ConditionHookChargeV1 {
    pub n: u64,
    pub dot_arithmetic: u64,
    pub packed_term_cursor: u64,
    pub x_term_address: u64,
    pub packed_row_setup: u64,
    pub row_arithmetic: u64,
    pub x_row_address: u64,
    pub body_poll: u64,
    pub finite_check: u64,
    pub boundary_poll: u64,
    pub metadata: u64,
    pub work: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionQuoteV1 {
    pub method: ConditionMethodV1,
    pub selection: SelectionV1,
    pub n: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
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
    pub per_application: ConditionHookChargeV1,
    pub max_applications: u64,
    pub applications_work: u64,
    pub totals: AggregateTotalsV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionRoleV1 {
    Main { iteration: u64 },
    Adjoint { iteration: u64 },
    Alternating,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionDecisionV1 {
    Witness,
    Stationary,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionPhaseV1 {
    Entry,
    Admission,
    Admitted,
    SourceChunk,
    BeforeAlloc,
    FillChunk,
    BeforeApply,
    Hook,
    AfterApply,
    WitnessMaxChunk,
    WitnessSumChunk,
    SignChunk,
    AdjointMaxChunk,
    AdjointScoreChunk,
    Decision,
    Finalize,
    Commit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionHookBoundaryPhaseV1 {
    Entry,
    Admission,
    InputChunk,
    BeforeBody,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionHookCoordsV1 {
    pub physical_word: Option<u64>,
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub pivot: Option<u64>,
    pub rhs_col: Option<u64>,
    pub term: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionHookEventV1 {
    Entry,
    InputChunk {
        start: u64,
    },
    BeforeBody,
    Body {
        phase: CholPhaseV1,
        coords: ConditionHookCoordsV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionEventV1 {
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
        event: ConditionHookEventV1,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionHookProgressV1 {
    pub checked_words: u32,
    pub boundary_polls: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ConditionProgressV1 {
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
    pub completed_hook_body_counts: CholCountsV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionReceiptV1 {
    pub quote: ConditionQuoteV1,
    pub progress: ConditionProgressV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionStageV1 {
    Quote,
    Estimate,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionReasonV1 {
    Cancelled,
    Unsupported,
    Identity,
    Shape,
    Layout,
    ResourceOverflow,
    LimitCapability,
    ResourceLimit,
    Allocation,
    Capacity,
    SourceNonFinite,
    SourceErasure,
    SourceNorm,
    ProbeNonFinite,
    WitnessZero,
    WitnessNonFinite,
    AdjointZero,
    AdjointNonFinite,
    MagnitudeRange,
    InconsistentEstimate,
    HookBoundary,
    HookBody,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionHookBoundaryErrorV1 {
    pub code: &'static str,
    pub phase: ConditionHookBoundaryPhaseV1,
    pub word: Option<u64>,
    pub raw_word: Option<u64>,
    pub need: Option<u64>,
    pub cap: Option<u64>,
    pub progress: ConditionHookProgressV1,
}
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionHookErrorV1 {
    Boundary(ConditionHookBoundaryErrorV1),
    Body {
        error: CholErrorV1,
        progress: ConditionHookProgressV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConditionErrorV1 {
    pub code: &'static str,
    pub reason: ConditionReasonV1,
    pub stage: ConditionStageV1,
    pub phase: ConditionPhaseV1,
    pub event: Option<ConditionEventV1>,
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
    pub progress: ConditionProgressV1,
    pub hook: Option<ConditionHookErrorV1>,
}

type R<T> = Result<T, ConditionErrorV1>;
use ConditionEventV1 as Ev;
use ConditionPhaseV1 as Ph;
use ConditionReasonV1 as Why;
use ConditionRoleV1 as Role;
use ConditionStopV1 as Stop;
use ConditionWitnessV1 as Witness;

struct Run {
    stage: ConditionStageV1,
    selection: SelectionV1,
    method: ConditionMethodV1,
    progress: ConditionProgressV1,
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
    fn err(&self, reason: Why, phase: Ph) -> ConditionErrorV1 {
        ConditionErrorV1 {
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
    ) -> ConditionErrorV1 {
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
    fn resource(&self, why: Why, kind: ResourceKindV1, need: u64, cap: u64) -> ConditionErrorV1 {
        let mut e = self.err(why, Ph::Admission);
        e.resource = Some(kind);
        e.need = Some(need);
        e.cap = Some(cap);
        e
    }
    fn hook_error(
        &self,
        error: backend::NormalizedColumnErrorV1,
        role: Option<Role>,
        event: Option<Ev>,
    ) -> ConditionErrorV1 {
        let (why, code, hook) = match error {
            backend::NormalizedColumnErrorV1::Boundary(b) => (
                Why::HookBoundary,
                b.code,
                ConditionHookErrorV1::Boundary(map_boundary(b)),
            ),
            backend::NormalizedColumnErrorV1::Body { error, progress } => (
                Why::HookBody,
                error.code,
                ConditionHookErrorV1::Body {
                    error,
                    progress: map_progress(progress),
                },
            ),
        };
        let mut e = self.err(
            why,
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
impl Why {
    fn code(self) -> &'static str {
        match self {
            Why::Cancelled => "R_CANCELLED",
            Why::Unsupported => "R_A04_CONDITION_UNSUPPORTED",
            Why::Identity => "R_A04_CONDITION_IDENTITY",
            Why::Shape => "R_A04_CONDITION_SHAPE",
            Why::Layout => "R_A04_CONDITION_LAYOUT",
            Why::ResourceOverflow => "R_A04_CONDITION_RESOURCE_OVERFLOW",
            Why::LimitCapability => "R_A04_CONDITION_LIMIT_CAPABILITY",
            Why::ResourceLimit => "R_A04_CONDITION_RESOURCE_LIMIT",
            Why::Allocation => "R_A04_CONDITION_ALLOCATION",
            Why::Capacity => "R_A04_CONDITION_CAPACITY",
            Why::SourceNonFinite => "R_A04_CONDITION_SOURCE_NONFINITE",
            Why::SourceErasure => "R_A04_CONDITION_SOURCE_ERASURE",
            Why::SourceNorm => "R_A04_CONDITION_SOURCE_NORM",
            Why::ProbeNonFinite => "R_A04_CONDITION_PROBE_NONFINITE",
            Why::WitnessZero => "R_A04_CONDITION_WITNESS_ZERO",
            Why::WitnessNonFinite => "R_A04_CONDITION_WITNESS_NONFINITE",
            Why::AdjointZero => "R_A04_CONDITION_ADJOINT_ZERO",
            Why::AdjointNonFinite => "R_A04_CONDITION_ADJOINT_NONFINITE",
            Why::MagnitudeRange => "R_A04_CONDITION_MAGNITUDE_RANGE",
            Why::InconsistentEstimate => "R_A04_CONDITION_INCONSISTENT_ESTIMATE",
            Why::HookBoundary => "R_A04_CONDITION_HOOK_BOUNDARY",
            Why::HookBody => "R_A04_CONDITION_HOOK_BODY",
            Why::Invariant => "R_A04_CONDITION_INVARIANT",
        }
    }
}
impl std::fmt::Display for ConditionErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for ConditionErrorV1 {}
fn map_progress(p: backend::NormalizedColumnProgressV1) -> ConditionHookProgressV1 {
    ConditionHookProgressV1 {
        checked_words: p.checked_words,
        boundary_polls: p.boundary_polls,
    }
}
fn map_boundary(b: backend::NormalizedColumnBoundaryErrorV1) -> ConditionHookBoundaryErrorV1 {
    use ConditionHookBoundaryPhaseV1 as P;
    use backend::NormalizedColumnBoundaryPhaseV1 as B;
    ConditionHookBoundaryErrorV1 {
        code: b.code,
        phase: match b.phase {
            B::Entry => P::Entry,
            B::Admission => P::Admission,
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
fn map_event(e: backend::NormalizedColumnEventV1) -> ConditionHookEventV1 {
    use ConditionHookEventV1 as P;
    use backend::NormalizedColumnEventV1 as B;
    match e {
        B::Entry => P::Entry,
        B::InputChunk { start } => P::InputChunk { start },
        B::BeforeBody => P::BeforeBody,
        B::Body { phase, coords: c } => P::Body {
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
fn caps(l: AggregateLimitsV1) -> [u64; 4] {
    [l.resident_bytes, l.work, l.payload_bytes, l.response_bytes]
}
const HARD: [u64; 4] = [MAX_RESIDENT, MAX_WORK, MAX_PAYLOAD, MAX_RESPONSE];
const KINDS: [ResourceKindV1; 4] = [
    ResourceKindV1::Resident,
    ResourceKindV1::Work,
    ResourceKindV1::Payload,
    ResourceKindV1::Response,
];
fn admit(c: &Run, why: Why, need: [u64; 4], cap: [u64; 4]) -> R<()> {
    for i in 0..4 {
        if need[i] > cap[i] {
            return Err(c.resource(why, KINDS[i], need[i], cap[i]));
        }
    }
    Ok(())
}
fn needs(q: &ConditionQuoteV1) -> [u64; 4] {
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
) -> R<(
    ConditionQuoteV1,
    &'a DenseCholeskyFactorV1,
    NativeAffine<'a>,
)> {
    let err = |r| c.err(r, Ph::Admission);
    let f = f.as_cholesky().ok_or_else(|| err(Why::Unsupported))?;
    let (a, d, actual_packed) = f.condition_source().map_err(|e| {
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
    let q = f
        .normalized_column_price()
        .map_err(|b| c.hook_error(b.into(), None, None))?;
    let packed = n
        .checked_add(1)
        .and_then(|v| n.checked_mul(v))
        .and_then(|v| (v / 2).checked_mul(8))
        .ok_or_else(overflow)?;
    if q.n != n || packed != actual_packed {
        return Err(err(Why::Identity));
    }
    // n <=316: each individual group below is bounded by n^2 * 72 < 7.2M.
    let scratch = 8 * n;
    let resident = owner
        .checked_add(packed)
        .and_then(|v| v.checked_add(scratch))
        .ok_or_else(overflow)?;
    let payload = resident.checked_add(4096).ok_or_else(overflow)?;
    let chunks = n.div_ceil(256);
    let outer = 35 + n * chunks + 30 * chunks;
    let applications = q.work.checked_mul(10).ok_or_else(overflow)?;
    let work = (17 * square + 188 * n + 4096 + outer)
        .checked_add(applications)
        .ok_or_else(overflow)?;
    let quote = ConditionQuoteV1 {
        method: c.method,
        selection: c.selection,
        n,
        source_retained_full_bytes: owner,
        packed_bytes: packed,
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
        per_application: ConditionHookChargeV1 {
            n: q.n,
            dot_arithmetic: q.dot_arithmetic,
            packed_term_cursor: q.packed_term_cursor,
            x_term_address: q.x_term_address,
            packed_row_setup: q.packed_row_setup,
            row_arithmetic: q.row_arithmetic,
            x_row_address: q.x_row_address,
            body_poll: q.body_poll,
            finite_check: q.finite_check,
            boundary_poll: q.boundary_poll,
            metadata: q.metadata,
            work: q.work,
        },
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
pub fn condition_quote(factor: &FactorHandleV1, method: ConditionMethodV1) -> R<ConditionQuoteV1> {
    let c = Run::new(factor, method, ConditionStageV1::Quote);
    let (q, _, _) = price(&c, factor)?;
    admit(&c, Why::ResourceLimit, needs(&q), HARD)?;
    Ok(q)
}
fn merge_counts(a: &mut CholCountsV1, b: &CholCountsV1) -> Option<()> {
    macro_rules! add {($($f:ident),*)=>{$(a.$f=a.$f.checked_add(b.$f)?;)*}}
    add!(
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
    a.arithmetic.normalize_divide = a
        .arithmetic
        .normalize_divide
        .checked_add(b.arithmetic.normalize_divide)?;
    a.arithmetic.dot_product = a
        .arithmetic
        .dot_product
        .checked_add(b.arithmetic.dot_product)?;
    a.arithmetic.dot_add = a.arithmetic.dot_add.checked_add(b.arithmetic.dot_add)?;
    a.arithmetic.cell_subtract = a
        .arithmetic
        .cell_subtract
        .checked_add(b.arithmetic.cell_subtract)?;
    a.arithmetic.diag_ratio = a
        .arithmetic
        .diag_ratio
        .checked_add(b.arithmetic.diag_ratio)?;
    a.arithmetic.diag_sqrt = a.arithmetic.diag_sqrt.checked_add(b.arithmetic.diag_sqrt)?;
    a.arithmetic.offdiag_divide = a
        .arithmetic
        .offdiag_divide
        .checked_add(b.arithmetic.offdiag_divide)?;
    a.arithmetic.forward_product = a
        .arithmetic
        .forward_product
        .checked_add(b.arithmetic.forward_product)?;
    a.arithmetic.forward_add = a
        .arithmetic
        .forward_add
        .checked_add(b.arithmetic.forward_add)?;
    a.arithmetic.forward_numerator = a
        .arithmetic
        .forward_numerator
        .checked_add(b.arithmetic.forward_numerator)?;
    a.arithmetic.forward_divide = a
        .arithmetic
        .forward_divide
        .checked_add(b.arithmetic.forward_divide)?;
    a.arithmetic.backward_product = a
        .arithmetic
        .backward_product
        .checked_add(b.arithmetic.backward_product)?;
    a.arithmetic.backward_add = a
        .arithmetic
        .backward_add
        .checked_add(b.arithmetic.backward_add)?;
    a.arithmetic.backward_numerator = a
        .arithmetic
        .backward_numerator
        .checked_add(b.arithmetic.backward_numerator)?;
    a.arithmetic.backward_divide = a
        .arithmetic
        .backward_divide
        .checked_add(b.arithmetic.backward_divide)?;
    Some(())
}
fn hook(
    c: &mut Run,
    f: &DenseCholeskyFactorV1,
    q: &ConditionQuoteV1,
    x: &mut [f64],
    role: Role,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<()> {
    c.poll(Ev::BeforeApply { role }, poll)?;
    c.progress.hook_calls_started += 1;
    let mut last = None;
    let receipt = f
        .apply_normalized_column(x, q.per_application.work, &mut |e| {
            let event = Ev::Hook {
                role,
                event: map_event(e),
            };
            last = Some(event);
            poll(event)
        })
        .map_err(|e| c.hook_error(e, Some(role), last))?;
    // Merge actual receipt; bound every addition before admitting completion.
    let p = &mut c.progress;
    if let Some(work) = p
        .completed_hook_reserved_work
        .checked_add(receipt.reserved_work)
    {
        if work > q.applications_work
            || receipt.reserved_work != q.per_application.work
            || p.hook_calls_completed >= q.max_applications
        {
            return Err(c.err(Why::Invariant, Ph::Hook));
        }
        p.completed_hook_reserved_work = work;
    } else {
        return Err(c.err(Why::Invariant, Ph::Hook));
    }
    let Some(words) = p
        .completed_hook_boundary_words
        .checked_add(u64::from(receipt.progress.checked_words))
    else {
        return Err(c.err(Why::Invariant, Ph::Hook));
    };
    let Some(polls) = p
        .completed_hook_boundary_polls
        .checked_add(u64::from(receipt.progress.boundary_polls))
    else {
        return Err(c.err(Why::Invariant, Ph::Hook));
    };
    p.completed_hook_boundary_words = words;
    p.completed_hook_boundary_polls = polls;
    if merge_counts(&mut p.completed_hook_body_counts, &receipt.body_counts).is_none() {
        return Err(c.err(Why::Invariant, Ph::Hook));
    }
    p.hook_calls_completed += 1;
    match role {
        Role::Main { .. } => p.main_calls_completed += 1,
        Role::Adjoint { .. } => p.adjoint_calls_completed += 1,
        Role::Alternating => p.alternating_calls_completed += 1,
    }
    c.poll(Ev::AfterApply { role }, poll)
}
#[rustfmt::skip] fn source_norm(
    c: &mut Run,
    a: &NativeAffine<'_>,
    scale: f64,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<ScaledMagnitudeV1> {
    self::condition_source_norm_body!(c, a, scale, poll)

























































}
fn probe(w: Witness, n: usize, i: usize) -> f64 {
    match w {
        Witness::Uniform => 1.0 / (n as f64),
        Witness::Basis { index } => {
            if index == i as u64 {
                1.0
            } else {
                0.0
            }
        }
        Witness::Alternating => {
            let v = 1.0 + (i as f64) / ((n - 1) as f64);
            if i.is_multiple_of(2) { v } else { -v }
        }
    }
}
#[rustfmt::skip] fn fill(
    c: &mut Run,
    x: &mut Vec<f64>,
    n: usize,
    w: Witness,
    role: Role,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<f64> {
    self::condition_fill_body!(c, x, n, w, role, poll, i,



































                x[i],








    )
}
#[rustfmt::skip] fn signs(c: &mut Run, x: &mut [f64], iteration: u64, poll: &mut impl FnMut(Ev) -> bool) -> R<()> {
    self::condition_signs_body!(c, x, iteration, poll)






















}
#[rustfmt::skip] fn rho(
    c: &mut Run,
    x: &[f64],
    den: f64,
    role: Role,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<ScaledMagnitudeV1> {
    self::condition_rho_body!(c, x, den, role, poll)









































































}
#[rustfmt::skip] fn score(
    c: &mut Run,
    x: &[f64],
    w: Witness,
    iteration: u64,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<(u64, f64)> {
    self::condition_score_body!(c, x, w, iteration, poll)











































































}

pub fn estimate(
    factor: &FactorHandleV1,
    method: ConditionMethodV1,
    limits: AggregateLimitsV1,
    cancel: &AtomicBool,
) -> R<(ConditionEstimateV1, ConditionReceiptV1)> {
    estimate_with_probe(factor, method, limits, &mut |_| {
        cancel.load(AtomicOrdering::Acquire)
    })
}
#[rustfmt::skip] pub(super) fn estimate_with_probe(
    factor: &FactorHandleV1,
    method: ConditionMethodV1,
    limits: AggregateLimitsV1,
    poll: &mut impl FnMut(Ev) -> bool,
) -> R<(ConditionEstimateV1, ConditionReceiptV1)> {
    self::condition_estimate_body!(factor, method, limits, poll, seen, iteration,




































































        seen[iteration as usize - 1],
















































                ConditionMetricV1::OrdinaryF64OneNormSpd,























    )
}

// Logical metadata peaks, not physical stack measurements. The nested hook owns
// its separate <=2048-byte bound; no completed public result/error exists inside it.
const ACTIVE_ROLES: usize = std::mem::size_of::<Run>()
    + std::mem::size_of::<ConditionQuoteV1>()
    + std::mem::size_of::<NativeAffine<'static>>()
    + std::mem::size_of::<super::array_value::DenseArrayDescriptorV1>()
    + std::mem::size_of::<Vec<f64>>()
    + std::mem::size_of::<[Option<u64>; 5]>()
    + std::mem::size_of::<Option<(ScaledMagnitudeV1, Witness, Option<u64>)>>()
    + std::mem::size_of::<Option<ScaledMagnitudeV1>>()
    + 2 * std::mem::size_of::<Option<Ev>>()
    + 256;
const _: () = assert!(ACTIVE_ROLES <= 2048);
const _: () = assert!(ACTIVE_ROLES + 2048 <= 4096);
const _: () = assert!(
    ACTIVE_ROLES
        + std::mem::size_of::<ConditionEstimateV1>()
        + std::mem::size_of::<ConditionReceiptV1>()
        <= 4096
);
const _: () = assert!(
    ACTIVE_ROLES
        + std::mem::size_of::<ConditionErrorV1>()
        + std::mem::size_of::<backend::NormalizedColumnErrorV1>()
        <= 4096
);

#[cfg(test)]
mod resource_regression_tests;

// One private numerical body per estimator operation; typed adapters supply observers/actions.
#[rustfmt::skip]
macro_rules! condition_source_norm_body {
    ($c:ident, $a:ident, $scale:ident, $poll:ident) => {{
        let mut best = 0.0_f64;
        for j in 0..$a.cols {
            let mut sum = 0.0;
            for start in (0..$a.rows).step_by(256) {
                let ev = Ev::SourceChunk {
                    col: j as u64,
                    start: start as u64,
                };
                $c.poll(ev, $poll)?;
                for i in start..(start + 256).min($a.rows) {
                    $c.progress.source_affine_attempts += 1;
                    let v = $a
                        .read(i, j)
                        .ok_or_else(|| $c.lane(Why::Layout, ev, i as u64, "source_read", None))?;
                    $c.progress.source_affine_reads += 1;
                    $c.progress.source_normalize_attempts += 1;
                    let v = normalize(v, $scale).map_err(|e| match e {
                        NormError::NonFinite(b) => $c.lane(
                            Why::SourceNonFinite,
                            ev,
                            i as u64,
                            "source_normalize",
                            Some(b),
                        ),
                        NormError::Erasure(b) => $c.lane(
                            Why::SourceErasure,
                            ev,
                            i as u64,
                            "source_normalize",
                            Some(b),
                        ),
                    })?;
                    $c.progress.source_normalized_words += 1;
                    $c.progress.source_norm_add_attempts += 1;
                    sum += v.abs();
                    if !sum.is_finite() {
                        return Err($c.lane(
                            Why::SourceNorm,
                            ev,
                            i as u64,
                            "source_norm_add",
                            Some(sum.to_bits()),
                        ));
                    }
                    $c.progress.source_norm_adds += 1;
                }
            }
            if sum > best {
                best = sum;
            }
            $c.progress.source_columns_completed += 1;
        }
        magnitude::from_positive(best).ok_or_else(|| {
            let mut e = $c.err(Why::SourceNorm, Ph::SourceChunk);
            e.operation = Some("source_norm_max");
            e.raw_word = Some(best.to_bits());
            e
        })
    }};
}
use condition_source_norm_body;

#[rustfmt::skip]
macro_rules! condition_fill_body {
    ($c:ident, $x:ident, $n:ident, $w:ident, $role:ident, $poll:ident, $i:ident, $overwrite:expr,) => {{
        let first = $x.is_empty();
        let mut den = 0.0;
        for start in (0..$n).step_by(256) {
            let ev = Ev::FillChunk {
                $role,
                start: start as u64,
            };
            $c.poll(ev, $poll)?;
            if start == 0 && matches!($role, Role::Main { .. }) {
                $c.progress.main_iterations_started += 1;
            }
            for $i in start..(start + 256).min($n) {
                $c.progress.fill_words_attempted += 1;
                let v = probe($w, $n, $i);
                if !v.is_finite() {
                    return Err($c.lane(
                        Why::ProbeNonFinite,
                        ev,
                        $i as u64,
                        "probe_fill",
                        Some(v.to_bits()),
                    ));
                }
                den += v.abs();
                if !den.is_finite() {
                    return Err($c.lane(
                        Why::ProbeNonFinite,
                        ev,
                        $i as u64,
                        "probe_norm_add",
                        Some(den.to_bits()),
                    ));
                }
                if first {
                    $x.push(v);
                } else {
                    $overwrite = v;
                }
                $c.progress.fill_words_written += 1;
            }
        }
        if den <= 0.0 {
            return Err($c.err(Why::Invariant, Ph::FillChunk));
        }
        $c.progress.fills_completed += 1;
        Ok(den)
    }};
}
use condition_fill_body;

#[rustfmt::skip]
macro_rules! condition_signs_body {
    ($c:ident, $x:ident, $iteration:ident, $poll:ident) => {{
        for (ch, part) in $x.chunks_mut(256).enumerate() {
            let ev = Ev::SignChunk {
                $iteration,
                start: (ch * 256) as u64,
            };
            $c.poll(ev, $poll)?;
            for (i, v) in part.iter_mut().enumerate() {
                $c.progress.sign_words_attempted += 1;
                if !v.is_finite() {
                    return Err($c.lane(
                        Why::WitnessNonFinite,
                        ev,
                        (ch * 256 + i) as u64,
                        "probe_fill",
                        Some(v.to_bits()),
                    ));
                }
                *v = if *v < 0.0 { -1.0 } else { 1.0 };
                $c.progress.sign_words_written += 1;
            }
        }
        $c.progress.signs_completed += 1;
        Ok(())
    }};
}
use condition_signs_body;

#[rustfmt::skip]
macro_rules! condition_rho_body {
    ($c:ident, $x:ident, $den:ident, $role:ident, $poll:ident) => {{
        let mut max = 0.0_f64;
        for (ch, part) in $x.chunks(256).enumerate() {
            let ev = Ev::WitnessMaxChunk {
                $role,
                start: (ch * 256) as u64,
            };
            $c.poll(ev, $poll)?;
            for (i, &v) in part.iter().enumerate() {
                $c.progress.witness_max_words += 1;
                if !v.is_finite() {
                    return Err($c.lane(
                        Why::WitnessNonFinite,
                        ev,
                        (ch * 256 + i) as u64,
                        "witness_max",
                        Some(v.to_bits()),
                    ));
                }
                if v.abs() > max {
                    max = v.abs();
                }
            }
        }
        if max <= 0.0 {
            let mut e = $c.err(Why::WitnessZero, Ph::WitnessMaxChunk);
            e.role = Some($role);
            e.operation = Some("witness_max");
            e.raw_word = Some(max.to_bits());
            return Err(e);
        }
        let mut sum = 0.0_f64;
        for (ch, part) in $x.chunks(256).enumerate() {
            let ev = Ev::WitnessSumChunk {
                $role,
                start: (ch * 256) as u64,
            };
            $c.poll(ev, $poll)?;
            for (i, &v) in part.iter().enumerate() {
                $c.progress.witness_sum_words += 1;
                let v = v.abs() / max;
                if !v.is_finite() {
                    return Err($c.lane(
                        Why::WitnessNonFinite,
                        ev,
                        (ch * 256 + i) as u64,
                        "witness_abs_ratio",
                        Some(v.to_bits()),
                    ));
                }
                sum += v;
                if !sum.is_finite() {
                    return Err($c.lane(
                        Why::WitnessNonFinite,
                        ev,
                        (ch * 256 + i) as u64,
                        "witness_norm_add",
                        Some(sum.to_bits()),
                    ));
                }
            }
        }
        let r = magnitude::from_positive(max)
            .zip(magnitude::from_positive(sum))
            .and_then(|(a, b)| magnitude::mul(a, b))
            .zip(magnitude::from_positive($den))
            .and_then(|(a, b)| magnitude::div(a, b))
            .ok_or_else(|| {
                let mut e = $c.err(Why::MagnitudeRange, Ph::WitnessSumChunk);
                e.role = Some($role);
                e.operation = Some("magnitude");
                e
            })?;
        $c.progress.witnesses_completed += 1;
        Ok(r)
    }};
}
use condition_rho_body;

#[rustfmt::skip]
macro_rules! condition_score_body {
    ($c:ident, $x:ident, $w:ident, $iteration:ident, $poll:ident) => {{
        let mut max = 0.0_f64;
        let mut j = 0u64;
        for (ch, part) in $x.chunks(256).enumerate() {
            let ev = Ev::AdjointMaxChunk {
                $iteration,
                start: (ch * 256) as u64,
            };
            $c.poll(ev, $poll)?;
            for (i, &v) in part.iter().enumerate() {
                $c.progress.adjoint_max_words += 1;
                if !v.is_finite() {
                    return Err($c.lane(
                        Why::AdjointNonFinite,
                        ev,
                        (ch * 256 + i) as u64,
                        "adjoint_max",
                        Some(v.to_bits()),
                    ));
                }
                if v.abs() > max {
                    max = v.abs();
                    j = (ch * 256 + i) as u64;
                }
            }
        }
        if max <= 0.0 {
            let mut e = $c.err(Why::AdjointZero, Ph::AdjointMaxChunk);
            e.role = Some(Role::Adjoint { $iteration });
            e.operation = Some("adjoint_max");
            e.raw_word = Some(max.to_bits());
            return Err(e);
        }
        let mut sum = 0.0_f64;
        for (ch, part) in $x.chunks(256).enumerate() {
            let ev = Ev::AdjointScoreChunk {
                $iteration,
                start: (ch * 256) as u64,
            };
            $c.poll(ev, $poll)?;
            for (i, &v) in part.iter().enumerate() {
                let index = ch * 256 + i;
                $c.progress.adjoint_score_words += 1;
                let z = v / max;
                if !z.is_finite() {
                    return Err($c.lane(
                        Why::AdjointNonFinite,
                        ev,
                        index as u64,
                        "adjoint_scale",
                        Some(z.to_bits()),
                    ));
                }
                let p = z * probe($w, $x.len(), index);
                if !p.is_finite() {
                    return Err($c.lane(
                        Why::AdjointNonFinite,
                        ev,
                        index as u64,
                        "adjoint_product",
                        Some(p.to_bits()),
                    ));
                }
                sum += p;
                if !sum.is_finite() {
                    return Err($c.lane(
                        Why::AdjointNonFinite,
                        ev,
                        index as u64,
                        "adjoint_add",
                        Some(sum.to_bits()),
                    ));
                }
            }
        }
        $c.progress.adjoint_scores_completed += 1;
        Ok((j, sum))
    }};
}
use condition_score_body;

#[rustfmt::skip]
macro_rules! condition_estimate_body {
    ($factor:ident, $method:ident, $limits:ident, $poll:ident, $seen:ident, $iteration:ident, $seen_place:expr, $metric:expr,) => {{
        let mut c = Run::new($factor, $method, ConditionStageV1::Estimate);
        c.poll(Ev::Entry, $poll)?;
        admit(&c, Why::LimitCapability, caps($limits), HARD)?;
        let (q, f, a) = price(&c, $factor)?;
        admit(&c, Why::ResourceLimit, needs(&q), caps($limits))?;
        c.poll(Ev::Admitted, $poll)?;
        let norm = source_norm(&mut c, &a, f.scale(), $poll)?;
        c.poll(Ev::BeforeAlloc, $poll)?;
        let n = q.n as usize;
        let mut x = exact_reserve::<f64>(n).map_err(|e| {
            c.err(
                match e {
                    ReserveError::Alloc => Why::Allocation,
                    ReserveError::Capacity => Why::Capacity,
                },
                Ph::BeforeAlloc,
            )
        })?;
        c.progress.scratch_capacity_bytes = 8 * x.capacity() as u64;
        let mut $seen = [None; 5];
        let mut w = Witness::Uniform;
        let mut previous = None;
        let mut best: Option<(ScaledMagnitudeV1, Witness, Option<u64>)> = None;
        let stop = loop {
            let $iteration = c.progress.main_iterations_completed + 1;
            let role = Role::Main { $iteration };
            let den = fill(&mut c, &mut x, n, w, role, $poll)?;
            hook(&mut c, f, &q, &mut x, role, $poll)?;
            let r = rho(&mut c, &x, den, role, $poll)?;
            c.poll(
                Ev::Decision {
                    role,
                    decision: ConditionDecisionV1::Witness,
                },
                $poll,
            )?;
            c.progress.witness_decisions += 1;
            c.progress.main_iterations_completed += 1;
            if best.is_none_or(|(v, _, _)| magnitude::cmp(r, v) == Ordering::Greater) {
                best = Some((r, w, Some($iteration)));
            }
            if n == 1 {
                break Stop::Scalar;
            }
            if previous.is_some_and(|v| magnitude::cmp(r, v) != Ordering::Greater) {
                break Stop::NoIncrease;
            }
            if $iteration == 5 {
                break Stop::Limit;
            }
            previous = Some(r);
            signs(&mut c, &mut x, $iteration, $poll)?;
            let role = Role::Adjoint { $iteration };
            hook(&mut c, f, &q, &mut x, role, $poll)?;
            let (j, sum) = score(&mut c, &x, w, $iteration, $poll)?;
            c.poll(
                Ev::Decision {
                    role,
                    decision: ConditionDecisionV1::Stationary,
                },
                $poll,
            )?;
            c.progress.stationary_decisions += 1;
            if sum >= den {
                break Stop::Stationary;
            }
            if $seen.contains(&Some(j)) {
                break Stop::Cycle;
            }
            $seen_place = Some(j);
            w = Witness::Basis { index: j };
        };
        if n > 1 {
            let role = Role::Alternating;
            let w = Witness::Alternating;
            let den = fill(&mut c, &mut x, n, w, role, $poll)?;
            hook(&mut c, f, &q, &mut x, role, $poll)?;
            let r = rho(&mut c, &x, den, role, $poll)?;
            c.poll(
                Ev::Decision {
                    role,
                    decision: ConditionDecisionV1::Witness,
                },
                $poll,
            )?;
            c.progress.witness_decisions += 1;
            if best.is_none_or(|(v, _, _)| magnitude::cmp(r, v) == Ordering::Greater) {
                best = Some((r, w, None));
            }
        }
        c.poll(Ev::Finalize, $poll)?;
        let (best, best_witness, best_main_iteration) =
            best.ok_or_else(|| c.err(Why::Invariant, Ph::Finalize))?;
        let mag_error = || {
            let mut e = c.err(Why::MagnitudeRange, Ph::Finalize);
            e.operation = Some("magnitude");
            e
        };
        let raw = magnitude::mul(norm, best).ok_or_else(mag_error)?;
        let one = ScaledMagnitudeV1 {
            mantissa: 1.0,
            exponent2: 0,
        };
        let clamp = magnitude::cmp(raw, one) == Ordering::Less;
        if clamp {
            let floor = magnitude::from_positive(1.0 - 64.0 * (n as f64) * (f64::EPSILON * 0.5))
                .ok_or_else(mag_error)?;
            if magnitude::cmp(raw, floor) == Ordering::Less {
                let mut e = c.err(Why::InconsistentEstimate, Ph::Finalize);
                e.operation = Some("condition_floor");
                e.raw_word = magnitude::finite_view(raw).map(f64::to_bits);
                return Err(e);
            }
        }
        let effective = if clamp { one } else { raw };
        let reciprocal = magnitude::reciprocal(effective).ok_or_else(mag_error)?;
        let value = ConditionEstimateV1 {
            $method,
            metric: $metric,
            evidence: ConditionEvidenceV1::HeuristicNotCertificate,
            selection: c.selection,
            source_digest: f.source_digest(),
            factor_digest: f.factor_digest(),
            source_norm: magnitude::view(norm),
            inverse_norm_estimate: magnitude::view(best),
            raw_condition_estimate: magnitude::view(raw),
            condition_estimate: magnitude::view(effective),
            reciprocal_condition_estimate: magnitude::view(reciprocal),
            clamped_to_unity: clamp,
            best_witness,
            best_main_iteration,
            main_stop: stop,
            main_iterations: c.progress.main_iterations_completed,
            applications: c.progress.hook_calls_completed,
        };
        c.poll(Ev::Commit, $poll)?;
        Ok((
            value,
            ConditionReceiptV1 {
                quote: q,
                progress: c.progress,
            },
        ))
    }};
}
use condition_estimate_body;

#[cfg(feature = "runtime-lu-condition-experimental")]
pub mod lu;
