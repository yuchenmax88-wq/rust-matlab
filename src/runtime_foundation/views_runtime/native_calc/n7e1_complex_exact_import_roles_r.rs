//! Exact actual primary complex import roles. Child native_calc.rs.
use super::*;
use std::mem::size_of as z;
#[test]
fn n7e1_r_exact_primary_complex_import_role() {
    let lower = crate::resource_context_v1::ledger_v1::COMPLEX_FILE_METADATA_ROLE;
    let local = z::<carrier::NativeFile>()
        + z::<usize>()
        + 2 * z::<u64>()
        + z::<&JobBudgetV1>()
        + z::<&AtomicBool>()
        + z::<Result<[PinnedF64V1; 2], FileF64Error>>()
        + z::<O<Arc<Value>>>()
        + z::<std::vec::IntoIter<(carrier::NativeFile, usize)>>()
        + z::<Vec<usize>>();
    let wrap = z::<[PinnedF64V1; 2]>()
        + z::<[TrackedF64V1; 2]>()
        + z::<Result<Dense, crate::value_foundation::Reject>>()
        + z::<Dense>()
        + z::<Arc<Dense>>()
        + z::<Value>()
        + z::<FileF64Error>()
        + z::<CalcDiagnostic>();
    assert_eq!(COMPLEX_FILE_IMPORT_LOCAL, local);
    assert_eq!(COMPLEX_FILE_IMPORT_ROLE, local + lower.max(wrap));
    assert_eq!(
        NATIVE_COMPLEX_FILE_CALC_METADATA_SHELL_BYTES_V1,
        (NATIVE_COMPLEX_CALC_METADATA_SHELL_BYTES_V1 as usize)
            .max(NATIVE_CALC_CALLER_ROLE + local + lower.max(wrap)) as u64
    );
}
