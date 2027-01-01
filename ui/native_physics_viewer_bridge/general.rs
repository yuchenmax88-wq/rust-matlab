//! Explicit standalone schema8 ABI. All fields come from one native preview.
use super::*;
use ruat::native_physics_series::{
    NativePhysicsGeneralTimedPlanRecordedAuditFieldsV1 as AuditFields,
    NativePhysicsGeneralTimedPlanRecordedAuditV1 as Audit,
    NativePhysicsGeneralTimedPlanRecordedCscCauseV1 as CscCause,
    NativePhysicsGeneralTimedPlanRecordedDefectCauseV1 as DefectCause,
    NativePhysicsGeneralTimedPlanRecordedDetailV1 as Detail,
    NativePhysicsGeneralTimedPlanRecordedF64CauseV1 as F64Cause,
    NativePhysicsGeneralTimedPlanRecordedFailureActiveV1 as Active,
    NativePhysicsGeneralTimedPlanRecordedFailureCauseV1 as Cause,
    NativePhysicsGeneralTimedPlanRecordedFailurePrefixV1 as Prefix,
    NativePhysicsGeneralTimedPlanRecordedFailureV1 as GeneralFailure,
    NativePhysicsGeneralTimedPlanRecordedGaugeCauseV1 as GaugeCause,
    NativePhysicsGeneralTimedPlanRecordedLowerStageV1 as Stage,
    NativePhysicsGeneralTimedPlanRecordedLuCauseV1 as LuCause,
    NativePhysicsGeneralTimedPlanRecordedOriginalCauseV1 as OriginalCause,
    NativePhysicsGeneralTimedPlanRecordedPaidV1 as Paid,
    NativePhysicsGeneralTimedPlanRecordedPolicyV1 as Policy,
    NativePhysicsGeneralTimedPlanRecordedProfileV1 as Profile,
    NativePhysicsGeneralTimedPlanRecordedProofV1 as GeneralProof,
    NativePhysicsGeneralTimedPlanRecordedRankV1 as Rank,
    NativePhysicsGeneralTimedPlanRecordedRatioV1 as Ratio,
    NativePhysicsGeneralTimedPlanRecordedScalingV1 as Scaling,
    NativePhysicsOpenTimedPlanRecordedCanonicalV1 as Canonical,
    NativePhysicsOpenTimedPlanRecordedGaugeV1 as Gauge, Site,
};
type Preview = NativePhysicsGeneralTimedPlanPreviewV1;
fn with_preview<T>(absent: T, f: impl FnOnce(&Preview) -> T) -> T {
    VIEWER.with_borrow(|v| {
        v.timed_preview
            .as_ref()
            .and_then(TimedSlot::general)
            .map_or(absent, f)
    })
}
fn with_preview_mut(f: impl FnOnce(&mut Preview) -> u32) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.timed_preview
            .as_mut()
            .and_then(TimedSlot::general_mut)
            .map_or_else(timed_invalid, f)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_abi_version() -> u32 {
    1
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_reset(
    index: u64,
    point_budget: u32,
    file_bytes: u64,
    input_cap: u64,
    viewport_bytes: u64,
) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview = None;
        v.event_preview = None;
        v.timed_preview = None;
        let p = Preview::new(NativePhysicsTimedPlanPreviewOptionsV1 {
            index,
            point_budget,
            file_bytes,
            input_bytes: input_cap,
            viewport_bytes,
        });
        let status = p.status() as u32;
        v.timed_preview = Some(TimedSlot::General(p));
        status
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_feed(len: u32) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        let Viewer {
            chunk,
            timed_preview,
            ..
        } = v;
        let Some(p) = timed_preview.as_mut().and_then(TimedSlot::general_mut) else {
            return timed_invalid();
        };
        if u64::from(len) > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u64 {
            return p.refuse_oversized_chunk(len) as u32;
        }
        p.feed(&chunk[..len as usize], &AtomicBool::new(false)) as u32
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_finish() -> u32 {
    with_preview_mut(|p| p.finish(&AtomicBool::new(false)) as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_cancel() -> u32 {
    with_preview_mut(|p| p.cancel() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_status() -> u32 {
    with_preview(timed_invalid(), |p| p.status() as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_error_code() -> u32 {
    with_preview(
        NativePhysicsTimedPlanPreviewErrorCodeV1::InvalidOptions as u32,
        |p| p.error().map_or(0, |e| e.code as u32),
    )
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_error_offset() -> u64 {
    with_preview(0, |p| p.error().map_or(0, |e| e.offset))
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_header_present() -> u32 {
    with_preview(0, |p| u32::from(p.header().is_some()))
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_header_field(field: u32) -> u64 {
    with_preview(0, |p| {
        p.header().map_or(0, |h| timed_header_field(h, field))
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_progress_field(field: u32) -> u64 {
    with_preview(0, |p| {
        let r = p.progress();
        match field {
            0..=25 => timed_progress_field(r.common, field),
            26 => r.proof_frames,
            27 => u64::from(r.failure_prefix_seen),
            28 => u64::from(r.failure_active_seen),
            _ => 0,
        }
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_point_count() -> u32 {
    with_preview(0, |p| p.progress().common.retained_points)
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_point_field(slot: u32, field: u32) -> u64 {
    with_preview(0, |p| {
        p.point(slot)
            .map_or(0, |q| timed_point_field(q.point, field))
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_end_present() -> u32 {
    with_preview(0, |p| u32::from(p.end().is_some()))
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_end_field(field: u32) -> u64 {
    with_preview(0, |p| p.end().map_or(0, |e| timed_end_field(e, field)))
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_failure_present() -> u32 {
    with_preview(0, |p| u32::from(p.failure().is_some()))
}
fn base_failure(f: GeneralFailure, field: u32) -> u64 {
    match field {
        0 => u64::from(f.attempted_ordinal.is_some()),
        1 => f.attempted_ordinal.unwrap_or(0),
        2 => f.current_step_index,
        3 => f.class as u64 + 1,
        4 => match f.cause {
            Cause::Legacy(c) => c as u64 + 1,
            Cause::GeneralPolicy => 14,
            Cause::GeneralDirection => 15,
            Cause::GeneralDiagnostic => 16,
        },
        5 => f.code.map_or(0, |c| match c {
            OpenCode::Legacy(c) => c as u64 + 1,
            OpenCode::NegativeConductance => 27,
            OpenCode::OpenAdmissionRequired => 28,
        }),
        6 => f.lower_stage.map_or(0, |s| match s {
            Stage::Legacy(s) => s as u64 + 1,
            Stage::Gauge => 22,
            Stage::Canonical => 23,
            Stage::Invariant => 25,
            Stage::Policy => 26,
            Stage::Direction => 27,
            Stage::Factor => 28,
        }),
        7 => u64::from(f.schedule_selection.is_some()),
        8 => f.schedule_selection.map_or(0, |s| s.ordinal),
        9 => f.schedule_selection.map_or(0, |s| s.target_time_bits),
        10 => f.schedule_selection.map_or(0, |s| s.method_tag),
        11 => u64::from(f.roster_selection.is_some()),
        12 => f.roster_selection.map_or(0, |s| s.row_index),
        13 => f.roster_selection.map_or(0, |s| s.schedule_ordinal),
        14 => u64::from(f.lookup_active_work.is_some()),
        15 => u64::from(f.schedule_error.is_some()),
        _ => 0,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_failure_field(field: u32) -> u64 {
    with_preview(0, |p| p.failure().map_or(0, |f| base_failure(f, field)))
}
fn policy_field(q: &Policy, f: u32) -> u64 {
    let profile = |p| match p {
        Profile::OrdinaryF64 => 1,
        Profile::CertifiedPivots => 2,
    };
    let scale = |s| match s {
        Scaling::None => 1,
        Scaling::ExactPowerOfTwoRows => 2,
    };
    match f {
        0 => 1,
        1 => profile(q.correction.profile),
        2 => scale(q.correction.scaling),
        3 => q.correction.fill_slots,
        4 => match q.audit {
            Audit::RoundedComponentwise => 1,
            Audit::ExactComponentwise => 2,
        },
        5 => q.relative_tolerance_bits,
        6 => profile(q.terminal.profile),
        7 => scale(q.terminal.scaling),
        8 => q.terminal.fill_slots,
        _ => 0,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_policy_field(field: u32) -> u64 {
    with_preview(0, |p| {
        p.linear_policy_ref().map_or(0, |v| policy_field(v, field))
    })
}
fn rank(q: Rank) -> u64 {
    match q {
        Rank::NumericalOnly => 1,
        Rank::ProvenNonSingular => 2,
    }
}
fn gauge_root(g: Gauge) -> u64 {
    match g.outcome {
        GaugeOutcome::Referenced { ground_root } | GaugeOutcome::Floating { ground_root, .. } => {
            ground_root
        }
    }
}
fn gauge_outcome(g: Gauge) -> u64 {
    match g.outcome {
        GaugeOutcome::Referenced { .. } => 1,
        GaugeOutcome::Floating { .. } => 2,
    }
}
fn canonical_owner(c: Canonical, f: u32) -> u64 {
    timed_owner_field([c.ptr_owner, c.row_owner, c.value_owner], f)
}
fn factor_owner(
    owners: [ruat::native_physics_series::NativePhysicsRecordedOwnerV1; 2],
    f: u32,
) -> u64 {
    owners.get((f / 2) as usize).map_or(0, |o| {
        if f % 2 == 0 {
            u64::from(o.slot)
        } else {
            o.generation
        }
    })
}
fn proof_field(q: &GeneralProof, f: u32) -> u64 {
    match f {
        0 => 1,
        1 => gauge_outcome(q.gauge),
        2 => gauge_root(q.gauge),
        3 => q.gauge.open_devices,
        4 | 5 => work_word(q.gauge.authorized, f == 5),
        6 => q.canonical.nnz,
        7..=12 => canonical_owner(q.canonical, f - 7),
        13 | 14 => work_word(q.canonical.prepaid, f == 14),
        15 => rank(q.rank),
        16..=19 => factor_owner(q.factor_owner_ids, f - 16),
        20 | 21 => work_word(q.factor_prepaid, f == 21),
        22 | 23 => work_word(q.factor_authorized, f == 23),
        24 | 25 => work_word(q.direction_factor_prepaid, f == 25),
        26 | 27 => work_word(q.direction_solve_prepaid, f == 27),
        28 | 29 => work_word(q.solver_prepaid, f == 29),
        30 => u64::from(q.last_direction_present),
        _ => 0,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_proof_field(slot: u32, which: u32, field: u32) -> u64 {
    with_preview(0, |p| {
        p.point(slot).map_or(0, |q| match which {
            0 => proof_field(&q.proof, field),
            1 => q
                .event_before_proof
                .as_ref()
                .map_or(0, |v| proof_field(v, field)),
            _ => 0,
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_active_proof_field(field: u32) -> u64 {
    with_preview(0, |p| {
        p.active_proof_ref().map_or(0, |(ord, q)| match field {
            0 => 1,
            1 => ord,
            2..=31 => proof_field(q, field - 1),
            _ => 0,
        })
    })
}
fn prefix_field(attempted: Option<u64>, q: &Prefix, f: u32) -> u64 {
    match f {
        0 => 1,
        1 => u64::from(attempted.is_some()),
        2 => attempted.unwrap_or(0),
        3 => u64::from(q.gauge.is_some()),
        4..=11 => q.gauge.map_or(0, |g| match f {
            4 => gauge_outcome(g),
            5 => gauge_root(g),
            6 => u64::from(matches!(g.outcome, GaugeOutcome::Floating { .. })),
            7 => match g.outcome {
                GaugeOutcome::Floating { node, .. } => node,
                _ => 0,
            },
            8 => match g.outcome {
                GaugeOutcome::Floating { component_root, .. } => component_root,
                _ => 0,
            },
            9 => g.open_devices,
            10 | 11 => work_word(g.authorized, f == 11),
            _ => 0,
        }),
        12 => u64::from(q.canonical.is_some()),
        13..=21 => q.canonical.map_or(0, |c| match f {
            13 => c.nnz,
            14..=19 => canonical_owner(c, f - 14),
            20 | 21 => work_word(c.prepaid, f == 21),
            _ => 0,
        }),
        22 => u64::from(q.terminal_rank.is_some()),
        23 => q.terminal_rank.map_or(0, rank),
        24 => u64::from(q.directions_present),
        25 | 26 => work_word(q.direction_factor_prepaid, f == 26),
        27 | 28 => work_word(q.direction_solve_prepaid, f == 28),
        29 => u64::from(q.solver_prepaid.is_some()),
        30 | 31 => q.solver_prepaid.map_or(0, |v| work_word(v, f == 31)),
        32 => u64::from(q.last_direction_present),
        _ => 0,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_failure_prefix_field(field: u32) -> u64 {
    with_preview(0, |p| {
        p.failure_prefix_ref()
            .map_or(0, |(a, q)| prefix_field(a, q, field))
    })
}
fn active_field(a: Option<u64>, q: &Active, f: u32) -> u64 {
    match f {
        0 => 1,
        1 => u64::from(a.is_some()),
        2 => a.unwrap_or(0),
        3 => q.lane as u64 + 1,
        4 => q.cause.map_or(0, |v| v as u64 + 1),
        5 => u64::from(q.active_direction_present),
        _ => 0,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_failure_active_field(field: u32) -> u64 {
    with_preview(0, |p| {
        p.failure_active_ref()
            .map_or(0, |(a, q)| active_field(a, q, field))
    })
}
fn maybe_u64(v: Option<u64>, f: u32) -> u64 {
    match f {
        0 => u64::from(v.is_some()),
        1 => v.unwrap_or(0),
        _ => 0,
    }
}
fn maybe_u128(v: Option<u128>, f: u32) -> u64 {
    match f {
        0 => u64::from(v.is_some()),
        1 | 2 => v.map_or(0, |v| work_word(v, f == 2)),
        _ => 0,
    }
}
fn paid_field(p: Paid, f: u32) -> u64 {
    match f {
        42..=44 => maybe_u128(Some(p.prepaid), f - 42),
        45..=47 => maybe_u128(Some(p.authorized), f - 45),
        _ => 0,
    }
}
fn resource_fields(need: Option<u128>, cap: Option<u128>, f: u32) -> u64 {
    match f {
        36..=38 => maybe_u128(need, f - 36),
        39..=41 => maybe_u128(cap, f - 39),
        _ => 0,
    }
}
fn site_word(s: &Site, f: u32) -> u64 {
    super::site_field([s.row, s.column, s.slot, s.index], f)
}
fn ratio_field(r: &Ratio, f: u32) -> u64 {
    match f {
        0 => r.row,
        1 => r.num,
        2 => r.den,
        3 => i64::from(r.ne) as u64,
        4 => i64::from(r.de) as u64,
        _ => 0,
    }
}
fn lu_cause_field(q: &LuCause, f: u32) -> u64 {
    match q {
        LuCause::Input {
            code,
            raw_word,
            need,
            cap,
        } => match f {
            1 => 2,
            5 => 4,
            6 => *code as u64 + 1,
            34 | 35 => maybe_u64(*raw_word, f - 34),
            _ => resource_fields(*need, *cap, f),
        },
        LuCause::Numeric {
            code,
            raw_word,
            bound_bits,
        } => match f {
            1 => 3,
            5 => 4,
            6 => *code as u64 + 1,
            34 | 35 => maybe_u64(*raw_word, f - 34),
            48 => u64::from(bound_bits.is_some()),
            49 | 50 => bound_bits.map_or(0, |v| v[(f - 49) as usize]),
            _ => 0,
        },
        LuCause::Ledger {
            role,
            phase,
            code,
            need,
            cap,
        } => match f {
            1 => 4,
            5 => 5,
            6 => *code as u64 + 1,
            9 => {
                if role.is_some() {
                    1
                } else {
                    0
                }
            }
            10 => role.map_or(0, |v| v as u64 + 1),
            11 => phase.map_or(0, |v| v as u64 + 1),
            _ => resource_fields(*need, *cap, f),
        },
        LuCause::Defect { stage, cause } => match f {
            1 => 6,
            32 => *stage as u64 + 1,
            _ => defect_cause_field(cause, f),
        },
        LuCause::Residual {
            audit,
            tolerance_bits,
        } => match f {
            1 => 7,
            51 => 1,
            52 => *tolerance_bits,
            _ => match audit {
                AuditFields::Rounded(row, bits) => match f {
                    48 => 2,
                    53 => *row,
                    54 => *bits,
                    _ => 0,
                },
                AuditFields::Exact(lo, hi) => match f {
                    48 => 3,
                    55..=59 => ratio_field(lo, f - 55),
                    60..=64 => ratio_field(hi, f - 60),
                    _ => 0,
                },
            },
        },
    }
}
fn defect_cause_field(q: &DefectCause, f: u32) -> u64 {
    match q {
        DefectCause::Input {
            code,
            operand,
            site,
            raw_word,
            need,
            cap,
        } => match f {
            5 => 6,
            6 => *code as u64 + 1,
            7 => 3,
            8 => *operand as u64 + 1,
            24..=31 => site_word(site, f - 24),
            33 => 2,
            34 | 35 => maybe_u64(*raw_word, f - 34),
            _ => resource_fields(*need, *cap, f),
        },
        DefectCause::Ledger {
            code,
            role,
            phase,
            site,
            need,
            cap,
        } => match f {
            5 => 5,
            6 => *code as u64 + 1,
            9 => {
                if role.is_some() {
                    2
                } else {
                    0
                }
            }
            10 => role.map_or(0, |v| v as u64 + 1),
            11 => phase.map_or(0, |v| v as u64 + 1),
            24..=31 => site_word(site, f - 24),
            33 => 4,
            _ => resource_fields(*need, *cap, f),
        },
        DefectCause::Numeric { code, site } => match f {
            5 => 7,
            6 => *code as u64 + 1,
            24..=31 => site_word(site, f - 24),
            33 => 3,
            _ => 0,
        },
    }
}
fn csc_cause_field(q: &CscCause, f: u32) -> u64 {
    match q {
        CscCause::Input {
            code,
            operand,
            index,
            column,
            raw_word,
            need,
            cap,
        } => match f {
            1 => 2,
            5 => 2,
            6 => *code as u64 + 1,
            7 => 1,
            8 => *operand as u64 + 1,
            14 | 15 => maybe_u64(*column, f - 14),
            18 | 19 => maybe_u64(*index, f - 18),
            34 | 35 => maybe_u64(*raw_word, f - 34),
            _ => resource_fields(*need, *cap, f),
        },
        CscCause::Ledger { code, need, cap } => match f {
            1 => 4,
            5 => 5,
            6 => *code as u64 + 1,
            _ => resource_fields(*need, *cap, f),
        },
    }
}
fn f64_cause_field(q: &F64Cause, f: u32) -> u64 {
    match q {
        F64Cause::Input {
            code,
            operand,
            index,
            raw_word,
            need,
            cap,
        } => match f {
            1 => 2,
            5 => 3,
            6 => *code as u64 + 1,
            7 => 2,
            8 => *operand as u64 + 1,
            18 | 19 => maybe_u64(*index, f - 18),
            34 | 35 => maybe_u64(*raw_word, f - 34),
            _ => resource_fields(*need, *cap, f),
        },
        F64Cause::Ledger { code, need, cap } => match f {
            1 => 4,
            5 => 5,
            6 => *code as u64 + 1,
            _ => resource_fields(*need, *cap, f),
        },
    }
}
fn original_cause_field(q: &OriginalCause, f: u32) -> u64 {
    match q {
        OriginalCause::Ledger { code, index } => match f {
            1 => 4,
            5 => 5,
            6 => *code as u64 + 1,
            18 | 19 => maybe_u64(*index, f - 18),
            _ => 0,
        },
        OriginalCause::Native {
            code,
            role,
            phase,
            requested_bytes,
            actual_capacity_bytes,
        } => match f {
            1 => 5,
            5 => 5,
            6 => *code as u64 + 1,
            9 => {
                if role.is_some() {
                    4
                } else {
                    0
                }
            }
            10 => role.map_or(0, |v| v as u64 + 1),
            11 => *phase as u64 + 1,
            70..=72 => maybe_u128(Some(*requested_bytes), f - 70),
            73 | 74 => maybe_u64(*actual_capacity_bytes, f - 73),
            _ => 0,
        },
        OriginalCause::Arithmetic { row, column, slot } => match f {
            1 => 8,
            12 | 13 => maybe_u64(*row, f - 12),
            14 | 15 => maybe_u64(*column, f - 14),
            16 | 17 => maybe_u64(*slot, f - 16),
            _ => 0,
        },
        OriginalCause::RowUnit { row } => match f {
            1 => 9,
            12 => 1,
            13 => *row,
            _ => 0,
        },
        OriginalCause::Residual {
            row,
            unit: u,
            lower_bits,
            upper_bits,
            scale_lower_bits,
            threshold_bits,
        } => match f {
            1 => 7,
            12 => 1,
            13 => *row,
            48 => 4,
            65 => unit(*u) + 1,
            66 => *lower_bits,
            67 => *upper_bits,
            68 => *scale_lower_bits,
            69 => *threshold_bits,
            _ => 0,
        },
    }
}
fn gauge_cause_field(q: &GaugeCause, f: u32) -> u64 {
    match q {
        GaugeCause::AuthenticationInput {
            code,
            operand,
            raw_word,
            need,
            cap,
        } => match f {
            1 => 2,
            5 => 8,
            6 => *code as u64 + 1,
            7 => 4,
            8 => *operand as u64 + 1,
            34 | 35 => maybe_u64(*raw_word, f - 34),
            _ => resource_fields(*need, *cap, f),
        },
        GaugeCause::Ledger { code, need, cap } => match f {
            1 => 4,
            5 => 5,
            6 => *code as u64 + 1,
            _ => resource_fields(*need, *cap, f),
        },
        GaugeCause::Native {
            code,
            role,
            phase,
            need,
            cap,
        } => match f {
            1 => 5,
            5 => 5,
            6 => *code as u64 + 1,
            9 => {
                if role.is_some() {
                    3
                } else {
                    0
                }
            }
            10 => role.map_or(0, |v| v as u64 + 1),
            11 => *phase as u64 + 1,
            _ => resource_fields(*need, *cap, f),
        },
        GaugeCause::Representation => u64::from(f == 1) * 10,
        GaugeCause::Invariant => u64::from(f == 1) * 11,
    }
}
fn detail_field(q: &Detail, f: u32) -> u64 {
    if f == 0 {
        return 1;
    }
    match q {
        Detail::Policy {
            code,
            raw_word,
            paid,
        } => match f {
            1 => 1,
            5 => 1,
            6 => *code as u64 + 1,
            34 | 35 => maybe_u64(*raw_word, f - 34),
            42..=47 => paid_field(*paid, f),
            _ => 0,
        },
        Detail::Canonical { cause, prepaid } => match f {
            42..=44 => maybe_u128(Some(*prepaid), f - 42),
            _ => csc_cause_field(cause, f),
        },
        Detail::NegativeRhs { cause } => f64_cause_field(cause, f),
        Detail::Factor {
            stage,
            site,
            cause,
            paid,
        }
        | Detail::Solve {
            stage,
            site,
            cause,
            paid,
        } => match f {
            2 => {
                if matches!(q, Detail::Factor { .. }) {
                    1
                } else {
                    2
                }
            }
            3 => 1,
            4 => *stage as u64 + 1,
            12..=19 => site_word(site, f - 12),
            42..=47 => paid_field(*paid, f),
            _ => lu_cause_field(cause, f),
        },
        Detail::OriginalAudit { cause, paid } => match f {
            42..=47 => paid_field(*paid, f),
            _ => original_cause_field(cause, f),
        },
        Detail::Ledger { code, need, cap } => match f {
            1 => 4,
            5 => 5,
            6 => *code as u64 + 1,
            _ => resource_fields(*need, *cap, f),
        },
        Detail::Gauge {
            stage,
            record,
            node,
            index,
            cause,
            open_devices,
            paid,
        } => match f {
            3 => 2,
            4 => *stage as u64 + 1,
            18 | 19 => maybe_u64(*index, f - 18),
            20 | 21 => maybe_u64(*record, f - 20),
            22 | 23 => maybe_u64(*node, f - 22),
            42..=47 => paid_field(*paid, f),
            75 => 1,
            76 => *open_devices,
            _ => gauge_cause_field(cause, f),
        },
        Detail::Invariant => u64::from(f == 1) * 11,
        Detail::Floating => u64::from(f == 1) * 12,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_general_timed_failure_detail_field(field: u32) -> u64 {
    with_preview(0, |p| {
        p.failure_detail_ref().map_or(0, |q| detail_field(q, field))
    })
}
