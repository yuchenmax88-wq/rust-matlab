//! Independent concrete file roles: authored options and actual base projection coexist.
use super::*;
#[test]
fn n6b3_r_exact_general_file_roles() {
    type O = NativePhysicsTextGeneralAdaptiveFileOptionsV1;
    type P = NativePhysicsGeneralAdaptiveObservationPermitV1;
    type EFile = NativePhysicsTextGeneralAdaptiveFileRunErrorV1;
    type EHost = NativePhysicsGeneralAdaptiveObservationRunErrorV1;
    type HostRun = Result<NativePhysicsGeneralAdaptiveObservationRunReceiptV1, EHost>;
    let outer = FILE_OUTER
        - size_of::<NativePhysicsAdaptiveObservationPermitV1>()
        - size_of::<FileFailureSlot>()
        + size_of::<O>()
        + size_of::<P>()
        + size_of::<FileFailureSlot<GeneralFile>>();
    let cold = FILE_COLD - size_of::<FileError>() + size_of::<EFile>();
    let icold = cold + size_of::<ContextInner>() + FILE_SNAPSHOT_AUX;
    let fixed = outer
        + 2 * size_of::<PinnedU64V1>()
        + 4 * size_of::<PinnedF64V1>()
        + size_of::<NativeMnaSourceV1>()
        + size_of::<NativeMnaStructureV1>()
        + size_of::<NativeMnaDriveProgramV1>()
        + size_of::<NativeMnaSourceDescriptorV1>()
        + size_of::<NativeMnaGeneralAdaptiveBeControllerPolicyV1>()
        + size_of::<NativePhysicsAdaptiveObservationOptionsV1>();
    let header = outer
        + size_of::<ContextInner>()
        + size_of::<ResourceContextQuoteV1>()
        + size_of::<std::fs::Metadata>()
        + size_of::<Result<File, E>>()
        + size_of::<IngressRun<DeckHeader>>().max(cold + FILE_SNAPSHOT_AUX);
    let roles = [
        header
            + CARRIER_TEXT
            + (text::TEXT_HEADER_ROLE - CARRIER_TEXT).max(cold + FILE_SNAPSHOT_AUX),
        fixed + CARRIER_TEXT + (text::TEXT_INGRESS_ROLE - CARRIER_TEXT).max(icold + INGRESS_RETURN),
        fixed
            + CARRIER_TEXT
            + (*MNA_STRUCTURE_METADATA_ROLES_V1.iter().max().unwrap())
                .max(size_of::<NativeMnaErrorV1>() + icold),
        fixed
            + CARRIER_TEXT
            + (*NATIVE_MNA_DRIVE_METADATA_ROLES_V1.iter().max().unwrap())
                .max(size_of::<NativeMnaDriveErrorV1>() + icold),
        fixed
            + *NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap(),
        (fixed + size_of::<ContextInner>() + size_of::<HostRun>() + cold + size_of::<EHost>())
            .max(fixed + FILE_CLEANUP - FILE_FIXED),
    ];
    assert_eq!(
        NATIVE_PHYSICS_TEXT_GENERAL_ADAPTIVE_FILE_METADATA_ROLES_V1,
        roles
    );
    assert_eq!(
        NATIVE_PHYSICS_TEXT_GENERAL_ADAPTIVE_FILE_METADATA_SHELL_BYTES_V1,
        (*roles.iter().max().unwrap() as u64)
            .max(NATIVE_PHYSICS_GENERAL_ADAPTIVE_OBSERVATION_METADATA_SHELL_BYTES_V1)
    );
}
