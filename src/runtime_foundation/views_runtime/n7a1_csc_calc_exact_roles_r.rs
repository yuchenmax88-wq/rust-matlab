//! Independent concrete role test after R4 direct handle and R5 actual metadata reserve.
use super::*;
use crate::resource_context_v1::ledger_v1::{
    CanonicalCscViewV1, F64AllocationReceiptV1, PinnedCanonicalCscV1, PinnedF64V1, PinnedU64V1,
    ResourceOwnerIdV1, SpmvErrorV1, TrackedCanonicalCscV1, TrackedF64V1,
};
use std::mem::size_of;
#[test]
fn n7a1_r_exact_csc_calc_role_phases() {
    let receipt_vec = size_of::<Vec<CscSourceReceipt>>();
    let import = size_of::<carrier::NativeFile>()
        + 2 * size_of::<PinnedU64V1>()
        + size_of::<PinnedF64V1>()
        + size_of::<CscSourceReceipt>()
        + size_of::<CanonicalCscViewV1>()
        + size_of::<CalcDiagnostic>()
        + size_of::<[u64;6]>()
        + size_of::<usize>() // actual case; R5 authored_sources last use before loop
        + size_of::<&JobBudgetV1>()
        + size_of::<&AtomicBool>()
        + size_of::<CscShapeV1>()
        + receipt_vec
        + size_of::<Result<(CanonicalCscViewV1,u128),CscErrorV1>>().max(
            size_of::<TrackedCanonicalCscV1>()
                + size_of::<Result<(Arc<Value>,CscSourceReceipt),CalcDiagnostic>>()
        );
    type Lower<'j> = Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), SpmvErrorV1>;
    type Mapped<'j> = Result<(PinnedF64V1<'j>, F64AllocationReceiptV1), CalcDiagnostic>;
    let execute = size_of::<PinnedCanonicalCscV1>()
        + size_of::<CanonicalCscViewV1>()
        + size_of::<PinnedF64V1>()
        + size_of::<&TrackedCanonicalCscV1>()
        + size_of::<&TrackedF64V1>()
        + size_of::<&Arc<Dense>>()
        + size_of::<crate::value_foundation::views::StridedLayout>()
        + size_of::<native_layout::NativeLayout>()
        + size_of::<Shape>()
        + 2 * size_of::<&Value>()
        + size_of::<Span>()
        + size_of::<usize>()
        + receipt_vec
        + (size_of::<Lower>() + size_of::<SpmvErrorV1>() + size_of::<CalcDiagnostic>())
            .max(size_of::<Mapped>() + size_of::<CalcDiagnostic>());
    let present = receipt_vec
        + 2 * size_of::<Option<CscPresentation>>()
        + size_of::<CscPresentation>()
        + size_of::<NativeCscDescriptorV1>()
        + size_of::<[ResourceOwnerIdV1; 3]>()
        + size_of::<ResourceOwnerIdV1>()
        + size_of::<&CscSourceReceipt>()
        + size_of::<&String>()
        + size_of::<&Arc<Value>>()
        + size_of::<&TrackedCanonicalCscV1>()
        + size_of::<&mut public_api::BoundedJson>()
        + size_of::<std::iter::Enumerate<std::slice::Iter<'static, CscSourceReceipt>>>()
        + size_of::<std::collections::btree_map::Iter<'static, String, Arc<Value>>>()
        + size_of::<std::iter::Enumerate<std::array::IntoIter<ResourceOwnerIdV1, 3>>>()
        + 2 * size_of::<usize>()
        + size_of::<bool>();
    assert_eq!(
        (
            CSC_RECEIPT_VEC,
            CSC_IMPORT_LOCAL,
            CSC_EXEC_LOCAL,
            CSC_PRESENT_LOCAL
        ),
        (receipt_vec, import, execute, present)
    );
    let phases = [
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
        NATIVE_CALC_CALLER_ROLE
            + import
            + CSC_VALIDATION_METADATA_BYTES_V1
                .max(crate::resource_context_v1::ledger_v1::NATIVE_FILE_SECTION_METADATA_ROLE),
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + execute
            + NATIVE_CSC_REPIN_ROLE.max(NATIVE_SPMV_BIND_ROLE.max(NATIVE_SPMV_COMPUTE_ROLE)),
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + present
            + (NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + size_of::<public_api::BoundedJson>())
                .max(stream_output::EXPORT_ROLE_BYTES),
    ];
    assert_eq!(
        NATIVE_CSC_CALC_METADATA_SHELL_BYTES_V1,
        *phases.iter().max().unwrap() as u64
    );
    assert_eq!(NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3, 16384);
}
