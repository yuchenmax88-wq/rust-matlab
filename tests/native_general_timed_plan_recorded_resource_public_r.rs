//! N6a7c independent exact old ABI/role and genuine schema8 stream gates.
use ruat::native_physics_series::*;
use std::sync::atomic::AtomicBool;
type H = NativePhysicsTimedPlanRecordedHeaderV1;
type S = NativePhysicsTimedPlanRecordedStateV1;
type OldFailure = NativePhysicsTimedPlanRecordedFailureV1;
type End = NativePhysicsTimedPlanRecordedEndV1;
type Prog = NativePhysicsTimedPlanRecordedProgressV1;
type StreamProg = NativePhysicsTimedPlanRecordedStreamProgressV1;
type Error = NativePhysicsTimedPlanRecordedErrorV1;
type Stop = NativePhysicsTimedPlanRecordedConsumerStopV1;
type Owner = NativePhysicsRecordedOwnerV1;
type FD = NativePhysicsOpenTimedPlanRecordedFrameDecoderV1;
type D = NativePhysicsOpenTimedPlanRecordedDecoderV1;
type Ev<'a> = NativePhysicsOpenTimedPlanRecordedEventV1<'a>;
type Proof = NativePhysicsOpenTimedPlanRecordedProofV1;

// Frozen exact prior layout formulas, from the actual old decoder fields.
// No private API access or fabricated old size number, valid across ABIs.
#[allow(dead_code)]
struct OldActive {
    state: S,
    selected: Option<u64>,
}
#[allow(dead_code)]
struct OldFrame {
    index: u64,
    header: Option<H>,
    end: Option<End>,
    progress: Prog,
    active: Option<OldActive>,
    current: Option<S>,
    older: Option<S>,
    failure: Option<OldFailure>,
    output_work: u128,
}
#[allow(dead_code)]
struct OldStream {
    core: OldFrame,
    input_bytes: u64,
    frame: [u8; 4096],
    len: usize,
    received: u64,
    delivered: u64,
    delivered_points: u64,
    finished: bool,
    error: Option<Error>,
}
#[allow(dead_code)]
struct OldParser<'a> {
    raw: &'a [u8],
    at: usize,
}
#[test]
fn n6a7c_r_exact_old_abi_and_roles() {
    type OldFD = NativePhysicsTimedPlanRecordedFrameDecoderV1;
    type OldD = NativePhysicsTimedPlanRecordedDecoderV1;
    type OldEv<'a> = NativePhysicsTimedPlanRecordedEventV1<'a>;
    type Work = NativePhysicsTimedPlanRecordedWorkV1;
    type Sch = NativePhysicsTimedPlanRecordedScheduleSelectionV1;
    type Rost = NativePhysicsTimedPlanRecordedRosterSelectionV1;
    type SE = NativePhysicsTimedPlanRecordedScheduleErrorV1;
    type OldC = dyn NativePhysicsTimedPlanRecordedConsumerV1;
    assert_eq!(size_of::<OldFD>(), size_of::<OldFrame>());
    assert_eq!(size_of::<OldD>(), size_of::<OldStream>());
    assert_eq!(align_of::<OldFD>(), align_of::<OldFrame>());
    assert_eq!(align_of::<OldD>(), align_of::<OldStream>());
    let frame = 2 * size_of::<OldFD>()
        + size_of::<Option<OldEv>>()
        + size_of::<OldParser>()
        + size_of::<&mut OldFD>()
        + size_of::<&[u8]>()
        + size_of::<Error>()
        + 2 * size_of::<u64>();
    let stream = size_of::<OldD>()
        + size_of::<OldFD>()
        + size_of::<Option<OldEv>>()
        + size_of::<OldParser>()
        + size_of::<&mut OldD>()
        + size_of::<&mut OldFD>()
        + 2 * size_of::<&[u8]>()
        + size_of::<&mut OldC>()
        + size_of::<&AtomicBool>()
        + size_of::<StreamProg>()
        + size_of::<Error>()
        + 4 * size_of::<u64>();
    let delivery = size_of::<OldD>()
        + size_of::<OldEv>()
        + size_of::<&mut OldD>()
        + size_of::<&mut OldC>()
        + size_of::<&AtomicBool>()
        + size_of::<&[u8]>()
        + size_of::<Result<(), Stop>>()
        + size_of::<Error>()
        + 2 * size_of::<u64>();
    let data = [
        size_of::<H>()
            + size_of::<[Option<Owner>; 7]>()
            + 2 * size_of::<[Owner; 3]>()
            + size_of::<Option<S>>(),
        2 * size_of::<S>()
            + size_of::<H>()
            + size_of::<Sch>()
            + size_of::<Rost>()
            + size_of::<Option<S>>()
            + size_of::<[Option<Owner>; 7]>()
            + 2 * size_of::<[Owner; 3]>()
            + 2 * size_of::<&str>()
            + size_of::<f64>()
            + size_of::<[u64; 8]>(),
        2 * size_of::<OldFailure>()
            + size_of::<H>()
            + size_of::<S>()
            + size_of::<SE>()
            + size_of::<Sch>()
            + size_of::<Rost>()
            + size_of::<Work>()
            + size_of::<Option<S>>()
            + size_of::<[Option<Owner>; 7]>()
            + 2 * size_of::<[Owner; 3]>()
            + size_of::<[u64; 8]>(),
        size_of::<End>() + size_of::<Prog>() + size_of::<H>() + size_of::<S>(),
    ]
    .into_iter()
    .max()
    .unwrap();
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1,
        [frame + data, stream + data, delivery]
    );
    assert_eq!(NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_FRAME_BYTES_V1, 4096);
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1,
        size_of::<FD>()
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_DECODER_INLINE_BYTES_V1,
        size_of::<D>()
    );
    assert_eq!(size_of::<FD>(), size_of::<OpenFrameMirror>());
    assert_eq!(align_of::<FD>(), align_of::<OpenFrameMirror>());
    assert_eq!(size_of::<D>(), size_of::<OpenStreamMirror>());
    assert_eq!(align_of::<D>(), align_of::<OpenStreamMirror>());
    assert!(size_of::<D>() >= size_of::<FD>() + 4096);
    assert!(size_of::<D>() < size_of::<FD>() + 8192);
    let roles = NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    type Consumer = dyn NativePhysicsOpenTimedPlanRecordedConsumerV1;
    let open_data = data
        + 2 * size_of::<OpenFailure>()
        + size_of::<OpenFailureFields>()
        + 2 * size_of::<NativePhysicsOpenTimedPlanRecordedDiagnosticV1>()
        + 2 * size_of::<Proof>()
        + size_of::<NativePhysicsOpenTimedPlanRecordedCanonicalV1>()
        + size_of::<NativePhysicsOpenTimedPlanRecordedRankV1>()
        + size_of::<NativePhysicsOpenTimedPlanRecordedGaugeV1>()
        + size_of::<NativePhysicsOpenTimedPlanRecordedActiveDiagnosticV1>()
        + size_of::<NativePhysicsOpenTimedPlanRecordedRankSiteV1>()
        + 3 * size_of::<Option<S>>()
        + size_of::<Option<[Owner; 3]>>()
        + size_of::<[Owner; 3]>()
        + size_of::<[u128; 4]>();
    assert_eq!(
        roles,
        [
            2 * size_of::<FD>()
                + size_of::<Option<Ev>>()
                + size_of::<OldParser>()
                + size_of::<&mut FD>()
                + size_of::<&[u8]>()
                + size_of::<Error>()
                + 2 * size_of::<u64>()
                + open_data,
            size_of::<D>()
                + size_of::<FD>()
                + size_of::<Option<Ev>>()
                + size_of::<OldParser>()
                + size_of::<&mut D>()
                + size_of::<&mut FD>()
                + 2 * size_of::<&[u8]>()
                + size_of::<&mut Consumer>()
                + size_of::<&AtomicBool>()
                + size_of::<StreamProg>()
                + size_of::<Error>()
                + 4 * size_of::<u64>()
                + open_data,
            size_of::<D>()
                + size_of::<Ev>()
                + size_of::<&mut D>()
                + size_of::<&mut Consumer>()
                + size_of::<&AtomicBool>()
                + size_of::<&[u8]>()
                + size_of::<Result<(), Stop>>()
                + size_of::<Error>()
                + 2 * size_of::<u64>()
        ]
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
}

type OpenFailure = NativePhysicsOpenTimedPlanRecordedFailureV1;
#[allow(dead_code)]
struct OpenActiveMirror {
    state: S,
    selected: Option<u64>,
    proof: Proof,
}
#[allow(dead_code)]
struct OpenFrameMirror {
    index: u64,
    header: Option<H>,
    end: Option<End>,
    progress: Prog,
    active: Option<OpenActiveMirror>,
    current: Option<S>,
    older: Option<S>,
    failure: Option<OpenFailure>,
    output_work: u128,
    last_proof: Option<Proof>,
}
#[allow(dead_code)]
struct OpenStreamMirror {
    core: OpenFrameMirror,
    input_bytes: u64,
    frame: [u8; 4096],
    len: usize,
    received: u64,
    delivered: u64,
    delivered_points: u64,
    finished: bool,
    error: Option<Error>,
}
#[allow(dead_code)]
struct OpenFailureFields {
    attempted_ordinal: Option<u64>,
    current_step_index: u64,
    class: NativePhysicsTimedPlanRecordedFailureClassV1,
    cause: NativePhysicsOpenTimedPlanRecordedFailureCauseV1,
    code: Option<NativePhysicsOpenTimedPlanRecordedFailureCodeV1>,
    lower_stage: Option<NativePhysicsOpenTimedPlanRecordedLowerStageV1>,
    schedule_selection: Option<NativePhysicsTimedPlanRecordedScheduleSelectionV1>,
    roster_selection: Option<NativePhysicsTimedPlanRecordedRosterSelectionV1>,
    lookup_active_work: Option<NativePhysicsTimedPlanRecordedWorkV1>,
    schedule_error: Option<NativePhysicsTimedPlanRecordedScheduleErrorV1>,
}
#[test]
fn n6a7c_r_general_single_buffer_and_legacy_schema_isolation() {
    type Gfd = NativePhysicsGeneralTimedPlanRecordedFrameDecoderV1;
    type GD = NativePhysicsGeneralTimedPlanRecordedDecoderV1;
    type GE<'a> = NativePhysicsGeneralTimedPlanRecordedEventV1<'a>;
    type GC = dyn NativePhysicsGeneralTimedPlanRecordedConsumerV1;
    let g_frame = size_of::<Gfd>();
    let g_stream = size_of::<GD>();
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_FRAME_BYTES_V1,
        4096
    );
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_FRAME_DECODER_INLINE_BYTES_V1,
        g_frame
    );
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_DECODER_INLINE_BYTES_V1,
        g_stream
    );
    assert!(g_stream >= g_frame + 4096 && g_stream < g_frame + 8192);
    let roles = NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let f = 2 * g_frame
        + size_of::<Option<GE>>()
        + size_of::<OldParser>()
        + size_of::<&mut Gfd>()
        + size_of::<&[u8]>()
        + size_of::<Error>()
        + 2 * size_of::<u64>();
    let s = g_stream
        + g_frame
        + size_of::<Option<GE>>()
        + size_of::<OldParser>()
        + size_of::<&mut GD>()
        + size_of::<&mut Gfd>()
        + 2 * size_of::<&[u8]>()
        + size_of::<&mut GC>()
        + size_of::<&AtomicBool>()
        + size_of::<Error>()
        + 4 * size_of::<u64>();
    // Shared parser scratch + one maximum named general parse phase.
    assert!(roles[0] > f && roles[1] > s);
    // General stream progress may be a typed extended wrapper, but only one value is live.
    assert_eq!(
        roles[1] - s,
        roles[0] - f + size_of::<NativePhysicsGeneralTimedPlanRecordedStreamProgressV1>()
    );
    let delivery = g_stream
        + size_of::<GE>()
        + size_of::<&mut GD>()
        + size_of::<&mut GC>()
        + size_of::<&AtomicBool>()
        + size_of::<&[u8]>()
        + size_of::<Result<(), Stop>>()
        + size_of::<Error>()
        + 2 * size_of::<u64>();
    assert_eq!(roles[2], delivery);
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/validation/native-general-timed-plan-recorded-r/"
    );
    let strict = std::fs::read(format!("{dir}legacy-old_long.ndjson")).unwrap();
    let open = std::fs::read(format!("{dir}legacy-pure_g-0-1.ndjson")).unwrap();
    let general = std::fs::read(format!(
        "{dir}coupled-0-2-certified-pivots-none-exact-componentwise.ndjson"
    ))
    .unwrap();
    let line = |b: &[u8]| b.iter().position(|x| *x == b'\n').unwrap() + 1;
    let mut a = NativePhysicsTimedPlanRecordedFrameDecoderV1::new(0);
    let mut b = FD::new(0);
    let mut c = Gfd::new(0);
    for bytes in [&strict, &open] {
        assert!(c.consume_frame(&bytes[..line(bytes)]).is_err());
    }
    assert!(a.consume_frame(&general[..line(&general)]).is_err());
    assert!(b.consume_frame(&general[..line(&general)]).is_err());
    for raw in strict.split_inclusive(|v| *v == b'\n') {
        a.consume_frame(raw).unwrap();
    }
    for raw in open.split_inclusive(|v| *v == b'\n') {
        b.consume_frame(raw).unwrap();
    }
    for raw in general.split_inclusive(|v| *v == b'\n') {
        c.consume_frame(raw).unwrap();
    }
    assert_eq!(a.finish().unwrap().accepted_prefix, 49);
    assert_eq!(b.finish().unwrap().accepted_prefix, 6);
    assert_eq!(c.finish().unwrap().accepted_prefix, 7);
}
