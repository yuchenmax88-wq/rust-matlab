//! Independent concrete phase role reconstruction, child native_calc.rs.
use super::*;
use std::mem::size_of as z;
#[repr(C)]
struct ArcDenseRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    dense: Dense,
}
#[test]
fn n7e0_r_exact_complex_metadata_phase_roles() {
    let ledger = crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1;
    let base = z::<&mut NativeExecution>()
        + 2 * z::<&Value>()
        + z::<Shape>()
        + z::<Span>()
        + z::<usize>()
        + 2 * z::<TrackedF64V1>()
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + z::<O<Value>>()
        + z::<R<Value>>();
    let owner = z::<&Value>()
        + z::<&TrackedF64V1>()
        + z::<Option<(&Arc<Dense>, crate::value_foundation::views::StridedLayout)>>()
        + z::<native_layout::NativeLayout>()
        + z::<O<TrackedF64V1>>();
    let pin = 2 * z::<PinnedF64V1>() + z::<Result<PinnedF64V1, ResourceLedgerErrorV1>>() + ledger;
    let publish = 2 * z::<PinnedF64V1>()
        + z::<[TrackedF64V1; 2]>()
        + z::<Result<Dense, crate::value_foundation::Reject>>()
        + z::<Dense>()
        + z::<Arc<Dense>>()
        + z::<Value>()
        + z::<O<()>>();
    let error = z::<CalcDiagnostic>() + z::<Failure>() + z::<ResourceLedgerErrorV1>();
    let record =
        z::<&mut GemmAudit>() + z::<Option<bool>>() + z::<&mut u16>() + z::<Span>() + z::<R<()>>();
    assert_eq!(
        [
            COMPLEX_EXEC_BASE,
            COMPLEX_OWNER_LOCAL,
            COMPLEX_PIN_LOCAL,
            COMPLEX_PUBLISH_LOCAL,
            COMPLEX_ERROR_LOCAL,
            COMPLEX_RECORD_LOCAL
        ],
        [base, owner, pin, publish, error, record]
    );
    let exec = base
        + [owner, pin, publish, error, record]
            .into_iter()
            .max()
            .unwrap();
    assert_eq!(COMPLEX_EXEC_ROLE, exec);
    let inline_base = z::<public_api::BoundedJson>()
        + z::<&mut public_api::BoundedJson>()
        + z::<usize>()
        + z::<&usize>()
        + z::<&str>()
        + z::<Shape>()
        + z::<&[TrackedF64V1; 2]>()
        + z::<[PinnedF64V1; 2]>()
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + z::<O<()>>();
    let inline_pin = z::<Result<PinnedF64V1, ResourceLedgerErrorV1>>() + ledger;
    let inline_read = z::<std::iter::Enumerate<std::slice::Iter<'static, PinnedF64V1<'static>>>>()
        + z::<&PinnedF64V1>()
        + 2 * z::<usize>()
        + 3 * z::<u64>()
        + z::<std::ops::Range<u64>>()
        + z::<Option<u64>>()
        + ledger;
    let inline = inline_base + inline_pin.max(inline_read);
    assert_eq!(
        (COMPLEX_INLINE_BASE, COMPLEX_INLINE_ROLE),
        (inline_base, inline)
    );
    let present = z::<GemmAudit>()
        + 2 * z::<Option<DenseQrPresentation>>()
        + z::<DenseQrPresentation>()
        + z::<&DenseAudit>()
        + z::<[usize; 3]>()
        + z::<O<[usize; 3]>>()
        + z::<std::slice::Iter<'static, Inst>>()
        + z::<&Inst>();
    assert_eq!(COMPLEX_PRESENT_ROLE, present);
    let export = stream_output::EXPORT_ROLE_BYTES
        + z::<[PinnedF64V1; 2]>()
        + z::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
        + z::<&[TrackedF64V1; 2]>()
        + z::<carrier::NativeHeader>()
        + z::<crate::resource_context_v1::ledger_v1::DiskLeaseV1>();
    assert_eq!(stream_output::COMPLEX_EXPORT_ROLE_BYTES, export);
    let shell = [
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + exec,
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE + present + inline.max(export),
    ]
    .into_iter()
    .max()
    .unwrap();
    assert_eq!(NATIVE_COMPLEX_CALC_METADATA_SHELL_BYTES_V1, shell as u64);
    assert_eq!(z::<ComplexDenseMetadataRole>(), z::<ArcDenseRole>());
    assert_eq!(
        z::<ComplexDenseMetadataRole>(),
        2 * z::<std::sync::atomic::AtomicUsize>() + z::<Dense>()
    );
}
