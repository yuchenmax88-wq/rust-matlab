//! Shared typed calculation runtime and explicit engineering-plan adapters.
//! Primary calc is ordinary finite F64; no legacy Workspace fallback.
//! Only the explicitly supplied native sparse carrier is read by calc.
// Fixed, bounded diagnostic metadata stays inline so error reporting never
// creates an unaccounted allocation on a resource-admission failure.
#![allow(clippy::result_large_err)]
use std::sync::atomic::AtomicBool;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub start: usize,
    pub end: usize,
    pub kernels_started: usize,
}
impl Diagnostic {
    /// One complete diagnostic record; no source text, paths or partial result.
    pub fn json(&self) -> String {
        format!(
            r#"{{"schema":1,"status":"error","scope":"dense-runtime-experimental","code":{},"start":{},"end":{},"kernels_started":{}}}"#,
            crate::report::quote(self.code),
            self.start,
            self.end,
            self.kernels_started
        )
    }
}
/// Execute one bounded ASCII script in a fresh session using the explicit
/// ordinary-f64-v1 plan. Return one complete JSON record with a named dense
/// result encoded as column-major IEEE-754 binary64 hex words. Success means
/// computed, not independently verified. Cancel is cooperative between kernels.
pub fn run_ordinary_json(
    source: &str,
    result: &str,
    cancel: &AtomicBool,
) -> std::result::Result<String, Diagnostic> {
    crate::runtime_foundation::run_ordinary_result(source, result, cancel)
}

/// Opt-in finite rank-two copy-on-write dialect. The cap applies to admitted
/// numeric backing capacities during execution, not whole-process memory.
pub fn run_cow_json(
    source: &str,
    result: &str,
    resident_bytes: u64,
    cancel: &AtomicBool,
) -> std::result::Result<String, Diagnostic> {
    crate::runtime_foundation::run_cow_result(source, result, cancel, resident_bytes)
}
/// Version-6 diagnostic; older dense routes retain their exact record shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparseDiagnostic {
    pub code: &'static str,
    pub stage: &'static str,
    pub case: usize,
    pub input_offset: Option<u64>,
    pub start: usize,
    pub end: usize,
    pub kernels_started: usize,
    pub case_kernels_started: usize,
}
impl SparseDiagnostic {
    pub fn json(&self) -> String {
        format!(
            r#"{{"schema":1,"status":"error","scope":"sparse-runtime-experimental","plan_version":6,"plan":"sparse-replay-v1","code":"{}","stage":"{}","case":{},"input_offset":{},"start":{},"end":{},"kernels_started":{},"case_kernels_started":{}}}"#,
            self.code,
            self.stage,
            self.case,
            self.input_offset
                .map_or_else(|| "null".into(), |i| i.to_string()),
            self.start,
            self.end,
            self.kernels_started,
            self.case_kernels_started
        )
    }
}
/// Bounded two-case native sparse replay. Only reads the two named inputs.
pub fn run_sparse_json(
    source: &str,
    result: &str,
    paths: [&std::path::Path; 2],
    emit: usize,
    limit: u64,
    cancel: &AtomicBool,
) -> Result<String, SparseDiagnostic> {
    crate::runtime_foundation::run_sparse(source, result, paths, emit, limit, cancel)
}

/// Opt-in bounded structured branch using the same ordinary typed VM.
pub fn run_branch_json(
    source: &str,
    result: &str,
    resident_bytes: u64,
    cancel: &AtomicBool,
) -> Result<String, Diagnostic> {
    crate::runtime_foundation::run_branch_result(source, result, cancel, resident_bytes)
}

/// Immutable typed host binding and bounded two-case composition.
pub use crate::runtime_foundation::host;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use crate::resource_context_v1::ledger_v1::{
    ActualGemmBackendV1, FastGemmBackendV1, GemmExecutionProfileV2, GemmUnavailableReasonV1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FastDiagnostic {
    pub(crate) requested: FastGemmBackendV1,
    pub(crate) actual: Option<ActualGemmBackendV1>,
    pub(crate) committed: u128,
    pub(crate) paid: u128,
    pub(crate) unavailable: Option<GemmUnavailableReasonV1>,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub fn validate_gemm_profile(profile: GemmExecutionProfileV2) -> Result<(), CalcDiagnostic> {
    use crate::matrix::f3_ordinary::core::fast::PreparedGemm;
    PreparedGemm::prepare(profile)
        .map(|_| ())
        .map_err(|reason| {
            let GemmExecutionProfileV2::OrdinaryFastFmaV1 { backend } = profile else {
                unreachable!()
            };
            let mut d = CalcDiagnostic::new("R_NATIVE_GEMM_BACKEND_UNAVAILABLE", "options");
            d.fast = Some(FastDiagnostic {
                requested: backend,
                actual: None,
                committed: 0,
                paid: 0,
                unavailable: Some(reason),
            });
            d
        })
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NativeCscCalcDiagnostic {
    Csc(crate::resource_context_v1::ledger_v1::CscInputErrorV1),
    Spmv(crate::resource_context_v1::ledger_v1::SpmvInputErrorV1),
    Lu(std::sync::Arc<native_lu_wire::LuDiagnostic>),
    DenseLu(std::sync::Arc<native_dense_lu_wire::DenseLuDiagnostic>),
    DenseChol(std::sync::Arc<native_dense_chol_wire::DenseCholDiagnostic>),
    DenseQr(std::sync::Arc<native_dense_qr_wire::DenseQrDiagnostic>),
    DenseQrRanked(std::sync::Arc<native_dense_qr_wire::DenseQrRankedDiagnostic>),
    DenseQrCod(std::sync::Arc<native_dense_qr_wire::DenseQrCodDiagnostic>),
    Fft(std::sync::Arc<crate::resource_context_v1::ledger_v1::NativeFftErrorV1>),
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod native_dense_chol_wire;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod native_dense_lu_wire;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod native_dense_qr_wire;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod native_fft_wire;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod native_lu_wire;
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeCscCalcDiagnostic {
    fn append(&self, json: &mut String) {
        use crate::resource_context_v1::ledger_v1::{
            CscInputCodeV1 as CC, CscOperandV1 as CO, SpmvArithmeticOpV1 as SA,
            SpmvInputCodeV1 as SC, SpmvOperandV1 as SO,
        };
        use std::fmt::Write;
        fn optional<T: std::fmt::Display>(x: Option<T>) -> String {
            x.map_or_else(|| "null".into(), |x| x.to_string())
        }
        fn bits(x: Option<u64>) -> String {
            x.map_or_else(|| "null".into(), |x| format!("\"{x:016x}\""))
        }
        json.pop();
        match self {
            Self::Fft(e) => {
                json.write_str(r#","fft_detail":"#).expect("String write");
                native_fft_wire::write_error(json, e).expect("String write");
                json.write_char('}').expect("String write");
                debug_assert!(json.len() <= native_fft_wire::ERROR_BOUND);
            }
            Self::DenseLu(e) => {
                json.write_str(r#","dense_lu_detail":"#)
                    .expect("String write");
                native_dense_lu_wire::write_error(json, e).expect("String write");
                json.write_char('}').expect("String write");
            }
            Self::DenseChol(e) => {
                json.write_str(r#","chol_detail":"#).expect("String write");
                native_dense_chol_wire::write_error(json, e).expect("String write");
                json.write_char('}').expect("String write");
            }
            Self::DenseQr(e) => {
                json.write_str(r#","qr_detail":"#).expect("String write");
                native_dense_qr_wire::write_error(json, e).expect("String write");
                json.write_char('}').expect("String write");
            }
            Self::DenseQrRanked(e) => {
                json.write_str(r#","qr_detail":"#).expect("String write");
                native_dense_qr_wire::write_ranked_error(json, e).expect("String write");
                json.write_char('}').expect("String write");
            }
            Self::DenseQrCod(e) => {
                json.write_str(r#","qr_detail":"#).expect("String write");
                native_dense_qr_wire::write_cod_error(json, e).expect("String write");
                json.write_char('}').expect("String write");
            }
            Self::Lu(e) => {
                json.write_str(",\"lu_detail\":").expect("String write");
                native_lu_wire::write_error(json, e).expect("String write");
                json.write_char('}').expect("String write");
            }
            Self::Csc(e) => {
                let operand = match e.operand {
                    CO::Pointer => "pointer",
                    CO::RowIndex => "row_index",
                    CO::Values => "values",
                    CO::Shape => "shape",
                };
                let code = match e.code {
                    CC::ForeignContext => "foreign_context",
                    CC::WrongJob => "wrong_job",
                    CC::CountOverflow => "count_overflow",
                    CC::Length => "length",
                    CC::StoredExceedsLogical => "stored_exceeds_logical",
                    CC::PointerStart => "pointer_start",
                    CC::PointerEnd => "pointer_end",
                    CC::PointerOrder => "pointer_order",
                    CC::PointerRange => "pointer_range",
                    CC::RowRange => "row_range",
                    CC::RowOrder => "row_order",
                    CC::NonFinite => "non_finite",
                    CC::ExplicitZero => "explicit_zero",
                };
                write!(json,",\"csc_detail\":{{\"operand\":\"{operand}\",\"code\":\"{code}\",\"index\":{},\"column\":{},\"raw_bits\":{},\"need\":{},\"cap\":{}}}}}",optional(e.index),optional(e.column),bits(e.raw_word),optional(e.need),optional(e.cap)).expect("String write");
            }
            Self::Spmv(e) => {
                let operand = match e.operand {
                    SO::Matrix => "matrix",
                    SO::Vector => "vector",
                    SO::Result => "result",
                };
                let code = match e.code {
                    SC::ForeignContext => "foreign_context",
                    SC::WrongJob => "wrong_job",
                    SC::Length => "length",
                    SC::NonFinite => "non_finite",
                };
                let op = match e.operation {
                    Some(SA::Product) => "\"product\"",
                    Some(SA::Add) => "\"add\"",
                    None => "null",
                };
                write!(json,",\"spmv_detail\":{{\"operand\":\"{operand}\",\"code\":\"{code}\",\"operation\":{op},\"row\":{},\"column\":{},\"slot\":{},\"raw_bits\":{},\"need\":{},\"cap\":{},\"requested_bytes\":{},\"actual_capacity_bytes\":{}}}}}",optional(e.row),optional(e.column),optional(e.slot),bits(e.raw_word),optional(e.need),optional(e.cap),e.requested_bytes,optional(e.actual_capacity_bytes)).expect("String write");
            }
        }
    }
}
/// Product calculation protocol: real typed VM diagnostics with byte spans.
/// No paths, source text, old-parser fallbacks or partial result records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalcDiagnostic {
    pub code: &'static str,
    pub stage: &'static str,
    pub start: usize,
    pub end: usize,
    pub kernels_started: usize,
    pub case: usize,
    pub input_offset: Option<u64>,
    pub element_index: Option<u64>,
    pub raw_bits: Option<u64>,
    // Compact mutually-exclusive output detail: zero means absent,
    // MAX means cleanup pending, other values are byte offset + 1.
    pub(crate) output_detail: u64,
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fast: Option<FastDiagnostic>,
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) sparse: Option<NativeCscCalcDiagnostic>,
}
impl CalcDiagnostic {
    pub fn new(code: &'static str, stage: &'static str) -> Self {
        Self {
            code,
            stage,
            start: 0,
            end: 0,
            kernels_started: 0,
            case: 0,
            input_offset: None,
            element_index: None,
            raw_bits: None,
            output_detail: 0,
            #[cfg(feature = "runtime-scalable-value-experimental")]
            fast: None,
            #[cfg(feature = "runtime-scalable-value-experimental")]
            sparse: None,
        }
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn with_output_offset(mut self, offset: u64) -> Self {
        self.output_detail = offset
            .checked_add(1)
            .filter(|n| *n != u64::MAX)
            .expect("output SHA length bound");
        self
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn with_cleanup_pending(mut self) -> Self {
        self.output_detail = u64::MAX;
        self
    }
    pub fn output_offset(&self) -> Option<u64> {
        if self.output_detail != u64::MAX {
            self.output_detail.checked_sub(1)
        } else {
            None
        }
    }
    pub fn temporary_cleanup_pending(&self) -> bool {
        self.output_detail == u64::MAX
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub fn with_gemm_request(mut self, profile: GemmExecutionProfileV2, committed: u128) -> Self {
        if self.fast.is_none()
            && let GemmExecutionProfileV2::OrdinaryFastFmaV1 { backend } = profile
        {
            self.fast = Some(FastDiagnostic {
                requested: backend,
                actual: None,
                committed,
                paid: 0,
                unavailable: None,
            });
        }
        self
    }
    pub fn json(&self) -> String {
        #[cfg(feature = "runtime-scalable-value-experimental")]
        let schema = if self.fast.is_some() { 4 } else { 3 };
        #[cfg(not(feature = "runtime-scalable-value-experimental"))]
        let schema = 3;
        let mut json = format!(
            r#"{{"schema":{schema},"status":"error","scope":"typed-calc-v1","code":{},"stage":{},"start":{},"end":{},"kernels_started":{},"case":{},"input_offset":{}}}"#,
            crate::report::quote(self.code),
            crate::report::quote(self.stage),
            self.start,
            self.end,
            self.kernels_started,
            self.case,
            self.input_offset
                .map_or_else(|| "null".into(), |v| v.to_string())
        );
        if let (Some(index), Some(bits)) = (self.element_index, self.raw_bits) {
            use std::fmt::Write;
            json.pop();
            write!(
                &mut json,
                ",\"element_index\":{index},\"raw_bits\":\"{bits:016x}\"}}"
            )
            .expect("String write");
        }
        if let Some(offset) = self.output_offset() {
            use std::fmt::Write;
            json.pop();
            write!(&mut json, ",\"output_offset\":{offset}}}").expect("String write");
        }
        if self.temporary_cleanup_pending() {
            json.pop();
            json.push_str(",\"temporary_cleanup_pending\":true}");
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        if let Some(f) = self.fast {
            use std::fmt::Write;
            // Append bounded fixed fields, preserving existing diagnostic details.
            json.pop();
            let actual = f.actual.map_or("null", |_| "");
            write!(&mut json,",\"profile\":\"ordinary-fast-fma-v1\",\"requested_backend\":\"{}\",\"actual_backend\":",f.requested.label()).expect("String write");
            if let Some(a) = f.actual {
                write!(&mut json, "\"{}\"", a.label()).expect("String write");
            } else {
                json.push_str(actual);
            }
            write!(
                &mut json,
                ",\"gemm_completed_calls\":{},\"paid_gemm_work\":{}",
                f.committed, f.paid
            )
            .expect("String write");
            if let Some(u) = f.unavailable {
                write!(&mut json, ",\"unavailable_reason\":\"{}\"", u.label())
                    .expect("String write");
            }
            json.push('}');
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        if let Some(detail) = &self.sparse {
            detail.append(&mut json);
        }
        json
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub fn calc_native_file_json(
    source: &str,
    result: &str,
    input: &std::path::Path,
    output: &std::path::Path,
    limits: crate::resource_context_v1::ResourceLimitsV1,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    crate::runtime_foundation::run_native_file_calc(source, result, input, output, limits, cancel)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub fn calc_native_json(
    source: &str,
    result: Option<&str>,
    input: &std::path::Path,
    limits: crate::resource_context_v1::ResourceLimitsV1,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    crate::runtime_foundation::run_native_calc(source, result, input, limits, cancel)
}
/// Canonical native output carrier; input format is recognized by magic.
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeOutputFormatV1 {
    NvDense1,
    NvArray1,
    NvCompl1,
}
/// Overridable default project safety budgets, not hardware observations.
pub const NATIVE_DEFAULT_RESIDENT_BYTES: u64 = 256 * 1024 * 1024;
pub const NATIVE_DEFAULT_WORK_CREDITS: u128 = 2_000_000_000;
pub const NATIVE_DEFAULT_OWNER_SLOTS: u32 = 4224;
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativePresentationLimitsV1 {
    pub response_bytes: usize,
    pub max_components: usize,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativePresentationLimitsV1 {
    pub const CLI: Self = Self {
        response_bytes: 2 * 1024 * 1024,
        max_components: usize::MAX,
    };
}
/// Verified native dense calculation with zero or more named genuine NVDENSE1 inputs and
/// optional atomic selected binary output. Identical path spellings share one
/// actual immutable imported owner. No untracked fallback.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub fn calc_native_inputs_json(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &std::path::Path)],
    output: Option<&std::path::Path>,
    limits: crate::resource_context_v1::ResourceLimitsV1,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    calc_native_inputs_with_format_json(
        source,
        result,
        inputs,
        output,
        NativeOutputFormatV1::NvDense1,
        limits,
        cancel,
    )
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub fn calc_native_inputs_with_format_json(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &std::path::Path)],
    output: Option<&std::path::Path>,
    format: NativeOutputFormatV1,
    limits: crate::resource_context_v1::ResourceLimitsV1,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    calc_native_inputs_with_format_and_metadata_json(
        source,
        result,
        inputs,
        output,
        format,
        limits,
        crate::resource_context_v1::ledger_v1::NATIVE_PROGRAM_DEFAULT_METADATA_BYTES,
        cancel,
    )
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[allow(clippy::too_many_arguments)]
pub fn calc_native_inputs_with_format_and_metadata_json(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &std::path::Path)],
    output: Option<&std::path::Path>,
    format: NativeOutputFormatV1,
    limits: crate::resource_context_v1::ResourceLimitsV1,
    metadata_bytes: u64,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    crate::runtime_foundation::run_native_named_calc(
        source,
        result,
        inputs,
        output,
        format,
        limits,
        metadata_bytes,
        cancel,
    )
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[allow(clippy::too_many_arguments)]
pub fn calc_native_inputs_profiled_json(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &std::path::Path)],
    output: Option<&std::path::Path>,
    format: NativeOutputFormatV1,
    limits: crate::resource_context_v1::ResourceLimitsV1,
    metadata_bytes: u64,
    presentation: NativePresentationLimitsV1,
    profile: GemmExecutionProfileV2,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    crate::runtime_foundation::run_native_named_profiled_calc(
        source,
        result,
        inputs,
        output,
        format,
        limits,
        metadata_bytes,
        presentation,
        profile,
        cancel,
    )
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[allow(clippy::too_many_arguments)]
pub fn calc_native_inputs_presented_json(
    source: &str,
    result: Option<&str>,
    inputs: &[(&str, &std::path::Path)],
    output: Option<&std::path::Path>,
    format: NativeOutputFormatV1,
    limits: crate::resource_context_v1::ResourceLimitsV1,
    metadata_bytes: u64,
    presentation: NativePresentationLimitsV1,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    crate::runtime_foundation::run_native_named_presented_calc(
        source,
        result,
        inputs,
        output,
        format,
        limits,
        metadata_bytes,
        presentation,
        cancel,
    )
}
/// Run a fresh ordinary-F64 typed calculation through the shared verified VM.
/// With an NVCOO input the one actual native sparse plan receives T and X.
/// Output consists only of complete selected/all immutable bindings. Response
/// bounds are transport limits, not numerical capacity limits. The old
/// bounded sparse path is selected only by an explicit sparse carrier.
pub fn calc_json(
    source: &str,
    result: Option<&str>,
    sparse_input: Option<&std::path::Path>,
    resident_bytes: u64,
    response_bytes: usize,
    max_components: usize,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
    if sparse_input.is_none() {
        #[cfg(feature = "runtime-scalable-value-experimental")]
        {
            return calc_native_inputs_presented_json(
                source,
                result,
                &[],
                None,
                NativeOutputFormatV1::NvDense1,
                crate::resource_context_v1::ResourceLimitsV1 {
                    resident_bytes,
                    work_credits: NATIVE_DEFAULT_WORK_CREDITS,
                    payload_bytes: 0,
                    disk_bytes: 0,
                    workers: 1,
                },
                crate::resource_context_v1::ledger_v1::NATIVE_PROGRAM_DEFAULT_METADATA_BYTES,
                NativePresentationLimitsV1 {
                    response_bytes,
                    max_components,
                },
                cancel,
            );
        }
        #[cfg(not(feature = "runtime-scalable-value-experimental"))]
        return Err(CalcDiagnostic::new("R_NATIVE_DISABLED", "disabled"));
    }
    // Explicit sparse quarantine only; never a dense-source fallback.
    crate::runtime_foundation::run_primary_calc(
        source,
        result,
        sparse_input,
        resident_bytes,
        response_bytes,
        max_components,
        cancel,
    )
}

/// Stateful primary typed session; no legacy Workspace evaluator.
pub use crate::runtime_foundation::{TypedReplReply, TypedReplSession};

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use crate::runtime_foundation::NativeReplSession;

// Benchmark-only entry: actual production shared core and actual adapter.
// No separate copy of candidate arithmetic, no ledger bypass in user API.
// This intentionally measures native core with bounded synthetic meter; the
// real product CLI/VM/ledger performance gates are separate.
#[cfg(feature = "native-gemm-pulp-experimental")]
#[doc(hidden)]
pub struct NativeGemmP2CoreBench {
    pub output: Vec<f64>,
    pub math_ns: u128,
    pub whole_ns: u128,
    pub before: u64,
    pub after: u64,
    pub paid_terms: u128,
    pub actual: ActualGemmBackendV1,
}
#[cfg(feature = "native-gemm-pulp-experimental")]
#[doc(hidden)]
pub fn native_gemm_p2_core_bench(
    m: usize,
    k: usize,
    n: usize,
    a: &[f64],
    b: &[f64],
    profile: GemmExecutionProfileV2,
) -> Result<NativeGemmP2CoreBench, &'static str> {
    use crate::matrix::f3_ordinary::core::{
        self, GemmCorePlanV1, GemmCoreSpanV1, Monitor, fast::PreparedGemm,
    };
    #[derive(Default)]
    struct Probe {
        before: u64,
        after: u64,
        terms: u128,
    }
    impl Monitor for Probe {
        type Error = ();
        #[inline]
        fn before(&mut self, s: GemmCoreSpanV1) -> Result<(), ()> {
            self.before += 1;
            self.terms += s.elements as u128;
            Ok(())
        }
        #[inline]
        fn after(&mut self, _: GemmCoreSpanV1) {
            self.after += 1;
        }
    }
    let mut meter = Probe::default();
    let mut output = Vec::with_capacity(m.checked_mul(n).ok_or("size")?);
    let start = std::time::Instant::now();
    let p = GemmCorePlanV1::new(m, k, n).ok_or("shape")?;
    let prepared = PreparedGemm::prepare(profile).map_err(|_| "unavailable")?;
    core::scan_inputs(
        p,
        std::hint::black_box(a),
        std::hint::black_box(b),
        &mut meter,
    )
    .map_err(|_| "scan")?;
    core::initialize(p, &mut output, &mut meter).map_err(|_| "init")?;
    let math = std::time::Instant::now();
    prepared
        .multiply(p, a, b, &mut output, &mut meter)
        .map_err(|_| "multiply")?;
    let math_ns = math.elapsed().as_nanos();
    core::finalize(p, &mut output, &mut meter).map_err(|_| "finalize")?;
    let whole_ns = start.elapsed().as_nanos();
    std::hint::black_box(&output);
    assert_eq!(meter.before, meter.after);
    Ok(NativeGemmP2CoreBench {
        output,
        math_ns,
        whole_ns,
        before: meter.before,
        after: meter.after,
        paid_terms: meter.terms,
        actual: prepared.actual(),
    })
}
