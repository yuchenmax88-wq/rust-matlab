//! Actual capped direct COD phase metadata, child cod.rs. Old direct roles unchanged.
use super::*;
#[test]
fn n7d3b_r_actual_cap_metadata_and_old_zst_policy() {
    use std::mem::size_of as z;
    assert_eq!(z::<()>(), 0);
    let cap_validate = COD_FACTOR_OUTER_RETAIN
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + 5 * z::<u64>()
        + z::<&NativeDenseQrDescriptorV1>()
        + 2 * z::<Report>()
        + z::<A<()>>()
        + ERROR_MAP;
    assert_eq!(COD_CAP_VALIDATE_ROLE, cap_validate);
    let old = NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1;
    let expected = [
        (old[0] + z::<u64>()).max(cap_validate),
        old[1],
        old[2],
        old[3],
        old[4],
        old[5],
    ];
    assert_eq!(
        NATIVE_DENSE_QR_COD_CAPPED_FACTOR_METADATA_ROLES_V1,
        expected
    );
    assert!(
        expected
            .into_iter()
            .chain(old)
            .all(|v| v <= SHELL_BYTES as usize)
    );
}
