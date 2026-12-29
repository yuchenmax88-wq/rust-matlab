//! Shared typed calculation runtime and explicit engineering-plan adapters.
//! Primary calc is ordinary finite F64; no legacy Workspace fallback.
//! Only the explicitly supplied native sparse carrier is read by calc.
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
    pub fn json(&self) -> String {
        let mut json = format!(
            r#"{{"schema":3,"status":"error","scope":"typed-calc-v1","code":{},"stage":{},"start":{},"end":{},"kernels_started":{},"case":{},"input_offset":{}}}"#,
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
