//! Independent actual lower R2 phase roles and genuine repin mapper.
use super::*;
use std::mem::size_of as sz;
fn cleanup<const N: usize>() -> usize {
    let holder = sz::<RoleOp>()
        + [
            sz::<NativeBuffer<f64>>(),
            sz::<NativeBuffer<u64>>(),
            sz::<Arc<OwnerInner<f64>>>(),
            sz::<Arc<OwnerInner<u64>>>(),
        ]
        .into_iter()
        .max()
        .unwrap();
    let first = sz::<[Option<(Key, Key)>; N]>()
        + sz::<RoleRecord>()
        + sz::<ReservationEntry>()
        + sz::<RoleSpec>()
        + sz::<Option<RoleRecord>>()
        + 3 * sz::<u64>()
        + 2 * sz::<usize>()
        + sz::<u32>();
    let checked =
        sz::<[Option<(Key, Key)>; N]>() + 5 * sz::<u64>() + 2 * sz::<u32>() + sz::<Option<()>>();
    let release = sz::<std::array::IntoIter<Option<(Key, Key)>, N>>()
        + sz::<usize>()
        + sz::<Option<(Key, Key)>>();
    sz::<u16>() + [holder, first, checked, release].into_iter().max().unwrap()
}
#[test]
fn n7b1_r_exact_dense_lu_lower_roles() {
    let pay = sz::<ContextInner>()
        + sz::<MutexGuard<'static, LedgerState>>()
        + 2 * sz::<JobEntry>()
        + sz::<ResolvedResourcePolicyV1>()
        + sz::<E>();
    let map = sz::<Report>()
        + sz::<Cause>()
        + [
            sz::<LuErrorV1>(),
            sz::<StageFailure>(),
            sz::<RoleFailure>(),
            sz::<SourceBindingError>(),
        ]
        .into_iter()
        .max()
        .unwrap();
    assert_eq!((PAY, ERROR_MAP), (pay, map));
    let factor_base = sz::<&JobBudgetV1>()
        + sz::<&PinnedF64V1>()
        + sz::<&AtomicBool>()
        + sz::<u64>()
        + sz::<Report>()
        + sz::<Context>()
        + sz::<Affine>()
        + sz::<core::LuFactorQuoteV1>()
        + sz::<FactorDraft>()
        + sz::<Error>()
        + map;
    let solve_base = sz::<&JobBudgetV1>()
        + 2 * sz::<&PinnedF64V1>()
        + sz::<&NativeDenseLuFactorV1>()
        + sz::<&AtomicBool>()
        + sz::<u64>()
        + sz::<Report>()
        + sz::<Context>()
        + sz::<SolveInput>()
        + sz::<core::LuSolveQuoteV1>()
        + sz::<SolveDraft>()
        + sz::<Error>()
        + map;
    let f_entry = sz::<&[f64]>()
        + sz::<usize>()
        + sz::<&AtomicBool>()
        + [
            sz::<A<&[f64]>>(),
            sz::<A<Affine>>(),
            sz::<core::L<core::LuFactorQuoteV1>>(),
        ]
        .into_iter()
        .max()
        .unwrap();
    let f_admit = 2 * sz::<RoleRecord>()
        + 2 * sz::<ReservationEntry>()
        + 2 * sz::<OwnerEntry>()
        + 2 * sz::<PinEntry>()
        + sz::<StageFailure>()
        + sz::<RoleFailure>()
        + sz::<[u64; 2]>()
        + sz::<[Key; 2]>()
        + sz::<Result<(u64, u64), RoleFailure>>();
    let f_walk = sz::<core::PackedSeed>()
        + sz::<PackedMeta>()
        + sz::<crate::content_digest::StreamSha>()
        + 2 * sz::<Coords>()
        + sz::<[usize; 8]>()
        + sz::<[f64; 4]>()
        + sz::<LuFactorCountsV1>()
        + sz::<&Affine>()
        + sz::<&core::LuFactorQuoteV1>()
        + sz::<&mut Context>()
        + sz::<&mut &AtomicBool>()
        + sz::<&mut Vec<f64>>()
        + sz::<&mut Vec<u64>>()
        + sz::<core::L<core::PackedSeed>>().max(sz::<core::L<PackedMeta>>());
    let f_commit = sz::<NativeDenseLuDescriptorV1>()
        + sz::<NativeDenseLuFactorReceiptV1>()
        + sz::<u64>()
        + sz::<[PendingCommitMember; 2]>()
        + sz::<[CommitKeyRecord; 2]>()
        + sz::<OwnerInner<f64>>()
        + sz::<OwnerInner<u64>>()
        + sz::<A<(NativeDenseLuFactorV1, NativeDenseLuFactorReceiptV1)>>()
        + sz::<[Key; 2]>()
        + sz::<LuFactorCountsV1>()
        + sz::<PackedMeta>();
    let s_entry = 3 * sz::<&[f64]>()
        + sz::<&[u64]>()
        + sz::<Option<core::PackedRef>>()
        + sz::<[(ResourceOwnerIdV1, u64); 4]>()
        + sz::<&AtomicBool>()
        + [
            sz::<A<SolveInput>>(),
            sz::<A<Affine>>(),
            sz::<core::L<core::LuSolveQuoteV1>>(),
        ]
        .into_iter()
        .max()
        .unwrap();
    let s_admit = sz::<RoleRecord>()
        + sz::<ReservationEntry>()
        + sz::<OwnerEntry>()
        + sz::<PinEntry>()
        + sz::<StageFailure>()
        + sz::<RoleFailure>()
        + sz::<[u64; 1]>()
        + sz::<[Key; 1]>()
        + sz::<Result<(u64, u64), RoleFailure>>();
    let s_walk = 2 * sz::<Coords>()
        + sz::<[usize; 8]>()
        + sz::<[f64; 4]>()
        + sz::<&mut Vec<f64>>()
        + sz::<&core::PackedRef>()
        + sz::<&Affine>()
        + sz::<&core::LuSolveQuoteV1>()
        + sz::<&mut Context>()
        + sz::<&mut &AtomicBool>()
        + sz::<core::L<()>>()
        + sz::<LuSolveCountsV1>();
    let s_commit = sz::<NativeDenseLuSolveReceiptV1>()
        + sz::<u64>()
        + sz::<PendingCommitMember>()
        + sz::<CommitKeyRecord>()
        + sz::<OwnerInner<f64>>()
        + sz::<A<(PinnedF64V1, NativeDenseLuSolveReceiptV1)>>()
        + sz::<[Key; 1]>()
        + sz::<LuSolveCountsV1>()
        + sz::<std::slice::Chunks<'static, f64>>()
        + sz::<&[f64]>()
        + sz::<&f64>()
        + sz::<u64>();
    assert_eq!(
        [
            FACTOR_BASE,
            FACTOR_ENTRY_LOCAL,
            FACTOR_ADMIT_LOCAL,
            FACTOR_TRAVERSE_LOCAL,
            FACTOR_COMMIT_LOCAL
        ],
        [factor_base, f_entry, f_admit, f_walk, f_commit]
    );
    assert_eq!(
        [
            SOLVE_BASE,
            SOLVE_ENTRY_LOCAL,
            SOLVE_ADMIT_LOCAL,
            SOLVE_TRAVERSE_LOCAL,
            SOLVE_COMMIT_LOCAL
        ],
        [solve_base, s_entry, s_admit, s_walk, s_commit]
    );
    let factor = [
        factor_base + pay + sz::<OwnerEntry>() + sz::<PinEntry>() + f_entry,
        factor_base + pay + f_admit,
        factor_base + f_walk,
        factor_base + pay + f_commit.max(cleanup::<2>()),
    ];
    let solve = [
        solve_base + pay + 4 * sz::<OwnerEntry>() + 4 * sz::<PinEntry>() + s_entry,
        solve_base + pay + s_admit,
        solve_base + s_walk,
        solve_base + pay + s_commit.max(cleanup::<1>()),
    ];
    assert_eq!(cleanup_local::<2>(), cleanup::<2>());
    assert_eq!(cleanup_local::<1>(), cleanup::<1>());
    assert_eq!(NATIVE_DENSE_LU_FACTOR_METADATA_ROLES_V1, factor);
    assert_eq!(NATIVE_DENSE_LU_SOLVE_METADATA_ROLES_V1, solve);
    let repin = pay
        + sz::<&JobBudgetV1>()
        + sz::<&TrackedNativeDenseLuFactorV1>()
        + sz::<&AtomicBool>()
        + 2 * sz::<Report>()
        + sz::<Cause>()
        + sz::<NativeDenseLuFactorV1>()
        + sz::<A<NativeDenseLuFactorV1>>()
        + sz::<R<PinnedF64V1>>().max(sz::<R<PinnedU64V1>>())
        + 2 * sz::<OwnerEntry>()
        + 2 * sz::<PinEntry>()
        + sz::<NativeDenseLuDescriptorV1>()
        + sz::<SourceBindingError>()
        + sz::<&[f64]>()
        + sz::<&[u64]>()
        + sz::<Option<core::PackedRef>>()
        + sz::<Result<&[f64], SourceBindingError>>()
            .max(sz::<Result<&[u64], SourceBindingError>>());
    assert_eq!(NATIVE_DENSE_LU_REPIN_ROLE_V1, repin);
    assert!(
        factor
            .into_iter()
            .chain(solve)
            .chain([repin])
            .all(|x| x <= SHELL_BYTES as usize)
    );
}
