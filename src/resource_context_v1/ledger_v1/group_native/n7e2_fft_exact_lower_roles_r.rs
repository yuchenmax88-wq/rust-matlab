//! Actual lower bind/admission/traversal/return role proof. Child context_fft.rs.
use super::*;
#[test]
fn n7e2_r_exact_native_fft_metadata_roles() {
    let base = size_of::<Draft<'static, true>>()
        + size_of::<Meter<'static, 'static>>()
        + size_of::<Input<'static>>()
        + size_of::<NativeFftQuoteV1>()
        + size_of::<FResult<Output<'static>>>()
        + size_of::<&PinnedF64V1>()
        + size_of::<Option<&PinnedF64V1>>()
        + size_of::<&AtomicBool>()
        + size_of::<[u64; 2]>();
    let bind = 2 * size_of::<OwnerEntry>()
        + 2 * size_of::<PinEntry>()
        + size_of::<&mut LedgerState>()
        + size_of::<Result<&[f64], SourceBindingError>>()
        + size_of::<FResult<Input<'static>>>()
        + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
        + size_of::<&Meter>()
        + size_of::<&mut std::sync::MutexGuard<'static, LedgerState>>()
        + size_of::<Option<FResult<&[f64]>>>()
        + size_of::<FResult<Option<&[f64]>>>();
    let group = size_of::<RoleOp>()
        + 2 * size_of::<RoleRecord>()
        + 2 * size_of::<ReservationEntry>()
        + 2 * size_of::<OwnerEntry>()
        + 2 * size_of::<PinEntry>()
        + size_of::<StageFailure>()
        + size_of::<RoleFailure>()
        + size_of::<[PendingCommitMember<'static>; 2]>()
        + size_of::<[CommitKeyRecord; 2]>()
        + size_of::<[Option<(Key, Key)>; 2]>()
        + 2 * size_of::<[Key; 2]>()
        + size_of::<Result<[Key; 2], E>>()
        + 2 * size_of::<&mut OwnerInner<f64>>()
        + size_of::<R<[PinnedF64V1; 2]>>()
        + size_of::<Result<[u64; 2], (usize, RoleFailure)>>()
        + size_of::<Result<(), (usize, RoleFailure)>>()
        + size_of::<Result<(), StageFailure>>()
        + size_of::<&mut Draft<'static, true>>()
        + size_of::<[usize; 2]>()
        + size_of::<[u64; 2]>()
        + 2 * size_of::<Option<&mut OwnerInner<f64>>>()
        + size_of::<&Meter>()
        + size_of::<[PinnedF64V1; 2]>();
    let numeric = 2 * size_of::<&mut Vec<f64>>()
        + 2 * size_of::<&mut [f64]>()
        + size_of::<&Input>()
        + size_of::<&mut Meter>()
        + 4 * size_of::<Site>()
        + size_of::<PhaseF>()
        + size_of::<FResult<f64>>()
        + size_of::<FResult<()>>()
        + size_of::<[u64; 16]>()
        + size_of::<[f64; 16]>()
        + 2 * size_of::<u128>()
        + size_of::<Result<(), E>>()
        + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
        + size_of::<std::array::IntoIter<&[f64], 2>>()
        + size_of::<[&[f64]; 2]>()
        + size_of::<std::ops::Range<u64>>()
        + size_of::<NativeFftErrorV1>();
    let ret = size_of::<[PinnedF64V1; 2]>()
        + size_of::<NativeFftReceiptV1>()
        + size_of::<[Option<ResourceOwnerIdV1>; 2]>()
        + size_of::<[Option<u64>; 2]>();
    assert_eq!(
        [BASE, BIND, GROUP, NUMERIC, RETURN],
        [base, bind, group, numeric, ret]
    );
    assert_eq!(
        NATIVE_FFT_METADATA_ROLE,
        base + F64_NATIVE_ROLE_BYTES_V1 + [bind, group, numeric, ret].into_iter().max().unwrap()
    );
    assert!(NATIVE_FFT_METADATA_ROLE <= SHELL_BYTES as usize);
    assert_eq!(
        size_of::<Draft<'static, true>>(),
        size_of::<Draft<'static, false>>()
    );
}
