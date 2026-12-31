//! Pure recorded schema-5 reader. No numerical authority or new JSON parser.
use super::{
    Code, NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1, NativePhysicsRecordedOwnerV1 as Owner,
    NativePhysicsSeriesUnitV1 as Unit, Parsed, Parser, actual_unit, parse_bool, physical, protocol,
    recorded_counts, recorded_finite, recorded_owner, recorded_work, unit,
};
use std::sync::atomic::{AtomicBool, Ordering};

macro_rules! record {
    (struct $name:ident $body:tt) => {#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct $name $body};
    (enum $name:ident $body:tt) => {#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum $name $body};
}
record!(
    struct NativePhysicsEventPlanRecordedOptionsV1 {
        pub index: u64,
        pub input_bytes: u64,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedHeaderV1 {
        pub nodes: u64,
        pub devices: u64,
        pub unknowns: u64,
        pub diode_devices: u64,
        pub source_owner_ids: [Owner; 2],
        pub structure_owner_ids: [Owner; 2],
        pub branch_kind_owner_id: Option<Owner>,
        pub left_drive_owner_ids: [Owner; 3],
        pub right_drive_owner_ids: [Owner; 3],
        pub left_knots: u64,
        pub right_knots: u64,
        pub row_count: u64,
        pub initial_time_bits: u64,
        pub observe_start: u64,
        pub observe_count: u64,
        pub index: u64,
        pub unit: Unit,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedSideV1 {
        Left,
        Right,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedMethodV1 {
        Initial,
        BackwardEuler,
        Event,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedRoleV1 {
        Initial,
        Midpoint,
        Fine,
        RetainedMidpoint,
        RetainedFine,
        Event,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedSampleV1 {
        Exact,
        Interpolated,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedDispositionV1 {
        RepinnedAdequate,
        MovedCorrected,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedStopReasonV1 {
        Finished,
        RefinedIntervalClear,
        InvalidStepBounds,
        InvalidTolerance,
        InvalidEnd,
        InvalidAttemptLimits,
        ProgramExterior,
        MinStep,
        UnrepresentableGrid,
        AttemptLimit,
        RejectLimit,
        LowerFailure,
        DecisionFailure,
        ControllerFailure,
        Invariant,
        InvalidGuardCoordinate,
        InvalidGuardUnit,
        InvalidGuardThreshold,
        GuardCrossing,
        GuardFailure,
        InvalidLocalizationWidth,
        LocalizationLimit,
        LocalizationPlanFailure,
        LocalizationDecisionFailure,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedStatusV1 {
        SegmentReady,
        EndpointReady,
        RestartPending,
        Complete,
        Stopped(NativePhysicsEventPlanRecordedStopReasonV1),
    }
);
record!(
    enum NativePhysicsEventPlanRecordedActionResultV1 {
        Segment,
        Transition,
        Failure,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedControllerOutcomeV1 {
        Accepted,
        Rejected,
        Finished,
        Stopped,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedFailureV1 {
        ForeignRoster,
        Auth,
        Input,
        Selection,
        Segment,
        Event,
        Restart,
    }
);
record!(
    enum NativePhysicsEventPlanRecordedOutcomeV1 {
        Complete,
        Stopped,
        Error,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedWorkV1 {
        pub prepaid: u128,
        pub authorized: u128,
        pub unused: u64,
        pub actions: u128,
        pub refills: u128,
        pub barriers: u128,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedBracketV1 {
        pub left_lineage: u64,
        pub right_lineage: u64,
        pub left_time_bits: u64,
        pub right_time_bits: u64,
        pub left_value_bits: u64,
        pub right_value_bits: u64,
        pub width_upper_bits: u64,
        pub trial_midpoint_time_bits: u64,
        pub trial_target_time_bits: u64,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedActionV1 {
        pub action: u64,
        pub ordinal_before: u64,
        pub ordinal_after: u64,
        pub result: NativePhysicsEventPlanRecordedActionResultV1,
        pub status: NativePhysicsEventPlanRecordedStatusV1,
        pub controller_outcome: Option<NativePhysicsEventPlanRecordedControllerOutcomeV1>,
        pub crossing: Option<[u8; 2]>,
        pub bracket: Option<NativePhysicsEventPlanRecordedBracketV1>,
        pub retained: bool,
        pub selection: Option<NativePhysicsEventPlanRecordedWorkV1>,
        pub active_selection_work: Option<NativePhysicsEventPlanRecordedWorkV1>,
        pub event_committed: bool,
        pub begin_committed: bool,
        pub event_lineage: Option<u64>,
        pub event_publication: Option<NativePhysicsEventPlanRecordedWorkV1>,
        pub begin_work: Option<[NativePhysicsEventPlanRecordedWorkV1; 3]>,
        pub failure: Option<NativePhysicsEventPlanRecordedFailureV1>,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedStateV1 {
        pub ordinal: u64,
        pub action: Option<u64>,
        pub role: NativePhysicsEventPlanRecordedRoleV1,
        pub committed: bool,
        pub side: NativePhysicsEventPlanRecordedSideV1,
        pub method: NativePhysicsEventPlanRecordedMethodV1,
        pub time_bits: u64,
        pub h_bits: Option<u64>,
        pub lineage: u64,
        pub predecessor: Option<u64>,
        pub step_index: u64,
        pub x_owner_id: Owner,
        pub sample: NativePhysicsEventPlanRecordedSampleV1,
        pub lower_knot_index: u64,
        pub upper_knot_index: u64,
        pub disposition: NativePhysicsEventPlanRecordedDispositionV1,
        pub physical_authorized: u128,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedPointV1 {
        pub state: NativePhysicsEventPlanRecordedStateV1,
        pub index: u64,
        pub unit: Unit,
        pub value_bits: u64,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedEndV1 {
        pub outcome: NativePhysicsEventPlanRecordedOutcomeV1,
        pub complete: bool,
        pub status: NativePhysicsEventPlanRecordedStatusV1,
        pub next_ordinal: u64,
        pub accepted_prefix: u64,
        pub retained_prefix: u64,
        pub emitted_accepted_prefix: u64,
        pub emitted_retained_prefix: u64,
        pub emitted_prefix: u64,
        pub completed_actions: u64,
        pub emitted_actions: u64,
        pub committed_event_prefix: u64,
        pub committed_begin_prefix: u64,
        pub emitted_event_prefix: u64,
        pub emitted_begin_prefix: u64,
        pub response_before_end: u64,
        pub flushed_before_end: u64,
        pub work_spent: u128,
        pub payload_before_end: u64,
        pub peak_resident_bytes: u64,
        pub time_bits: u64,
    }
);
// Actual bounded Action evidence is stored inline (784 bytes on this build).
// Boxing would violate the fixed no-allocation reader contract; the full
// enum is explicitly counted in the metadata role proof.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsEventPlanRecordedEventV1<'a> {
    Header(NativePhysicsEventPlanRecordedHeaderV1),
    Action(NativePhysicsEventPlanRecordedActionV1),
    StateBegin {
        state: NativePhysicsEventPlanRecordedStateV1,
        nonlinear_json: &'a str,
        physical_json: &'a str,
    },
    Point(NativePhysicsEventPlanRecordedPointV1),
    End(NativePhysicsEventPlanRecordedEndV1),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsEventPlanRecordedProgressV1 {
    pub frame_bytes: u64,
    pub frames: u64,
    pub complete_prefix: u64,
    pub complete_accepted_prefix: u64,
    pub complete_retained_prefix: u64,
    pub actions: u64,
    pub reported_event_prefix: u64,
    pub reported_begin_prefix: u64,
    pub status: Option<NativePhysicsEventPlanRecordedStatusV1>,
    pub next_ordinal: u64,
    pub active_ordinal: Option<u64>,
    pub observations_in_active: u64,
    pub expected_groups: u8,
    pub last_committed_time_bits: Option<u64>,
    pub ended: bool,
}
record!(
    enum NativePhysicsEventPlanRecordedErrorCodeV1 {
        InvalidOptions,
        InputLimit,
        FrameExtent,
        FrameSyntax,
        Protocol,
        Selection,
        Value,
        Incomplete,
        Consumer,
        Cancelled,
    }
);
record!(
    struct NativePhysicsEventPlanRecordedErrorV1 {
        pub code: NativePhysicsEventPlanRecordedErrorCodeV1,
        pub offset: u64,
    }
);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsEventPlanRecordedConsumerStopV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsEventPlanRecordedStreamProgressV1 {
    pub decoded: NativePhysicsEventPlanRecordedProgressV1,
    pub received_bytes: u64,
    pub delivered_events: u64,
    pub buffered_bytes: u64,
    pub finished: bool,
}
use NativePhysicsEventPlanRecordedActionResultV1 as ActionResult;
use NativePhysicsEventPlanRecordedActionV1 as Action;
use NativePhysicsEventPlanRecordedBracketV1 as Bracket;
use NativePhysicsEventPlanRecordedConsumerStopV1 as ConsumerStop;
use NativePhysicsEventPlanRecordedControllerOutcomeV1 as ControllerOutcome;
use NativePhysicsEventPlanRecordedDispositionV1 as Disposition;
use NativePhysicsEventPlanRecordedEndV1 as End;
use NativePhysicsEventPlanRecordedErrorCodeV1 as ErrorCode;
use NativePhysicsEventPlanRecordedErrorV1 as Error;
use NativePhysicsEventPlanRecordedEventV1 as Event;
use NativePhysicsEventPlanRecordedFailureV1 as Failure;
use NativePhysicsEventPlanRecordedHeaderV1 as Header;
use NativePhysicsEventPlanRecordedMethodV1 as Method;
use NativePhysicsEventPlanRecordedOptionsV1 as Options;
use NativePhysicsEventPlanRecordedOutcomeV1 as Outcome;
use NativePhysicsEventPlanRecordedPointV1 as Point;
use NativePhysicsEventPlanRecordedProgressV1 as Progress;
use NativePhysicsEventPlanRecordedRoleV1 as Role;
use NativePhysicsEventPlanRecordedSampleV1 as Sample;
use NativePhysicsEventPlanRecordedSideV1 as Side;
use NativePhysicsEventPlanRecordedStateV1 as State;
use NativePhysicsEventPlanRecordedStatusV1 as Status;
use NativePhysicsEventPlanRecordedStopReasonV1 as StopReason;
use NativePhysicsEventPlanRecordedStreamProgressV1 as StreamProgress;
use NativePhysicsEventPlanRecordedWorkV1 as Work;
type R<T> = Result<T, Error>;
pub trait NativePhysicsEventPlanRecordedConsumerV1 {
    fn consume(&mut self, event: Event<'_>) -> Result<(), ConsumerStop>;
}
use NativePhysicsEventPlanRecordedConsumerV1 as Consumer;

fn mapped(c: Code) -> ErrorCode {
    match c {
        Code::FrameSyntax => ErrorCode::FrameSyntax,
        Code::Value => ErrorCode::Value,
        Code::Selection => ErrorCode::Selection,
        Code::FrameExtent => ErrorCode::FrameExtent,
        Code::Incomplete => ErrorCode::Incomplete,
        Code::InvalidOptions => ErrorCode::InvalidOptions,
        Code::InputLimit => ErrorCode::InputLimit,
        Code::Cancelled => ErrorCode::Cancelled,
        _ => ErrorCode::Protocol,
    }
}
fn inc(x: u64) -> Parsed<u64> {
    x.checked_add(1).ok_or(Code::Protocol)
}
fn add(a: u64, b: u64) -> Parsed<u64> {
    a.checked_add(b).ok_or(Code::Protocol)
}
fn key_u(p: &mut Parser<'_>, k: &[u8]) -> Parsed<u64> {
    p.lit(k)?;
    p.u64()
}
fn key_bits(p: &mut Parser<'_>, k: &[u8]) -> Parsed<u64> {
    p.lit(k)?;
    let b = p.bits()?;
    recorded_finite(b)?;
    Ok(b)
}
fn key_u128(p: &mut Parser<'_>, k: &[u8]) -> Parsed<u128> {
    p.lit(k)?;
    p.uint()
}
fn key_opt(p: &mut Parser<'_>, k: &[u8]) -> Parsed<Option<u64>> {
    p.lit(k)?;
    p.option_u64()
}
fn key_bool(p: &mut Parser<'_>, k: &[u8]) -> Parsed<bool> {
    p.lit(k)?;
    parse_bool(p)
}
fn opt<T>(p: &mut Parser<'_>, f: impl FnOnce(&mut Parser<'_>) -> Parsed<T>) -> Parsed<Option<T>> {
    if p.peek() == Some(b'n') {
        p.lit(b"null")?;
        Ok(None)
    } else {
        f(p).map(Some)
    }
}
fn read_owners<const N: usize>(p: &mut Parser<'_>, k: &[u8]) -> Parsed<[Owner; N]> {
    p.lit(k)?;
    p.lit(b"[")?;
    let mut owners = [Owner {
        slot: 0,
        generation: 0,
    }; N];
    for (i, o) in owners.iter_mut().enumerate() {
        if i != 0 {
            p.lit(b",")?;
        }
        *o = recorded_owner(p)?;
    }
    p.lit(b"]")?;
    Ok(owners)
}
fn work(p: &mut Parser<'_>) -> Parsed<Work> {
    let w = recorded_work(p)?;
    Ok(Work {
        prepaid: w.prepaid,
        authorized: w.authorized,
        unused: w.unused,
        actions: w.actions,
        refills: w.refills,
        barriers: w.barriers,
    })
}
fn opt_work(p: &mut Parser<'_>, k: &[u8]) -> Parsed<Option<Work>> {
    p.lit(k)?;
    opt(p, work)
}
fn stop_label(p: &mut Parser<'_>) -> Parsed<StopReason> {
    use StopReason::*;
    Ok(match p.string()? {
        b"finished" => Finished,
        b"refined_interval_clear" => RefinedIntervalClear,
        b"InvalidStepBounds" => InvalidStepBounds,
        b"InvalidTolerance" => InvalidTolerance,
        b"InvalidEnd" => InvalidEnd,
        b"InvalidAttemptLimits" => InvalidAttemptLimits,
        b"ProgramExterior" => ProgramExterior,
        b"MinStep" => MinStep,
        b"UnrepresentableGrid" => UnrepresentableGrid,
        b"AttemptLimit" => AttemptLimit,
        b"RejectLimit" => RejectLimit,
        b"LowerFailure" => LowerFailure,
        b"DecisionFailure" => DecisionFailure,
        b"ControllerFailure" => ControllerFailure,
        b"Invariant" => Invariant,
        b"InvalidGuardCoordinate" => InvalidGuardCoordinate,
        b"InvalidGuardUnit" => InvalidGuardUnit,
        b"InvalidGuardThreshold" => InvalidGuardThreshold,
        b"GuardCrossing" => GuardCrossing,
        b"GuardFailure" => GuardFailure,
        b"InvalidLocalizationWidth" => InvalidLocalizationWidth,
        b"LocalizationLimit" => LocalizationLimit,
        b"LocalizationPlanFailure" => LocalizationPlanFailure,
        b"LocalizationDecisionFailure" => LocalizationDecisionFailure,
        _ => return Err(Code::Protocol),
    })
}
fn status(p: &mut Parser<'_>) -> Parsed<Status> {
    p.lit(b",\"status\":")?;
    let label = p.string()?;
    p.lit(b",\"stop_reason\":")?;
    let reason = opt(p, stop_label)?;
    match (label, reason) {
        (b"segment_ready", None) => Ok(Status::SegmentReady),
        (b"endpoint_ready", None) => Ok(Status::EndpointReady),
        (b"restart_pending", None) => Ok(Status::RestartPending),
        (b"complete", None) => Ok(Status::Complete),
        (b"stopped", Some(r)) => Ok(Status::Stopped(r)),
        _ => Err(Code::Protocol),
    }
}
fn controller(p: &mut Parser<'_>) -> Parsed<ControllerOutcome> {
    Ok(match p.string()? {
        b"accepted" => ControllerOutcome::Accepted,
        b"rejected" => ControllerOutcome::Rejected,
        b"finished" => ControllerOutcome::Finished,
        b"stopped" => ControllerOutcome::Stopped,
        _ => return Err(Code::Protocol),
    })
}
fn failure(p: &mut Parser<'_>) -> Parsed<Failure> {
    Ok(match p.string()? {
        b"foreign_roster" => Failure::ForeignRoster,
        b"auth" => Failure::Auth,
        b"input" => Failure::Input,
        b"selection" => Failure::Selection,
        b"segment" => Failure::Segment,
        b"event" => Failure::Event,
        b"restart" => Failure::Restart,
        _ => return Err(Code::Protocol),
    })
}
fn crossing(p: &mut Parser<'_>) -> Parsed<[u8; 2]> {
    p.lit(b"[")?;
    let a = p.u64()?;
    p.lit(b",")?;
    let b = p.u64()?;
    p.lit(b"]")?;
    match (a, b) {
        (0, 1) => Ok([0, 1]),
        (1, 2) => Ok([1, 2]),
        _ => Err(Code::Protocol),
    }
}
fn bracket(p: &mut Parser<'_>) -> Parsed<Bracket> {
    let left_lineage = key_u(p, b"{\"left_lineage\":")?;
    let right_lineage = key_u(p, b",\"right_lineage\":")?;
    let left_time_bits = key_bits(p, b",\"left_time_bits\":")?;
    let right_time_bits = key_bits(p, b",\"right_time_bits\":")?;
    let left_value_bits = key_bits(p, b",\"left_value_bits\":")?;
    let right_value_bits = key_bits(p, b",\"right_value_bits\":")?;
    let width_upper_bits = key_bits(p, b",\"width_upper_bits\":")?;
    let trial_midpoint_time_bits = key_bits(p, b",\"trial_midpoint_time_bits\":")?;
    let trial_target_time_bits = key_bits(p, b",\"trial_target_time_bits\":")?;
    p.lit(b"}")?;
    let l = f64::from_bits(left_time_bits);
    let r = f64::from_bits(right_time_bits);
    let w = f64::from_bits(width_upper_bits);
    let diff = r - l;
    protocol(
        left_lineage > 0
            && right_lineage > left_lineage
            && l < r
            && diff.is_finite()
            && diff > 0.
            && w >= diff
            && f64::from_bits(trial_midpoint_time_bits) < f64::from_bits(trial_target_time_bits),
    )?;
    Ok(Bracket {
        left_lineage,
        right_lineage,
        left_time_bits,
        right_time_bits,
        left_value_bits,
        right_value_bits,
        width_upper_bits,
        trial_midpoint_time_bits,
        trial_target_time_bits,
    })
}
fn begin_work(p: &mut Parser<'_>) -> Parsed<[Work; 3]> {
    p.lit(b"[")?;
    let a = work(p)?;
    p.lit(b",")?;
    let b = work(p)?;
    p.lit(b",")?;
    let c = work(p)?;
    p.lit(b"]")?;
    Ok([a, b, c])
}
fn owner_set(h: &Header) -> [Option<Owner>; 10] {
    [
        Some(h.source_owner_ids[0]),
        Some(h.source_owner_ids[1]),
        Some(h.structure_owner_ids[0]),
        Some(h.structure_owner_ids[1]),
        h.branch_kind_owner_id,
        Some(h.left_drive_owner_ids[0]),
        Some(h.left_drive_owner_ids[1]),
        Some(h.left_drive_owner_ids[2]),
        Some(h.right_drive_owner_ids[1]),
        Some(h.right_drive_owner_ids[2]),
    ]
}
fn header(p: &mut Parser<'_>, index: u64) -> Parsed<Header> {
    p.lit(b",\"scope\":")?;
    p.label(b"event-plan-discrete")?;
    p.lit(b",\"format\":")?;
    p.label(b"NVMNATEXT3")?;
    let nodes = key_u(p, b",\"nodes\":")?;
    let devices = key_u(p, b",\"devices\":")?;
    let unknowns = key_u(p, b",\"unknowns\":")?;
    let diode_devices = key_u(p, b",\"diode_devices\":")?;
    let source_owner_ids = read_owners(p, b",\"source_owner_ids\":")?;
    let structure_owner_ids = read_owners(p, b",\"structure_owner_ids\":")?;
    p.lit(b",\"branch_kind_owner_id\":")?;
    let branch_kind_owner_id = opt(p, recorded_owner)?;
    let left_drive_owner_ids = read_owners(p, b",\"left_drive_owner_ids\":")?;
    let right_drive_owner_ids = read_owners(p, b",\"right_drive_owner_ids\":")?;
    let left_knots = key_u(p, b",\"left_knots\":")?;
    let right_knots = key_u(p, b",\"right_knots\":")?;
    let row_count = key_u(p, b",\"row_count\":")?;
    let initial_time_bits = key_bits(p, b",\"initial_time_bits\":")?;
    let observe_start = key_u(p, b",\"observe_start\":")?;
    let observe_count = key_u(p, b",\"observe_count\":")?;
    let end = add(observe_start, observe_count)?;
    protocol(
        nodes > 0
            && devices > 0
            && unknowns >= nodes
            && unknowns - nodes <= devices
            && diode_devices <= devices
            && left_knots > 0
            && right_knots > 0
            && observe_count > 0
            && end <= unknowns
            && left_drive_owner_ids[0] == right_drive_owner_ids[0],
    )?;
    if index < observe_start || index >= end {
        return Err(Code::Selection);
    }
    let h = Header {
        nodes,
        devices,
        unknowns,
        diode_devices,
        source_owner_ids,
        structure_owner_ids,
        branch_kind_owner_id,
        left_drive_owner_ids,
        right_drive_owner_ids,
        left_knots,
        right_knots,
        row_count,
        initial_time_bits,
        observe_start,
        observe_count,
        index,
        unit: actual_unit(index, nodes),
    };
    let owners = owner_set(&h);
    for (i, a) in owners.iter().enumerate() {
        if let Some(a) = a {
            protocol(!owners[..i].iter().flatten().any(|b| b.slot == a.slot))?;
        }
    }
    Ok(h)
}
fn parse_action(p: &mut Parser<'_>) -> Parsed<Action> {
    let action = key_u(p, b",\"action\":")?;
    let ordinal_before = key_u(p, b",\"ordinal_before\":")?;
    let ordinal_after = key_u(p, b",\"ordinal_after\":")?;
    p.lit(b",\"result\":")?;
    let result = match p.string()? {
        b"segment" => ActionResult::Segment,
        b"transition" => ActionResult::Transition,
        b"failure" => ActionResult::Failure,
        _ => return Err(Code::Protocol),
    };
    let status = status(p)?;
    p.lit(b",\"controller_outcome\":")?;
    let controller_outcome = opt(p, controller)?;
    p.lit(b",\"crossing\":")?;
    let crossing = opt(p, crossing)?;
    p.lit(b",\"bracket\":")?;
    let bracket = opt(p, bracket)?;
    let retained = key_bool(p, b",\"retained\":")?;
    let selection = opt_work(p, b",\"selection\":")?;
    let active_selection_work = opt_work(p, b",\"active_selection_work\":")?;
    let event_committed = key_bool(p, b",\"event_committed\":")?;
    let begin_committed = key_bool(p, b",\"begin_committed\":")?;
    let event_lineage = key_opt(p, b",\"event_lineage\":")?;
    let event_publication = opt_work(p, b",\"event_publication\":")?;
    p.lit(b",\"begin_work\":")?;
    let begin_work = opt(p, begin_work)?;
    p.lit(b",\"failure\":")?;
    let failure = opt(p, failure)?;
    protocol(
        selection.is_none_or(|w| w.authorized == 64)
            && active_selection_work.is_none_or(|w| w.authorized <= 64)
            && !(selection.is_some() && active_selection_work.is_some())
            && event_committed == event_lineage.is_some()
            && event_committed == event_publication.is_some()
            && event_lineage.is_none_or(|v| v > 0)
            && event_publication.is_none_or(|w| w.authorized == 64)
            && begin_committed == begin_work.is_some()
            && begin_work.is_none_or(|w| {
                [w[0].authorized, w[1].authorized, w[2].authorized] == [64, 64, 128]
            }),
    )?;
    Ok(Action {
        action,
        ordinal_before,
        ordinal_after,
        result,
        status,
        controller_outcome,
        crossing,
        bracket,
        retained,
        selection,
        active_selection_work,
        event_committed,
        begin_committed,
        event_lineage,
        event_publication,
        begin_work,
        failure,
    })
}

#[derive(Clone, Copy)]
struct Active {
    state: State,
    selected: Option<u64>,
}
#[derive(Clone, Copy)]
pub struct NativePhysicsEventPlanRecordedFrameDecoderV1 {
    index: u64,
    header: Option<Header>,
    end: Option<End>,
    progress: Progress,
    active: Option<Active>,
    current: Option<State>,
    retained_midpoint: Option<State>,
    retained_fine: Option<State>,
    retained_bracket: Option<Bracket>,
    last_lineage: u64,
    last_action: Option<Action>,
    output_work: u128,
}
use NativePhysicsEventPlanRecordedFrameDecoderV1 as FrameDecoder;
impl FrameDecoder {
    pub fn new(index: u64) -> Self {
        Self {
            index,
            header: None,
            end: None,
            progress: Progress::default(),
            active: None,
            current: None,
            retained_midpoint: None,
            retained_fine: None,
            retained_bracket: None,
            last_lineage: 0,
            last_action: None,
            output_work: 0,
        }
    }
    pub fn progress(&self) -> Progress {
        self.progress
    }
    pub fn header(&self) -> Option<Header> {
        self.header
    }
    pub fn end(&self) -> Option<End> {
        self.end
    }
    fn error(&self, code: ErrorCode) -> Error {
        Error {
            code,
            offset: self.progress.frame_bytes,
        }
    }
    pub fn finish(&self) -> R<End> {
        if self.progress.ended && self.active.is_none() && self.progress.expected_groups == 0 {
            self.end.ok_or(self.error(ErrorCode::Incomplete))
        } else {
            Err(self.error(ErrorCode::Incomplete))
        }
    }
    pub fn consume_frame<'a>(&mut self, line: &'a [u8]) -> R<Option<Event<'a>>> {
        if line.is_empty()
            || line.len() > NATIVE_PHYSICS_EVENT_PLAN_RECORDED_FRAME_BYTES_V1
            || line.last() != Some(&b'\n')
            || line[..line.len() - 1].contains(&b'\n')
        {
            return Err(self.error(ErrorCode::FrameExtent));
        }
        if self.progress.ended {
            return Err(self.error(ErrorCode::Protocol));
        }
        let raw = &line[..line.len() - 1];
        std::str::from_utf8(raw).map_err(|_| self.error(ErrorCode::FrameSyntax))?;
        let bytes = self
            .progress
            .frame_bytes
            .checked_add(line.len() as u64)
            .ok_or(self.error(ErrorCode::Protocol))?;
        let frames = self
            .progress
            .frames
            .checked_add(1)
            .ok_or(self.error(ErrorCode::Protocol))?;
        let mut next = *self;
        let event = next.decode(raw).map_err(|c| self.error(mapped(c)))?;
        next.progress.frame_bytes = bytes;
        next.progress.frames = frames;
        *self = next;
        Ok(event)
    }
    fn charge_output(&mut self, tariff: u128) -> Parsed<()> {
        self.output_work = self.output_work.checked_add(tariff).ok_or(Code::Protocol)?;
        Ok(())
    }
    fn decode<'a>(&mut self, raw: &'a [u8]) -> Parsed<Option<Event<'a>>> {
        let mut p = Parser::new(raw);
        p.lit(b"{\"schema\":")?;
        protocol(p.u64()? == 5)?;
        p.lit(b",\"kind\":")?;
        let kind = p.string()?;
        let event = match kind {
            b"header" => {
                protocol(self.header.is_none())?;
                let h = header(&mut p, self.index)?;
                self.progress.status = Some(if h.row_count == 0 {
                    Status::Complete
                } else {
                    Status::SegmentReady
                });
                self.progress.expected_groups = 1;
                self.header = Some(h);
                self.charge_output(256)?;
                Some(Event::Header(h))
            }
            b"action" => {
                let a = parse_action(&mut p)?;
                self.admit_action(a)?;
                self.charge_output(256)?;
                Some(Event::Action(a))
            }
            b"state_begin" => {
                let (state, nonlinear_json, physical_json) = self.admit_state(&mut p)?;
                self.charge_output(if self.header.ok_or(Code::Protocol)?.diode_devices == 0 {
                    192
                } else {
                    256
                })?;
                Some(Event::StateBegin {
                    state,
                    nonlinear_json,
                    physical_json,
                })
            }
            b"observations" => {
                let count = self.read_observations(&mut p)?;
                self.charge_output(128 + 8 * u128::from(count))?;
                None
            }
            b"state_end" => {
                let point = self.finish_state(&mut p)?;
                self.charge_output(128)?;
                Some(Event::Point(point))
            }
            b"end" => {
                self.charge_output(192)?;
                let end = self.admit_end(&mut p)?;
                Some(Event::End(end))
            }
            _ => return Err(Code::Protocol),
        };
        p.lit(b"}")?;
        p.done()?;
        Ok(event)
    }
    fn check_crossing(&self, a: &Action) -> Parsed<()> {
        let current = self.current.ok_or(Code::Protocol)?;
        if let Some(c) = a.crossing {
            if let Some(b) = a.bracket {
                match c {
                    [0, 1] => protocol(
                        b.left_lineage == current.lineage
                            && b.left_time_bits == current.time_bits
                            && b.right_time_bits == b.trial_midpoint_time_bits,
                    )?,
                    [1, 2] => protocol(
                        b.left_lineage > current.lineage
                            && b.left_time_bits == b.trial_midpoint_time_bits
                            && b.right_time_bits == b.trial_target_time_bits
                            && f64::from_bits(b.left_time_bits) > f64::from_bits(current.time_bits),
                    )?,
                    _ => return Err(Code::Protocol),
                }
            } else {
                protocol(a.result == ActionResult::Failure)?;
            }
        } else {
            protocol(a.bracket.is_none())?;
        }
        Ok(())
    }
    fn check_event_action(&self, a: &Action) -> Parsed<()> {
        let fine = self.retained_fine.ok_or(Code::Protocol)?;
        protocol(
            self.retained_midpoint.is_some()
                && a.bracket == self.retained_bracket
                && a.bracket.is_some()
                && a.selection.is_some()
                && a.active_selection_work.is_none()
                && a.event_committed
                && a.event_lineage.is_some_and(|v| v > fine.lineage)
                && a.controller_outcome.is_none()
                && a.crossing.is_none()
                && !a.retained,
        )
    }
    fn admit_action(&mut self, a: Action) -> Parsed<()> {
        let h = self.header.ok_or(Code::Protocol)?;
        let prior = self.progress.status.ok_or(Code::Protocol)?;
        protocol(
            self.current.is_some()
                && self.progress.expected_groups == 0
                && self.active.is_none()
                && self
                    .last_action
                    .is_none_or(|v| v.result != ActionResult::Failure)
                && matches!(prior, Status::SegmentReady | Status::EndpointReady)
                && a.action == self.progress.actions
                && a.ordinal_before == self.progress.next_ordinal
                && a.ordinal_before < h.row_count,
        )?;
        let groups = match a.result {
            ActionResult::Segment => {
                protocol(
                    prior == Status::SegmentReady
                        && a.ordinal_after == a.ordinal_before
                        && a.selection.is_none()
                        && a.active_selection_work.is_none()
                        && !a.event_committed
                        && !a.begin_committed
                        && a.failure.is_none()
                        && a.controller_outcome.is_some(),
                )?;
                self.check_crossing(&a)?;
                if a.retained {
                    protocol(
                        a.status == Status::EndpointReady
                            && a.crossing == Some([1, 2])
                            && a.bracket.is_some()
                            && a.controller_outcome == Some(ControllerOutcome::Stopped)
                            && self.retained_midpoint.is_none()
                            && self.retained_fine.is_none(),
                    )?;
                    self.retained_bracket = a.bracket;
                    2
                } else {
                    protocol(matches!(
                        a.status,
                        Status::SegmentReady | Status::Stopped(_)
                    ))?;
                    if a.controller_outcome == Some(ControllerOutcome::Accepted) {
                        protocol(a.crossing.is_none() && a.bracket.is_none())?;
                        2
                    } else {
                        if a.crossing.is_some() {
                            protocol(a.controller_outcome == Some(ControllerOutcome::Stopped))?;
                        }
                        0
                    }
                }
            }
            ActionResult::Transition => {
                protocol(
                    prior == Status::EndpointReady
                        && a.failure.is_none()
                        && a.begin_committed
                        && a.ordinal_after == inc(a.ordinal_before)?,
                )?;
                self.check_event_action(&a)?;
                protocol(
                    a.status
                        == if a.ordinal_after == h.row_count {
                            Status::Complete
                        } else {
                            Status::SegmentReady
                        },
                )?;
                1
            }
            ActionResult::Failure => {
                let cause = a.failure.ok_or(Code::Protocol)?;
                protocol(
                    a.ordinal_after == a.ordinal_before
                        && !a.retained
                        && !a.begin_committed
                        && (a.status == prior
                            || matches!(a.status, Status::Stopped(_) | Status::RestartPending)),
                )?;
                match cause {
                    Failure::Restart => {
                        protocol(
                            prior == Status::EndpointReady && a.status == Status::RestartPending,
                        )?;
                        self.check_event_action(&a)?;
                        1
                    }
                    Failure::Segment => {
                        protocol(
                            prior == Status::SegmentReady
                                && a.status != Status::RestartPending
                                && a.selection.is_none()
                                && a.active_selection_work.is_none()
                                && !a.event_committed,
                        )?;
                        self.check_crossing(&a)?;
                        if a.controller_outcome == Some(ControllerOutcome::Accepted) {
                            protocol(a.crossing.is_none() && a.bracket.is_none())?;
                            2
                        } else {
                            0
                        }
                    }
                    Failure::Event => {
                        protocol(
                            prior == Status::EndpointReady
                                && a.status != Status::RestartPending
                                && a.selection.is_some()
                                && a.active_selection_work.is_none()
                                && !a.event_committed
                                && a.controller_outcome.is_none()
                                && a.crossing.is_none()
                                && a.bracket.is_none(),
                        )?;
                        0
                    }
                    Failure::ForeignRoster
                    | Failure::Auth
                    | Failure::Input
                    | Failure::Selection => {
                        protocol(
                            a.status != Status::RestartPending
                                && !a.event_committed
                                && a.controller_outcome.is_none()
                                && a.crossing.is_none()
                                && a.bracket.is_none()
                                && (a.active_selection_work.is_none()
                                    || cause == Failure::Selection)
                                && a.selection.is_none()
                                && (cause != Failure::Selection || prior == Status::EndpointReady),
                        )?;
                        0
                    }
                }
            }
        };
        self.progress.actions = inc(self.progress.actions)?;
        if a.event_committed {
            self.progress.reported_event_prefix = inc(self.progress.reported_event_prefix)?;
        }
        if a.begin_committed {
            self.progress.reported_begin_prefix = inc(self.progress.reported_begin_prefix)?;
        }
        self.progress.next_ordinal = a.ordinal_after;
        self.progress.status = Some(a.status);
        self.progress.expected_groups = groups;
        self.last_action = Some(a);
        Ok(())
    }
    fn expected_role(&self) -> Parsed<Role> {
        let n = self.progress.expected_groups;
        protocol(n > 0)?;
        match self.last_action {
            None => {
                protocol(n == 1 && self.current.is_none())?;
                Ok(Role::Initial)
            }
            Some(a) if a.event_committed => {
                protocol(n == 1)?;
                Ok(Role::Event)
            }
            Some(a) if a.retained => {
                if n == 2 {
                    Ok(Role::RetainedMidpoint)
                } else if n == 1 {
                    Ok(Role::RetainedFine)
                } else {
                    Err(Code::Protocol)
                }
            }
            Some(a) if a.controller_outcome == Some(ControllerOutcome::Accepted) => {
                if n == 2 {
                    Ok(Role::Midpoint)
                } else if n == 1 {
                    Ok(Role::Fine)
                } else {
                    Err(Code::Protocol)
                }
            }
            _ => Err(Code::Protocol),
        }
    }
    fn check_state(&self, s: &State) -> Parsed<()> {
        let h = self.header.ok_or(Code::Protocol)?;
        protocol(
            self.active.is_none()
                && s.ordinal == self.progress.complete_prefix
                && s.role == self.expected_role()?
                && s.lineage > self.last_lineage
                && s.action == self.last_action.map(|a| a.action)
                && s.committed == !matches!(s.role, Role::RetainedMidpoint | Role::RetainedFine),
        )?;
        let knots = match s.side {
            Side::Left => h.left_knots,
            Side::Right => h.right_knots,
        };
        protocol(
            s.lower_knot_index < knots
                && s.upper_knot_index < knots
                && match s.sample {
                    Sample::Exact => s.lower_knot_index == s.upper_knot_index,
                    Sample::Interpolated => inc(s.lower_knot_index)? == s.upper_knot_index,
                },
        )?;
        // All header roles remain simultaneously live. Numerical state owners
        // may alias earlier numerical state owners, but never those carrier roles.
        protocol(
            !owner_set(&h)
                .iter()
                .flatten()
                .any(|o| o.slot == s.x_owner_id.slot),
        )?;
        let now = f64::from_bits(s.time_bits);
        match s.role {
            Role::Initial => protocol(
                s.method == Method::Initial
                    && s.side == Side::Left
                    && s.lineage == 1
                    && s.predecessor.is_none()
                    && s.step_index == 0
                    && s.h_bits.is_none()
                    && s.time_bits == h.initial_time_bits,
            ),
            Role::Event => {
                let fine = self.retained_fine.ok_or(Code::Protocol)?;
                let a = self.last_action.ok_or(Code::Protocol)?;
                protocol(
                    s.method == Method::Event
                        && s.h_bits.is_none()
                        && s.side != fine.side
                        && s.time_bits == fine.time_bits
                        && s.predecessor == Some(fine.lineage)
                        && s.step_index == inc(fine.step_index)?
                        && a.event_lineage == Some(s.lineage),
                )
            }
            _ => {
                let prev = if s.role == Role::RetainedFine {
                    self.retained_midpoint
                } else {
                    self.current
                }
                .ok_or(Code::Protocol)?;
                let dt = now - f64::from_bits(prev.time_bits);
                let hbits = s.h_bits.ok_or(Code::Protocol)?;
                let dt_wire = recorded_finite(hbits)?;
                protocol(
                    s.method == Method::BackwardEuler
                        && s.side == prev.side
                        && dt.is_finite()
                        && dt > 0.
                        && dt_wire > 0.
                        && hbits == dt.to_bits()
                        && s.predecessor == Some(prev.lineage)
                        && s.step_index == inc(prev.step_index)?,
                )?;
                if matches!(s.role, Role::Fine | Role::RetainedFine) {
                    protocol(prev.h_bits == Some(hbits))?;
                }
                if matches!(s.role, Role::RetainedMidpoint | Role::RetainedFine) {
                    let b = self.retained_bracket.ok_or(Code::Protocol)?;
                    protocol(if s.role == Role::RetainedMidpoint {
                        s.time_bits == b.left_time_bits && s.lineage == b.left_lineage
                    } else {
                        s.time_bits == b.right_time_bits && s.lineage == b.right_lineage
                    })?;
                }
                Ok(())
            }
        }
    }
    fn admit_state<'a>(&mut self, p: &mut Parser<'a>) -> Parsed<(State, &'a str, &'a str)> {
        let h = self.header.ok_or(Code::Protocol)?;
        let ordinal = key_u(p, b",\"ordinal\":")?;
        let action = key_opt(p, b",\"action\":")?;
        p.lit(b",\"role\":")?;
        let role = match p.string()? {
            b"initial" => Role::Initial,
            b"midpoint" => Role::Midpoint,
            b"fine" => Role::Fine,
            b"retained_midpoint" => Role::RetainedMidpoint,
            b"retained_fine" => Role::RetainedFine,
            b"event" => Role::Event,
            _ => return Err(Code::Protocol),
        };
        let committed = key_bool(p, b",\"committed\":")?;
        p.lit(b",\"side\":")?;
        let side = match p.string()? {
            b"L" => Side::Left,
            b"R" => Side::Right,
            _ => return Err(Code::Protocol),
        };
        p.lit(b",\"method\":")?;
        let method = match p.string()? {
            b"initial" => Method::Initial,
            b"be" => Method::BackwardEuler,
            b"event" => Method::Event,
            _ => return Err(Code::Protocol),
        };
        let time_bits = key_bits(p, b",\"time_bits\":")?;
        p.lit(b",\"time\":")?;
        p.finite_bits(time_bits)?;
        p.lit(b",\"h_bits\":")?;
        let h_bits = opt(p, |p| p.bits())?;
        if let Some(bits) = h_bits {
            recorded_finite(bits)?;
        }
        let lineage = key_u(p, b",\"lineage\":")?;
        let predecessor = key_opt(p, b",\"predecessor\":")?;
        let step_index = key_u(p, b",\"step_index\":")?;
        p.lit(b",\"x_owner_id\":")?;
        let x_owner_id = recorded_owner(p)?;
        protocol(
            key_u(p, b",\"observe_start\":")? == h.observe_start
                && key_u(p, b",\"observe_count\":")? == h.observe_count,
        )?;
        p.lit(b",\"sample\":")?;
        let sample = match p.string()? {
            b"exact" => Sample::Exact,
            b"interpolated" => Sample::Interpolated,
            _ => return Err(Code::Protocol),
        };
        let lower_knot_index = key_u(p, b",\"lower_knot_index\":")?;
        let upper_knot_index = key_u(p, b",\"upper_knot_index\":")?;
        p.lit(b",\"disposition\":")?;
        let disposition = match p.string()? {
            b"repinned-adequate" => Disposition::RepinnedAdequate,
            b"moved-corrected" => Disposition::MovedCorrected,
            _ => return Err(Code::Protocol),
        };
        p.lit(b",\"nonlinear\":")?;
        let start = p.at;
        recorded_counts(p)?;
        let nonlinear_json =
            std::str::from_utf8(&p.raw[start..p.at]).map_err(|_| Code::FrameSyntax)?;
        let physical_authorized = key_u128(p, b",\"physical_authorized\":")?;
        let start = p.at + b",\"physical\":".len();
        physical(
            p,
            if method == Method::BackwardEuler {
                b"be"
            } else {
                b"initial"
            },
            h.diode_devices,
        )?;
        let physical_json =
            std::str::from_utf8(&p.raw[start..p.at]).map_err(|_| Code::FrameSyntax)?;
        let state = State {
            ordinal,
            action,
            role,
            committed,
            side,
            method,
            time_bits,
            h_bits,
            lineage,
            predecessor,
            step_index,
            x_owner_id,
            sample,
            lower_knot_index,
            upper_knot_index,
            disposition,
            physical_authorized,
        };
        self.check_state(&state)?;
        self.active = Some(Active {
            state,
            selected: None,
        });
        self.progress.active_ordinal = Some(ordinal);
        self.progress.observations_in_active = 0;
        Ok((state, nonlinear_json, physical_json))
    }
    fn read_observations(&mut self, p: &mut Parser<'_>) -> Parsed<u64> {
        let h = self.header.ok_or(Code::Protocol)?;
        let active = self.active.as_mut().ok_or(Code::Protocol)?;
        protocol(key_u(p, b",\"ordinal\":")? == active.state.ordinal)?;
        let first = key_u(p, b",\"first_index\":")?;
        let count = key_u(p, b",\"count\":")?;
        let observed = self.progress.observations_in_active;
        protocol(
            first == add(h.observe_start, observed)?
                && count > 0
                && count
                    == h.observe_count
                        .checked_sub(observed)
                        .ok_or(Code::Protocol)?
                        .min(32),
        )?;
        p.lit(b",\"values\":[")?;
        for i in 0..count {
            if p.peek() == Some(b']') {
                return Err(Code::Protocol);
            }
            if i != 0 {
                p.lit(b",")?;
            }
            let index = key_u(p, b"{\"index\":")?;
            protocol(index == add(first, i)?)?;
            p.lit(b",\"unit\":")?;
            protocol(unit(p)? == actual_unit(index, h.nodes))?;
            let bits = key_bits(p, b",\"bits\":")?;
            p.lit(b",\"value\":")?;
            p.finite_bits(bits)?;
            p.lit(b"}")?;
            if index == h.index {
                protocol(active.selected.is_none())?;
                active.selected = Some(bits);
            }
        }
        if p.peek() == Some(b',') {
            return Err(if p.raw.get(p.at + 1) == Some(&b']') {
                Code::FrameSyntax
            } else {
                Code::Protocol
            });
        }
        p.lit(b"]")?;
        self.progress.observations_in_active = add(observed, count)?;
        Ok(count)
    }
    fn finish_state(&mut self, p: &mut Parser<'_>) -> Parsed<Point> {
        let h = self.header.ok_or(Code::Protocol)?;
        let a = self.active.ok_or(Code::Protocol)?;
        protocol(
            key_u(p, b",\"ordinal\":")? == a.state.ordinal
                && key_u(p, b",\"observe_count\":")? == h.observe_count
                && self.progress.observations_in_active == h.observe_count,
        )?;
        let value_bits = a.selected.ok_or(Code::Protocol)?;
        let s = a.state;
        self.progress.complete_prefix = inc(self.progress.complete_prefix)?;
        if s.committed {
            self.progress.complete_accepted_prefix = inc(self.progress.complete_accepted_prefix)?;
            self.current = Some(s);
            self.progress.last_committed_time_bits = Some(s.time_bits);
            if s.role == Role::Event {
                self.retained_midpoint = None;
                self.retained_fine = None;
                self.retained_bracket = None;
            }
        } else {
            self.progress.complete_retained_prefix = inc(self.progress.complete_retained_prefix)?;
            if s.role == Role::RetainedMidpoint {
                self.retained_midpoint = Some(s);
            } else {
                self.retained_fine = Some(s);
            }
        }
        self.last_lineage = s.lineage;
        self.active = None;
        self.progress.active_ordinal = None;
        self.progress.observations_in_active = 0;
        self.progress.expected_groups = self
            .progress
            .expected_groups
            .checked_sub(1)
            .ok_or(Code::Protocol)?;
        Ok(Point {
            state: s,
            index: h.index,
            unit: h.unit,
            value_bits,
        })
    }
    fn admit_end(&mut self, p: &mut Parser<'_>) -> Parsed<End> {
        let h = self.header.ok_or(Code::Protocol)?;
        let prior = self.progress;
        protocol(self.current.is_some() && self.active.is_none() && prior.expected_groups == 0)?;
        p.lit(b",\"scope\":")?;
        p.label(b"event-plan-discrete")?;
        p.lit(b",\"outcome\":")?;
        let outcome = match p.string()? {
            b"complete" => Outcome::Complete,
            b"stopped" => Outcome::Stopped,
            b"error" => Outcome::Error,
            _ => return Err(Code::Protocol),
        };
        let complete = key_bool(p, b",\"complete\":")?;
        let status = status(p)?;
        let next_ordinal = key_u(p, b",\"next_ordinal\":")?;
        let accepted_prefix = key_u(p, b",\"accepted_prefix\":")?;
        let retained_prefix = key_u(p, b",\"retained_prefix\":")?;
        let emitted_accepted_prefix = key_u(p, b",\"emitted_accepted_prefix\":")?;
        let emitted_retained_prefix = key_u(p, b",\"emitted_retained_prefix\":")?;
        let emitted_prefix = key_u(p, b",\"emitted_prefix\":")?;
        let completed_actions = key_u(p, b",\"completed_actions\":")?;
        let emitted_actions = key_u(p, b",\"emitted_actions\":")?;
        let committed_event_prefix = key_u(p, b",\"committed_event_prefix\":")?;
        let committed_begin_prefix = key_u(p, b",\"committed_begin_prefix\":")?;
        let emitted_event_prefix = key_u(p, b",\"emitted_event_prefix\":")?;
        let emitted_begin_prefix = key_u(p, b",\"emitted_begin_prefix\":")?;
        let response_before_end = key_u(p, b",\"response_before_end\":")?;
        let flushed_before_end = key_u(p, b",\"flushed_before_end\":")?;
        let work_spent = key_u128(p, b",\"work_spent\":")?;
        let payload_before_end = key_u(p, b",\"payload_before_end\":")?;
        let peak_resident_bytes = key_u(p, b",\"peak_resident_bytes\":")?;
        let time_bits = key_bits(p, b",\"time_bits\":")?;
        protocol(!key_bool(p, b",\"lte\":")? && !key_bool(p, b",\"verified_external\":")?)?;
        let failed = self
            .last_action
            .is_some_and(|a| a.result == ActionResult::Failure);
        protocol(match outcome {
            Outcome::Complete => {
                complete && !failed && status == Status::Complete && next_ordinal == h.row_count
            }
            Outcome::Stopped => !complete && !failed && matches!(status, Status::Stopped(_)),
            Outcome::Error => !complete && failed,
        })?;
        protocol(
            Some(status) == prior.status
                && next_ordinal == prior.next_ordinal
                && accepted_prefix == prior.complete_accepted_prefix
                && retained_prefix == prior.complete_retained_prefix
                && emitted_accepted_prefix == accepted_prefix
                && emitted_retained_prefix == retained_prefix
                && emitted_prefix == prior.complete_prefix
                && add(accepted_prefix, retained_prefix)? == emitted_prefix
                && completed_actions == prior.actions
                && emitted_actions == completed_actions
                && committed_event_prefix == prior.reported_event_prefix
                && emitted_event_prefix == committed_event_prefix
                && committed_begin_prefix == prior.reported_begin_prefix
                && emitted_begin_prefix == committed_begin_prefix
                && committed_begin_prefix == next_ordinal
                && response_before_end == prior.frame_bytes
                && flushed_before_end == prior.frame_bytes
                && payload_before_end >= response_before_end
                && work_spent >= self.output_work
                && Some(time_bits) == prior.last_committed_time_bits,
        )?;
        let end = End {
            outcome,
            complete,
            status,
            next_ordinal,
            accepted_prefix,
            retained_prefix,
            emitted_accepted_prefix,
            emitted_retained_prefix,
            emitted_prefix,
            completed_actions,
            emitted_actions,
            committed_event_prefix,
            committed_begin_prefix,
            emitted_event_prefix,
            emitted_begin_prefix,
            response_before_end,
            flushed_before_end,
            work_spent,
            payload_before_end,
            peak_resident_bytes,
            time_bits,
        };
        self.end = Some(end);
        self.progress.ended = true;
        Ok(end)
    }
}

pub const NATIVE_PHYSICS_EVENT_PLAN_RECORDED_FRAME_BYTES_V1: usize =
    NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1;
pub struct NativePhysicsEventPlanRecordedDecoderV1 {
    core: FrameDecoder,
    input_bytes: u64,
    frame: [u8; NATIVE_PHYSICS_EVENT_PLAN_RECORDED_FRAME_BYTES_V1],
    len: usize,
    received: u64,
    delivered: u64,
    finished: bool,
    error: Option<Error>,
}
use NativePhysicsEventPlanRecordedDecoderV1 as Decoder;
impl Decoder {
    pub fn new(options: Options) -> R<Self> {
        if options.input_bytes == 0 {
            return Err(Error {
                code: ErrorCode::InvalidOptions,
                offset: 0,
            });
        }
        Ok(Self {
            core: FrameDecoder::new(options.index),
            input_bytes: options.input_bytes,
            frame: [0; NATIVE_PHYSICS_EVENT_PLAN_RECORDED_FRAME_BYTES_V1],
            len: 0,
            received: 0,
            delivered: 0,
            finished: false,
            error: None,
        })
    }
    pub fn progress(&self) -> StreamProgress {
        StreamProgress {
            decoded: self.core.progress(),
            received_bytes: self.received,
            delivered_events: self.delivered,
            buffered_bytes: self.len as u64,
            finished: self.finished,
        }
    }
    pub fn header(&self) -> Option<Header> {
        self.core.header()
    }
    pub fn end(&self) -> Option<End> {
        self.core.end()
    }
    pub fn first_error(&self) -> Option<Error> {
        self.error
    }
    fn fail(&mut self, code: ErrorCode) -> Error {
        let e = self.core.error(code);
        self.error = Some(e);
        e
    }
    fn cancel(&mut self, cancel: &AtomicBool) -> R<()> {
        if cancel.load(Ordering::Acquire) {
            Err(self.fail(ErrorCode::Cancelled))
        } else {
            Ok(())
        }
    }
    pub fn feed(
        &mut self,
        chunk: &[u8],
        consumer: &mut dyn Consumer,
        cancel: &AtomicBool,
    ) -> R<()> {
        if let Some(e) = self.error {
            return Err(e);
        }
        if !chunk.is_empty() && (self.finished || self.core.progress().ended) {
            return Err(self.fail(ErrorCode::Protocol));
        }
        if self.finished {
            return Ok(());
        }
        self.cancel(cancel)?;
        if chunk.is_empty() {
            return Ok(());
        }
        let len = u64::try_from(chunk.len()).map_err(|_| self.fail(ErrorCode::InputLimit))?;
        let next = self
            .received
            .checked_add(len)
            .filter(|&v| v <= self.input_bytes)
            .ok_or_else(|| self.fail(ErrorCode::InputLimit))?;
        self.received = next;
        // Only a single frame-sized internal array, independent of supplied
        // chunk length. Check before each actual byte read.
        #[allow(clippy::needless_range_loop)]
        for i in 0..chunk.len() {
            if self.core.progress().ended {
                return Err(self.fail(ErrorCode::Protocol));
            }
            self.cancel(cancel)?;
            if self.len == self.frame.len() {
                return Err(self.fail(ErrorCode::FrameExtent));
            }
            let byte = chunk[i];
            self.frame[self.len] = byte;
            self.len += 1;
            if byte != b'\n' {
                continue;
            }
            let offset = self.core.progress().frame_bytes;
            let event = match self.core.consume_frame(&self.frame[..self.len]) {
                Ok(event) => event,
                Err(e) => {
                    self.error = Some(e);
                    return Err(e);
                }
            };
            self.len = 0;
            if let Some(event) = event {
                let delivered = self.delivered.checked_add(1).ok_or(Error {
                    code: ErrorCode::Protocol,
                    offset: self.core.progress().frame_bytes,
                });
                let delivered = match delivered {
                    Ok(n) => n,
                    Err(e) => {
                        self.error = Some(e);
                        return Err(e);
                    }
                };
                // Event borrows the real immutable frame array until synchronous
                // callback returns; no new mutable borrow of it is possible.
                if cancel.load(Ordering::Acquire) {
                    let e = self.core.error(ErrorCode::Cancelled);
                    self.error = Some(e);
                    return Err(e);
                }
                if consumer.consume(event).is_err() {
                    let e = Error {
                        code: ErrorCode::Consumer,
                        offset,
                    };
                    self.error = Some(e);
                    return Err(e);
                }
                self.delivered = delivered;
            }
            self.cancel(cancel)?;
        }
        Ok(())
    }
    pub fn finish(&mut self, cancel: &AtomicBool) -> R<End> {
        if let Some(e) = self.error {
            return Err(e);
        }
        if self.finished {
            return self.core.finish();
        }
        self.cancel(cancel)?;
        if self.len != 0 {
            return Err(self.fail(ErrorCode::Incomplete));
        }
        match self.core.finish() {
            Ok(e) => {
                self.finished = true;
                Ok(e)
            }
            Err(e) => {
                self.error = Some(e);
                Err(e)
            }
        }
    }
}
pub const NATIVE_PHYSICS_EVENT_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1: usize =
    size_of::<FrameDecoder>();
pub const NATIVE_PHYSICS_EVENT_PLAN_RECORDED_DECODER_INLINE_BYTES_V1: usize = size_of::<Decoder>();
// Concrete simultaneously live fixed metadata roles, not an OS stack/RSS
// claim. Core is counted in Decoder exactly once; candidate is distinct.
const FRAME_PARSE_ROLE: usize = 2 * size_of::<FrameDecoder>()
    + size_of::<Option<Event>>()
    + size_of::<Parser>()
    + size_of::<&mut FrameDecoder>()
    + size_of::<&[u8]>()
    + size_of::<Error>()
    + 2 * size_of::<u64>();
const STREAM_PARSE_ROLE: usize = size_of::<Decoder>()
    + size_of::<FrameDecoder>()
    + size_of::<Option<Event>>()
    + size_of::<Parser>()
    + size_of::<&mut Decoder>()
    + size_of::<&mut FrameDecoder>()
    + 2 * size_of::<&[u8]>()
    + size_of::<&mut dyn Consumer>()
    + size_of::<&AtomicBool>()
    + size_of::<StreamProgress>()
    + size_of::<Error>()
    + 4 * size_of::<u64>();
const DELIVERY_ROLE: usize = size_of::<Decoder>()
    + size_of::<Event>()
    + size_of::<&mut Decoder>()
    + size_of::<&mut dyn Consumer>()
    + size_of::<&AtomicBool>()
    + size_of::<&[u8]>()
    + size_of::<Result<(), ConsumerStop>>()
    + size_of::<Error>()
    + 2 * size_of::<u64>();
// Exact finite nested action / header / state parsing scratch views.
// One currently parsed value and header owner set; no per-record vector.
const fn max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const PARSE_DATA: usize = max_role(
    max_role(
        size_of::<Action>() + size_of::<[Work; 3]>() + size_of::<Bracket>(),
        size_of::<Header>() + size_of::<[Option<Owner>; 10]>(),
    ),
    max_role(
        size_of::<State>() + size_of::<Header>() + size_of::<&str>() * 2,
        size_of::<End>() + size_of::<Progress>() + size_of::<Header>(),
    ),
);
pub const NATIVE_PHYSICS_EVENT_PLAN_RECORDED_METADATA_ROLES_V1: [usize; 3] = [
    FRAME_PARSE_ROLE + PARSE_DATA,
    STREAM_PARSE_ROLE + PARSE_DATA,
    DELIVERY_ROLE,
];
pub const NATIVE_PHYSICS_EVENT_PLAN_RECORDED_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_EVENT_PLAN_RECORDED_METADATA_ROLES_V1;
    let m = if r[0] > r[1] { r[0] } else { r[1] };
    let m = if m > r[2] { m } else { r[2] };
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
