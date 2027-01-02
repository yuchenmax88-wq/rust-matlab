//! Actual group ingress disjoint local role reconstruction.
//! Child group_native/context_complex_file.rs.
use super::*;
#[test]
fn n7e1_r_exact_complex_file_group_role() {
    let base = size_of::<Draft<'static>>()
        + size_of::<&JobBudgetV1>()
        + size_of::<&mut File>()
        + size_of::<&AtomicBool>()
        + 4 * size_of::<u64>()
        + size_of::<[u64; 2]>()
        + size_of::<Result<[PinnedF64V1<'static>; 2], FileF64Error>>();
    let decode = size_of::<FileWordsInitializer<'static, f64, true, true>>()
        + size_of::<[u8; 2048]>()
        + size_of::<&mut Vec<f64>>()
        + size_of::<[u64; 8]>()
        + 4 * size_of::<usize>()
        + 2 * size_of::<FileF64Error>()
        + size_of::<Result<usize, std::io::Error>>();
    let group = size_of::<RoleOp>()
        + 2 * size_of::<RoleRecord>()
        + 2 * size_of::<ReservationEntry>()
        + 2 * size_of::<OwnerEntry>()
        + 2 * size_of::<PinEntry>()
        + size_of::<StageFailure>()
        + size_of::<RoleFailure>()
        + 2 * size_of::<[Key; 2]>()
        + size_of::<[PendingCommitMember<'static>; 2]>()
        + size_of::<[CommitKeyRecord; 2]>()
        + 2 * size_of::<&mut OwnerInner<f64>>()
        + size_of::<[Option<(Key, Key)>; 2]>()
        + size_of::<[usize; 2]>()
        + 2 * size_of::<[u64; 2]>()
        + size_of::<Result<[Key; 2], E>>()
        + size_of::<Result<(u64, u64), RoleFailure>>()
        + 2 * size_of::<Option<&mut OwnerInner<f64>>>()
        + size_of::<u128>()
        + size_of::<&LedgerState>();
    assert_eq!([BASE, DECODE, GROUP], [base, decode, group]);
    assert_eq!(
        COMPLEX_FILE_METADATA_ROLE,
        base + F64_NATIVE_ROLE_BYTES_V1 + decode.max(group)
    );
    assert!(COMPLEX_FILE_METADATA_ROLE <= SHELL_BYTES as usize);
    assert_eq!(
        size_of::<FileWordsInitializer<'static, f64, false, true>>(),
        size_of::<FileWordsInitializer<'static, f64, true, true>>()
    );
}
