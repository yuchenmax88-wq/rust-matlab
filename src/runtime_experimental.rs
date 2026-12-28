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
        }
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
        json
    }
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
/// Run a fresh ordinary-F64 typed calculation through the shared verified VM.
/// With an NVCOO input the one actual native sparse plan receives T and X.
/// Output consists only of complete selected/all immutable bindings. Response
/// bounds are separate from the incumbent bounded numeric backing limit.
pub fn calc_json(
    source: &str,
    result: Option<&str>,
    sparse_input: Option<&std::path::Path>,
    resident_bytes: u64,
    response_bytes: usize,
    max_components: usize,
    cancel: &AtomicBool,
) -> Result<String, CalcDiagnostic> {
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
