//! Independently reconstruct concrete wide Cholesky role phases from owners,
//! grouped quote, actual dot/hash loops, active guards, commit and repin.
use super::*;
use std::mem::size_of as sz;
fn hi(xs: &[usize]) -> usize {
    *xs.iter().max().unwrap()
}
#[test]
fn n7c1_r_exact_dense_chol_lower_roles() {
    let pay = sz::<ContextInner>()
        + sz::<MutexGuard<'static, LedgerState>>()
        + 2 * sz::<JobEntry>()
        + sz::<ResolvedResourcePolicyV1>()
        + sz::<E>();
    let map = sz::<Report>()
        + sz::<Cause>()
        + hi(&[
            sz::<CholWideErrorV1>(),
            sz::<StageFailure>(),
            sz::<RoleFailure>(),
            sz::<SourceBindingError>(),
        ]);
    let shared = sz::<&JobBudgetV1>()
        + sz::<&AtomicBool>()
        + sz::<u64>()
        + sz::<Report>()
        + sz::<Context>()
        + sz::<Error>()
        + map;
    let fbase = shared
        + sz::<&PinnedF64V1>()
        + sz::<Affine>()
        + sz::<core::CholFactorQuoteV1>()
        + sz::<FactorDraft>();
    let sbase = shared
        + 2 * sz::<&PinnedF64V1>()
        + sz::<&NativeDenseCholFactorV1>()
        + sz::<SolveInput>()
        + sz::<core::CholSolveQuoteV1>()
        + sz::<SolveDraft>();
    let bind = sz::<&AtomicBool>()
        + sz::<Result<&[f64], SourceBindingError>>()
        + sz::<Result<usize, Error>>();
    let fentry = bind
        + sz::<&[f64]>()
        + sz::<usize>()
        + hi(&[
            sz::<Result<&[f64], Error>>(),
            sz::<Result<Affine, Error>>(),
            sz::<Result<core::CholFactorQuoteV1, CholWideErrorV1>>() + core::CHOL_QUOTE_STATS_ROLE,
        ]);
    let sentry = bind
        + 3 * sz::<&[f64]>()
        + sz::<Option<core::PackedRef>>()
        + sz::<[(ResourceOwnerIdV1, u64); 3]>()
        + hi(&[
            sz::<Result<SolveInput, Error>>(),
            sz::<Result<Affine, Error>>(),
            sz::<Result<core::CholSolveQuoteV1, CholWideErrorV1>>() + core::CHOL_QUOTE_STATS_ROLE,
        ]);
    let admit = sz::<RoleRecord>()
        + sz::<ReservationEntry>()
        + sz::<OwnerEntry>()
        + sz::<PinEntry>()
        + sz::<StageFailure>()
        + sz::<RoleFailure>()
        + sz::<[u64; 1]>()
        + sz::<[Key; 1]>()
        + sz::<Result<(u64, u64), RoleFailure>>();
    let dot = 10 * sz::<usize>() + 8 * sz::<f64>() + sz::<Result<f64, CholWideErrorV1>>();
    let hash = sz::<crate::content_digest::StreamSha>()
        + sz::<[u8; 32]>()
        + 4 * sz::<usize>()
        + 2 * sz::<f64>()
        + sz::<&[f64]>()
        + sz::<std::iter::Enumerate<std::slice::Chunks<'static, f64>>>()
        + sz::<&[u8]>()
        + sz::<[u8; 8]>();
    let traverse = 2 * sz::<Coords>()
        + sz::<CholWideCountsV1>()
        + sz::<&Affine>()
        + sz::<&mut Context>()
        + sz::<&mut &AtomicBool>()
        + sz::<&mut Vec<f64>>();
    let ftraverse = traverse
        + sz::<core::PackedSeed>()
        + sz::<PackedMeta>()
        + sz::<[u8; 32]>()
        + dot.max(hash)
        + sz::<&core::CholFactorQuoteV1>()
        + hi(&[
            sz::<Result<core::PackedSeed, CholWideErrorV1>>(),
            sz::<Result<PackedMeta, CholWideErrorV1>>(),
        ]);
    let straverse = traverse
        + 10 * sz::<usize>()
        + 5 * sz::<f64>()
        + sz::<&mut [f64]>()
        + sz::<Result<f64, CholWideErrorV1>>()
        + sz::<&core::PackedRef>()
        + sz::<&core::CholSolveQuoteV1>()
        + sz::<Result<(), CholWideErrorV1>>();
    let commit = sz::<u64>()
        + sz::<[PendingCommitMember; 1]>()
        + sz::<[CommitKeyRecord; 1]>()
        + sz::<OwnerInner<f64>>()
        + sz::<[Key; 1]>()
        + sz::<CholWideCountsV1>()
        + sz::<&mut OwnerInner<f64>>()
        + sz::<R<[Key; 1]>>();
    let fcommit = commit
        + sz::<NativeDenseCholDescriptorV1>()
        + sz::<NativeDenseCholFactorReceiptV1>()
        + sz::<Result<(NativeDenseCholFactorV1, NativeDenseCholFactorReceiptV1), Error>>()
        + sz::<(PackedMeta, &PinnedF64V1)>();
    let scommit = commit
        + sz::<NativeDenseCholSolveReceiptV1>()
        + sz::<Result<(PinnedF64V1, NativeDenseCholSolveReceiptV1), Error>>()
        + sz::<std::slice::Chunks<'static, f64>>()
        + sz::<&[f64]>()
        + sz::<&f64>()
        + sz::<u64>()
        + sz::<(&SolveInput, &PinnedF64V1, u64)>();
    let holder = sz::<RoleOp>() + sz::<NativeBuffer<f64>>().max(sz::<Arc<OwnerInner<f64>>>());
    let keys = sz::<[Option<(Key, Key)>; 1]>();
    let inspect = keys
        + sz::<RoleRecord>()
        + sz::<ReservationEntry>()
        + sz::<RoleSpec>()
        + sz::<Option<RoleRecord>>()
        + sz::<&OwnerEntry>()
        + sz::<&PinEntry>()
        + sz::<&LedgerState>()
        + sz::<&PhaseReservation<1>>()
        + 3 * sz::<u64>()
        + 2 * sz::<usize>()
        + sz::<u32>();
    let checked = keys + 5 * sz::<u64>() + 2 * sz::<u32>() + sz::<Option<()>>();
    let release = sz::<std::array::IntoIter<Option<(Key, Key)>, 1>>()
        + sz::<usize>()
        + sz::<Option<(Key, Key)>>();
    let cleanup = sz::<u16>() + hi(&[holder, inspect, checked, release]);
    let factor = [
        fbase + pay + sz::<OwnerEntry>() + sz::<PinEntry>() + fentry,
        fbase + pay + admit,
        fbase + ftraverse,
        fbase + pay + fcommit.max(cleanup),
    ];
    let solve = [
        sbase + pay + 3 * (sz::<OwnerEntry>() + sz::<PinEntry>()) + sentry,
        sbase + pay + admit,
        sbase + straverse,
        sbase + pay + scommit.max(cleanup),
    ];
    let repin = pay
        + sz::<&JobBudgetV1>()
        + sz::<&TrackedNativeDenseCholFactorV1>()
        + sz::<&AtomicBool>()
        + 2 * sz::<Report>()
        + sz::<Cause>()
        + sz::<NativeDenseCholFactorV1>()
        + sz::<Result<NativeDenseCholFactorV1, Error>>()
        + sz::<R<PinnedF64V1>>()
        + sz::<OwnerEntry>()
        + sz::<PinEntry>()
        + sz::<NativeDenseCholDescriptorV1>()
        + sz::<SourceBindingError>()
        + sz::<&[f64]>()
        + sz::<Option<core::PackedRef>>()
        + sz::<Result<&[f64], SourceBindingError>>();
    assert_eq!(NATIVE_DENSE_CHOL_FACTOR_METADATA_ROLES_V1, factor);
    assert_eq!(NATIVE_DENSE_CHOL_SOLVE_METADATA_ROLES_V1, solve);
    assert_eq!(NATIVE_DENSE_CHOL_REPIN_ROLE_V1, repin);
    assert!(
        factor
            .into_iter()
            .chain(solve)
            .chain([repin])
            .all(|n| n <= SHELL_BYTES as usize)
    );
}
