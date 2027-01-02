// Independently reviewed actual E source 0e7773c1. Child of controller.rs.
// Old concrete interfaces/roles are preserved in existing separate tests.
use super::*;
#[test]
fn n6b2_r_exact_general_controller_roles_actual() {
    type GP = NativeMnaGeneralAdaptiveBeControllerPolicyV1;
    type GR = NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1;
    type GE = NativeMnaGeneralAdaptiveBeControllerErrorV1;
    type GC = NativeMnaGeneralAdaptiveBeControllerCauseV1;
    type GT = NativeMnaGeneralAdaptiveBeTrialReceiptV1;
    type Gte = NativeMnaGeneralAdaptiveBeTrialErrorV1;
    type GCursor<'j> = NativeMnaGeneralAdaptiveBeControllerV1<'j>;
    type GStart<'j> = Result<(GCursor<'j>, WorkPrepayReceiptV1), (Token<'j>, GE)>;
    type GTrial<'j> = Result<(NativeMnaAdaptiveBeOutcomeV1<'j>, GT), Gte>;
    let start = START_OUTER - size_of::<CPolicy>() - size_of::<CReceipt>()
        + size_of::<GP>()
        + size_of::<GR>();
    let adv =
        ADV_OUTER - size_of::<CCursor>() - size_of::<CReceipt>() - size_of::<Option<CError>>()
            + size_of::<GCursor>()
            + size_of::<GR>()
            + size_of::<Option<GE>>();
    let map =
        MAP_ERROR - size_of::<CCause>() - size_of::<CError>() + size_of::<GC>() + size_of::<GE>();
    let auth_map =
        AUTH_MAP - size_of::<Receipt>() - size_of::<NativeMnaAdaptiveBeTrialErrorV1>() - MAP_ERROR
            + size_of::<GT>()
            + size_of::<Gte>()
            + map;
    let auth = NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_ROLES_V1[0].max(auth_map);
    let start_data = START_DATA - size_of::<CPolicy>() + size_of::<GP>();
    // Actual receipt.trial_common projects the stored Option<GT> to &GT then &Receipt.
    // DECISION_DATA already includes the common &Receipt argument; no second common ref
    // or full GT copy is live after the last-use store. Role12 adds neither.
    // Role10 retains actual lower Result plus map cause/error; adv includes Option<GE>.
    let borrowed = size_of::<&GT>();
    let roles = [
        start + auth,
        start + start_data + METER,
        start + size_of::<GStart>() + size_of::<ContextInner>(),
        adv + auth,
        adv + size_of::<&NativeMnaDrivePwlPermitV1>()
            + *NATIVE_MNA_DRIVE_NEXT_KNOT_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap(),
        adv + size_of::<ContextInner>()
            + size_of::<Result<NativeMnaDriveNextKnotReceiptV1, NativeMnaDrivePwlErrorV1>>()
            + map,
        adv + size_of::<ContextInner>() + size_of::<PhaseFault>() + map,
        adv + PLAN_DATA + METER,
        adv + GRID_DATA + METER,
        adv + *NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_ROLES_V1
            .iter()
            .max()
            .unwrap(),
        adv + size_of::<ContextInner>() + size_of::<GTrial>() + map,
        adv + size_of::<NativeMnaAdaptiveBeOutcomeV1>() + borrowed + DECISION_DATA + METER,
        adv + size_of::<ContextInner>()
            + size_of::<Choice>()
            + size_of::<NativeMnaAdaptiveBeOutcomeV1>()
                .max(size_of::<Token>() + size_of::<Option<Token>>())
            + NORMAL_PIN_CLEANUP
            + size_of::<Result<GR, GE>>().max(map),
    ];
    assert_eq!(
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1,
        roles
    );
    assert_eq!(
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
        (*roles.iter().max().unwrap() as u64)
            .max(NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1)
            .max(NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1)
    );
}
