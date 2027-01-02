//! Independent exact R2 factor pin/binding mapped role with unchanged direct lower roles.
use super::*;
#[test]
fn n7a2_r_exact_lu_repin_role() {
    let pay = size_of::<ContextInner>()
        + size_of::<MutexGuard<'static, LedgerState>>()
        + 2 * size_of::<JobEntry>()
        + size_of::<ResolvedResourcePolicyV1>()
        + size_of::<WorkPrepayReceiptV1>()
        + size_of::<E>();
    assert_eq!(PAY_ROLE, pay);
    let actual = size_of::<&JobBudgetV1>()
        + size_of::<&TrackedNativeCscLuFactorV1>()
        + size_of::<&AtomicBool>()
        + 2 * size_of::<Report>()
        + size_of::<&Report>()
        + size_of::<NativeCscLuFactorV1>()
        + size_of::<Result<NativeCscLuFactorV1, NativeCscLuErrorV1>>()
        + size_of::<R<PinnedU64V1>>()
        + size_of::<R<PinnedF64V1>>()
        + size_of::<SourceBindingError>()
        + size_of::<NativeCscLuCauseV1>()
        + pay
        + 2 * size_of::<PinEntry>()
        + 2 * size_of::<OwnerEntry>()
        + size_of::<NativeCscLuDescriptorV1>()
        + size_of::<[ResourceOwnerIdV1; 3]>()
        + size_of::<&[u64]>()
        + size_of::<&[f64]>();
    assert_eq!(NATIVE_CSC_LU_REPIN_ROLE_V1, actual);
    assert!(actual <= SHELL_BYTES as usize);
}
