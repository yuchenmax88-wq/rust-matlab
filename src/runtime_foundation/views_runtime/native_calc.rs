//! Primary native dense profile: the shared compiler/IR/VM, actual tracked
//! finite F64, one explicitly capped job; bounded JSON presentation.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::ledger_v1::{
    ActualGemmBackendV1, F64ErrorV1, FastGemmBackendV1, FileF64Error, GemmCorePhaseV1,
    GemmCoreRejectV1, GemmExecutionProfileV2, JobBudgetV1, LedgerSlotsV1,
    NATIVE_PROGRAM_DEFAULT_METADATA_BYTES, NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3,
    NativeArrayMaterializeKindV1, NativeGemmErrorKindV1, ResourceLedgerCodeV1,
    ResourceLedgerDimensionV1, ResourceLedgerErrorV1, create_native_program_context_v1,
    quote_native_program_context_v1,
};
use crate::resource_context_v1::ledger_v1::{
    CSC_VALIDATION_METADATA_BYTES_V1, CscErrorV1, CscOperandV1, CscShapeV1, NATIVE_CSC_REPIN_ROLE,
    NATIVE_SPMV_BIND_ROLE, NATIVE_SPMV_COMPUTE_ROLE, NativeCscDescriptorV1, NativeFftCauseV1,
    NativeFftErrorV1, NativeFftReceiptV1, create_native_program_context_with_shell_v1,
    native_fft_quote_v1, quote_native_program_context_with_shell_v1,
};
use crate::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use crate::runtime_experimental::{
    CalcDiagnostic, NativeCscCalcDiagnostic, NativeOutputFormatV1, NativePresentationLimitsV1,
};
use crate::runtime_foundation::{
    array_static::ArrayTransform,
    native_layout::{self, NativeBindingPolicy, NativeInputSpec},
};
use host::native_array_v1::{NativeArrayErrorV1, NativeArrayHandleV1};
use host::native_dense_v1::{
    NativeDenseErrorV1, NativeDenseGemmErrorV1, NativeDenseGemmErrorV2, NativeDenseHandleV1,
};
use std::{fmt::Write, fs::File, io::Read, path::Path};
type O<T> = Result<T, CalcDiagnostic>;
fn diag(code: &'static str, stage: &'static str, k: usize) -> CalcDiagnostic {
    CalcDiagnostic {
        kernels_started: k,
        ..CalcDiagnostic::new(code, stage)
    }
}
fn from_failure(f: Failure, stage: &'static str) -> CalcDiagnostic {
    CalcDiagnostic {
        start: f.span.start,
        end: f.span.end,
        ..diag(f.kind, stage, f.kernels_started)
    }
}
fn cancel_check(cancel: &AtomicBool, k: usize) -> O<()> {
    if cancel.load(Ordering::Acquire) {
        Err(diag("R_CANCELLED", "cancel", k))
    } else {
        Ok(())
    }
}
fn fft_source_pin_error(e: ResourceLedgerErrorV1, k: usize) -> CalcDiagnostic {
    if matches!(
        e.code,
        ResourceLedgerCodeV1::ForeignOwner
            | ResourceLedgerCodeV1::StaleToken
            | ResourceLedgerCodeV1::Closed
    ) {
        diag("R_NATIVE_FFT_SOURCE", "execute", k)
    } else {
        ledger(e, "execute", k)
    }
}
fn file_diag(code: &'static str, offset: Option<u64>) -> CalcDiagnostic {
    CalcDiagnostic {
        input_offset: offset,
        ..diag(code, "input", 0)
    }
}
fn format_at(offset: u64) -> CalcDiagnostic {
    file_diag("R_NATIVE_FILE_FORMAT", Some(offset))
}
fn ledger(e: ResourceLedgerErrorV1, stage: &'static str, k: usize) -> CalcDiagnostic {
    let code = match e.code {
        ResourceLedgerCodeV1::ResidentLimit => "R_NATIVE_RESIDENT_LIMIT",
        ResourceLedgerCodeV1::WorkLimit => "R_NATIVE_WORK_LIMIT",
        ResourceLedgerCodeV1::PayloadLimit => "R_NATIVE_PAYLOAD_LIMIT",
        ResourceLedgerCodeV1::DiskLimit => "R_NATIVE_DISK_LIMIT",
        ResourceLedgerCodeV1::MetadataLimit
            if e.dimension == Some(ResourceLedgerDimensionV1::OwnerSlots) =>
        {
            "R_NATIVE_OWNER_LIMIT"
        }
        ResourceLedgerCodeV1::MetadataLimit => "R_NATIVE_METADATA_LIMIT",
        ResourceLedgerCodeV1::Cancelled => return diag("R_CANCELLED", "cancel", k),
        _ => "R_NATIVE_RESOURCE",
    };
    diag(code, stage, k)
}
mod carrier;
mod native_program;
const FAST_HEADER_BOUND: usize = 256;
fn fast_extra(profile: GemmExecutionProfileV2) -> usize {
    if matches!(profile, GemmExecutionProfileV2::OrdinaryFastFmaV1 { .. }) {
        FAST_HEADER_BOUND
    } else {
        0
    }
}
fn write_header(
    out: &mut impl Write,
    profile: GemmExecutionProfileV2,
    committed: u128,
    plan: &str,
) -> std::fmt::Result {
    match profile {
        GemmExecutionProfileV2::OrdinaryF64V1 => write!(
            out,
            r#"{{"schema":3,"status":"computed","scope":"typed-calc-v1","profile":"ordinary-f64-v1","plan":"{plan}","layout":"column-major","source_sha256":""#
        ),
        GemmExecutionProfileV2::OrdinaryFastFmaV1 { backend } => {
            write!(
                out,
                r#"{{"schema":4,"status":"computed","scope":"typed-calc-v1","profile":"ordinary-fast-fma-v1","requested_backend":"{}","actual_backend":"#,
                backend.label()
            )?;
            if committed == 0 {
                out.write_str("null")?;
            } else {
                write!(out, "\"{}\"", backend.label())?;
            }
            write!(
                out,
                r#","gemm_completed_calls":{committed},"plan":"{plan}","layout":"column-major","source_sha256":""#
            )
        }
    }
}
impl GemmAudit {
    fn diagnostic(&self, mut d: CalcDiagnostic, committed: u128) -> CalcDiagnostic {
        if d.fast.is_none()
            && let GemmExecutionProfileV2::OrdinaryFastFmaV1 { backend } = self.requested
        {
            d.fast = Some(crate::runtime_experimental::FastDiagnostic {
                requested: backend,
                actual: self.attempted,
                committed,
                paid: self.paid_work,
                unavailable: None,
            });
        }
        d
    }
}

use crate::resource_context_v1::ledger_v1::{
    NATIVE_DENSE_CHOL_FACTOR_METADATA_ROLES_V1, NATIVE_DENSE_CHOL_REPIN_ROLE_V1,
    NATIVE_DENSE_CHOL_SOLVE_METADATA_ROLES_V1, NativeDenseCholCauseV1, NativeDenseCholDescriptorV1,
    NativeDenseCholErrorV1, NativeDenseCholFactorReceiptV1, NativeDenseCholFactorV1,
    NativeDenseCholSolveReceiptV1, TrackedNativeDenseCholFactorV1,
};
use crate::resource_context_v1::ledger_v1::{
    NATIVE_DENSE_LU_FACTOR_METADATA_ROLES_V1, NATIVE_DENSE_LU_REPIN_ROLE_V1,
    NATIVE_DENSE_LU_SOLVE_METADATA_ROLES_V1, NativeDenseLuCauseV1, NativeDenseLuDescriptorV1,
    NativeDenseLuErrorV1, NativeDenseLuFactorReceiptV1, NativeDenseLuFactorV1,
    NativeDenseLuSolveReceiptV1, TrackedNativeDenseLuFactorV1,
};
use crate::resource_context_v1::ledger_v1::{
    NATIVE_DENSE_QR_COD_CAPPED_FACTOR_METADATA_ROLES_V1,
    NATIVE_DENSE_QR_COD_REPIN_METADATA_ROLE_V1, NATIVE_DENSE_QR_COD_SOLVE_METADATA_ROLES_V1,
    NativeDenseQrCodDescriptorV1, NativeDenseQrCodErrorV1, NativeDenseQrCodFactorReceiptV1,
    NativeDenseQrCodFactorV1, NativeDenseQrCodSolveReceiptV1, NativeDenseQrCodStageV1,
    TrackedNativeDenseQrCodFactorV1,
};
use crate::resource_context_v1::ledger_v1::{
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1, NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2,
    NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2, NATIVE_DENSE_QR_RANKED_SOLVE_METADATA_ROLES_V2,
    NATIVE_DENSE_QR_REPIN_ROLE_V1, NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1, NativeDenseQrCauseV1,
    NativeDenseQrDescriptorV1, NativeDenseQrErrorV1, NativeDenseQrFactorReceiptV1,
    NativeDenseQrFactorV1, NativeDenseQrRankedDescriptorV2, NativeDenseQrRankedErrorV2,
    NativeDenseQrRankedFactorReceiptV2, NativeDenseQrRankedFactorV2,
    NativeDenseQrRankedSolveReceiptV2, NativeDenseQrResultDescriptorV1, NativeDenseQrResultV1,
    NativeDenseQrSolveReceiptV1, QrRankProgressV2, TrackedNativeDenseQrFactorV1,
    TrackedNativeDenseQrRankedFactorV2, TrackedNativeDenseQrResultV1,
};
use crate::resource_context_v1::ledger_v1::{
    NativeCscDefectCauseV1, NativeCscLuCauseV1, NativeCscLuErrorV1, NativeCscLuPolicyV1,
    NativeCscLuProfileV1, NativeCscLuSolvePolicyV1, TrackedNativeCscLuFactorV1,
    native_csc_lu_factor_lengths_v1, native_csc_lu_solve_lengths_v1,
};
use crate::runtime_experimental::native_dense_chol_wire::{
    DenseCholAttempt, DenseCholDiagnostic, DenseCholOperation,
    write_operation as write_chol_operation,
};
use crate::runtime_experimental::native_dense_lu_wire::{
    DenseLuAttempt, DenseLuDiagnostic, DenseLuOperation, write_operation as write_dense_operation,
};
use crate::runtime_experimental::native_dense_qr_wire::{
    DenseQrAttempt, DenseQrCodDiagnostic, DenseQrCodOperation, DenseQrDiagnostic, DenseQrOperation,
    DenseQrRankedDiagnostic, DenseQrRankedOperation, write_cod_operation,
    write_operation as write_qr_operation, write_ranked_operation as write_ranked_qr_operation,
};
/// One bounded transaction audit. Successful staged counts are separate
/// from the failing operation's actual authorized prefix. The ledger owns
/// aggregate spent work; caller commits success count only after publication.
use crate::runtime_experimental::native_lu_wire::{
    LuAttempt, LuDiagnostic, LuOperation, write_operation,
};
// A fresh native program may use exactly one dense factor family. Retain
// its actual typed receipts, not two simultaneous Vec headers/counters.
#[derive(Debug)]
enum DenseAudit {
    Lu(Vec<DenseLuOperation>),
    Chol(Vec<DenseCholOperation>),
    Qr(Vec<DenseQrOperation>),
    QrRanked(Vec<DenseQrRankedOperation>),
    QrCod(Vec<DenseQrCodOperation>),
    Complex,
    ComplexFft(Vec<NativeFftReceiptV1>),
}
#[derive(Debug, Default)]
struct DenseCompleted {
    factor: u16,
    solve: u16,
    solution: u16,
    residual: u16,
}
#[derive(Debug)]
pub(super) struct GemmAudit {
    pub(super) requested: GemmExecutionProfileV2,
    pub(super) attempted: Option<ActualGemmBackendV1>,
    pub(super) completed: u128,
    pub(super) paid_work: u128,
    pub(super) spmv_calls: u128,
    pub(super) spmv_work: u128,
    lu_operations: Vec<LuOperation>,
    factor_calls: usize,
    solve_calls: usize,
    dense: DenseAudit,
    dense_completed: DenseCompleted,
}
impl GemmAudit {
    pub(super) fn new(requested: GemmExecutionProfileV2) -> Self {
        Self {
            requested,
            attempted: None,
            completed: 0,
            paid_work: 0,
            spmv_calls: 0,
            spmv_work: 0,
            lu_operations: Vec::new(),
            factor_calls: 0,
            solve_calls: 0,
            dense: DenseAudit::Lu(Vec::new()),
            dense_completed: DenseCompleted::default(),
        }
    }
    fn dense_operations(&self) -> &[DenseLuOperation] {
        match &self.dense {
            DenseAudit::Lu(v) => v,
            _ => &[],
        }
    }
    fn dense_factor_calls(&self) -> usize {
        if matches!(self.dense, DenseAudit::Lu(_)) {
            usize::from(self.dense_completed.factor)
        } else {
            0
        }
    }
    fn dense_solve_calls(&self) -> usize {
        if matches!(self.dense, DenseAudit::Lu(_)) {
            usize::from(self.dense_completed.solve)
        } else {
            0
        }
    }
    fn dense_available(&self) -> bool {
        matches!(&self.dense,DenseAudit::Lu(v) if v.len()<v.capacity())
    }
    fn record_dense(&mut self, op: DenseLuOperation, s: Span) -> R<()> {
        let DenseAudit::Lu(v) = &mut self.dense else {
            return Err(err("R_NATIVE_RESOURCE", s));
        };
        if v.len() >= v.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let count = if matches!(op, DenseLuOperation::Factor(_)) {
            &mut self.dense_completed.factor
        } else {
            &mut self.dense_completed.solve
        };
        *count = count.checked_add(1).ok_or(err("R_NATIVE_RESOURCE", s))?;
        v.push(op);
        Ok(())
    }
    fn chol_operations(&self) -> &[DenseCholOperation] {
        match &self.dense {
            DenseAudit::Chol(v) => v,
            _ => &[],
        }
    }
    fn chol_factor_calls(&self) -> usize {
        if matches!(self.dense, DenseAudit::Chol(_)) {
            usize::from(self.dense_completed.factor)
        } else {
            0
        }
    }
    fn chol_solve_calls(&self) -> usize {
        if matches!(self.dense, DenseAudit::Chol(_)) {
            usize::from(self.dense_completed.solve)
        } else {
            0
        }
    }
    fn chol_available(&self) -> bool {
        matches!(&self.dense,DenseAudit::Chol(v) if v.len()<v.capacity())
    }
    fn record_chol(&mut self, op: DenseCholOperation, s: Span) -> R<()> {
        let DenseAudit::Chol(v) = &mut self.dense else {
            return Err(err("R_NATIVE_RESOURCE", s));
        };
        if v.len() >= v.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let count = if matches!(op, DenseCholOperation::Factor(_)) {
            &mut self.dense_completed.factor
        } else {
            &mut self.dense_completed.solve
        };
        *count = count.checked_add(1).ok_or(err("R_NATIVE_RESOURCE", s))?;
        v.push(op);
        Ok(())
    }
    fn qr_operations_len(&self) -> usize {
        match &self.dense {
            DenseAudit::Qr(v) => v.len(),
            DenseAudit::QrRanked(v) => v.len(),
            DenseAudit::QrCod(v) => v.len(),
            _ => 0,
        }
    }
    fn qr_factor_calls(&self) -> usize {
        if matches!(
            self.dense,
            DenseAudit::Qr(_) | DenseAudit::QrRanked(_) | DenseAudit::QrCod(_)
        ) {
            usize::from(self.dense_completed.factor)
        } else {
            0
        }
    }
    fn qr_solve_calls(&self) -> usize {
        if matches!(self.dense, DenseAudit::Qr(_) | DenseAudit::QrRanked(_)) {
            usize::from(self.dense_completed.solve)
        } else {
            0
        }
    }
    fn complex_completed(&self) -> [usize; 3] {
        if matches!(self.dense, DenseAudit::Complex | DenseAudit::ComplexFft(_)) {
            [
                self.dense_completed.factor as usize,
                self.dense_completed.solution as usize,
                self.dense_completed.residual as usize,
            ]
        } else {
            [0; 3]
        }
    }
    fn record_complex(&mut self, plane: Option<bool>, s: Span) -> R<()> {
        if !matches!(self.dense, DenseAudit::Complex | DenseAudit::ComplexFft(_)) {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let count = match plane {
            None => &mut self.dense_completed.factor,
            Some(false) => &mut self.dense_completed.solution,
            Some(true) => &mut self.dense_completed.residual,
        };
        *count = count.checked_add(1).ok_or(err("R_NATIVE_RESOURCE", s))?;
        Ok(())
    }
    fn fft_operations(&self) -> &[NativeFftReceiptV1] {
        if let DenseAudit::ComplexFft(v) = &self.dense {
            v
        } else {
            &[]
        }
    }
    fn fft_counts(&self) -> O<[usize; 2]> {
        let mut counts = [0usize; 2];
        for op in self.fft_operations() {
            let i = usize::from(op.inverse);
            counts[i] = counts[i]
                .checked_add(1)
                .ok_or_else(|| diag("R_NATIVE_RESOURCE", "execute", 0))?;
        }
        Ok(counts)
    }
    fn cod_available(&self) -> bool {
        matches!(&self.dense,DenseAudit::QrCod(v) if v.len()<v.capacity())
    }
    fn cod_factor_calls(&self) -> usize {
        if matches!(self.dense, DenseAudit::QrCod(_)) {
            usize::from(self.dense_completed.solve)
        } else {
            0
        }
    }
    fn cod_solve_calls(&self) -> usize {
        if let DenseAudit::QrCod(v) = &self.dense {
            v.len()
                .checked_sub(
                    usize::from(self.dense_completed.factor)
                        + usize::from(self.dense_completed.solve),
                )
                .expect("completed COD row invariant")
        } else {
            0
        }
    }
    fn record_cod(&mut self, op: DenseQrCodOperation, s: Span) -> R<()> {
        let DenseAudit::QrCod(v) = &mut self.dense else {
            return Err(err("R_NATIVE_RESOURCE", s));
        };
        if v.len() >= v.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let count = match op {
            DenseQrCodOperation::PrimaryFactor(_) => Some(&mut self.dense_completed.factor),
            DenseQrCodOperation::CodFactor { .. } => Some(&mut self.dense_completed.solve),
            DenseQrCodOperation::CodSolve(_) => None,
        };
        if let Some(c) = count {
            *c = c.checked_add(1).ok_or(err("R_NATIVE_RESOURCE", s))?;
        }
        v.push(op);
        Ok(())
    }
    fn qr_available(&self, ranked: bool) -> bool {
        match (&self.dense, ranked) {
            (DenseAudit::Qr(v), false) => v.len() < v.capacity(),
            (DenseAudit::QrRanked(v), true) => v.len() < v.capacity(),
            _ => false,
        }
    }
    fn record_ranked_qr(&mut self, op: DenseQrRankedOperation, s: Span) -> R<()> {
        let DenseAudit::QrRanked(v) = &mut self.dense else {
            return Err(err("R_NATIVE_RESOURCE", s));
        };
        if v.len() >= v.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let count = if matches!(op, DenseQrRankedOperation::Factor(_)) {
            &mut self.dense_completed.factor
        } else {
            &mut self.dense_completed.solve
        };
        *count = count.checked_add(1).ok_or(err("R_NATIVE_RESOURCE", s))?;
        v.push(op);
        Ok(())
    }
    fn record_qr(&mut self, op: DenseQrOperation, s: Span) -> R<()> {
        let DenseAudit::Qr(v) = &mut self.dense else {
            return Err(err("R_NATIVE_RESOURCE", s));
        };
        if v.len() >= v.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let count = if matches!(op, DenseQrOperation::Factor(_)) {
            &mut self.dense_completed.factor
        } else {
            &mut self.dense_completed.solve
        };
        *count = count.checked_add(1).ok_or(err("R_NATIVE_RESOURCE", s))?;
        v.push(op);
        Ok(())
    }
    fn qr_projected(&mut self, residual: bool, s: Span) -> R<()> {
        if !matches!(
            self.dense,
            DenseAudit::Qr(_) | DenseAudit::QrRanked(_) | DenseAudit::QrCod(_)
        ) {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let v = if residual {
            &mut self.dense_completed.residual
        } else {
            &mut self.dense_completed.solution
        };
        *v = v.checked_add(1).ok_or(err("R_NATIVE_RESOURCE", s))?;
        Ok(())
    }
    fn succeeded(&mut self, actual: ActualGemmBackendV1) {
        self.attempted = Some(actual);
        self.paid_work = 0;
        self.completed = self.completed.checked_add(1).expect("proved kernel count");
    }

    fn failed(&mut self, actual: Option<ActualGemmBackendV1>, authorized: u128) {
        self.attempted = actual;
        self.paid_work = authorized;
    }
}
pub(in crate::runtime_foundation) struct NativeExecution<'a> {
    job: &'a JobBudgetV1,
    cancel: &'a AtomicBool,
    failure: Option<CalcDiagnostic>,
    audit: &'a mut GemmAudit,
}
fn canonical_dense_owner(value: &Value, s: Span) -> R<&TrackedF64V1> {
    let (dense, layout) = value
        .native_parts()
        .ok_or(err("R_NATIVE_DENSE_LU_SCOPE", s))?;
    let owner = dense
        .tracked_f64_owner()
        .ok_or(err("R_NATIVE_DENSE_LU_SCOPE", s))?;
    if !native_layout::canonical(native_layout::NativeLayout {
        layout,
        backing_len: owner.len(),
    }) {
        return Err(err("R_NATIVE_DENSE_LU_SHAPE", s));
    }
    Ok(owner)
}
fn canonical_chol_owner(value: &Value, s: Span) -> R<&TrackedF64V1> {
    let (dense, layout) = value
        .native_parts()
        .ok_or(err("R_NATIVE_DENSE_CHOL_SCOPE", s))?;
    let owner = dense
        .tracked_f64_owner()
        .ok_or(err("R_NATIVE_DENSE_CHOL_SCOPE", s))?;
    if !native_layout::canonical(native_layout::NativeLayout {
        layout,
        backing_len: owner.len(),
    }) {
        return Err(err("R_NATIVE_DENSE_CHOL_SHAPE", s));
    }
    Ok(owner)
}
fn valid_qr_solve(
    receipt: &NativeDenseQrSolveReceiptV1,
    f: &NativeDenseQrDescriptorV1,
    b: &PinnedF64V1<'_>,
    out: &NativeDenseQrResultV1<'_>,
    shape: Shape,
) -> bool {
    !(receipt.factor != *f
        || receipt.rhs_owner_id != b.owner_id()
        || receipt.output_owner_id != out.solution().owner_id()
        || receipt.residual_owner_id != out.residual().owner_id()
        || receipt.output_shape != [shape.axes()[0], shape.axes()[1]]
        || receipt.residual_shape != [1, shape.axes()[1]]
        || receipt.output_capacity_bytes != out.solution().capacity_bytes()
        || receipt.residual_capacity_bytes != out.residual().capacity_bytes()
        || receipt.output_owner_id == receipt.residual_owner_id)
}
fn canonical_qr_owner(value: &Value, s: Span) -> R<&TrackedF64V1> {
    let (dense, layout) = value
        .native_parts()
        .ok_or(err("R_NATIVE_DENSE_QR_SCOPE", s))?;
    let owner = dense
        .tracked_f64_owner()
        .ok_or(err("R_NATIVE_DENSE_QR_SCOPE", s))?;
    if !native_layout::canonical(native_layout::NativeLayout {
        layout,
        backing_len: owner.len(),
    }) {
        return Err(err("R_NATIVE_DENSE_QR_SHAPE", s));
    }
    Ok(owner)
}
impl NativeExecution<'_> {
    fn fail_dense_lu(
        &mut self,
        error: NativeDenseLuErrorV1,
        operation: DenseLuAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        let mut d = diag("R_NATIVE_DENSE_LU", "execute", k);
        d.start = s.start;
        d.end = s.end;
        d.sparse = Some(NativeCscCalcDiagnostic::DenseLu(Arc::new(
            DenseLuDiagnostic {
                operation,
                dense_factor_calls: self.audit.dense_factor_calls(),
                dense_solve_calls: self.audit.dense_solve_calls(),
                error,
            },
        )));
        self.failure = Some(d);
        Failure {
            kind: "R_NATIVE_DENSE_LU",
            span: s,
            kernels_started: k,
        }
    }
    fn dense_pin_error(
        &mut self,
        e: ResourceLedgerErrorV1,
        operation: DenseLuAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        self.fail_dense_lu(
            NativeDenseLuErrorV1 {
                cause: NativeDenseLuCauseV1::Ledger {
                    role: None,
                    phase: None,
                    error: e,
                },
                reserved_work: 0,
                requested_bytes: [0; 2],
                actual_capacity_bytes: [None; 2],
            },
            operation,
            s,
            k,
        )
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn dense_lu(
        &mut self,
        matrix: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let owner = canonical_dense_owner(matrix, s)?;
        if !self.audit.dense_available() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.dense_pin_error(e, DenseLuAttempt::Factor, s, k)),
        };
        let (f, receipt) = match job.factor_native_dense_lu_v1(&a, shape.axes()[0], cancel) {
            Ok(v) => v,
            Err(e) => return Err(self.fail_dense_lu(e, DenseLuAttempt::Factor, s, k)),
        };
        if receipt.descriptor != f.descriptor()
            || receipt.descriptor.source_owner_id != a.owner_id()
            || receipt.descriptor.source_capacity_bytes != a.capacity_bytes()
            || receipt.descriptor.n != shape.axes()[0]
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit
            .record_dense(DenseLuOperation::Factor(receipt), s)?;
        Ok(Value::TrackedDenseLu(shape, Arc::new(f.share())))
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn dense_solve(
        &mut self,
        matrix: &Value,
        factor: &Value,
        rhs: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let owner = canonical_dense_owner(matrix, s)?;
        let rhs = canonical_dense_owner(rhs, s)?;
        let Value::TrackedDenseLu(_, factor) = factor else {
            return Err(err("R_NATIVE_DENSE_LU_SCOPE", s));
        };
        if !self.audit.dense_available() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.dense_pin_error(e, DenseLuAttempt::Solve, s, k)),
        };
        let f = match job.pin_native_dense_lu_factor(factor, cancel) {
            Ok(f) => f,
            Err(e) => return Err(self.fail_dense_lu(e, DenseLuAttempt::Repin, s, k)),
        };
        let b = match job.pin_f64(rhs, cancel) {
            Ok(b) => b,
            Err(e) => return Err(self.dense_pin_error(e, DenseLuAttempt::Solve, s, k)),
        };
        let (out, receipt) = match job.solve_native_dense_lu_v1(&a, &f, &b, shape.axes()[1], cancel)
        {
            Ok(v) => v,
            Err(e) => return Err(self.fail_dense_lu(e, DenseLuAttempt::Solve, s, k)),
        };
        if receipt.factor != f.descriptor()
            || receipt.rhs_owner_id != b.owner_id()
            || receipt.output_owner_id != out.owner_id()
            || receipt.rhs_shape != [shape.axes()[0], shape.axes()[1]]
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit
            .record_dense(DenseLuOperation::Solve(receipt), s)?;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            out.share(),
        )))
    }

    fn fail_dense_chol(
        &mut self,
        error: NativeDenseCholErrorV1,
        operation: DenseCholAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        let mut d = diag("R_NATIVE_DENSE_CHOL", "execute", k);
        d.start = s.start;
        d.end = s.end;
        d.sparse = Some(NativeCscCalcDiagnostic::DenseChol(Arc::new(
            DenseCholDiagnostic {
                operation,
                chol_factor_calls: self.audit.chol_factor_calls(),
                chol_solve_calls: self.audit.chol_solve_calls(),
                error,
            },
        )));
        self.failure = Some(d);
        Failure {
            kind: "R_NATIVE_DENSE_CHOL",
            span: s,
            kernels_started: k,
        }
    }
    fn chol_pin_error(
        &mut self,
        e: ResourceLedgerErrorV1,
        operation: DenseCholAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        self.fail_dense_chol(
            NativeDenseCholErrorV1 {
                cause: NativeDenseCholCauseV1::Ledger {
                    role: None,
                    phase: None,
                    error: e,
                },
                reserved_work: 0,
                requested_bytes: [0; 1],
                actual_capacity_bytes: [None; 1],
            },
            operation,
            s,
            k,
        )
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn dense_chol(
        &mut self,
        matrix: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let owner = canonical_chol_owner(matrix, s)?;
        if !self.audit.chol_available() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.chol_pin_error(e, DenseCholAttempt::Factor, s, k)),
        };
        let (f, receipt) = match job.factor_native_dense_chol_v1(&a, shape.axes()[0], cancel) {
            Ok(v) => v,
            Err(e) => return Err(self.fail_dense_chol(e, DenseCholAttempt::Factor, s, k)),
        };
        if receipt.descriptor != f.descriptor()
            || receipt.descriptor.source_owner_id != a.owner_id()
            || receipt.descriptor.source_capacity_bytes != a.capacity_bytes()
            || receipt.descriptor.n != shape.axes()[0]
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit
            .record_chol(DenseCholOperation::Factor(receipt), s)?;
        Ok(Value::TrackedDenseChol(shape, Arc::new(f.share())))
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn dense_chol_solve(
        &mut self,
        matrix: &Value,
        factor: &Value,
        rhs: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let owner = canonical_chol_owner(matrix, s)?;
        let rhs = canonical_chol_owner(rhs, s)?;
        let Value::TrackedDenseChol(_, factor) = factor else {
            return Err(err("R_NATIVE_DENSE_CHOL_SCOPE", s));
        };
        if !self.audit.chol_available() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.chol_pin_error(e, DenseCholAttempt::Solve, s, k)),
        };
        let f = match job.pin_native_dense_chol_factor(factor, cancel) {
            Ok(f) => f,
            Err(e) => return Err(self.fail_dense_chol(e, DenseCholAttempt::Repin, s, k)),
        };
        let b = match job.pin_f64(rhs, cancel) {
            Ok(b) => b,
            Err(e) => return Err(self.chol_pin_error(e, DenseCholAttempt::Solve, s, k)),
        };
        let (out, receipt) =
            match job.solve_native_dense_chol_v1(&a, &f, &b, shape.axes()[1], cancel) {
                Ok(v) => v,
                Err(e) => return Err(self.fail_dense_chol(e, DenseCholAttempt::Solve, s, k)),
            };
        if receipt.factor != f.descriptor()
            || receipt.rhs_owner_id != b.owner_id()
            || receipt.output_owner_id != out.owner_id()
            || receipt.rhs_shape != [shape.axes()[0], shape.axes()[1]]
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit
            .record_chol(DenseCholOperation::Solve(receipt), s)?;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            out.share(),
        )))
    }

    fn fail_dense_qr(
        &mut self,
        error: NativeDenseQrErrorV1,
        operation: DenseQrAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        let mut d = diag("R_NATIVE_DENSE_QR", "execute", k);
        d.start = s.start;
        d.end = s.end;
        d.sparse = Some(NativeCscCalcDiagnostic::DenseQr(Arc::new(
            DenseQrDiagnostic {
                operation,
                qr_factor_calls: self.audit.qr_factor_calls(),
                qr_solve_calls: self.audit.qr_solve_calls(),
                error,
            },
        )));
        self.failure = Some(d);
        Failure {
            kind: "R_NATIVE_DENSE_QR",
            span: s,
            kernels_started: k,
        }
    }
    fn qr_pin_error(
        &mut self,
        e: ResourceLedgerErrorV1,
        operation: DenseQrAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        self.fail_dense_qr(
            NativeDenseQrErrorV1 {
                cause: NativeDenseQrCauseV1::Ledger {
                    role: None,
                    phase: None,
                    error: e,
                },
                reserved_work: 0,
                requested_bytes: [0; 3],
                actual_capacity_bytes: [None; 3],
            },
            operation,
            s,
            k,
        )
    }
    fn fail_ranked_qr(
        &mut self,
        error: NativeDenseQrRankedErrorV2,
        operation: DenseQrAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        let mut d = diag("R_NATIVE_DENSE_QR", "execute", k);
        d.start = s.start;
        d.end = s.end;
        if matches!(self.audit.dense, DenseAudit::QrCod(_)) {
            d.sparse = Some(NativeCscCalcDiagnostic::DenseQrCod(Arc::new(
                DenseQrCodDiagnostic {
                    common: DenseQrDiagnostic {
                        operation,
                        qr_factor_calls: self.audit.qr_factor_calls(),
                        qr_solve_calls: 0,
                        error: error.common,
                    },
                    rank_progress: error.rank_progress,
                    cod_stage: None,
                    rank_capacity: None,
                    cod_factor_calls: self.audit.cod_factor_calls(),
                    cod_solve_calls: self.audit.cod_solve_calls(),
                    view_counts: None,
                    cod_counts: None,
                },
            )));
        } else {
            d.sparse = Some(NativeCscCalcDiagnostic::DenseQrRanked(Arc::new(
                DenseQrRankedDiagnostic {
                    common: DenseQrDiagnostic {
                        operation,
                        qr_factor_calls: self.audit.qr_factor_calls(),
                        qr_solve_calls: self.audit.qr_solve_calls(),
                        error: error.common,
                    },
                    rank_progress: error.rank_progress,
                },
            )));
        }
        self.failure = Some(d);
        Failure {
            kind: "R_NATIVE_DENSE_QR",
            span: s,
            kernels_started: k,
        }
    }
    fn ranked_qr_pin_error(
        &mut self,
        e: ResourceLedgerErrorV1,
        operation: DenseQrAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        self.fail_ranked_qr(
            NativeDenseQrRankedErrorV2 {
                common: NativeDenseQrErrorV1 {
                    cause: NativeDenseQrCauseV1::Ledger {
                        role: None,
                        phase: None,
                        error: e,
                    },
                    reserved_work: 0,
                    requested_bytes: [0; 3],
                    actual_capacity_bytes: [None; 3],
                },
                rank_progress: if matches!(operation, DenseQrAttempt::Factor) {
                    Some(QrRankProgressV2::default())
                } else {
                    None
                },
            },
            operation,
            s,
            k,
        )
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn dense_qr_ranked(
        &mut self,
        matrix: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let owner = canonical_qr_owner(matrix, s)?;
        if !self.audit.qr_available(true) && !self.audit.cod_available() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.ranked_qr_pin_error(e, DenseQrAttempt::Factor, s, k)),
        };
        let (f, receipt) = match job.factor_native_dense_qr_ranked_v2(
            &a,
            shape.axes()[0],
            shape.axes()[1],
            cancel,
        ) {
            Ok(v) => v,
            Err(e) => return Err(self.fail_ranked_qr(e, DenseQrAttempt::Factor, s, k)),
        };
        let d = f.descriptor();
        if receipt.common.descriptor != d.common
            || receipt.rank != d.rank
            || receipt.common.descriptor.source_owner_id != a.owner_id()
            || receipt.common.descriptor.source_capacity_bytes != a.capacity_bytes()
            || d.common.m != shape.axes()[0]
            || d.common.n != shape.axes()[1]
        {
            return Err(err("R_IR_TYPE", s));
        }
        if matches!(self.audit.dense, DenseAudit::QrCod(_)) {
            self.audit
                .record_cod(DenseQrCodOperation::PrimaryFactor(receipt), s)?;
        } else {
            self.audit
                .record_ranked_qr(DenseQrRankedOperation::Factor(receipt), s)?;
        }
        Ok(Value::TrackedDenseQrRanked(shape, Arc::new(f.share())))
    }
    #[inline(never)]
    fn dense_qr_ranked_solve(
        &mut self,
        matrix: &Value,
        factor: &TrackedNativeDenseQrRankedFactorV2,
        rhs: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let owner = canonical_qr_owner(matrix, s)?;
        let rhs = canonical_qr_owner(rhs, s)?;
        if !self.audit.qr_available(true) {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.ranked_qr_pin_error(e, DenseQrAttempt::Solve, s, k)),
        };
        let f = match job.pin_native_dense_qr_ranked_factor_v2(factor, cancel) {
            Ok(f) => f,
            Err(e) => return Err(self.fail_ranked_qr(e, DenseQrAttempt::Repin, s, k)),
        };
        let b = match job.pin_f64(rhs, cancel) {
            Ok(b) => b,
            Err(e) => return Err(self.ranked_qr_pin_error(e, DenseQrAttempt::Solve, s, k)),
        };
        let (out, receipt) =
            match job.solve_native_dense_qr_ranked_v2(&a, &f, &b, shape.axes()[1], cancel) {
                Ok(v) => v,
                Err(e) => return Err(self.fail_ranked_qr(e, DenseQrAttempt::Solve, s, k)),
            };
        let d = f.descriptor();
        if receipt.rank != d.rank || !valid_qr_solve(&receipt.common, &d.common, &b, &out, shape) {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit
            .record_ranked_qr(DenseQrRankedOperation::Solve(receipt), s)?;
        Ok(Value::TrackedQrResult(shape, Arc::new(out.share())))
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn complex(
        &mut self,
        real: &Value,
        imag: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            if !matches!(
                self.audit.dense,
                DenseAudit::Complex | DenseAudit::ComplexFft(_)
            ) {
                return Err(diag("R_NATIVE_COMPLEX_SCOPE", "execute", k));
            }
            if real.shape() != shape || imag.shape() != shape {
                return Err(diag("R_NATIVE_COMPLEX_SHAPE", "execute", k));
            }
            let owner = |v: &Value| -> O<TrackedF64V1> {
                let (d, l) = v
                    .native_parts()
                    .ok_or_else(|| diag("R_NATIVE_COMPLEX_SCOPE", "execute", k))?;
                let o = d
                    .tracked_f64_owner()
                    .ok_or_else(|| diag("R_NATIVE_COMPLEX_SCOPE", "execute", k))?;
                if !native_layout::canonical(native_layout::NativeLayout {
                    layout: l,
                    backing_len: o.len(),
                }) {
                    return Err(diag("R_NATIVE_COMPLEX_SCOPE", "execute", k));
                }
                Ok(o.clone())
            };
            let a = owner(real)?;
            let b = owner(imag)?;
            let r = self
                .job
                .pin_f64(&a, self.cancel)
                .map_err(|e| ledger(e, "execute", k))?;
            let i = self
                .job
                .pin_f64(&b, self.cancel)
                .map_err(|e| ledger(e, "execute", k))?;
            if r.owner_id() != a.owner_id() || i.owner_id() != b.owner_id() {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            let v = Value::dense(
                Dense::from_proven_tracked_c64(shape, [r.share(), i.share()])
                    .map_err(|_| diag("R_NATIVE_COMPLEX_SHAPE", "execute", k))?,
            );
            cancel_check(self.cancel, k)?;
            Ok(v)
        })();
        let v = result.map_err(|mut d| {
            d.start = s.start;
            d.end = s.end;
            let f = Failure {
                kind: d.code,
                span: s,
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })?;
        self.audit.record_complex(None, s)?;
        Ok(v)
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn complex_project(
        &mut self,
        value: &Value,
        imag: bool,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            if !matches!(
                self.audit.dense,
                DenseAudit::Complex | DenseAudit::ComplexFft(_)
            ) {
                return Err(diag("R_NATIVE_COMPLEX_SCOPE", "execute", k));
            }
            if value.shape() != shape {
                return Err(diag("R_NATIVE_COMPLEX_SHAPE", "execute", k));
            }
            let o = &value
                .native_complex_owners()
                .ok_or_else(|| diag("R_NATIVE_COMPLEX_SCOPE", "execute", k))?[usize::from(imag)];
            let pin = self
                .job
                .pin_f64(o, self.cancel)
                .map_err(|e| ledger(e, "execute", k))?;
            if pin.owner_id() != o.owner_id() || pin.len() != shape.logical() {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            let v = Value::dense(Dense::from_proven_tracked_f64(shape, pin.share()));
            cancel_check(self.cancel, k)?;
            Ok(v)
        })();
        let v = result.map_err(|mut d| {
            d.start = s.start;
            d.end = s.end;
            let f = Failure {
                kind: d.code,
                span: s,
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })?;
        self.audit.record_complex(Some(imag), s)?;
        Ok(v)
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn fft(
        &mut self,
        value: &Value,
        inverse: bool,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            let DenseAudit::ComplexFft(rows) = &self.audit.dense else {
                return Err(diag("R_NATIVE_COMPLEX_SCOPE", "execute", k));
            };
            if rows.len() == rows.capacity() {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            if value.shape() != shape || !matches!(shape.axes(), [_] | [1, _] | [_, 1]) {
                return Err(diag("R_NATIVE_FFT_SOURCE", "execute", k));
            }
            let (first, second) = if let Some(owners) = value.native_complex_owners() {
                (&owners[0], Some(&owners[1]))
            } else {
                let (d, l) = value
                    .native_parts()
                    .ok_or_else(|| diag("R_NATIVE_FFT_SOURCE", "execute", k))?;
                let owner = d
                    .tracked_f64_owner()
                    .ok_or_else(|| diag("R_NATIVE_FFT_SOURCE", "execute", k))?;
                if !native_layout::canonical(native_layout::NativeLayout {
                    layout: l,
                    backing_len: owner.len(),
                }) {
                    return Err(diag("R_NATIVE_FFT_SOURCE", "execute", k));
                }
                (owner, None)
            };
            let q = native_fft_quote_v1(shape.logical(), second.is_some(), inverse)
                .ok_or_else(|| diag("R_NATIVE_FFT_SOURCE", "execute", k))?;
            let real = self
                .job
                .pin_f64(first, self.cancel)
                .map_err(|e| fft_source_pin_error(e, k))?;
            let (output, receipt) = if let Some(second) = second {
                let imag = self
                    .job
                    .pin_f64(second, self.cancel)
                    .map_err(|e| fft_source_pin_error(e, k))?;
                self.job
                    .fft_native_c64_v1(&[real, imag], inverse, self.cancel)
            } else {
                self.job.fft_native_f64_v1(&real, inverse, self.cancel)
            }
            .map_err(|e| {
                let mut d = match e.cause {
                    NativeFftCauseV1::Ledger(e) => ledger(e, "execute", k),
                    NativeFftCauseV1::ForeignContext
                    | NativeFftCauseV1::WrongJob
                    | NativeFftCauseV1::Shape
                    | NativeFftCauseV1::Length => diag("R_NATIVE_FFT_SOURCE", "execute", k),
                    NativeFftCauseV1::Nonfinite { .. } => {
                        diag("R_NATIVE_FFT_NONFINITE", "execute", k)
                    }
                    NativeFftCauseV1::Invariant => diag("R_NATIVE_RESOURCE", "execute", k),
                };
                d.sparse = Some(NativeCscCalcDiagnostic::Fft(Arc::new(e)));
                d
            })?;
            if receipt.n != q.n
                || receipt.complex != q.complex
                || receipt.inverse != q.inverse
                || receipt.source_owner_ids
                    != [Some(first.owner_id()), second.map(TrackedF64V1::owner_id)]
                || receipt.source_capacity_bytes
                    != [
                        Some(first.capacity_bytes()),
                        second.map(TrackedF64V1::capacity_bytes),
                    ]
                || receipt.output_owner_ids != output.each_ref().map(|x| x.owner_id())
                || receipt.output_capacity_bytes != output.each_ref().map(|x| x.capacity_bytes())
                || output.iter().any(|x| x.len() != q.n)
                || output[0].owner_id() == output[1].owner_id()
                || receipt
                    .source_owner_ids
                    .iter()
                    .flatten()
                    .any(|id| receipt.output_owner_ids.contains(id))
                || receipt
                    .output_capacity_bytes
                    .iter()
                    .zip(q.output_bytes)
                    .any(|(actual, requested)| *actual < requested)
                || receipt.reserved_work != q.work
                || receipt.paid_work != q.work
                || receipt.counts.copied_pairs != q.copied_pairs
                || receipt.counts.twiddles != q.twiddles
                || receipt.counts.butterflies != q.butterflies
                || receipt.counts.normalized_pairs != q.normalized_pairs
                || receipt.counts.adoption_words != q.adoption_words
            {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            let v = Value::dense(
                Dense::from_proven_tracked_c64(shape, output.each_ref().map(|p| p.share()))
                    .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?,
            );
            cancel_check(self.cancel, k)?;
            Ok((v, receipt))
        })();
        let (v, receipt) = result.map_err(|mut d| {
            d.start = s.start;
            d.end = s.end;
            let f = Failure {
                kind: d.code,
                span: s,
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })?;
        let DenseAudit::ComplexFft(rows) = &mut self.audit.dense else {
            return Err(err("R_NATIVE_RESOURCE", s));
        };
        if rows.len() == rows.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        rows.push(receipt);
        Ok(v)
    }
    #[inline(never)]
    fn fail_cod(
        &mut self,
        error: NativeDenseQrCodErrorV1,
        capacity: u64,
        s: Span,
        k: usize,
    ) -> Failure {
        let operation = match error.stage {
            NativeDenseQrCodStageV1::Factor => DenseQrAttempt::CodFactor,
            NativeDenseQrCodStageV1::Solve => DenseQrAttempt::CodSolve,
            NativeDenseQrCodStageV1::Repin => DenseQrAttempt::CodRepin,
        };
        let code = "R_NATIVE_DENSE_QR_COD";
        let mut d = diag(code, "execute", k);
        d.start = s.start;
        d.end = s.end;
        d.sparse = Some(NativeCscCalcDiagnostic::DenseQrCod(Arc::new(
            DenseQrCodDiagnostic {
                common: DenseQrDiagnostic {
                    operation,
                    qr_factor_calls: self.audit.qr_factor_calls(),
                    qr_solve_calls: 0,
                    error: error.common,
                },
                rank_progress: None,
                cod_stage: Some(error.stage),
                rank_capacity: Some(capacity),
                cod_factor_calls: self.audit.cod_factor_calls(),
                cod_solve_calls: self.audit.cod_solve_calls(),
                view_counts: error.view_counts,
                cod_counts: error.cod_counts,
            },
        )));
        self.failure = Some(d);
        Failure {
            kind: code,
            span: s,
            kernels_started: k,
        }
    }
    fn cod_pin_error(
        &mut self,
        error: ResourceLedgerErrorV1,
        stage: NativeDenseQrCodStageV1,
        capacity: u64,
        s: Span,
        k: usize,
    ) -> Failure {
        self.fail_cod(
            NativeDenseQrCodErrorV1 {
                common: NativeDenseQrErrorV1 {
                    cause: NativeDenseQrCauseV1::Ledger {
                        role: None,
                        phase: None,
                        error,
                    },
                    reserved_work: 0,
                    requested_bytes: [0; 3],
                    actual_capacity_bytes: [None; 3],
                },
                stage,
                view_counts: None,
                cod_counts: None,
            },
            capacity,
            s,
            k,
        )
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn qr_cod_factor(
        &mut self,
        matrix: &Value,
        factor: &Value,
        capacity: u64,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        use NativeDenseQrCodStageV1::Factor;
        let owner = canonical_qr_owner(matrix, s)?;
        let Value::TrackedDenseQrRanked(_, factor) = factor else {
            return Err(err("R_NATIVE_DENSE_QR_COD_SCOPE", s));
        };
        if !self.audit.cod_available() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(x) => x,
            Err(e) => return Err(self.cod_pin_error(e, Factor, capacity, s, k)),
        };
        let f = match job.pin_native_dense_qr_ranked_factor_v2(factor, cancel) {
            Ok(x) => x,
            Err(e) => {
                return Err(self.fail_cod(
                    NativeDenseQrCodErrorV1 {
                        common: e.common,
                        stage: NativeDenseQrCodStageV1::Repin,
                        view_counts: None,
                        cod_counts: None,
                    },
                    capacity,
                    s,
                    k,
                ));
            }
        };
        let (c, receipt) =
            match job.factor_native_dense_qr_cod_with_rank_cap_v1(&a, &f, capacity, cancel) {
                Ok(x) => x,
                Err(e) => return Err(self.fail_cod(e, capacity, s, k)),
            };
        let d = c.descriptor();
        if receipt.descriptor != d
            || d.primary != f.descriptor()
            || shape.axes() != [d.primary.common.m, d.primary.common.n]
            || d.primary.rank.numerical_rank > capacity
            || receipt.secondary.as_ref().map(|r| r.descriptor) != d.secondary
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit
            .record_cod(DenseQrCodOperation::CodFactor { capacity, receipt }, s)?;
        Ok(Value::TrackedDenseQrCod(shape, Arc::new(c.share())))
    }
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(in crate::runtime_foundation) fn qr_cod_solve(
        &mut self,
        matrix: &Value,
        factor: &Value,
        cod: &Value,
        rhs: &Value,
        capacity: u64,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        use NativeDenseQrCodStageV1::{Repin, Solve};
        let owner = canonical_qr_owner(matrix, s)?;
        let rhs = canonical_qr_owner(rhs, s)?;
        let (Value::TrackedDenseQrRanked(_, factor), Value::TrackedDenseQrCod(_, cod)) =
            (factor, cod)
        else {
            return Err(err("R_NATIVE_DENSE_QR_COD_SCOPE", s));
        };
        if !self.audit.cod_available() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(x) => x,
            Err(e) => return Err(self.cod_pin_error(e, Solve, capacity, s, k)),
        };
        let f = match job.pin_native_dense_qr_ranked_factor_v2(factor, cancel) {
            Ok(x) => x,
            Err(e) => {
                return Err(self.fail_cod(
                    NativeDenseQrCodErrorV1 {
                        common: e.common,
                        stage: Repin,
                        view_counts: None,
                        cod_counts: None,
                    },
                    capacity,
                    s,
                    k,
                ));
            }
        };
        let c = match job.pin_native_dense_qr_cod_factor_v1(cod, &a, &f, cancel) {
            Ok(x) => x,
            Err(e) => return Err(self.fail_cod(e, capacity, s, k)),
        };
        let d = c.descriptor();
        if capacity > d.primary.common.m.min(d.primary.common.n)
            || d.primary.rank.numerical_rank > capacity
            || d.primary.common.n != shape.axes()[0]
        {
            return Err(err("R_IR_TYPE", s));
        }

        let b = match job.pin_f64(rhs, cancel) {
            Ok(x) => x,
            Err(e) => return Err(self.cod_pin_error(e, Solve, capacity, s, k)),
        };
        let (out, receipt) =
            match job.solve_native_dense_qr_cod_v1(&a, &f, &c, &b, shape.axes()[1], cancel) {
                Ok(x) => x,
                Err(e) => return Err(self.fail_cod(e, capacity, s, k)),
            };
        if receipt.factor != d
            || d.primary != f.descriptor()
            || !valid_qr_solve(&receipt.common, &d.primary.common, &b, &out, shape)
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit
            .record_cod(DenseQrCodOperation::CodSolve(receipt), s)?;
        Ok(Value::TrackedQrResult(shape, Arc::new(out.share())))
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn dense_qr(
        &mut self,
        matrix: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let owner = canonical_qr_owner(matrix, s)?;
        if !self.audit.qr_available(false) {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.qr_pin_error(e, DenseQrAttempt::Factor, s, k)),
        };
        let (f, receipt) =
            match job.factor_native_dense_qr_v1(&a, shape.axes()[0], shape.axes()[1], cancel) {
                Ok(v) => v,
                Err(e) => return Err(self.fail_dense_qr(e, DenseQrAttempt::Factor, s, k)),
            };
        if receipt.descriptor != f.descriptor()
            || receipt.descriptor.source_owner_id != a.owner_id()
            || receipt.descriptor.source_capacity_bytes != a.capacity_bytes()
            || receipt.descriptor.m != shape.axes()[0]
            || receipt.descriptor.n != shape.axes()[1]
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit.record_qr(DenseQrOperation::Factor(receipt), s)?;
        Ok(Value::TrackedDenseQr(shape, Arc::new(f.share())))
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn dense_qr_solve(
        &mut self,
        matrix: &Value,
        factor: &Value,
        rhs: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        if let Value::TrackedDenseQrRanked(_, f) = factor {
            return self.dense_qr_ranked_solve(matrix, f, rhs, shape, s, k);
        }
        let owner = canonical_qr_owner(matrix, s)?;
        let rhs = canonical_qr_owner(rhs, s)?;
        let Value::TrackedDenseQr(_, factor) = factor else {
            return Err(err("R_NATIVE_DENSE_QR_SCOPE", s));
        };
        if !self.audit.qr_available(false) {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_f64(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.qr_pin_error(e, DenseQrAttempt::Solve, s, k)),
        };
        let f = match job.pin_native_dense_qr_factor(factor, cancel) {
            Ok(f) => f,
            Err(e) => return Err(self.fail_dense_qr(e, DenseQrAttempt::Repin, s, k)),
        };
        let b = match job.pin_f64(rhs, cancel) {
            Ok(b) => b,
            Err(e) => return Err(self.qr_pin_error(e, DenseQrAttempt::Solve, s, k)),
        };
        let (out, receipt) = match job.solve_native_dense_qr_v1(&a, &f, &b, shape.axes()[1], cancel)
        {
            Ok(v) => v,
            Err(e) => return Err(self.fail_dense_qr(e, DenseQrAttempt::Solve, s, k)),
        };
        if receipt.factor != f.descriptor()
            || receipt.rhs_owner_id != b.owner_id()
            || receipt.output_owner_id != out.solution().owner_id()
            || receipt.residual_owner_id != out.residual().owner_id()
            || receipt.output_shape != [shape.axes()[0], shape.axes()[1]]
            || receipt.residual_shape != [1, shape.axes()[1]]
            || receipt.output_capacity_bytes != out.solution().capacity_bytes()
            || receipt.residual_capacity_bytes != out.residual().capacity_bytes()
            || receipt.output_owner_id == receipt.residual_owner_id
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit.record_qr(DenseQrOperation::Solve(receipt), s)?;
        Ok(Value::TrackedQrResult(shape, Arc::new(out.share())))
    }

    pub(in crate::runtime_foundation) fn qr_project(
        &mut self,
        value: &Value,
        residual: bool,
        shape: Shape,
        s: Span,
    ) -> R<Value> {
        let Value::TrackedQrResult(_, result) = value else {
            return Err(err("R_NATIVE_DENSE_QR_SCOPE", s));
        };
        let d = result.descriptor();
        let (owner, sh, id, cap) = if residual {
            (
                result.residual(),
                d.residual_shape,
                d.residual_owner_id,
                d.residual_capacity_bytes,
            )
        } else {
            (
                result.solution(),
                d.output_shape,
                d.output_owner_id,
                d.output_capacity_bytes,
            )
        };
        if shape.axes() != sh
            || owner.owner_id() != id
            || owner.capacity_bytes() != cap
            || owner.len() != shape.logical()
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit.qr_projected(residual, s)?;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            owner.clone(),
        )))
    }
    fn fail_lu(
        &mut self,
        error: NativeCscLuErrorV1,
        operation: LuAttempt,
        s: Span,
        k: usize,
    ) -> Failure {
        let mut d = match error.cause {
            NativeCscLuCauseV1::Ledger { error, .. }
            | NativeCscLuCauseV1::Defect {
                cause: NativeCscDefectCauseV1::Ledger { error, .. },
                ..
            } => ledger(error, "execute", k),
            _ => diag("R_NATIVE_CSC_LU", "execute", k),
        };
        d.start = s.start;
        d.end = s.end;
        // A single immutable error allocation is priced in the admitted
        // LU metadata shell; cloning the public diagnostic shares it.
        d.sparse = Some(NativeCscCalcDiagnostic::Lu(Arc::new(LuDiagnostic {
            operation,
            factor_calls: self.audit.factor_calls,
            solve_calls: self.audit.solve_calls,
            error,
        })));
        let kind = d.code;
        self.failure = Some(d);
        Failure {
            kind,
            span: s,
            kernels_started: k,
        }
    }
    fn fail_csc_pin(&mut self, e: CscErrorV1, s: Span, k: usize) -> Failure {
        let mut d = match e {
            CscErrorV1::Ledger(e) => ledger(e, "execute", k),
            CscErrorV1::Input(e) => CalcDiagnostic {
                sparse: Some(NativeCscCalcDiagnostic::Csc(e)),
                ..diag("R_NATIVE_CSC_SCOPE", "execute", k)
            },
        };
        d.start = s.start;
        d.end = s.end;
        let kind = d.code;
        self.failure = Some(d);
        Failure {
            kind,
            span: s,
            kernels_started: k,
        }
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn csc_lu(
        &mut self,
        matrix: &Value,
        policy: NativeCscLuPolicyV1,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let Value::TrackedCsc(_, owner) = matrix else {
            return Err(err("R_NATIVE_CSC_SCOPE", s));
        };
        if self.audit.lu_operations.len() == self.audit.lu_operations.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_canonical_csc(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.fail_csc_pin(e, s, k)),
        };
        let (f, receipt) = match job.factor_native_csc_lu_v1(&a.view(), policy, cancel) {
            Ok(v) => v,
            Err(e) => return Err(self.fail_lu(e, LuAttempt::Factor, s, k)),
        };
        if f.descriptor() != receipt.descriptor
            || receipt.descriptor.source != owner.descriptor()
            || receipt.descriptor.policy != policy
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit.lu_operations.push(LuOperation::Factor(receipt));
        self.audit.factor_calls += 1;
        Ok(Value::TrackedLu(shape, Arc::new(f.share())))
    }
    #[inline(never)]
    pub(in crate::runtime_foundation) fn csc_solve(
        &mut self,
        operands: (&Value, &Value, &Value),
        policy: NativeCscLuSolvePolicyV1,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let (matrix, factor, rhs) = operands;
        let Value::TrackedCsc(_, owner) = matrix else {
            return Err(err("R_NATIVE_CSC_SCOPE", s));
        };
        let Value::TrackedLu(_, factor) = factor else {
            return Err(err("R_NATIVE_CSC_SCOPE", s));
        };
        let (dense, layout) = rhs.native_parts().ok_or(err("R_NATIVE_CSC_SCOPE", s))?;
        let rhs = dense
            .tracked_f64_owner()
            .ok_or(err("R_NATIVE_CSC_SCOPE", s))?;
        if !native_layout::canonical(native_layout::NativeLayout {
            layout,
            backing_len: rhs.len(),
        }) {
            return Err(err("R_NATIVE_CSC_SCOPE", s));
        }
        if self.audit.lu_operations.len() == self.audit.lu_operations.capacity() {
            return Err(err("R_NATIVE_RESOURCE", s));
        }
        let job = self.job;
        let cancel = self.cancel;
        let a = match job.pin_canonical_csc(owner, cancel) {
            Ok(a) => a,
            Err(e) => return Err(self.fail_csc_pin(e, s, k)),
        };
        let f = match job.pin_native_csc_lu_factor(factor, cancel) {
            Ok(f) => f,
            Err(e) => return Err(self.fail_lu(e, LuAttempt::Repin, s, k)),
        };
        let b = match job.pin_f64(rhs, cancel) {
            Ok(b) => b,
            Err(e) => {
                let mut d = ledger(e, "execute", k);
                d.start = s.start;
                d.end = s.end;
                let kind = d.code;
                self.failure = Some(d);
                return Err(Failure {
                    kind,
                    span: s,
                    kernels_started: k,
                });
            }
        };
        let (out, receipt) = match job.solve_native_csc_lu_v1(&a.view(), &f, &b, policy, cancel) {
            Ok(v) => v,
            Err(e) => return Err(self.fail_lu(e, LuAttempt::Solve, s, k)),
        };
        if receipt.factor != f.descriptor()
            || receipt.rhs_owner_id != b.owner_id()
            || receipt.output_owner_id != out.owner_id()
            || receipt.policy != policy
        {
            return Err(err("R_IR_TYPE", s));
        }
        self.audit.lu_operations.push(LuOperation::Solve(receipt));
        self.audit.solve_calls += 1;
        Ok(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            out.share(),
        )))
    }
    pub(in crate::runtime_foundation) fn spmv(
        &mut self,
        matrix: &Value,
        rhs: &Value,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        use crate::resource_context_v1::ledger_v1::SpmvErrorV1;
        let fail = |code| err(code, s);
        let Value::TrackedCsc(_, owner) = matrix else {
            return Err(fail("R_NATIVE_CSC_SCOPE"));
        };
        let (dense, layout) = rhs
            .native_parts()
            .ok_or_else(|| fail("R_NATIVE_CSC_SCOPE"))?;
        let rhs_owner = dense
            .tracked_f64_owner()
            .ok_or_else(|| fail("R_NATIVE_CSC_SCOPE"))?;
        let spec = native_layout::NativeLayout {
            layout,
            backing_len: rhs_owner.len(),
        };
        if !native_layout::canonical(spec) {
            return Err(fail("R_NATIVE_CSC_SCOPE"));
        }
        let result = (|| {
            let a = self
                .job
                .pin_canonical_csc(owner, self.cancel)
                .map_err(|e| match e {
                    CscErrorV1::Ledger(e) => ledger(e, "execute", k),
                    CscErrorV1::Input(e) => CalcDiagnostic {
                        sparse: Some(NativeCscCalcDiagnostic::Csc(e)),
                        ..diag("R_NATIVE_CSC_SCOPE", "execute", k)
                    },
                })?;
            let x = self
                .job
                .pin_f64(rhs_owner, self.cancel)
                .map_err(|e| ledger(e, "execute", k))?;
            self.job
                .spmv_csc(&a.view(), &x, self.cancel)
                .map_err(|e| match e {
                    SpmvErrorV1::Ledger(e) => ledger(e, "execute", k),
                    SpmvErrorV1::Input(e) => CalcDiagnostic {
                        sparse: Some(NativeCscCalcDiagnostic::Spmv(e)),
                        ..diag("R_NATIVE_SPMV", "execute", k)
                    },
                })
        })();
        match result {
            Ok((out, receipt)) => {
                self.audit.spmv_calls += 1;
                self.audit.spmv_work += receipt.work_credits;
                Ok(Value::dense(Dense::from_proven_tracked_f64(
                    shape,
                    out.share(),
                )))
            }
            Err(mut d) => {
                d.start = s.start;
                d.end = s.end;
                self.failure = Some(d.clone());
                Err(Failure {
                    kind: d.code,
                    span: s,
                    kernels_started: k,
                })
            }
        }
    }
    pub(in crate::runtime_foundation) fn literal(
        &mut self,
        shape: Shape,
        words: &[u64],
        s: Span,
        k: usize,
    ) -> R<Value> {
        let job = self.job;
        let result = job.allocate_f64_source_literal(words, self.cancel);
        self.constructed(shape, result, s, k)
    }
    pub(in crate::runtime_foundation) fn fill(
        &mut self,
        shape: Shape,
        bits: u64,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let job = self.job;
        let result = job.allocate_f64_fill(shape.logical(), f64::from_bits(bits), self.cancel);
        self.constructed(shape, result, s, k)
    }
    fn constructed(
        &mut self,
        shape: Shape,
        result: Result<
            (
                crate::resource_context_v1::ledger_v1::PinnedF64V1<'_>,
                crate::resource_context_v1::ledger_v1::F64AllocationReceiptV1,
            ),
            F64ErrorV1,
        >,
        s: Span,
        k: usize,
    ) -> R<Value> {
        match result {
            Ok((out, _)) => Ok(Value::dense(Dense::from_proven_tracked_f64(
                shape,
                out.share(),
            ))),
            Err(e) => {
                let mut d = match e {
                    F64ErrorV1::Ledger(e) => ledger(e, "execute", k),
                    F64ErrorV1::Input(e) => CalcDiagnostic {
                        element_index: e.index,
                        raw_bits: e.raw_word,
                        ..diag("R_NATIVE_LITERAL_NONFINITE", "execute", k)
                    },
                };
                d.start = s.start;
                d.end = s.end;
                let f = Failure {
                    kind: d.code,
                    span: s,
                    kernels_started: k,
                };
                self.failure = Some(d);
                Err(f)
            }
        }
    }
    pub(in crate::runtime_foundation) fn scale(
        &mut self,
        value: &Value,
        alpha: f64,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            let h = NativeArrayHandleV1::from_value(value)
                .map_err(|_| NativeDenseErrorV1::Invariant)?;
            let pin = h
                .canonical_pin(self.job, self.cancel)
                .map_err(|e| match e {
                    NativeArrayErrorV1::Ledger(e) => NativeDenseErrorV1::Ledger(e),
                    _ => NativeDenseErrorV1::Invariant,
                })?;
            let (out, _) = self
                .job
                .scale_f64(&pin, alpha, self.cancel)
                .map_err(NativeDenseErrorV1::Arithmetic)?;
            Ok(Value::dense(Dense::from_proven_tracked_f64(
                value.shape(),
                out.share(),
            )))
        })();
        match result {
            Ok(v) => Ok(v),
            Err(e) => {
                let mut d = match e {
                    NativeDenseErrorV1::Ledger(e)
                    | NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) => {
                        ledger(e, "execute", k)
                    }
                    NativeDenseErrorV1::Arithmetic(F64ErrorV1::Input(e)) => CalcDiagnostic {
                        element_index: e.index,
                        raw_bits: e.raw_word,
                        ..diag("R_NATIVE_SCALE_NONFINITE", "execute", k)
                    },
                    _ => diag("R_NATIVE_RESOURCE", "execute", k),
                };
                d.start = s.start;
                d.end = s.end;
                let f = Failure {
                    kind: d.code,
                    span: s,
                    kernels_started: k,
                };
                self.failure = Some(d);
                Err(f)
            }
        }
    }
    pub(in crate::runtime_foundation) fn index_assign(
        &mut self,
        value: &Value,
        rhs: &Value,
        plan: &crate::value_foundation::views::NativeAssignmentPlan,
        expected: native_layout::NativeLayout,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            let a = native_layout::actual(value, s).map_err(|f| from_failure(f, "execute"))?;
            let b = native_layout::actual(rhs, s).map_err(|f| from_failure(f, "execute"))?;
            let derived = native_layout::assignment_layout(
                a.layout
                    .ok_or_else(|| diag("R_NATIVE_CSC_SCOPE", "execute", k))?,
                b.layout
                    .ok_or_else(|| diag("R_NATIVE_CSC_SCOPE", "execute", k))?,
                plan,
                s,
            )
            .map_err(|f| from_failure(f, "execute"))?;
            if derived != expected {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            if plan.empty {
                // Value clone retains the actual existing owner/descriptor. No numerical pin.
                return Ok(value.clone());
            }
            let a = NativeArrayHandleV1::from_value(value)
                .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?;
            let b = NativeArrayHandleV1::from_value(rhs)
                .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?;
            let out = a
                .assign_index(&b, plan, expected.layout.shape, self.job, self.cancel)
                .map_err(|e| match e {
                    NativeDenseErrorV1::Ledger(e)
                    | NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) => {
                        ledger(e, "execute", k)
                    }
                    _ => diag("R_NATIVE_RESOURCE", "execute", k),
                })?;
            if out.shares_dense_backing(value) || out.shares_dense_backing(rhs) {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            Ok(out)
        })();
        result.map_err(|mut d| {
            d.start = s.start;
            d.end = s.end;
            d.kernels_started = k;
            let f = Failure {
                kind: d.code,
                span: s,
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })
    }
    pub(in crate::runtime_foundation) fn dynamic_index(
        &mut self,
        regs: &[Arc<Value>],
        source: usize,
        plan: &native_layout::NativeDynamicIndexPlan,
        expected: native_layout::NativeLayout,
        s: Span,
        k: usize,
    ) -> R<Value> {
        use native_layout::NativeDynamicIndexSelector as S;
        let result = (|| {
            let a =
                native_layout::actual(&regs[source], s).map_err(|f| from_failure(f, "execute"))?;
            let source_layout = a
                .layout
                .ok_or_else(|| diag("R_NATIVE_CSC_SCOPE", "execute", k))?;
            let shape = native_layout::dynamic_index_shape(source_layout.layout.shape, plan, s)
                .map_err(|f| from_failure(f, "execute"))?;
            if native_layout::from_shape(shape, s).map_err(|f| from_failure(f, "execute"))?
                != expected
            {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            let mut coords = [0u64; 8];
            let rank = usize::from(plan.rank);
            for (slot, sel) in plan.slots[..rank].iter().enumerate() {
                coords[slot] = match *sel {
                    S::Fixed { zero_based, .. } => zero_based,
                    S::Register { reg, span } => {
                        let at = |mut d: CalcDiagnostic| {
                            d.start = span.start;
                            d.end = span.end;
                            d
                        };
                        let h = NativeArrayHandleV1::from_value(&regs[reg])
                            .map_err(|_| at(diag("R_NATIVE_RESOURCE", "execute", k)))?;
                        let raw = h
                            .read_dynamic_index_selector(slot as u8, reg, self.job, self.cancel)
                            .map_err(|e| {
                                at(match e {
                                    NativeDenseErrorV1::Ledger(e)
                                    | NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) => {
                                        ledger(e, "execute", k)
                                    }
                                    _ => diag("R_NATIVE_RESOURCE", "execute", k),
                                })
                            })?;
                        drop(h);
                        let extent = if plan.linear {
                            source_layout.layout.shape.logical()
                        } else {
                            source_layout.layout.shape.axes()[slot]
                        };
                        native_layout::dynamic_index_word(raw, extent).map_err(|code| {
                            at(CalcDiagnostic {
                                element_index: Some(slot as u64),
                                raw_bits: Some(raw),
                                ..diag(code, "execute", k)
                            })
                        })?
                    }
                    S::Unused => return Err(diag("R_NATIVE_RESOURCE", "execute", k)),
                };
            }
            let logical =
                native_layout::dynamic_source_logical(source_layout.layout.shape, plan, &coords, s)
                    .map_err(|f| from_failure(f, "execute"))?;
            let h = NativeArrayHandleV1::from_value(&regs[source])
                .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?;
            h.gather_dynamic_index(logical, plan.linear, shape, self.job, self.cancel)
                .map_err(|e| match e {
                    NativeDenseErrorV1::Ledger(e)
                    | NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) => {
                        ledger(e, "execute", k)
                    }
                    _ => diag("R_NATIVE_RESOURCE", "execute", k),
                })
        })();
        result.map_err(|mut d| {
            if d.start == 0 && d.end == 0 {
                d.start = s.start;
                d.end = s.end;
            }
            d.kernels_started = k;
            let f = Failure {
                kind: d.code,
                span: Span {
                    start: d.start,
                    end: d.end,
                },
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })
    }
    pub(in crate::runtime_foundation) fn index(
        &mut self,
        value: &Value,
        plan: &crate::value_foundation::views::NativeIndexPlan,
        view: bool,
        expected: native_layout::NativeLayout,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            let a = native_layout::actual(value, s).map_err(|f| from_failure(f, "execute"))?;
            let (derived, is_view) = native_layout::index_layout(
                a.layout
                    .ok_or_else(|| diag("R_NATIVE_CSC_SCOPE", "execute", k))?,
                plan,
                s,
            )
            .map_err(|f| from_failure(f, "execute"))?;
            if derived != expected || is_view != view {
                return Err(diag("R_NATIVE_RESOURCE", "execute", k));
            }
            if view {
                let out = value
                    .native_view(derived.layout)
                    .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?;
                if !out.shares_dense_backing(value) {
                    return Err(diag("R_NATIVE_RESOURCE", "execute", k));
                }
                Ok(out)
            } else {
                let h = NativeArrayHandleV1::from_value(value)
                    .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?;
                h.gather_index(plan, expected.layout.shape, self.job, self.cancel)
                    .map_err(|e| match e {
                        NativeDenseErrorV1::Ledger(e)
                        | NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) => {
                            ledger(e, "execute", k)
                        }
                        _ => diag("R_NATIVE_RESOURCE", "execute", k),
                    })
            }
        })();
        result.map_err(|mut d| {
            d.start = s.start;
            d.end = s.end;
            d.kernels_started = k;
            let f = Failure {
                kind: d.code,
                span: s,
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })
    }
    pub(in crate::runtime_foundation) fn binary(
        &mut self,
        left: &Value,
        right: &Value,
        kind: crate::value_foundation::views::NativeBinaryF64,
        shape: Shape,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            let a = NativeArrayHandleV1::from_value(left)
                .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?;
            let b = NativeArrayHandleV1::from_value(right)
                .map_err(|_| diag("R_NATIVE_RESOURCE", "execute", k))?;
            a.binary(&b, kind, shape, self.job, self.cancel)
                .map_err(|e| match e {
                    NativeDenseErrorV1::Ledger(e)
                    | NativeDenseErrorV1::Arithmetic(F64ErrorV1::Ledger(e)) => {
                        ledger(e, "execute", k)
                    }
                    NativeDenseErrorV1::Arithmetic(F64ErrorV1::Input(e))
                        if e.index.is_some() && e.raw_word.is_some() =>
                    {
                        CalcDiagnostic {
                            element_index: e.index,
                            raw_bits: e.raw_word,
                            ..diag("R_NATIVE_BINARY_NONFINITE", "execute", k)
                        }
                    }
                    _ => diag("R_NATIVE_RESOURCE", "execute", k),
                })
        })();
        result.map_err(|mut d| {
            d.start = s.start;
            d.end = s.end;
            let f = Failure {
                kind: d.code,
                span: s,
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })
    }
    pub(in crate::runtime_foundation) fn transform(
        &mut self,
        value: &Value,
        t: ArrayTransform,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            if matches!(t, ArrayTransform::Materialize) {
                let h = NativeArrayHandleV1::from_value(value)
                    .map_err(|_| diag("R_ND_LAYOUT", "execute", k))?;
                let (out, _) = h.materialize(self.job, self.cancel).map_err(|e| match e {
                    NativeArrayErrorV1::Ledger(e) => ledger(e, "execute", k),
                    NativeArrayErrorV1::Materialize(e) => match e.kind {
                        NativeArrayMaterializeKindV1::Ledger(e) => ledger(e, "execute", k),
                        _ => diag("R_ND_LAYOUT", "execute", k),
                    },
                    _ => diag("R_ND_LAYOUT", "execute", k),
                })?;
                if h.same_backing(&out) {
                    return Err(diag("R_NATIVE_RESOURCE", "execute", k));
                }
                out.into_canonical_value()
                    .map_err(|_| diag("R_ND_LAYOUT", "execute", k))
            } else {
                let input =
                    native_layout::actual(value, s).map_err(|f| from_failure(f, "execute"))?;
                let layout = native_layout::transform(
                    input
                        .layout
                        .ok_or_else(|| diag("R_NATIVE_CSC_SCOPE", "execute", k))?,
                    t,
                    s,
                )
                .map_err(|f| from_failure(f, "execute"))?;
                let next = value
                    .native_view(layout.layout)
                    .map_err(|_| diag("R_ND_LAYOUT", "execute", k))?;
                if !value.shares_dense_backing(&next) {
                    return Err(diag("R_NATIVE_RESOURCE", "execute", k));
                }
                Ok(next)
            }
        })();
        result.map_err(|mut d| {
            d.start = s.start;
            d.end = s.end;
            d.kernels_started = k;
            let f = Failure {
                kind: d.code,
                span: s,
                kernels_started: k,
            };
            self.failure = Some(d);
            f
        })
    }
    pub(in crate::runtime_foundation) fn gemm_profiled(
        &mut self,
        profile: GemmExecutionProfileV2,
        left: &Value,
        right: &Value,
        s: Span,
        k: usize,
    ) -> R<Value> {
        if profile != self.audit.requested {
            self.audit.failed(None, 0);
            return Err(err("R_PLAN_PROFILE", s));
        }
        if profile == GemmExecutionProfileV2::OrdinaryF64V1 {
            return self.gemm(left, right, s, k);
        }
        let expected = match profile {
            GemmExecutionProfileV2::OrdinaryFastFmaV1 {
                backend: FastGemmBackendV1::ScalarFma,
            } => ActualGemmBackendV1::ScalarFma,
            GemmExecutionProfileV2::OrdinaryFastFmaV1 {
                backend: FastGemmBackendV1::X86V3Fma,
            } => ActualGemmBackendV1::X86V3Fma,
            GemmExecutionProfileV2::OrdinaryF64V1 => unreachable!(),
        };
        let dense = |error| NativeDenseGemmErrorV2::Dense {
            error,
            requested: profile,
            actual: None,
        };
        let result = (|| {
            let a = NativeDenseHandleV1::from_value(left).map_err(dense)?;
            let b = NativeDenseHandleV1::from_value(right).map_err(dense)?;
            a.gemm_profiled(&b, self.job, profile, self.cancel)
        })();
        match result {
            Ok((v, r)) => {
                if r.actual != expected || r.requested != profile {
                    self.audit.failed(Some(r.actual), r.work.authorized);
                    return Err(err("R_PLAN_PROFILE", s));
                }
                self.audit.succeeded(r.actual);
                Ok(v.into_value())
            }
            Err(e) => {
                let mut d = match e {
                    NativeDenseGemmErrorV2::Dense { error, actual, .. } => {
                        self.audit.failed(actual, 0);
                        match error {
                            NativeDenseErrorV1::Ledger(e) => ledger(e, "execute", k),
                            _ => diag("R_NATIVE_RESOURCE", "execute", k),
                        }
                    }
                    NativeDenseGemmErrorV2::Gemm(e) => {
                        self.audit.failed(e.actual, e.work.authorized);
                        match e.kind {
                            NativeGemmErrorKindV1::Ledger(e) => ledger(e, "execute", k),
                            NativeGemmErrorKindV1::Kernel(GemmCoreRejectV1::NonFinite {
                                phase,
                                offset,
                                raw_word,
                                ..
                            }) => CalcDiagnostic {
                                element_index: Some(offset as u64),
                                raw_bits: Some(raw_word),
                                ..diag(
                                    if phase == GemmCorePhaseV1::Finalize {
                                        "R_NATIVE_GEMM_NONFINITE_OUTPUT"
                                    } else {
                                        "R_NATIVE_GEMM_NONFINITE_INPUT"
                                    },
                                    "execute",
                                    k,
                                )
                            },
                            NativeGemmErrorKindV1::Shape => diag("R4_GEMM_SHAPE", "execute", k),
                            NativeGemmErrorKindV1::BackendUnavailable(_) => {
                                diag("R_NATIVE_GEMM_BACKEND_UNAVAILABLE", "execute", k)
                            }
                            _ => diag("R_NATIVE_RESOURCE", "execute", k),
                        }
                    }
                };
                d.start = s.start;
                d.end = s.end;
                let f = Failure {
                    kind: d.code,
                    span: s,
                    kernels_started: k,
                };
                self.failure = Some(d);
                Err(f)
            }
        }
    }
    pub(in crate::runtime_foundation) fn gemm(
        &mut self,
        left: &Value,
        right: &Value,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = (|| {
            let a = NativeDenseHandleV1::from_value(left).map_err(NativeDenseGemmErrorV1::Dense)?;
            let b =
                NativeDenseHandleV1::from_value(right).map_err(NativeDenseGemmErrorV1::Dense)?;
            a.gemm(&b, self.job, self.cancel)
        })();
        match result {
            Ok((v, _)) => Ok(v.into_value()),
            Err(e) => {
                let mut d = match e {
                    NativeDenseGemmErrorV1::Dense(NativeDenseErrorV1::Ledger(e)) => {
                        ledger(e, "execute", k)
                    }
                    NativeDenseGemmErrorV1::Gemm(e) => match e.kind {
                        NativeGemmErrorKindV1::Ledger(e) => ledger(e, "execute", k),
                        NativeGemmErrorKindV1::Kernel(GemmCoreRejectV1::NonFinite {
                            phase,
                            offset,
                            raw_word,
                            ..
                        }) => CalcDiagnostic {
                            element_index: Some(offset as u64),
                            raw_bits: Some(raw_word),
                            ..diag(
                                if phase == GemmCorePhaseV1::Finalize {
                                    "R_NATIVE_GEMM_NONFINITE_OUTPUT"
                                } else {
                                    "R_NATIVE_GEMM_NONFINITE_INPUT"
                                },
                                "execute",
                                k,
                            )
                        },
                        NativeGemmErrorKindV1::Shape => diag("R4_GEMM_SHAPE", "execute", k),
                        _ => diag("R_NATIVE_RESOURCE", "execute", k),
                    },
                    _ => diag("R_NATIVE_RESOURCE", "execute", k),
                };
                d.start = s.start;
                d.end = s.end;
                let f = Failure {
                    kind: d.code,
                    span: s,
                    kernels_started: k,
                };
                self.failure = Some(d);
                Err(f)
            }
        }
    }
}
pub(crate) fn run(
    source: &str,
    result: Option<&str>,
    path: &Path,
    limits: ResourceLimitsV1,
    cancel: &AtomicBool,
) -> O<String> {
    run_named(
        source,
        result,
        &[("A", path)],
        None,
        NativeOutputFormatV1::NvDense1,
        limits,
        NATIVE_PROGRAM_DEFAULT_METADATA_BYTES,
        cancel,
    )
}
pub(crate) fn run_file(
    source: &str,
    result: &str,
    path: &Path,
    output: &Path,
    limits: ResourceLimitsV1,
    cancel: &AtomicBool,
) -> O<String> {
    run_named(
        source,
        Some(result),
        &[("A", path)],
        Some(output),
        NativeOutputFormatV1::NvDense1,
        limits,
        NATIVE_PROGRAM_DEFAULT_METADATA_BYTES,
        cancel,
    )
}
fn native_limits() -> Limits {
    Limits {
        value: Policy {
            max_axis: u64::MAX,
            max_logical: u64::MAX,
            max_dense: u64::MAX,
            max_nnz: u64::MAX,
            max_payload: u64::MAX,
            max_validation: u64::MAX,
        },
        work: u64::MAX,
        payload: u64::MAX,
    }
}
struct OpenedInputs {
    files: Vec<(carrier::NativeFile, usize)>,
    signature: Vec<(String, NativeInputSpec)>,
    source_slots: Vec<usize>,
}
fn checked_input_names<'a>(inputs: &[(&'a str, &'a Path)]) -> O<Vec<(&'a str, &'a Path)>> {
    if inputs.len() > 128 || inputs.iter().any(|(name, _)| !crate::identifier(name)) {
        return Err(diag("R_CLI_USAGE", "cli", 0));
    }
    let mut sorted = inputs.to_vec();
    sorted.sort_by_key(|(name, _)| *name);
    if sorted.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(diag("R_CLI_USAGE", "cli", 0));
    }
    Ok(sorted)
}
fn open_inputs(sorted: Vec<(&str, &Path)>, cancel: &AtomicBool) -> O<OpenedInputs> {
    let mut files = Vec::new();
    let mut by_path = BTreeMap::new();
    let mut signature = Vec::new();
    let mut source_slots = Vec::new();
    for (case, (name, path)) in sorted.into_iter().enumerate() {
        let slot = if let Some(&slot) = by_path.get(path.as_os_str()) {
            slot
        } else {
            let f = carrier::open(path, cancel).map_err(|mut e| {
                e.case = case;
                e
            })?;
            let slot = files.len();
            files.push((f, case));
            by_path.insert(path.as_os_str(), slot);
            slot
        };
        let shape = files[slot].0.shape;
        let spec = match files[slot].0.format {
            carrier::NativeInputFormat::Dense(NativeOutputFormatV1::NvCompl1) => NativeInputSpec {
                desc: Desc {
                    kind: Kind::DenseC64,
                    shape,
                    nnz: 0,
                },
                layout: None,
            },
            carrier::NativeInputFormat::Dense(_) => NativeInputSpec {
                desc: Desc {
                    kind: Kind::DenseF64,
                    shape,
                    nnz: 0,
                },
                layout: Some(
                    native_layout::from_shape(shape, ROOT)
                        .map_err(|f| from_failure(f, "compile"))?,
                ),
            },
            carrier::NativeInputFormat::Csc { nnz } => NativeInputSpec {
                desc: Desc {
                    kind: Kind::CscF64,
                    shape,
                    nnz,
                },
                layout: None,
            },
        };
        signature.push((name.to_string(), spec));
        source_slots.push(slot);
    }
    Ok(OpenedInputs {
        files,
        signature,
        source_slots,
    })
}
fn import_opened(
    mut src: carrier::NativeFile,
    case: usize,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> O<Arc<Value>> {
    if matches!(src.format, carrier::NativeInputFormat::Csc { .. }) {
        return Err(diag("R_NATIVE_CSC_SCOPE", "input", 0));
    }
    let n = src.shape.logical();
    let h = src.header_len;
    if src.format == carrier::NativeInputFormat::Dense(NativeOutputFormatV1::NvCompl1) {
        let input = job
            .import_c64_file_with_header(&mut src.file, n, h, cancel)
            .map_err(|f| csc_file_fault(f, case, h))?;
        let owners = input.each_ref().map(|p| p.share());
        let dense = Dense::from_proven_tracked_c64(src.shape, owners)
            .map_err(|_| diag("R_NATIVE_RESOURCE", "input", 0))?;
        drop(input);
        return Ok(Arc::new(Value::dense(dense)));
    }
    let input = job
        .import_f64_file_with_header(&mut src.file, n, h, cancel)
        .map_err(|f| {
            let mut d = match f {
                FileF64Error::Ledger(e) => ledger(e, "input", 0),
                FileF64Error::Format(off) => format_at(off),
                FileF64Error::Io(off) => file_diag("R_NATIVE_FILE_IO", Some(off)),
                FileF64Error::Nonfinite { index, bits } => CalcDiagnostic {
                    element_index: Some(index),
                    raw_bits: Some(bits),
                    ..file_diag("R_NATIVE_NONFINITE", Some(h + index * 8))
                },
            };
            d.case = case;
            d
        })?;
    let value = Value::dense(Dense::from_proven_tracked_f64(src.shape, input.share()));
    drop(input);
    Ok(Arc::new(value))
}
#[derive(Clone, Copy)]
struct CscSourceReceipt {
    descriptor: NativeCscDescriptorV1,
    validation_work: u128,
}
fn csc_file_fault(f: FileF64Error, case: usize, offset: u64) -> CalcDiagnostic {
    let mut d = match f {
        FileF64Error::Ledger(e) => ledger(e, "input", 0),
        FileF64Error::Format(off) => format_at(off),
        FileF64Error::Io(off) => file_diag("R_NATIVE_FILE_IO", Some(off)),
        FileF64Error::Nonfinite { index, bits } => CalcDiagnostic {
            element_index: Some(index),
            raw_bits: Some(bits),
            ..file_diag("R_NATIVE_NONFINITE", Some(offset + index * 8))
        },
    };
    d.case = case;
    d
}
fn import_csc(
    mut src: carrier::NativeFile,
    nnz: u64,
    case: usize,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> O<(Arc<Value>, CscSourceReceipt)> {
    let cols = src.shape.axes()[1];
    let rows = src.shape.axes()[0];
    let ptr_len = cols + 1;
    let ptr_at = src.header_len;
    let rows_at = ptr_at + 8 * ptr_len;
    let values_at = rows_at + 8 * nnz;
    let ptr = job
        .import_u64_file_section(&mut src.file, ptr_len, ptr_at, false, cancel)
        .map_err(|f| csc_file_fault(f, case, ptr_at))?;
    let row = job
        .import_u64_file_section(&mut src.file, nnz, rows_at, false, cancel)
        .map_err(|f| csc_file_fault(f, case, rows_at))?;
    let values = job
        .import_f64_file_section(&mut src.file, nnz, values_at, true, cancel)
        .map_err(|f| csc_file_fault(f, case, values_at))?;
    let (view, validation_work) = job
        .validate_csc_accounted(CscShapeV1 { rows, cols }, &ptr, &row, &values, cancel)
        .map_err(|e| {
            let mut d = match e {
                CscErrorV1::Ledger(e) => ledger(e, "input", 0),
                CscErrorV1::Input(e) => {
                    let section = match e.operand {
                        CscOperandV1::Pointer => Some(ptr_at),
                        CscOperandV1::RowIndex => Some(rows_at),
                        CscOperandV1::Values => Some(values_at),
                        CscOperandV1::Shape => None,
                    };
                    let off = section
                        .zip(e.index)
                        .and_then(|(o, i)| i.checked_mul(8).and_then(|v| o.checked_add(v)));
                    CalcDiagnostic {
                        sparse: Some(NativeCscCalcDiagnostic::Csc(e)),
                        ..file_diag("R_NATIVE_CSC_INPUT", off)
                    }
                }
            };
            d.case = case;
            d
        })?;
    let descriptor = view.descriptor();
    let tracked = view.share();
    Ok((
        Arc::new(Value::TrackedCsc(src.shape, tracked)),
        CscSourceReceipt {
            descriptor,
            validation_work,
        },
    ))
}
fn build_sparse_inputs(
    files: Vec<(carrier::NativeFile, usize)>,
    names: impl Iterator<Item = String>,
    source_slots: Vec<usize>,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> O<(Session, Vec<CscSourceReceipt>)> {
    let mut values = Vec::with_capacity(files.len());
    let mut sources = Vec::new();
    let authored_sources = files
        .iter()
        .filter(|(f, _)| matches!(f.format, carrier::NativeInputFormat::Csc { .. }))
        .count();
    sources
        .try_reserve_exact(authored_sources)
        .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    // The caller admitted precisely one fixed receipt per unique source.
    // Check actual allocator capacity before the first paid input read.
    if sources.capacity() != authored_sources {
        return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
    }
    for (src, case) in files {
        if let carrier::NativeInputFormat::Csc { nnz } = src.format {
            let (value, receipt) = import_csc(src, nnz, case, job, cancel)?;
            values.push(value);
            sources.push(receipt);
        } else {
            values.push(import_opened(src, case, job, cancel)?);
        }
    }
    Ok((
        Session {
            bindings: names
                .zip(source_slots)
                .map(|(n, i)| (n, Arc::clone(&values[i])))
                .collect(),
        },
        sources,
    ))
}
// Stored descriptors and sorted input aliases only; never read numerical data to write receipt.
#[derive(Clone, Copy)]
struct CscPresentation<'a> {
    sources: &'a [CscSourceReceipt],
    base: &'a Session,
    calls: u128,
    work: u128,
    extra_bound: usize,
    lu_operations: &'a [LuOperation],
    factor_calls: usize,
    solve_calls: usize,
}
#[derive(Clone, Copy)]
struct DenseLuPresentation<'a> {
    operations: &'a [DenseLuOperation],
    factor_calls: usize,
    solve_calls: usize,
    extra_bound: usize,
}
fn write_dense_lu_receipt(
    out: &mut impl Write,
    dense: Option<DenseLuPresentation<'_>>,
) -> std::fmt::Result {
    let Some(d) = dense else {
        return Ok(());
    };
    write!(
        out,
        r#","dense_factor_calls":{},"dense_solve_calls":{},"dense_lu_operations":["#,
        d.factor_calls, d.solve_calls
    )?;
    for (i, op) in d.operations.iter().enumerate() {
        if i != 0 {
            out.write_char(',')?;
        }
        write_dense_operation(out, op)?;
    }
    out.write_char(']')
}
#[derive(Clone, Copy)]
struct DenseCholPresentation<'a> {
    operations: &'a [DenseCholOperation],
    factor_calls: usize,
    solve_calls: usize,
    extra_bound: usize,
}
fn write_dense_chol_receipt(
    out: &mut impl Write,
    dense: Option<DenseCholPresentation<'_>>,
) -> std::fmt::Result {
    let Some(d) = dense else {
        return Ok(());
    };
    write!(
        out,
        r#","chol_factor_calls":{},"chol_solve_calls":{},"chol_operations":["#,
        d.factor_calls, d.solve_calls
    )?;
    for (i, op) in d.operations.iter().enumerate() {
        if i != 0 {
            out.write_char(',')?;
        }
        write_chol_operation(out, op)?;
    }
    out.write_char(']')
}
#[derive(Clone, Copy)]
struct DenseQrPresentation<'a> {
    operations: &'a DenseAudit,
    operation_count: usize,
    factor_calls: usize,
    solve_calls: usize,
    extra_bound: usize,
    solution_calls: usize,
    residual_calls: usize,
}
const COMPLEX_RESPONSE_EXTRA: usize = 128;
fn write_dense_qr_receipt(
    out: &mut impl Write,
    dense: Option<DenseQrPresentation<'_>>,
) -> std::fmt::Result {
    let Some(d) = dense else {
        return Ok(());
    };
    // Reuse the existing exclusive typed presentation slot, without
    // adding another optional argument to every old stream/inline caller.
    if matches!(
        d.operations,
        DenseAudit::Complex | DenseAudit::ComplexFft(_)
    ) {
        let completed = d
            .factor_calls
            .checked_add(d.solution_calls)
            .and_then(|n| n.checked_add(d.residual_calls))
            .ok_or(std::fmt::Error)?;
        let rows = if let DenseAudit::ComplexFft(v) = d.operations {
            v.as_slice()
        } else {
            &[]
        };
        if completed.checked_add(rows.len()) != Some(d.operation_count)
            || d.solve_calls != rows.len()
        {
            return Err(std::fmt::Error);
        }
        write!(
            out,
            r#","complex_calls":{},"real_calls":{},"imag_calls":{}"#,
            d.factor_calls, d.solution_calls, d.residual_calls
        )?;
        if !rows.is_empty() {
            let forward = rows.iter().filter(|r| !r.inverse).count();
            write!(
                out,
                r#","fft_calls":{},"ifft_calls":{},"fft_operations":["#,
                forward,
                rows.len() - forward
            )?;
            for (i, r) in rows.iter().enumerate() {
                if i != 0 {
                    out.write_char(',')?;
                }
                crate::runtime_experimental::native_fft_wire::write_receipt(out, r)?;
            }
            out.write_char(']')?;
        }
        return Ok(());
    }
    if let DenseAudit::QrCod(v) = d.operations {
        let f = d.factor_calls;
        let c = d.solve_calls; // exclusive COD presentation: actual COD factor count
        let s = v
            .len()
            .checked_sub(f)
            .and_then(|n| n.checked_sub(c))
            .ok_or(std::fmt::Error)?;
        write!(
            out,
            r#","qr_factor_calls":{f},"qr_solve_calls":0,"cod_factor_calls":{c},"cod_solve_calls":{s},"qr_solution_calls":{},"qr_residual_calls":{},"qr_operations":["#,
            d.solution_calls, d.residual_calls
        )?;
    } else {
        write!(
            out,
            r#","qr_factor_calls":{},"qr_solve_calls":{},"qr_solution_calls":{},"qr_residual_calls":{},"qr_operations":["#,
            d.factor_calls, d.solve_calls, d.solution_calls, d.residual_calls
        )?;
    }
    match d.operations {
        DenseAudit::Qr(v) => {
            if v.len() != d.operation_count {
                return Err(std::fmt::Error);
            }
            for (i, op) in v.iter().enumerate() {
                if i != 0 {
                    out.write_char(',')?;
                }
                write_qr_operation(out, op)?;
            }
        }
        DenseAudit::QrRanked(v) => {
            if v.len() != d.operation_count {
                return Err(std::fmt::Error);
            }
            for (i, op) in v.iter().enumerate() {
                if i != 0 {
                    out.write_char(',')?;
                }
                write_ranked_qr_operation(out, op)?;
            }
        }
        DenseAudit::QrCod(v) => {
            if v.len() != d.operation_count {
                return Err(std::fmt::Error);
            }
            for (i, op) in v.iter().enumerate() {
                if i != 0 {
                    out.write_char(',')?;
                }
                write_cod_operation(out, op)?;
            }
        }
        _ => return Err(std::fmt::Error),
    }
    out.write_char(']')
}
fn write_csc_receipt(out: &mut impl Write, csc: Option<CscPresentation<'_>>) -> std::fmt::Result {
    let Some(csc) = csc else {
        return Ok(());
    };
    write!(
        out,
        ",\"spmv_calls\":{},\"spmv_work\":{},\"csc_sources\":[",
        csc.calls, csc.work
    )?;
    for (i, source) in csc.sources.iter().enumerate() {
        if i != 0 {
            out.write_char(',')?;
        }
        let d = source.descriptor;
        out.write_str("{\"names\":[")?;
        let mut first = true;
        for (name, value) in &csc.base.bindings {
            if matches!(value.as_ref(),Value::TrackedCsc(_,owner) if owner.descriptor()==d) {
                if !first {
                    out.write_char(',')?;
                }
                first = false;
                write!(out, "\"{name}\"")?;
            }
        }
        if first {
            return Err(std::fmt::Error);
        }
        write!(
            out,
            "],\"shape\":[{},{}],\"nnz\":{},\"owner_ids\":[",
            d.shape.rows, d.shape.cols, d.nnz
        )?;
        for (j, id) in [d.ptr_owner, d.row_owner, d.value_owner]
            .into_iter()
            .enumerate()
        {
            if j != 0 {
                out.write_char(',')?;
            }
            write!(
                out,
                "{{\"slot\":{},\"generation\":{}}}",
                id.slot, id.generation
            )?;
        }
        write!(
            out,
            "],\"capacity_bytes\":[{},{},{}],\"validation_calls\":1,\"validation_work\":{}}}",
            d.ptr_capacity_bytes,
            d.row_capacity_bytes,
            d.value_capacity_bytes,
            source.validation_work
        )?;
    }
    out.write_char(']')?;
    if !csc.lu_operations.is_empty() {
        write!(
            out,
            r#","factor_calls":{},"solve_calls":{},"lu_operations":["#,
            csc.factor_calls, csc.solve_calls
        )?;
        for (i, operation) in csc.lu_operations.iter().enumerate() {
            if i != 0 {
                out.write_char(',')?;
            }
            write_operation(out, operation)?;
        }
        out.write_char(']')?;
    }
    Ok(())
}
fn build_inputs(
    files: Vec<(carrier::NativeFile, usize)>,
    names: impl Iterator<Item = String>,
    source_slots: Vec<usize>,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> O<Session> {
    let mut values = Vec::with_capacity(files.len());
    for (src, case) in files {
        values.push(import_opened(src, case, job, cancel)?);
    }
    Ok(Session {
        bindings: names
            .zip(source_slots)
            .map(|(name, i)| (name, Arc::clone(&values[i])))
            .collect(),
    })
}
fn presentation_work(layout: native_layout::NativeLayout) -> u128 {
    u128::from(layout.layout.shape.logical())
        * if native_layout::canonical(layout) {
            1
        } else {
            layout.layout.shape.axes().len() as u128 + 1
        }
}
fn write_selected_logical(
    out: &mut public_api::BoundedJson,
    name: &str,
    value: &Value,
    job: &JobBudgetV1,
    k: usize,
    cancel: &AtomicBool,
    mut observe: impl FnMut(bool, u64, usize),
) -> O<()> {
    if let Some(owners) = value.native_complex_owners() {
        return write_selected_complex(out, name, value.shape(), owners, job, k, cancel, observe);
    }
    let writer = |_: std::fmt::Error| diag("R5_RESPONSE_RESOURCE", "serialize", k);
    let h = NativeArrayHandleV1::from_value(value)
        .map_err(|_| diag("R_NATIVE_RESOURCE", "serialize", k))?;
    let layout = native_layout::actual(value, ROOT)
        .map_err(|_| diag("R_NATIVE_RESOURCE", "serialize", k))?
        .layout
        .expect("dense presentation");
    let canonical = native_layout::canonical(layout);
    let cost = if canonical {
        1
    } else {
        layout.layout.shape.axes().len() as u128 + 1
    };
    let pin = h.pin(job, cancel).map_err(|e| match e {
        NativeArrayErrorV1::Ledger(e) => ledger(e, "serialize", k),
        _ => diag("R_NATIVE_RESOURCE", "serialize", k),
    })?;
    write!(out, r#""{name}":{{"kind":"dense","dtype":"f64","shape":"#).map_err(writer)?;
    write_shape(out, value.shape()).map_err(writer)?;
    out.write_str(r#","encoding":"ieee754-binary64-hex-word","bits":["#)
        .map_err(writer)?;
    let n = value.shape().logical();
    let mut at = 0u64;
    while at < n {
        let elements = (n - at).min(256);
        observe(false, at, elements as usize);
        job.debit_work(elements as u128 * cost, cancel)
            .map_err(|e| ledger(e, "serialize", k))?;
        for i in at..at + elements {
            if i != 0 {
                out.write_char(',').map_err(writer)?;
            }
            let word = pin
                .presentation_word(i, canonical)
                .map_err(|_| diag("R_NATIVE_RESOURCE", "serialize", k))?;
            write!(out, "\"{word:016x}\"").map_err(writer)?;
        }
        observe(true, at, elements as usize);
        at += elements;
    }
    out.write_str("]}").map_err(writer)?;
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn write_selected_complex(
    out: &mut public_api::BoundedJson,
    name: &str,
    shape: Shape,
    owners: &[TrackedF64V1; 2],
    job: &JobBudgetV1,
    k: usize,
    cancel: &AtomicBool,
    mut observe: impl FnMut(bool, u64, usize),
) -> O<()> {
    let writer = |_: std::fmt::Error| diag("R5_RESPONSE_RESOURCE", "serialize", k);
    let pins = [
        job.pin_f64(&owners[0], cancel)
            .map_err(|e| ledger(e, "serialize", k))?,
        job.pin_f64(&owners[1], cancel)
            .map_err(|e| ledger(e, "serialize", k))?,
    ];
    let n = shape.logical();
    if pins.iter().any(|p| p.len() != n) {
        return Err(diag("R_NATIVE_RESOURCE", "serialize", k));
    }
    write!(
        out,
        r#""{name}":{{"kind":"dense","dtype":"complex128","shape":"#
    )
    .map_err(writer)?;
    write_shape(out, shape).map_err(writer)?;
    out.write_str(r#","encoding":"ieee754-binary64-hex-planar""#)
        .map_err(writer)?;
    for (plane, pin) in pins.iter().enumerate() {
        out.write_str(if plane == 0 {
            r#","real_bits":["#
        } else {
            r#","imag_bits":["#
        })
        .map_err(writer)?;
        let mut at = 0u64;
        while at < n {
            let count = (n - at).min(256);
            observe(false, at, count as usize);
            job.debit_work(u128::from(count), cancel)
                .map_err(|e| ledger(e, "serialize", k))?;
            for i in at..at + count {
                if i != 0 {
                    out.write_char(',').map_err(writer)?;
                }
                let word = pin
                    .presentation_word(i, i)
                    .ok_or_else(|| diag("R_NATIVE_RESOURCE", "serialize", k))?;
                write!(out, "\"{word:016x}\"").map_err(writer)?;
            }
            observe(true, at, count as usize);
            at += count;
        }
        out.write_char(']').map_err(writer)?;
    }
    out.write_char('}').map_err(writer)?;
    Ok(())
}
#[allow(clippy::too_many_arguments)] // Explicit independent resource limits at this entry boundary.
pub(crate) fn run_named(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &Path)],
    output: Option<&Path>,
    format: NativeOutputFormatV1,
    limits: ResourceLimitsV1,
    metadata_limit: u64,
    cancel: &AtomicBool,
) -> O<String> {
    run_named_presented(
        source,
        result,
        inputs,
        output,
        format,
        limits,
        metadata_limit,
        NativePresentationLimitsV1::CLI,
        cancel,
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_named_presented(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &Path)],
    output: Option<&Path>,
    format: NativeOutputFormatV1,
    limits: ResourceLimitsV1,
    metadata_limit: u64,
    presentation: NativePresentationLimitsV1,
    cancel: &AtomicBool,
) -> O<String> {
    run_named_profiled(
        source,
        result,
        inputs,
        output,
        format,
        limits,
        metadata_limit,
        presentation,
        GemmExecutionProfileV2::OrdinaryF64V1,
        cancel,
    )
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_named_profiled(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &Path)],
    output: Option<&Path>,
    format: NativeOutputFormatV1,
    limits: ResourceLimitsV1,
    metadata_limit: u64,
    presentation: NativePresentationLimitsV1,
    profile: GemmExecutionProfileV2,
    cancel: &AtomicBool,
) -> O<String> {
    if inputs.is_empty() {
        crate::runtime_experimental::validate_gemm_profile(profile)?;
    }
    let mut audit = GemmAudit::new(profile);
    run_named_inner(
        source,
        result,
        inputs,
        output,
        format,
        limits,
        metadata_limit,
        presentation,
        cancel,
        &mut audit,
    )
    .map_err(|d| {
        // A refused CSC profile never entered a fast numerical backend.
        // Keep the typed CSC scope diagnostic in its ordinary schema.
        if matches!(
            d.code,
            "R_NATIVE_CSC_SCOPE"
                | "R_NATIVE_DENSE_LU_SCOPE"
                | "R_NATIVE_DENSE_CHOL_SCOPE"
                | "R_NATIVE_DENSE_QR_SCOPE"
                | "R_NATIVE_DENSE_QR_COD_SCOPE"
                | "R_NATIVE_COMPLEX_SCOPE"
        ) {
            return d;
        }
        if let Err(unavailable) = crate::runtime_experimental::validate_gemm_profile(profile) {
            return unavailable;
        }
        audit.diagnostic(d, 0)
    })
}
#[allow(clippy::too_many_arguments)]
fn run_named_inner(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &Path)],
    output: Option<&Path>,
    format: NativeOutputFormatV1,
    limits: ResourceLimitsV1,
    metadata_limit: u64,
    presentation: NativePresentationLimitsV1,
    cancel: &AtomicBool,
    audit: &mut GemmAudit,
) -> O<String> {
    cancel_check(cancel, 0)?;
    if limits.workers != 1
        || output.is_none() && (limits.disk_bytes != 0 || format == NativeOutputFormatV1::NvArray1)
        || output.is_some() && result.is_none()
    {
        return Err(diag("R_CLI_USAGE", "cli", 0));
    }
    if result.is_some_and(|x| !crate::identifier(x)) {
        return Err(diag("R5_RESULT_NAME", "compile", 0));
    }
    let l = native_limits();
    let OpenedInputs {
        files,
        signature,
        source_slots,
    } = open_inputs(checked_input_names(inputs)?, cancel)?;
    let csc_count = files
        .iter()
        .filter(|(f, _)| matches!(f.format, carrier::NativeInputFormat::Csc { .. }))
        .count();
    let has_csc = csc_count != 0;
    let complex_input_count = files
        .iter()
        .filter(|(f, _)| {
            f.format == carrier::NativeInputFormat::Dense(NativeOutputFormatV1::NvCompl1)
        })
        .count();
    let has_complex_input = complex_input_count != 0;
    if has_complex_input && (has_csc || audit.requested != GemmExecutionProfileV2::OrdinaryF64V1) {
        return Err(diag("R_NATIVE_COMPLEX_SCOPE", "compile", 0));
    }
    if has_csc && audit.requested != GemmExecutionProfileV2::OrdinaryF64V1 {
        return Err(diag("R_NATIVE_CSC_SCOPE", "compile", 0));
    }
    // Classification above is bounded header-only IO. No canonical payload
    // has been imported or admitted. Dense requests keep their actual
    // backend validation before planning/admission.
    let csc_bound = if has_csc {
        128usize
            + 512 * csc_count
            + signature
                .iter()
                .filter(|(_, s)| s.desc.kind == Kind::CscF64)
                .map(|(n, _)| n.len() + 4)
                .sum::<usize>()
    } else {
        0
    };
    let shell = if has_csc {
        NATIVE_CSC_CALC_METADATA_SHELL_BYTES_V1
    } else {
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3
    };
    // The actual unique-source receipt list is retained until response formatting.
    let csc_metadata = (csc_count as u64) * std::mem::size_of::<CscSourceReceipt>() as u64;
    let seeds: BTreeMap<_, _> = signature
        .iter()
        .zip(&source_slots)
        .map(|((n, spec), slot)| {
            (
                n.clone(),
                native_program::OwnerSeed {
                    class: *slot,
                    bytes: if spec.desc.kind == Kind::DenseC64 {
                        // Exact canonical carrier extent already checked by open().
                        spec.desc
                            .shape
                            .logical()
                            .checked_mul(16)
                            .expect("checked complex extent")
                    } else {
                        spec.layout.map_or_else(
                            || 8 * (spec.desc.shape.axes()[1] + 1 + 2 * spec.desc.nnz),
                            |l| l.backing_len * 8,
                        )
                    },
                },
            )
        })
        .collect();
    let program = native_program::NativeProgram::compile_profiled(
        source,
        signature,
        l,
        NativeBindingPolicy::FreshInputsFrozen,
        &seeds,
        0,
        metadata_limit
            .checked_sub(shell)
            .and_then(|v| v.checked_sub(csc_metadata))
            .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?,
        audit.requested,
    )?;
    drop(seeds);
    program.verify_witness()?;
    crate::runtime_experimental::validate_gemm_profile(audit.requested)?;
    let complex_count = program
        .complex_counts()?
        .into_iter()
        .try_fold(0usize, |a, v| a.checked_add(v))
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let fft_count = program
        .fft_counts()?
        .into_iter()
        .try_fold(0usize, |a, b| a.checked_add(b))
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let has_complex = has_complex_input || complex_count != 0 || fft_count != 0;
    let has_fft = fft_count != 0;
    let complex_bound = if has_fft {
        crate::runtime_experimental::native_fft_wire::RESPONSE_ROW
            .checked_mul(fft_count)
            .and_then(|v| {
                v.checked_add(crate::runtime_experimental::native_fft_wire::RESPONSE_EXTRA)
            })
            .ok_or_else(|| diag("R5_RESPONSE_RESOURCE", "compile", 0))?
    } else if has_complex {
        COMPLEX_RESPONSE_EXTRA
    } else {
        0
    };
    let complex_metadata = (complex_count as u64)
        .checked_add(fft_count as u64)
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?
        .checked_mul(std::mem::size_of::<ComplexDenseMetadataRole>() as u64)
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let fft_metadata = if has_fft {
        (fft_count as u64)
            .checked_mul(std::mem::size_of::<NativeFftReceiptV1>() as u64)
            .and_then(|v| v.checked_add(std::mem::size_of::<FftDiagnosticAllocationRole>() as u64))
            .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?
    } else {
        0
    };
    let dense_count = usize::from(program.quote.dense_factors)
        .checked_add(usize::from(program.quote.dense_solves))
        .ok_or_else(|| diag("R_NATIVE_RESOURCE", "admission", 0))?;
    let has_dense_lu = dense_count != 0;
    if has_dense_lu && has_csc {
        return Err(diag("R_NATIVE_DENSE_LU_SCOPE", "compile", 0));
    }
    let dense_metadata = (dense_count as u64)
        .checked_mul(std::mem::size_of::<DenseLuOperation>() as u64)
        .and_then(|v| {
            v.checked_add(
                (program.quote.dense_factors as u64)
                    .checked_mul(DENSE_LU_FACTOR_METADATA_BYTES as u64)?,
            )
        })
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let dense_bound = if has_dense_lu {
        dense_count
            .checked_mul(4096)
            .and_then(|v| v.checked_add(128))
            .ok_or_else(|| diag("R5_RESPONSE_RESOURCE", "compile", 0))?
    } else {
        0
    };
    let chol_count = usize::from(program.quote.chol_factors)
        .checked_add(usize::from(program.quote.chol_solves))
        .ok_or_else(|| diag("R_NATIVE_RESOURCE", "admission", 0))?;
    let has_dense_chol = chol_count != 0;
    if has_dense_chol
        && (has_csc
            || has_dense_lu
            || program.quote.lu_factors != 0
            || program.quote.lu_solves != 0)
    {
        return Err(diag("R_NATIVE_DENSE_CHOL_SCOPE", "compile", 0));
    }
    let chol_metadata = (chol_count as u64)
        .checked_mul(std::mem::size_of::<DenseCholOperation>() as u64)
        .and_then(|v| {
            v.checked_add(
                (program.quote.chol_factors as u64)
                    .checked_mul(DENSE_CHOL_FACTOR_METADATA_BYTES as u64)?,
            )
        })
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let chol_bound = if has_dense_chol {
        chol_count
            .checked_mul(4096)
            .and_then(|v| v.checked_add(128))
            .ok_or_else(|| diag("R5_RESPONSE_RESOURCE", "compile", 0))?
    } else {
        0
    };
    let (cod_factors, cod_solves, cod_pins) = program.cod_counts()?;
    let has_cod = cod_factors != 0 || cod_solves != 0;
    let cod_count = cod_factors
        .checked_add(cod_solves)
        .ok_or_else(|| diag("R_NATIVE_RESOURCE", "admission", 0))?;
    let qr_count = usize::from(program.quote.qr_factors)
        .checked_add(usize::from(program.quote.qr_solves))
        .and_then(|n| n.checked_add(cod_count))
        .ok_or_else(|| diag("R_NATIVE_RESOURCE", "admission", 0))?;
    let has_dense_qr = qr_count != 0;
    let (strict_qr, ranked_qr) = program.qr_modes();
    if has_cod
        && (strict_qr
            || program.quote.qr_solves != 0
            || has_csc
            || has_dense_lu
            || has_dense_chol
            || program.quote.lu_factors != 0
            || program.quote.lu_solves != 0)
    {
        return Err(diag("R_NATIVE_DENSE_QR_COD_SCOPE", "compile", 0));
    }
    if strict_qr && ranked_qr {
        return Err(diag("R_NATIVE_DENSE_QR_SCOPE", "compile", 0));
    }
    if has_dense_qr
        && (has_csc
            || has_dense_lu
            || has_dense_chol
            || program.quote.lu_factors != 0
            || program.quote.lu_solves != 0)
    {
        return Err(diag("R_NATIVE_DENSE_QR_SCOPE", "compile", 0));
    }
    let qr_metadata = (qr_count as u64)
        .checked_mul(if has_cod {
            std::mem::size_of::<DenseQrCodOperation>()
        } else if ranked_qr {
            std::mem::size_of::<DenseQrRankedOperation>()
        } else {
            std::mem::size_of::<DenseQrOperation>()
        } as u64)
        .and_then(|v| {
            v.checked_add(
                (program.quote.qr_factors as u64)
                    .checked_mul(if ranked_qr {
                        DENSE_QR_RANKED_FACTOR_METADATA_BYTES
                    } else {
                        DENSE_QR_FACTOR_METADATA_BYTES
                    } as u64)?
                    .checked_add(
                        u64::from(program.quote.qr_solves)
                            .checked_mul(DENSE_QR_RESULT_METADATA_BYTES as u64)?,
                    )?,
            )
        })
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let qr_metadata = qr_metadata
        .checked_add(
            (cod_factors as u64)
                .checked_mul(std::mem::size_of::<DenseQrCodFactorMetadataRole>() as u64)
                .and_then(|n| {
                    n.checked_add(
                        (cod_solves as u64).checked_mul(DENSE_QR_RESULT_METADATA_BYTES as u64)?,
                    )
                })
                .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?,
        )
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let qr_bound = if has_cod {
        usize::from(program.quote.qr_factors)
            .checked_mul(4096)
            .and_then(|n| n.checked_add(cod_count.checked_mul(8192)?))
            .and_then(|n| n.checked_add(256))
            .ok_or_else(|| diag("R5_RESPONSE_RESOURCE", "compile", 0))?
    } else if has_dense_qr {
        qr_count
            .checked_mul(4096)
            .and_then(|v| v.checked_add(128))
            .ok_or_else(|| diag("R5_RESPONSE_RESOURCE", "compile", 0))?
    } else {
        0
    };
    let lu_count = program
        .quote
        .lu_factors
        .checked_add(program.quote.lu_solves)
        .ok_or_else(|| diag("R_NATIVE_RESOURCE", "admission", 0))?;
    let has_lu = lu_count != 0;
    let lu_metadata = (lu_count as u64)
        .checked_mul(std::mem::size_of::<LuOperation>() as u64)
        .and_then(|v| {
            v.checked_add(
                (program.quote.lu_factors as u64).checked_mul(LU_FACTOR_METADATA_BYTES as u64)?,
            )
        })
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    let shell = if has_fft {
        if has_complex_input {
            NATIVE_FFT_CALC_METADATA_SHELL_BYTES_V1
                .max(NATIVE_COMPLEX_FILE_CALC_METADATA_SHELL_BYTES_V1)
        } else {
            NATIVE_FFT_CALC_METADATA_SHELL_BYTES_V1
        }
    } else if has_complex_input {
        NATIVE_COMPLEX_FILE_CALC_METADATA_SHELL_BYTES_V1
    } else if has_complex {
        NATIVE_COMPLEX_CALC_METADATA_SHELL_BYTES_V1
    } else if has_cod {
        NATIVE_DENSE_QR_COD_CALC_METADATA_SHELL_BYTES_V1
    } else if ranked_qr {
        NATIVE_DENSE_QR_RANKED_CALC_METADATA_SHELL_BYTES_V2
    } else if has_dense_qr {
        NATIVE_DENSE_QR_CALC_METADATA_SHELL_BYTES_V1
    } else if has_dense_chol {
        NATIVE_DENSE_CHOL_CALC_METADATA_SHELL_BYTES_V1
    } else if has_dense_lu {
        NATIVE_DENSE_LU_CALC_METADATA_SHELL_BYTES_V1
    } else if has_lu {
        NATIVE_CSC_LU_CALC_METADATA_SHELL_BYTES_V1
    } else {
        shell
    };
    let lu_bound = if has_lu {
        lu_count
            .checked_mul(4096)
            .and_then(|n| n.checked_add(128))
            .ok_or_else(|| diag("R5_RESPONSE_RESOURCE", "compile", 0))?
    } else {
        0
    };
    let csc_bound = csc_bound
        .checked_add(lu_bound)
        .ok_or_else(|| diag("R5_RESPONSE_RESOURCE", "compile", 0))?;
    let program_metadata = program
        .metadata
        .checked_add(csc_metadata)
        .and_then(|v| v.checked_add(lu_metadata))
        .and_then(|v| v.checked_add(dense_metadata))
        .and_then(|v| v.checked_add(chol_metadata))
        .and_then(|v| v.checked_add(qr_metadata))
        .and_then(|v| v.checked_add(complex_metadata))
        .and_then(|v| v.checked_add(fft_metadata))
        .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
    if (has_lu || has_dense_lu || has_dense_chol || has_dense_qr || has_complex)
        && program_metadata
            .checked_add(shell)
            .is_none_or(|v| v > metadata_limit)
    {
        return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
    }
    if has_lu {
        audit
            .lu_operations
            .try_reserve_exact(lu_count)
            .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
        if audit.lu_operations.capacity() != lu_count {
            return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
        }
    }
    if has_dense_lu {
        let DenseAudit::Lu(v) = &mut audit.dense else {
            return Err(diag("R_NATIVE_RESOURCE", "admission", 0));
        };
        v.try_reserve_exact(dense_count)
            .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
        if v.capacity() != dense_count {
            return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
        }
    }
    if has_dense_chol {
        if !matches!(&audit.dense,DenseAudit::Lu(v) if v.is_empty()&&v.capacity()==0)
            || audit.dense_completed.factor != 0
            || audit.dense_completed.solve != 0
        {
            return Err(diag("R_NATIVE_RESOURCE", "admission", 0));
        }
        let mut v = Vec::new();
        v.try_reserve_exact(chol_count)
            .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
        if v.capacity() != chol_count {
            return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
        }
        audit.dense = DenseAudit::Chol(v);
    }
    if has_dense_qr {
        if !matches!(&audit.dense,DenseAudit::Lu(v) if v.is_empty()&&v.capacity()==0)
            || audit.dense_completed.factor != 0
            || audit.dense_completed.solve != 0
        {
            return Err(diag("R_NATIVE_RESOURCE", "admission", 0));
        }
        if has_cod {
            let mut v = Vec::new();
            v.try_reserve_exact(qr_count)
                .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
            if v.capacity() != qr_count {
                return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
            }
            audit.dense = DenseAudit::QrCod(v);
        } else if ranked_qr {
            let mut v = Vec::new();
            v.try_reserve_exact(qr_count)
                .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
            if v.capacity() != qr_count {
                return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
            }
            audit.dense = DenseAudit::QrRanked(v);
        } else {
            let mut v = Vec::new();
            v.try_reserve_exact(qr_count)
                .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
            if v.capacity() != qr_count {
                return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
            }
            audit.dense = DenseAudit::Qr(v);
        }
    }
    if has_complex {
        if has_csc
            || has_lu
            || has_dense_lu
            || has_dense_chol
            || has_dense_qr
            || !matches!(&audit.dense,DenseAudit::Lu(v) if v.is_empty()&&v.capacity()==0)
        {
            return Err(diag("R_NATIVE_COMPLEX_SCOPE", "compile", 0));
        }
        if has_fft {
            let mut rows = Vec::<NativeFftReceiptV1>::new();
            rows.try_reserve_exact(fft_count)
                .map_err(|_| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?;
            if rows.capacity() != fft_count {
                return Err(diag("R_NATIVE_METADATA_LIMIT", "admission", 0));
            }
            audit.dense = DenseAudit::ComplexFft(rows);
        } else {
            audit.dense = DenseAudit::Complex;
        }
    }
    let mut names = program.final_specs().clone();
    if let Some(name) = result {
        if !names.contains_key(name) {
            return Err(diag("R5_RESULT_NAME", "compile", 0));
        }
        names.retain(|key, _| key == name);
    }
    for (spec, span) in names.values() {
        if spec.desc.kind == Kind::DenseLuFactor {
            return Err(from_failure(
                err("R_NATIVE_DENSE_LU_SCOPE", *span),
                "compile",
            ));
        }
        if spec.desc.kind == Kind::DenseCholFactor {
            return Err(from_failure(
                err("R_NATIVE_DENSE_CHOL_SCOPE", *span),
                "compile",
            ));
        }
        if matches!(
            spec.desc.kind,
            Kind::DenseQrFactor | Kind::DenseQrResult | Kind::DenseQrCodFactor
        ) {
            return Err(from_failure(
                err(
                    if has_cod {
                        "R_NATIVE_DENSE_QR_COD_SCOPE"
                    } else {
                        "R_NATIVE_DENSE_QR_SCOPE"
                    },
                    *span,
                ),
                "compile",
            ));
        }
        if matches!(spec.desc.kind, Kind::CscF64 | Kind::CscLuFactor) {
            return Err(from_failure(err("R_NATIVE_CSC_SCOPE", *span), "compile"));
        }
    }
    if output.is_some() {
        for (spec, span) in names.values() {
            if (format == NativeOutputFormatV1::NvCompl1) != (spec.desc.kind == Kind::DenseC64) {
                return Err(diag("R_NATIVE_OUTPUT_FORMAT", "admission", 0));
            }
            if spec.desc.kind == Kind::DenseC64 {
                continue;
            }
            native_layout::require_canonical(
                spec.layout
                    .ok_or_else(|| from_failure(err("R_NATIVE_CSC_SCOPE", *span), "compile"))?,
                *span,
            )
            .map_err(|f| from_failure(f, "compile"))?;
        }
    }
    let selected_shape = names
        .values()
        .next()
        .map(|(s, _)| s.desc.shape)
        .ok_or(diag("R5_RESULT_NAME", "compile", 0))?;
    let selected_n = selected_shape.logical();
    let array_plan = files.iter().any(|(f, _)| {
        f.format == carrier::NativeInputFormat::Dense(NativeOutputFormatV1::NvArray1)
    }) || program.array
        || output.is_some() && format == NativeOutputFormatV1::NvArray1;
    let plan_name = if has_fft {
        "native-complex-fft-radix2-v1"
    } else if matches!(audit.dense, DenseAudit::Complex | DenseAudit::ComplexFft(_)) {
        "native-complex-f64-v1"
    } else if has_cod {
        "native-dense-qr-cod-v1"
    } else if ranked_qr {
        "native-dense-qr-ranked-v2"
    } else if has_dense_qr {
        "native-dense-qr-v1"
    } else if has_dense_chol {
        "native-dense-chol-v1"
    } else if has_dense_lu {
        "native-dense-lu-v1"
    } else if has_lu {
        "native-csc-lu-v1"
    } else if has_csc {
        "native-csc-v1"
    } else if program.structured {
        "native-control-v1"
    } else if array_plan {
        "native-array-v1"
    } else {
        "native-dense-v1"
    };
    let file_bytes = output
        .map(|path| stream_output::preflight(path, selected_shape, format, cancel))
        .transpose()?;
    let overflow = || diag("R_NATIVE_RESOURCE", "admission", 0);
    let add = |a: u128, b: u128| a.checked_add(b).ok_or_else(overflow);
    let mut bound = 512u128
        + (if program.structured { 1024 } else { 0 })
        + fast_extra(audit.requested) as u128
        + csc_bound as u128
        + dense_bound as u128
        + chol_bound as u128
        + qr_bound as u128
        + complex_bound as u128;
    let mut presented = 0u128;
    let mut presentation_credits = 0u128;
    if file_bytes.is_none() {
        for (name, (spec, _)) in &names {
            let n = u128::from(spec.desc.shape.logical());
            if spec.desc.kind == Kind::DenseC64 {
                presented = add(presented, 2 * n)?;
                presentation_credits = add(presentation_credits, 2 * n)?;
                bound = add(bound, 512 + name.len() as u128 + 38 * n)?;
            } else {
                presented = add(presented, n)?;
                presentation_credits = add(
                    presentation_credits,
                    presentation_work(
                        spec.layout
                            .ok_or_else(|| diag("R_NATIVE_CSC_SCOPE", "compile", 0))?,
                    ),
                )?;
                bound = add(bound, 384 + name.len() as u128 + 19 * n)?;
            }
        }
        if bound > presentation.response_bytes as u128
            || presented > presentation.max_components as u128
        {
            return Err(diag("R5_RESPONSE_RESOURCE", "compile", 0));
        }
    }
    if (has_csc
        || has_dense_lu
        || has_dense_chol
        || has_dense_qr
        || matches!(audit.dense, DenseAudit::Complex | DenseAudit::ComplexFft(_)))
        && file_bytes.is_some()
        && stream_output::RESPONSE_BOUND
            .checked_add(csc_bound)
            .and_then(|v| v.checked_add(dense_bound))
            .and_then(|v| v.checked_add(chol_bound))
            .and_then(|v| v.checked_add(qr_bound))
            .and_then(|v| v.checked_add(complex_bound))
            .is_none_or(|v| v > presentation.response_bytes)
    {
        return Err(diag("R5_RESPONSE_RESOURCE", "compile", 0));
    }
    let mut source_words = 0u128;
    let mut source_work = 0u128;
    for (f, _) in &files {
        match f.format {
            carrier::NativeInputFormat::Dense(NativeOutputFormatV1::NvCompl1) => {
                let n = u128::from(f.shape.logical());
                source_words = add(source_words, 2 * n)?;
                source_work = add(source_work, 6 * n)?;
            }
            carrier::NativeInputFormat::Dense(_) => {
                let n = u128::from(f.shape.logical());
                source_words = add(source_words, n)?;
                source_work = add(source_work, 3 * n)?;
            }
            carrier::NativeInputFormat::Csc { nnz } => {
                let c = u128::from(f.shape.axes()[1]);
                let z = u128::from(nnz);
                source_words = add(source_words, c + 1 + 2 * z)?;
                source_work = add(source_work, 4 * (c + 1) + c + 9 * z)?;
            }
        }
    }
    let input_owners = files
        .len()
        .checked_add(complex_input_count)
        .and_then(|n| n.checked_add(2 * csc_count))
        .ok_or_else(overflow)?;
    let resident = program.quote.resident;
    let mut work = add(source_work, program.quote.work)?;
    let export_work = if file_bytes.is_some() {
        (if format == NativeOutputFormatV1::NvCompl1 {
            6
        } else {
            3
        }) * u128::from(selected_n)
            + u128::from(format.header(selected_shape).expect("preflight").words())
    } else {
        presentation_credits
    };
    work = add(work, export_work)?;
    let payload = add(
        source_words.checked_mul(8).ok_or_else(overflow)?,
        u128::from(file_bytes.unwrap_or(0)),
    )?;
    for (need, cap, code) in [
        (
            resident,
            u128::from(limits.resident_bytes),
            "R_NATIVE_RESIDENT_LIMIT",
        ),
        (work, limits.work_credits, "R_NATIVE_WORK_LIMIT"),
        (
            payload,
            u128::from(limits.payload_bytes),
            "R_NATIVE_PAYLOAD_LIMIT",
        ),
        (
            u128::from(file_bytes.unwrap_or(0)),
            u128::from(limits.disk_bytes),
            "R_NATIVE_DISK_LIMIT",
        ),
    ] {
        if need > cap {
            return Err(diag(code, "admission", 0));
        }
    }
    let slots = LedgerSlotsV1 {
        jobs: 1,
        owners: u32::try_from(program.quote.owners).map_err(|_| overflow())?,
        reservations: program.quote.lu_reservations.max(if has_dense_qr {
            3
        } else if program.quote.dense_factors != 0 || has_complex_input || has_fft {
            2
        } else {
            1
        }),
        pins: if has_fft {
            u32::from(program.quote.fft_pins).max(if program.quote.two_sources { 3 } else { 2 })
        } else if has_cod {
            cod_pins
        } else if program.quote.qr_solves != 0 {
            7
        } else if program.quote.qr_factors != 0 || program.quote.chol_solves != 0 {
            4
        } else if program.quote.chol_factors != 0 {
            if program.quote.two_sources { 3 } else { 2 }
        } else if program.quote.dense_solves != 0 {
            5
        } else if program.quote.dense_factors != 0 {
            3
        } else if program.quote.lu_solves != 0 {
            7
        } else if has_csc {
            5
        } else if program.quote.two_sources {
            3
        } else {
            2
        },
        metadata_bytes: metadata_limit
            .checked_sub(program_metadata)
            .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?,
    };
    let request = ResourceRequestV1::ExplicitV1(limits);
    let quote = quote_native_program_context_with_shell_v1(request, slots, shell)
        .map_err(|e| ledger(e, "admission", 0))?;
    let context = create_native_program_context_with_shell_v1(
        request,
        LedgerSlotsV1 {
            metadata_bytes: quote.metadata.metadata_bytes,
            ..slots
        },
        cancel,
        shell,
    )
    .map_err(|e| ledger(e, "admission", 0))?;
    #[cfg(test)]
    if has_csc {
        crate::resource_context_v1::ledger_v1::TEST_NATIVE_CSC_CALC_CONTEXT_PROBE.with(|p| {
            if let Some(probe) = *p.borrow() {
                probe(&context);
            }
        });
    }
    #[cfg(test)]
    if has_dense_lu {
        crate::resource_context_v1::ledger_v1::TEST_NATIVE_DENSE_LU_CALC_CONTEXT_PROBE.with(|p| {
            if let Some(probe) = *p.borrow() {
                probe(&context);
            }
        });
    }
    #[cfg(test)]
    if has_dense_chol {
        crate::resource_context_v1::ledger_v1::TEST_NATIVE_DENSE_CHOL_CALC_CONTEXT_PROBE.with(
            |p| {
                if let Some(probe) = *p.borrow() {
                    probe(&context);
                }
            },
        );
    }
    #[cfg(test)]
    if has_dense_qr {
        crate::resource_context_v1::ledger_v1::TEST_NATIVE_DENSE_QR_CALC_CONTEXT_PROBE.with(|p| {
            if let Some(probe) = *p.borrow() {
                probe(&context);
            }
        });
    }
    #[cfg(test)]
    if matches!(audit.dense, DenseAudit::Complex | DenseAudit::ComplexFft(_)) {
        crate::resource_context_v1::ledger_v1::TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE.with(|p| {
            if let Some(probe) = *p.borrow() {
                probe(&context);
            }
        });
    }
    let job = context
        .open_job(limits, cancel)
        .map_err(|e| ledger(e, "admission", 0))?;
    let (base, csc_sources) = if has_csc {
        build_sparse_inputs(
            files,
            program.input_names().cloned(),
            source_slots,
            &job,
            cancel,
        )?
    } else {
        (
            build_inputs(
                files,
                program.input_names().cloned(),
                source_slots,
                &job,
                cancel,
            )?,
            Vec::new(),
        )
    };
    let executed = program.execute_profiled(&base, l, &context, &job, cancel, work, audit)?;
    let (stage, k, ops, control) = (
        executed.stage,
        executed.kernels,
        executed.ops,
        executed.control,
    );
    if has_lu
        && (audit.lu_operations.len() != lu_count
            || audit.factor_calls != program.quote.lu_factors
            || audit.solve_calls != program.quote.lu_solves)
    {
        return Err(diag("R_NATIVE_RESOURCE", "execute", k));
    }
    if has_dense_lu
        && (audit.dense_operations().len() != dense_count
            || audit.dense_factor_calls() != usize::from(program.quote.dense_factors)
            || audit.dense_solve_calls() != usize::from(program.quote.dense_solves))
    {
        return Err(diag("R_NATIVE_RESOURCE", "execute", k));
    }
    let dense = has_dense_lu.then(|| DenseLuPresentation {
        operations: audit.dense_operations(),
        factor_calls: audit.dense_factor_calls(),
        solve_calls: audit.dense_solve_calls(),
        extra_bound: dense_bound,
    });
    if has_dense_chol
        && (audit.chol_operations().len() != chol_count
            || audit.chol_factor_calls() != usize::from(program.quote.chol_factors)
            || audit.chol_solve_calls() != usize::from(program.quote.chol_solves))
    {
        return Err(diag("R_NATIVE_RESOURCE", "execute", k));
    }
    let chol = has_dense_chol.then(|| DenseCholPresentation {
        operations: audit.chol_operations(),
        factor_calls: audit.chol_factor_calls(),
        solve_calls: audit.chol_solve_calls(),
        extra_bound: chol_bound,
    });
    if has_dense_qr
        && (audit.qr_operations_len() != qr_count
            || audit.qr_factor_calls() != usize::from(program.quote.qr_factors)
            || audit.qr_solve_calls() != usize::from(program.quote.qr_solves)
            || audit.cod_factor_calls() != cod_factors
            || audit.cod_solve_calls() != cod_solves
            || audit.dense_completed.solution != program.quote.qr_solution_calls
            || audit.dense_completed.residual != program.quote.qr_residual_calls)
    {
        return Err(diag("R_NATIVE_RESOURCE", "execute", k));
    }
    let qr = if matches!(audit.dense, DenseAudit::Complex | DenseAudit::ComplexFft(_)) {
        let completed = audit.complex_completed();
        if completed != program.complex_counts()? {
            return Err(diag("R_NATIVE_RESOURCE", "execute", k));
        }
        if audit.fft_counts()? != program.fft_counts()? {
            return Err(diag("R_NATIVE_RESOURCE", "execute", k));
        }
        let actual_fft = audit.fft_operations().len();
        let operation_count = completed
            .into_iter()
            .try_fold(actual_fft, |a, v| a.checked_add(v))
            .ok_or_else(|| diag("R_NATIVE_RESOURCE", "execute", k))?;
        Some(DenseQrPresentation {
            operations: &audit.dense,
            operation_count,
            factor_calls: completed[0],
            solve_calls: actual_fft,
            extra_bound: complex_bound,
            solution_calls: completed[1],
            residual_calls: completed[2],
        })
    } else {
        has_dense_qr.then(|| DenseQrPresentation {
            operations: &audit.dense,
            operation_count: audit.qr_operations_len(),
            factor_calls: audit.qr_factor_calls(),
            solve_calls: if has_cod {
                audit.cod_factor_calls()
            } else {
                audit.qr_solve_calls()
            },
            extra_bound: qr_bound,
            solution_calls: usize::from(audit.dense_completed.solution),
            residual_calls: usize::from(audit.dense_completed.residual),
        })
    };
    let csc = has_csc.then_some(CscPresentation {
        sources: &csc_sources,
        base: &base,
        calls: audit.spmv_calls,
        work: audit.spmv_work,
        extra_bound: csc_bound,
        lu_operations: &audit.lu_operations,
        factor_calls: audit.factor_calls,
        solve_calls: audit.solve_calls,
    });
    if let (Some(path), Some(bytes)) = (output, file_bytes) {
        let (name, _) = names.iter().next().expect("selected binding proved");
        return stream_output::complete_with_csc(
            &stage.bindings[name],
            name,
            path,
            bytes,
            format,
            plan_name,
            &context,
            &job,
            program.digest,
            ops,
            control,
            program_metadata,
            input_owners,
            k,
            cancel,
            audit.requested,
            audit.completed,
            csc,
            dense,
            chol,
            qr,
        );
    }
    let refusal = || diag("R5_RESPONSE_RESOURCE", "serialize", k);
    cancel_check(cancel, k)?;
    let mut out = public_api::BoundedJson::new(bound as usize, k).map_err(|_| refusal())?;
    let writer = |_: std::fmt::Error| refusal();
    write_header(&mut out, audit.requested, audit.completed, plan_name).map_err(writer)?;
    for b in program.digest {
        write!(&mut out, "{b:02x}").map_err(writer)?;
    }
    out.write_str(r#"","variables":{"#).map_err(writer)?;
    for (i, name) in names.keys().enumerate() {
        cancel_check(cancel, k)?;
        if i > 0 {
            out.write_char(',').map_err(writer)?;
        }
        write_selected_logical(
            &mut out,
            name,
            &stage.bindings[name],
            &job,
            k,
            cancel,
            |_, _, _| {},
        )?;
    }
    cancel_check(cancel, k)?;
    let actual = context.snapshot().map_err(|e| ledger(e, "serialize", k))?;
    write!(&mut out,r#"}},"receipt":{{"kernels_started":{},"scale_calls":{},"gemm_calls":{},"view_calls":{},"materialize_calls":{},"input_owners":{},"accepted_allocations":{},"resident_peak_bytes":{},"work_spent":{},"payload_spent":{},"response_bound_bytes":{},"metadata_bytes":{}"#,k,ops.scale_calls,ops.gemm_calls,ops.view_calls,ops.materialize_calls,input_owners,actual.accepted_allocations,actual.peak_resident_bytes,actual.work_spent,actual.payload_spent,bound,actual.metadata_bytes).map_err(writer)?;
    write!(
        out,
        r#","program_metadata_bytes":{},"effective_metadata_bytes":{}"#,
        program_metadata,
        actual
            .metadata_bytes
            .checked_add(program_metadata)
            .ok_or_else(refusal)?
    )
    .map_err(writer)?;
    write!(
        &mut out,
        r#","dynamic_index_calls":{},"dynamic_selector_reads":{}"#,
        ops.dynamic_index_calls, ops.dynamic_selector_reads
    )
    .map_err(writer)?;
    native_program::write_control(&mut out, control).map_err(writer)?;
    write_csc_receipt(&mut out, csc).map_err(writer)?;
    write_dense_lu_receipt(&mut out, dense).map_err(writer)?;
    write_dense_chol_receipt(&mut out, chol).map_err(writer)?;
    write_dense_qr_receipt(&mut out, qr).map_err(writer)?;
    out.write_str("}}").map_err(writer)?;
    cancel_check(cancel, k)?;
    Ok(out.text)
}

// Each native region has at most 4096 instructions, and the dense
// factor families are admitted only in one fresh straight-line region.
// These eight actual counters therefore fit losslessly in the existing
// x64 quote fields, without increasing the existing quote
// role or introducing a new limit.
pub(in crate::runtime_foundation) type DenseOpCount = u16;
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::runtime_foundation) struct NativeOperationQuote {
    pub new_words: u128,
    pub work: u128,
    pub scale_calls: usize,
    pub gemm_calls: usize,
    pub two_sources: bool,
    pub view_calls: usize,
    pub materialize_calls: usize,
    pub dynamic_index_calls: u128,
    pub dynamic_selector_reads: u128,
    pub new_owners: usize,
    pub lu_factors: usize,
    pub lu_solves: usize,
    pub lu_reservations: u32,
    pub dense_factors: DenseOpCount,
    pub dense_solves: DenseOpCount,
    pub chol_factors: DenseOpCount,
    pub chol_solves: DenseOpCount,
    pub qr_factors: DenseOpCount,
    pub qr_solves: DenseOpCount,
    pub qr_solution_calls: DenseOpCount,
    pub qr_residual_calls: DenseOpCount,
}
pub(in crate::runtime_foundation) fn quote_native_plan_ops(plan: &Plan) -> O<NativeOperationQuote> {
    let overflow = || diag("R_NATIVE_RESOURCE", "admission", 0);
    let mut q = NativeOperationQuote::default();
    for ins in &plan.inst {
        let n = u128::from(ins.desc.shape.logical());
        let (words, work) = match ins.op {
            Op::Input(_) => continue,
            Op::NativeDenseLu(matrix) => {
                let d = plan.inst[matrix].desc;
                let n = d.dims().0;
                let ctx = crate::matrix::factor_v1::Context::new(
                    crate::matrix::factor_v1::LuStageV1::Factor,
                );
                let f = crate::matrix::factor_v1::factor_price(&ctx, n, d.shape.logical())
                    .map_err(|_| overflow())?;
                q.dense_factors = q.dense_factors.checked_add(1).ok_or_else(overflow)?;
                q.new_owners += 1;
                (
                    u128::from(f.packed_bytes / 8) + u128::from(f.pivot_bytes / 8),
                    u128::from(f.work),
                )
            }
            Op::NativeDenseSolve { matrix, rhs, .. } => {
                let d = plan.inst[matrix].desc;
                let b = plan.inst[rhs].desc;
                let ctx = crate::matrix::factor_v1::Context::new(
                    crate::matrix::factor_v1::LuStageV1::Solve,
                );
                let f = crate::matrix::factor_v1::solve_price(
                    &ctx,
                    d.dims().0,
                    b.dims().1,
                    d.shape.logical(),
                    b.shape.logical(),
                    false,
                )
                .map_err(|_| overflow())?;
                q.dense_solves = q.dense_solves.checked_add(1).ok_or_else(overflow)?;
                (u128::from(f.output_bytes / 8), u128::from(f.work))
            }
            Op::NativeDenseChol(matrix) => {
                let d = plan.inst[matrix].desc;
                let n = d.dims().0;
                let ctx = crate::matrix::chol_v1::Context::<u64>::new(
                    crate::matrix::chol_v1::CholStageV1::Factor,
                );
                let f = crate::matrix::chol_v1::factor_price(&ctx, n, d.shape.logical())
                    .map_err(|_| overflow())?;
                q.chol_factors = q.chol_factors.checked_add(1).ok_or_else(overflow)?;
                (u128::from(f.packed_bytes / 8), u128::from(f.work))
            }
            Op::NativeDenseCholSolve { matrix, rhs, .. } => {
                let d = plan.inst[matrix].desc;
                let b = plan.inst[rhs].desc;
                let ctx = crate::matrix::chol_v1::Context::<u64>::new(
                    crate::matrix::chol_v1::CholStageV1::Solve,
                );
                let f = crate::matrix::chol_v1::solve_price(
                    &ctx,
                    d.dims().0,
                    b.dims().1,
                    d.shape.logical(),
                    b.shape.logical(),
                    false,
                )
                .map_err(|_| overflow())?;
                q.chol_solves = q.chol_solves.checked_add(1).ok_or_else(overflow)?;
                (u128::from(f.output_bytes / 8), u128::from(f.work))
            }
            Op::NativeDenseQr(matrix) | Op::NativeDenseQrRanked(matrix) => {
                let d = plan.inst[matrix].desc;
                let (m, n) = d.dims();
                let c = crate::matrix::qr_v1::Context::<u64>::new(
                    crate::matrix::qr_v1::QrStageV1::Factor,
                );
                let price = if matches!(ins.op, Op::NativeDenseQrRanked(..)) {
                    crate::matrix::qr_v1::factor_ranked_price
                } else {
                    crate::matrix::qr_v1::factor_price
                };
                let f = price(&c, m, n, d.shape.logical()).map_err(|_| overflow())?;
                q.qr_factors = q.qr_factors.checked_add(1).ok_or_else(overflow)?;
                q.new_owners += 2;
                (
                    u128::from(f.packed_bytes / 8)
                        + u128::from(f.tau_bytes / 8)
                        + u128::from(f.permutation_bytes / 8),
                    u128::from(f.work),
                )
            }
            Op::NativeDenseQrSolve {
                matrix,
                rhs,
                factor,
            } => {
                let a = plan.inst[matrix].desc;
                let b = plan.inst[rhs].desc;
                let (m, n) = a.dims();
                let p = b.dims().1;
                let c = crate::matrix::qr_v1::Context::<u64>::new(
                    crate::matrix::qr_v1::QrStageV1::Solve,
                );
                let price = if matches!(plan.inst[factor].op, Op::NativeDenseQrRanked(..)) {
                    crate::matrix::qr_v1::solve_ranked_price
                } else {
                    crate::matrix::qr_v1::solve_price
                };
                let f = price(&c, [m, n, p], [a.shape.logical(), b.shape.logical()], false)
                    .map_err(|_| overflow())?;
                q.qr_solves = q.qr_solves.checked_add(1).ok_or_else(overflow)?;
                q.new_owners += 1;
                (
                    u128::from(f.output_bytes / 8) + u128::from(f.residual_bytes / 8),
                    u128::from(f.work),
                )
            }
            Op::NativeQrCodFactor {
                matrix, capacity, ..
            } => {
                if capacity == 0 {
                    q.work = q.work.checked_add(64).ok_or_else(overflow)?;
                    continue;
                }
                let a = plan.inst[matrix].desc;
                let c = crate::matrix::qr_v1::Context::<u64>::new(
                    crate::matrix::qr_v1::QrStageV1::Factor,
                );
                let f = crate::matrix::qr_v1::factor_cod_price(
                    &c,
                    a.dims().1,
                    capacity,
                    a.shape.logical(),
                )
                .map_err(|_| overflow())?;
                q.new_owners = q.new_owners.checked_add(2).ok_or_else(overflow)?;
                (
                    u128::from(f.packed_bytes / 8)
                        + u128::from(f.tau_bytes / 8)
                        + u128::from(f.permutation_bytes / 8),
                    u128::from(f.work),
                )
            }
            Op::NativeQrCodSolve {
                matrix, cod, rhs, ..
            } => {
                let a = plan.inst[matrix].desc;
                let b = plan.inst[rhs].desc;
                let (m, n) = a.dims();
                let Op::NativeQrCodFactor { capacity, .. } = plan.inst[cod].op else {
                    return Err(overflow());
                };
                let c = crate::matrix::qr_v1::Context::<u64>::new(
                    crate::matrix::qr_v1::QrStageV1::Solve,
                );
                let f = crate::matrix::qr_v1::solve_cod_price(
                    &c,
                    [m, n, capacity, b.dims().1],
                    [a.shape.logical(), b.shape.logical()],
                    false,
                )
                .map_err(|_| overflow())?;
                q.new_owners = q.new_owners.checked_add(1).ok_or_else(overflow)?;
                (
                    u128::from(f.output_bytes / 8) + u128::from(f.residual_bytes / 8),
                    u128::from(f.work),
                )
            }
            Op::NativeFft { source, inverse } => {
                let f = native_fft_quote_v1(
                    ins.desc.shape.logical(),
                    plan.inst[source].desc.kind == Kind::DenseC64,
                    inverse,
                )
                .ok_or_else(overflow)?;
                q.new_owners = q.new_owners.checked_add(1).ok_or_else(overflow)?;
                (2 * n, f.work)
            }
            Op::NativeComplex { .. } | Op::NativeComplexProject { .. } => {
                q.view_calls = q.view_calls.checked_add(1).ok_or_else(overflow)?;
                continue;
            }
            Op::NativeQrProject { residual, .. } => {
                let count = if residual {
                    &mut q.qr_residual_calls
                } else {
                    &mut q.qr_solution_calls
                };
                *count = count.checked_add(1).ok_or_else(overflow)?;
                q.view_calls += 1;
                continue;
            }
            Op::NativeCscLu { matrix, policy } => {
                let md = plan.inst[matrix].desc;
                let ls = native_csc_lu_factor_lengths_v1(md.dims().0, md.nnz, policy)
                    .map_err(|_| overflow())?;
                q.lu_factors += 1;
                q.lu_reservations = q.lu_reservations.max(
                    if policy.profile == NativeCscLuProfileV1::CertifiedPivots {
                        4
                    } else {
                        3
                    },
                );
                q.new_owners += 1; // second persistent owner; common increment is first
                (u128::from(ls[0]) + u128::from(ls[1]), 64)
            }
            Op::NativeCscSolve { matrix, .. } => {
                let md = plan.inst[matrix].desc;
                let [n, _] =
                    native_csc_lu_solve_lengths_v1(md.dims().0, md.nnz).ok_or_else(overflow)?;
                q.lu_solves += 1;
                q.lu_reservations = q.lu_reservations.max(2);
                (u128::from(n), 64)
            }
            Op::NativeSpmv(a, _) => {
                let d = plan.inst[a].desc;
                let (r, c) = d.dims();
                (n, u128::from(r) + 2 * u128::from(c) + 8 * u128::from(d.nnz))
            }
            Op::NativeLiteral { .. } => (n, 3 * n),
            Op::NativeFill { .. } => (n, n),
            Op::NativeIndexAssign {
                source,
                rhs,
                plan: ref assign,
            } => {
                if assign.empty {
                    continue;
                }
                q.two_sources = true;
                (
                    n,
                    n * crate::value_foundation::views::index_assign_lane_work(
                        plan.inst[source].desc.shape,
                        plan.inst[rhs].desc.shape,
                    ),
                )
            }
            Op::NativeDynamicIndex {
                source,
                plan: ref dynamic,
            } => {
                let rank = plan.inst[source].desc.shape.axes().len() as u128;
                let mut work = if dynamic.linear {
                    rank + 3
                } else {
                    2 * rank + 3
                };
                q.dynamic_index_calls =
                    q.dynamic_index_calls.checked_add(1).ok_or_else(overflow)?;
                for sel in &dynamic.slots[..usize::from(dynamic.rank)] {
                    if let native_layout::NativeDynamicIndexSelector::Register { reg, .. } = *sel {
                        work = work
                            .checked_add(plan.inst[reg].desc.shape.axes().len() as u128 + 4)
                            .ok_or_else(overflow)?;
                        q.dynamic_selector_reads = q
                            .dynamic_selector_reads
                            .checked_add(1)
                            .ok_or_else(overflow)?;
                    }
                }
                (1, work)
            }
            Op::NativeIndex { source, view, .. } => {
                if view {
                    q.view_calls += 1;
                    continue;
                }
                q.materialize_calls += 1;
                (
                    n,
                    n * (plan.inst[source].desc.shape.axes().len() as u128 + 3),
                )
            }
            Op::NativeBinary { .. } => {
                q.two_sources = true;
                (n, n * (2 * ins.desc.shape.axes().len() as u128 + 5))
            }
            Op::ScaleF64(..) => {
                q.scale_calls += 1;
                (n, 4 * n)
            }
            Op::GemmF64 { left, right, .. } => {
                let (m, k) = ordinary_dims(plan.inst[left].desc, ins.span)
                    .map_err(|f| from_failure(f, "compile"))?;
                let (_, n) = ordinary_dims(plan.inst[right].desc, ins.span)
                    .map_err(|f| from_failure(f, "compile"))?;
                let p = ordinary::core::GemmCorePlanV1::new(m, k, n).ok_or_else(overflow)?;
                q.gemm_calls += 1;
                q.two_sources = true;
                (p.c as u128, p.work().ok_or_else(overflow)?)
            }
            Op::ArrayTransform { transform, .. } => {
                if matches!(transform, ArrayTransform::Materialize) {
                    q.materialize_calls += 1;
                    (n, n * (ins.desc.shape.axes().len() as u128 + 2))
                } else {
                    q.view_calls += 1;
                    continue;
                }
            }
            _ => return Err(diag("R_PLAN_PROFILE", "compile", 0)),
        };
        q.new_words = q.new_words.checked_add(words).ok_or_else(overflow)?;
        q.work = q.work.checked_add(work).ok_or_else(overflow)?;
        q.new_owners += 1;
    }
    Ok(q)
}
fn write_shape(out: &mut impl std::fmt::Write, shape: Shape) -> std::fmt::Result {
    out.write_char('[')?;
    for (i, a) in shape.axes().iter().enumerate() {
        if i > 0 {
            out.write_char(',')?;
        }
        write!(out, "{a}")?;
    }
    out.write_char(']')
}
mod session;
mod stream_output;
pub use session::NativeReplSession;

// The CLI keeps bounded compiler/name/file metadata outside the numeric
// resident ledger. Fixed live caller metadata overlaps the actual native
// backend role; all variable tables are explicitly bounded by existing parser
// and verifier limits (source128KiB, inputs/names128, registers4096, binds512).
// No claim these byte prices bound physical RSS or OS file handles.
const NATIVE_CALC_CALLER_ROLE: usize = std::mem::size_of::<Plan>()
    + 2 * std::mem::size_of::<Session>()
    + std::mem::size_of::<Receipt>()
    + std::mem::size_of::<NativeExecution<'static>>()
    + std::mem::size_of::<Estimate>()
    + std::mem::size_of::<NativeOperationQuote>()
    + std::mem::size_of::<Value>()
    + std::mem::size_of::<JobBudgetV1>()
    + std::mem::size_of::<ResourceLimitsV1>()
    + std::mem::size_of::<LedgerSlotsV1>()
    + std::mem::size_of::<CalcDiagnostic>() * 2
    + std::mem::size_of::<Vec<Arc<Value>>>() * 2
    + std::mem::size_of::<BTreeMap<String, usize>>() * 2
    + std::mem::size_of::<[usize; 32]>();
const _: () = assert!(
    NATIVE_CALC_CALLER_ROLE
        + 2 * std::mem::size_of::<NativeInputSpec>()
        + 2 * std::mem::size_of::<native_layout::NativeLayout>()
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
        + host::native_array_v1::NATIVE_ARRAY_HOST_METADATA_ROLE_BYTES_V1
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
        + host::native_dense_v1::NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V1
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
        + host::native_dense_v1::NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V2
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + native_program::NATIVE_PROGRAM_CALL_EXTRA_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);

// Actual source-word or fill initializer uses the existing shared F64
// allocation role. It has no concurrent numeric source pin or GEMM frame.
const NATIVE_CONSTRUCTOR_ROLE: usize =
    crate::resource_context_v1::ledger_v1::F64_NATIVE_ROLE_BYTES_V1
        + 2 * std::mem::size_of::<Shape>()
        + std::mem::size_of::<&[u64]>()
        + std::mem::size_of::<u64>();
const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + NATIVE_CONSTRUCTOR_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
#[cfg(test)]
#[test]
fn native_constructor_static_role() {
    eprintln!(
        "native_constructor_role={} fresh_total={} shell={}",
        NATIVE_CONSTRUCTOR_ROLE,
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + NATIVE_CONSTRUCTOR_ROLE,
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3
    );
}

const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + host::native_array_v1::NATIVE_BINARY_HOST_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
#[cfg(test)]
#[test]
fn native_binary_static_role() {
    eprintln!(
        "native_binary_role={} fresh_total={} shell={}",
        host::native_array_v1::NATIVE_BINARY_HOST_ROLE,
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + host::native_array_v1::NATIVE_BINARY_HOST_ROLE,
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3
    );
}

const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + host::native_array_v1::NATIVE_INDEX_HOST_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
#[cfg(test)]
#[test]
fn native_index_static_role() {
    eprintln!(
        "native_index_role={} fresh_total={} shell={}",
        host::native_array_v1::NATIVE_INDEX_HOST_ROLE,
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + host::native_array_v1::NATIVE_INDEX_HOST_ROLE,
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3
    );
}

const NATIVE_LOGICAL_PRESENT_EXTRA_ROLE: usize =
    host::native_array_v1::NATIVE_LOGICAL_PRESENT_HOST_ROLE
        + std::mem::size_of::<native_layout::NativeLayout>()
        + std::mem::size_of::<CalcDiagnostic>();
const _: () = assert!(
    native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
        + NATIVE_LOGICAL_PRESENT_EXTRA_ROLE
        + std::mem::size_of::<public_api::BoundedJson>()
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
#[cfg(test)]
#[test]
fn native_logical_present_static_role() {
    eprintln!(
        "native_present_extra_role={} fresh_total={} shell={}",
        NATIVE_LOGICAL_PRESENT_EXTRA_ROLE,
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + NATIVE_LOGICAL_PRESENT_EXTRA_ROLE
            + std::mem::size_of::<public_api::BoundedJson>(),
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3
    );
}

const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
        + host::native_array_v1::NATIVE_INDEX_ASSIGN_HOST_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
// The normalized coordinates, source descriptor, expected layout and
// output shape survive both sequential phases. The selector loop also keeps
// its actual enumerate/item and per-selector span; the gather phase does not.
// Error conversion retains the same caller values but happens after the
// host's pinned numerical operation has returned.
const NATIVE_DYNAMIC_INDEX_EXEC_ROLE: usize = {
    use native_layout::{NativeDynamicIndexPlan, NativeDynamicIndexSelector, NativeLayout};
    use std::mem::size_of;
    let shared = size_of::<NativeInputSpec>()
        + size_of::<NativeLayout>() + size_of::<Shape>()
        + size_of::<[u64;8]>() + size_of::<&[Arc<Value>]>()
        + size_of::<&NativeDynamicIndexPlan>() + size_of::<Span>()
        + size_of::<[usize;3]>() // source register, current kernel, selector rank
        + size_of::<&mut NativeExecution<'static>>();
    let selector = host::native_array_v1::NATIVE_DYNAMIC_INDEX_SELECTOR_HOST_ROLE
        + size_of::<std::iter::Enumerate<std::slice::Iter<'static, NativeDynamicIndexSelector>>>()
        + size_of::<(usize, &NativeDynamicIndexSelector)>()
        + size_of::<NativeDynamicIndexSelector>()
        + size_of::<Span>()
        + size_of::<[u64; 2]>(); // raw and extent
    let gather = host::native_array_v1::NATIVE_DYNAMIC_INDEX_GATHER_HOST_ROLE + size_of::<u64>();
    let conversion = size_of::<NativeArrayHandleV1>()
        + size_of::<NativeDenseErrorV1>()
        + size_of::<NativeArrayErrorV1>()
        + size_of::<ResourceLedgerErrorV1>()
        + size_of::<F64ErrorV1>()
        + size_of::<CalcDiagnostic>()
        + size_of::<Failure>()
        + size_of::<Span>();
    let active = if selector > gather { selector } else { gather };
    shared
        + if active > conversion {
            active
        } else {
            conversion
        }
};
const _: () = assert!(
    native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + NATIVE_DYNAMIC_INDEX_EXEC_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
#[cfg(test)]
#[test]
fn native_index_assign_static_role() {
    eprintln!(
        "native_index_assign_role={} fresh_total={} shell={}",
        host::native_array_v1::NATIVE_INDEX_ASSIGN_HOST_ROLE,
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + host::native_array_v1::NATIVE_INDEX_ASSIGN_HOST_ROLE,
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3
    );
}

#[cfg(test)]
#[test]
fn fast_gemm_audit_reports_failing_operation_not_transaction_sum() {
    let profile = GemmExecutionProfileV2::OrdinaryFastFmaV1 {
        backend: FastGemmBackendV1::ScalarFma,
    };
    let mut audit = GemmAudit::new(profile);
    audit.succeeded(ActualGemmBackendV1::ScalarFma);
    assert_eq!(audit.completed, 1);
    assert_eq!(audit.paid_work, 0);
    audit.failed(Some(ActualGemmBackendV1::ScalarFma), 6);
    let d = audit.diagnostic(diag("R_NATIVE_WORK_LIMIT", "execute", 2), 4);
    let f = d.fast.expect("fast diagnostic");
    assert_eq!(f.committed, 4);
    assert_eq!(f.paid, 6);
    assert_eq!(f.actual, Some(ActualGemmBackendV1::ScalarFma));
    assert_eq!(audit.completed, 1); // staged only, not committed
    audit.failed(None, 0);
    let f = audit
        .diagnostic(diag("R_NATIVE_RESOURCE", "execute", 2), 4)
        .fast
        .unwrap();
    assert_eq!((f.committed, f.paid, f.actual), (4, 0, None));
}

const fn max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
// The retained receipt vector is metadata only; the actual list capacity is
// separately admitted before import. No second numerical owner or value Arc.
const CSC_RECEIPT_VEC: usize = std::mem::size_of::<Vec<CscSourceReceipt>>();
type SpmvLowerResult<'j> = Result<
    (
        crate::resource_context_v1::ledger_v1::PinnedF64V1<'j>,
        crate::resource_context_v1::ledger_v1::F64AllocationReceiptV1,
    ),
    crate::resource_context_v1::ledger_v1::SpmvErrorV1,
>;
type SpmvMappedResult<'j> = Result<
    (
        crate::resource_context_v1::ledger_v1::PinnedF64V1<'j>,
        crate::resource_context_v1::ledger_v1::F64AllocationReceiptV1,
    ),
    CalcDiagnostic,
>;
const CSC_EXEC_LOCAL: usize =
    std::mem::size_of::<crate::resource_context_v1::ledger_v1::PinnedCanonicalCscV1>()
        + std::mem::size_of::<crate::resource_context_v1::ledger_v1::CanonicalCscViewV1>()
        + std::mem::size_of::<crate::resource_context_v1::ledger_v1::PinnedF64V1>()
        + std::mem::size_of::<&crate::resource_context_v1::ledger_v1::TrackedCanonicalCscV1>()
        + std::mem::size_of::<&crate::resource_context_v1::ledger_v1::TrackedF64V1>()
        + std::mem::size_of::<&Arc<Dense>>()
        + std::mem::size_of::<crate::value_foundation::views::StridedLayout>()
        + std::mem::size_of::<native_layout::NativeLayout>()
        + std::mem::size_of::<Shape>()
        + std::mem::size_of::<&Value>() * 2
        + std::mem::size_of::<Span>()
        + std::mem::size_of::<usize>()
        + CSC_RECEIPT_VEC
        + max_role(
            std::mem::size_of::<SpmvLowerResult>()
                + std::mem::size_of::<crate::resource_context_v1::ledger_v1::SpmvErrorV1>()
                + std::mem::size_of::<CalcDiagnostic>(),
            std::mem::size_of::<SpmvMappedResult>() + std::mem::size_of::<CalcDiagnostic>(),
        );
type CscValidateResult<'a> = Result<
    (
        crate::resource_context_v1::ledger_v1::CanonicalCscViewV1<'a>,
        u128,
    ),
    CscErrorV1,
>;
const CSC_IMPORT_LOCAL: usize = std::mem::size_of::<carrier::NativeFile>()
    + 2 * std::mem::size_of::<crate::resource_context_v1::ledger_v1::PinnedU64V1>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::PinnedF64V1>()
    + std::mem::size_of::<CscSourceReceipt>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::CanonicalCscViewV1>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<[u64; 6]>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<CscShapeV1>()
    + CSC_RECEIPT_VEC
    + max_role(
        std::mem::size_of::<CscValidateResult>(),
        std::mem::size_of::<crate::resource_context_v1::ledger_v1::TrackedCanonicalCscV1>()
            + std::mem::size_of::<Result<(Arc<Value>, CscSourceReceipt), CalcDiagnostic>>(),
    );
// Both output modes retain the actual descriptors/alias map, not the matrix
// coordinates; only the real existing dense output transfer runs numerically.
const CSC_PRESENT_LOCAL: usize = CSC_RECEIPT_VEC
    + 2 * std::mem::size_of::<Option<CscPresentation>>()
    + std::mem::size_of::<CscPresentation>()
    + std::mem::size_of::<NativeCscDescriptorV1>()
    + std::mem::size_of::<[crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1; 3]>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
    + std::mem::size_of::<&CscSourceReceipt>()
    + std::mem::size_of::<&String>()
    + std::mem::size_of::<&Arc<Value>>()
    + std::mem::size_of::<&crate::resource_context_v1::ledger_v1::TrackedCanonicalCscV1>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, CscSourceReceipt>>>()
    + std::mem::size_of::<std::collections::btree_map::Iter<'static, String, Arc<Value>>>()
    + std::mem::size_of::<
        std::iter::Enumerate<
            std::array::IntoIter<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1, 3>,
        >,
    >()
    + 2 * std::mem::size_of::<usize>()
    + std::mem::size_of::<bool>();
pub(crate) const NATIVE_CSC_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
    max_role(
        NATIVE_CALC_CALLER_ROLE
            + CSC_IMPORT_LOCAL
            + max_role(
                CSC_VALIDATION_METADATA_BYTES_V1,
                crate::resource_context_v1::ledger_v1::NATIVE_FILE_SECTION_METADATA_ROLE,
            ),
        max_role(
            native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
                + CSC_EXEC_LOCAL
                + max_role(
                    NATIVE_CSC_REPIN_ROLE,
                    max_role(NATIVE_SPMV_BIND_ROLE, NATIVE_SPMV_COMPUTE_ROLE),
                ),
            native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
                + CSC_PRESENT_LOCAL
                + max_role(
                    NATIVE_LOGICAL_PRESENT_EXTRA_ROLE
                        + std::mem::size_of::<public_api::BoundedJson>(),
                    stream_output::EXPORT_ROLE_BYTES,
                ),
        ),
    ),
) as u64;

#[cfg(test)]
#[path = "n7a1_csc_calc_exact_roles_r.rs"]
mod n7a1_csc_calc_exact_roles_r;

// The only additional factor metadata allocation is the shared opaque handle.
// Logical allocation role explicitly covers the refcount words and payload;
// numerical owners are metered separately by the lower ledger.
#[repr(C)]
struct LuFactorMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: TrackedNativeCscLuFactorV1,
}
const LU_FACTOR_METADATA_BYTES: usize = std::mem::size_of::<LuFactorMetadataRole>();
// One cold failure allocation, irrespective of operation count. Its Arc is
// shared on diagnostic clone and the complete payload is admitted before
// any LU operation. Old ordinary/SpMV diagnostics remain inline.
#[repr(C)]
struct LuDiagnosticMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: LuDiagnostic,
}
const LU_DIAGNOSTIC_METADATA_BYTES: usize = std::mem::size_of::<LuDiagnosticMetadataRole>();
const fn role_array_max<const N: usize>(r: [usize; N]) -> usize {
    let mut i = 0;
    let mut m = 0;
    while i < N {
        m = max_role(m, r[i]);
        i += 1;
    }
    m
}
use crate::resource_context_v1::ledger_v1::{
    CanonicalCscViewV1, NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1, NATIVE_CSC_LU_REPIN_ROLE_V1,
    NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1, NativeCscLuAuditEvidenceV1, NativeCscLuDescriptorV1,
    NativeCscLuFactorReceiptV1, NativeCscLuFactorV1, NativeCscLuRatioV1, NativeCscLuSolveReceiptV1,
    PinnedCanonicalCscV1, PinnedF64V1, TrackedF64V1,
};
const LU_EXEC_BASE: usize = std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<PinnedCanonicalCscV1>()
    + std::mem::size_of::<CanonicalCscViewV1>()
    + std::mem::size_of::<&crate::resource_context_v1::ledger_v1::TrackedCanonicalCscV1>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<Result<PinnedCanonicalCscV1, CscErrorV1>>()
    + std::mem::size_of::<R<Value>>();
const LU_CSC_PIN_ERROR_LOCAL: usize = std::mem::size_of::<CscErrorV1>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<&'static str>()
    + std::mem::size_of::<Failure>();
const LU_FACTOR_LOCAL: usize = LU_EXEC_BASE
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<NativeCscLuPolicyV1>()
    + std::mem::size_of::<NativeCscLuFactorV1>()
    + std::mem::size_of::<NativeCscLuFactorReceiptV1>()
    + std::mem::size_of::<
        Result<(NativeCscLuFactorV1, NativeCscLuFactorReceiptV1), NativeCscLuErrorV1>,
    >()
    + std::mem::size_of::<NativeCscLuDescriptorV1>()
    + std::mem::size_of::<TrackedNativeCscLuFactorV1>()
    + std::mem::size_of::<LuOperation>();
const LU_SOLVE_LOCAL: usize = LU_EXEC_BASE
    + 3 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<&Arc<TrackedNativeCscLuFactorV1>>()
    + std::mem::size_of::<&Arc<Dense>>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<NativeCscLuSolvePolicyV1>()
    + std::mem::size_of::<native_layout::NativeLayout>()
    + std::mem::size_of::<crate::value_foundation::views::StridedLayout>()
    + std::mem::size_of::<NativeCscLuFactorV1>()
    + 2 * std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<Result<NativeCscLuFactorV1, NativeCscLuErrorV1>>()
    + std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
    + std::mem::size_of::<NativeCscLuSolveReceiptV1>()
    + std::mem::size_of::<Result<(PinnedF64V1, NativeCscLuSolveReceiptV1), NativeCscLuErrorV1>>()
    + std::mem::size_of::<LuOperation>();
const LU_ERROR_LOCAL: usize = std::mem::size_of::<NativeCscLuErrorV1>()
    + std::mem::size_of::<NativeCscLuCauseV1>()
    + std::mem::size_of::<LuDiagnostic>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<LuAttempt>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&'static str>()
    + LU_DIAGNOSTIC_METADATA_BYTES;
const LU_PRESENT_LOCAL: usize = std::mem::size_of::<GemmAudit>()
    + std::mem::size_of::<&LuOperation>()
    + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, LuOperation>>>()
    + std::mem::size_of::<&NativeCscLuDescriptorV1>()
    + std::mem::size_of::<&NativeCscDescriptorV1>()
    + std::mem::size_of::<&NativeCscLuAuditEvidenceV1>()
    + std::mem::size_of::<&NativeCscLuRatioV1>()
    + std::mem::size_of::<NativeCscLuPolicyV1>()
    + std::mem::size_of::<NativeCscLuSolvePolicyV1>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
    + std::mem::size_of::<(&str, u64)>()
    + std::mem::size_of::<usize>();
pub(crate) const NATIVE_CSC_LU_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_CSC_CALC_METADATA_SHELL_BYTES_V1 as usize,
    max_role(
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + max_role(
                LU_FACTOR_LOCAL
                    + max_role(
                        role_array_max(NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1),
                        max_role(
                            LU_ERROR_LOCAL,
                            max_role(NATIVE_CSC_REPIN_ROLE, LU_CSC_PIN_ERROR_LOCAL),
                        ),
                    ),
                LU_SOLVE_LOCAL
                    + max_role(
                        role_array_max(NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1),
                        max_role(
                            NATIVE_CSC_LU_REPIN_ROLE_V1,
                            max_role(
                                LU_ERROR_LOCAL,
                                max_role(NATIVE_CSC_REPIN_ROLE, LU_CSC_PIN_ERROR_LOCAL),
                            ),
                        ),
                    ),
            ),
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + CSC_PRESENT_LOCAL
            + LU_PRESENT_LOCAL
            + max_role(
                NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + std::mem::size_of::<public_api::BoundedJson>(),
                stream_output::EXPORT_ROLE_BYTES,
            ),
    ),
) as u64;

#[cfg(test)]
#[path = "n7a2_lu_calc_exact_roles_r.rs"]
mod n7a2_lu_calc_exact_roles_r;

// Actual extra shared immutable metadata allocations; one per factor, at most
// one cold typed failure for a whole program. No numerical buffer in these.
#[repr(C)]
struct DenseLuFactorMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: TrackedNativeDenseLuFactorV1,
}
#[repr(C)]
struct DenseLuDiagnosticMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: DenseLuDiagnostic,
}
const DENSE_LU_FACTOR_METADATA_BYTES: usize = std::mem::size_of::<DenseLuFactorMetadataRole>();
const DENSE_LU_DIAGNOSTIC_METADATA_BYTES: usize =
    std::mem::size_of::<DenseLuDiagnosticMetadataRole>();
const DENSE_LU_EXEC_BASE: usize = std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
    + std::mem::size_of::<R<Value>>();
const DENSE_LU_FACTOR_LOCAL: usize = DENSE_LU_EXEC_BASE
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<NativeDenseLuFactorV1>()
    + std::mem::size_of::<NativeDenseLuFactorReceiptV1>()
    + std::mem::size_of::<
        Result<(NativeDenseLuFactorV1, NativeDenseLuFactorReceiptV1), NativeDenseLuErrorV1>,
    >()
    + std::mem::size_of::<TrackedNativeDenseLuFactorV1>()
    + std::mem::size_of::<NativeDenseLuDescriptorV1>()
    + std::mem::size_of::<DenseLuOperation>();
const DENSE_LU_SOLVE_LOCAL: usize = DENSE_LU_EXEC_BASE
    + 3 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseLuFactorV1>>()
    + std::mem::size_of::<NativeDenseLuFactorV1>()
    + std::mem::size_of::<Result<NativeDenseLuFactorV1, NativeDenseLuErrorV1>>()
    + 2 * std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<NativeDenseLuSolveReceiptV1>()
    + std::mem::size_of::<Result<(PinnedF64V1, NativeDenseLuSolveReceiptV1), NativeDenseLuErrorV1>>(
    )
    + std::mem::size_of::<DenseLuOperation>();
const DENSE_LU_ERROR_LOCAL: usize = std::mem::size_of::<NativeDenseLuErrorV1>()
    + std::mem::size_of::<DenseLuAttempt>()
    + std::mem::size_of::<DenseLuDiagnostic>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + DENSE_LU_DIAGNOSTIC_METADATA_BYTES;
// dense_pin_error forwards the concrete ledger failure into the same
// immutable diagnostic mapper; both small call frames coexist.
const DENSE_LU_PIN_ERROR_LOCAL: usize = DENSE_LU_ERROR_LOCAL
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<NativeDenseLuCauseV1>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<DenseLuAttempt>();
const DENSE_LU_INPUT_LOCAL: usize = std::mem::size_of::<&Value>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<&Arc<Dense>>()
    + std::mem::size_of::<crate::value_foundation::views::StridedLayout>()
    + std::mem::size_of::<native_layout::NativeLayout>()
    + std::mem::size_of::<Result<&TrackedF64V1, Failure>>();
const DENSE_LU_PRESENT_LOCAL: usize = std::mem::size_of::<GemmAudit>()
    + 2 * std::mem::size_of::<Option<DenseLuPresentation>>()
    + std::mem::size_of::<DenseLuPresentation>()
    + std::mem::size_of::<&DenseLuOperation>()
    + std::mem::size_of::<&NativeDenseLuDescriptorV1>()
    + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, DenseLuOperation>>>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + max_role(
        std::mem::size_of::<&crate::matrix::factor_v1::LuFactorCountsV1>(),
        std::mem::size_of::<&crate::matrix::factor_v1::LuSolveCountsV1>(),
    )
    + max_role(
        std::mem::size_of::<&[u8; 32]>() + std::mem::size_of::<std::slice::Iter<'static, u8>>(),
        std::mem::size_of::<&[u64]>()
            + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>(),
    );
pub(crate) const NATIVE_DENSE_LU_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
    max_role(
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + max_role(
                DENSE_LU_FACTOR_LOCAL
                    + max_role(
                        role_array_max(NATIVE_DENSE_LU_FACTOR_METADATA_ROLES_V1),
                        max_role(DENSE_LU_PIN_ERROR_LOCAL, DENSE_LU_INPUT_LOCAL),
                    ),
                DENSE_LU_SOLVE_LOCAL
                    + max_role(
                        role_array_max(NATIVE_DENSE_LU_SOLVE_METADATA_ROLES_V1),
                        max_role(
                            NATIVE_DENSE_LU_REPIN_ROLE_V1,
                            max_role(DENSE_LU_PIN_ERROR_LOCAL, DENSE_LU_INPUT_LOCAL),
                        ),
                    ),
            ),
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + DENSE_LU_PRESENT_LOCAL
            + max_role(
                NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + std::mem::size_of::<public_api::BoundedJson>(),
                stream_output::EXPORT_ROLE_BYTES,
            ),
    ),
) as u64;

// Actual extra shared immutable metadata allocations; one per factor, at most
// one cold typed failure for a whole program. No numerical buffer in these.
#[repr(C)]
struct DenseCholFactorMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: TrackedNativeDenseCholFactorV1,
}
#[repr(C)]
struct DenseCholDiagnosticMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: DenseCholDiagnostic,
}
const DENSE_CHOL_FACTOR_METADATA_BYTES: usize = std::mem::size_of::<DenseCholFactorMetadataRole>();
const DENSE_CHOL_DIAGNOSTIC_METADATA_BYTES: usize =
    std::mem::size_of::<DenseCholDiagnosticMetadataRole>();
const DENSE_CHOL_EXEC_BASE: usize = std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
    + std::mem::size_of::<R<Value>>();
const DENSE_CHOL_FACTOR_LOCAL: usize = DENSE_CHOL_EXEC_BASE
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<NativeDenseCholFactorV1>()
    + std::mem::size_of::<NativeDenseCholFactorReceiptV1>()
    + std::mem::size_of::<
        Result<(NativeDenseCholFactorV1, NativeDenseCholFactorReceiptV1), NativeDenseCholErrorV1>,
    >()
    + std::mem::size_of::<TrackedNativeDenseCholFactorV1>()
    + std::mem::size_of::<NativeDenseCholDescriptorV1>()
    + std::mem::size_of::<DenseCholOperation>();
const DENSE_CHOL_SOLVE_LOCAL: usize = DENSE_CHOL_EXEC_BASE
    + 3 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseCholFactorV1>>()
    + std::mem::size_of::<NativeDenseCholFactorV1>()
    + std::mem::size_of::<Result<NativeDenseCholFactorV1, NativeDenseCholErrorV1>>()
    + 2 * std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<NativeDenseCholSolveReceiptV1>()
    + std::mem::size_of::<
        Result<(PinnedF64V1, NativeDenseCholSolveReceiptV1), NativeDenseCholErrorV1>,
    >()
    + std::mem::size_of::<DenseCholOperation>();
const DENSE_CHOL_ERROR_LOCAL: usize = std::mem::size_of::<NativeDenseCholErrorV1>()
    + std::mem::size_of::<DenseCholAttempt>()
    + std::mem::size_of::<DenseCholDiagnostic>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + DENSE_CHOL_DIAGNOSTIC_METADATA_BYTES;
// chol_pin_error forwards the concrete ledger failure into the same
// immutable diagnostic mapper; both small call frames coexist.
const DENSE_CHOL_PIN_ERROR_LOCAL: usize = DENSE_CHOL_ERROR_LOCAL
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<NativeDenseCholCauseV1>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<DenseCholAttempt>();
const DENSE_CHOL_INPUT_LOCAL: usize = std::mem::size_of::<&Value>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<&Arc<Dense>>()
    + std::mem::size_of::<crate::value_foundation::views::StridedLayout>()
    + std::mem::size_of::<native_layout::NativeLayout>()
    + std::mem::size_of::<Result<&TrackedF64V1, Failure>>();
const DENSE_CHOL_PRESENT_LOCAL: usize = std::mem::size_of::<GemmAudit>()
    + 2 * std::mem::size_of::<Option<DenseCholPresentation>>()
    + std::mem::size_of::<DenseCholPresentation>()
    + std::mem::size_of::<&DenseCholOperation>()
    + std::mem::size_of::<&NativeDenseCholDescriptorV1>()
    + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, DenseCholOperation>>>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + max_role(
        std::mem::size_of::<&crate::matrix::chol_v1::CholWideCountsV1>(),
        std::mem::size_of::<&crate::matrix::chol_v1::CholWideCountsV1>(),
    )
    + max_role(
        std::mem::size_of::<&[u8; 32]>() + std::mem::size_of::<std::slice::Iter<'static, u8>>(),
        std::mem::size_of::<&[u64]>()
            + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>(),
    );
pub(crate) const NATIVE_DENSE_CHOL_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
    max_role(
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + max_role(
                DENSE_CHOL_FACTOR_LOCAL
                    + max_role(
                        role_array_max(NATIVE_DENSE_CHOL_FACTOR_METADATA_ROLES_V1),
                        max_role(DENSE_CHOL_PIN_ERROR_LOCAL, DENSE_CHOL_INPUT_LOCAL),
                    ),
                DENSE_CHOL_SOLVE_LOCAL
                    + max_role(
                        role_array_max(NATIVE_DENSE_CHOL_SOLVE_METADATA_ROLES_V1),
                        max_role(
                            NATIVE_DENSE_CHOL_REPIN_ROLE_V1,
                            max_role(DENSE_CHOL_PIN_ERROR_LOCAL, DENSE_CHOL_INPUT_LOCAL),
                        ),
                    ),
            ),
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + DENSE_CHOL_PRESENT_LOCAL
            + max_role(
                NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + std::mem::size_of::<public_api::BoundedJson>(),
                stream_output::EXPORT_ROLE_BYTES,
            ),
    ),
) as u64;

#[repr(C)]
struct DenseQrFactorMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: TrackedNativeDenseQrFactorV1,
}
#[repr(C)]
struct DenseQrDiagnosticMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: DenseQrDiagnostic,
}
#[repr(C)]
struct DenseQrResultMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: TrackedNativeDenseQrResultV1,
}
const DENSE_QR_RESULT_METADATA_BYTES: usize = std::mem::size_of::<DenseQrResultMetadataRole>();
const DENSE_QR_FACTOR_METADATA_BYTES: usize = std::mem::size_of::<DenseQrFactorMetadataRole>();
const DENSE_QR_DIAGNOSTIC_METADATA_BYTES: usize =
    std::mem::size_of::<DenseQrDiagnosticMetadataRole>();
const DENSE_QR_EXEC_BASE: usize = std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
    + std::mem::size_of::<R<Value>>();
const DENSE_QR_FACTOR_LOCAL: usize = DENSE_QR_EXEC_BASE
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<NativeDenseQrFactorV1>()
    + std::mem::size_of::<NativeDenseQrFactorReceiptV1>()
    + std::mem::size_of::<
        Result<(NativeDenseQrFactorV1, NativeDenseQrFactorReceiptV1), NativeDenseQrErrorV1>,
    >()
    + std::mem::size_of::<TrackedNativeDenseQrFactorV1>()
    + std::mem::size_of::<NativeDenseQrDescriptorV1>()
    + std::mem::size_of::<DenseQrOperation>();
const DENSE_QR_SOLVE_LOCAL: usize = DENSE_QR_EXEC_BASE
    + 3 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseQrFactorV1>>()
    + std::mem::size_of::<NativeDenseQrFactorV1>()
    + std::mem::size_of::<Result<NativeDenseQrFactorV1, NativeDenseQrErrorV1>>()
    + 2 * std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<NativeDenseQrResultV1>()
    + std::mem::size_of::<TrackedNativeDenseQrResultV1>()
    + std::mem::size_of::<NativeDenseQrResultDescriptorV1>()
    + std::mem::size_of::<NativeDenseQrSolveReceiptV1>()
    + std::mem::size_of::<
        Result<(NativeDenseQrResultV1, NativeDenseQrSolveReceiptV1), NativeDenseQrErrorV1>,
    >()
    + std::mem::size_of::<DenseQrOperation>();
const DENSE_QR_ERROR_LOCAL: usize = std::mem::size_of::<NativeDenseQrErrorV1>()
    + std::mem::size_of::<DenseQrAttempt>()
    + std::mem::size_of::<DenseQrDiagnostic>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + DENSE_QR_DIAGNOSTIC_METADATA_BYTES;
// qr_pin_error forwards the concrete ledger failure into the same
// immutable diagnostic mapper; both small call frames coexist.
const DENSE_QR_PIN_ERROR_LOCAL: usize = DENSE_QR_ERROR_LOCAL
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<NativeDenseQrCauseV1>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<DenseQrAttempt>();
const DENSE_QR_INPUT_LOCAL: usize = std::mem::size_of::<&Value>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<&Arc<Dense>>()
    + std::mem::size_of::<crate::value_foundation::views::StridedLayout>()
    + std::mem::size_of::<native_layout::NativeLayout>()
    + std::mem::size_of::<Result<&TrackedF64V1, Failure>>();
// A projection borrows the immutable result descriptor and clones one
// actual tracked owner; it starts no lower solve and allocates no numeric
// storage. The returned Dense metadata is part of the existing VM value
// role, whose actual copy/return overlap is priced here.
const DENSE_QR_PROJECT_LOCAL: usize = std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<bool>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseQrResultV1>>()
    + std::mem::size_of::<NativeDenseQrResultDescriptorV1>()
    + std::mem::size_of::<(
        &TrackedF64V1,
        [u64; 2],
        crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1,
        u64,
    )>()
    + std::mem::size_of::<TrackedF64V1>()
    + std::mem::size_of::<Dense>()
    + std::mem::size_of::<R<Value>>()
    + std::mem::size_of::<&mut GemmAudit>()
    + std::mem::size_of::<&mut u16>()
    + std::mem::size_of::<R<()>>();
const DENSE_QR_RECORD_LOCAL: usize = std::mem::size_of::<&mut GemmAudit>()
    + std::mem::size_of::<&mut Vec<DenseQrOperation>>()
    + std::mem::size_of::<&mut u16>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<R<()>>();
const DENSE_QR_PRESENT_LOCAL: usize = std::mem::size_of::<GemmAudit>()
    + 2 * std::mem::size_of::<Option<DenseQrPresentation>>()
    + std::mem::size_of::<DenseQrPresentation>()
    + std::mem::size_of::<&DenseQrOperation>()
    + std::mem::size_of::<&NativeDenseQrDescriptorV1>()
    + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, DenseQrOperation>>>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + std::mem::size_of::<&crate::matrix::qr_v1::QrWideCountsV1>()
    + max_role(
        std::mem::size_of::<&[u8; 32]>() + std::mem::size_of::<std::slice::Iter<'static, u8>>(),
        std::mem::size_of::<&[u64]>()
            + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>(),
    );
pub(crate) const NATIVE_DENSE_QR_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
    max_role(
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + max_role(
                DENSE_QR_PROJECT_LOCAL,
                max_role(
                    DENSE_QR_FACTOR_LOCAL
                        + max_role(
                            role_array_max(NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1),
                            max_role(
                                DENSE_QR_RECORD_LOCAL,
                                max_role(DENSE_QR_PIN_ERROR_LOCAL, DENSE_QR_INPUT_LOCAL),
                            ),
                        ),
                    DENSE_QR_SOLVE_LOCAL
                        + max_role(
                            role_array_max(NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1),
                            max_role(
                                NATIVE_DENSE_QR_REPIN_ROLE_V1,
                                max_role(
                                    DENSE_QR_RECORD_LOCAL,
                                    max_role(DENSE_QR_PIN_ERROR_LOCAL, DENSE_QR_INPUT_LOCAL),
                                ),
                            ),
                        ),
                ),
            ),
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + DENSE_QR_PRESENT_LOCAL
            + max_role(
                NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + std::mem::size_of::<public_api::BoundedJson>(),
                stream_output::EXPORT_ROLE_BYTES,
            ),
    ),
) as u64;

#[repr(C)]
struct DenseQrRankedFactorMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: TrackedNativeDenseQrRankedFactorV2,
}
#[repr(C)]
struct DenseQrRankedDiagnosticMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: DenseQrRankedDiagnostic,
}
const DENSE_QR_RANKED_FACTOR_METADATA_BYTES: usize =
    std::mem::size_of::<DenseQrRankedFactorMetadataRole>();
const DENSE_QR_RANKED_FACTOR_LOCAL: usize = DENSE_QR_EXEC_BASE
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<NativeDenseQrRankedFactorReceiptV2>()
    + std::mem::size_of::<
        Result<
            (
                NativeDenseQrRankedFactorV2,
                NativeDenseQrRankedFactorReceiptV2,
            ),
            NativeDenseQrRankedErrorV2,
        >,
    >()
    + std::mem::size_of::<NativeDenseQrRankedDescriptorV2>()
    + std::mem::size_of::<TrackedNativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<DenseQrRankedOperation>();
// The ordinary VM solve opcode dispatches into a ranked caller with a
// distinct typed return. Its outer borrowed arguments coexist.
const DENSE_QR_RANKED_DISPATCH_LOCAL: usize = std::mem::size_of::<&mut NativeExecution>()
    + 3 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseQrRankedFactorV2>>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<R<Value>>();
const DENSE_QR_RANKED_SOLVE_LOCAL: usize = DENSE_QR_EXEC_BASE
    + DENSE_QR_RANKED_DISPATCH_LOCAL
    + 2 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<&TrackedNativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<Result<NativeDenseQrRankedFactorV2, NativeDenseQrRankedErrorV2>>()
    + 2 * std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<NativeDenseQrResultV1>()
    + std::mem::size_of::<TrackedNativeDenseQrResultV1>()
    + std::mem::size_of::<NativeDenseQrRankedDescriptorV2>()
    + std::mem::size_of::<NativeDenseQrRankedSolveReceiptV2>()
    + std::mem::size_of::<
        Result<
            (NativeDenseQrResultV1, NativeDenseQrRankedSolveReceiptV2),
            NativeDenseQrRankedErrorV2,
        >,
    >()
    + std::mem::size_of::<DenseQrRankedOperation>();
const DENSE_QR_RANKED_ERROR_LOCAL: usize = std::mem::size_of::<NativeDenseQrRankedErrorV2>()
    + std::mem::size_of::<DenseQrAttempt>()
    + std::mem::size_of::<DenseQrRankedDiagnostic>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<DenseQrRankedDiagnosticMetadataRole>();
const DENSE_QR_RANKED_PIN_ERROR_LOCAL: usize = DENSE_QR_RANKED_ERROR_LOCAL
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<NativeDenseQrCauseV1>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<DenseQrAttempt>();
const DENSE_QR_RANKED_RECORD_LOCAL: usize = std::mem::size_of::<&mut GemmAudit>()
    + std::mem::size_of::<&mut Vec<DenseQrRankedOperation>>()
    + std::mem::size_of::<&mut u16>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<R<()>>();
const DENSE_QR_RANKED_RESULT_CHECK_LOCAL: usize =
    std::mem::size_of::<&NativeDenseQrSolveReceiptV1>()
        + std::mem::size_of::<&NativeDenseQrDescriptorV1>()
        + std::mem::size_of::<&PinnedF64V1>()
        + std::mem::size_of::<&NativeDenseQrResultV1>()
        + std::mem::size_of::<Shape>();
const DENSE_QR_RANKED_PRESENT_LOCAL: usize = std::mem::size_of::<GemmAudit>()
    + 2 * std::mem::size_of::<Option<DenseQrPresentation>>()
    + std::mem::size_of::<DenseQrPresentation>()
    + std::mem::size_of::<&DenseAudit>()
    + std::mem::size_of::<&Vec<DenseQrRankedOperation>>()
    + std::mem::size_of::<&DenseQrRankedOperation>()
    + std::mem::size_of::<&NativeDenseQrDescriptorV1>()
    + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, DenseQrRankedOperation>>>(
    )
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + std::mem::size_of::<&crate::matrix::qr_v1::QrWideCountsV1>()
    + std::mem::size_of::<Option<&crate::matrix::qr_v1::QrRankDecisionV2>>()
    + std::mem::size_of::<Option<u64>>()
    + max_role(
        std::mem::size_of::<&[u8; 32]>() + std::mem::size_of::<std::slice::Iter<'static, u8>>(),
        std::mem::size_of::<&[u64]>()
            + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>(),
    );
pub(crate) const NATIVE_DENSE_QR_RANKED_CALC_METADATA_SHELL_BYTES_V2: u64 = max_role(
    NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
    max_role(
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + max_role(
                DENSE_QR_PROJECT_LOCAL,
                max_role(
                    DENSE_QR_RANKED_FACTOR_LOCAL
                        + max_role(
                            role_array_max(NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2),
                            max_role(
                                DENSE_QR_RANKED_RECORD_LOCAL,
                                max_role(DENSE_QR_RANKED_PIN_ERROR_LOCAL, DENSE_QR_INPUT_LOCAL),
                            ),
                        ),
                    DENSE_QR_RANKED_SOLVE_LOCAL
                        + max_role(
                            role_array_max(NATIVE_DENSE_QR_RANKED_SOLVE_METADATA_ROLES_V2),
                            max_role(
                                NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2,
                                max_role(
                                    DENSE_QR_RANKED_RESULT_CHECK_LOCAL,
                                    max_role(
                                        DENSE_QR_RANKED_RECORD_LOCAL,
                                        max_role(
                                            DENSE_QR_RANKED_PIN_ERROR_LOCAL,
                                            DENSE_QR_INPUT_LOCAL,
                                        ),
                                    ),
                                ),
                            ),
                        ),
                ),
            ),
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + DENSE_QR_RANKED_PRESENT_LOCAL
            + max_role(
                NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + std::mem::size_of::<public_api::BoundedJson>(),
                stream_output::EXPORT_ROLE_BYTES,
            ),
    ),
) as u64;

#[repr(C)]
struct DenseQrCodFactorMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: TrackedNativeDenseQrCodFactorV1,
}
#[repr(C)]
struct DenseQrCodDiagnosticMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    value: DenseQrCodDiagnostic,
}
// Actual COD operations retain the caller's immutable borrowed operands;
// lower call and post-return publication hold alternative typed return phases.
type CodFactorCall<'j> = Result<
    (
        NativeDenseQrCodFactorV1<'j>,
        NativeDenseQrCodFactorReceiptV1,
    ),
    NativeDenseQrCodErrorV1,
>;
type CodSolveCall<'j> =
    Result<(NativeDenseQrResultV1<'j>, NativeDenseQrCodSolveReceiptV1), NativeDenseQrCodErrorV1>;
const DENSE_QR_COD_FACTOR_BASE: usize = DENSE_QR_EXEC_BASE
    + 2 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<u64>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseQrRankedFactorV2>>()
    + std::mem::size_of::<&TrackedNativeDenseQrRankedFactorV2>();
const DENSE_QR_COD_FACTOR_REPIN_LOCAL: usize = DENSE_QR_COD_FACTOR_BASE
    + std::mem::size_of::<Result<NativeDenseQrRankedFactorV2, NativeDenseQrRankedErrorV2>>();
const DENSE_QR_COD_FACTOR_RETAIN: usize =
    DENSE_QR_COD_FACTOR_BASE + std::mem::size_of::<NativeDenseQrRankedFactorV2>();
const DENSE_QR_COD_FACTOR_LOCAL: usize = DENSE_QR_COD_FACTOR_RETAIN
    + std::mem::size_of::<&PinnedF64V1>()
    + std::mem::size_of::<&NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<CodFactorCall>();
const DENSE_QR_COD_FACTOR_PUBLISH_LOCAL: usize = DENSE_QR_COD_FACTOR_RETAIN
    + std::mem::size_of::<NativeDenseQrCodFactorV1>()
    + std::mem::size_of::<NativeDenseQrCodFactorReceiptV1>()
    + std::mem::size_of::<NativeDenseQrCodDescriptorV1>()
    + std::mem::size_of::<NativeDenseQrRankedDescriptorV2>()
    + std::mem::size_of::<Option<NativeDenseQrDescriptorV1>>()
    + max_role(
        std::mem::size_of::<TrackedNativeDenseQrCodFactorV1>(),
        std::mem::size_of::<DenseQrCodOperation>() + DENSE_QR_COD_RECORD_LOCAL,
    );
const DENSE_QR_COD_SOLVE_BASE: usize = DENSE_QR_EXEC_BASE
    + 4 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<u64>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseQrRankedFactorV2>>()
    + std::mem::size_of::<&Arc<TrackedNativeDenseQrCodFactorV1>>()
    + std::mem::size_of::<&TrackedNativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<&TrackedNativeDenseQrCodFactorV1>()
    + std::mem::size_of::<&TrackedF64V1>();
const DENSE_QR_COD_SOLVE_F_REPIN_LOCAL: usize = DENSE_QR_COD_SOLVE_BASE
    + std::mem::size_of::<Result<NativeDenseQrRankedFactorV2, NativeDenseQrRankedErrorV2>>();
const DENSE_QR_COD_SOLVE_C_REPIN_LOCAL: usize = DENSE_QR_COD_SOLVE_BASE
    + std::mem::size_of::<NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<&NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<&PinnedF64V1>()
    + std::mem::size_of::<Result<NativeDenseQrCodFactorV1, NativeDenseQrCodErrorV1>>();
const DENSE_QR_COD_SOLVE_RETAIN: usize = DENSE_QR_COD_SOLVE_BASE
    + std::mem::size_of::<NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<NativeDenseQrCodFactorV1>()
    + std::mem::size_of::<NativeDenseQrCodDescriptorV1>()
    + std::mem::size_of::<PinnedF64V1>();
const DENSE_QR_COD_SOLVE_LOCAL: usize = DENSE_QR_COD_SOLVE_RETAIN
    + 2 * std::mem::size_of::<&PinnedF64V1>()
    + std::mem::size_of::<&NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<&NativeDenseQrCodFactorV1>()
    + std::mem::size_of::<CodSolveCall>();
const DENSE_QR_COD_SOLVE_PUBLISH_LOCAL: usize = DENSE_QR_COD_SOLVE_RETAIN
    + std::mem::size_of::<NativeDenseQrResultV1>()
    + std::mem::size_of::<NativeDenseQrCodSolveReceiptV1>()
    + std::mem::size_of::<NativeDenseQrRankedDescriptorV2>()
    + max_role(
        DENSE_QR_RANKED_RESULT_CHECK_LOCAL,
        max_role(
            std::mem::size_of::<TrackedNativeDenseQrResultV1>(),
            std::mem::size_of::<DenseQrCodOperation>() + DENSE_QR_COD_RECORD_LOCAL,
        ),
    );
const DENSE_QR_COD_ERROR_LOCAL: usize = std::mem::size_of::<NativeDenseQrCodErrorV1>()
    + std::mem::size_of::<DenseQrCodDiagnostic>()
    + std::mem::size_of::<DenseQrCodDiagnosticMetadataRole>()
    + std::mem::size_of::<DenseQrAttempt>()
    + std::mem::size_of::<u64>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>();
const DENSE_QR_COD_PIN_ERROR_LOCAL: usize = DENSE_QR_COD_ERROR_LOCAL
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<NativeDenseQrCauseV1>()
    + std::mem::size_of::<NativeDenseQrCodStageV1>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<u64>()
    + std::mem::size_of::<Failure>();
const DENSE_QR_COD_PRIMARY_ERROR_LOCAL: usize = std::mem::size_of::<NativeDenseQrRankedErrorV2>()
    + std::mem::size_of::<DenseQrAttempt>()
    + std::mem::size_of::<DenseQrCodDiagnostic>()
    + std::mem::size_of::<DenseQrCodDiagnosticMetadataRole>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<NativeDenseQrCauseV1>()
    + std::mem::size_of::<DenseQrAttempt>()
    + std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>();
const DENSE_QR_COD_RECORD_LOCAL: usize = std::mem::size_of::<&mut GemmAudit>()
    + std::mem::size_of::<&mut Vec<DenseQrCodOperation>>()
    + std::mem::size_of::<Option<&mut u16>>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<R<()>>();
const DENSE_QR_COD_PRESENT_LOCAL: usize = std::mem::size_of::<GemmAudit>()
    + 2 * std::mem::size_of::<Option<DenseQrPresentation>>()
    + std::mem::size_of::<DenseQrPresentation>()
    + std::mem::size_of::<&DenseAudit>()
    + std::mem::size_of::<&Vec<DenseQrCodOperation>>()
    + std::mem::size_of::<&DenseQrCodOperation>()
    + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, DenseQrCodOperation>>>()
    + 3 * std::mem::size_of::<usize>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + std::mem::size_of::<&NativeDenseQrCodDescriptorV1>()
    + max_role(
        std::mem::size_of::<&NativeDenseQrCodFactorReceiptV1>()
            + std::mem::size_of::<&NativeDenseQrFactorReceiptV1>()
            + std::mem::size_of::<&crate::matrix::qr_v1::CodViewCountsV1>(),
        std::mem::size_of::<&NativeDenseQrCodSolveReceiptV1>()
            + std::mem::size_of::<&NativeDenseQrSolveReceiptV1>()
            + std::mem::size_of::<&crate::matrix::qr_v1::CodSolveCountsV1>(),
    )
    + std::mem::size_of::<&NativeDenseQrDescriptorV1>()
    + std::mem::size_of::<&crate::matrix::qr_v1::QrWideCountsV1>()
    + std::mem::size_of::<Option<&crate::matrix::qr_v1::QrRankDecisionV2>>()
    + std::mem::size_of::<Option<u64>>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>()
    + max_role(
        std::mem::size_of::<&[u8; 32]>() + std::mem::size_of::<std::slice::Iter<'static, u8>>(),
        std::mem::size_of::<&[u64]>()
            + std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, u64>>>(),
    );
const DENSE_QR_COD_PRIMARY_LOCAL: usize = DENSE_QR_EXEC_BASE
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<NativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<NativeDenseQrRankedFactorReceiptV2>()
    + std::mem::size_of::<
        Result<
            (
                NativeDenseQrRankedFactorV2,
                NativeDenseQrRankedFactorReceiptV2,
            ),
            NativeDenseQrRankedErrorV2,
        >,
    >()
    + std::mem::size_of::<NativeDenseQrRankedDescriptorV2>()
    + std::mem::size_of::<TrackedNativeDenseQrRankedFactorV2>()
    + std::mem::size_of::<DenseQrCodOperation>();
const DENSE_QR_COD_FACTOR_PHASE: usize = max_role(
    DENSE_QR_COD_FACTOR_REPIN_LOCAL
        + max_role(
            NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2,
            DENSE_QR_COD_ERROR_LOCAL + std::mem::size_of::<NativeDenseQrRankedErrorV2>(),
        ),
    max_role(
        DENSE_QR_COD_FACTOR_LOCAL
            + max_role(
                role_array_max(NATIVE_DENSE_QR_COD_CAPPED_FACTOR_METADATA_ROLES_V1),
                DENSE_QR_COD_ERROR_LOCAL,
            ),
        max_role(
            DENSE_QR_COD_FACTOR_PUBLISH_LOCAL,
            DENSE_QR_COD_FACTOR_BASE + max_role(DENSE_QR_COD_PIN_ERROR_LOCAL, DENSE_QR_INPUT_LOCAL),
        ),
    ),
);
const DENSE_QR_COD_SOLVE_PHASE: usize = max_role(
    DENSE_QR_COD_SOLVE_F_REPIN_LOCAL
        + max_role(
            NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2,
            DENSE_QR_COD_ERROR_LOCAL + std::mem::size_of::<NativeDenseQrRankedErrorV2>(),
        ),
    max_role(
        DENSE_QR_COD_SOLVE_C_REPIN_LOCAL
            + max_role(
                NATIVE_DENSE_QR_COD_REPIN_METADATA_ROLE_V1,
                DENSE_QR_COD_ERROR_LOCAL,
            ),
        max_role(
            DENSE_QR_COD_SOLVE_LOCAL
                + max_role(
                    role_array_max(NATIVE_DENSE_QR_COD_SOLVE_METADATA_ROLES_V1),
                    DENSE_QR_COD_ERROR_LOCAL,
                ),
            max_role(
                DENSE_QR_COD_SOLVE_PUBLISH_LOCAL,
                DENSE_QR_COD_SOLVE_RETAIN + DENSE_QR_COD_PIN_ERROR_LOCAL,
            ),
        ),
    ),
);
pub(crate) const NATIVE_DENSE_QR_COD_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
    max_role(
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
            + max_role(
                DENSE_QR_PROJECT_LOCAL,
                max_role(
                    DENSE_QR_COD_PRIMARY_LOCAL
                        + max_role(
                            role_array_max(NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2),
                            max_role(
                                DENSE_QR_COD_PRIMARY_ERROR_LOCAL,
                                max_role(DENSE_QR_INPUT_LOCAL, DENSE_QR_COD_RECORD_LOCAL),
                            ),
                        ),
                    max_role(DENSE_QR_COD_FACTOR_PHASE, DENSE_QR_COD_SOLVE_PHASE),
                ),
            ),
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + DENSE_QR_COD_PRESENT_LOCAL
            + max_role(
                NATIVE_LOGICAL_PRESENT_EXTRA_ROLE + std::mem::size_of::<public_api::BoundedJson>(),
                stream_output::EXPORT_ROLE_BYTES,
            ),
    ),
) as u64;

#[repr(C)]
struct ComplexDenseMetadataRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    dense: Dense,
}
const COMPLEX_EXEC_BASE: usize = std::mem::size_of::<&mut NativeExecution>()
    + 2 * std::mem::size_of::<&Value>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + 2 * std::mem::size_of::<TrackedF64V1>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<O<Value>>()
    + std::mem::size_of::<R<Value>>();
const COMPLEX_OWNER_LOCAL: usize = std::mem::size_of::<&Value>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<Option<(&Arc<Dense>, crate::value_foundation::views::StridedLayout)>>()
    + std::mem::size_of::<native_layout::NativeLayout>()
    + std::mem::size_of::<O<TrackedF64V1>>();
const COMPLEX_PIN_LOCAL: usize = 2 * std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
    + crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1;
const COMPLEX_PUBLISH_LOCAL: usize = 2 * std::mem::size_of::<PinnedF64V1>()
    + std::mem::size_of::<[TrackedF64V1; 2]>()
    + std::mem::size_of::<Result<Dense, crate::value_foundation::Reject>>()
    + std::mem::size_of::<Dense>()
    + std::mem::size_of::<Arc<Dense>>()
    + std::mem::size_of::<Value>()
    + std::mem::size_of::<O<()>>();
const COMPLEX_ERROR_LOCAL: usize = std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<ResourceLedgerErrorV1>();
const COMPLEX_RECORD_LOCAL: usize = std::mem::size_of::<&mut GemmAudit>()
    + std::mem::size_of::<Option<bool>>()
    + std::mem::size_of::<&mut u16>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<R<()>>();
const COMPLEX_EXEC_ROLE: usize = COMPLEX_EXEC_BASE
    + max_role(
        COMPLEX_OWNER_LOCAL,
        max_role(
            COMPLEX_PIN_LOCAL,
            max_role(
                COMPLEX_PUBLISH_LOCAL,
                max_role(COMPLEX_ERROR_LOCAL, COMPLEX_RECORD_LOCAL),
            ),
        ),
    );
const COMPLEX_INLINE_BASE: usize = std::mem::size_of::<public_api::BoundedJson>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<&usize>()
    + std::mem::size_of::<&str>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<&[TrackedF64V1; 2]>()
    + std::mem::size_of::<[PinnedF64V1; 2]>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<O<()>>();
const COMPLEX_INLINE_ROLE: usize = COMPLEX_INLINE_BASE
    + max_role(
        std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
            + crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1,
        std::mem::size_of::<std::iter::Enumerate<std::slice::Iter<'static, PinnedF64V1<'static>>>>(
        ) + std::mem::size_of::<&PinnedF64V1>()
            + 2 * std::mem::size_of::<usize>()
            + 3 * std::mem::size_of::<u64>()
            + std::mem::size_of::<std::ops::Range<u64>>()
            + std::mem::size_of::<Option<u64>>()
            + crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1,
    );
const COMPLEX_PRESENT_ROLE: usize = std::mem::size_of::<GemmAudit>()
    + 2 * std::mem::size_of::<Option<DenseQrPresentation>>()
    + std::mem::size_of::<DenseQrPresentation>()
    + std::mem::size_of::<&DenseAudit>()
    + std::mem::size_of::<[usize; 3]>()
    + std::mem::size_of::<O<[usize; 3]>>()
    + std::mem::size_of::<std::slice::Iter<'static, Inst>>()
    + std::mem::size_of::<&Inst>();
pub(crate) const NATIVE_COMPLEX_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize,
    max_role(
        native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + COMPLEX_EXEC_ROLE,
        native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
            + COMPLEX_PRESENT_ROLE
            + max_role(
                COMPLEX_INLINE_ROLE,
                stream_output::COMPLEX_EXPORT_ROLE_BYTES,
            ),
    ),
) as u64;
const COMPLEX_FILE_IMPORT_LOCAL: usize = std::mem::size_of::<carrier::NativeFile>()
    + std::mem::size_of::<usize>()
    + 2 * std::mem::size_of::<u64>()
    + std::mem::size_of::<&JobBudgetV1>()
    + std::mem::size_of::<&AtomicBool>()
    + std::mem::size_of::<Result<[PinnedF64V1; 2], FileF64Error>>()
    + std::mem::size_of::<O<Arc<Value>>>()
    + std::mem::size_of::<std::vec::IntoIter<(carrier::NativeFile, usize)>>()
    + std::mem::size_of::<Vec<usize>>();
const COMPLEX_FILE_IMPORT_ROLE: usize = COMPLEX_FILE_IMPORT_LOCAL
    + max_role(
        crate::resource_context_v1::ledger_v1::COMPLEX_FILE_METADATA_ROLE,
        std::mem::size_of::<[PinnedF64V1; 2]>()
            + std::mem::size_of::<[TrackedF64V1; 2]>()
            + std::mem::size_of::<Result<Dense, crate::value_foundation::Reject>>()
            + std::mem::size_of::<Dense>()
            + std::mem::size_of::<Arc<Dense>>()
            + std::mem::size_of::<Value>()
            + std::mem::size_of::<FileF64Error>()
            + std::mem::size_of::<CalcDiagnostic>(),
    );
pub(crate) const NATIVE_COMPLEX_FILE_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_COMPLEX_CALC_METADATA_SHELL_BYTES_V1 as usize,
    NATIVE_CALC_CALLER_ROLE + COMPLEX_FILE_IMPORT_ROLE,
) as u64;
#[repr(C)]
struct FftDiagnosticAllocationRole {
    strong: std::sync::atomic::AtomicUsize,
    weak: std::sync::atomic::AtomicUsize,
    error: NativeFftErrorV1,
}
const FFT_EXEC_LOCAL: usize = std::mem::size_of::<&mut NativeExecution>()
    + std::mem::size_of::<&Value>()
    + std::mem::size_of::<Shape>()
    + std::mem::size_of::<Span>()
    + std::mem::size_of::<usize>()
    + std::mem::size_of::<bool>()
    + std::mem::size_of::<&Vec<NativeFftReceiptV1>>()
    + std::mem::size_of::<&TrackedF64V1>()
    + std::mem::size_of::<Option<&TrackedF64V1>>()
    + std::mem::size_of::<crate::resource_context_v1::ledger_v1::NativeFftQuoteV1>()
    + std::mem::size_of::<Result<([PinnedF64V1; 2], NativeFftReceiptV1), NativeFftErrorV1>>()
    + std::mem::size_of::<O<(Value, NativeFftReceiptV1)>>();
const FFT_BIND_LOCAL: usize = std::mem::size_of::<
    Option<(&Arc<Dense>, crate::value_foundation::views::StridedLayout)>,
>() + std::mem::size_of::<native_layout::NativeLayout>()
    + std::mem::size_of::<&[TrackedF64V1; 2]>()
    + std::mem::size_of::<&Arc<Dense>>();
const FFT_PIN_LOCAL: usize = std::mem::size_of::<PinnedF64V1>()
    + crate::resource_context_v1::ledger_v1::F64_EXPORT_PIN_LEDGER_ROLE_BYTES_V1
    + std::mem::size_of::<Result<PinnedF64V1, ResourceLedgerErrorV1>>()
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<CalcDiagnostic>();
const FFT_LOWER_LOCAL: usize = std::mem::size_of::<[PinnedF64V1; 2]>()
    + std::mem::size_of::<&[PinnedF64V1; 2]>()
    + crate::resource_context_v1::ledger_v1::NATIVE_FFT_METADATA_ROLE;
const FFT_PUBLISH_LOCAL: usize = std::mem::size_of::<[PinnedF64V1; 2]>()
    + std::mem::size_of::<NativeFftReceiptV1>()
    + std::mem::size_of::<[TrackedF64V1; 2]>()
    + std::mem::size_of::<Result<Dense, crate::value_foundation::Reject>>()
    + std::mem::size_of::<Dense>()
    + std::mem::size_of::<Value>()
    + std::mem::size_of::<Arc<Dense>>()
    + std::mem::size_of::<[Option<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>; 2]>()
    + std::mem::size_of::<[crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1; 2]>()
    + std::mem::size_of::<[Option<u64>; 2]>()
    + std::mem::size_of::<[u64; 2]>()
    + std::mem::size_of::<
        std::slice::Iter<'static, Option<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>>,
    >()
    + std::mem::size_of::<
        std::iter::Flatten<
            std::slice::Iter<
                'static,
                Option<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>,
            >,
        >,
    >()
    + std::mem::size_of::<
        std::iter::Zip<std::slice::Iter<'static, u64>, std::array::IntoIter<u64, 2>>,
    >();
const FFT_ERROR_LOCAL: usize = std::mem::size_of::<NativeFftErrorV1>()
    + std::mem::size_of::<NativeFftCauseV1>()
    + std::mem::size_of::<ResourceLedgerErrorV1>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<Arc<NativeFftErrorV1>>()
    + std::mem::size_of::<Failure>()
    + std::mem::size_of::<R<Value>>();
const FFT_EXEC_ROLE: usize = FFT_EXEC_LOCAL
    + max_role(
        FFT_BIND_LOCAL,
        max_role(
            FFT_PIN_LOCAL,
            max_role(
                FFT_LOWER_LOCAL,
                max_role(FFT_PUBLISH_LOCAL, FFT_ERROR_LOCAL),
            ),
        ),
    );
const FFT_PRESENT_ROLE: usize = COMPLEX_PRESENT_ROLE
    + std::mem::size_of::<&[NativeFftReceiptV1]>()
    + std::mem::size_of::<&NativeFftReceiptV1>()
    + std::mem::size_of::<std::slice::Iter<'static, NativeFftReceiptV1>>()
    + std::mem::size_of::<&crate::resource_context_v1::ledger_v1::NativeFftCountsV1>()
    + std::mem::size_of::<Option<crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1>>()
    + std::mem::size_of::<Option<u64>>()
    + std::mem::size_of::<&mut public_api::BoundedJson>()
    + std::mem::size_of::<std::fmt::Arguments>()
    + 3 * std::mem::size_of::<usize>();
// Error formatting occurs after the native job unwinds, not concurrently
// with the lower/output stages. This is a bounded logical response role.
const FFT_ERROR_WIRE_ROLE: usize = crate::runtime_experimental::native_fft_wire::ERROR_BOUND
    + std::mem::size_of::<String>()
    + std::mem::size_of::<&mut String>()
    + std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<&Arc<NativeFftErrorV1>>()
    + std::mem::size_of::<&NativeFftErrorV1>()
    + std::mem::size_of::<&crate::resource_context_v1::ledger_v1::NativeFftCountsV1>()
    + std::mem::size_of::<NativeFftCauseV1>()
    + std::mem::size_of::<&ResourceLedgerErrorV1>()
    + std::mem::size_of::<Option<u64>>()
    + std::mem::size_of::<Option<u128>>()
    + std::mem::size_of::<Option<&str>>()
    + std::mem::size_of::<std::fmt::Arguments>();
pub(crate) const NATIVE_FFT_CALC_METADATA_SHELL_BYTES_V1: u64 = max_role(
    NATIVE_COMPLEX_CALC_METADATA_SHELL_BYTES_V1 as usize,
    max_role(
        FFT_ERROR_WIRE_ROLE,
        max_role(
            native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE + FFT_EXEC_ROLE,
            native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
                + FFT_PRESENT_ROLE
                + max_role(
                    COMPLEX_INLINE_ROLE,
                    stream_output::COMPLEX_EXPORT_ROLE_BYTES,
                ),
        ),
    ),
) as u64;
#[cfg(test)]
#[path = "n7b1_dense_lu_exact_calc_roles_r.rs"]
mod n7b1_dense_lu_exact_calc_roles_r;

#[cfg(test)]
#[path = "n7c1_dense_chol_exact_calc_roles_r.rs"]
mod n7c1_dense_chol_exact_calc_roles_r;

#[cfg(test)]
#[path = "n7d1_dense_qr_exact_calc_roles_r.rs"]
mod n7d1_dense_qr_exact_calc_roles_r;

#[cfg(test)]
#[path = "n7d2_qr_ranked_exact_roles_r.rs"]
mod n7d2_qr_ranked_exact_roles_r;

#[cfg(test)]
#[path = "n7d3b_cod_calc_exact_roles_r.rs"]
mod n7d3b_cod_calc_exact_roles_r;

#[cfg(test)]
#[path = "native_calc/n7e0_complex_execution_r.rs"]
mod n7e0_complex_execution_r;

#[cfg(test)]
#[path = "native_calc/n7e0_complex_pin_pressure_r.rs"]
mod n7e0_complex_pin_pressure_r;

#[cfg(test)]
#[path = "native_calc/n7e0_complex_exact_roles_r.rs"]
mod n7e0_complex_exact_roles_r;

#[cfg(test)]
#[path = "native_calc/n7e1_complex_exact_import_roles_r.rs"]
mod n7e1_complex_exact_import_roles_r;

#[cfg(test)]
#[path = "native_calc/n7e2_fft_actual_execution_auth_r.rs"]
mod n7e2_fft_actual_execution_auth_r;

#[cfg(test)]
#[path = "native_calc/n7e2_fft_exact_primary_roles_r.rs"]
mod n7e2_fft_exact_primary_roles_r;

#[cfg(test)]
#[path = "native_calc/n7e2_fft_exact_dynamic_metadata_r.rs"]
mod n7e2_fft_exact_dynamic_metadata_r;
