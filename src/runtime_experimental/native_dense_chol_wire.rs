//! Actual A04 dense Cholesky receipts and typed failures for the primary calc service.
use crate::matrix::chol_v1::{CholPhaseV1, CholStageV1, CholWideCountsV1};
use crate::resource_context_v1::ledger_v1::*;
use std::fmt::{self, Display, Write};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DenseCholOperation {
    Factor(NativeDenseCholFactorReceiptV1),
    Solve(NativeDenseCholSolveReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DenseCholAttempt {
    Factor,
    Solve,
    Repin,
}
impl DenseCholAttempt {
    fn label(self) -> &'static str {
        match self {
            Self::Factor => "factor",
            Self::Solve => "solve",
            Self::Repin => "repin",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DenseCholDiagnostic {
    pub operation: DenseCholAttempt,
    pub chol_factor_calls: usize,
    pub chol_solve_calls: usize,
    pub error: NativeDenseCholErrorV1,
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
fn descriptor(o: &mut impl Write, d: &NativeDenseCholDescriptorV1) -> fmt::Result {
    write!(
        o,
        "{{\"algorithm\":\"dense-chol-llt-v1\",\"profile\":\"ordinary-f64-v1\",\"shape\":[{},{}],\"source_owner_id\":",
        d.n, d.n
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
        ",\"scale_bits\":\"{:016x}\",\"threshold_bits\":\"{:016x}\",\"factor_owner_ids\":[",
        d.scale_bits, d.threshold_bits
    )?;
    owner(o, d.factor_owner_ids[0])?;
    o.write_str("],\"factor_capacity_bytes\":")?;
    arr(o, &d.factor_capacity_bytes)?;
    o.write_char('}')
}
macro_rules! fields{($o:expr,$p:expr,$($f:ident),+)=>{$(write!($o,concat!(",\"",stringify!($f),"\":{}"),$p.$f)?;)+};}
fn counts(o: &mut impl Write, p: &CholWideCountsV1) -> fmt::Result {
    write!(o, "{{\"owner_scan_words\":{}", p.owner_scan_words)?;
    fields!(
        o,
        p,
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
    write!(
        o,
        ",\"arithmetic\":{{\"normalize_divide\":{}",
        p.arithmetic.normalize_divide
    )?;
    fields!(
        o,
        p.arithmetic,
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
    o.write_str("}}")
}
pub(crate) fn write_operation(o: &mut impl Write, r: &DenseCholOperation) -> fmt::Result {
    match r {
        DenseCholOperation::Factor(f) => {
            o.write_str("{\"kind\":\"factor\",\"descriptor\":")?;
            descriptor(o, &f.descriptor)?;
            write!(o, ",\"reserved_work\":{},\"counts\":", f.reserved_work)?;
            counts(o, &f.counts)?;
            o.write_str(",\"requested_bytes\":")?;
            arr(o, &f.requested_bytes)?;
            o.write_str(",\"actual_capacity_bytes\":")?;
            arr(o, &f.actual_capacity_bytes)?;
        }
        DenseCholOperation::Solve(s) => {
            o.write_str("{\"kind\":\"solve\",\"factor\":")?;
            descriptor(o, &s.factor)?;
            o.write_str(",\"rhs_shape\":")?;
            arr(o, &s.rhs_shape)?;
            o.write_str(",\"rhs_owner_id\":")?;
            owner(o, s.rhs_owner_id)?;
            write!(
                o,
                ",\"rhs_capacity_bytes\":{},\"output_owner_id\":",
                s.rhs_capacity_bytes
            )?;
            owner(o, s.output_owner_id)?;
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
            arr(o, &s.actual_capacity_bytes)?;
        }
    }
    o.write_char('}')
}
fn phase(x: CholPhaseV1) -> &'static str {
    match x {
        CholPhaseV1::Entry => "entry",
        CholPhaseV1::Admission => "admission",
        CholPhaseV1::Admitted => "admitted",
        CholPhaseV1::ScanChunk => "scan_chunk",
        CholPhaseV1::SourceHeader => "source_header",
        CholPhaseV1::SourceColumnChunk => "source_column_chunk",
        CholPhaseV1::SourceFinalize => "source_finalize",
        CholPhaseV1::BeforeAlloc => "before_alloc",
        CholPhaseV1::PackLowerChunk => "pack_lower_chunk",
        CholPhaseV1::FactorCell => "factor_cell",
        CholPhaseV1::FactorDotChunk => "factor_dot_chunk",
        CholPhaseV1::FactorHeader => "factor_header",
        CholPhaseV1::PackedDigestColumnChunk => "packed_digest_column_chunk",
        CholPhaseV1::FactorFinalize => "factor_finalize",
        CholPhaseV1::NormalizeChunk => "normalize_chunk",
        CholPhaseV1::ForwardRow => "forward_row",
        CholPhaseV1::ForwardDotChunk => "forward_dot_chunk",
        CholPhaseV1::BackwardRow => "backward_row",
        CholPhaseV1::BackwardDotChunk => "backward_dot_chunk",
        CholPhaseV1::BeforeAdoptX => "before_adopt_x",
        CholPhaseV1::AfterAdoptX => "after_adopt_x",
        CholPhaseV1::Commit => "commit",
    }
}
fn source_code(x: NativeDenseCholSourceCodeV1) -> &'static str {
    match x {
        NativeDenseCholSourceCodeV1::ForeignContext => "foreign_context",
        NativeDenseCholSourceCodeV1::WrongJob => "wrong_job",
        NativeDenseCholSourceCodeV1::WrongSource => "wrong_source",
        NativeDenseCholSourceCodeV1::Shape => "shape",
        NativeDenseCholSourceCodeV1::Invariant => "invariant",
    }
}
fn role_label(x: NativeDenseCholRoleV1) -> &'static str {
    match x {
        NativeDenseCholRoleV1::Packed => "packed",
        NativeDenseCholRoleV1::Output => "output",
    }
}
pub(crate) fn write_error(o: &mut impl Write, d: &DenseCholDiagnostic) -> fmt::Result {
    let e = &d.error;
    write!(
        o,
        "{{\"operation\":\"{}\",\"chol_factor_calls\":{},\"chol_solve_calls\":{},\"reserved_work\":{},\"requested_bytes\":",
        d.operation.label(),
        d.chol_factor_calls,
        d.chol_solve_calls,
        e.reserved_work
    )?;
    arr(o, &e.requested_bytes)?;
    o.write_str(",\"actual_capacity_bytes\":")?;
    caps(o, &e.actual_capacity_bytes)?;
    match &e.cause {
        NativeDenseCholCauseV1::Source { code, need, cap } => {
            write!(
                o,
                ",\"stage\":\"source\",\"code\":\"{}\",\"need\":",
                source_code(*code)
            )?;
            opt(o, *need)?;
            o.write_str(",\"cap\":")?;
            opt(o, *cap)?;
        }
        NativeDenseCholCauseV1::Ledger { role, phase, error } => {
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
        NativeDenseCholCauseV1::Lower(e) => {
            write!(
                o,
                ",\"stage\":\"lower\",\"code\":\"{}\",\"phase\":\"{}\",\"lower_stage\":\"{}\",\"physical_word\":",
                e.code,
                phase(e.phase),
                match e.stage {
                    CholStageV1::Factor => "factor",
                    CholStageV1::Solve => "solve",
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
            o.write_str(",\"mirror_raw_word_bits\":")?;
            bits(o, e.mirror_raw_word)?;
            o.write_str(",\"scale_so_far_bits\":")?;
            bits(o, e.scale_so_far)?;
            o.write_str(",\"threshold_bits\":")?;
            bits(o, e.threshold_bits)?;
            o.write_str(",\"counts_prefix\":")?;
            counts(o, &e.counts_prefix)?;
        }
    }
    o.write_char('}')
}
