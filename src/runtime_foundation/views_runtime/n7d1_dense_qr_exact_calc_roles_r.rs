//! Independent actual primary caller role and shared metadata assertions.
use super::*;
use std::{mem::size_of as sz, sync::atomic::AtomicUsize};
#[repr(C)]
struct ArcAllocation<T> {
    strong: AtomicUsize,
    weak: AtomicUsize,
    payload: T,
}
#[test]
fn n7d1_r_exact_dense_qr_primary_role_phases() {
    let factor_heap = sz::<ArcAllocation<TrackedNativeDenseQrFactorV1>>();
    let error_heap = sz::<ArcAllocation<DenseQrDiagnostic>>();
    let result_heap = sz::<ArcAllocation<TrackedNativeDenseQrResultV1>>();
    assert_eq!(DENSE_QR_RESULT_METADATA_BYTES, result_heap);
    assert_eq!(DENSE_QR_FACTOR_METADATA_BYTES, factor_heap);
    assert_eq!(DENSE_QR_DIAGNOSTIC_METADATA_BYTES, error_heap);
    let base = sz::<&mut NativeExecution>()
        + sz::<&JobBudgetV1>()
        + sz::<&AtomicBool>()
        + sz::<Shape>()
        + sz::<Span>()
        + sz::<usize>()
        + sz::<&TrackedF64V1>()
        + sz::<PinnedF64V1>()
        + sz::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
        + sz::<Result<Value, Failure>>();
    type FactorResult<'a> =
        Result<(NativeDenseQrFactorV1<'a>, NativeDenseQrFactorReceiptV1), NativeDenseQrErrorV1>;
    type SolveResult<'a> =
        Result<(NativeDenseQrResultV1<'a>, NativeDenseQrSolveReceiptV1), NativeDenseQrErrorV1>;
    let factor = base
        + sz::<&Value>()
        + sz::<NativeDenseQrFactorV1>()
        + sz::<NativeDenseQrFactorReceiptV1>()
        + sz::<FactorResult>()
        + sz::<TrackedNativeDenseQrFactorV1>()
        + sz::<NativeDenseQrDescriptorV1>()
        + sz::<DenseQrOperation>();
    let solve = base
        + 3 * sz::<&Value>()
        + sz::<&TrackedF64V1>()
        + sz::<&Arc<TrackedNativeDenseQrFactorV1>>()
        + sz::<NativeDenseQrFactorV1>()
        + sz::<Result<NativeDenseQrFactorV1, NativeDenseQrErrorV1>>()
        + 2 * sz::<PinnedF64V1>()
        + sz::<NativeDenseQrResultV1>()
        + sz::<TrackedNativeDenseQrResultV1>()
        + sz::<NativeDenseQrResultDescriptorV1>()
        + sz::<NativeDenseQrSolveReceiptV1>()
        + sz::<SolveResult>()
        + sz::<DenseQrOperation>();
    let error = sz::<NativeDenseQrErrorV1>()
        + sz::<DenseQrAttempt>()
        + sz::<DenseQrDiagnostic>()
        + sz::<CalcDiagnostic>()
        + sz::<Failure>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + error_heap;
    let pin_error = error
        + sz::<ResourceLedgerErrorV1>()
        + sz::<NativeDenseQrCauseV1>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + sz::<DenseQrAttempt>();
    let input = sz::<&Value>()
        + sz::<Span>()
        + sz::<&Arc<Dense>>()
        + sz::<crate::value_foundation::views::StridedLayout>()
        + sz::<native_layout::NativeLayout>()
        + sz::<Result<&TrackedF64V1, Failure>>();
    let project = sz::<&mut NativeExecution>()
        + sz::<&Value>()
        + sz::<bool>()
        + sz::<Shape>()
        + sz::<Span>()
        + sz::<&Arc<TrackedNativeDenseQrResultV1>>()
        + sz::<NativeDenseQrResultDescriptorV1>()
        + sz::<(
            &TrackedF64V1,
            [u64; 2],
            crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1,
            u64,
        )>()
        + sz::<TrackedF64V1>()
        + sz::<Dense>()
        + sz::<R<Value>>()
        + sz::<&mut GemmAudit>()
        + sz::<&mut u16>()
        + sz::<R<()>>();
    let record = sz::<&mut GemmAudit>()
        + sz::<&mut Vec<DenseQrOperation>>()
        + sz::<&mut u16>()
        + sz::<Span>()
        + sz::<R<()>>();
    let present = sz::<GemmAudit>()
        + 2 * sz::<Option<DenseQrPresentation>>()
        + sz::<DenseQrPresentation>()
        + sz::<&DenseQrOperation>()
        + sz::<&NativeDenseQrDescriptorV1>()
        + sz::<std::iter::Enumerate<std::slice::Iter<'static, DenseQrOperation>>>()
        + sz::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
        + sz::<usize>()
        + sz::<&mut public_api::BoundedJson>()
        + sz::<&crate::matrix::qr_v1::QrWideCountsV1>()
        + (sz::<&[u8; 32]>() + sz::<std::slice::Iter<'static, u8>>())
            .max(sz::<&[u64]>() + sz::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>());
    assert_eq!(
        [
            DENSE_QR_EXEC_BASE,
            DENSE_QR_FACTOR_LOCAL,
            DENSE_QR_SOLVE_LOCAL,
            DENSE_QR_ERROR_LOCAL,
            DENSE_QR_PIN_ERROR_LOCAL,
            DENSE_QR_INPUT_LOCAL,
            DENSE_QR_PROJECT_LOCAL,
            DENSE_QR_RECORD_LOCAL,
            DENSE_QR_PRESENT_LOCAL
        ],
        [
            base, factor, solve, error, pin_error, input, project, record, present
        ]
    );
    let f = *NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1
        .iter()
        .max()
        .unwrap();
    let s = *NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1
        .iter()
        .max()
        .unwrap();
    let run = native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE;
    let export = native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE + present;
    let phases = [
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
        run + project,
        run + factor + f.max(pin_error).max(input).max(record),
        run + solve
            + s.max(NATIVE_DENSE_QR_REPIN_ROLE_V1)
                .max(pin_error)
                .max(input)
                .max(record),
        export
            + (NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + sz::<public_api::BoundedJson>())
                .max(stream_output::EXPORT_ROLE_BYTES),
    ];
    assert_eq!(
        NATIVE_DENSE_QR_CALC_METADATA_SHELL_BYTES_V1,
        *phases.iter().max().unwrap() as u64
    );
    assert_eq!(NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3, 16384);
}
