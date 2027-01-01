//! Explicit schema-6 and schema-7 decoders over the shared canonical native-series parser.
use super::{
    Code, NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1, NativePhysicsRecordedOwnerV1 as Owner,
    NativePhysicsSeriesUnitV1 as Unit, Parsed, Parser, actual_unit, parse_bool, physical, protocol,
    recorded_counts_completed, recorded_finite, recorded_owner, recorded_work, unit,
};
use std::sync::atomic::{AtomicBool, Ordering};

macro_rules! record {
    (struct $name:ident $body:tt) => {#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct $name $body};
    (enum $name:ident $body:tt) => {#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum $name $body};
}
record!(
    struct NativePhysicsTimedPlanRecordedOptionsV1 {
        pub index: u64,
        pub input_bytes: u64,
    }
);

record!(
    struct NativePhysicsTimedPlanRecordedHeaderV1 {
        pub nodes: u64,
        pub devices: u64,
        pub unknowns: u64,
        pub diode_devices: u64,
        pub source_owner_ids: [Owner; 2],
        pub structure_owner_ids: [Owner; 2],
        pub branch_kind_owner_id: Option<Owner>,
        pub schedule_owner_ids: [Owner; 2],
        pub program_count: u64,
        pub initial_program_index: u64,
        pub initial_drive_owner_ids: [Owner; 3],
        pub schedule_count: u64,
        pub event_rows: u64,
        pub initial_time_bits: u64,
        pub observe_start: u64,
        pub observe_count: u64,
        pub index: u64,
        pub unit: Unit,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedMethodV1 {
        Initial,
        BackwardEuler,
        Bdf2,
        Event,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedRoleV1 {
        Initial,
        BackwardEuler,
        Bdf2,
        Event,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedSampleV1 {
        Exact,
        Interpolated,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedDispositionV1 {
        RepinnedAdequate,
        MovedCorrected,
    }
);
record!(
    struct NativePhysicsTimedPlanRecordedWorkV1 {
        pub prepaid: u128,
        pub authorized: u128,
        pub unused: u64,
        pub actions: u128,
        pub refills: u128,
        pub barriers: u128,
    }
);

record!(
    struct NativePhysicsTimedPlanRecordedScheduleSelectionV1 {
        pub ordinal: u64,
        pub target_time_bits: u64,
        pub method_tag: u64,
        pub work: Work,
    }
);
record!(
    struct NativePhysicsTimedPlanRecordedRosterSelectionV1 {
        pub row_index: u64,
        pub schedule_ordinal: u64,
        pub right_drive_owner_ids: [Owner; 3],
        pub work: Work,
    }
);
record!(
    struct NativePhysicsTimedPlanRecordedStateV1 {
        pub ordinal: u64,
        pub role: Role,
        pub committed: bool,
        pub method: Method,
        pub time_bits: u64,
        pub h_bits: Option<u64>,
        pub lineage: u64,
        pub predecessor: Option<u64>,
        pub older_lineage: Option<u64>,
        pub step_index: u64,
        pub x_owner_id: Owner,
        pub program_schema: u64,
        pub drive_owner_ids: [Owner; 3],
        pub schedule_selection: ScheduleSelection,
        pub roster_selection: Option<RosterSelection>,
        pub sample: Sample,
        pub lower_knot_index: u64,
        pub upper_knot_index: u64,
        pub disposition: Disposition,
        pub physical_authorized: u128,
    }
);
record!(
    struct NativePhysicsTimedPlanRecordedPointV1 {
        pub state: NativePhysicsTimedPlanRecordedStateV1,
        pub index: u64,
        pub unit: Unit,
        pub value_bits: u64,
    }
);

record!(
    enum NativePhysicsTimedPlanRecordedFailureClassV1 {
        Auth,
        RosterSelect,
        Schedule,
        Program,
        Initial,
        Input,
        Advance,
        Event,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedFailureCauseV1 {
        Ledger,
        Schedule,
        Drive,
        Input,
        WrongPermitContext,
        Invariant,
        Acceptance,
        Program,
        Sample,
        MissingHistory,
        OldProgram,
        RightProgram,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedFailureCodeV1 {
        ForeignContext,
        WrongJob,
        WrongSource,
        Empty,
        Shape,
        Overflow,
        OutOfRange,
        NotIncreasing,
        UnsupportedDevice,
        NonFinite,
        NoKnot,
        NonPositiveConductance,
        LengthMismatch,
        InvalidMethodTag,
        InvalidMethodPhase,
        EventTimeMismatch,
        ForeignRoster,
        CountOverflow,
        BorrowedBytesOverflow,
        MissingRow,
        ExtraRow,
        MisalignedRow,
        SameProgram,
        Invariant,
        MissingRightProgram,
        UnexpectedRightProgram,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedLowerStageV1 {
        Entry,
        Bind,
        Metadata,
        Scan,
        Select,
        Seal,
        Ordinals,
        Times,
        Values,
        TimeValidation,
        Lookup,
        Row,
        Bracket,
        NextKnot,
        ValidateTime,
        Sample,
        Evaluate,
        Solve,
        Physical,
        Repin,
        Publish,
    }
);
record!(
    struct NativePhysicsTimedPlanRecordedScheduleErrorV1 {
        pub ordinal: Option<u64>,
        pub target_time_bits: Option<u64>,
        pub method_tag: Option<u64>,
        pub metadata_work: Option<Work>,
        pub active_work: Option<Work>,
    }
);
record!(
    struct NativePhysicsTimedPlanRecordedFailureV1 {
        pub attempted_ordinal: Option<u64>,
        pub current_step_index: u64,
        pub class: FailureClass,
        pub cause: FailureCause,
        pub code: Option<FailureCode>,
        pub lower_stage: Option<LowerStage>,
        pub schedule_selection: Option<ScheduleSelection>,
        pub roster_selection: Option<RosterSelection>,
        pub lookup_active_work: Option<Work>,
        pub schedule_error: Option<ScheduleError>,
    }
);
record!(
    enum NativePhysicsTimedPlanRecordedOutcomeV1 {
        Complete,
        Error,
    }
);
record!(
    struct NativePhysicsTimedPlanRecordedEndV1 {
        pub outcome: Outcome,
        pub complete: bool,
        pub exhausted: bool,
        pub terminal_confirmed: bool,
        pub last_step_index: u64,
        pub accepted_prefix: u64,
        pub emitted_prefix: u64,
        pub committed_event_prefix: u64,
        pub emitted_event_prefix: u64,
        pub attempted_pulls: u64,
        pub failure_emitted: bool,
        pub response_before_end: u64,
        pub flushed_before_end: u64,
        pub work_spent: u128,
        pub payload_before_end: u64,
        pub peak_resident_bytes: u64,
        pub time_bits: u64,
    }
);
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePhysicsTimedPlanRecordedEventV1<'a> {
    Header(Header),
    StateBegin {
        state: State,
        nonlinear_json: &'a str,
        physical_json: &'a str,
    },
    Point(Point),
    Failure(Failure),
    End(End),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsTimedPlanRecordedProgressV1 {
    pub frame_bytes: u64,
    pub frames: u64,
    pub reported_accepted_prefix: u64,
    pub reported_event_prefix: u64,
    pub complete_prefix: u64,
    pub complete_event_prefix: u64,
    pub active_ordinal: Option<u64>,
    pub observations_in_active: u64,
    pub last_committed_time_bits: Option<u64>,
    pub failure_seen: bool,
    pub ended: bool,
}
record!(
    enum NativePhysicsTimedPlanRecordedErrorCodeV1 {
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
    struct NativePhysicsTimedPlanRecordedErrorV1 {
        pub code: NativePhysicsTimedPlanRecordedErrorCodeV1,
        pub offset: u64,
    }
);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePhysicsTimedPlanRecordedConsumerStopV1;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativePhysicsTimedPlanRecordedStreamProgressV1 {
    pub decoded: NativePhysicsTimedPlanRecordedProgressV1,
    pub received_bytes: u64,
    pub delivered_events: u64,
    pub delivered_points: u64,
    pub buffered_bytes: u64,
    pub finished: bool,
}

use NativePhysicsTimedPlanRecordedConsumerStopV1 as ConsumerStop;
use NativePhysicsTimedPlanRecordedDispositionV1 as Disposition;
use NativePhysicsTimedPlanRecordedEndV1 as End;
use NativePhysicsTimedPlanRecordedErrorCodeV1 as ErrorCode;
use NativePhysicsTimedPlanRecordedErrorV1 as Error;
use NativePhysicsTimedPlanRecordedEventV1 as Event;
use NativePhysicsTimedPlanRecordedFailureCauseV1 as FailureCause;
use NativePhysicsTimedPlanRecordedFailureClassV1 as FailureClass;
use NativePhysicsTimedPlanRecordedFailureCodeV1 as FailureCode;
use NativePhysicsTimedPlanRecordedFailureV1 as Failure;
use NativePhysicsTimedPlanRecordedHeaderV1 as Header;
use NativePhysicsTimedPlanRecordedLowerStageV1 as LowerStage;
use NativePhysicsTimedPlanRecordedMethodV1 as Method;
use NativePhysicsTimedPlanRecordedOptionsV1 as Options;
use NativePhysicsTimedPlanRecordedOutcomeV1 as Outcome;
use NativePhysicsTimedPlanRecordedPointV1 as Point;
use NativePhysicsTimedPlanRecordedProgressV1 as Progress;
use NativePhysicsTimedPlanRecordedRoleV1 as Role;
use NativePhysicsTimedPlanRecordedRosterSelectionV1 as RosterSelection;
use NativePhysicsTimedPlanRecordedSampleV1 as Sample;
use NativePhysicsTimedPlanRecordedScheduleErrorV1 as ScheduleError;
use NativePhysicsTimedPlanRecordedScheduleSelectionV1 as ScheduleSelection;
use NativePhysicsTimedPlanRecordedStateV1 as State;
use NativePhysicsTimedPlanRecordedStreamProgressV1 as StreamProgress;
use NativePhysicsTimedPlanRecordedWorkV1 as Work;
type R<T> = Result<T, Error>;
pub trait NativePhysicsTimedPlanRecordedConsumerV1 {
    fn consume(&mut self, event: Event<'_>) -> Result<(), ConsumerStop>;
}
use NativePhysicsTimedPlanRecordedConsumerV1 as Consumer;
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

fn key_opt_bits(p: &mut Parser<'_>, k: &[u8], finite: bool) -> Parsed<Option<u64>> {
    p.lit(k)?;
    let v = opt(p, |p| p.bits())?;
    if finite && let Some(b) = v {
        recorded_finite(b)?;
    }
    Ok(v)
}
fn static_owners(h: &Header) -> [Option<Owner>; 7] {
    [
        Some(h.source_owner_ids[0]),
        Some(h.source_owner_ids[1]),
        Some(h.structure_owner_ids[0]),
        Some(h.structure_owner_ids[1]),
        h.branch_kind_owner_id,
        Some(h.schedule_owner_ids[0]),
        Some(h.schedule_owner_ids[1]),
    ]
}
fn unique(owners: &[Option<Owner>]) -> Parsed<()> {
    for (i, a) in owners.iter().enumerate() {
        if let Some(a) = a {
            protocol(!owners[..i].iter().flatten().any(|b| b.slot == a.slot))?;
        }
    }
    Ok(())
}
fn tuple_relation(a: [Owner; 3], b: [Owner; 3]) -> bool {
    a == b || !a.iter().any(|x| b.iter().any(|y| x.slot == y.slot))
}
fn validate_tuple(h: &Header, ids: [Owner; 3], prior: Option<State>) -> Parsed<()> {
    unique(&ids.map(Some))?;
    protocol(
        !ids.iter()
            .any(|x| static_owners(h).iter().flatten().any(|y| x.slot == y.slot))
            && tuple_relation(ids, h.initial_drive_owner_ids)
            && prior.is_none_or(|p| tuple_relation(ids, p.drive_owner_ids)),
    )
}
fn header<P: Wire>(p: &mut Parser<'_>, index: u64) -> Parsed<Header> {
    p.lit(b",\"scope\":")?;
    p.label(P::SCOPE)?;
    p.lit(b",\"format\":")?;
    p.label(P::FORMAT)?;
    let nodes = key_u(p, b",\"nodes\":")?;
    let devices = key_u(p, b",\"devices\":")?;
    let unknowns = key_u(p, b",\"unknowns\":")?;
    let diode_devices = key_u(p, b",\"diode_devices\":")?;
    let source_owner_ids = read_owners(p, b",\"source_owner_ids\":")?;
    let structure_owner_ids = read_owners(p, b",\"structure_owner_ids\":")?;
    p.lit(b",\"branch_kind_owner_id\":")?;
    let branch_kind_owner_id = opt(p, recorded_owner)?;
    let schedule_owner_ids = read_owners(p, b",\"schedule_owner_ids\":")?;
    let program_count = key_u(p, b",\"program_count\":")?;
    let initial_program_index = key_u(p, b",\"initial_program_index\":")?;
    let initial_drive_owner_ids = read_owners(p, b",\"initial_drive_owner_ids\":")?;
    let schedule_count = key_u(p, b",\"schedule_count\":")?;
    let event_rows = key_u(p, b",\"event_rows\":")?;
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
            && program_count > 0
            && initial_program_index < program_count
            && schedule_count > 0
            && event_rows <= (schedule_count - 1) / 2
            && (event_rows == 0 || program_count >= 2)
            && observe_count > 0
            && end <= unknowns,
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
        schedule_owner_ids,
        program_count,
        initial_program_index,
        initial_drive_owner_ids,
        schedule_count,
        event_rows,
        initial_time_bits,
        observe_start,
        observe_count,
        index,
        unit: actual_unit(index, nodes),
    };
    unique(&static_owners(&h))?;
    validate_tuple(&h, initial_drive_owner_ids, None)?;
    Ok(h)
}
fn schedule(p: &mut Parser<'_>) -> Parsed<ScheduleSelection> {
    let ordinal = key_u(p, b"{\"ordinal\":")?;
    let target_time_bits = key_bits(p, b",\"target_time_bits\":")?;
    let method_tag = key_u(p, b",\"method_tag\":")?;
    p.lit(b",\"work\":")?;
    let work = work(p)?;
    p.lit(b"}")?;
    protocol(method_tag <= 3 && work.authorized == 16)?;
    Ok(ScheduleSelection {
        ordinal,
        target_time_bits,
        method_tag,
        work,
    })
}
fn roster(p: &mut Parser<'_>) -> Parsed<RosterSelection> {
    let row_index = key_u(p, b"{\"row_index\":")?;
    let schedule_ordinal = key_u(p, b",\"schedule_ordinal\":")?;
    let right_drive_owner_ids = read_owners(p, b",\"right_drive_owner_ids\":")?;
    p.lit(b",\"work\":")?;
    let work = work(p)?;
    p.lit(b"}")?;
    Ok(RosterSelection {
        row_index,
        schedule_ordinal,
        right_drive_owner_ids,
        work,
    })
}
fn roster_path(index: u64, count: u64) -> Parsed<u128> {
    protocol(index < count)?;
    let (mut lo, mut hi, mut n) = (0, count, 0u128);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        n += 1;
        match index.cmp(&mid) {
            std::cmp::Ordering::Less => hi = mid,
            std::cmp::Ordering::Greater => lo = mid + 1,
            std::cmp::Ordering::Equal => return Ok(64 * n),
        }
    }
    Err(Code::Protocol)
}
fn check_roster(
    r: RosterSelection,
    s: ScheduleSelection,
    h: &Header,
    prev: State,
    event_count: u64,
) -> Parsed<()> {
    validate_tuple(h, r.right_drive_owner_ids, Some(prev))?;
    protocol(
        s.method_tag == 3
            && r.row_index == event_count
            && r.schedule_ordinal == s.ordinal
            && r.right_drive_owner_ids != prev.drive_owner_ids
            && r.work.authorized == roster_path(r.row_index, h.event_rows)?,
    )
}
fn check_follow_selection(s: ScheduleSelection, prev: State, attempted: Option<u64>) -> Parsed<()> {
    protocol(
        Some(s.ordinal) == attempted
            && match s.method_tag {
                1 => f64::from_bits(s.target_time_bits) > f64::from_bits(prev.time_bits),
                2 => {
                    matches!(prev.method, Method::BackwardEuler | Method::Bdf2)
                        && f64::from_bits(s.target_time_bits) > f64::from_bits(prev.time_bits)
                }
                3 => {
                    matches!(prev.method, Method::BackwardEuler | Method::Bdf2)
                        && s.target_time_bits == prev.time_bits
                }
                _ => false,
            },
    )
}
fn method(p: &mut Parser<'_>) -> Parsed<Method> {
    match p.string()? {
        b"initial" => Ok(Method::Initial),
        b"be" => Ok(Method::BackwardEuler),
        b"bdf2" => Ok(Method::Bdf2),
        b"event" => Ok(Method::Event),
        _ => Err(Code::Protocol),
    }
}
fn role(m: Method) -> Role {
    match m {
        Method::Initial => Role::Initial,
        Method::BackwardEuler => Role::BackwardEuler,
        Method::Bdf2 => Role::Bdf2,
        Method::Event => Role::Event,
    }
}
fn tag(m: Method) -> u64 {
    match m {
        Method::Initial => 0,
        Method::BackwardEuler => 1,
        Method::Bdf2 => 2,
        Method::Event => 3,
    }
}
macro_rules! labels {
 ($name:ident,$t:ident,$($key:literal=>$v:ident),+ $(,)?)=>{
 fn $name(raw:&[u8])->Parsed<$t> {match raw {$($key=>Ok($t::$v),)+ _=>Err(Code::Protocol)}}
 }
}
labels!(failure_class,FailureClass,b"auth"=>Auth,b"roster_select"=>RosterSelect,b"schedule"=>Schedule,b"program"=>Program,b"initial"=>Initial,b"input"=>Input,b"advance"=>Advance,b"event"=>Event);
labels!(failure_cause,FailureCause,b"ledger"=>Ledger,b"schedule"=>Schedule,b"drive"=>Drive,b"input"=>Input,b"wrong_permit_context"=>WrongPermitContext,b"invariant"=>Invariant,b"acceptance"=>Acceptance,b"program"=>Program,b"sample"=>Sample,b"missing_history"=>MissingHistory,b"old_program"=>OldProgram,b"right_program"=>RightProgram);
labels!(failure_code,FailureCode,b"ForeignContext"=>ForeignContext,b"WrongJob"=>WrongJob,b"WrongSource"=>WrongSource,b"Empty"=>Empty,b"Shape"=>Shape,b"Overflow"=>Overflow,b"OutOfRange"=>OutOfRange,b"NotIncreasing"=>NotIncreasing,b"UnsupportedDevice"=>UnsupportedDevice,b"NonFinite"=>NonFinite,b"NoKnot"=>NoKnot,b"NonPositiveConductance"=>NonPositiveConductance,b"LengthMismatch"=>LengthMismatch,b"InvalidMethodTag"=>InvalidMethodTag,b"InvalidMethodPhase"=>InvalidMethodPhase,b"EventTimeMismatch"=>EventTimeMismatch,b"ForeignRoster"=>ForeignRoster,b"CountOverflow"=>CountOverflow,b"BorrowedBytesOverflow"=>BorrowedBytesOverflow,b"MissingRow"=>MissingRow,b"ExtraRow"=>ExtraRow,b"MisalignedRow"=>MisalignedRow,b"SameProgram"=>SameProgram,b"Invariant"=>Invariant,b"MissingRightProgram"=>MissingRightProgram,b"UnexpectedRightProgram"=>UnexpectedRightProgram);
labels!(lower_stage,LowerStage,b"entry"=>Entry,b"bind"=>Bind,b"metadata"=>Metadata,b"scan"=>Scan,b"select"=>Select,b"seal"=>Seal,b"ordinals"=>Ordinals,b"times"=>Times,b"values"=>Values,b"time_validation"=>TimeValidation,b"lookup"=>Lookup,b"row"=>Row,b"bracket"=>Bracket,b"next_knot"=>NextKnot,b"validate_time"=>ValidateTime,b"sample"=>Sample,b"evaluate"=>Evaluate,b"solve"=>Solve,b"physical"=>Physical,b"repin"=>Repin,b"publish"=>Publish);
fn schedule_error(p: &mut Parser<'_>) -> Parsed<ScheduleError> {
    let ordinal = key_opt(p, b"{\"ordinal\":")?;
    let target_time_bits = key_opt_bits(p, b",\"target_time_bits\":", false)?;
    let method_tag = key_opt(p, b",\"method_tag\":")?;
    let metadata_work = opt_work(p, b",\"metadata_work\":")?;
    let active_work = opt_work(p, b",\"active_work\":")?;
    p.lit(b"}")?;
    Ok(ScheduleError {
        ordinal,
        target_time_bits,
        method_tag,
        metadata_work,
        active_work,
    })
}
fn parse_failure<P: Wire>(p: &mut Parser<'_>) -> Parsed<P::Failure> {
    let attempted_ordinal = key_opt(p, b",\"attempted_ordinal\":")?;
    let current_step_index = key_u(p, b",\"current_step_index\":")?;
    p.lit(b",\"class\":")?;
    let class = failure_class(p.string()?)?;
    p.lit(b",\"cause\":")?;
    let cause = P::failure_cause(p.string()?)?;
    p.lit(b",\"code\":")?;
    let code = opt(p, |p| P::failure_code(p.string()?))?;
    p.lit(b",\"lower_stage\":")?;
    let lower_stage = opt(p, |p| P::lower_stage(p.string()?))?;
    p.lit(b",\"schedule_selection\":")?;
    let schedule_selection = opt(p, schedule)?;
    p.lit(b",\"roster_selection\":")?;
    let roster_selection = opt(p, roster)?;
    let lookup_active_work = opt_work(p, b",\"lookup_active_work\":")?;
    p.lit(b",\"schedule_error\":")?;
    let schedule_error = opt(p, schedule_error)?;
    P::failure(
        p,
        FailureFields {
            attempted_ordinal,
            current_step_index,
            class,
            cause,
            code,
            lower_stage,
            schedule_selection,
            roster_selection,
            lookup_active_work,
            schedule_error,
        },
    )
}
#[derive(Clone, Copy)]
struct FailureFields<P: Wire> {
    attempted_ordinal: Option<u64>,
    current_step_index: u64,
    class: FailureClass,
    cause: P::Cause,
    code: Option<P::Code>,
    lower_stage: Option<P::Stage>,
    schedule_selection: Option<ScheduleSelection>,
    roster_selection: Option<RosterSelection>,
    lookup_active_work: Option<Work>,
    schedule_error: Option<ScheduleError>,
}

fn drive_code(c: FailureCode) -> bool {
    use FailureCode as C;
    matches!(
        c,
        C::ForeignContext
            | C::WrongJob
            | C::WrongSource
            | C::Empty
            | C::Shape
            | C::Overflow
            | C::OutOfRange
            | C::NotIncreasing
            | C::UnsupportedDevice
            | C::NonFinite
            | C::NoKnot
            | C::NonPositiveConductance
    )
}
fn schedule_code(c: FailureCode) -> bool {
    use FailureCode as C;
    matches!(
        c,
        C::ForeignContext
            | C::WrongJob
            | C::Empty
            | C::LengthMismatch
            | C::NonFinite
            | C::NotIncreasing
            | C::InvalidMethodTag
            | C::InvalidMethodPhase
            | C::EventTimeMismatch
    )
}
fn roster_code(c: FailureCode) -> bool {
    use FailureCode as C;
    matches!(
        c,
        C::ForeignRoster
            | C::CountOverflow
            | C::BorrowedBytesOverflow
            | C::MissingRow
            | C::ExtraRow
            | C::MisalignedRow
            | C::SameProgram
            | C::Invariant
    )
}
fn timed_code(c: FailureCode) -> bool {
    matches!(
        c,
        FailureCode::MissingRightProgram | FailureCode::UnexpectedRightProgram
    )
}
fn schedule_stage(s: LowerStage) -> bool {
    use LowerStage as S;
    matches!(
        s,
        S::Entry | S::Bind | S::Metadata | S::Scan | S::Select | S::Seal
    )
}
fn drive_stage(s: LowerStage) -> bool {
    use LowerStage as S;
    matches!(
        s,
        S::Entry
            | S::Bind
            | S::Metadata
            | S::Ordinals
            | S::Times
            | S::Values
            | S::TimeValidation
            | S::Lookup
            | S::Row
            | S::Bracket
            | S::NextKnot
    )
}
fn acceptance_stage(s: LowerStage) -> bool {
    use LowerStage as S;
    matches!(
        s,
        S::Entry
            | S::Bind
            | S::ValidateTime
            | S::Sample
            | S::Evaluate
            | S::Solve
            | S::Physical
            | S::Repin
            | S::Publish
    )
}
// Validate the actual closed code domain without substituting a legacy code or
// erasing its presence. The typed failure remains in its own wire profile.
#[derive(Clone, Copy)]
enum FailureCodeDomain {
    Legacy(FailureCode),
    OpenDrive,
}
impl FailureCodeDomain {
    fn schedule(self) -> bool {
        matches!(self, Self::Legacy(c) if schedule_code(c))
    }
    fn drive(self) -> bool {
        matches!(self, Self::OpenDrive) || matches!(self, Self::Legacy(c) if drive_code(c))
    }
    fn timed(self) -> bool {
        matches!(self, Self::Legacy(c) if timed_code(c))
    }
    fn roster(self) -> bool {
        matches!(self, Self::Legacy(c) if roster_code(c))
    }
}
fn validate_failure<P: Wire>(
    f: FailureFields<P>,
    cause: FailureCause,
    lower_stage: Option<LowerStage>,
    code: Option<FailureCodeDomain>,
    h: &Header,
    prev: State,
    event_count: u64,
) -> Parsed<()> {
    use FailureCause as C;
    use FailureClass as K;
    let attempted = inc(prev.step_index)?;
    let attempted = (attempted < h.schedule_count).then_some(attempted);
    protocol(f.current_step_index == prev.step_index && f.attempted_ordinal == attempted)?;
    protocol(match f.class {
        K::Auth | K::RosterSelect => {
            matches!(cause, C::Ledger | C::Schedule | C::Drive | C::Input)
        }
        K::Schedule => matches!(
            cause,
            C::Ledger | C::WrongPermitContext | C::Input | C::Invariant
        ),
        K::Program => matches!(cause, C::Ledger | C::Input | C::Invariant),
        K::Initial => matches!(cause, C::Acceptance | C::Program | C::Sample),
        K::Input => cause == C::Input,
        K::Advance => matches!(
            cause,
            C::MissingHistory | C::Acceptance | C::Program | C::Sample
        ),
        K::Event => matches!(
            cause,
            C::OldProgram | C::RightProgram | C::Acceptance | C::Program | C::Sample
        ),
    })?;
    protocol(f.schedule_error.is_some() == (f.class == K::Schedule || cause == C::Schedule))?;
    if let Some(e) = f.schedule_error {
        protocol(e.ordinal.is_none() || e.ordinal == attempted)?;
    }
    if f.class == K::Schedule || cause == C::Schedule {
        protocol(
            lower_stage.is_some_and(schedule_stage) && code.is_none_or(FailureCodeDomain::schedule),
        )?;
    } else if f.class == K::Program
        || matches!(
            cause,
            C::Drive | C::Program | C::OldProgram | C::RightProgram
        )
    {
        protocol(
            lower_stage.is_some_and(drive_stage) && code.is_none_or(FailureCodeDomain::drive),
        )?;
    } else if cause == C::Sample {
        protocol(lower_stage.is_some_and(|s| {
            (s == LowerStage::Sample && code.is_none())
                || (drive_stage(s) && code.is_none_or(FailureCodeDomain::drive))
        }))?;
    } else if cause == C::Acceptance {
        protocol(
            lower_stage.is_some_and(|s| s != LowerStage::Sample && acceptance_stage(s))
                && code.is_none(),
        )?;
    } else {
        protocol(lower_stage.is_none())?;
        if cause == C::Input {
            protocol(code.is_some_and(if f.class == K::Input {
                FailureCodeDomain::timed
            } else {
                FailureCodeDomain::roster
            }))?;
        } else {
            protocol(code.is_none())?;
        }
    }
    if cause == C::Input {
        protocol(code.is_some())?;
    }
    if matches!(
        cause,
        C::Ledger | C::WrongPermitContext | C::Invariant | C::Acceptance | C::MissingHistory
    ) {
        protocol(code.is_none())?;
    }
    validate_failure_selection(f, h, prev, event_count)
}
fn validate_failure_selection<P: Wire>(
    f: FailureFields<P>,
    h: &Header,
    prev: State,
    event_count: u64,
) -> Parsed<()> {
    use FailureClass as K;
    let attempted = inc(prev.step_index)?;
    let attempted = (attempted < h.schedule_count).then_some(attempted);
    protocol(f.current_step_index == prev.step_index && f.attempted_ordinal == attempted)?;
    if let Some(s) = f.schedule_selection {
        check_follow_selection(s, prev, attempted)?;
    }
    if let Some(r) = f.roster_selection {
        check_roster(
            r,
            f.schedule_selection.ok_or(Code::Protocol)?,
            h,
            prev,
            event_count,
        )?;
    }
    protocol(match f.class {
        K::Auth | K::Schedule | K::Program => {
            f.schedule_selection.is_none() && f.roster_selection.is_none()
        }
        K::RosterSelect => {
            f.schedule_selection.is_some_and(|s| s.method_tag == 3) && f.roster_selection.is_none()
        }
        K::Initial => false,
        K::Input => true,
        K::Advance => {
            f.schedule_selection
                .is_some_and(|s| matches!(s.method_tag, 1 | 2))
                && f.roster_selection.is_none()
        }
        K::Event => {
            f.schedule_selection.is_some_and(|s| s.method_tag == 3) && f.roster_selection.is_some()
        }
    })?;
    if let Some(w) = f.lookup_active_work {
        protocol(
            f.class == K::RosterSelect
                && w.authorized % 64 == 0
                && w.authorized <= 64 * u128::from(u64::BITS - h.event_rows.leading_zeros()),
        )?;
    }
    Ok(())
}
#[derive(Clone, Copy)]
struct Active<P: Wire> {
    state: State,
    selected: Option<u64>,
    proof: P::Proof,
}
#[derive(Clone, Copy)]
struct FrameCore<P: Wire> {
    index: u64,
    header: Option<Header>,
    end: Option<End>,
    progress: Progress,
    active: Option<Active<P>>,
    current: Option<State>,
    older: Option<State>,
    failure: Option<P::Failure>,
    output_work: u128,
    last_proof: P::LastProof,
    extra: P::Extra,
}
impl<P: Wire> FrameCore<P> {
    pub fn new(index: u64) -> Self {
        Self {
            index,
            header: None,
            end: None,
            progress: Progress::default(),
            active: None,
            current: None,
            older: None,
            failure: None,
            output_work: 0,
            last_proof: P::LastProof::default(),
            extra: P::Extra::default(),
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
    pub fn failure(&self) -> Option<P::Failure> {
        self.failure
    }
    fn error(&self, code: ErrorCode) -> Error {
        Error {
            code,
            offset: self.progress.frame_bytes,
        }
    }
    pub fn finish(&self) -> R<End> {
        if self.progress.ended && self.active.is_none() {
            self.end.ok_or(self.error(ErrorCode::Incomplete))
        } else {
            Err(self.error(ErrorCode::Incomplete))
        }
    }
    pub fn consume_frame<'a>(&mut self, line: &'a [u8]) -> R<Option<P::Event<'a>>> {
        if line.len() <= 1
            || line.len() > NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_BYTES_V1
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

    fn decode<'a>(&mut self, raw: &'a [u8]) -> Parsed<Option<P::Event<'a>>> {
        let mut p = Parser::new(raw);
        p.lit(b"{\"schema\":")?;
        protocol(p.u64()? == P::SCHEMA)?;
        p.lit(b",\"kind\":")?;
        let kind = p.string()?;
        protocol(self.failure.is_none() || kind == b"end")?;
        P::allow_kind(&self.extra, kind)?;
        let event = match kind {
            b"header" => {
                protocol(self.header.is_none())?;
                let h = header::<P>(&mut p, self.index)?;
                P::header_extra(&mut p, &h, &mut self.extra)?;
                self.header = Some(h);
                self.charge_output(P::HEADER_TARIFF)?;
                Some(P::header(h, &self.extra))
            }
            b"state_begin" => {
                let (state, nonlinear_json, physical_json, proof) = self.admit_state(&mut p)?;
                let h = self.header.ok_or(Code::Protocol)?;
                self.charge_output(
                    P::STATE_TARIFF
                        + 64 * u128::from(h.diode_devices != 0)
                        + 64 * u128::from(state.method == Method::Event),
                )?;
                self.charge_output(P::proof_work(proof)?)?;
                Some(P::state_begin(state, nonlinear_json, physical_json, proof))
            }
            b"observations" => {
                let n = self.read_observations(&mut p)?;
                self.charge_output(128 + 8 * u128::from(n))?;
                None
            }
            b"state_end" => {
                let pt = self.finish_state(&mut p)?;
                self.charge_output(128)?;
                Some(pt)
            }
            b"failure" => {
                let f = parse_failure::<P>(&mut p)?;
                let current = self.current.ok_or(Code::Protocol)?;
                let h = self.header.ok_or(Code::Protocol)?;
                protocol(self.active.is_none() && self.failure.is_none())?;
                P::validate_failure(
                    f,
                    &h,
                    current,
                    self.older,
                    self.last_proof,
                    self.progress.complete_event_prefix,
                )?;
                P::failure_extra(f, &mut self.extra)?;
                self.failure = Some(f);
                self.progress.failure_seen = true;
                self.charge_output(P::FAILURE_TARIFF)?;
                self.charge_output(P::failure_work(f)?)?;
                Some(P::failure_event(f))
            }
            b"end" => {
                P::before_end(self)?;
                self.charge_output(192)?;
                Some(P::end(self.admit_end(&mut p)?))
            }
            _ => P::extra_frame(kind, &mut p, self)?,
        };
        p.lit(b"}")?;
        p.done()?;
        Ok(event)
    }
    fn check_state(&self, s: &State) -> Parsed<()> {
        let h = self.header.ok_or(Code::Protocol)?;
        protocol(
            self.active.is_none()
                && self.failure.is_none()
                && s.committed
                && s.ordinal == self.progress.complete_prefix
                && s.ordinal < h.schedule_count
                && s.step_index == s.ordinal
                && s.role == role(s.method)
                && s.program_schema == P::PROGRAM_SCHEMA
                && s.schedule_selection.ordinal == s.ordinal
                && s.schedule_selection.target_time_bits == s.time_bits
                && s.schedule_selection.method_tag == tag(s.method)
                && match s.sample {
                    Sample::Exact => s.lower_knot_index == s.upper_knot_index,
                    Sample::Interpolated => inc(s.lower_knot_index)? == s.upper_knot_index,
                },
        )?;
        validate_tuple(&h, s.drive_owner_ids, self.current)?;
        protocol(
            !static_owners(&h)
                .iter()
                .flatten()
                .any(|x| x.slot == s.x_owner_id.slot)
                && !h
                    .initial_drive_owner_ids
                    .iter()
                    .chain(s.drive_owner_ids.iter())
                    .any(|x| x.slot == s.x_owner_id.slot)
                && self.current.is_none_or(|p| {
                    !p.drive_owner_ids
                        .iter()
                        .any(|x| x.slot == s.x_owner_id.slot)
                }),
        )?;
        let Some(prev) = self.current else {
            return protocol(
                s.method == Method::Initial
                    && s.ordinal == 0
                    && s.lineage == 1
                    && s.predecessor.is_none()
                    && s.older_lineage.is_none()
                    && s.h_bits.is_none()
                    && s.time_bits == h.initial_time_bits
                    && s.drive_owner_ids == h.initial_drive_owner_ids
                    && s.roster_selection.is_none(),
            );
        };
        protocol(s.lineage == inc(prev.lineage)? && s.predecessor == Some(prev.lineage))?;
        match s.method {
            Method::Initial => Err(Code::Protocol),
            Method::Event => {
                protocol(
                    matches!(prev.method, Method::BackwardEuler | Method::Bdf2)
                        && s.time_bits == prev.time_bits
                        && s.h_bits.is_none()
                        && s.older_lineage.is_none(),
                )?;
                let r = s.roster_selection.ok_or(Code::Protocol)?;
                protocol(r.right_drive_owner_ids == s.drive_owner_ids)?;
                check_roster(
                    r,
                    s.schedule_selection,
                    &h,
                    prev,
                    self.progress.complete_event_prefix,
                )
            }
            Method::BackwardEuler | Method::Bdf2 => {
                let dt = f64::from_bits(s.time_bits) - f64::from_bits(prev.time_bits);
                protocol(
                    dt.is_finite()
                        && dt > 0.
                        && s.h_bits == Some(dt.to_bits())
                        && s.drive_owner_ids == prev.drive_owner_ids
                        && s.roster_selection.is_none(),
                )?;
                if s.method == Method::BackwardEuler {
                    protocol(s.older_lineage.is_none())
                } else {
                    let older = self.older.ok_or(Code::Protocol)?;
                    protocol(
                        matches!(prev.method, Method::BackwardEuler | Method::Bdf2)
                            && prev.h_bits.is_some()
                            && prev.predecessor == Some(older.lineage)
                            && s.older_lineage == Some(older.lineage),
                    )
                }
            }
        }
    }
    fn admit_state<'a>(
        &mut self,
        p: &mut Parser<'a>,
    ) -> Parsed<(State, &'a str, &'a str, P::Proof)> {
        let h = self.header.ok_or(Code::Protocol)?;
        let ordinal = key_u(p, b",\"ordinal\":")?;
        p.lit(b",\"role\":")?;
        let role = role(method(p)?);
        let committed = key_bool(p, b",\"committed\":")?;
        p.lit(b",\"method\":")?;
        let method = method(p)?;
        let time_bits = key_bits(p, b",\"time_bits\":")?;
        p.lit(b",\"time\":")?;
        p.finite_bits(time_bits)?;
        let h_bits = key_opt_bits(p, b",\"h_bits\":", true)?;
        let lineage = key_u(p, b",\"lineage\":")?;
        let predecessor = key_opt(p, b",\"predecessor\":")?;
        let older_lineage = key_opt(p, b",\"older_lineage\":")?;
        let step_index = key_u(p, b",\"step_index\":")?;
        p.lit(b",\"x_owner_id\":")?;
        let x_owner_id = recorded_owner(p)?;
        let program_schema = key_u(p, b",\"program_schema\":")?;
        let drive_owner_ids = read_owners(p, b",\"drive_owner_ids\":")?;
        p.lit(b",\"schedule_selection\":")?;
        let schedule_selection = opt(p, schedule)?.ok_or(Code::Protocol)?;
        p.lit(b",\"roster_selection\":")?;
        let roster_selection = opt(p, roster)?;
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
        let completed = recorded_counts_completed(p)?;
        P::counts(&mut self.extra, completed)?;
        let nonlinear_json =
            std::str::from_utf8(&p.raw[start..p.at]).map_err(|_| Code::FrameSyntax)?;
        let physical_authorized = key_u128(p, b",\"physical_authorized\":")?;
        let state = State {
            ordinal,
            role,
            committed,
            method,
            time_bits,
            h_bits,
            lineage,
            predecessor,
            older_lineage,
            step_index,
            x_owner_id,
            program_schema,
            drive_owner_ids,
            schedule_selection,
            roster_selection,
            sample,
            lower_knot_index,
            upper_knot_index,
            disposition,
            physical_authorized,
        };
        self.check_state(&state)?;
        let start = p.at + b",\"physical\":".len();
        physical(
            p,
            match method {
                Method::Initial | Method::Event => b"initial",
                Method::BackwardEuler => b"be",
                Method::Bdf2 => {
                    if self.current.ok_or(Code::Protocol)?.h_bits == h_bits {
                        b"bdf2-fixed"
                    } else {
                        b"bdf2-variable"
                    }
                }
            },
            h.diode_devices,
        )?;
        let physical_json =
            std::str::from_utf8(&p.raw[start..p.at]).map_err(|_| Code::FrameSyntax)?;
        let proof = P::proof(p, &h, state, self.current, self.older, self.last_proof)?;
        self.progress.reported_accepted_prefix = inc(self.progress.reported_accepted_prefix)?;
        if method == Method::Event {
            self.progress.reported_event_prefix = inc(self.progress.reported_event_prefix)?;
        }
        self.active = Some(Active {
            state,
            selected: None,
            proof,
        });
        self.progress.active_ordinal = Some(ordinal);
        self.progress.observations_in_active = 0;
        Ok((state, nonlinear_json, physical_json, proof))
    }
    fn read_observations(&mut self, p: &mut Parser<'_>) -> Parsed<u64> {
        let h = self.header.ok_or(Code::Protocol)?;
        let active = self.active.as_mut().ok_or(Code::Protocol)?;
        protocol(P::proof_ready(active.proof))?;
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

    fn finish_state<'a>(&mut self, p: &mut Parser<'a>) -> Parsed<P::Event<'a>> {
        let h = self.header.ok_or(Code::Protocol)?;
        let a = self.active.ok_or(Code::Protocol)?;
        protocol(P::proof_ready(a.proof))?;
        protocol(
            key_u(p, b",\"ordinal\":")? == a.state.ordinal
                && key_u(p, b",\"observe_count\":")? == h.observe_count
                && self.progress.observations_in_active == h.observe_count,
        )?;
        let value_bits = a.selected.ok_or(Code::Protocol)?;
        let s = a.state;
        self.progress.complete_prefix = inc(self.progress.complete_prefix)?;
        if s.method == Method::Event {
            self.progress.complete_event_prefix = inc(self.progress.complete_event_prefix)?;
            self.older = None;
        } else {
            self.older = self.current;
        }
        self.current = Some(s);
        self.progress.last_committed_time_bits = Some(s.time_bits);
        self.active = None;
        self.progress.active_ordinal = None;
        self.progress.observations_in_active = 0;
        self.last_proof = P::last(a.proof);
        Ok(P::point(
            Point {
                state: s,
                index: h.index,
                unit: h.unit,
                value_bits,
            },
            a.proof,
        ))
    }
    fn admit_end(&mut self, p: &mut Parser<'_>) -> Parsed<End> {
        let h = self.header.ok_or(Code::Protocol)?;
        let current = self.current.ok_or(Code::Protocol)?;
        let prior = self.progress;
        protocol(self.active.is_none())?;
        p.lit(b",\"scope\":")?;
        p.label(P::SCOPE)?;
        p.lit(b",\"outcome\":")?;
        let outcome = match p.string()? {
            b"complete" => Outcome::Complete,
            b"error" => Outcome::Error,
            _ => return Err(Code::Protocol),
        };
        let complete = key_bool(p, b",\"complete\":")?;
        let exhausted = key_bool(p, b",\"exhausted\":")?;
        let terminal_confirmed = key_bool(p, b",\"terminal_confirmed\":")?;
        let last_step_index = key_u(p, b",\"last_step_index\":")?;
        let accepted_prefix = key_u(p, b",\"accepted_prefix\":")?;
        let emitted_prefix = key_u(p, b",\"emitted_prefix\":")?;
        let committed_event_prefix = key_u(p, b",\"committed_event_prefix\":")?;
        let emitted_event_prefix = key_u(p, b",\"emitted_event_prefix\":")?;
        let attempted_pulls = key_u(p, b",\"attempted_pulls\":")?;
        let failure_emitted = key_bool(p, b",\"failure_emitted\":")?;
        let response_before_end = key_u(p, b",\"response_before_end\":")?;
        let flushed_before_end = key_u(p, b",\"flushed_before_end\":")?;
        let work_spent = key_u128(p, b",\"work_spent\":")?;
        let payload_before_end = key_u(p, b",\"payload_before_end\":")?;
        let peak_resident_bytes = key_u(p, b",\"peak_resident_bytes\":")?;
        let time_bits = key_bits(p, b",\"time_bits\":")?;
        protocol(!key_bool(p, b",\"lte\":")? && !key_bool(p, b",\"verified_external\":")?)?;
        let failed = self.failure.is_some();
        protocol(
            complete == (outcome == Outcome::Complete)
                && complete != failed
                && exhausted == (prior.complete_prefix == h.schedule_count)
                && terminal_confirmed == complete
                && failure_emitted == failed
                && (!complete || (exhausted && prior.complete_event_prefix == h.event_rows))
                && last_step_index == current.step_index
                && accepted_prefix == prior.complete_prefix
                && emitted_prefix == accepted_prefix
                && accepted_prefix == prior.reported_accepted_prefix
                && committed_event_prefix == prior.complete_event_prefix
                && emitted_event_prefix == committed_event_prefix
                && committed_event_prefix == prior.reported_event_prefix
                && attempted_pulls == prior.complete_prefix
                && response_before_end == prior.frame_bytes
                && flushed_before_end == prior.frame_bytes
                && payload_before_end >= response_before_end
                && work_spent >= self.output_work
                && time_bits == current.time_bits,
        )?;
        let e = End {
            outcome,
            complete,
            exhausted,
            terminal_confirmed,
            last_step_index,
            accepted_prefix,
            emitted_prefix,
            committed_event_prefix,
            emitted_event_prefix,
            attempted_pulls,
            failure_emitted,
            response_before_end,
            flushed_before_end,
            work_spent,
            payload_before_end,
            peak_resident_bytes,
            time_bits,
        };
        self.end = Some(e);
        self.progress.ended = true;
        Ok(e)
    }
}
pub const NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_BYTES_V1: usize =
    NATIVE_PHYSICS_SERIES_FRAME_BYTES_V1;
struct StreamCore<P: Wire> {
    core: FrameCore<P>,
    input_bytes: u64,
    frame: [u8; NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_BYTES_V1],
    len: usize,
    received: u64,
    delivered: u64,
    delivered_points: u64,
    finished: bool,
    error: Option<Error>,
}
impl<P: Wire> StreamCore<P> {
    pub fn new(options: Options) -> R<Self> {
        if options.input_bytes == 0 {
            return Err(Error {
                code: ErrorCode::InvalidOptions,
                offset: 0,
            });
        }
        Ok(Self {
            core: FrameCore::<P>::new(options.index),
            input_bytes: options.input_bytes,
            frame: [0; NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_BYTES_V1],
            len: 0,
            received: 0,
            delivered: 0,
            delivered_points: 0,
            finished: false,
            error: None,
        })
    }
    pub fn progress(&self) -> StreamProgress {
        StreamProgress {
            decoded: self.core.progress(),
            received_bytes: self.received,
            delivered_events: self.delivered,
            delivered_points: self.delivered_points,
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
    pub fn failure(&self) -> Option<P::Failure> {
        self.core.failure()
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
        consumer: &mut P::Consumer<'_>,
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
                let delivered_points = match self
                    .delivered_points
                    .checked_add(u64::from(P::is_point(&event)))
                {
                    Some(n) => n,
                    None => {
                        let e = self.core.error(ErrorCode::Protocol);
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
                if P::consume(consumer, event).is_err() {
                    let e = Error {
                        code: ErrorCode::Consumer,
                        offset,
                    };
                    self.error = Some(e);
                    return Err(e);
                }
                self.delivered = delivered;
                self.delivered_points = delivered_points;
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
// One canonical parser and transaction/stream assembler for both explicit schemas.
trait Wire: Copy {
    type Extra: Copy + Default;
    const HEADER_TARIFF: u128 = 256;
    fn header_extra(_: &mut Parser<'_>, _: &Header, _: &mut Self::Extra) -> Parsed<()> {
        Ok(())
    }
    fn counts(_: &mut Self::Extra, _: u64) -> Parsed<()> {
        Ok(())
    }
    fn allow_kind(_: &Self::Extra, _: &[u8]) -> Parsed<()> {
        Ok(())
    }
    fn proof_ready(_: Self::Proof) -> bool {
        true
    }
    fn extra_frame<'a>(
        _: &[u8],
        _: &mut Parser<'a>,
        _: &mut FrameCore<Self>,
    ) -> Parsed<Option<Self::Event<'a>>> {
        Err(Code::Protocol)
    }
    fn failure_extra(_: Self::Failure, _: &mut Self::Extra) -> Parsed<()> {
        Ok(())
    }
    fn before_end(_: &FrameCore<Self>) -> Parsed<()> {
        Ok(())
    }
    type Cause: Copy;
    type Code: Copy;
    type Stage: Copy;
    type Failure: Copy;
    type Proof: Copy;
    type LastProof: Copy + Default;
    type Event<'a>: Copy;
    type Consumer<'a>: ?Sized;
    const SCHEMA: u64;
    const PROGRAM_SCHEMA: u64;
    const SCOPE: &'static [u8];
    const FORMAT: &'static [u8];
    const STATE_TARIFF: u128;
    const FAILURE_TARIFF: u128;
    fn failure_cause(raw: &[u8]) -> Parsed<Self::Cause>;
    fn failure_code(raw: &[u8]) -> Parsed<Self::Code>;
    fn lower_stage(raw: &[u8]) -> Parsed<Self::Stage>;
    fn failure(p: &mut Parser<'_>, f: FailureFields<Self>) -> Parsed<Self::Failure>;
    fn validate_failure(
        f: Self::Failure,
        h: &Header,
        current: State,
        older: Option<State>,
        last: Self::LastProof,
        events: u64,
    ) -> Parsed<()>;
    fn proof(
        p: &mut Parser<'_>,
        h: &Header,
        state: State,
        current: Option<State>,
        older: Option<State>,
        last: Self::LastProof,
    ) -> Parsed<Self::Proof>;
    fn proof_work(proof: Self::Proof) -> Parsed<u128>;
    fn failure_work(f: Self::Failure) -> Parsed<u128>;
    fn last(proof: Self::Proof) -> Self::LastProof;
    fn header<'a>(h: Header, extra: &Self::Extra) -> Self::Event<'a>;
    fn state_begin<'a>(
        state: State,
        nonlinear_json: &'a str,
        physical_json: &'a str,
        proof: Self::Proof,
    ) -> Self::Event<'a>;
    fn point<'a>(point: Point, proof: Self::Proof) -> Self::Event<'a>;
    fn failure_event<'a>(f: Self::Failure) -> Self::Event<'a>;
    fn end<'a>(e: End) -> Self::Event<'a>;
    fn is_point(e: &Self::Event<'_>) -> bool;
    fn consume(c: &mut Self::Consumer<'_>, e: Self::Event<'_>) -> Result<(), ConsumerStop>;
}
#[derive(Clone, Copy)]
struct Strict;
impl Strict {
    fn fields(f: Failure) -> FailureFields<Self> {
        FailureFields {
            attempted_ordinal: f.attempted_ordinal,
            current_step_index: f.current_step_index,
            class: f.class,
            cause: f.cause,
            code: f.code,
            lower_stage: f.lower_stage,
            schedule_selection: f.schedule_selection,
            roster_selection: f.roster_selection,
            lookup_active_work: f.lookup_active_work,
            schedule_error: f.schedule_error,
        }
    }
}
impl Wire for Strict {
    type Extra = ();
    type Cause = FailureCause;
    type Code = FailureCode;
    type Stage = LowerStage;
    type Failure = Failure;
    type Proof = ();
    type LastProof = ();
    type Event<'a> = Event<'a>;
    type Consumer<'a> = dyn Consumer + 'a;
    const SCHEMA: u64 = 6;
    const PROGRAM_SCHEMA: u64 = 2;
    const SCOPE: &'static [u8] = b"timed-plan-discrete";
    const FORMAT: &'static [u8] = b"NVMNATEXT4";
    const STATE_TARIFF: u128 = 256;
    const FAILURE_TARIFF: u128 = 256;
    fn failure_cause(raw: &[u8]) -> Parsed<FailureCause> {
        failure_cause(raw)
    }
    fn failure_code(raw: &[u8]) -> Parsed<FailureCode> {
        failure_code(raw)
    }
    fn lower_stage(raw: &[u8]) -> Parsed<LowerStage> {
        lower_stage(raw)
    }
    fn failure(_: &mut Parser<'_>, f: FailureFields<Self>) -> Parsed<Failure> {
        Ok(Failure {
            attempted_ordinal: f.attempted_ordinal,
            current_step_index: f.current_step_index,
            class: f.class,
            cause: f.cause,
            code: f.code,
            lower_stage: f.lower_stage,
            schedule_selection: f.schedule_selection,
            roster_selection: f.roster_selection,
            lookup_active_work: f.lookup_active_work,
            schedule_error: f.schedule_error,
        })
    }
    fn validate_failure(
        f: Failure,
        h: &Header,
        current: State,
        _: Option<State>,
        _: (),
        events: u64,
    ) -> Parsed<()> {
        validate_failure(
            Self::fields(f),
            f.cause,
            f.lower_stage,
            f.code.map(FailureCodeDomain::Legacy),
            h,
            current,
            events,
        )
    }
    fn proof(
        _: &mut Parser<'_>,
        _: &Header,
        _: State,
        _: Option<State>,
        _: Option<State>,
        _: (),
    ) -> Parsed<()> {
        Ok(())
    }
    fn proof_work(_: ()) -> Parsed<u128> {
        Ok(0)
    }
    fn failure_work(_: Failure) -> Parsed<u128> {
        Ok(0)
    }
    fn last(_: ()) {}
    fn header<'a>(h: Header, _: &()) -> Event<'a> {
        Event::Header(h)
    }
    fn state_begin<'a>(
        state: State,
        nonlinear_json: &'a str,
        physical_json: &'a str,
        _: (),
    ) -> Event<'a> {
        Event::StateBegin {
            state,
            nonlinear_json,
            physical_json,
        }
    }
    fn point<'a>(point: Point, _: ()) -> Event<'a> {
        Event::Point(point)
    }
    fn failure_event<'a>(f: Failure) -> Event<'a> {
        Event::Failure(f)
    }
    fn end<'a>(e: End) -> Event<'a> {
        Event::End(e)
    }
    fn is_point(e: &Event<'_>) -> bool {
        matches!(e, Event::Point(_))
    }
    fn consume(c: &mut Self::Consumer<'_>, e: Event<'_>) -> Result<(), ConsumerStop> {
        c.consume(e)
    }
}

macro_rules! wrappers {
    ($frame:ident, $stream:ident, $profile:ident, $failure:ident, $event:ident, $consumer:ident) => {
        #[repr(transparent)]
        #[derive(Clone, Copy)]
        pub struct $frame(FrameCore<$profile>);
        impl $frame {
            pub fn new(index: u64) -> Self {
                Self(FrameCore::new(index))
            }
            pub fn progress(&self) -> Progress {
                self.0.progress()
            }
            pub fn header(&self) -> Option<Header> {
                self.0.header()
            }
            pub fn end(&self) -> Option<End> {
                self.0.end()
            }
            pub fn failure(&self) -> Option<$failure> {
                self.0.failure()
            }
            pub fn finish(&self) -> R<End> {
                self.0.finish()
            }
            pub fn consume_frame<'a>(&mut self, line: &'a [u8]) -> R<Option<$event<'a>>> {
                self.0.consume_frame(line)
            }
        }
        #[repr(transparent)]
        pub struct $stream(StreamCore<$profile>);
        impl $stream {
            pub fn new(options: Options) -> R<Self> {
                StreamCore::new(options).map(Self)
            }
            pub fn progress(&self) -> StreamProgress {
                self.0.progress()
            }
            pub fn header(&self) -> Option<Header> {
                self.0.header()
            }
            pub fn end(&self) -> Option<End> {
                self.0.end()
            }
            pub fn failure(&self) -> Option<$failure> {
                self.0.failure()
            }
            pub fn first_error(&self) -> Option<Error> {
                self.0.first_error()
            }
            pub fn feed(
                &mut self,
                chunk: &[u8],
                consumer: &mut dyn $consumer,
                cancel: &AtomicBool,
            ) -> R<()> {
                self.0.feed(chunk, consumer, cancel)
            }
            pub fn finish(&mut self, cancel: &AtomicBool) -> R<End> {
                self.0.finish(cancel)
            }
        }
    };
}
wrappers!(
    NativePhysicsTimedPlanRecordedFrameDecoderV1,
    NativePhysicsTimedPlanRecordedDecoderV1,
    Strict,
    Failure,
    Event,
    Consumer
);
use NativePhysicsTimedPlanRecordedDecoderV1 as Decoder;
use NativePhysicsTimedPlanRecordedFrameDecoderV1 as FrameDecoder;
mod open;
pub use open::*;
mod general;
pub use general::*;

pub const NATIVE_PHYSICS_TIMED_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1: usize =
    size_of::<FrameDecoder>();
pub const NATIVE_PHYSICS_TIMED_PLAN_RECORDED_DECODER_INLINE_BYTES_V1: usize = size_of::<Decoder>();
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

const fn max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
// Concrete bounded local records and borrowed argument roles; no allocation.
const PARSE_DATA: usize = max_role(
    size_of::<Header>()
        + size_of::<[Option<Owner>; 7]>()
        + 2 * size_of::<[Owner; 3]>()
        + size_of::<Option<State>>(),
    max_role(
        size_of::<State>() * 2
            + size_of::<Header>()
            + size_of::<ScheduleSelection>()
            + size_of::<RosterSelection>()
            + size_of::<Option<State>>()
            + size_of::<[Option<Owner>; 7]>()
            + 2 * size_of::<[Owner; 3]>()
            + size_of::<&str>() * 2
            + size_of::<f64>()
            + size_of::<[u64; 8]>(),
        max_role(
            size_of::<Failure>() * 2
                + size_of::<Header>()
                + size_of::<State>()
                + size_of::<ScheduleError>()
                + size_of::<ScheduleSelection>()
                + size_of::<RosterSelection>()
                + size_of::<Work>()
                + size_of::<Option<State>>()
                + size_of::<[Option<Owner>; 7]>()
                + 2 * size_of::<[Owner; 3]>()
                + size_of::<[u64; 8]>(),
            size_of::<End>() + size_of::<Progress>() + size_of::<Header>() + size_of::<State>(),
        ),
    ),
);
pub const NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1: [usize; 3] = [
    FRAME_PARSE_ROLE + PARSE_DATA,
    STREAM_PARSE_ROLE + PARSE_DATA,
    DELIVERY_ROLE,
];
pub const NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_BYTES_V1: u64 = {
    let r = NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let m = max_role(max_role(r[0], r[1]), r[2]);
    assert!(m as u128 <= u64::MAX as u128);
    m as u64
};
