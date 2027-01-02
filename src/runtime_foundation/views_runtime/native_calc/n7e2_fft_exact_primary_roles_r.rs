//! Actual FFT primary local/enclosing/lower/presentation/error envelope.
//! Child native_calc.rs.
use super::*;
use crate::resource_context_v1::ledger_v1::{
    NativeFftCountsV1, NativeFftQuoteV1, ResourceOwnerIdV1,
};
use std::mem::{align_of, size_of as z};
#[repr(C)]
struct ErrorArcRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    error: NativeFftErrorV1,
}
#[allow(dead_code)]
enum PriorDenseAudit {
    Lu(Vec<DenseLuOperation>),
    Chol(Vec<DenseCholOperation>),
    Qr(Vec<DenseQrOperation>),
    QrRanked(Vec<DenseQrRankedOperation>),
    QrCod(Vec<DenseQrCodOperation>),
    Complex,
}
#[test]
fn n7e2_r_exact_fft_primary_metadata_and_old_audit_layout() {
    assert_eq!(z::<DenseAudit>(), z::<PriorDenseAudit>());
    assert_eq!(align_of::<DenseAudit>(), align_of::<PriorDenseAudit>());
    assert_eq!(z::<DenseCompleted>(), 4 * z::<u16>());
    let base = z::<&mut NativeExecution>()
        + z::<&Value>()
        + z::<Shape>()
        + z::<Span>()
        + z::<usize>()
        + z::<bool>()
        + z::<&Vec<NativeFftReceiptV1>>()
        + z::<&TrackedF64V1>()
        + z::<Option<&TrackedF64V1>>()
        + z::<NativeFftQuoteV1>()
        + z::<Result<([PinnedF64V1; 2], NativeFftReceiptV1), NativeFftErrorV1>>()
        + z::<O<(Value, NativeFftReceiptV1)>>();
    let bind = z::<Option<(&Arc<Dense>, crate::value_foundation::views::StridedLayout)>>()
        + z::<native_layout::NativeLayout>()
        + z::<&[TrackedF64V1; 2]>()
        + z::<&Arc<Dense>>();
    let pin = z::<PinnedF64V1>()
        + crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1
        + z::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
        + z::<ResourceLedgerErrorV1>()
        + z::<CalcDiagnostic>();
    let lower = z::<[PinnedF64V1; 2]>()
        + z::<&[PinnedF64V1; 2]>()
        + crate::resource_context_v1::ledger_v1::NATIVE_FFT_METADATA_ROLE;
    let publish = z::<[PinnedF64V1; 2]>()
        + z::<NativeFftReceiptV1>()
        + z::<[TrackedF64V1; 2]>()
        + z::<Result<Dense, crate::value_foundation::Reject>>()
        + z::<Dense>()
        + z::<Value>()
        + z::<Arc<Dense>>()
        + z::<[Option<ResourceOwnerIdV1>; 2]>()
        + z::<[ResourceOwnerIdV1; 2]>()
        + z::<[Option<u64>; 2]>()
        + z::<[u64; 2]>()
        + z::<std::slice::Iter<'static, Option<ResourceOwnerIdV1>>>()
        + z::<std::iter::Flatten<std::slice::Iter<'static, Option<ResourceOwnerIdV1>>>>()
        + z::<std::iter::Zip<std::slice::Iter<'static, u64>, std::array::IntoIter<u64, 2>>>();
    let error = z::<NativeFftErrorV1>()
        + z::<NativeFftCauseV1>()
        + z::<ResourceLedgerErrorV1>()
        + z::<CalcDiagnostic>()
        + z::<Arc<NativeFftErrorV1>>()
        + z::<Failure>()
        + z::<R<Value>>();
    assert_eq!(
        [
            FFT_EXEC_LOCAL,
            FFT_BIND_LOCAL,
            FFT_PIN_LOCAL,
            FFT_LOWER_LOCAL,
            FFT_PUBLISH_LOCAL,
            FFT_ERROR_LOCAL
        ],
        [base, bind, pin, lower, publish, error]
    );
    let exec = base
        + [bind, pin, lower, publish, error]
            .into_iter()
            .max()
            .unwrap();
    assert_eq!(FFT_EXEC_ROLE, exec);
    let present = COMPLEX_PRESENT_ROLE
        + z::<&[NativeFftReceiptV1]>()
        + z::<&NativeFftReceiptV1>()
        + z::<std::slice::Iter<'static, NativeFftReceiptV1>>()
        + z::<&NativeFftCountsV1>()
        + z::<Option<ResourceOwnerIdV1>>()
        + z::<Option<u64>>()
        + z::<&mut public_api::BoundedJson>()
        + z::<std::fmt::Arguments>()
        + 3 * z::<usize>();
    let wire = crate::runtime_experimental::native_fft_wire::ERROR_BOUND
        + z::<String>()
        + z::<&mut String>()
        + z::<CalcDiagnostic>()
        + z::<&Arc<NativeFftErrorV1>>()
        + z::<&NativeFftErrorV1>()
        + z::<&NativeFftCountsV1>()
        + z::<NativeFftCauseV1>()
        + z::<&ResourceLedgerErrorV1>()
        + z::<Option<u64>>()
        + z::<Option<u128>>()
        + z::<Option<&str>>()
        + z::<std::fmt::Arguments>();
    assert_eq!((FFT_PRESENT_ROLE, FFT_ERROR_WIRE_ROLE), (present, wire));
    assert_eq!(z::<FftDiagnosticAllocationRole>(), z::<ErrorArcRole>());
    let shell = [
        NATIVE_COMPLEX_CALC_METADATA_SHELL_BYTES_V1 as usize,
        wire,
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + exec,
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + present
            + COMPLEX_INLINE_ROLE.max(stream_output::COMPLEX_EXPORT_ROLE_BYTES),
    ]
    .into_iter()
    .max()
    .unwrap();
    assert_eq!(NATIVE_FFT_CALC_METADATA_SHELL_BYTES_V1, shell as u64);
}
