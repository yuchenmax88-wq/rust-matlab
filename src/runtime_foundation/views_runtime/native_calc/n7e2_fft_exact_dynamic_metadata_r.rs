//! Actual primary retained operation Vec/error Arc/wrapper metadata and old diagnostic layout.
//! Child native_calc.rs.
use super::*;
use crate::resource_context_v1::ledger_v1::{CscInputErrorV1, SpmvInputErrorV1};
use crate::runtime_experimental::{
    native_dense_chol_wire, native_dense_lu_wire, native_dense_qr_wire, native_lu_wire,
};
use std::{
    mem::{align_of, size_of},
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
#[allow(dead_code)]
enum PriorDiagnostic {
    Csc(CscInputErrorV1),
    Spmv(SpmvInputErrorV1),
    Lu(Arc<native_lu_wire::LuDiagnostic>),
    DenseLu(Arc<native_dense_lu_wire::DenseLuDiagnostic>),
    DenseChol(Arc<native_dense_chol_wire::DenseCholDiagnostic>),
    DenseQr(Arc<native_dense_qr_wire::DenseQrDiagnostic>),
    DenseQrRanked(Arc<native_dense_qr_wire::DenseQrRankedDiagnostic>),
    DenseQrCod(Arc<native_dense_qr_wire::DenseQrCodDiagnostic>),
}
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn f(s: &str, k: &str) -> u64 {
    let t = s.split_once(&format!("\"{k}\":")).unwrap().1;
    t[..t.bytes().take_while(u8::is_ascii_digit).count()]
        .parse()
        .unwrap()
}
#[test]
fn n7e2_r_actual_primary_metadata_two_fft_rows_and_arc_wrapper_exact() {
    assert_eq!(
        size_of::<NativeCscCalcDiagnostic>(),
        size_of::<PriorDiagnostic>()
    );
    assert_eq!(
        align_of::<NativeCscCalcDiagnostic>(),
        align_of::<PriorDiagnostic>()
    );
    let source = "C=complex(A,A); F=fft(C); G=ifft(F); X=real(G); Y=imag(G);";
    let shape = Shape::new(&[4, 1], native_layout::POLICY).unwrap();
    let spec = NativeInputSpec {
        desc: Desc {
            kind: Kind::DenseF64,
            shape,
            nnz: 0,
        },
        layout: Some(native_layout::from_shape(shape, ROOT).unwrap()),
    };
    let seeds = BTreeMap::from([(
        "A".into(),
        native_program::OwnerSeed {
            class: 0,
            bytes: 32,
        },
    )]);
    let program = native_program::NativeProgram::compile_profiled(
        source,
        vec![("A".into(), spec)],
        native_limits(),
        NativeBindingPolicy::FreshInputsFrozen,
        &seeds,
        0,
        16 * 1024 * 1024,
        GemmProfile::OrdinaryF64V1,
    )
    .unwrap();
    assert_eq!(program.complex_counts().unwrap(), [1, 1, 1]);
    assert_eq!(program.fft_counts().unwrap(), [1, 1]);
    let expected = program.metadata
        + 5 * size_of::<ComplexDenseMetadataRole>() as u64
        + 2 * size_of::<NativeFftReceiptV1>() as u64
        + size_of::<FftDiagnosticAllocationRole>() as u64;
    let path = Temp(std::env::temp_dir().join(format!(
        "nv-n7e2-metadata-r-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    let mut b = b"NVDENSE1".to_vec();
    for w in [
        4u64,
        1,
        1f64.to_bits(),
        2f64.to_bits(),
        3f64.to_bits(),
        4f64.to_bits(),
    ] {
        b.extend(w.to_le_bytes());
    }
    std::fs::write(&path.0, b).unwrap();
    let l = ResourceLimitsV1 {
        resident_bytes: 160,
        work_credits: 308,
        payload_bytes: 32,
        disk_bytes: 0,
        workers: 1,
    };
    let no = AtomicBool::new(false);
    let s = run_named(
        source,
        Some("G"),
        &[("A", path.0.as_path())],
        None,
        NativeOutputFormatV1::NvDense1,
        l,
        16 * 1024 * 1024,
        &no,
    )
    .unwrap();
    assert_eq!(f(&s, "program_metadata_bytes"), expected);
    let effective = f(&s, "effective_metadata_bytes");
    assert_eq!(effective, expected + f(&s, "metadata_bytes"));
    let e = run_named(
        source,
        Some("G"),
        &[("A", path.0.as_path())],
        None,
        NativeOutputFormatV1::NvDense1,
        l,
        effective - 1,
        &no,
    )
    .unwrap_err();
    assert_eq!((e.code, e.kernels_started), ("R_NATIVE_METADATA_LIMIT", 0));
    assert_eq!(
        run_named(
            source,
            Some("G"),
            &[("A", path.0.as_path())],
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            effective,
            &no
        )
        .unwrap(),
        s
    );
}
