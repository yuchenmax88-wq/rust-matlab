//! Standalone recorded-result WASM bridge. No solve or legacy workspace exports.
use ruat::{native_physics_preview::*, native_physics_series::NativePhysicsSeriesUnitV1};
use std::cell::RefCell;

struct Viewer {
    chunk: [u8; NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1],
    preview: Option<NativePhysicsRecordedPreviewV2>,
    event_preview: Option<EventPreview>,
}
thread_local! {
    static VIEWER: RefCell<Viewer> = const { RefCell::new(Viewer {
        chunk: [0; NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1],
        preview: None,
        event_preview: None,
    }) };
}
fn status(p: &NativePhysicsRecordedPreviewV2) -> u32 {
    p.status() as u32
}
fn invalid() -> u32 {
    NativePhysicsPreviewStatusV1::Invalid as u32
}
fn unit(u: NativePhysicsSeriesUnitV1) -> u64 {
    match u {
        NativePhysicsSeriesUnitV1::Volt => 0,
        NativePhysicsSeriesUnitV1::Ampere => 1,
    }
}

// SAFETY: unique prefixed symbols, same standalone cdylib boundary as the
// existing offline bridge. No raw pointer is dereferenced by Rust.
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_chunk_capacity() -> u32 {
    NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u32
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_input_ptr() -> u32 {
    VIEWER.with_borrow_mut(|v| v.chunk.as_mut_ptr() as usize as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_reset(
    index: u64,
    point_budget: u32,
    file_bytes: u64,
    input_cap: u64,
    viewport_bytes: u64,
) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview = None;
        v.event_preview = None;
        let p = NativePhysicsRecordedPreviewV2::new(NativePhysicsPreviewOptionsV1 {
            index,
            point_budget,
            file_bytes,
            input_bytes: input_cap,
            viewport_bytes,
        });
        let result = status(&p);
        v.preview = Some(p);
        result
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_feed(len: u32) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        let Viewer { chunk, preview, .. } = v;
        let Some(p) = preview.as_mut() else {
            return invalid();
        };
        if u64::from(len) > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u64 {
            return p.refuse_oversized_chunk(len) as u32;
        }
        p.feed(&chunk[..len as usize]) as u32
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_finish() -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview
            .as_mut()
            .map_or_else(invalid, |p| p.finish() as u32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_cancel() -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview
            .as_mut()
            .map_or_else(invalid, |p| p.cancel() as u32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_status() -> u32 {
    VIEWER.with_borrow(|v| v.preview.as_ref().map_or_else(invalid, status))
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_error_code() -> u32 {
    VIEWER.with_borrow(|v| {
        v.preview.as_ref().map_or(
            NativePhysicsPreviewErrorCodeV1::InvalidOptions as u32,
            |p| p.error().map_or(0, |e| e.code as u32),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_error_offset() -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .and_then(NativePhysicsRecordedPreviewV2::error)
            .map_or(0, |e| e.offset)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_header_present() -> u32 {
    VIEWER.with_borrow(|v| {
        u32::from(
            v.preview
                .as_ref()
                .and_then(NativePhysicsRecordedPreviewV2::header)
                .is_some(),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_header_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .and_then(NativePhysicsRecordedPreviewV2::header)
            .map_or(0, |h| match field {
                0 => h.nodes,
                1 => h.unknowns,
                2 => h.targets,
                3 => h.observe_start,
                4 => h.observe_count,
                5 => h.index,
                6 => unit(h.unit),
                7 => h.diode_devices,
                _ => 0,
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_progress_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview.as_ref().map_or(0, |p| {
            let r = p.progress();
            match field {
                0 => r.received_bytes,
                1 => r.processed_bytes,
                2 => r.committed_bytes,
                3 => r.frames,
                4 => r.complete_prefix,
                5 => u64::from(r.retained_points),
                6 => r.capacity_bytes,
                7 => u64::from(r.bins),
                8 => r.mode as u64,
                _ => 0,
            }
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_point_count() -> u32 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .map_or(0, |p| p.progress().retained_points)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_point_field(slot: u32, field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.preview
            .as_ref()
            .and_then(|p| p.point(slot))
            .map_or(0, |p| match field {
                0 => p.ordinal,
                1 => p.time_bits,
                2 => p.index,
                3 => unit(p.unit),
                4 => p.value_bits,
                _ => 0,
            })
    })
}

/// Actual committed recorded metadata only. Unknown field or absent
/// record returns zero; field 2 explicitly identifies last presence.
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_repair_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        let Some(p) = &v.preview else {
            return 0;
        };
        let summary = p.refinement_summary();
        match field {
            0 => p.schema().map_or(0, |s| s as u64),
            1 => summary.completed_repairs,
            2 => u64::from(summary.last.is_some()),
            _ => summary.last.map_or(0, |r| match field {
                3 => r.ordinal,
                4 => r.time_bits,
                5 => r.record,
                6 => r.branch_row,
                7 => r.signed_lower_bits,
                8 => r.signed_upper_bits,
                9 => r.defect_upper_bits,
                10 => r.local_scale_bits,
                11 => r.threshold_bits,
                12 => u64::from(r.first_x_owner.slot),
                13 => r.first_x_owner.generation,
                14 => u64::from(r.final_x_owner.slot),
                15 => r.final_x_owner.generation,
                16 => r.eligibility_authorized,
                _ => 0,
            }),
        }
    })
}

// Schema 5 is an explicitly selected lane, with the old and new actual
// viewport owners mutually exclusive. Same bounded WASM ingress array.
use ruat::native_physics_series::{
    NativePhysicsEventPlanRecordedActionResultV1 as RecordedActionResult,
    NativePhysicsEventPlanRecordedFailureV1 as RecordedFailure,
    NativePhysicsEventPlanRecordedMethodV1 as RecordedMethod,
    NativePhysicsEventPlanRecordedOutcomeV1 as RecordedOutcome,
    NativePhysicsEventPlanRecordedRoleV1 as RecordedRole,
    NativePhysicsEventPlanRecordedSideV1 as RecordedSide,
    NativePhysicsEventPlanRecordedStatusV1 as RecordedStatus,
    NativePhysicsEventPlanRecordedStopReasonV1 as RecordedReason,
};
use std::sync::atomic::AtomicBool;
type EventPreview = NativePhysicsEventPlanPreviewV1;
type EventStatus = NativePhysicsEventPlanPreviewStatusV1;
fn event_invalid() -> u32 {
    EventStatus::Invalid as u32
}
fn recorded_status(status: Option<RecordedStatus>) -> u64 {
    match status {
        None => 0,
        Some(RecordedStatus::SegmentReady) => 1,
        Some(RecordedStatus::EndpointReady) => 2,
        Some(RecordedStatus::RestartPending) => 3,
        Some(RecordedStatus::Complete) => 4,
        Some(RecordedStatus::Stopped(_)) => 5,
    }
}
fn reason(status: Option<RecordedStatus>) -> u64 {
    let Some(RecordedStatus::Stopped(r)) = status else {
        return 0;
    };
    use RecordedReason::*;
    match r {
        Finished => 1,
        RefinedIntervalClear => 2,
        InvalidStepBounds => 3,
        InvalidTolerance => 4,
        InvalidEnd => 5,
        InvalidAttemptLimits => 6,
        ProgramExterior => 7,
        MinStep => 8,
        UnrepresentableGrid => 9,
        AttemptLimit => 10,
        RejectLimit => 11,
        LowerFailure => 12,
        DecisionFailure => 13,
        ControllerFailure => 14,
        Invariant => 15,
        InvalidGuardCoordinate => 16,
        InvalidGuardUnit => 17,
        InvalidGuardThreshold => 18,
        GuardCrossing => 19,
        GuardFailure => 20,
        InvalidLocalizationWidth => 21,
        LocalizationLimit => 22,
        LocalizationPlanFailure => 23,
        LocalizationDecisionFailure => 24,
    }
}
fn role(r: RecordedRole) -> u64 {
    match r {
        RecordedRole::Initial => 0,
        RecordedRole::Midpoint => 1,
        RecordedRole::Fine => 2,
        RecordedRole::RetainedMidpoint => 3,
        RecordedRole::RetainedFine => 4,
        RecordedRole::Event => 5,
    }
}
fn method(m: RecordedMethod) -> u64 {
    match m {
        RecordedMethod::Initial => 0,
        RecordedMethod::BackwardEuler => 1,
        RecordedMethod::Event => 2,
    }
}
fn failure(f: Option<RecordedFailure>) -> u64 {
    match f {
        None => 0,
        Some(RecordedFailure::ForeignRoster) => 1,
        Some(RecordedFailure::Auth) => 2,
        Some(RecordedFailure::Input) => 3,
        Some(RecordedFailure::Selection) => 4,
        Some(RecordedFailure::Segment) => 5,
        Some(RecordedFailure::Event) => 6,
        Some(RecordedFailure::Restart) => 7,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_reset(
    index: u64,
    point_budget: u32,
    file_bytes: u64,
    input_cap: u64,
    viewport_bytes: u64,
) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.preview = None;
        v.event_preview = None;
        let p = EventPreview::new(NativePhysicsEventPlanPreviewOptionsV1 {
            index,
            point_budget,
            file_bytes,
            input_bytes: input_cap,
            viewport_bytes,
        });
        let status = p.status() as u32;
        v.event_preview = Some(p);
        status
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_feed(len: u32) -> u32 {
    VIEWER.with_borrow_mut(|v| {
        let Viewer {
            chunk,
            event_preview,
            ..
        } = v;
        let Some(p) = event_preview.as_mut() else {
            return event_invalid();
        };
        if u64::from(len) > NATIVE_PHYSICS_PREVIEW_CHUNK_BYTES_V1 as u64 {
            return p.refuse_oversized_chunk(len) as u32;
        }
        p.feed(&chunk[..len as usize], &AtomicBool::new(false)) as u32
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_finish() -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.event_preview
            .as_mut()
            .map_or_else(event_invalid, |p| p.finish(&AtomicBool::new(false)) as u32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_cancel() -> u32 {
    VIEWER.with_borrow_mut(|v| {
        v.event_preview
            .as_mut()
            .map_or_else(event_invalid, |p| p.cancel() as u32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_status() -> u32 {
    VIEWER.with_borrow(|v| {
        v.event_preview
            .as_ref()
            .map_or_else(event_invalid, |p| p.status() as u32)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_error_code() -> u32 {
    VIEWER.with_borrow(|v| {
        v.event_preview.as_ref().map_or(
            NativePhysicsEventPlanPreviewErrorCodeV1::InvalidOptions as u32,
            |p| p.error().map_or(0, |e| e.code as u32),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_error_offset() -> u64 {
    VIEWER.with_borrow(|v| {
        v.event_preview
            .as_ref()
            .and_then(EventPreview::error)
            .map_or(0, |e| e.offset)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_header_present() -> u32 {
    VIEWER.with_borrow(|v| {
        u32::from(
            v.event_preview
                .as_ref()
                .and_then(EventPreview::header)
                .is_some(),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_header_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.event_preview
            .as_ref()
            .and_then(EventPreview::header)
            .map_or(0, |h| match field {
                0 => h.nodes,
                1 => h.unknowns,
                2 => h.devices,
                3 => h.diode_devices,
                4 => h.row_count,
                5 => h.observe_start,
                6 => h.observe_count,
                7 => h.index,
                8 => unit(h.unit),
                9 => h.left_knots,
                10 => h.right_knots,
                11 => h.initial_time_bits,
                _ => 0,
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_progress_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.event_preview.as_ref().map_or(0, |p| {
            let r = p.progress();
            let d = r.decoded;
            match field {
                0 => r.received_bytes,
                1 => d.frame_bytes,
                2 => d.frames,
                3 => d.complete_prefix,
                4 => d.complete_accepted_prefix,
                5 => d.complete_retained_prefix,
                6 => d.actions,
                7 => d.reported_event_prefix,
                8 => d.reported_begin_prefix,
                9 => d.next_ordinal,
                10 => recorded_status(d.status),
                11 => r.delivered_events,
                12 => r.buffered_bytes,
                13 => u64::from(r.retained_points),
                14 => r.capacity_bytes,
                15 => u64::from(r.bin_shift),
                16 => r.mode as u64,
                17 => r.delivered_ordinary_points,
                18 => r.delivered_candidate_points,
                19 => r.delivered_event_points,
                20 => u64::from(r.sampled_ordinary_points),
                21 => u64::from(r.sampled_candidate_points),
                22 => u64::from(r.sampled_event_points),
                23 => u64::from(d.ended),
                24 => u64::from(r.finished),
                25 => u64::from(d.active_ordinal.is_some()),
                26 => d.active_ordinal.unwrap_or(0),
                27 => d.observations_in_active,
                28 => u64::from(d.expected_groups),
                29 => reason(d.status),
                _ => 0,
            }
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_point_count() -> u32 {
    VIEWER.with_borrow(|v| {
        v.event_preview
            .as_ref()
            .map_or(0, |p| p.progress().retained_points)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_point_field(slot: u32, field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.event_preview
            .as_ref()
            .and_then(|p| p.point(slot))
            .map_or(0, |p| {
                let s = p.state;
                match field {
                    0 => s.ordinal,
                    1 => s.time_bits,
                    2 => p.index,
                    3 => unit(p.unit),
                    4 => p.value_bits,
                    5 => role(s.role),
                    6 => u64::from(s.committed),
                    7 => match s.side {
                        RecordedSide::Left => 0,
                        RecordedSide::Right => 1,
                    },
                    8 => u64::from(s.action.is_some()),
                    9 => s.action.unwrap_or(0),
                    10 => s.lineage,
                    11 => u64::from(s.predecessor.is_some()),
                    12 => s.predecessor.unwrap_or(0),
                    13 => s.step_index,
                    14 => u64::from(s.x_owner_id.slot),
                    15 => s.x_owner_id.generation,
                    16 => method(s.method),
                    17 => u64::from(s.h_bits.is_some()),
                    18 => s.h_bits.unwrap_or(0),
                    _ => 0,
                }
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_end_present() -> u32 {
    VIEWER.with_borrow(|v| {
        u32::from(
            v.event_preview
                .as_ref()
                .and_then(EventPreview::end)
                .is_some(),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_end_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.event_preview
            .as_ref()
            .and_then(EventPreview::end)
            .map_or(0, |e| match field {
                0 => match e.outcome {
                    RecordedOutcome::Complete => 0,
                    RecordedOutcome::Stopped => 1,
                    RecordedOutcome::Error => 2,
                },
                1 => u64::from(e.complete),
                2 => recorded_status(Some(e.status)),
                3 => e.next_ordinal,
                4 => e.accepted_prefix,
                5 => e.retained_prefix,
                6 => e.emitted_accepted_prefix,
                7 => e.emitted_retained_prefix,
                8 => e.emitted_prefix,
                9 => e.completed_actions,
                10 => e.emitted_actions,
                11 => e.committed_event_prefix,
                12 => e.committed_begin_prefix,
                13 => e.emitted_event_prefix,
                14 => e.emitted_begin_prefix,
                15 => e.response_before_end,
                16 => e.flushed_before_end,
                17 => e.work_spent as u64,
                18 => (e.work_spent >> 64) as u64,
                19 => e.payload_before_end,
                20 => e.peak_resident_bytes,
                21 => e.time_bits,
                22 => reason(Some(e.status)),
                _ => 0,
            })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_action_present() -> u32 {
    VIEWER.with_borrow(|v| {
        u32::from(
            v.event_preview
                .as_ref()
                .and_then(EventPreview::last_action)
                .is_some(),
        )
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn nv_view_event_action_field(field: u32) -> u64 {
    VIEWER.with_borrow(|v| {
        v.event_preview
            .as_ref()
            .and_then(EventPreview::last_action)
            .map_or(0, |a| match field {
                0 => a.action,
                1 => match a.result {
                    RecordedActionResult::Segment => 0,
                    RecordedActionResult::Transition => 1,
                    RecordedActionResult::Failure => 2,
                },
                2 => recorded_status(Some(a.status)),
                3 => a.ordinal_before,
                4 => a.ordinal_after,
                5 => u64::from(a.retained),
                6 => u64::from(a.event_committed),
                7 => u64::from(a.begin_committed),
                8 => failure(a.failure),
                9 => u64::from(a.event_lineage.is_some()),
                10 => a.event_lineage.unwrap_or(0),
                11 => reason(Some(a.status)),
                _ => 0,
            })
    })
}
