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
fn n7c1_r_exact_dense_chol_primary_role_phases() {
    let factor_heap = sz::<ArcAllocation<TrackedNativeDenseCholFactorV1>>();
    let error_heap = sz::<ArcAllocation<DenseCholDiagnostic>>();
    assert_eq!(DENSE_CHOL_FACTOR_METADATA_BYTES, factor_heap);
    assert_eq!(DENSE_CHOL_DIAGNOSTIC_METADATA_BYTES, error_heap);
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
    type FactorResult<'a> = Result<
        (NativeDenseCholFactorV1<'a>, NativeDenseCholFactorReceiptV1),
        NativeDenseCholErrorV1,
    >;
    type SolveResult<'a> =
        Result<(PinnedF64V1<'a>, NativeDenseCholSolveReceiptV1), NativeDenseCholErrorV1>;
    let factor = base
        + sz::<&Value>()
        + sz::<NativeDenseCholFactorV1>()
        + sz::<NativeDenseCholFactorReceiptV1>()
        + sz::<FactorResult>()
        + sz::<TrackedNativeDenseCholFactorV1>()
        + sz::<NativeDenseCholDescriptorV1>()
        + sz::<DenseCholOperation>();
    let solve = base
        + 3 * sz::<&Value>()
        + sz::<&TrackedF64V1>()
        + sz::<&Arc<TrackedNativeDenseCholFactorV1>>()
        + sz::<NativeDenseCholFactorV1>()
        + sz::<Result<NativeDenseCholFactorV1, NativeDenseCholErrorV1>>()
        + 2 * sz::<PinnedF64V1>()
        + sz::<NativeDenseCholSolveReceiptV1>()
        + sz::<SolveResult>()
        + sz::<DenseCholOperation>();
    let error = sz::<NativeDenseCholErrorV1>()
        + sz::<DenseCholAttempt>()
        + sz::<DenseCholDiagnostic>()
        + sz::<CalcDiagnostic>()
        + sz::<Failure>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + error_heap;
    let pin_error = error
        + sz::<ResourceLedgerErrorV1>()
        + sz::<NativeDenseCholCauseV1>()
        + sz::<&mut NativeExecution>()
        + sz::<Span>()
        + sz::<usize>()
        + sz::<DenseCholAttempt>();
    let input = sz::<&Value>()
        + sz::<Span>()
        + sz::<&Arc<Dense>>()
        + sz::<crate::value_foundation::views::StridedLayout>()
        + sz::<native_layout::NativeLayout>()
        + sz::<Result<&TrackedF64V1, Failure>>();
    let present = sz::<GemmAudit>()
        + 2 * sz::<Option<DenseCholPresentation>>()
        + sz::<DenseCholPresentation>()
        + sz::<&DenseCholOperation>()
        + sz::<&NativeDenseCholDescriptorV1>()
        + sz::<std::iter::Enumerate<std::slice::Iter<'static, DenseCholOperation>>>()
        + sz::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
        + sz::<usize>()
        + sz::<&mut public_api::BoundedJson>()
        + sz::<&crate::matrix::chol_v1::CholWideCountsV1>()
            .max(sz::<&crate::matrix::chol_v1::CholWideCountsV1>())
        + (sz::<&[u8; 32]>() + sz::<std::slice::Iter<'static, u8>>())
            .max(sz::<&[u64]>() + sz::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>());
    assert_eq!(
        [
            DENSE_CHOL_EXEC_BASE,
            DENSE_CHOL_FACTOR_LOCAL,
            DENSE_CHOL_SOLVE_LOCAL,
            DENSE_CHOL_ERROR_LOCAL,
            DENSE_CHOL_PIN_ERROR_LOCAL,
            DENSE_CHOL_INPUT_LOCAL,
            DENSE_CHOL_PRESENT_LOCAL
        ],
        [base, factor, solve, error, pin_error, input, present]
    );
    let f = *NATIVE_DENSE_CHOL_FACTOR_METADATA_ROLES_V1
        .iter()
        .max()
        .unwrap();
    let s = *NATIVE_DENSE_CHOL_SOLVE_METADATA_ROLES_V1
        .iter()
        .max()
        .unwrap();
    let run = native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE;
    let export = native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE + present;
    let phases = [
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
        run + factor + f.max(pin_error).max(input),
        run + solve
            + s.max(NATIVE_DENSE_CHOL_REPIN_ROLE_V1)
                .max(pin_error)
                .max(input),
        export
            + (NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + sz::<public_api::BoundedJson>())
                .max(stream_output::EXPORT_ROLE_BYTES),
    ];
    assert_eq!(
        NATIVE_DENSE_CHOL_CALC_METADATA_SHELL_BYTES_V1,
        *phases.iter().max().unwrap() as u64
    );
    assert_eq!(NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3, 16384);
}
// Append to native_calc.rs's n7c1_dense_chol_exact_calc_roles_r.rs child.
// Independent pre-N7c1 actual audit layout shape. The mutually exclusive
// typed receipt storage must not inflate existing CSC/LU metadata receipts.
#[test]
fn n7c1_r_actual_exclusive_dense_audit_preserves_old_layout() {
    #[allow(dead_code)]
    struct OldAudit {
        requested: GemmExecutionProfileV2,
        attempted: Option<ActualGemmBackendV1>,
        completed: u128,
        paid_work: u128,
        spmv_calls: u128,
        spmv_work: u128,
        lu_operations: Vec<LuOperation>,
        factor_calls: usize,
        solve_calls: usize,
        dense_operations: Vec<DenseLuOperation>,
        dense_factor_calls: usize,
        dense_solve_calls: usize,
    }
    use std::mem::align_of;
    assert_eq!(sz::<DenseCompleted>(), 4 * sz::<u16>());
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        (sz::<GemmAudit>(), align_of::<GemmAudit>()),
        (sz::<OldAudit>(), align_of::<OldAudit>())
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        sz::<DenseAudit>() + sz::<DenseCompleted>(),
        sz::<Vec<DenseLuOperation>>() + 2 * sz::<usize>()
    );
    #[cfg(target_pointer_width = "32")]
    {
        assert!(sz::<GemmAudit>() >= sz::<OldAudit>());
        assert!(align_of::<GemmAudit>() >= align_of::<OldAudit>());
        assert!(
            sz::<DenseAudit>() + sz::<DenseCompleted>()
                >= sz::<Vec<DenseLuOperation>>() + 2 * sz::<usize>()
        );
    }
    // Real initial inactive lane, then real reserved-but-empty other lane:
    // neither reports a successful lower operation until its actual receipt
    // is pushed by the already independent paid-boundary tests.
    let mut a = GemmAudit::new(GemmExecutionProfileV2::OrdinaryF64V1);
    assert!(!a.dense_available() && !a.chol_available());
    assert_eq!(
        (
            a.dense_factor_calls(),
            a.dense_solve_calls(),
            a.chol_factor_calls(),
            a.chol_solve_calls()
        ),
        (0, 0, 0, 0)
    );
    assert!(a.dense_operations().is_empty() && a.chol_operations().is_empty());
    let mut v = Vec::new();
    v.try_reserve_exact(3).unwrap();
    assert_eq!(v.capacity(), 3);
    a.dense = DenseAudit::Chol(v);
    assert!(!a.dense_available() && a.chol_available());
    assert_eq!(
        (
            a.dense_factor_calls(),
            a.dense_solve_calls(),
            a.chol_factor_calls(),
            a.chol_solve_calls()
        ),
        (0, 0, 0, 0)
    );
    assert!(a.dense_operations().is_empty() && a.chol_operations().is_empty());
}
