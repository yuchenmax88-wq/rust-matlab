//! Independent concrete roles against N6b3 actual E host, after mapper/projection R1.
use super::*;
#[test]
fn n6b3_r_exact_general_host_roles() {
    type Permit = NativePhysicsGeneralAdaptiveObservationPermitV1;
    type PolicyG = NativeMnaGeneralAdaptiveBeControllerPolicyV1;
    type CursorG<'j> = NativeMnaGeneralAdaptiveBeControllerV1<'j>;
    type RoundG = NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1;
    type ErrorG = NativePhysicsGeneralAdaptiveObservationRunErrorV1;
    type CauseG = NativePhysicsGeneralAdaptiveObservationCauseV1;
    type FrameG = NativePhysicsGeneralAdaptiveObservationFrameV1;
    type InitialG<'j> = Result<
        (Token<'j>, NativeMnaDrivenGeneralAcceptanceReceiptV1),
        NativeMnaDrivenGeneralAcceptanceErrorV1,
    >;
    type BeginG<'j> = Result<
        (CursorG<'j>, WorkPrepayReceiptV1),
        (Token<'j>, NativeMnaGeneralAdaptiveBeControllerErrorV1),
    >;
    type AdvanceG = Result<RoundG, NativeMnaGeneralAdaptiveBeControllerErrorV1>;
    type RunG = Result<NativePhysicsGeneralAdaptiveObservationRunReceiptV1, ErrorG>;
    type SharedG = RunG;
    let args = HOST_ARGS
        - size_of::<Policy>()
        - size_of::<&mut NativePhysicsAdaptiveObservationPermitV1>()
        + size_of::<PolicyG>()
        + size_of::<&mut Permit>();
    let outer = args
        + size_of::<Host<General>>()
        + size_of::<NativeMnaSourceDescriptorV1>()
        + size_of::<[u64; 2]>()
        + size_of::<Resolved>();
    // fail() takes genuine last round and invokes typed error construction with
    // common+extra by value. These moved arguments are not the retained Host slots.
    let error = HOST_ERROR - size_of::<ACause>() - size_of::<Option<Frame>>() - size_of::<AError>()
        + size_of::<CauseG>()
        + size_of::<Option<FrameG>>()
        + size_of::<ErrorG>()
        + size_of::<Option<RoundG>>()
        + size_of::<AP>()
        + size_of::<GeneralExtra>();
    let frame =
        HOST_FRAME - size_of::<Frame>() - HOST_LEDGER.max(size_of::<ContextInner>() + HOST_ERROR)
            + size_of::<FrameG>()
            + size_of::<GeneralExtra>()
            + HOST_LEDGER.max(size_of::<ContextInner>() + error);
    let header = HEADER_DATA - size_of::<Policy>() + size_of::<PolicyG>();
    // Real stored and local copies of latest round, local proof wire and actual borrowed evidence.
    let round = ROUND_DATA - size_of::<RoundReceipt>() - size_of::<&RoundReceipt>()
        + size_of::<RoundG>()
        + size_of::<&RoundG>()
        + size_of::<GeneralExtra>()
        + size_of::<&NativeMnaGeneralAdaptiveBeStepProofV1>()
        + size_of::<ProofWire>();
    let state = EMIT_STATE_DATA + size_of::<Option<&InitialProof>>();
    let project = (size_of::<StateMeta>() + size_of::<InitialProof>() + size_of::<ProofWire>())
        .max(size_of::<Option<(StateMeta, InitialProof)>>());
    let initial = outer + size_of::<GCursor>() + size_of::<StateMeta>() + size_of::<InitialProof>();
    let cleanup = size_of::<MutexGuard<'static, LedgerState>>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<JobEntry>()
        + size_of::<[u64; 8]>();
    let roles = [
        outer
            + *NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap(),
        outer + size_of::<ContextInner>() + size_of::<InitialG>() + project + error,
        outer
            + size_of::<Token>()
            + size_of::<StateMeta>()
            + size_of::<InitialProof>()
            + *NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap(),
        outer
            + size_of::<ContextInner>()
            + size_of::<BeginG>()
            + size_of::<StateMeta>()
            + size_of::<InitialProof>()
            + error,
        initial + header.max(state + size_of::<ProofWire>()) + frame,
        outer
            + size_of::<CursorG>()
            + *NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap(),
        outer + size_of::<CursorG>() + size_of::<ContextInner>() + size_of::<AdvanceG>() + error,
        outer + size_of::<CursorG>() + round + frame + state,
        outer + size_of::<CursorG>() + size_of::<ResourceJobSnapshotV1>() + frame,
        outer
            + size_of::<CursorG>()
            + size_of::<ContextInner>()
            + error
            + size_of::<SharedG>()
                .max(size_of::<RunG>())
                .max(size_of::<AdvanceG>())
            + cleanup,
    ];
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1,
        roles
    );
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1,
        (*roles.iter().max().unwrap() as u64)
            .max(NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1)
    );
}
