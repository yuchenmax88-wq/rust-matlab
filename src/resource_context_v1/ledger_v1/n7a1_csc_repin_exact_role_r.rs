//! Independent actual sealed repin role; old validation and SpMV roles intact.
use super::*;
#[test]
fn n7a1_r_exact_repin_role() {
    let actual = size_of::<PinnedCanonicalCscV1>()
        + size_of::<CanonicalCscViewV1>()
        + size_of::<NativeCscDescriptorV1>()
        + size_of::<&TrackedCanonicalCscV1>()
        + size_of::<&JobBudgetV1>()
        + size_of::<&AtomicBool>()
        + size_of::<ContextInner>()
        + size_of::<MutexGuard<'static, LedgerState>>()
        + 2 * size_of::<JobEntry>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>()
        + 2 * size_of::<E>()
        + 2 * size_of::<CscErrorV1>()
        + size_of::<SourceBindingError>()
        + size_of::<[ResourceOwnerIdV1; 3]>()
        + size_of::<[u64; 3]>()
        + 2 * size_of::<&[u64]>()
        + size_of::<&[f64]>()
        + size_of::<R<PinnedU64V1>>()
        + size_of::<R<PinnedF64V1>>();
    assert_eq!(NATIVE_CSC_REPIN_ROLE, actual);
    assert!(actual <= SHELL_BYTES as usize);
}
