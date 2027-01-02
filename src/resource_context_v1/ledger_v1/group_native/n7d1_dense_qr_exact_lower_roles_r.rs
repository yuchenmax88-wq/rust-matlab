//! Independent actual QR role envelope: distinct physical factor/solve
//! reservations, successful two-output commit, scratch and two adoptions.
use super::*;
use std::mem::size_of as z;
fn hi(xs: &[usize]) -> usize {
    *xs.iter().max().unwrap()
}
fn cleanup() -> usize {
    let holder = z::<RoleOp>()
        + hi(&[
            z::<NativeBuffer<f64>>(),
            z::<NativeBuffer<u64>>(),
            z::<Arc<OwnerInner<f64>>>(),
            z::<Arc<OwnerInner<u64>>>(),
        ]);
    let keys = z::<[Option<(Key, Key)>; 3]>();
    let inspect = keys
        + z::<RoleRecord>()
        + z::<ReservationEntry>()
        + z::<RoleSpec>()
        + z::<Option<RoleRecord>>()
        + z::<&OwnerEntry>()
        + z::<&PinEntry>()
        + z::<&LedgerState>()
        + z::<&PhaseReservation<3>>()
        + 3 * z::<u64>()
        + 2 * z::<usize>()
        + z::<u32>();
    let aggregate = keys + 5 * z::<u64>() + 2 * z::<u32>() + z::<Option<()>>();
    let retire = z::<std::array::IntoIter<Option<(Key, Key)>, 3>>()
        + z::<usize>()
        + z::<Option<(Key, Key)>>();
    z::<u16>() + hi(&[holder, inspect, aggregate, retire])
}
#[test]
fn n7d1_r_actual_qr_lower_role_phases() {
    let pay = z::<ContextInner>()
        + z::<MutexGuard<'static, LedgerState>>()
        + 2 * z::<JobEntry>()
        + z::<ResolvedResourcePolicyV1>()
        + z::<E>();
    let map = z::<Report>()
        + z::<Cause>()
        + hi(&[
            z::<QrWideErrorV1>(),
            z::<StageFailure>(),
            z::<RoleFailure>(),
            z::<SourceBindingError>(),
        ]);
    let base =
        z::<&JobBudgetV1>() + z::<&AtomicBool>() + z::<Report>() + z::<Context>() + z::<Error>();
    let fb = base
        + z::<&PinnedF64V1>()
        + 2 * z::<u64>()
        + z::<Affine>()
        + z::<core::QrFactorQuoteV1>()
        + z::<FactorDraft>();
    let sb = base
        + 2 * z::<&PinnedF64V1>()
        + z::<&NativeDenseQrFactorV1>()
        + z::<u64>()
        + z::<SolveInput>()
        + z::<core::QrSolveQuoteV1>()
        + z::<SolveDraft>();
    let bind = z::<&AtomicBool>() + z::<Result<&[f64], SourceBindingError>>() + z::<A<usize>>();
    let fe = bind
        + z::<&[f64]>()
        + z::<usize>()
        + hi(&[
            z::<A<&[f64]>>(),
            z::<A<Affine>>(),
            z::<Result<core::QrFactorQuoteV1, QrWideErrorV1>>() + core::QR_QUOTE_STATS_ROLE,
        ]);
    let se_bind = pay
        + 5 * (z::<OwnerEntry>() + z::<PinEntry>())
        + bind
        + 4 * z::<&[f64]>()
        + z::<&[u64]>()
        + z::<NativeDenseQrDescriptorV1>()
        + z::<u128>()
        + z::<std::iter::Enumerate<std::slice::Iter<'static, (ResourceOwnerIdV1, u64)>>>()
        + z::<Result<&[u64], SourceBindingError>>()
        + z::<Option<core::PackedRef>>()
        + z::<[(ResourceOwnerIdV1, u64); 5]>()
        + hi(&[z::<A<SolveInput>>(), z::<A<Affine>>()]);
    let se_price = z::<SolveInput>()
        + z::<[u64; 3]>()
        + z::<[u64; 2]>()
        + z::<bool>()
        + z::<Result<core::QrSolveQuoteV1, QrWideErrorV1>>()
        + core::QR_QUOTE_STATS_ROLE;
    let se_base = base + 2 * z::<&PinnedF64V1>() + z::<&NativeDenseQrFactorV1>() + z::<u64>() + map;
    let admit = 3 * z::<RoleRecord>()
        + 3 * z::<ReservationEntry>()
        + z::<StageFailure>()
        + z::<RoleFailure>()
        + z::<[u64; 3]>()
        + z::<[Key; 3]>()
        + z::<Result<(u64, u64), RoleFailure>>();
    let fa = admit + 3 * (z::<OwnerEntry>() + z::<PinEntry>());
    let sa = admit + 2 * (z::<OwnerEntry>() + z::<PinEntry>());
    let traverse = 2 * z::<Coords>()
        + z::<QrWideCountsV1>()
        + z::<&Affine>()
        + z::<&mut Context>()
        + z::<&mut &AtomicBool>()
        + 2 * z::<&mut Vec<f64>>();
    let hash = z::<crate::content_digest::StreamSha>()
        + z::<[u8; 32]>()
        + 4 * z::<usize>()
        + 2 * z::<f64>()
        + z::<&[f64]>()
        + z::<std::iter::Enumerate<std::slice::Chunks<'static, f64>>>()
        + z::<&[u8]>()
        + z::<[u8; 8]>();
    let ft = traverse
        + z::<core::PackedSeed>()
        + z::<PackedMeta>()
        + z::<[u8; 32]>()
        + hi(&[
            core::QR_TRAVERSE_NESTED_ROLE + 10 * z::<usize>() + 8 * z::<f64>(),
            hash,
        ])
        + z::<&core::QrFactorQuoteV1>()
        + z::<&mut Vec<u64>>()
        + hi(&[
            z::<Result<core::PackedSeed, QrWideErrorV1>>(),
            z::<Result<PackedMeta, QrWideErrorV1>>(),
        ]);
    let st = traverse
        + core::QR_TRAVERSE_NESTED_ROLE
        + 10 * z::<usize>()
        + 5 * z::<f64>()
        + z::<&mut [f64]>()
        + z::<&mut Vec<f64>>()
        + z::<&core::PackedRef>()
        + z::<&core::QrSolveQuoteV1>()
        + z::<Result<(), QrWideErrorV1>>();
    let commit = z::<u64>() + z::<QrWideCountsV1>();
    let fc = commit
        + z::<NativeDenseQrDescriptorV1>()
        + z::<NativeDenseQrFactorReceiptV1>()
        + z::<[PendingCommitMember; 3]>()
        + z::<[CommitKeyRecord; 3]>()
        + 2 * z::<OwnerInner<f64>>()
        + z::<OwnerInner<u64>>()
        + z::<Result<(NativeDenseQrFactorV1, NativeDenseQrFactorReceiptV1), Error>>()
        + z::<[Key; 3]>()
        + z::<(PackedMeta, &PinnedF64V1)>()
        + 2 * z::<&mut OwnerInner<f64>>()
        + z::<&mut OwnerInner<u64>>()
        + z::<R<[Key; 3]>>();
    let sc = commit
        + z::<NativeDenseQrResultDescriptorV1>()
        + z::<NativeDenseQrSolveReceiptV1>()
        + z::<[PendingCommitMember; 2]>()
        + z::<[CommitKeyRecord; 2]>()
        + 2 * z::<OwnerInner<f64>>()
        + z::<Result<(NativeDenseQrResultV1, NativeDenseQrSolveReceiptV1), Error>>()
        + z::<[Key; 2]>()
        + z::<(&SolveInput, &PinnedF64V1, u64)>()
        + 2 * z::<&mut OwnerInner<f64>>()
        + z::<R<[Key; 2]>>();
    let adopt = z::<&mut Context>()
        + z::<&PhaseReservation<3>>()
        + z::<&mut Option<NativeBuffer<f64>>>()
        + z::<&mut Option<Arc<OwnerInner<f64>>>>()
        + z::<Role>()
        + z::<Report>()
        + z::<A<()>>()
        + 2 * z::<QrPhaseV1>()
        + z::<&AtomicBool>()
        + z::<std::slice::Chunks<'static, f64>>()
        + z::<&[f64]>()
        + z::<&f64>()
        + z::<u64>()
        + z::<Coords>();
    let release = z::<&mut PhaseReservation<3>>()
        + z::<RoleOp>()
        + z::<&mut Option<NativeBuffer<f64>>>()
        + z::<Option<u64>>()
        + z::<&AtomicBool>()
        + z::<Result<(), RoleFailure>>()
        + cleanup();
    assert_eq!(
        (SOLVE_ENTRY_BASE, SOLVE_BIND_LOCAL, SOLVE_PRICE_LOCAL),
        (se_base, se_bind, se_price)
    );
    let f = [
        fb + pay + z::<OwnerEntry>() + z::<PinEntry>() + fe + map,
        fb + pay + fa + map,
        fb + ft + map,
        fb - z::<core::QrFactorQuoteV1>() + pay + fc.max(cleanup() + map),
    ];
    let s = [
        se_base + se_bind.max(se_price),
        sb + pay + sa + map,
        sb + st + map,
        sb - z::<core::QrSolveQuoteV1>()
            + pay
            + hi(&[sc, adopt + map, release + map, cleanup() + map]),
    ];
    let rep = pay
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + 2 * z::<Report>()
        + z::<Cause>()
        + 2 * z::<R<PinnedF64V1>>()
        + 2 * z::<OwnerEntry>()
        + 2 * z::<PinEntry>()
        + z::<SourceBindingError>()
        + 2 * z::<&[f64]>();
    let fp = rep
        + z::<&TrackedNativeDenseQrFactorV1>()
        + z::<NativeDenseQrFactorV1>()
        + z::<A<NativeDenseQrFactorV1>>()
        + z::<R<PinnedU64V1>>()
        + z::<OwnerEntry>()
        + z::<PinEntry>()
        + z::<NativeDenseQrDescriptorV1>()
        + z::<&[u64]>()
        + z::<Option<core::PackedRef>>()
        + hi(&[
            z::<Result<&[f64], SourceBindingError>>(),
            z::<Result<&[u64], SourceBindingError>>(),
        ]);
    let rp = rep
        + z::<&TrackedNativeDenseQrResultV1>()
        + z::<NativeDenseQrResultV1>()
        + z::<A<NativeDenseQrResultV1>>()
        + z::<NativeDenseQrResultDescriptorV1>()
        + z::<Result<&[f64], SourceBindingError>>()
        + 2 * z::<A<usize>>();
    assert_eq!(NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1, f);
    assert_eq!(NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1, s);
    assert_eq!((FACTOR_REPIN_ROLE, RESULT_REPIN_ROLE), (fp, rp));
    assert_eq!(NATIVE_DENSE_QR_REPIN_ROLE_V1, fp.max(rp));
    assert!(
        f.into_iter()
            .chain(s)
            .chain([fp, rp])
            .all(|x| x <= SHELL_BYTES as usize)
    );
}
