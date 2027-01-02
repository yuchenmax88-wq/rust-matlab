//! Independent actual primary R3 caller role and shared metadata assertions.
use super::*;
use std::{mem::size_of as sz, sync::atomic::AtomicUsize};
#[repr(C)]
struct ArcAllocation<T> {
    strong: AtomicUsize,
    weak: AtomicUsize,
    payload: T,
}
#[test]
fn n7b1_r_exact_dense_lu_primary_role_phases() {
    let factor_heap = sz::<ArcAllocation<TrackedNativeDenseLuFactorV1>>();
    let error_heap = sz::<ArcAllocation<DenseLuDiagnostic>>();
    assert_eq!(DENSE_LU_FACTOR_METADATA_BYTES, factor_heap);
    assert_eq!(DENSE_LU_DIAGNOSTIC_METADATA_BYTES, error_heap);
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
        Result<(NativeDenseLuFactorV1<'a>, NativeDenseLuFactorReceiptV1), NativeDenseLuErrorV1>;
    type SolveResult<'a> =
        Result<(PinnedF64V1<'a>, NativeDenseLuSolveReceiptV1), NativeDenseLuErrorV1>;
    let factor = base
        + sz::<&Value>()
        + sz::<NativeDenseLuFactorV1>()
        + sz::<NativeDenseLuFactorReceiptV1>()
        + sz::<FactorResult>()
        + sz::<TrackedNativeDenseLuFactorV1>()
        + sz::<NativeDenseLuDescriptorV1>()
        + sz::<DenseLuOperation>();
    let solve = base
        + 3 * sz::<&Value>()
        + sz::<&TrackedF64V1>()
        + sz::<&Arc<TrackedNativeDenseLuFactorV1>>()
        + sz::<NativeDenseLuFactorV1>()
        + sz::<Result<NativeDenseLuFactorV1, NativeDenseLuErrorV1>>()
        + 2 * sz::<PinnedF64V1>()
        + sz::<NativeDenseLuSolveReceiptV1>()
        + sz::<SolveResult>()
        + sz::<DenseLuOperation>();
    let error = sz::<NativeDenseLuErrorV1>()
        + sz::<DenseLuAttempt>()
        + sz::<DenseLuDiagnostic>()
        + sz::<CalcDiagnostic>()
        + sz::<Failure>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + error_heap;
    let pin_error = error
        + sz::<ResourceLedgerErrorV1>()
        + sz::<NativeDenseLuCauseV1>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + sz::<DenseLuAttempt>();
    let input = sz::<&Value>()
        + sz::<Span>()
        + sz::<&Arc<Dense>>()
        + sz::<crate::value_foundation::views::StridedLayout>()
        + sz::<native_layout::NativeLayout>()
        + sz::<Result<&TrackedF64V1, Failure>>();
    let present = sz::<GemmAudit>()
        + 2 * sz::<Option<DenseLuPresentation>>()
        + sz::<DenseLuPresentation>()
        + sz::<&DenseLuOperation>()
        + sz::<&NativeDenseLuDescriptorV1>()
        + sz::<std::iter::Enumerate<std::slice::Iter<'static, DenseLuOperation>>>()
        + sz::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
        + sz::<usize>()
        + sz::<&mut public_api::BoundedJson>()
        + sz::<&crate::matrix::factor_v1::LuFactorCountsV1>()
            .max(sz::<&crate::matrix::factor_v1::LuSolveCountsV1>())
        + (sz::<&[u8; 32]>() + sz::<std::slice::Iter<'static, u8>>())
            .max(sz::<&[u64]>() + sz::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>());
    assert_eq!(
        [
            DENSE_LU_EXEC_BASE,
            DENSE_LU_FACTOR_LOCAL,
            DENSE_LU_SOLVE_LOCAL,
            DENSE_LU_ERROR_LOCAL,
            DENSE_LU_PIN_ERROR_LOCAL,
            DENSE_LU_INPUT_LOCAL,
            DENSE_LU_PRESENT_LOCAL
        ],
        [base, factor, solve, error, pin_error, input, present]
    );
    let f = *NATIVE_DENSE_LU_FACTOR_METADATA_ROLES_V1
        .iter()
        .max()
        .unwrap();
    let s = *NATIVE_DENSE_LU_SOLVE_METADATA_ROLES_V1
        .iter()
        .max()
        .unwrap();
    let run = native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE;
    let export = native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE + present;
    let phases = [
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
        run + factor + f.max(pin_error).max(input),
        run + solve
            + s.max(NATIVE_DENSE_LU_REPIN_ROLE_V1)
                .max(pin_error)
                .max(input),
        export
            + (NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + sz::<public_api::BoundedJson>())
                .max(stream_output::EXPORT_ROLE_BYTES),
    ];
    assert_eq!(
        NATIVE_DENSE_LU_CALC_METADATA_SHELL_BYTES_V1,
        *phases.iter().max().unwrap() as u64
    );
    assert_eq!(NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3, 16384);
}
