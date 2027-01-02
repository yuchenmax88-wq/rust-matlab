//! Primary typed calculation adapter. No new parser, lowering or numeric VM.
// Keep the shared bounded diagnostic inline, including on allocation refusal.
#![allow(clippy::result_large_err)]
use super::*;
use crate::runtime_experimental::CalcDiagnostic;
use std::fmt::Write;
type O<T> = Result<T, CalcDiagnostic>;
fn error(code: &'static str, stage: &'static str, kernels: usize) -> CalcDiagnostic {
    CalcDiagnostic {
        kernels_started: kernels,
        ..CalcDiagnostic::new(code, stage)
    }
}
fn failure(f: Failure, stage: &'static str) -> CalcDiagnostic {
    CalcDiagnostic {
        start: f.span.start,
        end: f.span.end,
        ..error(f.kind, stage, f.kernels_started)
    }
}
fn ensure_running(cancel: &AtomicBool, k: usize) -> O<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(error("R_CANCELLED", "cancel", k));
    }
    Ok(())
}
pub(crate) fn run_primary_calc(
    source: &str,
    result: Option<&str>,
    sparse_input: Option<&std::path::Path>,
    resident_bytes: u64,
    response_bytes: usize,
    max_components: usize,
    cancel: &AtomicBool,
) -> O<String> {
    ensure_running(cancel, 0)?;
    if resident_bytes > ViewLimits::default().resident || response_bytes > 2 * 1024 * 1024 {
        return Err(error("R_CLI_USAGE", "cli", 0));
    }
    if result.is_some_and(|name| !crate::identifier(name)) {
        return Err(error("R5_RESULT_NAME", "compile", 0));
    }
    let limits = ViewLimits {
        resident: resident_bytes,
        ..Default::default()
    };
    let (session, receipt, digest, plan) = if let Some(path) = sparse_input {
        let (session, receipt, digest) = sparse_runtime::run_primary_sparse(
            source, result, path, limits, cancel,
        )
        .map_err(|e| CalcDiagnostic {
            code: e.code,
            stage: e.stage,
            start: e.start,
            end: e.end,
            kernels_started: e.kernels_started,
            case: e.case,
            input_offset: e.input_offset,
            element_index: None,
            raw_bits: None,
            output_detail: 0,
            #[cfg(feature = "runtime-scalable-value-experimental")]
            fast: None,
            #[cfg(feature = "runtime-scalable-value-experimental")]
            sparse: None,
        })?;
        (session, receipt, digest, "sparse-v1")
    } else {
        let mut base = Session::default();
        let p = compile_primary_dense(source, &base, limits)?;
        if result.is_some_and(|name| !p.linear.binds.iter().any(|(n, _)| n == name)) {
            return Err(error("R5_RESULT_NAME", "compile", 0));
        }
        let receipt =
            execute_views(&p, &mut base, limits, cancel).map_err(|f| failure(f, "execute"))?;
        (base, receipt, p.linear.source_digest, "dense-v1")
    };
    serialize(
        &session,
        result,
        receipt,
        digest,
        plan,
        limits,
        response_bytes,
        max_components,
        cancel,
    )
}
fn compile_primary_dense(source: &str, base: &Session, limits: ViewLimits) -> O<ViewPlan> {
    let p = compile_views_version(source, base, limits, 5).map_err(|f| failure(f, "compile"))?;
    // Dense primary execution intentionally admits the ordinary native
    // operations, not the unrelated legacy CSC adapter or certified GEMM.
    if let Some(i) = p.linear.inst.iter().find(|i| {
        !matches!(
            &i.op,
            Op::CowSet(..)
                | Op::Input(_)
                | Op::Literal(_)
                | Op::Flatten(_)
                | Op::Column(..)
                | Op::Scalar(..)
                | Op::GemmF64 { .. }
        )
    }) {
        return Err(failure(err("R_PLAN_PROFILE", i.span), "compile"));
    }
    Ok(p)
}
#[allow(clippy::too_many_arguments)]
fn serialize(
    session: &Session,
    selected: Option<&str>,
    receipt: ViewReceipt,
    digest: [u8; 32],
    plan: &str,
    limits: ViewLimits,
    response_bytes: usize,
    max_components: usize,
    cancel: &AtomicBool,
) -> O<String> {
    let k = receipt.legacy.kernels;
    let refusal = || error("R5_RESPONSE_RESOURCE", "serialize", k);
    let encoding = || error("R5_RESULT_ENCODING", "serialize", k);
    let entries = || {
        session
            .bindings
            .iter()
            .filter(|(name, _)| selected.is_none_or(|sel| name.as_str() == sel))
    };
    if selected.is_some_and(|n| !session.bindings.contains_key(n)) {
        return Err(error("R5_RESULT_NAME", "serialize", k));
    }

    // Quote a conservative complete response before reserving output text.
    // Per word: 21 bytes for a u64 decimal with comma, 19 for a hex word
    // with quotes/comma, <=64 bytes for a COO triplet. No numerical copies.
    let mut bound = 512usize;
    let mut components = 0usize;
    for (name, value) in entries() {
        ensure_running(cancel, k)?;
        let (d, _) = inspect(value, limits.legacy, ROOT).map_err(|_| encoding())?;
        let (count, bytes) = match &**value {
            Value::Dense(_) | Value::DenseView(_) => {
                let n = usize::try_from(d.shape.logical()).map_err(|_| refusal())?;
                (n, n.checked_mul(19).ok_or_else(refusal)?)
            }
            Value::SparseCsc(c) => {
                let (ptr, row, raw) = c.native_buffers();
                if raw.len() != row.len().checked_mul(8).ok_or_else(refusal)? {
                    return Err(encoding());
                }
                let words = ptr.len().checked_add(row.len()).ok_or_else(refusal)?;
                let bytes = words
                    .checked_mul(21)
                    .and_then(|n| row.len().checked_mul(19).and_then(|v| n.checked_add(v)))
                    .ok_or_else(refusal)?;
                (words.checked_add(row.len()).ok_or_else(refusal)?, bytes)
            }
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Value::TrackedCsc(..)
            | Value::TrackedLu(..)
            | Value::TrackedDenseLu(..)
            | Value::TrackedDenseChol(..)
            | Value::TrackedDenseQr(..)
            | Value::TrackedDenseQrRanked(..)
            | Value::TrackedDenseQrCod(..)
            | Value::TrackedQrResult(..) => {
                return Err(encoding());
            }
            Value::SparseCoo(t) => {
                let n = t.triples.len();
                (
                    n.checked_mul(3).ok_or_else(refusal)?,
                    n.checked_mul(64).ok_or_else(refusal)?,
                )
            }
        };
        components = components.checked_add(count).ok_or_else(refusal)?;
        bound = bound
            .checked_add(160)
            .and_then(|x| x.checked_add(name.len()))
            .and_then(|x| x.checked_add(bytes))
            .ok_or_else(refusal)?;
        if bound > response_bytes || components > max_components {
            return Err(refusal());
        }
    }
    if bound > response_bytes || components > max_components {
        return Err(refusal());
    }
    ensure_running(cancel, k)?;
    let mut j = public_api::BoundedJson::new(bound, k).map_err(|_| refusal())?;
    let w = |_: std::fmt::Error| refusal();
    write!(&mut j,r#"{{"schema":3,"status":"computed","scope":"typed-calc-v1","profile":"ordinary-f64-v1","plan":"{plan}","layout":"column-major","source_sha256":""#).map_err(w)?;
    for b in digest {
        write!(&mut j, "{b:02x}").map_err(w)?;
    }
    j.write_str(r#"","variables":{"#).map_err(w)?;
    for (at, (name, value)) in entries().enumerate() {
        ensure_running(cancel, k)?;
        if !crate::identifier(name) {
            return Err(encoding());
        }
        if at != 0 {
            j.write_char(',').map_err(w)?;
        }
        let (d, backing) = inspect(value, limits.legacy, ROOT).map_err(|_| encoding())?;
        let [rows, cols] = d.shape.axes() else {
            return Err(encoding());
        };
        let kind = match &**value {
            Value::Dense(_) | Value::DenseView(_) => "dense",
            Value::SparseCsc(_) => "csc",
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Value::TrackedCsc(..)
            | Value::TrackedLu(..)
            | Value::TrackedDenseLu(..)
            | Value::TrackedDenseChol(..)
            | Value::TrackedDenseQr(..)
            | Value::TrackedDenseQrRanked(..)
            | Value::TrackedDenseQrCod(..)
            | Value::TrackedQrResult(..) => {
                return Err(encoding());
            }
            Value::SparseCoo(_) => "coo",
        };
        write!(&mut j,r#""{name}":{{"kind":"{kind}","dtype":"f64","shape":[{rows},{cols}],"encoding":"ieee754-binary64-hex-word","#).map_err(w)?;
        match &**value {
            Value::Dense(_) | Value::DenseView(_) => {
                let capacity = backing.ok_or_else(encoding)?.capacity;
                let lanes = value
                    .dense_canonical_f64(limits.legacy.value, capacity)
                    .map_err(|_| encoding())?;
                j.write_str(r#""bits":["#).map_err(w)?;
                for (i, &v) in lanes.iter().enumerate() {
                    if i.is_multiple_of(1024) {
                        ensure_running(cancel, k)?;
                    }
                    if !v.is_finite() {
                        return Err(encoding());
                    }
                    if i != 0 {
                        j.write_char(',').map_err(w)?;
                    }
                    write!(&mut j, "\"{:016x}\"", v.to_bits()).map_err(w)?;
                }
                j.write_str("]}").map_err(w)?;
            }
            Value::SparseCsc(c) => {
                let (ptr, row, raw) = c.native_buffers();
                j.write_str(r#""ptr":["#).map_err(w)?;
                for (i, v) in ptr.iter().enumerate() {
                    if i.is_multiple_of(1024) {
                        ensure_running(cancel, k)?;
                    }
                    if i != 0 {
                        j.write_char(',').map_err(w)?;
                    }
                    write!(&mut j, "{v}").map_err(w)?;
                }
                j.write_str(r#"],"row":["#).map_err(w)?;
                for (i, v) in row.iter().enumerate() {
                    if i.is_multiple_of(1024) {
                        ensure_running(cancel, k)?;
                    }
                    if i != 0 {
                        j.write_char(',').map_err(w)?;
                    }
                    write!(&mut j, "{v}").map_err(w)?;
                }
                j.write_str(r#"],"bits":["#).map_err(w)?;
                let (words, trailing) = raw.as_chunks::<8>();
                if !trailing.is_empty() {
                    return Err(encoding());
                }
                for (i, v) in words.iter().enumerate() {
                    if i.is_multiple_of(1024) {
                        ensure_running(cancel, k)?;
                    }
                    let v = u64::from_le_bytes(*v);
                    if !f64::from_bits(v).is_finite() {
                        return Err(encoding());
                    }
                    if i != 0 {
                        j.write_char(',').map_err(w)?;
                    }
                    write!(&mut j, "\"{v:016x}\"").map_err(w)?;
                }
                j.write_str("]}").map_err(w)?;
            }
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Value::TrackedCsc(..)
            | Value::TrackedLu(..)
            | Value::TrackedDenseLu(..)
            | Value::TrackedDenseChol(..)
            | Value::TrackedDenseQr(..)
            | Value::TrackedDenseQrRanked(..)
            | Value::TrackedDenseQrCod(..)
            | Value::TrackedQrResult(..) => {
                return Err(encoding());
            }
            Value::SparseCoo(t) => {
                j.write_str(r#""triples":["#).map_err(w)?;
                for (i, &[row, col, bits]) in t.triples.iter().enumerate() {
                    if i.is_multiple_of(1024) {
                        ensure_running(cancel, k)?;
                    }
                    if !f64::from_bits(bits).is_finite() {
                        return Err(encoding());
                    }
                    if i != 0 {
                        j.write_char(',').map_err(w)?;
                    }
                    write!(&mut j, "[{row},{col},\"{bits:016x}\"]").map_err(w)?;
                }
                j.write_str("]}").map_err(w)?;
            }
        }
    }
    let s = receipt.storage;
    let e = receipt.estimate;
    write!(&mut j,r#"}},"receipt":{{"kernels_started":{k},"gemm_calls":{},"cow_detaches":{},"view_ops":{},"csr_adapter_builds":{},"estimated_work":{},"estimated_payload":{},"response_bound_bytes":{bound}}}}}"#,s.gemm_calls,s.cow_detaches,s.view_ops,receipt.legacy.csr_adapter_builds,e.work,e.payload).map_err(w)?;
    ensure_running(cancel, k)?;
    Ok(j.text)
}

mod repl;
pub use repl::{TypedReplReply, TypedReplSession};
