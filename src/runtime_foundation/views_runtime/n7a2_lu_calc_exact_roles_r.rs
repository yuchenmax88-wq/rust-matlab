//! Independent exact actual R2 LU caller phase and shared Arc metadata contracts.
use super::*;
use crate::resource_context_v1::ledger_v1::{ResourceOwnerIdV1, TrackedCanonicalCscV1};
use std::{mem::size_of as sz, sync::atomic::AtomicUsize};

#[repr(C)]
struct ArcAllocation<T> {
    strong: AtomicUsize,
    weak: AtomicUsize,
    payload: T,
}
#[test]
fn n7a2_r_exact_lu_calc_role_phases() {
    let factor_heap = sz::<ArcAllocation<TrackedNativeCscLuFactorV1>>();
    let diagnostic_heap = sz::<ArcAllocation<LuDiagnostic>>();
    assert_eq!(LU_FACTOR_METADATA_BYTES, factor_heap);
    assert_eq!(LU_DIAGNOSTIC_METADATA_BYTES, diagnostic_heap);
    let common = sz::<&mut NativeExecution>()
        + sz::<&JobBudgetV1>()
        + sz::<&AtomicBool>()
        + sz::<PinnedCanonicalCscV1>()
        + sz::<CanonicalCscViewV1>()
        + sz::<&TrackedCanonicalCscV1>()
        + sz::<Shape>()
        + sz::<Span>()
        + sz::<usize>()
        + sz::<Result<PinnedCanonicalCscV1, CscErrorV1>>()
        + sz::<Result<Value, Failure>>();
    let csc_error = sz::<CscErrorV1>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + sz::<CalcDiagnostic>()
        + sz::<&'static str>()
        + sz::<Failure>();
    type FactorResult<'a> =
        Result<(NativeCscLuFactorV1<'a>, NativeCscLuFactorReceiptV1), NativeCscLuErrorV1>;
    type SolveResult<'a> = Result<(PinnedF64V1<'a>, NativeCscLuSolveReceiptV1), NativeCscLuErrorV1>;
    let factor = common
        + sz::<&Value>()
        + sz::<NativeCscLuPolicyV1>()
        + sz::<NativeCscLuFactorV1>()
        + sz::<NativeCscLuFactorReceiptV1>()
        + sz::<FactorResult>()
        + sz::<NativeCscLuDescriptorV1>()
        + sz::<TrackedNativeCscLuFactorV1>()
        + sz::<LuOperation>();
    let solve = common
        + 3 * sz::<&Value>()
        + sz::<&Arc<TrackedNativeCscLuFactorV1>>()
        + sz::<&Arc<Dense>>()
        + sz::<&TrackedF64V1>()
        + sz::<NativeCscLuSolvePolicyV1>()
        + sz::<native_layout::NativeLayout>()
        + sz::<crate::value_foundation::views::StridedLayout>()
        + sz::<NativeCscLuFactorV1>()
        + 2 * sz::<PinnedF64V1>()
        + sz::<Result<NativeCscLuFactorV1, NativeCscLuErrorV1>>()
        + sz::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
        + sz::<NativeCscLuSolveReceiptV1>()
        + sz::<SolveResult>()
        + sz::<LuOperation>();
    let error = sz::<NativeCscLuErrorV1>()
        + sz::<NativeCscLuCauseV1>()
        + sz::<LuDiagnostic>()
        + sz::<CalcDiagnostic>()
        + sz::<Failure>()
        + sz::<LuAttempt>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + sz::<&'static str>()
        + diagnostic_heap;
    let present = sz::<GemmAudit>()
        + sz::<&LuOperation>()
        + sz::<std::iter::Enumerate<std::slice::Iter<'static, LuOperation>>>()
        + sz::<&NativeCscLuDescriptorV1>()
        + sz::<&NativeCscDescriptorV1>()
        + sz::<&NativeCscLuAuditEvidenceV1>()
        + sz::<&NativeCscLuRatioV1>()
        + sz::<NativeCscLuPolicyV1>()
        + sz::<NativeCscLuSolvePolicyV1>()
        + sz::<ResourceOwnerIdV1>()
        + sz::<(&str, u64)>()
        + sz::<usize>();
    assert_eq!(
        [
            LU_EXEC_BASE,
            LU_CSC_PIN_ERROR_LOCAL,
            LU_FACTOR_LOCAL,
            LU_SOLVE_LOCAL,
            LU_ERROR_LOCAL,
            LU_PRESENT_LOCAL
        ],
        [common, csc_error, factor, solve, error, present]
    );
    let factor_lower = *NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1.iter().max().unwrap();
    let solve_lower = *NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1.iter().max().unwrap();
    let run = native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE;
    let export = native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE + CSC_PRESENT_LOCAL + present;
    let phases = [
        NATIVE_CSC_CALC_METADATA_SHELL_BYTES_V1 as usize,
        run + factor
            + factor_lower
                .max(error)
                .max(NATIVE_CSC_REPIN_ROLE)
                .max(csc_error),
        run + solve
            + solve_lower
                .max(NATIVE_CSC_LU_REPIN_ROLE_V1)
                .max(error)
                .max(NATIVE_CSC_REPIN_ROLE)
                .max(csc_error),
        export
            + (NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + sz::<public_api::BoundedJson>())
                .max(stream_output::EXPORT_ROLE_BYTES),
    ];
    assert_eq!(
        NATIVE_CSC_LU_CALC_METADATA_SHELL_BYTES_V1,
        *phases.iter().max().unwrap() as u64
    );
    assert_eq!(NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3, 16384);
}
