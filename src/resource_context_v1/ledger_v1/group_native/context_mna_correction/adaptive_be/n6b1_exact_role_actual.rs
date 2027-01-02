// Child of adaptive_be.rs. Exact actual E semantic roles; two live predecessor scalars.
use super::*;
#[test]
fn n6b1_r_exact_general_role_template() {
    type R = NativeMnaGeneralAdaptiveBeTrialReceiptV1;
    type C = NativeMnaGeneralAdaptiveBeCauseV1;
    type E = NativeMnaGeneralAdaptiveBeTrialErrorV1;
    type P = NativeMnaGeneralLinearPolicyV1;
    type G = NativeMnaGeneralAdaptiveBeStepProofV1;
    type T<'j> = NativeMnaDrivenAcceptedStateV1<'j>;
    type LR<'j> = Result<
        (T<'j>, NativeMnaDrivenGeneralAcceptanceReceiptV1),
        NativeMnaDrivenGeneralAcceptanceErrorV1,
    >;
    let outer =
        OUTER - size_of::<Receipt>() - size_of::<GmresPolicyV1>() + size_of::<R>() + size_of::<P>();
    let step = STEP_OUTER - size_of::<GmresPolicyV1>() + size_of::<P>();
    let ret = size_of::<&R>()
        + size_of::<Stage>()
        + size_of::<C>()
        + size_of::<Option<WorkPrepayReceiptV1>>()
        + size_of::<E>();
    let meter = METER_LIVE + ret;
    let auth = AUTH_ERROR - ERROR_RETURN + ret;
    let summary = size_of::<NativeMnaAdaptiveBeStepSummaryV1>()
        + size_of::<G>()
        + size_of::<&NativeMnaDrivenGeneralAcceptanceReceiptV1>()
        + size_of::<&NativeMnaDrivenAcceptanceReceiptV1>()
        + 2 * size_of::<u64>();
    // The old summarize returns Option<StepSummary> before proof is built.
    // This phase is smaller than direct successful pair; no Option pair is returned.
    let summarize_return = size_of::<Option<NativeMnaAdaptiveBeStepSummaryV1>>()
        + size_of::<&NativeMnaDrivenGeneralAcceptanceReceiptV1>()
        + size_of::<&NativeMnaDrivenAcceptanceReceiptV1>()
        + size_of::<u64>();
    assert!(summary >= summarize_return);
    assert_eq!(GENERAL_PAIR, summary);
    let mapped = size_of::<Result<T, E>>();
    let expected = [
        outer
            + (NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1[0]
                + size_of::<&R>()
                + size_of::<&NativeMnaGeneralAdaptiveBePermitV1>())
            .max(auth),
        outer + PREFLIGHT_ARGS + PREPAY.max(meter),
        outer
            + step
            + 2 * size_of::<T>()
            + *NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1
                .iter()
                .max()
                .unwrap(),
        outer
            + step
            + 2 * size_of::<T>()
            + size_of::<ContextInner>()
            + size_of::<LR>()
            + summary.max(ret + mapped),
        outer + 3 * size_of::<T>() + COMPARE_ROWS + PREPAY.max(meter),
        outer + 2 * size_of::<T>() + PREPAY.max(meter),
        outer
            + 3 * size_of::<T>()
            + size_of::<ContextInner>()
            + NORMAL_PIN_CLEANUP
            + size_of::<E>(),
        outer
            + size_of::<ContextInner>()
            + size_of::<Result<(NativeMnaAdaptiveBeOutcomeV1, R), E>>().max(ret),
    ];
    assert_eq!(NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_ROLES_V1, expected);
    assert_eq!(
        NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1,
        (*expected.iter().max().unwrap() as u64)
            .max(NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1)
            .max(NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1)
            .max(NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1)
    );
}
