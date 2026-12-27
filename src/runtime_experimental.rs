//! Opt-in bounded experimental dense runtime. No file or network access.
//! This is not the existing Workspace language or a certified result API.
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
