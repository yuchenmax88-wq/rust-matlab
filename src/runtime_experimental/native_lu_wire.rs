//! Exact typed LU receipts; one serializer shared by inline/file product output.
use crate::resource_context_v1::ledger_v1::*;
use crate::resource_context_v1::{ResourceFactKindV1, ResourcePolicyErrorCodeV1};
use std::fmt::{self, Display, Write};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LuOperation {
    Factor(NativeCscLuFactorReceiptV1),
    Solve(NativeCscLuSolveReceiptV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LuAttempt {
    Factor,
    Solve,
    Repin,
}
impl LuAttempt {
    fn label(self) -> &'static str {
        match self {
            Self::Factor => "factor",
            Self::Solve => "solve",
            Self::Repin => "repin",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LuDiagnostic {
    pub operation: LuAttempt,
    pub factor_calls: usize,
    pub solve_calls: usize,
    pub error: NativeCscLuErrorV1,
}
fn opt<T: Display>(o: &mut impl Write, x: Option<T>) -> fmt::Result {
    if let Some(v) = x {
        write!(o, "{v}")
    } else {
        o.write_str("null")
    }
}
fn text(o: &mut impl Write, x: Option<&str>) -> fmt::Result {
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
fn array<T: Display>(o: &mut impl Write, x: &[T]) -> fmt::Result {
    o.write_char('[')?;
    for (i, v) in x.iter().enumerate() {
        if i != 0 {
            o.write_char(',')?;
        }
        write!(o, "{v}")?;
    }
    o.write_char(']')
}
fn capacities(o: &mut impl Write, x: &[Option<u64>]) -> fmt::Result {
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
fn source(o: &mut impl Write, d: &NativeCscDescriptorV1) -> fmt::Result {
    write!(
        o,
        "{{\"shape\":{{\"rows\":{},\"cols\":{}}},\"logical_elements\":{},\"nnz\":{},\"logical_storage_bytes\":{},\"ptr_owner\":",
        d.shape.rows, d.shape.cols, d.logical_elements, d.nnz, d.logical_storage_bytes
    )?;
    owner(o, d.ptr_owner)?;
    o.write_str(",\"row_owner\":")?;
    owner(o, d.row_owner)?;
    o.write_str(",\"value_owner\":")?;
    owner(o, d.value_owner)?;
    write!(
        o,
        ",\"ptr_capacity_bytes\":{},\"row_capacity_bytes\":{},\"value_capacity_bytes\":{},\"distinct_backing_bytes\":{}}}",
        d.ptr_capacity_bytes,
        d.row_capacity_bytes,
        d.value_capacity_bytes,
        d.distinct_backing_bytes
    )
}
fn factor_policy(o: &mut impl Write, p: NativeCscLuPolicyV1) -> fmt::Result {
    write!(
        o,
        "{{\"backend\":\"{}\",\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{}}}",
        backend(p.backend),
        profile(p.profile),
        scaling(p.scaling),
        p.fill_slots
    )
}
fn descriptor(o: &mut impl Write, d: &NativeCscLuDescriptorV1) -> fmt::Result {
    o.write_str("{\"source\":")?;
    source(o, &d.source)?;
    o.write_str(",\"policy\":")?;
    factor_policy(o, d.policy)?;
    let (k, p) = match d.rank {
        NativeCscLuRankEvidenceV1::NumericalOnly { pivots } => ("numerical_only", pivots),
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots } => ("proven_non_singular", pivots),
    };
    write!(
        o,
        ",\"placements\":{},\"fill_insertions\":{},\"pivots\":{},\"rank\":{{\"kind\":\"{k}\",\"pivots\":{p}}},\"factor_owner_ids\":[",
        d.placements, d.fill_insertions, d.pivots
    )?;
    owner(o, d.factor_owner_ids[0])?;
    o.write_char(',')?;
    owner(o, d.factor_owner_ids[1])?;
    o.write_str("],\"factor_capacity_bytes\":")?;
    array(o, &d.factor_capacity_bytes)?;
    o.write_char('}')
}
fn work(o: &mut impl Write, w: &WorkPrepayReceiptV1) -> fmt::Result {
    write!(
        o,
        "{{\"prepaid\":{},\"authorized\":{},\"unused\":{},\"actions\":{},\"refills\":{},\"barriers\":{}}}",
        w.prepaid, w.authorized, w.unused, w.actions, w.refills, w.barriers
    )
}
fn ratio(o: &mut impl Write, r: &NativeCscLuRatioV1) -> fmt::Result {
    write!(
        o,
        "{{\"row\":{},\"numerator_mantissa\":{},\"denominator_mantissa\":{},\"numerator_exponent\":{},\"denominator_exponent\":{}}}",
        r.row,
        r.numerator_mantissa,
        r.denominator_mantissa,
        r.numerator_exponent,
        r.denominator_exponent
    )
}
fn evidence(o: &mut impl Write, a: &NativeCscLuAuditEvidenceV1) -> fmt::Result {
    match a {
        NativeCscLuAuditEvidenceV1::Rounded { row, ratio_bits } => write!(
            o,
            "{{\"kind\":\"rounded\",\"row\":{row},\"ratio_bits\":\"{ratio_bits:016x}\"}}"
        ),
        NativeCscLuAuditEvidenceV1::Exact { lower, upper } => {
            o.write_str("{\"kind\":\"exact\",\"lower\":")?;
            ratio(o, lower)?;
            o.write_str(",\"upper\":")?;
            ratio(o, upper)?;
            o.write_char('}')
        }
    }
}
fn solve_policy(o: &mut impl Write, p: NativeCscLuSolvePolicyV1) -> fmt::Result {
    write!(
        o,
        "{{\"audit\":\"{}\",\"relative_tolerance_bits\":\"{:016x}\"}}",
        audit(p.audit),
        p.relative_tolerance_bits
    )
}
macro_rules! fields {
    ($o:expr,$p:expr,$($f:ident),+)=>{$(write!($o,concat!(",\"",stringify!($f),"\":{}"),$p.$f)?;)+};
}
fn factor_progress(o: &mut impl Write, p: &NativeCscLuFactorProgressV1, tag: bool) -> fmt::Result {
    o.write_char('{')?;
    if tag {
        o.write_str("\"kind\":\"factor\",")?;
    }
    o.write_str("\"initialized\":")?;
    array(o, &p.initialized)?;
    fields!(
        o,
        p,
        scaling_columns,
        scaling_entries,
        scaled_rows,
        ingest_columns,
        ingested,
        pivot_scans,
        eliminate_scans,
        multipliers,
        map_visits,
        update_visits,
        updates,
        fill_insertions,
        pivots
    );
    o.write_char('}')
}
fn solve_progress(o: &mut impl Write, p: &NativeCscLuSolveProgressV1, tag: bool) -> fmt::Result {
    o.write_char('{')?;
    if tag {
        o.write_str("\"kind\":\"solve\",")?;
    }
    write!(o, "\"forward_rows\":{}", p.forward_rows)?;
    fields!(
        o,
        p,
        forward_visits,
        forward_terms,
        backward_rows,
        backward_visits,
        backward_terms,
        plan_initialized,
        plan_count_columns,
        plan_count_entries,
        plan_prefix_rows,
        plan_emit_columns,
        plan_emit_entries,
        plan_verify_rows,
        audited_rows,
        audit_terms
    );
    o.write_char('}')
}
pub(crate) fn write_operation(o: &mut impl Write, r: &LuOperation) -> fmt::Result {
    match r {
        LuOperation::Factor(f) => {
            o.write_str("{\"kind\":\"factor\",\"descriptor\":")?;
            descriptor(o, &f.descriptor)?;
            o.write_str(",\"progress\":")?;
            factor_progress(o, &f.progress, false)?;
            o.write_str(",\"lengths\":")?;
            array(o, &f.lengths)?;
            o.write_str(",\"requested_bytes\":")?;
            array(o, &f.requested_bytes)?;
            o.write_str(",\"actual_capacity_bytes\":")?;
            capacities(o, &f.actual_capacity_bytes)?;
            o.write_str(",\"work\":")?;
            work(o, &f.work)?;
        }
        LuOperation::Solve(s) => {
            o.write_str("{\"kind\":\"solve\",\"factor\":")?;
            descriptor(o, &s.factor)?;
            o.write_str(",\"rhs_owner_id\":")?;
            owner(o, s.rhs_owner_id)?;
            o.write_str(",\"output_owner_id\":")?;
            owner(o, s.output_owner_id)?;
            write!(
                o,
                ",\"output_capacity_bytes\":{},\"distinct_input_bytes\":{},\"policy\":",
                s.output_capacity_bytes, s.distinct_input_bytes
            )?;
            solve_policy(o, s.policy)?;
            o.write_str(",\"audit\":")?;
            evidence(o, &s.audit)?;
            o.write_str(",\"progress\":")?;
            solve_progress(o, &s.progress, false)?;
            o.write_str(",\"lengths\":")?;
            array(o, &s.lengths)?;
            o.write_str(",\"requested_bytes\":")?;
            array(o, &s.requested_bytes)?;
            o.write_str(",\"actual_capacity_bytes\":")?;
            array(o, &s.actual_capacity_bytes)?;
            o.write_str(",\"work\":")?;
            work(o, &s.work)?;
        }
    }
    o.write_char('}')
}
fn site(
    o: &mut impl Write,
    row: Option<u64>,
    column: Option<u64>,
    slot: Option<u64>,
    index: Option<u64>,
) -> fmt::Result {
    o.write_str("{\"row\":")?;
    opt(o, row)?;
    o.write_str(",\"column\":")?;
    opt(o, column)?;
    o.write_str(",\"slot\":")?;
    opt(o, slot)?;
    o.write_str(",\"index\":")?;
    opt(o, index)?;
    o.write_char('}')
}
fn defect_site(o: &mut impl Write, s: NativeCscDefectSiteV1) -> fmt::Result {
    site(o, s.row, s.column, s.slot, s.index)
}
pub(crate) fn ledger_error(o: &mut impl Write, e: &ResourceLedgerErrorV1) -> fmt::Result {
    write!(o, "{{\"code\":\"{}\",\"dimension\":", ledger_code(e.code))?;
    text(o, e.dimension.map(dimension))?;
    o.write_str(",\"layer\":")?;
    text(o, e.layer.map(layer))?;
    o.write_str(",\"need\":")?;
    opt(o, e.need)?;
    o.write_str(",\"cap\":")?;
    opt(o, e.cap)?;
    o.write_str(",\"requested_capacity\":")?;
    opt(o, e.requested_capacity)?;
    o.write_str(",\"actual_capacity\":")?;
    opt(o, e.actual_capacity)?;
    o.write_str(",\"policy_error\":")?;
    if let Some(p) = e.policy_error {
        write!(o, "{{\"code\":\"{}\",\"fact\":", policy_code(p.code))?;
        text(o, p.fact.map(fact))?;
        o.write_char('}')?;
    } else {
        o.write_str("null")?;
    }
    o.write_char('}')
}
fn defect_cause(o: &mut impl Write, c: &NativeCscDefectCauseV1) -> fmt::Result {
    match c {
        NativeCscDefectCauseV1::Input {
            operand,
            code,
            site,
            raw_word,
            need,
            cap,
        } => {
            write!(
                o,
                "{{\"kind\":\"input\",\"operand\":\"{}\",\"code\":\"{}\",\"site\":",
                defect_operand(*operand),
                defect_input(*code)
            )?;
            defect_site(o, *site)?;
            o.write_str(",\"raw_word\":")?;
            bits(o, *raw_word)?;
            o.write_str(",\"need\":")?;
            opt(o, *need)?;
            o.write_str(",\"cap\":")?;
            opt(o, *cap)?;
        }
        NativeCscDefectCauseV1::Ledger {
            role,
            phase,
            site,
            error,
        } => {
            o.write_str("{\"kind\":\"ledger\",\"role\":")?;
            text(o, role.map(defect_role))?;
            o.write_str(",\"phase\":")?;
            text(o, phase.map(group_phase))?;
            o.write_str(",\"site\":")?;
            defect_site(o, *site)?;
            o.write_str(",\"error\":")?;
            ledger_error(o, error)?;
        }
        NativeCscDefectCauseV1::Numeric { code, site } => {
            write!(
                o,
                "{{\"kind\":\"numeric\",\"code\":\"{}\",\"site\":",
                defect_numeric(*code)
            )?;
            defect_site(o, *site)?;
        }
    }
    o.write_char('}')
}
fn cause(o: &mut impl Write, c: &NativeCscLuCauseV1) -> fmt::Result {
    match c {
        NativeCscLuCauseV1::Input {
            code,
            raw_word,
            need,
            cap,
        } => {
            write!(
                o,
                "{{\"kind\":\"input\",\"code\":\"{}\",\"raw_word\":",
                failure(*code)
            )?;
            bits(o, *raw_word)?;
            o.write_str(",\"need\":")?;
            opt(o, *need)?;
            o.write_str(",\"cap\":")?;
            opt(o, *cap)?;
        }
        NativeCscLuCauseV1::Numeric {
            code,
            raw_word,
            bound_bits,
        } => {
            write!(
                o,
                "{{\"kind\":\"numeric\",\"code\":\"{}\",\"raw_word\":",
                failure(*code)
            )?;
            bits(o, *raw_word)?;
            o.write_str(",\"bound_bits\":")?;
            if let Some(b) = bound_bits {
                write!(o, "[\"{:016x}\",\"{:016x}\"]", b[0], b[1])?;
            } else {
                o.write_str("null")?;
            }
        }
        NativeCscLuCauseV1::Ledger { role, phase, error } => {
            o.write_str("{\"kind\":\"ledger\",\"role\":")?;
            text(o, role.map(lu_role))?;
            o.write_str(",\"phase\":")?;
            text(o, phase.map(group_phase))?;
            o.write_str(",\"error\":")?;
            ledger_error(o, error)?;
        }
        NativeCscLuCauseV1::Defect { stage, cause } => {
            write!(
                o,
                "{{\"kind\":\"defect\",\"stage\":\"{}\",\"cause\":",
                defect_stage(*stage)
            )?;
            defect_cause(o, cause)?;
        }
        NativeCscLuCauseV1::Residual {
            evidence: e,
            tolerance_bits,
        } => {
            o.write_str("{\"kind\":\"residual\",\"evidence\":")?;
            evidence(o, e)?;
            write!(o, ",\"tolerance_bits\":\"{tolerance_bits:016x}\"")?;
        }
    }
    o.write_char('}')
}
pub(crate) fn write_error(o: &mut impl Write, d: &LuDiagnostic) -> fmt::Result {
    let e = &d.error;
    write!(
        o,
        "{{\"operation\":\"{}\",\"factor_calls\":{},\"solve_calls\":{},\"stage\":\"{}\",\"site\":",
        d.operation.label(),
        d.factor_calls,
        d.solve_calls,
        stage(e.stage)
    )?;
    site(o, e.site.row, e.site.column, e.site.slot, e.site.index)?;
    o.write_str(",\"cause\":")?;
    cause(o, &e.cause)?;
    o.write_str(",\"progress\":")?;
    match &e.progress {
        NativeCscLuProgressV1::Factor(p) => factor_progress(o, p, true)?,
        NativeCscLuProgressV1::Solve(p) => solve_progress(o, p, true)?,
    }
    o.write_str(",\"lengths\":")?;
    array(o, &e.lengths)?;
    o.write_str(",\"requested_bytes\":")?;
    array(o, &e.requested_bytes)?;
    o.write_str(",\"actual_capacity_bytes\":")?;
    capacities(o, &e.actual_capacity_bytes)?;
    o.write_str(",\"work\":")?;
    work(o, &e.work)?;
    o.write_char('}')
}
fn backend(x: NativeCscLuBackendV1) -> &'static str {
    match x {
        NativeCscLuBackendV1::NativeRowPivotV1 => "native_row_pivot_v1",
    }
}
fn profile(x: NativeCscLuProfileV1) -> &'static str {
    match x {
        NativeCscLuProfileV1::OrdinaryF64 => "ordinary_f64",
        NativeCscLuProfileV1::CertifiedPivots => "certified_pivots",
    }
}
fn scaling(x: NativeCscLuScalingV1) -> &'static str {
    match x {
        NativeCscLuScalingV1::None => "none",
        NativeCscLuScalingV1::ExactPowerOfTwoRows => "exact_power_of_two_rows",
    }
}
fn audit(x: NativeCscLuAuditV1) -> &'static str {
    match x {
        NativeCscLuAuditV1::RoundedComponentwise => "rounded_componentwise",
        NativeCscLuAuditV1::ExactComponentwise => "exact_componentwise",
    }
}
fn stage(x: NativeCscLuStageV1) -> &'static str {
    match x {
        NativeCscLuStageV1::Bind => "bind",
        NativeCscLuStageV1::Validate => "validate",
        NativeCscLuStageV1::Metadata => "metadata",
        NativeCscLuStageV1::Admit => "admit",
        NativeCscLuStageV1::Allocate => "allocate",
        NativeCscLuStageV1::Initialize => "initialize",
        NativeCscLuStageV1::ScaleScan => "scale_scan",
        NativeCscLuStageV1::ScaleRow => "scale_row",
        NativeCscLuStageV1::Ingest => "ingest",
        NativeCscLuStageV1::PivotStart => "pivot_start",
        NativeCscLuStageV1::PivotScan => "pivot_scan",
        NativeCscLuStageV1::PivotRecord => "pivot_record",
        NativeCscLuStageV1::EliminateScan => "eliminate_scan",
        NativeCscLuStageV1::Multiplier => "multiplier",
        NativeCscLuStageV1::MapRow => "map_row",
        NativeCscLuStageV1::UpdateVisit => "update_visit",
        NativeCscLuStageV1::UpdateValue => "update_value",
        NativeCscLuStageV1::InsertFill => "insert_fill",
        NativeCscLuStageV1::Finalize => "finalize",
        NativeCscLuStageV1::Forward => "forward",
        NativeCscLuStageV1::Backward => "backward",
        NativeCscLuStageV1::AuditPlan => "audit_plan",
        NativeCscLuStageV1::AuditRows => "audit_rows",
        NativeCscLuStageV1::ScratchRelease => "scratch_release",
        NativeCscLuStageV1::Seal => "seal",
        NativeCscLuStageV1::Prepare => "prepare",
        NativeCscLuStageV1::Commit => "commit",
    }
}
fn failure(x: NativeCscLuFailureCodeV1) -> &'static str {
    match x {
        NativeCscLuFailureCodeV1::ForeignContext => "foreign_context",
        NativeCscLuFailureCodeV1::WrongJob => "wrong_job",
        NativeCscLuFailureCodeV1::WrongSource => "wrong_source",
        NativeCscLuFailureCodeV1::Shape => "shape",
        NativeCscLuFailureCodeV1::Capacity => "capacity",
        NativeCscLuFailureCodeV1::Overflow => "overflow",
        NativeCscLuFailureCodeV1::InvalidTolerance => "invalid_tolerance",
        NativeCscLuFailureCodeV1::NonFinite => "non_finite",
        NativeCscLuFailureCodeV1::NumericalPivotUnavailable => "numerical_pivot_unavailable",
        NativeCscLuFailureCodeV1::SingularZeroColumn => "singular_zero_column",
        NativeCscLuFailureCodeV1::UnprovenPivot => "unproven_pivot",
        NativeCscLuFailureCodeV1::NumericArithmetic => "numeric_arithmetic",
        NativeCscLuFailureCodeV1::ScaleArithmetic => "scale_arithmetic",
        NativeCscLuFailureCodeV1::FillLimit => "fill_limit",
        NativeCscLuFailureCodeV1::AuditArithmetic => "audit_arithmetic",
        NativeCscLuFailureCodeV1::ResidualRejected => "residual_rejected",
        NativeCscLuFailureCodeV1::Invariant => "invariant",
    }
}
fn lu_role(x: NativeCscLuRoleV1) -> &'static str {
    match x {
        NativeCscLuRoleV1::FactorIndex => "factor_index",
        NativeCscLuRoleV1::FactorValue => "factor_value",
        NativeCscLuRoleV1::EliminateIndex => "eliminate_index",
        NativeCscLuRoleV1::IntervalValues => "interval_values",
        NativeCscLuRoleV1::Output => "output",
        NativeCscLuRoleV1::RowPlan => "row_plan",
    }
}
pub(crate) fn group_phase(x: GroupPhaseV1) -> &'static str {
    match x {
        GroupPhaseV1::Entry => "entry",
        GroupPhaseV1::Admission => "admission",
        GroupPhaseV1::Native => "native",
        GroupPhaseV1::Actual => "actual",
        GroupPhaseV1::Initialize => "initialize",
        GroupPhaseV1::ReleaseScratch => "release_scratch",
        GroupPhaseV1::PrepareShell => "prepare_shell",
        GroupPhaseV1::Commit => "commit",
    }
}
fn defect_stage(x: NativeCscDefectStageV1) -> &'static str {
    match x {
        NativeCscDefectStageV1::Bind => "bind",
        NativeCscDefectStageV1::Validate => "validate",
        NativeCscDefectStageV1::Layout => "layout",
        NativeCscDefectStageV1::Admit => "admit",
        NativeCscDefectStageV1::Allocate => "allocate",
        NativeCscDefectStageV1::PlanInit => "plan_init",
        NativeCscDefectStageV1::PlanCount => "plan_count",
        NativeCscDefectStageV1::PlanPrefix => "plan_prefix",
        NativeCscDefectStageV1::PlanEmit => "plan_emit",
        NativeCscDefectStageV1::PlanVerify => "plan_verify",
        NativeCscDefectStageV1::RowInit => "row_init",
        NativeCscDefectStageV1::RowTerm => "row_term",
        NativeCscDefectStageV1::RowFinalize => "row_finalize",
        NativeCscDefectStageV1::RowEmit => "row_emit",
        NativeCscDefectStageV1::Seal => "seal",
        NativeCscDefectStageV1::ScratchRelease => "scratch_release",
        NativeCscDefectStageV1::OutputPrepare => "output_prepare",
        NativeCscDefectStageV1::Commit => "commit",
    }
}
fn defect_operand(x: NativeCscDefectOperandV1) -> &'static str {
    match x {
        NativeCscDefectOperandV1::Pointer => "pointer",
        NativeCscDefectOperandV1::RowIndex => "row_index",
        NativeCscDefectOperandV1::Values => "values",
        NativeCscDefectOperandV1::B => "b",
        NativeCscDefectOperandV1::X => "x",
        NativeCscDefectOperandV1::Plan => "plan",
        NativeCscDefectOperandV1::Output => "output",
    }
}
fn defect_input(x: NativeCscDefectInputCodeV1) -> &'static str {
    match x {
        NativeCscDefectInputCodeV1::ForeignContext => "foreign_context",
        NativeCscDefectInputCodeV1::WrongJob => "wrong_job",
        NativeCscDefectInputCodeV1::Shape => "shape",
        NativeCscDefectInputCodeV1::Representation => "representation",
        NativeCscDefectInputCodeV1::NonFinite => "non_finite",
        NativeCscDefectInputCodeV1::Invariant => "invariant",
    }
}
fn defect_numeric(x: NativeCscDefectNumericCodeV1) -> &'static str {
    match x {
        NativeCscDefectNumericCodeV1::DefectBelowRange => "defect_below_range",
        NativeCscDefectNumericCodeV1::DefectAboveRange => "defect_above_range",
        NativeCscDefectNumericCodeV1::Invariant => "invariant",
    }
}
fn defect_role(x: NativeCscDefectRoleV1) -> &'static str {
    match x {
        NativeCscDefectRoleV1::RowPlan => "row_plan",
        NativeCscDefectRoleV1::PackedRows => "packed_rows",
    }
}
pub(crate) fn ledger_code(x: ResourceLedgerCodeV1) -> &'static str {
    match x {
        ResourceLedgerCodeV1::Policy => "policy",
        ResourceLedgerCodeV1::Cancelled => "cancelled",
        ResourceLedgerCodeV1::Unavailable => "unavailable",
        ResourceLedgerCodeV1::ForeignOwner => "foreign_owner",
        ResourceLedgerCodeV1::StaleToken => "stale_token",
        ResourceLedgerCodeV1::Closed => "closed",
        ResourceLedgerCodeV1::InvalidRequest => "invalid_request",
        ResourceLedgerCodeV1::Representation => "representation",
        ResourceLedgerCodeV1::Overflow => "overflow",
        ResourceLedgerCodeV1::MetadataLimit => "metadata_limit",
        ResourceLedgerCodeV1::ResidentLimit => "resident_limit",
        ResourceLedgerCodeV1::HeadroomLimit => "headroom_limit",
        ResourceLedgerCodeV1::PayloadLimit => "payload_limit",
        ResourceLedgerCodeV1::WorkLimit => "work_limit",
        ResourceLedgerCodeV1::DiskLimit => "disk_limit",
        ResourceLedgerCodeV1::WorkerLimit => "worker_limit",
        ResourceLedgerCodeV1::Alloc => "alloc",
        ResourceLedgerCodeV1::Capacity => "capacity",
    }
}
fn dimension(x: ResourceLedgerDimensionV1) -> &'static str {
    match x {
        ResourceLedgerDimensionV1::MetadataBytes => "metadata_bytes",
        ResourceLedgerDimensionV1::JobSlots => "job_slots",
        ResourceLedgerDimensionV1::OwnerSlots => "owner_slots",
        ResourceLedgerDimensionV1::ReservationSlots => "reservation_slots",
        ResourceLedgerDimensionV1::PinSlots => "pin_slots",
        ResourceLedgerDimensionV1::ResidentBytes => "resident_bytes",
        ResourceLedgerDimensionV1::HostAdditionalBytes => "host_additional_bytes",
        ResourceLedgerDimensionV1::PayloadBytes => "payload_bytes",
        ResourceLedgerDimensionV1::WorkCredits => "work_credits",
        ResourceLedgerDimensionV1::DiskBytes => "disk_bytes",
        ResourceLedgerDimensionV1::DiskAdditionalBytes => "disk_additional_bytes",
        ResourceLedgerDimensionV1::Workers => "workers",
    }
}
fn layer(x: ResourceLedgerLayerV1) -> &'static str {
    match x {
        ResourceLedgerLayerV1::Context => "context",
        ResourceLedgerLayerV1::Job => "job",
        ResourceLedgerLayerV1::Observed => "observed",
        ResourceLedgerLayerV1::Metadata => "metadata",
    }
}
fn policy_code(x: ResourcePolicyErrorCodeV1) -> &'static str {
    match x {
        ResourcePolicyErrorCodeV1::UnknownFact => "unknown_fact",
        ResourcePolicyErrorCodeV1::RequiredFactNotApplicable => "required_fact_not_applicable",
        ResourcePolicyErrorCodeV1::NoApplicableHostFact => "no_applicable_host_fact",
    }
}
fn fact(x: ResourceFactKindV1) -> &'static str {
    match x {
        ResourceFactKindV1::AddressRemaining => "address_remaining",
        ResourceFactKindV1::ProcessGroupRemaining => "process_group_remaining",
        ResourceFactKindV1::CommitRemaining => "commit_remaining",
        ResourceFactKindV1::PhysicalAvailable => "physical_available",
        ResourceFactKindV1::DiskAvailable => "disk_available",
        ResourceFactKindV1::WorkersAvailable => "workers_available",
    }
}
