//! Actual A04 dense LU receipts and typed failures for the primary calc service.
use crate::matrix::factor_v1::{
    LuCountsPrefixV1, LuFactorCountsV1, LuPhaseV1, LuSolveCountsV1, LuStageV1,
};
use crate::resource_context_v1::ledger_v1::*;
use std::fmt::{self, Display, Write};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DenseLuOperation {
    Factor(NativeDenseLuFactorReceiptV1),
    Solve(NativeDenseLuSolveReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DenseLuAttempt {
    Factor,
    Solve,
    Repin,
}
impl DenseLuAttempt {
    fn label(self) -> &'static str {
        match self {
            Self::Factor => "factor",
            Self::Solve => "solve",
            Self::Repin => "repin",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DenseLuDiagnostic {
    pub operation: DenseLuAttempt,
    pub dense_factor_calls: usize,
    pub dense_solve_calls: usize,
    pub error: NativeDenseLuErrorV1,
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
fn descriptor(o: &mut impl Write, d: &NativeDenseLuDescriptorV1) -> fmt::Result {
    write!(
        o,
        "{{\"algorithm\":\"dense-lu-pp-suffix-v1\",\"profile\":\"ordinary-f64-v1\",\"shape\":[{},{}],\"source_owner_id\":",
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
        ",\"scale_bits\":\"{:016x}\",\"eps_bits\":\"{:016x}\",\"factor_owner_ids\":[",
        d.scale_bits, d.eps_bits
    )?;
    owner(o, d.factor_owner_ids[0])?;
    o.write_char(',')?;
    owner(o, d.factor_owner_ids[1])?;
    o.write_str("],\"factor_capacity_bytes\":")?;
    arr(o, &d.factor_capacity_bytes)?;
    o.write_char('}')
}
macro_rules! fields{($o:expr,$p:expr,$($f:ident),+)=>{$(write!($o,concat!(",\"",stringify!($f),"\":{}"),$p.$f)?;)+};}
fn factor_counts(o: &mut impl Write, p: &LuFactorCountsV1) -> fmt::Result {
    write!(
        o,
        "{{\"full_source_scan_words\":{}",
        p.full_source_scan_words
    )?;
    fields!(
        o,
        p,
        source_visible_scale_words,
        normalization_attempts,
        normalized_coefficients,
        pivot_search_comparisons,
        pivots_completed,
        pivot_active_growth_checks,
        pivot_suffix_swaps,
        multiplier_divisions,
        coefficient_products,
        coefficient_subtractions,
        coefficient_growth_checks,
        affine_reads,
        polls,
        source_hash_bytes,
        factor_hash_bytes,
        packed_capacity_bytes,
        pivot_capacity_bytes
    );
    o.write_char('}')
}
fn solve_counts(o: &mut impl Write, p: &LuSolveCountsV1) -> fmt::Result {
    write!(o, "{{\"full_rhs_scan_words\":{}", p.full_rhs_scan_words)?;
    fields!(
        o,
        p,
        rhs_normalization_attempts,
        normalized_rhs_words,
        forward_pivots_completed,
        forward_row_swaps,
        forward_products,
        forward_subtractions,
        back_products,
        back_adds,
        back_numerator_subtractions,
        back_divisions,
        back_rows_completed,
        affine_reads,
        polls,
        output_capacity_bytes,
        output_adopt_finite_scan,
        output_adoptions
    );
    o.write_char('}')
}
pub(crate) fn write_operation(o: &mut impl Write, r: &DenseLuOperation) -> fmt::Result {
    match r {
        DenseLuOperation::Factor(f) => {
            o.write_str("{\"kind\":\"factor\",\"descriptor\":")?;
            descriptor(o, &f.descriptor)?;
            write!(o, ",\"reserved_work\":{},\"counts\":", f.reserved_work)?;
            factor_counts(o, &f.counts)?;
            o.write_str(",\"requested_bytes\":")?;
            arr(o, &f.requested_bytes)?;
            o.write_str(",\"actual_capacity_bytes\":")?;
            arr(o, &f.actual_capacity_bytes)?;
        }
        DenseLuOperation::Solve(s) => {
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
            solve_counts(o, &s.counts)?;
            o.write_str(",\"requested_bytes\":")?;
            arr(o, &s.requested_bytes)?;
            o.write_str(",\"actual_capacity_bytes\":")?;
            arr(o, &s.actual_capacity_bytes)?;
        }
    }
    o.write_char('}')
}
fn phase(x: LuPhaseV1) -> &'static str {
    match x {
        LuPhaseV1::Entry => "entry",
        LuPhaseV1::Admission => "admission",
        LuPhaseV1::Admitted => "admitted",
        LuPhaseV1::ScanChunk => "scan_chunk",
        LuPhaseV1::SourceColumn => "source_column",
        LuPhaseV1::PackRow => "pack_row",
        LuPhaseV1::Pivot => "pivot",
        LuPhaseV1::Eliminate => "eliminate",
        LuPhaseV1::DigestRow => "digest_row",
        LuPhaseV1::NormalizeColumn => "normalize_column",
        LuPhaseV1::ForwardPivot => "forward_pivot",
        LuPhaseV1::BackRow => "back_row",
        LuPhaseV1::BeforeAdopt => "before_adopt",
        LuPhaseV1::Commit => "commit",
    }
}
fn source_code(x: NativeDenseLuSourceCodeV1) -> &'static str {
    match x {
        NativeDenseLuSourceCodeV1::ForeignContext => "foreign_context",
        NativeDenseLuSourceCodeV1::WrongJob => "wrong_job",
        NativeDenseLuSourceCodeV1::WrongSource => "wrong_source",
        NativeDenseLuSourceCodeV1::Shape => "shape",
        NativeDenseLuSourceCodeV1::Invariant => "invariant",
    }
}
fn role_label(x: NativeDenseLuRoleV1) -> &'static str {
    match x {
        NativeDenseLuRoleV1::Packed => "packed",
        NativeDenseLuRoleV1::Pivots => "pivots",
        NativeDenseLuRoleV1::Output => "output",
    }
}
pub(crate) fn write_error(o: &mut impl Write, d: &DenseLuDiagnostic) -> fmt::Result {
    let e = &d.error;
    write!(
        o,
        "{{\"operation\":\"{}\",\"dense_factor_calls\":{},\"dense_solve_calls\":{},\"reserved_work\":{},\"requested_bytes\":",
        d.operation.label(),
        d.dense_factor_calls,
        d.dense_solve_calls,
        e.reserved_work
    )?;
    arr(o, &e.requested_bytes)?;
    o.write_str(",\"actual_capacity_bytes\":")?;
    caps(o, &e.actual_capacity_bytes)?;
    match &e.cause {
        NativeDenseLuCauseV1::Source { code, need, cap } => {
            write!(
                o,
                ",\"stage\":\"source\",\"code\":\"{}\",\"need\":",
                source_code(*code)
            )?;
            opt(o, *need)?;
            o.write_str(",\"cap\":")?;
            opt(o, *cap)?;
        }
        NativeDenseLuCauseV1::Ledger { role, phase, error } => {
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
        NativeDenseLuCauseV1::Lower(e) => {
            write!(
                o,
                ",\"stage\":\"lower\",\"code\":\"{}\",\"phase\":\"{}\",\"lower_stage\":\"{}\",\"physical_word\":",
                e.code,
                phase(e.phase),
                match e.stage {
                    LuStageV1::Factor => "factor",
                    LuStageV1::Solve => "solve",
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
            match &e.counts_prefix {
                LuCountsPrefixV1::Factor(p) => factor_counts(o, p)?,
                LuCountsPrefixV1::Solve(p) => solve_counts(o, p)?,
            }
        }
    }
    o.write_char('}')
}
