//! Shared actual general sparse descriptor wire, used by timed and adaptive carriers.
use super::adaptive_observation::{bits, owners};
use super::*;
pub(super) fn profile(p: NativeCscLuProfileV1) -> &'static str {
    match p {
        NativeCscLuProfileV1::OrdinaryF64 => "ordinary_f64",
        NativeCscLuProfileV1::CertifiedPivots => "certified_pivots",
    }
}
pub(super) fn scaling(p: NativeCscLuScalingV1) -> &'static str {
    match p {
        NativeCscLuScalingV1::None => "none",
        NativeCscLuScalingV1::ExactPowerOfTwoRows => "exact_power_of_two_rows",
    }
}
pub(super) fn audit_label(p: NativeCscLuAuditV1) -> &'static str {
    match p {
        NativeCscLuAuditV1::RoundedComponentwise => "rounded_componentwise",
        NativeCscLuAuditV1::ExactComponentwise => "exact_componentwise",
    }
}
pub(super) fn policy_object(l: &mut Line, p: &NativeMnaGeneralLinearPolicyV1) -> fmt::Result {
    write!(
        l,
        ",\"linear_policy\":{{\"backend\":\"native_row_pivot_v1\",\"correction\":{{\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{}}},\"solve\":{{\"audit\":\"{}\",\"relative_tolerance_bits\":",
        profile(p.correction.profile),
        scaling(p.correction.scaling),
        p.correction.fill_slots,
        audit_label(p.solve.audit)
    )?;
    bits(l, p.solve.relative_tolerance_bits)?;
    write!(
        l,
        "}},\"terminal\":{{\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{}}}}}",
        profile(p.terminal.profile),
        scaling(p.terminal.scaling),
        p.terminal.fill_slots
    )
}
pub(super) fn factor_descriptor_line(
    l: &mut Line,
    d: &NativeCscLuDescriptorV1,
    work: &WorkPrepayReceiptV1,
) -> fmt::Result {
    write!(l, "{{\"source_nnz\":{},\"source_owners\":", d.source.nnz)?;
    owners(
        l,
        &[d.source.ptr_owner, d.source.row_owner, d.source.value_owner],
    )?;
    let (rank, pivots) = match d.rank {
        NativeCscLuRankEvidenceV1::NumericalOnly { pivots } => ("numerical_only", pivots),
        NativeCscLuRankEvidenceV1::ProvenNonSingular { pivots } => ("proven_non_singular", pivots),
    };
    write!(
        l,
        ",\"profile\":\"{}\",\"scaling\":\"{}\",\"fill_slots\":{},\"placements\":{},\"fill_insertions\":{},\"pivots\":{},\"rank\":\"{rank}\",\"rank_pivots\":{pivots},\"factor_owner_ids\":",
        profile(d.policy.profile),
        scaling(d.policy.scaling),
        d.policy.fill_slots,
        d.placements,
        d.fill_insertions,
        d.pivots
    )?;
    owners(l, &d.factor_owner_ids)?;
    write!(
        l,
        ",\"factor_capacity_bytes\":[{},{}],\"prepaid\":{},\"authorized\":{}}}",
        d.factor_capacity_bytes[0], d.factor_capacity_bytes[1], work.prepaid, work.authorized
    )
}
