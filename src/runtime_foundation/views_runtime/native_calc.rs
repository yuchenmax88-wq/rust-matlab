//! Primary native dense profile: the shared compiler/IR/VM, actual tracked
//! finite F64, one explicitly capped job; bounded JSON presentation.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::ledger_v1::{
    F64ErrorV1, FileF64Error, JobBudgetV1, LedgerSlotsV1, ResourceLedgerCodeV1,
    ResourceLedgerErrorV1, create_resource_context_v1, quote_resource_context_v1,
};
use crate::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use crate::runtime_experimental::CalcDiagnostic;
use host::native_dense_v1::{NativeDenseErrorV1, NativeDenseHandleV1};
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
        ResourceLedgerCodeV1::Cancelled => return diag("R_CANCELLED", "cancel", k),
        _ => "R_NATIVE_RESOURCE",
    };
    diag(code, stage, k)
}
fn input_file(path: &Path, cancel: &AtomicBool) -> O<(File, [u64; 2], u64)> {
    cancel_check(cancel, 0)?;
    // Inspect path type before open: no blocking device, directory or FIFO.
    let meta = std::fs::metadata(path).map_err(|_| file_diag("R_NATIVE_FILE_IO", None))?;
    if !meta.is_file() {
        return Err(file_diag("R_NATIVE_FILE_IO", None));
    }
    let mut f = File::open(path).map_err(|_| file_diag("R_NATIVE_FILE_IO", None))?;
    let info = f
        .metadata()
        .map_err(|_| file_diag("R_NATIVE_FILE_IO", None))?;
    if !info.is_file() {
        return Err(file_diag("R_NATIVE_FILE_IO", None));
    }
    let mut bytes = [0u8; 24];
    let mut offset = 0;
    while offset < bytes.len() {
        cancel_check(cancel, 0)?;
        let read = f
            .read(&mut bytes[offset..])
            .map_err(|_| file_diag("R_NATIVE_FILE_IO", Some(offset as u64)))?;
        if read == 0 {
            return Err(format_at(offset as u64));
        }
        offset += read;
        cancel_check(cancel, 0)?;
    }
    if &bytes[..8] != b"NVDENSE1" {
        return Err(format_at(0));
    }
    let rows = u64::from_le_bytes(bytes[8..16].try_into().expect("header span"));
    let cols = u64::from_le_bytes(bytes[16..24].try_into().expect("header span"));
    if rows == 0 {
        return Err(format_at(8));
    }
    if cols == 0 {
        return Err(format_at(16));
    }
    let n128 = u128::from(rows) * u128::from(cols);
    let n = u64::try_from(n128)
        .ok()
        .filter(|n| *n <= (isize::MAX as u64) / 8)
        .ok_or_else(|| format_at(8))?;
    let expected = n
        .checked_mul(8)
        .and_then(|n| n.checked_add(24))
        .ok_or_else(|| format_at(8))?;
    if info.len() != expected {
        return Err(format_at(info.len().min(expected)));
    }
    Ok((f, [rows, cols], n))
}
pub(in crate::runtime_foundation) struct NativeExecution<'a> {
    job: &'a JobBudgetV1,
    cancel: &'a AtomicBool,
    failure: Option<CalcDiagnostic>,
}
impl NativeExecution<'_> {
    pub(in crate::runtime_foundation) fn scale(
        &mut self,
        value: &Value,
        alpha: f64,
        s: Span,
        k: usize,
    ) -> R<Value> {
        let result = NativeDenseHandleV1::from_value(value)
            .and_then(|v| v.scale(self.job, alpha, self.cancel));
        match result {
            Ok((v, _)) => Ok(v.into_value()),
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
}
pub(crate) fn run(
    source: &str,
    result: Option<&str>,
    path: &Path,
    limits: ResourceLimitsV1,
    cancel: &AtomicBool,
) -> O<String> {
    cancel_check(cancel, 0)?;
    if limits.workers != 1 || limits.disk_bytes != 0 {
        return Err(diag("R_CLI_USAGE", "cli", 0));
    }
    if result.is_some_and(|x| !crate::identifier(x)) {
        return Err(diag("R5_RESULT_NAME", "compile", 0));
    }
    let (mut file, axes, n) = input_file(path, cancel)?;
    let l = Limits {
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
    };
    let shape =
        dense_desc(axes[0], axes[1], l.value, ROOT).map_err(|f| from_failure(f, "compile"))?;
    let plan = compile_signature_version(source, vec![("A".into(), shape)], l, 10)
        .map_err(|f| from_failure(f, "compile"))?;
    verify_compiler_witness(&plan).map_err(|f| from_failure(f, "compile"))?;
    let mut names = BTreeMap::from([("A".to_string(), 0usize)]);
    for (name, r) in &plan.binds {
        names.insert(name.clone(), *r);
    }
    if let Some(name) = result {
        if !names.contains_key(name) {
            return Err(diag("R5_RESULT_NAME", "compile", 0));
        }
        names.retain(|key, _| key == name);
    }
    let mut bound = 512u128;
    for name in names.keys() {
        bound += 160 + name.len() as u128 + 19 * u128::from(n);
    }
    if bound > 2 * 1024 * 1024 {
        return Err(diag("R5_RESPONSE_RESOURCE", "compile", 0));
    }
    let scales = plan
        .inst
        .iter()
        .filter(|i| matches!(i.op, Op::ScaleF64(..)))
        .count();
    let estimate = verify_signature_version(&plan, &plan.inputs, l, 10)
        .map_err(|f| from_failure(f, "compile"))?;
    let resident = u128::from(n) * 8 * (1 + scales as u128);
    let work = u128::from(n) * (3 + 4 * scales as u128 + names.len() as u128);
    let payload = u128::from(n) * 8;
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
    ] {
        if need > cap {
            return Err(diag(code, "admission", 0));
        }
    }
    let slots = LedgerSlotsV1 {
        jobs: 1,
        owners: (scales + 1) as u32,
        reservations: 1,
        pins: 2,
        metadata_bytes: u64::MAX,
    };
    let request = ResourceRequestV1::ExplicitV1(limits);
    let quote = quote_resource_context_v1(request, slots).map_err(|e| ledger(e, "admission", 0))?;
    let context = create_resource_context_v1(
        request,
        LedgerSlotsV1 {
            metadata_bytes: quote.metadata.metadata_bytes,
            ..slots
        },
        cancel,
    )
    .map_err(|e| ledger(e, "admission", 0))?;
    let job = context
        .open_job(limits, cancel)
        .map_err(|e| ledger(e, "admission", 0))?;
    let input = job
        .import_f64_file(&mut file, n, cancel)
        .map_err(|f| match f {
            FileF64Error::Ledger(e) => ledger(e, "input", 0),
            FileF64Error::Format(off) => format_at(off),
            FileF64Error::Io(off) => file_diag("R_NATIVE_FILE_IO", Some(off)),
            FileF64Error::Nonfinite { index, bits } => CalcDiagnostic {
                element_index: Some(index),
                raw_bits: Some(bits),
                ..file_diag("R_NATIVE_NONFINITE", Some(24 + index * 8))
            },
        })?;
    let handle = NativeDenseHandleV1::from_pinned(axes, &input)
        .map_err(|_| diag("R_NATIVE_RESOURCE", "input", 0))?;
    drop(input);
    let base = Session {
        bindings: BTreeMap::from([("A".to_owned(), Arc::new(handle.into_value()))]),
    };
    let actual = vec![(
        "A".into(),
        desc(&base.bindings["A"], ROOT).map_err(|f| from_failure(f, "input"))?,
    )];
    verify_signature_version(&plan, &actual, l, 10).map_err(|f| from_failure(f, "compile"))?;
    let mut native = NativeExecution {
        job: &job,
        cancel,
        failure: None,
    };
    let (regs, receipt) = eval_verified_mode(
        &plan,
        &base,
        l,
        estimate,
        &mut |s, k| {
            if cancel.load(Ordering::Acquire) {
                Err(Failure {
                    kind: "R_CANCELLED",
                    span: s,
                    kernels_started: k,
                })
            } else {
                Ok(())
            }
        },
        None,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        None,
        #[cfg(feature = "runtime-mixed-array-experimental")]
        None,
        Some(&mut native),
    )
    .map_err(|f| {
        native.failure.take().unwrap_or_else(|| {
            let stage = if f.kind == "R_CANCELLED" {
                "cancel"
            } else {
                "execute"
            };
            from_failure(f, stage)
        })
    })?;
    let k = receipt.kernels;
    let refusal = || diag("R5_RESPONSE_RESOURCE", "serialize", k);
    cancel_check(cancel, k)?;
    let mut out = public_api::BoundedJson::new(bound as usize, k).map_err(|_| refusal())?;
    let writer = |_: std::fmt::Error| refusal();
    write!(&mut out,r#"{{"schema":3,"status":"computed","scope":"typed-calc-v1","profile":"ordinary-f64-v1","plan":"native-dense-v1","layout":"column-major","source_sha256":""#).map_err(writer)?;
    for b in plan.source_digest {
        write!(&mut out, "{b:02x}").map_err(writer)?;
    }
    out.write_str(r#"","variables":{"#).map_err(writer)?;
    for (i, (name, r)) in names.iter().enumerate() {
        cancel_check(cancel, k)?;
        let h = NativeDenseHandleV1::from_value(&regs[*r])
            .map_err(|_| diag("R_NATIVE_RESOURCE", "serialize", k))?;
        let pin = h.pin(&job, cancel).map_err(|e| match e {
            NativeDenseErrorV1::Ledger(e) => ledger(e, "serialize", k),
            _ => diag("R_NATIVE_RESOURCE", "serialize", k),
        })?;
        if i > 0 {
            out.write_char(',').map_err(writer)?;
        }
        write!(&mut out,r#""{name}":{{"kind":"dense","dtype":"f64","shape":[{},{}],"encoding":"ieee754-binary64-hex-word","bits":["#,axes[0],axes[1]).map_err(writer)?;
        for (at, chunk) in pin.as_f64().chunks(256).enumerate() {
            job.debit_work(chunk.len() as u128, cancel)
                .map_err(|e| ledger(e, "serialize", k))?;
            for (off, v) in chunk.iter().enumerate() {
                if at != 0 || off != 0 {
                    out.write_char(',').map_err(writer)?;
                }
                write!(&mut out, "\"{:016x}\"", v.to_bits()).map_err(writer)?;
            }
        }
        out.write_str("]}").map_err(writer)?;
    }
    cancel_check(cancel, k)?;
    let actual = context.snapshot().map_err(|e| ledger(e, "serialize", k))?;
    write!(&mut out,r#"}},"receipt":{{"kernels_started":{},"scale_calls":{},"accepted_allocations":{},"resident_peak_bytes":{},"work_spent":{},"payload_spent":{},"response_bound_bytes":{},"metadata_bytes":{}}}}}"#,k,scales,actual.accepted_allocations,actual.peak_resident_bytes,actual.work_spent,actual.payload_spent,bound,actual.metadata_bytes).map_err(writer)?;
    cancel_check(cancel, k)?;
    Ok(out.text)
}
