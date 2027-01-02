//! One real context and one typed binding map across native REPL requests.
//! Numeric operations, carrier import, selected read and atomic export reuse
//! the primary calc path. Only successful requests publish staged bindings.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::ledger_v1::{
    ResourceContextSnapshotV1, ResourceContextV1, ResourceLedgerHealthV1,
};
use crate::runtime_foundation::TypedReplReply;
use std::collections::BTreeSet;
const RESPONSE_MIN: usize = 2048;
const RESPONSE_MAX: usize = 2 * 1024 * 1024;
const SOURCE_MAX: usize = 128 * 1024;
const OWNER_MAX: u32 = 4224;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SessionEvent {
    StartupBeforeImport,
    StartupAfterImport,
    BeforeRequestJob,
    AfterRequestJob,
    AfterNumericStage,
    BeforeRecord,
    AfterRecord,
    BeforeStateSwap,
    AfterStateSwap,
    BeforeReadChunk { word: u64, words: usize },
    AfterReadChunk { word: u64, words: usize },
}
#[cfg(test)]
type Probe = Box<dyn FnMut(SessionEvent, &ResourceContextV1, &AtomicBool)>;
#[cfg(test)]
thread_local! {static PROBE:std::cell::RefCell<Option<Probe>>=std::cell::RefCell::new(None);}
#[cfg(test)]
pub(super) fn set_probe(p: Option<Probe>) {
    PROBE.with(|slot| *slot.borrow_mut() = p);
}
#[inline]
fn observe(event: SessionEvent, context: &ResourceContextV1, cancel: &AtomicBool) {
    #[cfg(test)]
    PROBE.with(|slot| {
        if let Some(p) = slot.borrow_mut().as_mut() {
            p(event, context, cancel)
        }
    });
    #[cfg(not(test))]
    let _ = (event, context, cancel);
}
fn overflow() -> CalcDiagnostic {
    diag("R_NATIVE_RESOURCE", "admission", 0)
}
fn add(a: u128, b: u128) -> O<u128> {
    a.checked_add(b).ok_or_else(overflow)
}
fn usage() -> CalcDiagnostic {
    diag("R_CLI_USAGE", "cli", 0)
}
fn command_error() -> CalcDiagnostic {
    diag("R_REPL_COMMAND", "repl", 0)
}
fn result_name() -> CalcDiagnostic {
    diag("R5_RESULT_NAME", "serialize", 0)
}
fn response_error(stage: &'static str, k: usize) -> CalcDiagnostic {
    diag("R5_RESPONSE_RESOURCE", stage, k)
}
#[derive(Clone, Copy, Default)]
struct Need {
    resident: u128,
    work: u128,
    payload: u128,
    disk: u128,
    owners: u128,
}
impl Need {
    fn ingress(n: u128, owners: usize) -> O<Self> {
        Ok(Self {
            resident: n.checked_mul(8).ok_or_else(overflow)?,
            work: n.checked_mul(3).ok_or_else(overflow)?,
            payload: n.checked_mul(8).ok_or_else(overflow)?,
            owners: owners as u128,
            ..Default::default()
        })
    }
    fn admit(
        self,
        limits: ResourceLimitsV1,
        slots: u32,
        old: Option<&ResourceContextSnapshotV1>,
    ) -> O<()> {
        let (resident, work, payload, disk, owners) = if let Some(s) = old {
            (
                add(s.committed_bytes as u128, s.pending_bytes as u128)?,
                s.work_spent,
                s.payload_spent as u128,
                s.disk_reserved as u128,
                add(s.live_owners as u128, s.retired_owners as u128)?,
            )
        } else {
            (0, 0, 0, 0, 0)
        };
        for (a, b, cap, code) in [
            (
                resident,
                self.resident,
                limits.resident_bytes as u128,
                "R_NATIVE_RESIDENT_LIMIT",
            ),
            (work, self.work, limits.work_credits, "R_NATIVE_WORK_LIMIT"),
            (
                payload,
                self.payload,
                limits.payload_bytes as u128,
                "R_NATIVE_PAYLOAD_LIMIT",
            ),
            (
                disk,
                self.disk,
                limits.disk_bytes as u128,
                "R_NATIVE_DISK_LIMIT",
            ),
            (owners, self.owners, slots as u128, "R_NATIVE_OWNER_LIMIT"),
        ] {
            if add(a, b)? > cap {
                return Err(diag(code, "admission", 0));
            }
        }
        Ok(())
    }
}
/// An owned tracked native session; no raw resource handles escape.
pub struct NativeReplSession {
    session: Session,
    context: ResourceContextV1,
    limits: ResourceLimitsV1,
    owner_slots: u32,
    metadata_limit_bytes: u64,
    response_limit_bytes: usize,
    gemm_profile: GemmExecutionProfileV2,
    gemm_committed: u128,
}
#[derive(Clone, Copy, Default)]
struct Counts {
    allocations: u64,
    work: u128,
    payload: u64,
}
impl From<&ResourceContextSnapshotV1> for Counts {
    fn from(s: &ResourceContextSnapshotV1) -> Self {
        Self {
            allocations: s.accepted_allocations,
            work: s.work_spent,
            payload: s.payload_spent,
        }
    }
}
#[derive(Clone, Copy, Default)]
struct LineReceipt {
    before: Counts,
    kernels: usize,
    ops: NativeOperationQuote,
    input_owners: usize,
    control: Option<native_program::ControlReceipt>,
    program_metadata: u64,
}
impl LineReceipt {
    fn new(before: &ResourceContextSnapshotV1, input_owners: usize) -> Self {
        Self {
            before: before.into(),
            input_owners,
            ..Default::default()
        }
    }
}
fn begin(
    bound: usize,
    k: usize,
    digest: [u8; 32],
    structured: bool,
    profile: GemmExecutionProfileV2,
    committed: u128,
) -> O<public_api::BoundedJson> {
    let writer = |_: std::fmt::Error| response_error("serialize", k);
    let mut out =
        public_api::BoundedJson::new(bound, k).map_err(|_| response_error("serialize", k))?;
    let plan = if structured {
        "native-control-v1"
    } else {
        "native-repl-v1"
    };
    write_header(&mut out, profile, committed, plan).map_err(writer)?;
    for b in digest {
        write!(&mut out, "{b:02x}").map_err(writer)?;
    }
    out.write_str(r#"","variables":{"#).map_err(writer)?;
    Ok(out)
}
fn finish_receipt(
    out: &mut public_api::BoundedJson,
    bound: usize,
    r: LineReceipt,
    s: &ResourceContextSnapshotV1,
) -> O<()> {
    let writer = |_: std::fmt::Error| response_error("serialize", r.kernels);
    let invalid = || diag("R_NATIVE_RESOURCE", "serialize", r.kernels);
    let allocations = s
        .accepted_allocations
        .checked_sub(r.before.allocations)
        .ok_or_else(invalid)?;
    let work = s
        .work_spent
        .checked_sub(r.before.work)
        .ok_or_else(invalid)?;
    let payload = s
        .payload_spent
        .checked_sub(r.before.payload)
        .ok_or_else(invalid)?;
    write!(out,r#"}},"receipt":{{"kernels_started":{},"scale_calls":{},"gemm_calls":{},"view_calls":{},"materialize_calls":{},"input_owners":{},"accepted_allocations":{},"operation_accepted_allocations":{},"resident_peak_bytes":{},"committed_bytes_precommit":{},"live_owners_precommit":{},"work_spent":{},"payload_spent":{},"operation_work_spent":{},"operation_payload_spent":{},"metadata_bytes":{},"response_bound_bytes":{}"#,r.kernels,r.ops.scale_calls,r.ops.gemm_calls,r.ops.view_calls,r.ops.materialize_calls,r.input_owners,s.accepted_allocations,allocations,s.peak_resident_bytes,s.committed_bytes,s.live_owners,s.work_spent,s.payload_spent,work,payload,s.metadata_bytes,bound).map_err(writer)?;
    write!(
        out,
        r#","program_metadata_bytes":{},"effective_metadata_bytes":{}"#,
        r.program_metadata,
        s.metadata_bytes
            .checked_add(r.program_metadata)
            .ok_or_else(invalid)?
    )
    .map_err(writer)?;
    write!(
        out,
        r#","dynamic_index_calls":{},"dynamic_selector_reads":{}"#,
        r.ops.dynamic_index_calls, r.ops.dynamic_selector_reads
    )
    .map_err(writer)?;
    native_program::write_control(out, r.control).map_err(writer)
}
fn descriptor(out: &mut public_api::BoundedJson, name: &str, value: &Value, k: usize) -> O<()> {
    let writer = |_: std::fmt::Error| response_error("serialize", k);
    let a = native_layout::actual(value, ROOT).map_err(|f| from_failure(f, "serialize"))?;
    let d = NativeArrayHandleV1::from_value(value)
        .map_err(|_| diag("R_NATIVE_RESOURCE", "serialize", k))?
        .descriptor();
    let kind = if matches!(value, Value::DenseView(_)) {
        "dense-view"
    } else {
        "dense"
    };
    write!(out, r#""{name}":{{"kind":"{kind}","dtype":"f64","shape":"#).map_err(writer)?;
    write_shape(out, value.shape()).map_err(writer)?;
    write!(out,r#","encoding":"native-array-descriptor-v1","logical_elements":{},"backing_elements":{},"backing_bytes":{},"offset":{},"strides":["#,d.logical_elements,a.layout.expect("dense session").backing_len,d.backing_bytes,d.offset).map_err(writer)?;
    for (i, n) in d.strides[..usize::from(d.rank)].iter().enumerate() {
        if i > 0 {
            out.write_char(',').map_err(writer)?;
        }
        write!(out, "{n}").map_err(writer)?;
    }
    write!(
        out,
        r#"],"canonical_owner":{},"owner":{{"slot":{},"generation":{}}}}}"#,
        native_layout::canonical(a.layout.expect("dense session")),
        d.owner.slot,
        d.owner.generation
    )
    .map_err(writer)
}
fn canonical(value: &Value) -> O<()> {
    let a = native_layout::actual(value, ROOT).map_err(|f| from_failure(f, "repl"))?;
    native_layout::require_canonical(a.layout.expect("dense session"), ROOT)
        .map_err(|f| from_failure(f, "repl"))
}
fn source_digest(source: &str) -> [u8; 32] {
    crate::content_digest::sha256_direct(source.as_bytes())
}
fn descriptor_bound<'a>(
    names: impl Iterator<Item = &'a str>,
    limit: usize,
    stage: &'static str,
) -> O<usize> {
    let mut n = RESPONSE_MIN;
    for name in names {
        n = n
            .checked_add(1024 + name.len())
            .ok_or_else(|| response_error(stage, 0))?;
    }
    if n > limit {
        return Err(response_error(stage, 0));
    }
    Ok(n)
}
fn path_control(cmd: &str, format_needed: bool) -> O<(&str, Option<NativeOutputFormatV1>, &Path)> {
    let split = [' ', '\t'];
    let (name, rest) = cmd
        .trim_start_matches(split)
        .split_once(split)
        .ok_or_else(command_error)?;
    if !crate::identifier(name) {
        return Err(command_error());
    }
    let (format, path) = if format_needed {
        let (fmt, path) = rest
            .trim_start_matches(split)
            .split_once(split)
            .ok_or_else(command_error)?;
        (
            Some(match fmt {
                "nvdense1" => NativeOutputFormatV1::NvDense1,
                "nvarray1" => NativeOutputFormatV1::NvArray1,
                _ => return Err(command_error()),
            }),
            path,
        )
    } else {
        (None, rest)
    };
    if path.is_empty()
        || path.bytes().all(|b| b == b' ' || b == b'\t')
        || path.bytes().any(|b| matches!(b, 0 | b'\r' | b'\n'))
    {
        return Err(command_error());
    }
    Ok((name, format, Path::new(path)))
}
impl NativeReplSession {
    /// A single explicit context, with finite lifetime budgets and actual
    /// opaque tracked owners. Startup validates all inputs before publication.
    pub fn new(
        limits: ResourceLimitsV1,
        owner_slots: u32,
        metadata_limit_bytes: u64,
        response_limit_bytes: usize,
        inputs: &[(&str, &Path)],
        cancel: &AtomicBool,
    ) -> O<Self> {
        Self::new_profiled(
            limits,
            owner_slots,
            metadata_limit_bytes,
            response_limit_bytes,
            inputs,
            GemmExecutionProfileV2::OrdinaryF64V1,
            cancel,
        )
    }
    pub fn new_profiled(
        limits: ResourceLimitsV1,
        owner_slots: u32,
        metadata_limit_bytes: u64,
        response_limit_bytes: usize,
        inputs: &[(&str, &Path)],
        profile: GemmExecutionProfileV2,
        cancel: &AtomicBool,
    ) -> O<Self> {
        crate::runtime_experimental::validate_gemm_profile(profile)?;
        let audit = GemmAudit::new(profile);
        Self::new_inner(
            limits,
            owner_slots,
            metadata_limit_bytes,
            response_limit_bytes,
            inputs,
            profile,
            cancel,
        )
        .map_err(|d| audit.diagnostic(d, 0))
    }
    fn new_inner(
        limits: ResourceLimitsV1,
        owner_slots: u32,
        metadata_limit_bytes: u64,
        response_limit_bytes: usize,
        inputs: &[(&str, &Path)],
        gemm_profile: GemmExecutionProfileV2,
        cancel: &AtomicBool,
    ) -> O<Self> {
        cancel_check(cancel, 0)?;
        if limits.workers != 1
            || !(1..=OWNER_MAX).contains(&owner_slots)
            || !(RESPONSE_MIN..=RESPONSE_MAX).contains(&response_limit_bytes)
            || inputs.iter().any(|(_, p)| p.as_os_str().is_empty())
        {
            return Err(usage());
        }
        let sorted = checked_input_names(inputs)?;
        let slots = LedgerSlotsV1 {
            jobs: 1,
            owners: owner_slots,
            reservations: 1,
            pins: 3,
            metadata_bytes: metadata_limit_bytes,
        };
        let request = ResourceRequestV1::ExplicitV1(limits);
        quote_native_program_context_v1(request, slots).map_err(|e| ledger(e, "admission", 0))?;
        let OpenedInputs {
            files,
            signature,
            source_slots,
        } = open_inputs(sorted, cancel)?;
        if files
            .iter()
            .any(|(f, _)| matches!(f.format, carrier::NativeInputFormat::Csc { .. }))
        {
            return Err(diag("R_NATIVE_CSC_SCOPE", "compile", 0));
        }
        if files.iter().any(|(f, _)| {
            f.format == carrier::NativeInputFormat::Dense(NativeOutputFormatV1::NvCompl1)
        }) {
            return Err(diag("R_NATIVE_COMPLEX_SCOPE", "compile", 0));
        }
        let words = files
            .iter()
            .try_fold(0u128, |acc, (f, _)| add(acc, f.shape.logical() as u128))?;
        Need::ingress(words, files.len())?.admit(limits, owner_slots, None)?;
        let context = create_native_program_context_v1(request, slots, cancel)
            .map_err(|e| ledger(e, "admission", 0))?;
        let session = if files.is_empty() {
            Session::default()
        } else {
            observe(SessionEvent::BeforeRequestJob, &context, cancel);
            let job = context
                .open_job(limits, cancel)
                .map_err(|e| ledger(e, "admission", 0))?;
            observe(SessionEvent::AfterRequestJob, &context, cancel);
            observe(SessionEvent::StartupBeforeImport, &context, cancel);
            let stage = build_inputs(
                files,
                signature.into_iter().map(|(n, _)| n),
                source_slots,
                &job,
                cancel,
            )?;
            observe(SessionEvent::StartupAfterImport, &context, cancel);
            cancel_check(cancel, 0)?;
            stage
        };
        cancel_check(cancel, 0)?;
        Ok(Self {
            session,
            context,
            limits,
            owner_slots,
            metadata_limit_bytes,
            response_limit_bytes,
            gemm_profile,
            gemm_committed: 0,
        })
    }
    fn snapshot(&self, stage: &'static str, k: usize) -> O<ResourceContextSnapshotV1> {
        let s = self.context.snapshot().map_err(|e| ledger(e, stage, k))?;
        if s.health != ResourceLedgerHealthV1::Ready {
            return Err(diag("R_NATIVE_RESOURCE", stage, k));
        }
        Ok(s)
    }
    fn before(&self) -> O<ResourceContextSnapshotV1> {
        let s = self.snapshot("admission", 0)?;
        if s.active_jobs != 0
            || s.live_reservations != 0
            || s.live_pin_slots != 0
            || s.pending_bytes != 0
            || s.disk_reserved != 0
        {
            return Err(overflow());
        }
        Ok(s)
    }
    fn job(&self, cancel: &AtomicBool) -> O<JobBudgetV1> {
        observe(SessionEvent::BeforeRequestJob, &self.context, cancel);
        let j = self
            .context
            .open_job(self.limits, cancel)
            .map_err(|e| ledger(e, "admission", 0))?;
        observe(SessionEvent::AfterRequestJob, &self.context, cancel);
        cancel_check(cancel, 0)?;
        Ok(j)
    }
    fn admit(&self, need: Need, before: &ResourceContextSnapshotV1) -> O<()> {
        need.admit(self.limits, self.owner_slots, Some(before))
    }
    fn obs(&self, event: SessionEvent, cancel: &AtomicBool) {
        observe(event, &self.context, cancel)
    }
    fn selected(&self, name: &str) -> O<&Arc<Value>> {
        self.session.bindings.get(name).ok_or_else(result_name)
    }
    fn descriptor_record<'a>(
        &self,
        bindings: impl Iterator<Item = (&'a str, &'a Arc<Value>)>,
        digest: [u8; 32],
        bound: usize,
        r: LineReceipt,
        committed: u128,
        cancel: &AtomicBool,
    ) -> O<String> {
        let bound = bound
            .checked_add(fast_extra(self.gemm_profile))
            .filter(|n| *n <= self.response_limit_bytes)
            .ok_or_else(|| response_error("serialize", r.kernels))?;
        self.obs(SessionEvent::BeforeRecord, cancel);
        cancel_check(cancel, r.kernels)?;
        let mut out = begin(
            bound,
            r.kernels,
            digest,
            r.control.is_some(),
            self.gemm_profile,
            committed,
        )?;
        let writer = |_: std::fmt::Error| response_error("serialize", r.kernels);
        for (i, (name, value)) in bindings.enumerate() {
            if i != 0 {
                out.write_char(',').map_err(writer)?;
            }
            descriptor(&mut out, name, value, r.kernels)?;
        }
        let actual = self.snapshot("serialize", r.kernels)?;
        finish_receipt(&mut out, bound, r, &actual)?;
        out.write_str("}}").map_err(writer)?;
        self.obs(SessionEvent::AfterRecord, cancel);
        cancel_check(cancel, r.kernels)?;
        Ok(out.text)
    }
    fn publish(
        &mut self,
        stage: Session,
        record: String,
        k: usize,
        committed: u128,
        cancel: &AtomicBool,
    ) -> O<TypedReplReply> {
        self.obs(SessionEvent::BeforeStateSwap, cancel);
        cancel_check(cancel, k)?;
        self.session = stage;
        self.gemm_committed = committed;
        self.obs(SessionEvent::AfterStateSwap, cancel);
        Ok(TypedReplReply::Record(record))
    }
    fn program(
        &mut self,
        source: &str,
        cancel: &AtomicBool,
        audit: &mut GemmAudit,
    ) -> O<TypedReplReply> {
        let l = native_limits();
        // Preflight-only actual snapshot and signature/owner tables end before
        // opening the numeric job. Retain only the narrow paid-counter receipt.
        let (program, bound, r) = {
            let before = self.before()?;
            let mut sig = Vec::with_capacity(self.session.bindings.len());
            let mut owners = BTreeMap::new();
            let mut seeds = BTreeMap::new();
            for (n, v) in &self.session.bindings {
                sig.push((
                    n.clone(),
                    native_layout::actual(v, ROOT).map_err(|f| from_failure(f, "compile"))?,
                ));
                let d = NativeArrayHandleV1::from_value(v)
                    .map_err(|_| overflow())?
                    .descriptor();
                let next = owners.len();
                let class = *owners
                    .entry((d.owner.slot, d.owner.generation))
                    .or_insert(next);
                seeds.insert(
                    n.clone(),
                    native_program::OwnerSeed {
                        class,
                        bytes: d.backing_bytes,
                    },
                );
            }
            let input_owners = owners.len();
            drop(owners);
            let program = native_program::NativeProgram::compile_profiled(
                source,
                sig,
                l,
                NativeBindingPolicy::SessionMutable,
                &seeds,
                before.retired_owners as u128,
                self.metadata_limit_bytes
                    .checked_sub(before.metadata_bytes)
                    .ok_or_else(|| diag("R_NATIVE_METADATA_LIMIT", "admission", 0))?,
                self.gemm_profile,
            )?;
            program.verify_witness()?;
            let last = program.last();
            let bound =
                descriptor_bound(std::iter::once(last), self.response_limit_bytes, "compile")?
                    .checked_add(if program.structured { 1024 } else { 0 })
                    .filter(|n| *n <= self.response_limit_bytes)
                    .ok_or_else(|| response_error("compile", 0))?;
            // Absolute retained+prospective owner bound; Need::admit adds the
            // current snapshot once, so convert to the incremental requirement.
            let base_bytes = add(before.committed_bytes as u128, before.pending_bytes as u128)?;
            let base_owners = add(before.live_owners as u128, before.retired_owners as u128)?;
            let need = Need {
                resident: program
                    .quote
                    .resident
                    .checked_sub(base_bytes)
                    .ok_or_else(overflow)?,
                owners: program
                    .quote
                    .owners
                    .checked_sub(base_owners)
                    .ok_or_else(overflow)?,
                work: program.quote.work,
                ..Default::default()
            };
            if bound
                .checked_add(fast_extra(self.gemm_profile))
                .is_none_or(|n| n > self.response_limit_bytes)
            {
                return Err(response_error("compile", 0));
            }
            self.admit(need, &before)?;
            let r = (Counts::from(&before), input_owners);
            (program, bound, r)
        };
        let job = self.job(cancel)?;
        let executed = program.execute_profiled(
            &self.session,
            l,
            &self.context,
            &job,
            cancel,
            program.quote.work,
            audit,
        )?;
        let last = program.last();
        let (stage, k, ops, control) = (
            executed.stage,
            executed.kernels,
            executed.ops,
            executed.control,
        );
        self.obs(SessionEvent::AfterNumericStage, cancel);
        cancel_check(cancel, k)?;
        let committed = self
            .gemm_committed
            .checked_add(audit.completed)
            .ok_or_else(overflow)?;
        let record = self.descriptor_record(
            std::iter::once((last, &stage.bindings[last])),
            program.digest,
            bound,
            LineReceipt {
                before: r.0,
                input_owners: r.1,
                kernels: k,
                ops,
                control,
                program_metadata: program.metadata,
            },
            committed,
            cancel,
        )?;
        drop(job);
        self.publish(stage, record, k, committed, cancel)
    }
    fn load(
        &mut self,
        name: &str,
        path: &Path,
        digest: [u8; 32],
        cancel: &AtomicBool,
    ) -> O<TypedReplReply> {
        if self.session.bindings.len() >= 128 && !self.session.bindings.contains_key(name) {
            return Err(diag("R_BINDINGS", "repl", 0));
        }
        let before = self.before()?;
        let file = carrier::open(path, cancel)?;
        if matches!(file.format, carrier::NativeInputFormat::Csc { .. }) {
            return Err(diag("R_NATIVE_CSC_SCOPE", "compile", 0));
        }
        if file.format == carrier::NativeInputFormat::Dense(NativeOutputFormatV1::NvCompl1) {
            return Err(diag("R_NATIVE_COMPLEX_SCOPE", "compile", 0));
        }
        let bound = descriptor_bound(
            std::iter::once(name),
            self.response_limit_bytes,
            "serialize",
        )?;
        if bound
            .checked_add(fast_extra(self.gemm_profile))
            .is_none_or(|n| n > self.response_limit_bytes)
        {
            return Err(response_error("serialize", 0));
        }
        self.admit(Need::ingress(file.shape.logical() as u128, 1)?, &before)?;
        let job = self.job(cancel)?;
        let value = import_opened(file, 0, &job, cancel)?;
        let mut stage = Session {
            bindings: self.session.bindings.clone(),
        };
        stage.bindings.insert(name.to_owned(), value);
        self.obs(SessionEvent::AfterNumericStage, cancel);
        cancel_check(cancel, 0)?;
        let record = self.descriptor_record(
            std::iter::once((name, &stage.bindings[name])),
            digest,
            bound,
            LineReceipt::new(&before, 1),
            self.gemm_committed,
            cancel,
        )?;
        drop(job);
        self.publish(stage, record, 0, self.gemm_committed, cancel)
    }
    fn get(&self, name: &str, digest: [u8; 32], cancel: &AtomicBool) -> O<String> {
        let value = self.selected(name)?;
        let layout = native_layout::actual(value, ROOT)
            .map_err(|f| from_failure(f, "repl"))?
            .layout
            .expect("dense session");
        let n = value.shape().logical() as u128;
        let bound =
            2048u128 + 384 + name.len() as u128 + 19 * n + fast_extra(self.gemm_profile) as u128;
        if bound > self.response_limit_bytes as u128 {
            return Err(response_error("serialize", 0));
        }
        let bound = bound as usize;
        let before = self.before()?;
        self.admit(
            Need {
                work: presentation_work(layout),
                ..Default::default()
            },
            &before,
        )?;
        let job = self.job(cancel)?;
        self.obs(SessionEvent::BeforeRecord, cancel);
        cancel_check(cancel, 0)?;
        let mut out = begin(
            bound,
            0,
            digest,
            false,
            self.gemm_profile,
            self.gemm_committed,
        )?;
        write_selected_logical(
            &mut out,
            name,
            value,
            &job,
            0,
            cancel,
            |after, word, words| {
                self.obs(
                    if after {
                        SessionEvent::AfterReadChunk { word, words }
                    } else {
                        SessionEvent::BeforeReadChunk { word, words }
                    },
                    cancel,
                )
            },
        )?;
        let actual = self.snapshot("serialize", 0)?;
        finish_receipt(&mut out, bound, LineReceipt::new(&before, 1), &actual)?;
        out.write_str("}}")
            .map_err(|_| response_error("serialize", 0))?;
        self.obs(SessionEvent::AfterRecord, cancel);
        cancel_check(cancel, 0)?;
        Ok(out.text)
    }
    fn save(
        &self,
        name: &str,
        format: NativeOutputFormatV1,
        path: &Path,
        digest: [u8; 32],
        cancel: &AtomicBool,
    ) -> O<String> {
        let value = self.selected(name)?;
        canonical(value)?;
        let bytes = stream_output::preflight(path, value.shape(), format, cancel)?;
        let before = self.before()?;
        let h = format
            .header(value.shape())
            .ok_or_else(|| diag("R_NATIVE_OUTPUT_FORMAT", "admission", 0))?
            .words();
        self.admit(
            Need {
                work: 3 * value.shape().logical() as u128 + h as u128,
                payload: bytes as u128,
                disk: bytes as u128,
                ..Default::default()
            },
            &before,
        )?;
        let r = LineReceipt::new(&before, 1);
        let job = self.job(cancel)?;
        stream_output::complete_with_records(
            value,
            path,
            bytes,
            format,
            &self.context,
            &job,
            0,
            cancel,
            |bytes, hash, actual| {
                self.obs(SessionEvent::BeforeRecord, cancel);
                cancel_check(cancel, 0)?;
                let bound = RESPONSE_MIN + fast_extra(self.gemm_profile);
                if bound > self.response_limit_bytes {
                    return Err(response_error("serialize", 0));
                }
                let writer = |_: std::fmt::Error| response_error("serialize", 0);
                let mut out = begin(
                    bound,
                    0,
                    digest,
                    false,
                    self.gemm_profile,
                    self.gemm_committed,
                )?;
                write!(
                    &mut out,
                    r#""{name}":{{"kind":"dense","dtype":"f64","shape":"#
                )
                .map_err(writer)?;
                write_shape(&mut out, value.shape()).map_err(writer)?;
                write!(
                    &mut out,
                    r#","encoding":"{}","bytes":{bytes},"sha256":""#,
                    format.encoding()
                )
                .map_err(writer)?;
                for b in hash {
                    write!(&mut out, "{b:02x}").map_err(writer)?;
                }
                out.write_str("\"}").map_err(writer)?;
                finish_receipt(&mut out, bound, r, actual)?;
                write!(&mut out,r#","output_bytes":{bytes},"disk_reserved_bytes":{},"temporary_cleanup_pending":"#,actual.disk_reserved).map_err(writer)?;
                let mut pending = public_api::BoundedJson::new(bound, 0)
                    .map_err(|_| response_error("serialize", 0))?;
                pending.write_str(&out.text).map_err(writer)?;
                pending.write_str("true}}").map_err(writer)?;
                out.write_str("false}}").map_err(writer)?;
                self.obs(SessionEvent::AfterRecord, cancel);
                cancel_check(cancel, 0)?;
                Ok((out.text, pending.text))
            },
        )
    }
    fn budget(&self, digest: [u8; 32], cancel: &AtomicBool) -> O<String> {
        self.obs(SessionEvent::BeforeRecord, cancel);
        cancel_check(cancel, 0)?;
        let s = self
            .context
            .snapshot()
            .map_err(|e| ledger(e, "serialize", 0))?;
        let bound = RESPONSE_MIN + fast_extra(self.gemm_profile);
        if bound > self.response_limit_bytes {
            return Err(response_error("serialize", 0));
        }
        let writer = |_: std::fmt::Error| response_error("serialize", 0);
        let mut out = begin(
            bound,
            0,
            digest,
            false,
            self.gemm_profile,
            self.gemm_committed,
        )?;
        finish_receipt(&mut out, bound, LineReceipt::new(&s, 0), &s)?;
        let health = match s.health {
            ResourceLedgerHealthV1::Ready => "ready",
            ResourceLedgerHealthV1::LeakedGuard => "leaked-guard",
            ResourceLedgerHealthV1::InvariantUnavailable => "invariant-unavailable",
        };
        write!(&mut out,r#"}},"budget":{{"resident_limit_bytes":{},"work_limit_credits":{},"payload_limit_bytes":{},"disk_limit_bytes":{},"owner_slots":{},"metadata_limit_bytes":{},"response_limit_bytes":{},"committed_bytes":{},"pending_bytes":{},"peak_resident_bytes":{},"work_spent":{},"payload_spent":{},"disk_reserved":{},"metadata_bytes":{},"workers_held":{},"active_jobs":{},"live_owners":{},"retired_owners":{},"live_reservations":{},"live_pin_slots":{},"allocator_attempts":{},"allocator_returns":{},"accepted_allocations":{},"health":"{health}"}}}}"#,self.limits.resident_bytes,self.limits.work_credits,self.limits.payload_bytes,self.limits.disk_bytes,self.owner_slots,self.metadata_limit_bytes,self.response_limit_bytes,s.committed_bytes,s.pending_bytes,s.peak_resident_bytes,s.work_spent,s.payload_spent,s.disk_reserved,s.metadata_bytes,s.workers_held,s.active_jobs,s.live_owners,s.retired_owners,s.live_reservations,s.live_pin_slots,s.allocator_attempts,s.allocator_returns,s.accepted_allocations).map_err(writer)?;
        self.obs(SessionEvent::AfterRecord, cancel);
        cancel_check(cancel, 0)?;
        Ok(out.text)
    }
    /// A framed request with atomic state publication. Errors are recoverable
    /// and paid work/payload remain charged to the same context.
    pub fn submit(&mut self, source: &str, cancel: &AtomicBool) -> O<TypedReplReply> {
        let prior = self.gemm_committed;
        let mut audit = GemmAudit::new(self.gemm_profile);
        self.submit_inner(source, cancel, &mut audit)
            .map_err(|d| audit.diagnostic(d, prior))
    }
    /// Frame-level failure before submit uses the committed session counter.
    pub fn decorate_frame_error(&self, d: CalcDiagnostic) -> CalcDiagnostic {
        d.with_gemm_request(self.gemm_profile, self.gemm_committed)
    }
    fn submit_inner(
        &mut self,
        source: &str,
        cancel: &AtomicBool,
        audit: &mut GemmAudit,
    ) -> O<TypedReplReply> {
        cancel_check(cancel, 0)?;
        if source.len() > SOURCE_MAX {
            return Err(diag("R_SOURCE", "compile", 0));
        }
        let trimmed = source.trim_ascii();
        if trimmed.is_empty() {
            return Ok(TypedReplReply::Ignore);
        }
        let head = source.trim_start_matches([' ', '\t']);
        let digest = source_digest(source);
        if let Some((cmd, rest)) = head.split_once([' ', '\t']) {
            if cmd == ":load" {
                let (name, _, path) = path_control(rest, false)?;
                return self.load(name, path, digest, cancel);
            }
            if cmd == ":save" {
                let (name, format, path) = path_control(rest, true)?;
                return self
                    .save(name, format.expect("command"), path, digest, cancel)
                    .map(TypedReplReply::Record);
            }
        }
        if !trimmed.starts_with(':') {
            if !source.is_ascii() {
                return Err(diag("R_SOURCE", "compile", 0));
            }
            return self.program(source, cancel, audit);
        }
        if !source.is_ascii() {
            return Err(command_error());
        }
        let mut words = trimmed.split_ascii_whitespace();
        let command = words.next();
        let name = words.next();
        let extra = words.next();
        let record = match (command, name, extra) {
            (Some(":quit"), None, None) => return Ok(TypedReplReply::Quit),
            (Some(":vars"), None, None) => {
                let before = self.before()?;
                let b = descriptor_bound(
                    self.session.bindings.keys().map(String::as_str),
                    self.response_limit_bytes,
                    "serialize",
                )?;
                self.descriptor_record(
                    self.session.bindings.iter().map(|(n, v)| (n.as_str(), v)),
                    digest,
                    b,
                    LineReceipt::new(&before, 0),
                    self.gemm_committed,
                    cancel,
                )?
            }
            (Some(":describe"), Some(n), None) if crate::identifier(n) => {
                let value = self.selected(n)?;
                let before = self.before()?;
                let b =
                    descriptor_bound(std::iter::once(n), self.response_limit_bytes, "serialize")?;
                self.descriptor_record(
                    std::iter::once((n, value)),
                    digest,
                    b,
                    LineReceipt::new(&before, 0),
                    self.gemm_committed,
                    cancel,
                )?
            }
            (Some(":get"), Some(n), None) if crate::identifier(n) => self.get(n, digest, cancel)?,
            (Some(":budget"), None, None) => self.budget(digest, cancel)?,
            (Some(":clear"), None, None) => {
                let before = self.before()?;
                let stage = Session::default();
                let record = self.descriptor_record(
                    std::iter::empty(),
                    digest,
                    RESPONSE_MIN,
                    LineReceipt::new(&before, 0),
                    self.gemm_committed,
                    cancel,
                )?;
                return self.publish(stage, record, 0, self.gemm_committed, cancel);
            }
            _ => return Err(command_error()),
        };
        Ok(TypedReplReply::Record(record))
    }
}

// Live fixed caller shells for distinct operation roles. Program contains
// the shared numeric VM/compiler role; export never has a Plan or VM frame.
// Caller input/path/parser tables remain explicitly bounded as in calc.
// The conservative existing calc caller role also counts several fresh-file
// shells absent in session execution. Keep it intact; add only concurrent
// session context/state + narrow preflight counters. Other shells live in
// preflight or post-VM stages and are checked independently, never overlap
// a materialization/GEMM backend call.
const SESSION_PROGRAM_ROLE: usize = super::native_program::NATIVE_PROGRAM_RUN_CALLER_ROLE
    + std::mem::size_of::<NativeReplSession>()
    + std::mem::size_of::<(Counts, usize)>();
const SESSION_PROGRAM_CONTROL_ROLE: usize = SESSION_PROGRAM_ROLE
    + std::mem::size_of::<ResourceContextSnapshotV1>()
    + std::mem::size_of::<Session>()
    + std::mem::size_of::<BTreeSet<(u32, u64)>>()
    + std::mem::size_of::<Vec<(String, NativeInputSpec)>>()
    + 2 * std::mem::size_of::<NativeInputSpec>()
    + 2 * std::mem::size_of::<native_layout::NativeLayout>()
    + std::mem::size_of::<Need>()
    + std::mem::size_of::<public_api::BoundedJson>();
const _: () =
    assert!(SESSION_PROGRAM_CONTROL_ROLE <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + super::native_program::NATIVE_PROGRAM_CALL_EXTRA_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + super::NATIVE_CONSTRUCTOR_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + host::native_array_v1::NATIVE_BINARY_HOST_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + host::native_array_v1::NATIVE_INDEX_HOST_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + host::native_array_v1::NATIVE_INDEX_ASSIGN_HOST_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + super::NATIVE_DYNAMIC_INDEX_EXEC_ROLE
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const SESSION_EXPORT_CALLER_ROLE: usize = std::mem::size_of::<NativeReplSession>()
    + std::mem::size_of::<ResourceContextSnapshotV1>()
    + std::mem::size_of::<LineReceipt>()
    + std::mem::size_of::<JobBudgetV1>()
    + std::mem::size_of::<Need>()
    + 2 * std::mem::size_of::<public_api::BoundedJson>()
    + 2 * std::mem::size_of::<CalcDiagnostic>()
    + std::mem::size_of::<[usize; 32]>();
const _: () = assert!(
    SESSION_PROGRAM_ROLE + host::native_array_v1::NATIVE_ARRAY_HOST_METADATA_ROLE_BYTES_V1
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + host::native_dense_v1::NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V1
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_PROGRAM_ROLE + host::native_dense_v1::NATIVE_DENSE_GEMM_METADATA_ROLE_BYTES_V2
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);
const _: () = assert!(
    SESSION_EXPORT_CALLER_ROLE + stream_output::EXPORT_ROLE_BYTES
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);

const _: () = assert!(
    super::native_program::NATIVE_PROGRAM_PRESENT_CALLER_ROLE
        + super::NATIVE_LOGICAL_PRESENT_EXTRA_ROLE
        + std::mem::size_of::<NativeReplSession>()
        + std::mem::size_of::<LineReceipt>()
        + std::mem::size_of::<ResourceContextSnapshotV1>()
        + std::mem::size_of::<public_api::BoundedJson>()
        <= NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3 as usize
);

#[cfg(test)]
mod tests {
    use super::*;
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            set_probe(None);
        }
    }
    fn reply(session: &mut NativeReplSession, src: &str, cancel: &AtomicBool) -> String {
        match session.submit(src, cancel).unwrap() {
            TypedReplReply::Record(x) => x,
            _ => panic!("record"),
        }
    }
    fn disk_file() -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "ruat-native-repl-e-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("a.nvdense");
        let mut bytes = b"NVDENSE1".to_vec();
        bytes.extend(1u64.to_le_bytes());
        bytes.extend(1u64.to_le_bytes());
        bytes.extend(2f64.to_le_bytes());
        std::fs::write(&path, bytes).unwrap();
        (dir, path)
    }
    #[test]
    fn native_repl_actual_owner_swap_and_cancel() {
        eprintln!(
            "native-session-role program={} export={} combined_export={}",
            SESSION_PROGRAM_ROLE,
            SESSION_EXPORT_CALLER_ROLE,
            SESSION_EXPORT_CALLER_ROLE + stream_output::EXPORT_ROLE_BYTES
        );
        let (dir, path) = disk_file();
        let cancel = AtomicBool::new(false);
        let mut s = NativeReplSession::new(
            ResourceLimitsV1 {
                resident_bytes: 24,
                work_credits: 100,
                payload_bytes: 8,
                disk_bytes: 0,
                workers: 1,
            },
            3,
            100000,
            2097152,
            &[("A", &path)],
            &cancel,
        )
        .unwrap();
        let old = s.session.bindings["A"].clone();
        let ledger_metadata = s.context.snapshot().unwrap().metadata_bytes;
        let text = reply(&mut s, "Y=scale_f64(A,2);Y=scale_f64(Y,3);", &cancel);
        // Source 34 bytes, 18 tokens, 2 assigns, one initial name.
        // Independent frozen source-derived logical allowance = 77,858.
        assert!(text.contains("\"program_metadata_bytes\":77858"));
        assert!(text.contains(&format!(
            "\"effective_metadata_bytes\":{}",
            ledger_metadata + 77_858
        )));
        assert!(text.contains("\"committed_bytes_precommit\":16"));
        assert!(text.contains("\"resident_peak_bytes\":24"));
        assert!(text.contains("\"work_spent\":11"));
        let prev = s.session.bindings["Y"].clone();
        set_probe(Some(Box::new(|event, _, cancel| {
            if event == SessionEvent::BeforeStateSwap {
                cancel.store(true, Ordering::Release);
            }
        })));
        let guard = Guard;
        assert_eq!(s.submit("Y=A;", &cancel).unwrap_err().code, "R_CANCELLED");
        assert!(Arc::ptr_eq(&prev, &s.session.bindings["Y"]));
        drop(guard);
        cancel.store(false, Ordering::Release);
        set_probe(Some(Box::new(|event, _, cancel| {
            if event == SessionEvent::AfterStateSwap {
                cancel.store(true, Ordering::Release);
            }
        })));
        let guard = Guard;
        reply(&mut s, "Y=A;", &cancel);
        assert!(Arc::ptr_eq(&old, &s.session.bindings["Y"]));
        assert!(cancel.load(Ordering::Acquire));
        drop(guard);
        drop(prev);
        drop(old);
        cancel.store(false, Ordering::Release);
        reply(&mut s, ":clear", &cancel);
        assert_eq!(s.context.snapshot().unwrap().live_owners, 0);
        assert_eq!(s.context.snapshot().unwrap().work_spent, 11);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn native_program_metadata_lease_exact_and_short_before_job() {
        let (dir, path) = disk_file();
        let cancel = AtomicBool::new(false);
        let limits = ResourceLimitsV1 {
            resident_bytes: 24,
            work_credits: 100,
            payload_bytes: 8,
            disk_bytes: 0,
            workers: 1,
        };
        let slots = LedgerSlotsV1 {
            jobs: 1,
            owners: 3,
            reservations: 1,
            pins: 3,
            metadata_bytes: u64::MAX,
        };
        let quote =
            quote_native_program_context_v1(ResourceRequestV1::ExplicitV1(limits), slots).unwrap();
        assert_eq!(quote.metadata.shell_bytes, 16_384);
        // Q for the exact source below was independently evaluated using
        // 34 original ASCII bytes, 18 lex tokens, A=2, V=3, R=2, K=1.
        let q = 77_858u64;
        let total = quote.metadata.metadata_bytes + q;
        let source = "Y=scale_f64(A,2);Y=scale_f64(Y,3);";
        let mut s = NativeReplSession::new(limits, 3, total - 1, 2097152, &[("A", &path)], &cancel)
            .unwrap();
        let before = s.context.snapshot().unwrap();
        set_probe(Some(Box::new(|event, _, _| {
            assert!(
                !matches!(
                    event,
                    SessionEvent::BeforeRequestJob | SessionEvent::AfterRequestJob
                ),
                "no job on refused metadata lease"
            );
        })));
        let guard = Guard;
        let e = s.submit(source, &cancel).unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.kernels_started),
            ("R_NATIVE_METADATA_LIMIT", "admission", 0)
        );
        assert_eq!(s.context.snapshot().unwrap(), before);
        assert_eq!(s.session.bindings.len(), 1);
        drop(guard);
        drop(s);
        let mut s =
            NativeReplSession::new(limits, 3, total, 2097152, &[("A", &path)], &cancel).unwrap();
        let text = reply(&mut s, source, &cancel);
        assert!(text.contains(&format!("\"program_metadata_bytes\":{q}")));
        assert!(text.contains(&format!("\"effective_metadata_bytes\":{total}")));
        assert_eq!(s.context.snapshot().unwrap().work_spent, 11);
        assert_eq!(s.context.snapshot().unwrap().active_jobs, 0);
        drop(s);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
#[path = "session_resource_r.rs"]
mod resource_r;

#[cfg(test)]
#[path = "control_resource_r.rs"]
mod control_resource_r;

#[cfg(test)]
#[path = "c2_resource_r.rs"]
mod c2_resource_r;
