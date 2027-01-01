//! Independently mirrored old Rust layout and frozen role formulas; child module of general_observation.
use super::*;
use std::mem::{align_of, size_of};
// Source-faithful mirrors of exact published N6a7a observation.rs common types.
// No promise about Rust repr enum discriminant ABI, only same size/alignment and old behavior.
#[allow(dead_code)]
enum OldFrame {
    Header,
    StateBegin {
        ordinal: u64,
    },
    Observations {
        ordinal: u64,
        start: u64,
        count: u64,
    },
    StateEnd {
        ordinal: u64,
    },
    Failure {
        attempted_ordinal: Option<u64>,
    },
    End,
}
#[allow(dead_code)]
struct OldProgress {
    accepted_prefix: u64,
    emitted_prefix: u64,
    committed_event_prefix: u64,
    emitted_event_prefix: u64,
    attempted_pulls: u64,
    response_bytes: u64,
    flushed_bytes: u64,
    current_step_index: Option<u64>,
    exhausted: bool,
    terminal_confirmed: bool,
    header_emitted: bool,
    failure_emitted: bool,
    footer_emitted: bool,
    active_ordinal: Option<u64>,
    state_begin_emitted: bool,
    observations_emitted: u64,
}
#[allow(dead_code)]
struct OldOutputError {
    stage: NativePhysicsTextTimedPlanObservationStageV1,
    cause: NativePhysicsTextTimedPlanObservationCauseV1,
    frame: Option<OldFrame>,
}
#[allow(dead_code)]
struct OldObserver<'w> {
    options: NativePhysicsTextTimedPlanObservationOptionsV1,
    writer: &'w mut dyn Write,
    progress: OldProgress,
    failure: Option<OldOutputError>,
}
#[allow(dead_code)]
struct OldHost<'h, 'j, 'w, 'c> {
    observer: &'h mut OldObserver<'w>,
    job: &'j JobBudgetV1,
    cancel: &'c AtomicBool,
    resolved: Resolved,
}
fn same<A, B>() {
    assert_eq!(
        (size_of::<A>(), align_of::<A>()),
        (size_of::<B>(), align_of::<B>())
    );
}
#[test]
fn n6a7b_r_layout_legacy_common_size_and_exact_new_roles() {
    same::<OldFrame, NativePhysicsTextTimedPlanObservationFrameV1>();
    same::<OldProgress, NativePhysicsTextTimedPlanObservationProgressV1>();
    same::<OldOutputError, NativePhysicsTextTimedPlanObservationOutputErrorV1>();
    same::<OldObserver<'_>, Observer<'_>>();
    same::<OldHost<'_, '_, '_, '_>, Host<'_, '_, '_, '_>>();
    // Exact frozen formula assembled independently from the actual local types, not from new role const aliases.
    let h = size_of::<NativePhysicsTextGeneralTimedPlanObservationOptionsV1>()
        + size_of::<GeneralObserver>()
        + size_of::<&mut GeneralObserver>()
        + size_of::<&general_plan::Failure>()
        + size_of::<NativePhysicsTextTimedPlanObservationOptionsV1>();
    let lane =
        size_of::<GeneralLane>() + size_of::<&mut GeneralLane>() + size_of::<&mut Observer>();
    let state = 2 * size_of::<GeneralWire>()
        + size_of::<NativeMnaGeneralLinearPolicyV1>()
        + size_of::<&NativeMnaGeneralLinearPolicyV1>()
        + 2 * size_of::<GeneralExtra>();
    let form = size_of::<GeneralFailureMeta>()
        + [
            size_of::<GeneralPrefixWire>(),
            size_of::<GeneralActiveWire>(),
            size_of::<GeneralFailureWire>(),
        ]
        .into_iter()
        .max()
        .unwrap()
        + size_of::<&FailureMeta>()
        + size_of::<&Cell<GeneralExtra>>()
        + 2 * size_of::<GeneralExtra>()
        + size_of::<Option<u128>>();
    let gout = OUTPUT_ROLE - size_of::<FailureMeta>()
        + form.max(state)
        + 2 * size_of::<NativeCscLuRatioV1>()
        + size_of::<NativeCscLuSiteV1>()
        + size_of::<Option<u128>>()
        + 2 * size_of::<Option<u64>>();
    let expected = [
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_METADATA_SHELL_BYTES_V1 as usize + h,
        general_plan::SESSION_OUTER
            + h
            + lane
            + size_of::<Result<NativeMnaDrivenGeneralTimedEventRosterPullV1<'_>, ()>>()
            + size_of::<Host>()
            + size_of::<Desc>()
            + size_of::<Option<Desc>>()
            + NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1 as usize,
        general_plan::SESSION_OUTER
            + h
            + lane
            + size_of::<NativeMnaDrivenGeneralTimedEventRosterPullV1>()
            + gout,
        general_plan::FILE_OUTER
            + h
            + size_of::<GeneralResult>()
            + size_of::<&mut general_plan::Failure>()
            + size_of::<bool>(),
    ];
    assert_eq!(
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_ROLES_V1,
        expected
    );
    assert_eq!(
        NATIVE_PHYSICS_TEXT_GENERAL_TIMED_PLAN_OBSERVATION_METADATA_SHELL_BYTES_V1,
        *expected.iter().max().unwrap() as u64
    );
}
