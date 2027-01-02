//! Exact independent direct COD role algebra, child cod.rs. No numeric owners
//! priced by metadata or unpriced virtual T; old shared QR roles preserved.
use super::*;
use std::mem::size_of as z;
fn hi(x: &[usize]) -> usize {
    *x.iter().max().unwrap()
}
#[test]
fn n7d3a_r_actual_cod_direct_phase_roles() {
    let bind_primary = PAY
        + 4 * z::<OwnerEntry>()
        + 4 * z::<PinEntry>()
        + 3 * z::<&[f64]>()
        + z::<&[u64]>()
        + z::<&JobBudgetV1>()
        + z::<&PinnedF64V1>()
        + z::<&NativeDenseQrRankedFactorV2>()
        + z::<&AtomicBool>()
        + z::<Report>()
        + ERROR_MAP
        + z::<NativeDenseQrDescriptorV1>()
        + z::<Option<core::PackedRef>>()
        + z::<Result<&[f64], SourceBindingError>>()
        + z::<Result<&[u64], SourceBindingError>>()
        + z::<A<usize>>()
        + z::<A<()>>();
    let fr = z::<Cell<CodViewCountsV1>>()
        + z::<&Cell<CodViewCountsV1>>()
        + z::<&NativeDenseQrRankedFactorV2>()
        + z::<&PinnedF64V1>();
    let fp = fr
        + z::<Context>()
        + z::<Report>()
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + z::<&NativeDenseQrDescriptorV1>()
        + z::<core::CodUpperTranspose>()
        + 3 * z::<usize>()
        + z::<u64>()
        + z::<core::R<core::QrFactorQuoteV1, u64>>()
        + core::QR_QUOTE_STATS_ROLE
        + hi(&[
            3 * z::<u64>() + z::<&Context>(),
            3 * z::<u64>() + z::<[u64; 3]>() + z::<&Context>(),
        ])
        + z::<Error>()
        + ERROR_MAP;
    let fs = fr
        + z::<core::CodUpperTranspose>()
        + z::<&NativeDenseQrDescriptorV1>()
        + z::<&core::CodUpperTranspose>();
    let view = hi(&[
        z::<CodViewCountsV1>()
            + z::<&Cell<CodViewCountsV1>>()
            + 2 * z::<usize>()
            + z::<Option<f64>>(),
        z::<[usize; 3]>() + z::<&[u8; 32]>() + z::<[u8; 8]>(),
    ]);
    let verify = 3 * z::<u128>()
        + z::<CodViewCountsV1>()
        + z::<&core::CodUpperTranspose>()
        + z::<&QrWideCountsV1>();
    type FI<'j> = A<(
        Option<NativeDenseQrFactorV1<'j>>,
        Option<NativeDenseQrFactorReceiptV1>,
    )>;
    type FO<'j> = CResult<(
        NativeDenseQrCodFactorV1<'j>,
        NativeDenseQrCodFactorReceiptV1,
    )>;
    let fj = fr
        + hi(&[
            z::<FI>()
                + z::<Option<NativeDenseQrFactorV1>>()
                + z::<Option<NativeDenseQrFactorReceiptV1>>()
                + z::<NativeDenseQrRankedDescriptorV2>()
                + 2 * z::<NativeDenseQrCodDescriptorV1>()
                + z::<&JobBudgetV1>()
                + z::<CodStamp>()
                + z::<CodViewCountsV1>()
                + z::<u64>()
                + z::<FO>(),
            z::<FI>() + z::<Error>() + z::<CodViewCountsV1>() + z::<NativeDenseQrCodErrorV1>(),
        ]);
    let zero = fr
        + z::<Context>()
        + z::<Report>()
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + z::<&NativeDenseQrDescriptorV1>()
        + z::<u64>()
        + z::<Error>()
        + hi(&[
            PAY + z::<u128>() + z::<Result<(), E>>() + ERROR_MAP,
            z::<Coords>() + z::<QrPhaseV1>() + z::<FI>() + ERROR_MAP,
        ]);
    assert_eq!(
        [
            COD_PRIMARY_BIND_ROLE,
            COD_FACTOR_OUTER_RETAIN,
            COD_FACTOR_ENTRY_ROLE,
            COD_FACTOR_SHARED_RETAIN,
            COD_FACTOR_VIEW_LOCAL,
            COD_FACTOR_VERIFY_LOCAL,
            COD_FACTOR_PROJECT_ROLE,
            COD_ZERO_ROLE
        ],
        [bind_primary, fr, fp, fs, view, verify, fj, zero]
    );
    let oldf = NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1;
    let f = [
        fr + bind_primary,
        fp,
        oldf[1] - z::<Affine>() + fs,
        oldf[2] - z::<Affine>() + fs + view.max(verify),
        oldf[3] - z::<Affine>() + fs,
        fj.max(zero),
    ];
    let sr = z::<CodSolveCountsV1>()
        + z::<&mut CodSolveCountsV1>()
        + z::<&NativeDenseQrCodFactorV1>()
        + z::<&NativeDenseQrRankedFactorV2>();
    let sb = sr + SOLVE_ENTRY_BASE + SOLVE_BIND_LOCAL + z::<Option<&QrRankDecisionV2>>();
    let secondary = PAY
        + 3 * z::<OwnerEntry>()
        + 3 * z::<PinEntry>()
        + 2 * z::<&[f64]>()
        + z::<&[u64]>()
        + z::<&JobBudgetV1>()
        + z::<&NativeDenseQrCodFactorV1>()
        + z::<&AtomicBool>()
        + z::<Report>()
        + ERROR_MAP
        + z::<NativeDenseQrDescriptorV1>()
        + z::<Option<core::PackedRef>>()
        + z::<Result<&[u64], SourceBindingError>>()
        + z::<Result<&[f64], SourceBindingError>>()
        + z::<A<Option<core::PackedRef>>>();
    let auth = z::<NativeDenseQrCodDescriptorV1>()
        + z::<NativeDenseQrDescriptorV1>()
        + z::<NativeDenseQrRankedDescriptorV2>()
        + z::<&CodStamp>()
        + z::<&NativeDenseQrCodDescriptorV1>()
        + z::<Report>()
        + z::<
            std::iter::Zip<
                std::array::IntoIter<ResourceOwnerIdV1, 3>,
                std::array::IntoIter<u64, 3>,
            >,
        >()
        + z::<u128>()
        + z::<Error>();
    let se = sr
        + z::<SolveInput>()
        + z::<Context>()
        + z::<Report>()
        + z::<Option<core::PackedRef>>()
        + z::<&PinnedF64V1>()
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + hi(&[core::COD_SOLVE_QUOTE_ROLE, secondary, auth]);
    let ss = sr
        + z::<Option<u64>>()
        + z::<Option<core::PackedRef>>()
        + z::<u64>()
        + z::<&core::CodSolveQuoteV1>()
        + z::<&Option<core::PackedRef>>()
        + z::<&mut CodSolveCountsV1>()
        + 2 * z::<&u64>();
    let st = hi(&[
        z::<&core::PackedRef>()
            + z::<Option<&core::PackedRef>>()
            + z::<&mut [f64]>()
            + z::<usize>()
            + z::<&mut CodSolveCountsV1>(),
        5 * z::<Option<u64>>() + z::<&CodSolveCountsV1>(),
    ]);
    type SO<'j> = CResult<(NativeDenseQrResultV1<'j>, NativeDenseQrCodSolveReceiptV1)>;
    let sj = sr
        + hi(&[
            z::<SReturn>()
                + z::<NativeDenseQrResultV1>()
                + z::<NativeDenseQrSolveReceiptV1>()
                + z::<NativeDenseQrCodDescriptorV1>()
                + z::<SO>(),
            z::<SReturn>()
                + z::<Error>()
                + z::<CodSolveCountsV1>()
                + z::<NativeDenseQrCodErrorV1>(),
        ]);
    assert_eq!(
        [
            COD_SOLVE_OUTER_RETAIN,
            COD_SOLVE_BIND_ROLE,
            COD_SOLVE_SECONDARY_BIND_LOCAL,
            COD_SOLVE_AUTH_LOCAL,
            COD_SOLVE_QUOTE_ENTRY,
            COD_SOLVE_SHARED_RETAIN,
            COD_SOLVE_TRAVERSE_LOCAL,
            COD_SOLVE_PROJECT_ROLE
        ],
        [sr, sb, secondary, auth, se, ss, st, sj]
    );
    let olds = NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1;
    let s = [
        sb,
        se,
        olds[1] - z::<core::QrSolveQuoteV1>() + z::<core::CodSolveQuoteV1>() + ss,
        olds[2] - z::<core::QrSolveQuoteV1>() + z::<core::CodSolveQuoteV1>() + ss + st,
        olds[3] + ss,
        sj,
    ];
    let rr = z::<&TrackedNativeDenseQrCodFactorV1>()
        + z::<&NativeDenseQrRankedFactorV2>()
        + z::<&PinnedF64V1>()
        + z::<NativeDenseQrCodDescriptorV1>();
    let rj = rr
        + hi(&[
            z::<A<NativeDenseQrFactorV1>>()
                + z::<Option<NativeDenseQrFactorV1>>()
                + z::<CodStamp>()
                + z::<CResult<NativeDenseQrCodFactorV1>>(),
            z::<A<NativeDenseQrFactorV1>>() + z::<Error>() + z::<NativeDenseQrCodErrorV1>(),
        ]);
    assert_eq!([COD_REPIN_RETAIN, COD_REPIN_PROJECT_ROLE], [rr, rj]);
    let r = hi(&[rr + bind_primary, rr + FACTOR_REPIN_ROLE, rj]);
    assert_eq!(NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1, f);
    assert_eq!(NATIVE_DENSE_QR_COD_SOLVE_METADATA_ROLES_V1, s);
    assert_eq!(NATIVE_DENSE_QR_COD_REPIN_METADATA_ROLE_V1, r);
    assert!(
        f.into_iter()
            .chain(s)
            .chain([r])
            .all(|x| x <= SHELL_BYTES as usize)
    );
    assert_eq!(SHELL_BYTES, 8192);
}
