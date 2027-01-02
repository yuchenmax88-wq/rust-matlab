//! Actual primary COD exclusive lane, phase-specific caller and writer metadata.
//! Child native_calc.rs. Old ranked and no-COD role assertions remain intact.
use super::*;
use std::{
    mem::{align_of as a, size_of as z},
    sync::atomic::AtomicUsize,
};
fn hi(x: &[usize]) -> usize {
    *x.iter().max().unwrap()
}
fn max_array<const N: usize>(x: [usize; N]) -> usize {
    hi(&x)
}
#[repr(C)]
struct ArcAllocation<T> {
    strong: AtomicUsize,
    weak: AtomicUsize,
    payload: T,
}
#[test]
fn n7d3b_r_actual_cod_primary_phase_roles() {
    type FC<'j> = Result<
        (
            NativeDenseQrCodFactorV1<'j>,
            NativeDenseQrCodFactorReceiptV1,
        ),
        NativeDenseQrCodErrorV1,
    >;
    type SC<'j> = Result<
        (NativeDenseQrResultV1<'j>, NativeDenseQrCodSolveReceiptV1),
        NativeDenseQrCodErrorV1,
    >;
    type FP<'j> = Result<NativeDenseQrRankedFactorV2<'j>, NativeDenseQrRankedErrorV2>;
    type CP<'j> = Result<NativeDenseQrCodFactorV1<'j>, NativeDenseQrCodErrorV1>;
    let cod_heap = z::<ArcAllocation<TrackedNativeDenseQrCodFactorV1>>();
    let error_heap = z::<ArcAllocation<DenseQrCodDiagnostic>>();
    assert_eq!(z::<DenseQrCodFactorMetadataRole>(), cod_heap);
    assert_eq!(z::<DenseQrCodDiagnosticMetadataRole>(), error_heap);
    let record = z::<&mut GemmAudit>()
        + z::<&mut Vec<DenseQrCodOperation>>()
        + z::<Option<&mut u16>>()
        + z::<Span>()
        + z::<R<()>>();
    let fb = DENSE_QR_EXEC_BASE
        + 2 * z::<&Value>()
        + z::<u64>()
        + z::<&Arc<TrackedNativeDenseQrRankedFactorV2>>()
        + z::<&TrackedNativeDenseQrRankedFactorV2>();
    let fr = fb + z::<FP>();
    let ft = fb + z::<NativeDenseQrRankedFactorV2>();
    let fl = ft + z::<&PinnedF64V1>() + z::<&NativeDenseQrRankedFactorV2>() + z::<FC>();
    let fp = ft
        + z::<NativeDenseQrCodFactorV1>()
        + z::<NativeDenseQrCodFactorReceiptV1>()
        + z::<NativeDenseQrCodDescriptorV1>()
        + z::<NativeDenseQrRankedDescriptorV2>()
        + z::<Option<NativeDenseQrDescriptorV1>>()
        + hi(&[
            z::<TrackedNativeDenseQrCodFactorV1>(),
            z::<DenseQrCodOperation>() + record,
        ]);
    assert_eq!(
        [
            DENSE_QR_COD_FACTOR_BASE,
            DENSE_QR_COD_FACTOR_REPIN_LOCAL,
            DENSE_QR_COD_FACTOR_RETAIN,
            DENSE_QR_COD_FACTOR_LOCAL,
            DENSE_QR_COD_FACTOR_PUBLISH_LOCAL
        ],
        [fb, fr, ft, fl, fp]
    );
    let sb = DENSE_QR_EXEC_BASE
        + 4 * z::<&Value>()
        + z::<u64>()
        + z::<&Arc<TrackedNativeDenseQrRankedFactorV2>>()
        + z::<&Arc<TrackedNativeDenseQrCodFactorV1>>()
        + z::<&TrackedNativeDenseQrRankedFactorV2>()
        + z::<&TrackedNativeDenseQrCodFactorV1>()
        + z::<&TrackedF64V1>();
    let sfr = sb + z::<FP>();
    let scr = sb
        + z::<NativeDenseQrRankedFactorV2>()
        + z::<&NativeDenseQrRankedFactorV2>()
        + z::<&PinnedF64V1>()
        + z::<CP>();
    let st = sb
        + z::<NativeDenseQrRankedFactorV2>()
        + z::<NativeDenseQrCodFactorV1>()
        + z::<NativeDenseQrCodDescriptorV1>()
        + z::<PinnedF64V1>();
    let sl = st
        + 2 * z::<&PinnedF64V1>()
        + z::<&NativeDenseQrRankedFactorV2>()
        + z::<&NativeDenseQrCodFactorV1>()
        + z::<SC>();
    let sp = st
        + z::<NativeDenseQrResultV1>()
        + z::<NativeDenseQrCodSolveReceiptV1>()
        + z::<NativeDenseQrRankedDescriptorV2>()
        + hi(&[
            DENSE_QR_RANKED_RESULT_CHECK_LOCAL,
            z::<TrackedNativeDenseQrResultV1>(),
            z::<DenseQrCodOperation>() + record,
        ]);
    assert_eq!(
        [
            DENSE_QR_COD_SOLVE_BASE,
            DENSE_QR_COD_SOLVE_F_REPIN_LOCAL,
            DENSE_QR_COD_SOLVE_C_REPIN_LOCAL,
            DENSE_QR_COD_SOLVE_RETAIN,
            DENSE_QR_COD_SOLVE_LOCAL,
            DENSE_QR_COD_SOLVE_PUBLISH_LOCAL
        ],
        [sb, sfr, scr, st, sl, sp]
    );
    let error = z::<NativeDenseQrCodErrorV1>()
        + z::<DenseQrCodDiagnostic>()
        + error_heap
        + z::<DenseQrAttempt>()
        + z::<u64>()
        + z::<CalcDiagnostic>()
        + z::<Failure>()
        + z::<&mut NativeExecution>()
        + z::<Span>()
        + z::<usize>();
    let pin = error
        + z::<ResourceLedgerErrorV1>()
        + z::<NativeDenseQrCauseV1>()
        + z::<NativeDenseQrCodStageV1>()
        + z::<&mut NativeExecution>()
        + z::<Span>()
        + z::<usize>()
        + z::<u64>()
        + z::<Failure>();
    let primary_error = z::<NativeDenseQrRankedErrorV2>()
        + 2 * z::<DenseQrAttempt>()
        + z::<DenseQrCodDiagnostic>()
        + error_heap
        + z::<CalcDiagnostic>()
        + z::<Failure>()
        + 2 * z::<&mut NativeExecution>()
        + 2 * z::<Span>()
        + 2 * z::<usize>()
        + z::<ResourceLedgerErrorV1>()
        + z::<NativeDenseQrCauseV1>();
    assert_eq!(
        [
            DENSE_QR_COD_ERROR_LOCAL,
            DENSE_QR_COD_PIN_ERROR_LOCAL,
            DENSE_QR_COD_PRIMARY_ERROR_LOCAL,
            DENSE_QR_COD_RECORD_LOCAL
        ],
        [error, pin, primary_error, record]
    );
    let present = z::<GemmAudit>()
        + 2 * z::<Option<DenseQrPresentation>>()
        + z::<DenseQrPresentation>()
        + z::<&DenseAudit>()
        + z::<&Vec<DenseQrCodOperation>>()
        + z::<&DenseQrCodOperation>()
        + z::<std::iter::Enumerate<std::slice::Iter<'static, DenseQrCodOperation>>>()
        + 3 * z::<usize>()
        + z::<&mut public_api::BoundedJson>()
        + z::<&NativeDenseQrCodDescriptorV1>()
        + hi(&[
            z::<&NativeDenseQrCodFactorReceiptV1>()
                + z::<&NativeDenseQrFactorReceiptV1>()
                + z::<&crate::matrix::qr_v1::CodViewCountsV1>(),
            z::<&NativeDenseQrCodSolveReceiptV1>()
                + z::<&NativeDenseQrSolveReceiptV1>()
                + z::<&crate::matrix::qr_v1::CodSolveCountsV1>(),
        ])
        + z::<&NativeDenseQrDescriptorV1>()
        + z::<&crate::matrix::qr_v1::QrWideCountsV1>()
        + z::<Option<&crate::matrix::qr_v1::QrRankDecisionV2>>()
        + z::<Option<u64>>()
        + z::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
        + hi(&[
            z::<&[u8; 32]>() + z::<std::slice::Iter<'static, u8>>(),
            z::<&[u64]>() + z::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>(),
        ]);
    assert_eq!(DENSE_QR_COD_PRESENT_LOCAL, present);
    let primary = DENSE_QR_EXEC_BASE
        + z::<&Value>()
        + z::<NativeDenseQrRankedFactorV2>()
        + z::<NativeDenseQrRankedFactorReceiptV2>()
        + z::<
            Result<
                (
                    NativeDenseQrRankedFactorV2,
                    NativeDenseQrRankedFactorReceiptV2,
                ),
                NativeDenseQrRankedErrorV2,
            >,
        >()
        + z::<NativeDenseQrRankedDescriptorV2>()
        + z::<TrackedNativeDenseQrRankedFactorV2>()
        + z::<DenseQrCodOperation>();
    assert_eq!(DENSE_QR_COD_PRIMARY_LOCAL, primary);
    let factor = hi(&[
        fr + hi(&[
            NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2,
            error + z::<NativeDenseQrRankedErrorV2>(),
        ]),
        fl + hi(&[
            max_array(NATIVE_DENSE_QR_COD_CAPPED_FACTOR_METADATA_ROLES_V1),
            error,
        ]),
        fp,
        fb + hi(&[pin, DENSE_QR_INPUT_LOCAL]),
    ]);
    let solve = hi(&[
        sfr + hi(&[
            NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2,
            error + z::<NativeDenseQrRankedErrorV2>(),
        ]),
        scr + hi(&[NATIVE_DENSE_QR_COD_REPIN_METADATA_ROLE_V1, error]),
        sl + hi(&[
            max_array(NATIVE_DENSE_QR_COD_SOLVE_METADATA_ROLES_V1),
            error,
        ]),
        sp,
        st + pin,
    ]);
    assert_eq!(
        [DENSE_QR_COD_FACTOR_PHASE, DENSE_QR_COD_SOLVE_PHASE],
        [factor, solve]
    );
    let run = native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
        + hi(&[
            DENSE_QR_PROJECT_LOCAL,
            primary
                + hi(&[
                    max_array(NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2),
                    primary_error,
                    DENSE_QR_INPUT_LOCAL,
                    record,
                ]),
            factor,
            solve,
        ]);
    let show = native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
        + present
        + hi(&[
            NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + z::<public_api::BoundedJson>(),
            stream_output::EXPORT_ROLE_BYTES,
        ]);
    assert_eq!(
        NATIVE_DENSE_QR_COD_CALC_METADATA_SHELL_BYTES_V1,
        hi(&[NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize, run, show]) as u64
    );
}
#[test]
fn n7d3b_r_actual_cod_audit_lane_preserves_old_layout_and_counts() {
    #[allow(dead_code)]
    enum OldDenseAudit {
        Lu(Vec<DenseLuOperation>),
        Chol(Vec<DenseCholOperation>),
        Qr(Vec<DenseQrOperation>),
        QrRanked(Vec<DenseQrRankedOperation>),
    }
    assert_eq!(
        (z::<DenseAudit>(), a::<DenseAudit>()),
        (z::<OldDenseAudit>(), a::<OldDenseAudit>())
    );
    assert_eq!(z::<DenseCompleted>(), 4 * z::<u16>());
    let mut g = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    assert!(!g.cod_available());
    let mut v = Vec::<DenseQrCodOperation>::new();
    v.try_reserve_exact(3).unwrap();
    assert_eq!(v.capacity(), 3);
    g.dense = DenseAudit::QrCod(v);
    assert!(g.cod_available());
    assert!(!g.qr_available(true) && !g.qr_available(false));
    assert_eq!(
        (
            g.qr_factor_calls(),
            g.qr_solve_calls(),
            g.cod_factor_calls(),
            g.cod_solve_calls()
        ),
        (0, 0, 0, 0)
    );
}
