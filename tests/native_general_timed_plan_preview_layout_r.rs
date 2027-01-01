//! N6a7d exact prior public preview layout and role mirrors.
use ruat::{native_physics_preview::*, native_physics_series::*};
use std::sync::atomic::AtomicBool;
type P = NativePhysicsOpenTimedPlanPreviewV1;
type Q = NativePhysicsOpenTimedPlanPreviewPointV1;
type OP = NativePhysicsTimedPlanPreviewV1;
type OQ = NativePhysicsTimedPlanPreviewPointV1;
type B = NativePhysicsTimedPlanPreviewBeforeV1;
type O = NativePhysicsTimedPlanPreviewOptionsV1;
type S = NativePhysicsTimedPlanPreviewStatusV1;
type C = NativePhysicsTimedPlanPreviewErrorCodeV1;
type E = NativePhysicsTimedPlanPreviewErrorV1;
type D = NativePhysicsOpenTimedPlanRecordedDecoderV1;
type OD = NativePhysicsTimedPlanRecordedDecoderV1;
type Proof = NativePhysicsOpenTimedPlanRecordedProofV1;
type DE = NativePhysicsTimedPlanRecordedErrorV1;
type SP = NativePhysicsTimedPlanRecordedStreamProgressV1;
type H = NativePhysicsTimedPlanRecordedHeaderV1;
type DP = NativePhysicsTimedPlanRecordedPointV1;
#[allow(dead_code)]
struct OldSampler {
    options: O,
    points: Vec<OQ>,
    requested: usize,
    capacity_bytes: u64,
    shift: u8,
    delivered: [u64; 2],
    seen: u64,
    sampled: [u32; 2],
    last: Option<B>,
    failure: Option<C>,
}
#[allow(dead_code)]
struct OldPreview {
    options: O,
    decoder: Option<OD>,
    sampler: OldSampler,
    status: S,
    error: Option<E>,
}
#[allow(dead_code)]
struct OldBucket {
    bin: (),
    first: OQ,
    last: OQ,
    min: OQ,
    max: OQ,
}
#[allow(dead_code)]
struct OldGroup {
    lanes: [Option<OldBucket>; 2],
}
#[allow(dead_code)]
struct OldSamples {
    points: [Option<OQ>; 8],
    len: usize,
    counts: [u32; 2],
}
#[test]
fn n6a7d_r_exact_legacy_preview_roles() {
    assert_eq!(size_of::<OP>(), size_of::<OldPreview>());
    assert_eq!(align_of::<OP>(), align_of::<OldPreview>());
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_POINT_BYTES_V1,
        size_of::<OQ>()
    );
    let p = size_of::<OP>();
    let d = size_of::<OD>();
    let r = size_of::<&mut OP>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
    let roles = NATIVE_PHYSICS_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let stream = roles[1] - d;
    let delivery = roles[2] - d;
    let cb = size_of::<OldGroup>()
        + size_of::<OldSamples>()
        + 3 * size_of::<OQ>()
        + size_of::<DP>()
        + size_of::<B>()
        + size_of::<Option<B>>()
        + size_of::<[OQ; 4]>()
        + 3 * size_of::<[u32; 2]>()
        + 4 * size_of::<usize>()
        + 4 * size_of::<u64>();
    assert_eq!(
        NATIVE_PHYSICS_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1,
        [
            p + size_of::<O>() + d + size_of::<E>(),
            p + stream + r + size_of::<DE>() + size_of::<SP>(),
            p + delivery
                + r
                + size_of::<Vec<OQ>>()
                + size_of::<H>()
                + 3 * size_of::<usize>()
                + size_of::<u64>(),
            p + delivery + r + cb
        ]
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_POINT_BYTES_V1,
        size_of::<Q>()
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_INLINE_BYTES_V1,
        size_of::<P>()
    );
    assert_eq!(size_of::<P>(), size_of::<OpenPreviewMirror>());
    assert_eq!(align_of::<P>(), align_of::<OpenPreviewMirror>());
    let p = size_of::<P>();
    let d = size_of::<D>();
    assert!(p >= d + size_of::<Vec<Q>>() && p < d + 4096);
    let roles = NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1;
    let dec = NATIVE_PHYSICS_OPEN_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let cb = size_of::<OpenGroup>()
        + size_of::<OpenSamples>()
        + 3 * size_of::<Q>()
        + size_of::<NativePhysicsOpenTimedPlanRecordedPointV1>()
        + size_of::<OQ>()
        + size_of::<B>()
        + size_of::<OpenBeforeMirror>()
        + size_of::<Option<OpenBeforeMirror>>()
        + size_of::<Option<Proof>>()
        + size_of::<[Q; 4]>()
        + 3 * size_of::<[u32; 2]>()
        + 4 * size_of::<usize>()
        + 4 * size_of::<u64>();
    let r = size_of::<&mut P>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
    assert_eq!(
        roles,
        [
            p + size_of::<O>() + d + size_of::<E>(),
            p + dec[1] - d + r + size_of::<DE>() + size_of::<SP>(),
            p + dec[2] - d
                + r
                + size_of::<Vec<Q>>()
                + size_of::<H>()
                + 3 * size_of::<usize>()
                + size_of::<u64>(),
            p + dec[2] - d + r + cb
        ]
    );
    assert_eq!(
        NATIVE_PHYSICS_OPEN_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
}

#[allow(dead_code)]
struct OpenBeforeMirror {
    base: B,
    proof: Proof,
}
#[allow(dead_code)]
struct OpenSamplerMirror {
    options: O,
    points: Vec<Q>,
    requested: usize,
    capacity_bytes: u64,
    shift: u8,
    delivered: [u64; 2],
    seen: u64,
    sampled: [u32; 2],
    last: Option<OpenBeforeMirror>,
    failure: Option<C>,
}
#[allow(dead_code)]
struct OpenPreviewMirror {
    options: O,
    decoder: Option<D>,
    sampler: OpenSamplerMirror,
    status: S,
    error: Option<E>,
}
#[allow(dead_code)]
struct OpenBucket {
    bin: (),
    first: Q,
    last: Q,
    min: Q,
    max: Q,
}
#[allow(dead_code)]
struct OpenGroup {
    lanes: [Option<OpenBucket>; 2],
}
#[allow(dead_code)]
struct OpenSamples {
    points: [Option<Q>; 8],
    len: usize,
    counts: [u32; 2],
}
type GeneralP = NativePhysicsGeneralTimedPlanPreviewV1;
type GeneralQ = NativePhysicsGeneralTimedPlanPreviewPointV1;
type GeneralD = NativePhysicsGeneralTimedPlanRecordedDecoderV1;
type GeneralProof = NativePhysicsGeneralTimedPlanRecordedProofV1;
#[allow(dead_code)]
struct GeneralBeforeMirror {
    base: B,
    proof: GeneralProof,
}
#[allow(dead_code)]
struct GeneralSamplerMirror {
    options: O,
    points: Vec<GeneralQ>,
    requested: usize,
    capacity_bytes: u64,
    shift: u8,
    delivered: [u64; 2],
    seen: u64,
    sampled: [u32; 2],
    last: Option<GeneralBeforeMirror>,
    failure: Option<C>,
}
#[allow(dead_code)]
struct GeneralPreviewMirror {
    options: O,
    decoder: Option<GeneralD>,
    sampler: GeneralSamplerMirror,
    status: S,
    error: Option<E>,
}
#[allow(dead_code)]
struct GeneralBucket {
    bin: (),
    first: GeneralQ,
    last: GeneralQ,
    min: GeneralQ,
    max: GeneralQ,
}
#[allow(dead_code)]
struct GeneralGroup {
    lanes: [Option<GeneralBucket>; 2],
}
#[allow(dead_code)]
struct GeneralSamples {
    points: [Option<GeneralQ>; 8],
    len: usize,
    counts: [u32; 2],
}
#[test]
fn n6a7d_r_general_preview_actual_layout_roles() {
    assert_eq!(size_of::<GeneralP>(), size_of::<GeneralPreviewMirror>());
    assert_eq!(align_of::<GeneralP>(), align_of::<GeneralPreviewMirror>());
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_POINT_BYTES_V1,
        size_of::<GeneralQ>()
    );
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_INLINE_BYTES_V1,
        size_of::<GeneralP>()
    );
    let p = size_of::<GeneralP>();
    let d = size_of::<GeneralD>();
    let r = size_of::<&mut GeneralP>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
    assert!(p >= d + size_of::<Vec<GeneralQ>>() && p < d + 4096);
    let dec = NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_ROLES_V1;
    let roles = NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1;
    let callback = size_of::<GeneralGroup>()
        + size_of::<GeneralSamples>()
        + 3 * size_of::<GeneralQ>()
        + size_of::<DP>()
        + size_of::<GeneralProof>()
        + size_of::<OQ>()
        + size_of::<B>()
        + size_of::<GeneralBeforeMirror>()
        + size_of::<Option<GeneralBeforeMirror>>()
        + size_of::<Option<GeneralProof>>()
        + size_of::<[GeneralQ; 4]>()
        + 3 * size_of::<[u32; 2]>()
        + 4 * size_of::<usize>()
        + 4 * size_of::<u64>();
    assert_eq!(roles[0], p + size_of::<O>() + d + size_of::<E>());
    assert_eq!(
        roles[1],
        p + dec[1] - d
            + r
            + size_of::<DE>()
            + size_of::<NativePhysicsGeneralTimedPlanRecordedStreamProgressV1>()
    );
    assert_eq!(
        roles[2],
        p + dec[2] - d
            + r
            + size_of::<Vec<GeneralQ>>()
            + size_of::<H>()
            + 3 * size_of::<usize>()
            + size_of::<u64>()
    );
    let cb = p + dec[2] - d + r + callback;
    // New query phase must be accounted explicitly against this exact callback role;
    // actual E getter-local formulas reviewed after source completion.
    assert!(roles[3] >= cb);
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
}
