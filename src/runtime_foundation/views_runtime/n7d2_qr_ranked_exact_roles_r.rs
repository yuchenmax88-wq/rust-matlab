//! Independent actual ranked caller metadata, exclusive typed audit lane
//! and phase envelope. Child native_calc.rs.
use super::*;
use std::{
    mem::{align_of as a, size_of as z},
    sync::atomic::AtomicUsize,
};
#[repr(C)]
struct ArcAllocation<T> {
    strong: AtomicUsize,
    weak: AtomicUsize,
    payload: T,
}
#[test]
fn n7d2_r_actual_ranked_primary_role_phases() {
    let factor_heap = z::<ArcAllocation<TrackedNativeDenseQrRankedFactorV2>>();
    let fault_heap = z::<ArcAllocation<DenseQrRankedDiagnostic>>();
    assert_eq!(DENSE_QR_RANKED_FACTOR_METADATA_BYTES, factor_heap);
    assert_eq!(z::<DenseQrRankedDiagnosticMetadataRole>(), fault_heap);
    let factor = DENSE_QR_EXEC_BASE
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
        + z::<DenseQrRankedOperation>();
    let dispatch = z::<&mut NativeExecution>()
        + 3 * z::<&Value>()
        + z::<&Arc<TrackedNativeDenseQrRankedFactorV2>>()
        + z::<Shape>()
        + z::<Span>()
        + z::<usize>()
        + z::<R<Value>>();
    let solve = DENSE_QR_EXEC_BASE
        + dispatch
        + 2 * z::<&Value>()
        + z::<&TrackedF64V1>()
        + z::<&TrackedNativeDenseQrRankedFactorV2>()
        + z::<NativeDenseQrRankedFactorV2>()
        + z::<Result<NativeDenseQrRankedFactorV2, NativeDenseQrRankedErrorV2>>()
        + 2 * z::<PinnedF64V1>()
        + z::<NativeDenseQrResultV1>()
        + z::<TrackedNativeDenseQrResultV1>()
        + z::<NativeDenseQrRankedDescriptorV2>()
        + z::<NativeDenseQrRankedSolveReceiptV2>()
        + z::<
            Result<
                (NativeDenseQrResultV1, NativeDenseQrRankedSolveReceiptV2),
                NativeDenseQrRankedErrorV2,
            >,
        >()
        + z::<DenseQrRankedOperation>();
    let error = z::<NativeDenseQrRankedErrorV2>()
        + z::<DenseQrAttempt>()
        + z::<DenseQrRankedDiagnostic>()
        + z::<CalcDiagnostic>()
        + z::<Failure>()
        + z::<&mut NativeExecution>()
        + z::<Span>()
        + z::<usize>()
        + fault_heap;
    let pin = error
        + z::<ResourceLedgerErrorV1>()
        + z::<NativeDenseQrCauseV1>()
        + z::<&mut NativeExecution>()
        + z::<Span>()
        + z::<usize>()
        + z::<DenseQrAttempt>();
    let record = z::<&mut GemmAudit>()
        + z::<&mut Vec<DenseQrRankedOperation>>()
        + z::<&mut u16>()
        + z::<Span>()
        + z::<R<()>>();
    let check = z::<&NativeDenseQrSolveReceiptV1>()
        + z::<&NativeDenseQrDescriptorV1>()
        + z::<&PinnedF64V1>()
        + z::<&NativeDenseQrResultV1>()
        + z::<Shape>();
    let present = z::<GemmAudit>()
        + 2 * z::<Option<DenseQrPresentation>>()
        + z::<DenseQrPresentation>()
        + z::<&DenseAudit>()
        + z::<&Vec<DenseQrRankedOperation>>()
        + z::<&DenseQrRankedOperation>()
        + z::<&NativeDenseQrDescriptorV1>()
        + z::<std::iter::Enumerate<std::slice::Iter<'static, DenseQrRankedOperation>>>()
        + z::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
        + z::<usize>()
        + z::<&mut public_api::BoundedJson>()
        + z::<&crate::matrix::qr_v1::QrWideCountsV1>()
        + z::<Option<&crate::matrix::qr_v1::QrRankDecisionV2>>()
        + z::<Option<u64>>()
        + hi(&[
            z::<&[u8; 32]>() + z::<std::slice::Iter<'static, u8>>(),
            z::<&[u64]>() + z::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>(),
        ]);
    assert_eq!(
        [
            DENSE_QR_RANKED_FACTOR_LOCAL,
            DENSE_QR_RANKED_DISPATCH_LOCAL,
            DENSE_QR_RANKED_SOLVE_LOCAL,
            DENSE_QR_RANKED_ERROR_LOCAL,
            DENSE_QR_RANKED_PIN_ERROR_LOCAL,
            DENSE_QR_RANKED_RECORD_LOCAL,
            DENSE_QR_RANKED_RESULT_CHECK_LOCAL,
            DENSE_QR_RANKED_PRESENT_LOCAL
        ],
        [factor, dispatch, solve, error, pin, record, check, present]
    );
    let f = *NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2
        .iter()
        .max()
        .unwrap();
    let s = *NATIVE_DENSE_QR_RANKED_SOLVE_METADATA_ROLES_V2
        .iter()
        .max()
        .unwrap();
    let run = native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE;
    let export = native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE + present;
    let phase = [
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
        run + DENSE_QR_PROJECT_LOCAL,
        run + factor + hi(&[f, record, pin, DENSE_QR_INPUT_LOCAL]),
        run + solve
            + hi(&[
                s,
                NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2,
                check,
                record,
                pin,
                DENSE_QR_INPUT_LOCAL,
            ]),
        export
            + hi(&[
                NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + z::<public_api::BoundedJson>(),
                stream_output::EXPORT_ROLE_BYTES,
            ]),
    ];
    assert_eq!(
        NATIVE_DENSE_QR_RANKED_CALC_METADATA_SHELL_BYTES_V2,
        hi(&phase) as u64
    );
}
fn hi(x: &[usize]) -> usize {
    *x.iter().max().unwrap()
}
#[test]
fn n7d2_r_actual_exclusive_ranked_audit_lanes_and_old_presentation_shape() {
    #[allow(dead_code)]
    struct OldQrPresentation<'a> {
        operations: &'a [DenseQrOperation],
        factor_calls: usize,
        solve_calls: usize,
        extra_bound: usize,
        solution_calls: usize,
        residual_calls: usize,
    }
    assert_eq!(
        (z::<DenseQrPresentation>(), a::<DenseQrPresentation>()),
        (z::<OldQrPresentation>(), a::<OldQrPresentation>())
    );
    let mut audit = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    assert!(!audit.qr_available(false) && !audit.qr_available(true));
    let mut strict = Vec::new();
    strict.try_reserve_exact(2).unwrap();
    audit.dense = DenseAudit::Qr(strict);
    assert!(audit.qr_available(false) && !audit.qr_available(true));
    assert_eq!((audit.qr_factor_calls(), audit.qr_solve_calls()), (0, 0));
    let mut ranked = Vec::new();
    ranked.try_reserve_exact(2).unwrap();
    audit.dense = DenseAudit::QrRanked(ranked);
    assert!(audit.qr_available(true) && !audit.qr_available(false));
    assert_eq!((audit.qr_factor_calls(), audit.qr_solve_calls()), (0, 0));
    assert_eq!(
        (
            audit.dense_completed.solution,
            audit.dense_completed.residual
        ),
        (0, 0)
    );
}
