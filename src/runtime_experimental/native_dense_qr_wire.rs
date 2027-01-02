//! Actual A04 dense QR receipts and typed failures for the primary calc service.
use crate::matrix::qr_v1::{QrPhaseV1, QrStageV1, QrWideCountsV1};
use crate::resource_context_v1::ledger_v1::*;
use std::fmt::{self, Display, Write};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DenseQrOperation {
    Factor(NativeDenseQrFactorReceiptV1),
    Solve(NativeDenseQrSolveReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DenseQrRankedOperation {
    Factor(NativeDenseQrRankedFactorReceiptV2),
    Solve(NativeDenseQrRankedSolveReceiptV2),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum DenseQrCodOperation {
    PrimaryFactor(NativeDenseQrRankedFactorReceiptV2),
    CodFactor {
        capacity: u64,
        receipt: NativeDenseQrCodFactorReceiptV1,
    },
    CodSolve(NativeDenseQrCodSolveReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DenseQrCodDiagnostic {
    pub common: DenseQrDiagnostic,
    pub rank_progress: Option<QrRankProgressV2>,
    pub cod_stage: Option<NativeDenseQrCodStageV1>,
    pub rank_capacity: Option<u64>,
    pub cod_factor_calls: usize,
    pub cod_solve_calls: usize,
    pub view_counts: Option<CodViewCountsV1>,
    pub cod_counts: Option<CodSolveCountsV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DenseQrRankedDiagnostic {
    pub common: DenseQrDiagnostic,
    pub rank_progress: Option<QrRankProgressV2>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DenseQrAttempt {
    Factor,
    Solve,
    Repin,
    CodFactor,
    CodSolve,
    CodRepin,
}
impl DenseQrAttempt {
    fn label(self) -> &'static str {
        match self {
            Self::Factor => "factor",
            Self::Solve => "solve",
            Self::Repin => "repin",
            Self::CodFactor => "cod_factor",
            Self::CodSolve => "cod_solve",
            Self::CodRepin => "cod_repin",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DenseQrDiagnostic {
    pub operation: DenseQrAttempt,
    pub qr_factor_calls: usize,
    pub qr_solve_calls: usize,
    pub error: NativeDenseQrErrorV1,
}
fn opt<T: Display>(o: &mut impl Write, x: Option<T>) -> fmt::Result {
    if let Some(v) = x {
        write!(o, "{v}")
    } else {
        o.write_str("null")
    }
}
fn txt(o: &mut impl Write, x: Option<&str>) -> fmt::Result {
    if let Some(v) = x {
        write!(o, "\"{v}\"")
    } else {
        o.write_str("null")
    }
}
fn bits(o: &mut impl Write, x: Option<u64>) -> fmt::Result {
    if let Some(v) = x {
        write!(o, "\"{v:016x}\"")
    } else {
        o.write_str("null")
    }
}
fn arr(o: &mut impl Write, x: &[u64]) -> fmt::Result {
    o.write_char('[')?;
    for (i, v) in x.iter().enumerate() {
        if i != 0 {
            o.write_char(',')?;
        }
        write!(o, "{v}")?;
    }
    o.write_char(']')
}
fn caps(o: &mut impl Write, x: &[Option<u64>]) -> fmt::Result {
    o.write_char('[')?;
    for (i, v) in x.iter().enumerate() {
        if i != 0 {
            o.write_char(',')?;
        }
        opt(o, *v)?;
    }
    o.write_char(']')
}
fn owner(o: &mut impl Write, id: ResourceOwnerIdV1) -> fmt::Result {
    write!(
        o,
        "{{\"slot\":{},\"generation\":{}}}",
        id.slot, id.generation
    )
}
fn digest(o: &mut impl Write, d: &[u8; 32]) -> fmt::Result {
    o.write_char('"')?;
    for v in d {
        write!(o, "{v:02x}")?;
    }
    o.write_char('"')
}
fn descriptor(
    o: &mut impl Write,
    d: &NativeDenseQrDescriptorV1,
    rank: Option<&QrRankDecisionV2>,
) -> fmt::Result {
    write!(
        o,
        "{{\"algorithm\":\"dense-qr-cp-householder-v1\",\"profile\":\"ordinary-f64-v1\",\"shape\":[{},{}],\"source_owner_id\":",
        d.m, d.n
    )?;
    owner(o, d.source_owner_id)?;
    write!(
        o,
        ",\"source_capacity_bytes\":{},\"source_digest\":",
        d.source_capacity_bytes
    )?;
    digest(o, &d.source_digest)?;
    o.write_str(",\"factor_digest\":")?;
    digest(o, &d.factor_digest)?;
    write!(
        o,
        ",\"scale_bits\":\"{:016x}\",\"initial_max_norm_bits\":\"{:016x}\",\"rank_threshold_bits\":\"{:016x}\",\"factor_owner_ids\":[",
        d.scale_bits, d.initial_max_norm_bits, d.rank_threshold_bits
    )?;
    owner(o, d.factor_owner_ids[0])?;
    o.write_char(',')?;
    owner(o, d.factor_owner_ids[1])?;
    o.write_char(',')?;
    owner(o, d.factor_owner_ids[2])?;
    o.write_str("],\"factor_capacity_bytes\":")?;
    arr(o, &d.factor_capacity_bytes)?;
    if let Some(r) = rank {
        write!(
            o,
            r#","rank_policy":"cpqr-basic-truncation-v2","numerical_rank":{},"rank_reason":"{}","original_scale_bits":"{:016x}","stopping_pivot_norm_bits":"#,
            r.numerical_rank,
            r.rank_reason.label(),
            r.original_scale_bits
        )?;
        bits(o, r.stopping_pivot_norm_bits)?;
    }
    o.write_char('}')
}
macro_rules! fields{($o:expr,$p:expr,$($f:ident),+)=>{$(write!($o,concat!(",\"",stringify!($f),"\":{}"),$p.$f)?;)+};}
fn counts(o: &mut impl Write, p: &QrWideCountsV1) -> fmt::Result {
    write!(o, "{{\"owner_scan_words\":{}", p.owner_scan_words)?;
    fields!(
        o,
        p,
        visible_scale_words,
        normalization_attempts,
        normalized_words,
        norm_calls,
        norm_max_words,
        norm_scaled_words,
        norm_zero_returns,
        candidate_norms,
        pivot_comparisons,
        full_column_swap_pairs,
        permutation_swaps,
        identity_reflectors,
        nontrivial_reflectors,
        pivots_completed,
        identity_applications_skipped,
        reflector_applications,
        back_rows_completed,
        scatter_words,
        staged_columns,
        polls,
        affine_reads,
        tail_zero_words,
        output_init_words,
        source_hash_bytes,
        factor_hash_bytes,
        packed_capacity_bytes,
        tau_capacity_bytes,
        perm_capacity_bytes,
        scratch_capacity_bytes,
        x_capacity_bytes,
        residual_capacity_bytes,
        output_adopt_scan_words,
        residual_adopt_scan_words,
        output_adoptions,
        residual_adoptions
    );
    write!(
        o,
        ",\"arithmetic\":{{\"normalize_divide\":{}",
        p.arithmetic.normalize_divide
    )?;
    fields!(
        o,
        p.arithmetic,
        norm_divide,
        norm_square,
        norm_add,
        norm_sqrt,
        norm_rescale,
        rank_threshold,
        reflector_v0,
        reflector_tail_divide,
        reflector_tau_ratio,
        reflector_tau_subtract,
        reflector_dot_product,
        reflector_dot_add,
        reflector_gamma,
        reflector_head_subtract,
        reflector_tail_product,
        reflector_tail_subtract,
        residual_rescale,
        back_product,
        back_add,
        back_numerator,
        back_divide
    );
    o.write_str("}}")
}
pub(crate) fn write_operation(o: &mut impl Write, r: &DenseQrOperation) -> fmt::Result {
    match r {
        DenseQrOperation::Factor(f) => write_factor(o, f, None, None),
        DenseQrOperation::Solve(s) => write_solve(o, s, None),
    }
}
pub(crate) fn write_ranked_operation(
    o: &mut impl Write,
    r: &DenseQrRankedOperation,
) -> fmt::Result {
    match r {
        DenseQrRankedOperation::Factor(f) => {
            write_factor(o, &f.common, Some(&f.rank), Some(f.rank_tail_words))
        }
        DenseQrRankedOperation::Solve(s) => write_solve(o, &s.common, Some(&s.rank)),
    }
}
fn write_factor(
    o: &mut impl Write,
    f: &NativeDenseQrFactorReceiptV1,
    rank: Option<&QrRankDecisionV2>,
    tail: Option<u64>,
) -> fmt::Result {
    o.write_str("{\"kind\":\"factor\",\"descriptor\":")?;
    descriptor(o, &f.descriptor, rank)?;
    write!(o, ",\"reserved_work\":{},\"counts\":", f.reserved_work)?;
    counts(o, &f.counts)?;
    o.write_str(",\"requested_bytes\":")?;
    arr(o, &f.requested_bytes)?;
    o.write_str(",\"actual_capacity_bytes\":")?;
    arr(o, &f.actual_capacity_bytes)?;
    if let Some(t) = tail {
        write!(o, ",\"rank_tail_words\":{t}")?;
    }
    o.write_char('}')
}
fn write_solve(
    o: &mut impl Write,
    s: &NativeDenseQrSolveReceiptV1,
    rank: Option<&QrRankDecisionV2>,
) -> fmt::Result {
    o.write_str("{\"kind\":\"solve\",\"factor\":")?;
    solve_fields(o, s, rank)?;
    o.write_char('}')
}
fn solve_fields(
    o: &mut impl Write,
    s: &NativeDenseQrSolveReceiptV1,
    rank: Option<&QrRankDecisionV2>,
) -> fmt::Result {
    descriptor(o, &s.factor, rank)?;
    o.write_str(",\"rhs_shape\":")?;
    arr(o, &s.rhs_shape)?;
    o.write_str(",\"output_shape\":")?;
    arr(o, &s.output_shape)?;
    o.write_str(",\"residual_shape\":")?;
    arr(o, &s.residual_shape)?;
    o.write_str(",\"rhs_owner_id\":")?;
    owner(o, s.rhs_owner_id)?;
    write!(
        o,
        ",\"rhs_capacity_bytes\":{},\"output_owner_id\":",
        s.rhs_capacity_bytes
    )?;
    owner(o, s.output_owner_id)?;
    o.write_str(",\"residual_owner_id\":")?;
    owner(o, s.residual_owner_id)?;
    write!(
        o,
        ",\"residual_capacity_bytes\":{},\"scratch_capacity_bytes\":{}",
        s.residual_capacity_bytes, s.scratch_capacity_bytes
    )?;
    write!(
        o,
        ",\"output_capacity_bytes\":{},\"rhs_owner_shared_with_retained_a\":{},\"distinct_input_bytes\":{},\"reserved_work\":{},\"counts\":",
        s.output_capacity_bytes,
        s.rhs_owner_shared_with_retained_a,
        s.distinct_input_bytes,
        s.reserved_work
    )?;
    counts(o, &s.counts)?;
    o.write_str(",\"requested_bytes\":")?;
    arr(o, &s.requested_bytes)?;
    o.write_str(",\"actual_capacity_bytes\":")?;
    arr(o, &s.actual_capacity_bytes)
}
fn cod_descriptor(o: &mut impl Write, d: &NativeDenseQrCodDescriptorV1) -> fmt::Result {
    o.write_str("{\"primary\":")?;
    descriptor(o, &d.primary.common, Some(&d.primary.rank))?;
    o.write_str(",\"secondary\":")?;
    if let Some(s) = &d.secondary {
        descriptor(o, s, None)?;
    } else {
        o.write_str("null")?;
    }
    o.write_char('}')
}
fn views(o: &mut impl Write, c: &CodViewCountsV1) -> fmt::Result {
    write!(
        o,
        "{{\"stored_reads\":{},\"implicit_zero_reads\":{}}}",
        c.stored_reads, c.implicit_zero_reads
    )
}
fn cod_counts(o: &mut impl Write, c: &CodSolveCountsV1) -> fmt::Result {
    write!(o, "{{\"gather_words\":{}", c.gather_words)?;
    fields!(
        o,
        c,
        gather_normalize_attempts,
        gather_normalized_words,
        forward_product_attempts,
        forward_add_attempts,
        forward_numerator_attempts,
        forward_divide_attempts,
        forward_rows_completed,
        secondary_decisions,
        secondary_applications,
        secondary_identity_skips,
        copy_words,
        cod_scatter_words
    );
    o.write_char('}')
}
pub(crate) fn write_cod_operation(o: &mut impl Write, r: &DenseQrCodOperation) -> fmt::Result {
    match r {
        DenseQrCodOperation::PrimaryFactor(f) => {
            write_factor(o, &f.common, Some(&f.rank), Some(f.rank_tail_words))
        }
        DenseQrCodOperation::CodFactor {
            capacity,
            receipt: f,
        } => {
            write!(
                o,
                "{{\"kind\":\"cod_factor\",\"rank_capacity\":{capacity},\"descriptor\":"
            )?;
            cod_descriptor(o, &f.descriptor)?;
            write!(o, ",\"reserved_work\":{},\"view_counts\":", f.reserved_work)?;
            views(o, &f.view_counts)?;
            o.write_str(",\"secondary_receipt\":")?;
            if let Some(s) = &f.secondary {
                write_factor(o, s, None, None)?;
            } else {
                o.write_str("null")?;
            }
            o.write_char('}')
        }
        DenseQrCodOperation::CodSolve(s) => {
            o.write_str("{\"kind\":\"cod_solve\",\"descriptor\":")?;
            cod_descriptor(o, &s.factor)?;
            o.write_str(",\"factor\":")?;
            solve_fields(o, &s.common, None)?;
            o.write_str(",\"cod_counts\":")?;
            cod_counts(o, &s.cod_counts)?;
            o.write_char('}')
        }
    }
}
fn phase(x: QrPhaseV1) -> &'static str {
    match x {
        QrPhaseV1::Entry => "entry",
        QrPhaseV1::Admission => "admission",
        QrPhaseV1::Admitted => "admitted",
        QrPhaseV1::ScanChunk => "scan_chunk",
        QrPhaseV1::SourceHeader => "source_header",
        QrPhaseV1::SourceColumnChunk => "source_column_chunk",
        QrPhaseV1::SourceFinalize => "source_finalize",
        QrPhaseV1::BeforeAlloc => "before_alloc",
        QrPhaseV1::PermInit => "perm_init",
        QrPhaseV1::PackColumnChunk => "pack_column_chunk",
        QrPhaseV1::CandidateMaxChunk => "candidate_max_chunk",
        QrPhaseV1::CandidateSumChunk => "candidate_sum_chunk",
        QrPhaseV1::PivotDecision => "pivot_decision",
        QrPhaseV1::FullSwapChunk => "full_swap_chunk",
        QrPhaseV1::ReflectorPrepare => "reflector_prepare",
        QrPhaseV1::TailZeroChunk => "tail_zero_chunk",
        QrPhaseV1::TailPackChunk => "tail_pack_chunk",
        QrPhaseV1::TrailingDotChunk => "trailing_dot_chunk",
        QrPhaseV1::TrailingUpdateChunk => "trailing_update_chunk",
        QrPhaseV1::FactorHeader => "factor_header",
        QrPhaseV1::PermDigest => "perm_digest",
        QrPhaseV1::TauDigest => "tau_digest",
        QrPhaseV1::PackedDigestColumnChunk => "packed_digest_column_chunk",
        QrPhaseV1::FactorFinalize => "factor_finalize",
        QrPhaseV1::NormalizeChunk => "normalize_chunk",
        QrPhaseV1::ReflectorDecision => "reflector_decision",
        QrPhaseV1::ApplyDotChunk => "apply_dot_chunk",
        QrPhaseV1::ApplyUpdateChunk => "apply_update_chunk",
        QrPhaseV1::ResidualMaxChunk => "residual_max_chunk",
        QrPhaseV1::ResidualSumChunk => "residual_sum_chunk",
        QrPhaseV1::ResidualFinalize => "residual_finalize",
        QrPhaseV1::BackRow => "back_row",
        QrPhaseV1::BackTermChunk => "back_term_chunk",
        QrPhaseV1::OutputInitChunk => "output_init_chunk",
        QrPhaseV1::ScatterChunk => "scatter_chunk",
        QrPhaseV1::BeforeAdoptX => "before_adopt_x",
        QrPhaseV1::AfterAdoptX => "after_adopt_x",
        QrPhaseV1::BeforeAdoptResidual => "before_adopt_residual",
        QrPhaseV1::AfterAdoptResidual => "after_adopt_residual",
        QrPhaseV1::Commit => "commit",
        QrPhaseV1::RankTailChunk => "rank_tail_chunk",
        QrPhaseV1::CodZeroPublish => "cod_zero_publish",
        QrPhaseV1::CodGatherChunk => "cod_gather_chunk",
        QrPhaseV1::CodForwardRow => "cod_forward_row",
        QrPhaseV1::CodForwardTermChunk => "cod_forward_term_chunk",
        QrPhaseV1::CodReverseDecision => "cod_reverse_decision",
        QrPhaseV1::CodReverseDotChunk => "cod_reverse_dot_chunk",
        QrPhaseV1::CodReverseUpdateChunk => "cod_reverse_update_chunk",
        QrPhaseV1::CodCopyChunk => "cod_copy_chunk",
        QrPhaseV1::CodScatterChunk => "cod_scatter_chunk",
    }
}
fn source_code(x: NativeDenseQrSourceCodeV1) -> &'static str {
    match x {
        NativeDenseQrSourceCodeV1::ForeignContext => "foreign_context",
        NativeDenseQrSourceCodeV1::WrongJob => "wrong_job",
        NativeDenseQrSourceCodeV1::WrongSource => "wrong_source",
        NativeDenseQrSourceCodeV1::Shape => "shape",
        NativeDenseQrSourceCodeV1::Invariant => "invariant",
        NativeDenseQrSourceCodeV1::RankCapacity => "rank_capacity",
    }
}
fn role_label(x: NativeDenseQrRoleV1) -> &'static str {
    match x {
        NativeDenseQrRoleV1::Packed => "packed",
        NativeDenseQrRoleV1::Tau => "tau",
        NativeDenseQrRoleV1::Permutation => "permutation",
        NativeDenseQrRoleV1::Scratch => "scratch",
        NativeDenseQrRoleV1::Residual => "residual",
        NativeDenseQrRoleV1::Output => "output",
    }
}
pub(crate) fn write_error(o: &mut impl Write, d: &DenseQrDiagnostic) -> fmt::Result {
    write_error_inner(o, d, None)?;
    o.write_char('}')
}
pub(crate) fn write_ranked_error(o: &mut impl Write, d: &DenseQrRankedDiagnostic) -> fmt::Result {
    write_error_inner(o, &d.common, d.rank_progress.as_ref())?;
    o.write_char('}')
}
fn write_error_inner(
    o: &mut impl Write,
    d: &DenseQrDiagnostic,
    progress: Option<&QrRankProgressV2>,
) -> fmt::Result {
    let e = &d.error;
    write!(
        o,
        "{{\"operation\":\"{}\",\"qr_factor_calls\":{},\"qr_solve_calls\":{},\"reserved_work\":{},\"requested_bytes\":",
        d.operation.label(),
        d.qr_factor_calls,
        d.qr_solve_calls,
        e.reserved_work
    )?;
    arr(o, &e.requested_bytes)?;
    o.write_str(",\"actual_capacity_bytes\":")?;
    caps(o, &e.actual_capacity_bytes)?;
    match &e.cause {
        NativeDenseQrCauseV1::Source { code, need, cap } => {
            write!(
                o,
                ",\"stage\":\"source\",\"code\":\"{}\",\"need\":",
                source_code(*code)
            )?;
            opt(o, *need)?;
            o.write_str(",\"cap\":")?;
            opt(o, *cap)?;
        }
        NativeDenseQrCauseV1::Ledger { role, phase, error } => {
            use super::native_lu_wire::{group_phase, ledger_code, ledger_error};
            write!(
                o,
                ",\"stage\":\"ledger\",\"code\":\"{}\",\"role\":",
                ledger_code(error.code)
            )?;
            txt(o, role.map(role_label))?;
            o.write_str(",\"phase\":")?;
            txt(o, phase.map(group_phase))?;
            o.write_str(",\"cause\":")?;
            ledger_error(o, error)?;
        }
        NativeDenseQrCauseV1::Lower(e) => {
            write!(
                o,
                ",\"stage\":\"lower\",\"code\":\"{}\",\"phase\":\"{}\",\"lower_stage\":\"{}\",\"physical_word\":",
                e.code,
                phase(e.phase),
                match e.stage {
                    QrStageV1::Factor => "factor",
                    QrStageV1::Solve => "solve",
                }
            )?;
            opt(o, e.physical_word)?;
            o.write_str(",\"row\":")?;
            opt(o, e.row)?;
            o.write_str(",\"col\":")?;
            opt(o, e.col)?;
            o.write_str(",\"pivot\":")?;
            opt(o, e.pivot)?;
            o.write_str(",\"rhs_col\":")?;
            opt(o, e.rhs_col)?;
            o.write_str(",\"term\":")?;
            opt(o, e.term)?;
            o.write_str(",\"lower_operation\":")?;
            txt(o, e.operation)?;
            o.write_str(",\"raw_word_bits\":")?;
            bits(o, e.raw_word)?;

            o.write_str(",\"counts_prefix\":")?;
            counts(o, &e.counts_prefix)?;
        }
    }
    if let Some(p) = progress {
        write!(
            o,
            r#","rank_progress":{{"completed_rank":{},"rank_tail_words":{},"rank_reason":"#,
            p.completed_rank, p.padded_words
        )?;
        txt(o, p.decision.map(|r| r.rank_reason.label()))?;
        o.write_str(r#","stopping_pivot_norm_bits":"#)?;
        bits(o, p.decision.and_then(|r| r.stopping_pivot_norm_bits))?;
        o.write_char('}')?;
    }
    Ok(())
}
pub(crate) fn write_cod_error(o: &mut impl Write, d: &DenseQrCodDiagnostic) -> fmt::Result {
    write_error_inner(o, &d.common, d.rank_progress.as_ref())?;
    write!(
        o,
        ",\"cod_factor_calls\":{},\"cod_solve_calls\":{},\"rank_capacity\":",
        d.cod_factor_calls, d.cod_solve_calls
    )?;
    opt(o, d.rank_capacity)?;
    if let Some(stage) = d.cod_stage {
        o.write_str(",\"cod_stage\":")?;
        txt(
            o,
            Some(match stage {
                NativeDenseQrCodStageV1::Factor => "factor",
                NativeDenseQrCodStageV1::Solve => "solve",
                NativeDenseQrCodStageV1::Repin => "repin",
            }),
        )?;
        o.write_str(",\"view_counts\":")?;
        if let Some(c) = &d.view_counts {
            views(o, c)?;
        } else {
            o.write_str("null")?;
        }
        o.write_str(",\"cod_counts\":")?;
        if let Some(c) = &d.cod_counts {
            cod_counts(o, c)?;
        } else {
            o.write_str("null")?;
        }
    }
    o.write_char('}')
}
