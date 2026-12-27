//! Host-only bounded repeat over shared verified v7 numeric regions.
use super::super::native_branch::{RepeatRegion, repeat_region, repeat_transfer_caps};
use super::super::region_execution::{RegionRun, RegisterLifetime, execute_numeric_region};
use super::*;
use crate::runtime_foundation::control::RepeatRegions;
use std::fmt;
type RR<T> = Result<T, RepeatError>;
type Carry = BTreeMap<String, u64>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepeatError {
    pub code: &'static str,
    pub stage: &'static str,
    pub iteration: u64,
    pub kernels_started: usize,
    pub iterations_completed: u64,
    pub start: usize,
    pub end: usize,
}
impl fmt::Display for RepeatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} iteration {} completed {} ({} kernels)",
            self.code, self.stage, self.iteration, self.iterations_completed, self.kernels_started
        )
    }
}
impl std::error::Error for RepeatError {}
impl RepeatError {
    pub fn json(&self) -> String {
        format!(
            r#"{{"schema":1,"status":"error","scope":"typed-repeat-experimental","code":{},"stage":{},"iteration":{},"kernels_started":{},"iterations_completed":{},"start":{},"end":{}}}"#,
            crate::report::quote(self.code),
            crate::report::quote(self.stage),
            self.iteration,
            self.kernels_started,
            self.iterations_completed,
            self.start,
            self.end
        )
    }
}
fn reject(code: &'static str, s: Span) -> RepeatError {
    RepeatError {
        code,
        stage: "preflight",
        iteration: 0,
        kernels_started: 0,
        iterations_completed: 0,
        start: s.start,
        end: s.end,
    }
}
fn failed(f: Failure) -> RepeatError {
    RepeatError {
        kernels_started: f.kernels_started,
        ..reject(f.kind, f.span)
    }
}
fn host_error(e: HostError) -> RepeatError {
    RepeatError {
        kernels_started: e.kernels_started,
        ..reject(
            e.code,
            Span {
                start: e.start,
                end: e.end,
            },
        )
    }
}
fn tag(
    mut e: RepeatError,
    stage: &'static str,
    iteration: u64,
    k: usize,
    completed: u64,
) -> RepeatError {
    e.stage = stage;
    e.iteration = iteration;
    e.kernels_started += k;
    e.iterations_completed = completed;
    e
}
fn plus(a: u64, b: u64) -> RR<u64> {
    checked_add(a, b, ROOT).map_err(failed)
}
fn times(a: u64, b: u64) -> RR<u64> {
    checked_mul(a, b, ROOT).map_err(failed)
}
fn sum_binding(s: &Sig) -> RR<u64> {
    s.values()
        .try_fold(0, |a, &d| plus(a, binding_cost(d).map_err(host_error)?))
}
struct StaticQuote {
    pre: RepeatRegion,
    body: RepeatRegion,
    post: RepeatRegion,
    entry: Sig,
    final_sig: Sig,
    entry_caps: Carry,
    closed_caps: Carry,
}
fn quote_regions(r: &RepeatRegions, g: &BTreeMap<String, Guard>) -> RR<StaticQuote> {
    let inputs = sig(g);
    control::verify_repeat_source(r, &inputs).map_err(failed)?;
    let l = Limits::default();
    let pre = repeat_region(&r.pre, &inputs, &caps(g), l).map_err(failed)?;
    let entry = control::output(&r.pre).map_err(failed)?;
    // Semantic verification before cap-only transfer, even MAX0.
    repeat_region(&r.body, &entry, &pre.outputs, l).map_err(failed)?;
    let mut closed = pre.outputs.clone();
    let mut stable = false;
    for _ in 0..=entry.len() {
        let output = repeat_transfer_caps(&r.body, &closed, l).map_err(failed)?;
        if !output.keys().eq(closed.keys()) {
            return Err(reject("R_A03C_CARRY", r.meta.header));
        }
        let mut changed = false;
        for (n, cap) in &mut closed {
            let next = output[n];
            if next > CAP {
                return Err(reject("R_A03C_CAPABILITY", r.meta.header));
            }
            if next > *cap {
                *cap = next;
                changed = true;
            }
        }
        if !changed {
            stable = true;
            break;
        }
    }
    if !stable {
        return Err(reject("R_A03C_CAPABILITY", r.meta.header));
    }
    let body = repeat_region(&r.body, &entry, &closed, l).map_err(failed)?;
    if !body.outputs.keys().eq(closed.keys()) || body.outputs.iter().any(|(n, c)| *c > closed[n]) {
        return Err(reject("R_A03C_CAPABILITY", r.meta.header));
    }
    let post = repeat_region(&r.post, &entry, &closed, l).map_err(failed)?;
    let final_sig = control::output(&r.post).map_err(failed)?;
    let entry_caps = pre.outputs.clone();
    Ok(StaticQuote {
        pre,
        body,
        post,
        entry,
        final_sig,
        entry_caps,
        closed_caps: closed,
    })
}
pub struct RepeatPlan {
    version: u32,
    specs: Vec<InputSpec>,
    guards: BTreeMap<String, Guard>,
    regions: RepeatRegions,
    entry_caps: Carry,
    closed_caps: Carry,
    seal: [u8; 32],
    control_witness: Option<[u8; 32]>,
}
impl fmt::Debug for RepeatPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RepeatPlan")
            .field("id", &self.seal)
            .field("max_iterations", &self.regions.meta.max)
            .finish_non_exhaustive()
    }
}
impl RepeatPlan {
    pub fn compile(source: &str, specs: &[InputSpec]) -> RR<Self> {
        let g = guards_for(specs).map_err(host_error)?;
        if g.values().any(|v| v.d.kind != Kind::DenseF64) {
            return Err(reject("R_A03B_TYPE", ROOT));
        }
        let r =
            control::compile_repeat_regions(source, &sig(&g), Limits::default()).map_err(failed)?;
        let q = quote_regions(&r, &g)?;
        let mut p = Self {
            version: 1,
            specs: specs.to_vec(),
            guards: g,
            regions: r,
            entry_caps: q.entry_caps,
            closed_caps: q.closed_caps,
            seal: [0; 32],
            control_witness: None,
        };
        p.seal = p.fingerprint();
        issue_control_witness(&mut p.control_witness, p.seal);
        Ok(p)
    }
    pub fn identity(&self) -> [u8; 32] {
        self.seal
    }
    pub fn source_sha256(&self) -> [u8; 32] {
        self.regions.source_digest
    }
    pub fn max_iterations(&self) -> u64 {
        self.regions.meta.max
    }
    pub fn entry_carry_caps(&self) -> &BTreeMap<String, u64> {
        &self.entry_caps
    }
    pub fn closed_carry_caps(&self) -> &BTreeMap<String, u64> {
        &self.closed_caps
    }
    fn fingerprint(&self) -> [u8; 32] {
        let r = &self.regions;
        crate::content_digest::sha256(
            format!(
                "{:?}",
                (
                    self.version,
                    &self.specs,
                    &self.guards,
                    r.source_digest,
                    &r.meta,
                    r.pre.seal,
                    r.body.seal,
                    r.post.seal,
                    &self.entry_caps,
                    &self.closed_caps
                )
            )
            .as_bytes(),
        )
    }
    fn verify(&self) -> RR<StaticQuote> {
        if self.version != 1
            || self.guards != guards_for(&self.specs).map_err(host_error)?
            || self.seal != self.fingerprint()
            || self.guards.values().any(|v| v.d.kind != Kind::DenseF64)
        {
            return Err(reject("R_A03C_CAPABILITY", ROOT));
        }
        let q = quote_regions(&self.regions, &self.guards)?;
        if q.entry_caps != self.entry_caps || q.closed_caps != self.closed_caps {
            return Err(reject("R_A03C_CAPABILITY", self.regions.meta.header));
        }
        Ok(q)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepeatReceipt {
    pub ingress_unique_capacity_bytes: u64,
    pub plan_literal_bytes: u64,
    pub pre_potential_generated_bytes: u64,
    pub body_potential_generated_bytes_per_iteration: u64,
    pub post_potential_generated_bytes: u64,
    pub combined_backing_bound: u64,
    pub host_binding_work_bound: u64,
    pub pin_binding_work_bound: u64,
    pub count_control_work: u64,
    pub iteration_control_work: u64,
    pub pre_boundary_work: u64,
    pub body_boundary_work: u64,
    pub post_boundary_work: u64,
    pub pre_region_work: u64,
    pub body_region_work: u64,
    pub post_region_work: u64,
    pub combined_work_bound: u64,
    pub pre_region_payload: u64,
    pub body_region_payload: u64,
    pub post_region_payload: u64,
    pub combined_payload_bound: u64,
    pub response_bound_bytes: u64,
    pub max_iterations: u64,
    pub iterations_requested: u64,
    pub iterations_completed: u64,
    pub pre_kernels: usize,
    pub body_kernels: Vec<usize>,
    pub post_kernels: usize,
    pub total_kernels: usize,
    pub region_peak_numeric_backing_bytes: Vec<u64>,
    pub after_region_numeric_backing_bytes: Vec<u64>,
    pub final_live_numeric_backing_bytes: u64,
    pub accounted_numeric_backing_peak_bytes: u64,
    pub generated_dense_buffers: usize,
    pub generated_dense_bytes: u64,
    pub plan_literal_refs: usize,
    pub executed_literal_bytes: u64,
    pub cow_detaches: u64,
    pub cow_copied_bytes: u64,
    pub cow_written_bytes: u64,
    pub gemm_calls: usize,
    pub gemm_work: u64,
    pub gemm_borrowed_bytes: u64,
    pub gemm_input_copy_bytes: u64,
    pub gemm_output_bytes: u64,
    pub gemm_scratch_heap_peak: u64,
    pub view_ops: usize,
    pub view_numeric_bytes_copied: u64,
}
#[derive(Debug)]
pub struct RepeatResult {
    bindings: BTreeMap<String, Handle>,
    pub receipt: RepeatReceipt,
}
impl RepeatResult {
    pub fn get(&self, name: &str) -> Option<&Handle> {
        self.bindings.get(name)
    }
    pub fn bindings(&self) -> impl Iterator<Item = (&str, &Handle)> {
        self.bindings.iter().map(|(n, h)| (n.as_str(), h))
    }
}
fn job_quote(
    p: &RepeatPlan,
    q: &StaticQuote,
    base: &Session,
    pins: &[Handle],
    limits: JobLimits,
    n: u64,
) -> RR<(Ledger, RepeatReceipt)> {
    if pins.len() > 128 {
        return Err(reject("R_A03B_BINDINGS", ROOT));
    }
    let mut fixed = Ledger::default();
    for v in base.bindings.values() {
        fixed.add(&Handle(v.clone())).map_err(host_error)?;
    }
    let mut pin_work = 0;
    for h in pins {
        pin_check(h).map_err(host_error)?;
        fixed.add(h).map_err(host_error)?;
        pin_work = plus(pin_work, times(2, plus(h.0.quote().validation_words, 8)?)?)?;
    }
    let ingress = fixed.bytes;
    let r = &p.regions;
    for region in [&r.pre, &r.body, &r.post] {
        for ins in &region.inst {
            if let Op::Literal(lit) = &ins.op {
                fixed.add(&Handle(lit.value.clone())).map_err(host_error)?;
            }
        }
    }
    let literals = fixed
        .bytes
        .checked_sub(ingress)
        .ok_or_else(|| reject("R_A03C_CAPABILITY", ROOT))?;
    let max = p.max_iterations();
    let b = plus(
        plus(
            plus(fixed.bytes, q.pre.generated)?,
            times(max, q.body.generated)?,
        )?,
        q.post.generated,
    )?;
    let host = sum_binding(&sig(&p.guards))?;
    let hpre = sum_binding(&q.entry)?;
    let hbody = hpre;
    let hpost = sum_binding(&q.final_sig)?;
    let body_work = plus(plus(4, q.body.work)?, hbody)?;
    let w = plus(
        plus(
            plus(plus(plus(plus(host, pin_work)?, 4)?, q.pre.work)?, hpre)?,
            times(max, body_work)?,
        )?,
        plus(q.post.work, hpost)?,
    )?;
    let payload = plus(
        plus(
            plus(b, q.pre.estimate.payload)?,
            times(max, q.body.estimate.payload)?,
        )?,
        q.post.estimate.payload,
    )?;
    for (v, max, code) in [
        (b, limits.resident_bytes, "R_A03C_BACKING_LIMIT"),
        (w, limits.work, "R_A03C_WORK_LIMIT"),
        (payload, limits.payload_bytes, "R_A03C_PAYLOAD_LIMIT"),
    ] {
        if v > max {
            return Err(reject(code, ROOT));
        }
    }
    let receipt = RepeatReceipt {
        ingress_unique_capacity_bytes: ingress,
        plan_literal_bytes: literals,
        pre_potential_generated_bytes: q.pre.generated,
        body_potential_generated_bytes_per_iteration: q.body.generated,
        post_potential_generated_bytes: q.post.generated,
        combined_backing_bound: b,
        host_binding_work_bound: host,
        pin_binding_work_bound: pin_work,
        count_control_work: 4,
        iteration_control_work: 4,
        pre_boundary_work: hpre,
        body_boundary_work: hbody,
        post_boundary_work: hpost,
        pre_region_work: q.pre.work,
        body_region_work: q.body.work,
        post_region_work: q.post.work,
        combined_work_bound: w,
        pre_region_payload: q.pre.estimate.payload,
        body_region_payload: q.body.estimate.payload,
        post_region_payload: q.post.estimate.payload,
        combined_payload_bound: payload,
        response_bound_bytes: 0,
        max_iterations: max,
        iterations_requested: n,
        iterations_completed: 0,
        pre_kernels: 0,
        body_kernels: Vec::with_capacity(n as usize),
        post_kernels: 0,
        total_kernels: 0,
        region_peak_numeric_backing_bytes: Vec::with_capacity(n as usize + 2),
        after_region_numeric_backing_bytes: Vec::with_capacity(n as usize + 2),
        final_live_numeric_backing_bytes: fixed.bytes,
        accounted_numeric_backing_peak_bytes: fixed.bytes,
        generated_dense_buffers: 0,
        generated_dense_bytes: 0,
        plan_literal_refs: 0,
        executed_literal_bytes: 0,
        cow_detaches: 0,
        cow_copied_bytes: 0,
        cow_written_bytes: 0,
        gemm_calls: 0,
        gemm_work: 0,
        gemm_borrowed_bytes: 0,
        gemm_input_copy_bytes: 0,
        gemm_output_bytes: 0,
        gemm_scratch_heap_peak: 0,
        view_ops: 0,
        view_numeric_bytes_copied: 0,
    };
    Ok((fixed, receipt))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RepeatPhase {
    Entry,
    BeforeCount,
    AfterCount,
    RegionEntry,
    Kernel,
    RegionBoundary,
    Commit,
}
type ProbeArgs = (RepeatPhase, &'static str, u64, usize, u64);
fn cancel(probe: &mut impl FnMut(ProbeArgs) -> bool, point: ProbeArgs) -> RR<()> {
    if probe(point) {
        Err(tag(
            reject("R_CANCELLED", ROOT),
            point.1,
            point.2,
            point.3,
            point.4,
        ))
    } else {
        Ok(())
    }
}
struct Runner<'a, P> {
    staged: Session,
    fixed: &'a Ledger,
    state: EvalState,
    r: RepeatReceipt,
    probe: &'a mut P,
}
impl<P: FnMut(ProbeArgs) -> bool> Runner<'_, P> {
    fn region(
        &mut self,
        p: &Plan,
        q: &RepeatRegion,
        expected: &Sig,
        stage: &'static str,
        iteration: u64,
    ) -> RR<()> {
        let prior = self.r.total_kernels;
        let completed = self.r.iterations_completed;
        cancel(
            self.probe,
            (RepeatPhase::RegionEntry, stage, iteration, prior, completed),
        )?;
        let fixed = self.fixed;
        let bound = self.r.combined_backing_bound;
        let outcome = execute_numeric_region(
            RegionRun {
                plan: p,
                limits: Limits::default(),
                estimate: q.estimate,
                bounds: &q.bounds,
                prior,
                lifetime: RegisterLifetime::Drop,
            },
            &mut self.state,
            std::slice::from_mut(&mut self.staged),
            |_, k| (self.probe)((RepeatPhase::Kernel, stage, iteration, k, completed)),
            // Failure is ALREADY global from the common VM boundary.
            |f| tag(failed(f), stage, iteration, 0, completed),
            |active, regs, total| {
                let peak = live_numeric_backing(fixed, active, regs)
                    .map_err(|e| tag(host_error(e), stage, iteration, total, completed))?;
                if peak > bound {
                    return Err(tag(
                        reject("R_A03C_BACKING_LIMIT", ROOT),
                        stage,
                        iteration,
                        total,
                        completed,
                    ));
                }
                Ok(peak)
            },
            |active, peak, total| {
                check_region_boundary(&active[0], expected, &q.outputs, "R_A03C_CARRY")
                    .map_err(|e| tag(host_error(e), stage, iteration, total, completed))?;
                let live = live_numeric_backing(fixed, active, &[])
                    .map_err(|e| tag(host_error(e), stage, iteration, total, completed))?;
                if live > peak || live > bound {
                    return Err(tag(
                        reject("R_A03C_BACKING_LIMIT", ROOT),
                        stage,
                        iteration,
                        total,
                        completed,
                    ));
                }
                Ok((peak, live))
            },
        )?;
        debug_assert!(outcome.registers.is_none());
        let total = outcome.total_kernels;
        self.r.total_kernels = total;
        let (peak, live) = outcome.witness;
        self.r.region_peak_numeric_backing_bytes.push(peak);
        self.r.after_region_numeric_backing_bytes.push(live);
        self.r.accounted_numeric_backing_peak_bytes =
            self.r.accounted_numeric_backing_peak_bytes.max(peak);
        self.r.final_live_numeric_backing_bytes = live;
        match stage {
            "pre" => self.r.pre_kernels = outcome.kernels,
            "body" => {
                self.r.body_kernels.push(outcome.kernels);
                self.r.iterations_completed += 1;
            }
            "post" => self.r.post_kernels = outcome.kernels,
            _ => {
                return Err(tag(
                    reject("R_A03C_CAPABILITY", ROOT),
                    stage,
                    iteration,
                    total,
                    completed,
                ));
            }
        }
        cancel(
            self.probe,
            (
                RepeatPhase::RegionBoundary,
                stage,
                iteration,
                total,
                self.r.iterations_completed,
            ),
        )
    }
}
fn repeat_probed(
    p: &RepeatPlan,
    values: &Named,
    pins: &[Handle],
    limits: JobLimits,
    probe: &mut impl FnMut(ProbeArgs) -> bool,
) -> RR<RepeatResult> {
    cancel(probe, (RepeatPhase::Entry, "preflight", 0, 0, 0))?;
    limits.validate().map_err(host_error)?;
    let q = p.verify()?;
    let base = bind_guards(&p.guards, values, None).map_err(host_error)?;
    cancel(probe, (RepeatPhase::BeforeCount, "preflight", 0, 0, 0))?;
    let count_handle = Handle(base.bindings[&p.regions.meta.count].clone());
    let n = count_handle.as_f64().map_err(host_error)?[0]; // one scalar control read, guard verified shape
    if !n.is_finite() || n < 0. || n.fract() != 0. || n > p.max_iterations() as f64 {
        return Err(reject("R_A03C_COUNT", p.regions.meta.count_span));
    }
    let n = n as u64;
    cancel(probe, (RepeatPhase::AfterCount, "preflight", 0, 0, 0))?;
    let (fixed, r) = job_quote(p, &q, &base, pins, limits, n)?;
    for region in [&p.regions.pre, &p.regions.body, &p.regions.post] {
        verify_compiler_witness(region).map_err(failed)?;
    }
    verify_control_witness(p.control_witness, p.seal).map_err(failed)?;
    let mut runner = Runner {
        staged: base,
        fixed: &fixed,
        state: EvalState {
            bounds: vec![],
            resident: limits.resident_bytes,
            storage: StorageReceipt::default(),
            sparse: None,
        },
        r,
        probe,
    };
    let regions = &p.regions;
    runner.region(&regions.pre, &q.pre, &q.entry, "pre", 0)?;
    for i in 1..=n {
        runner.region(&regions.body, &q.body, &q.entry, "body", i)?;
    }
    runner.region(&regions.post, &q.post, &q.final_sig, "post", 0)?;
    let total = runner.r.total_kernels;
    let completed = runner.r.iterations_completed;
    for h in pins {
        pin_check(h).map_err(|e| tag(host_error(e), "commit", 0, total, completed))?;
    }
    cancel(
        runner.probe,
        (RepeatPhase::Commit, "commit", 0, total, completed),
    )?;
    let s = runner.state.storage;
    let r = &mut runner.r;
    r.generated_dense_buffers = s.created_dense_buffers;
    r.generated_dense_bytes = s.created_dense_capacity;
    r.plan_literal_refs = s.plan_literal_refs;
    r.executed_literal_bytes = s.plan_literal_capacity;
    r.cow_detaches = s.cow_detaches;
    r.cow_copied_bytes = s.cow_copied_bytes;
    r.cow_written_bytes = s.cow_written_bytes;
    r.gemm_calls = s.gemm_calls;
    r.gemm_work = s.gemm_work;
    r.gemm_borrowed_bytes = s.gemm_borrowed_bytes;
    r.gemm_input_copy_bytes = s.gemm_input_copy_bytes;
    r.gemm_output_bytes = s.gemm_output_bytes;
    r.gemm_scratch_heap_peak = s.gemm_scratch_heap_peak;
    r.view_ops = s.view_ops;
    r.view_numeric_bytes_copied = s.view_numeric_bytes_copied;
    Ok(RepeatResult {
        bindings: runner
            .staged
            .bindings
            .into_iter()
            .map(|(n, v)| (n, Handle(v)))
            .collect(),
        receipt: runner.r,
    })
}
/// Execute one verified repeat plan on fresh typed inputs; caller values untouched on every outcome.
pub fn execute_repeat(
    p: &RepeatPlan,
    values: &Named,
    pins: &[Handle],
    limits: JobLimits,
    cancel_flag: &AtomicBool,
) -> RR<RepeatResult> {
    repeat_probed(p, values, pins, limits, &mut |_| {
        cancel_flag.load(Ordering::Acquire)
    })
}
#[cfg(test)]
fn compare_trusted_repeat(
    candidate: &RepeatPlan,
    source: &str,
    specs: &[InputSpec],
) -> crate::runtime_foundation::trusted_compare::CompareResult {
    use crate::runtime_foundation::trusted_compare::{
        Comparison, MismatchKind::*, compare_numeric_structure, mismatch, ordered, require,
    };
    let route = "repeat";
    require(
        candidate.regions.source.as_bytes() == source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(candidate.version == 1, Profile, route, None)?;
    let expected =
        RepeatPlan::compile(source, specs).map_err(|_| mismatch(TrustedCompile, route, None))?;
    ordered(&candidate.specs, &expected.specs, Specs, route)?;
    require(candidate.guards == expected.guards, Guards, route, None)?;
    let a = &candidate.regions;
    let e = &expected.regions;
    require(
        a.meta.count == e.meta.count && a.meta.max == e.meta.max,
        Structure,
        "repeat.meta",
        None,
    )?;
    require(
        a.meta.count_span == e.meta.count_span
            && a.meta.max_span == e.meta.max_span
            && a.meta.header == e.meta.header
            && a.meta.end == e.meta.end,
        Span,
        "repeat.meta",
        None,
    )?;
    require(
        candidate.entry_caps == expected.entry_caps
            && candidate.closed_caps == expected.closed_caps,
        Guards,
        "repeat.caps",
        None,
    )?;
    let mut comparison = Comparison::default();
    for (role, a, e) in [
        ("pre", &a.pre, &e.pre),
        ("body", &a.body, &e.body),
        ("post", &a.post, &e.post),
    ] {
        compare_numeric_structure(
            a,
            e,
            Policy::default(),
            &format!("repeat.{role}"),
            &mut comparison,
        )?;
    }
    comparison.identity(route, None, Some(a.source_digest), Some(e.source_digest));
    comparison.identity(route, None, Some(candidate.seal), Some(expected.seal));
    comparison.identity(
        route,
        None,
        candidate.control_witness,
        expected.control_witness,
    );
    comparison.finish()
}

#[cfg(test)]
fn project_c1_repeat<'a>(
    p: &'a RepeatPlan,
    q: &'a StaticQuote,
    receipt: &'a RepeatReceipt,
    limits: JobLimits,
) -> super::super::c1::C1Result<super::super::c1::Graph<'a>> {
    use super::super::c1::*;
    let r = &p.regions;
    let pre = plan_scopes(&r.pre)?;
    let body = plan_scopes(&r.body)?;
    let post = plan_scopes(&r.post)?;
    if pre.1 != q.entry
        || post.1 != q.final_sig
        || p.entry_caps != q.entry_caps
        || p.closed_caps != q.closed_caps
    {
        return Err(refuse("C1_QUOTE", None));
    }
    let entry = pre.0.clone();
    let output = post.1.clone();
    let carry = q.entry.clone();
    let pre_edges = vec![identity_edge(EdgeRole::Jump, 0, id(0, 1), &carry, None)];
    let head_edges = vec![
        identity_edge(
            EdgeRole::LoopBody,
            0,
            id(0, 2),
            &body.0,
            Some(r.meta.header),
        ),
        identity_edge(
            EdgeRole::LoopExit,
            1,
            id(0, 3),
            &post.0,
            Some(r.meta.header),
        ),
    ];
    let body_edges = vec![identity_edge(
        EdgeRole::Latch,
        0,
        id(0, 1),
        &carry,
        Some(r.meta.end),
    )];
    let blocks = vec![
        Block::new(
            id(0, 0),
            Role::RepeatPre,
            None,
            pre,
            Some(&r.pre),
            Term::Jump,
            pre_edges,
        ),
        Block::new(
            id(0, 1),
            Role::Head,
            Some(r.meta.header),
            (carry.clone(), carry),
            None,
            Term::LoopHead {
                count: r.meta.count.clone(),
                max: r.meta.max,
                count_span: r.meta.count_span,
                max_span: r.meta.max_span,
            },
            head_edges,
        ),
        Block::new(
            id(0, 2),
            Role::Body,
            Some(r.meta.end),
            body,
            Some(&r.body),
            Term::Latch,
            body_edges,
        ),
        Block::new(
            id(0, 3),
            Role::RepeatPost,
            None,
            post,
            Some(&r.post),
            Term::Finish,
            vec![],
        ),
    ];
    let contexts = [
        (0, &r.pre, &q.pre),
        (2, &r.body, &q.body),
        (3, &r.post, &q.post),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (block, plan, q))| {
        RegionContext::from_quote(
            id(0, block),
            0,
            i,
            plan,
            Retention::Drop,
            QuoteOrigin {
                estimate: &q.estimate,
                bounds: &q.bounds,
                outputs: &q.outputs,
                expected_output: None,
                work: Some(&q.work),
                generated: Some(&q.generated),
                guard: None,
            },
        )
    })
    .collect::<C1Result<Vec<_>>>()?;
    let g = Graph {
        route: Route::Repeat,
        source: r.source.as_ref(),
        source_digest: r.source_digest,
        seal: p.seal,
        witness: p.control_witness,
        version: p.version,
        profile: GemmProfile::OrdinaryF64V1,
        scope: QuoteScope::actual(),
        limits: LimitRecord::new(
            Limits {
                work: limits.work,
                payload: limits.payload_bytes,
                ..Limits::default()
            },
            limits.resident_bytes,
            Some(limits.response_bytes),
        ),
        aggregate: Aggregate {
            b: receipt.combined_backing_bound,
            w: receipt.combined_work_bound,
            p: receipt.combined_payload_bound,
            r: receipt.response_bound_bytes,
            detail: AggregateDetail::Repeat(receipt),
        },
        entry_caps: caps(&p.guards),
        boundary_caps: BoundaryCaps::Repeat {
            entry: &q.entry_caps,
            closed: &q.closed_caps,
        },
        definitions: vec![Definition {
            id: 0,
            header: None,
            entry,
            output,
            blocks,
        }],
        contexts,
        occurrences: vec![],
    };
    g.verify()?;
    Ok(g)
}

#[cfg(test)]
mod tests {
    #[test]
    fn runtime_a03e0c_c1_public_repeat_projection() {
        use super::super::super::c1::*;
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let specs = [
            InputSpec::dense("M", [1, 1], 8, false),
            InputSpec::dense("N", [1, 1], 8, false),
            InputSpec::dense("X", [1, 1], 8, false),
        ];
        let vals = |n: f64| {
            vec![
                ("M".into(), Handle::dense([1, 1], vec![0.5]).unwrap()),
                ("N".into(), Handle::dense([1, 1], vec![n]).unwrap()),
                ("X".into(), Handle::dense([1, 1], vec![8.]).unwrap()),
            ]
        };
        for (max, n) in [(2u64, 0u64), (2, 2), (0, 0)] {
            let source = format!("repeat(N,{max});X=gemm_f64(M,X);end;");
            let v = vals(n as f64);
            let p = RepeatPlan::compile(&source, &specs).unwrap();
            let q = p.verify().unwrap();
            let base = bind_guards(&p.guards, &v, None).unwrap();
            let (_, r) = job_quote(&p, &q, &base, &[], l, n).unwrap();
            take_compiler_observations();
            take_control_issues();
            take_source_ownership_count();
            let g = project_c1_repeat(&p, &q, &r, l).unwrap();
            let b = &g.definitions[0].blocks;
            assert_eq!(
                (g.aggregate.b, g.aggregate.w, g.aggregate.p, g.aggregate.r),
                if max == 0 {
                    (24, 103, 168, 0)
                } else {
                    (40, 193, 424, 0)
                }
            );
            assert_eq!(
                b.iter().map(|b| b.role).collect::<Vec<_>>(),
                [Role::RepeatPre, Role::Head, Role::Body, Role::RepeatPost]
            );
            assert_eq!(
                b.iter().map(|b| b.region.is_some()).collect::<Vec<_>>(),
                [true, false, true, true]
            );
            let Term::LoopHead {
                count, max: actual, ..
            } = &b[1].term
            else {
                panic!()
            };
            assert_eq!((count.as_str(), *actual), ("N", max));
            assert_eq!(
                b[1].edges.iter().map(|e| e.target).collect::<Vec<_>>(),
                [id(0, 2), id(0, 3)]
            );
            assert_eq!(b[2].edges[0].target, id(0, 1));
            assert_eq!(b[2].binds, [("X".to_owned(), 3)]);
            assert!(b[3].binds.is_empty());
            let pbody = b[2].region.unwrap();
            assert_eq!(pbody.inst[3].span, Span { start: 14, end: 27 });
            assert!(matches!(
                pbody.inst[3].op,
                Op::GemmF64 {
                    left: 0,
                    right: 2,
                    ..
                }
            ));
            assert_eq!(
                g.contexts
                    .iter()
                    .map(|c| (c.work.unwrap(), c.estimate.payload, c.generated.unwrap()))
                    .collect::<Vec<_>>(),
                [(0, 72, 0), (8, 120, 8), (0, 72, 0)]
            );
            assert_eq!(
                g.contexts.iter().map(|c| c.bounds).collect::<Vec<_>>(),
                [&[8, 8, 8][..], &[8, 8, 8, 8][..], &[8, 8, 8][..]]
            );
            assert!(g.contexts.iter().all(|c| c.retention == Retention::Drop));
            print!("{}", g.dump().unwrap());
            for variant in 0..7 {
                let mut bad = g.clone();
                match variant {
                    0 => {
                        let Term::LoopHead { max, .. } = &mut bad.definitions[0].blocks[1].term
                        else {
                            panic!()
                        };
                        *max = 65;
                    }
                    1 => bad.definitions[0].blocks[2].edges[0].target = id(0, 3),
                    2 => bad.definitions[0].blocks[2].region = None,
                    3 => bad.definitions[0].blocks[3].region = None,
                    4 => {
                        bad.contexts[1].input_caps.insert("X".into(), 16);
                    }
                    5 => bad.contexts[1].retention = Retention::Retain,
                    6 => bad.definitions[0].blocks[2].binds[0].0 = "N".into(),
                    _ => unreachable!(),
                }
                assert!(bad.verify().is_err(), "repeat invalid {variant}");
            }
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let p2 = RepeatPlan::compile(&source, &specs).unwrap();
            let q2 = p2.verify().unwrap();
            let (_, r2) = job_quote(&p2, &q2, &base, &[], l, n).unwrap();
            take_compiler_observations();
            take_control_issues();
            take_source_ownership_count();
            assert!(!Arc::ptr_eq(&p.regions.source, &p2.regions.source));
            g.compare(&project_c1_repeat(&p2, &q2, &r2, l).unwrap())
                .unwrap();
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let other = source.replace("gemm_f64(M,X)", "gemm_f64(X,M)");
            let alt = RepeatPlan::compile(&other, &specs).unwrap();
            let aq = alt.verify().unwrap();
            let (_, ar) = job_quote(&alt, &aq, &base, &[], l, n).unwrap();
            take_compiler_observations();
            take_control_issues();
            take_source_ownership_count();
            let ag = project_c1_repeat(&alt, &aq, &ar, l).unwrap();
            ag.compare(&ag).unwrap();
            assert!(g.compare(&ag).is_err());
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let result = execute_repeat(&p, &v, &[], l, &off).unwrap();
            assert_eq!(result.receipt.total_kernels, n as usize);
            assert_eq!(
                bits(result.get("X").unwrap()),
                [(8. * 0.5f64.powi(n as i32)).to_bits()]
            );
            assert_eq!(result.get("X").unwrap().same_handle(&v[2].1), n == 0);
            assert_eq!(
                (
                    result.receipt.accounted_numeric_backing_peak_bytes,
                    result.receipt.final_live_numeric_backing_bytes
                ),
                if n == 0 { (24, 24) } else { (40, 32) }
            );
            assert_compiler_replay(n as usize + 2);
            assert_eq!(take_control_issues(), 0);
        }
    }

    use super::*;

    #[test]
    fn runtime_a03e0b2b2_trusted_repeat_body_and_meta() {
        use crate::runtime_foundation::trusted_compare::{MismatchKind, mismatch};
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let v = input(1., vec![4., 8.]);
        let source = "Initial=X;repeat(N,4);X=cow_set_f64(X,1,1,-0);end;Y=X;";
        let trusted = specs();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let mut p = RepeatPlan::compile(source, &trusted).unwrap();
        assert_compiler_issued(3);
        assert_eq!(take_control_issues(), 1);
        compare_trusted_repeat(&p, source, &trusted).unwrap();
        assert_compiler_issued(3);
        assert_eq!(take_control_issues(), 1);
        let index = p
            .regions
            .body
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::CowSet(..)))
            .unwrap();
        let Op::CowSet(_, e) = &mut p.regions.body.inst[index].op else {
            panic!()
        };
        e.bits = 0f64.to_bits();
        p.regions.body.seal = fingerprint(&p.regions.body);
        p.regions.body.compiler_witness = Some(p.regions.body.seal);
        p.seal = p.fingerprint();
        p.control_witness = Some(p.seal);
        let q = p.verify().unwrap();
        let base = bind_guards(&p.guards, &v, None).unwrap();
        job_quote(&p, &q, &base, &[], l, 1).unwrap();
        assert_eq!(
            compare_trusted_repeat(&p, source, &trusted).unwrap_err(),
            mismatch(MismatchKind::Operands, "repeat.body", Some(index))
        );
        assert_compiler_issued(3);
        assert_eq!(take_control_issues(), 1);
        let r = execute_repeat(&p, &v, &[], l, &off).unwrap();
        assert_eq!(bits(r.get("Y").unwrap()), [0f64.to_bits(), 8f64.to_bits()]);
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
        p.regions.meta.max = 5;
        p.seal = p.fingerprint();
        p.control_witness = Some(p.seal);
        assert_eq!(
            execute_repeat(&p, &v, &[], l, &off).unwrap_err().code,
            "R_A03C_CAPABILITY"
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(
            compare_trusted_repeat(&p, source, &trusted).unwrap_err(),
            mismatch(MismatchKind::Structure, "repeat.meta", None)
        );
        assert_compiler_issued(3);
        assert_eq!(take_control_issues(), 1);
    }

    #[test]
    fn runtime_a03e0b2b1_repeat_coherent_alternate_regions_and_old_priority() {
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let v = input(0., vec![4., 8.]);
        let held = v[2].1.clone();
        let original = bits(&held);
        for max in [0u64, 4] {
            let source = format!("Initial=X;repeat(N,{max});X=cow_set_f64(X,1,1,-0);end;Y=X;");
            let alternate = source.replace("-0", "-7");
            take_control_issues();
            take_compiler_observations();
            take_source_ownership_count();
            let mut p = plan(&source);
            assert_compiler_issued(3);
            assert_eq!(take_control_issues(), 1);
            let q = plan(&alternate);
            assert_compiler_issued(3);
            assert_eq!(take_control_issues(), 1);
            let original_outer = p.control_witness;
            let alternate_id = q.identity();
            p.regions = q.regions;
            p.entry_caps = q.entry_caps;
            p.closed_caps = q.closed_caps;
            p.seal = p.fingerprint();
            assert_eq!(p.identity(), alternate_id);
            assert_eq!(p.control_witness, original_outer);
            assert_ne!(Some(p.seal), original_outer);
            for r in [&p.regions.pre, &p.regions.body, &p.regions.post] {
                verify_compiler_witness(r).unwrap();
            }
            let q = p.verify().unwrap();
            let base = bind_guards(&p.guards, &v, None).unwrap();
            job_quote(&p, &q, &base, &[], l, 0).unwrap();
            assert_eq!(
                execute_repeat(&p, &v, &[], l, &off).unwrap_err(),
                reject("R_IR_CONTROL_WITNESS", ROOT)
            );
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let e = execute_repeat(&p, &input((max + 1) as f64, vec![4., 8.]), &[], l, &off)
                .unwrap_err();
            assert_eq!((e.code, e.kernels_started), ("R_A03C_COUNT", 0));
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let e = execute_repeat(
                &p,
                &v,
                &[],
                JobLimits {
                    resident_bytes: 0,
                    ..l
                },
                &off,
            )
            .unwrap_err();
            assert_eq!((e.code, e.kernels_started), ("R_A03C_BACKING_LIMIT", 0));
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            p.regions.meta.max = max + 1;
            p.seal = p.fingerprint();
            let old = p.verify().err().unwrap();
            assert_eq!(old.code, "R_A03C_CAPABILITY");
            assert_eq!(execute_repeat(&p, &v, &[], l, &off).unwrap_err(), old);
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let good = plan(&alternate);
            assert_compiler_issued(3);
            assert_eq!(take_control_issues(), 1);
            assert_eq!(good.identity(), alternate_id);
            let n = usize::from(max > 0);
            let vals = input(n as f64, vec![4., 8.]);
            let r = execute_repeat(&good, &vals, &[], l, &off).unwrap();
            assert_eq!(
                bits(r.get("Y").unwrap()),
                if n == 0 {
                    [4f64.to_bits(), 8f64.to_bits()]
                } else {
                    [(-7f64).to_bits(), 8f64.to_bits()]
                }
            );
            assert_eq!(r.receipt.iterations_completed, n as u64);
            assert_compiler_replay(n + 2);
            assert_eq!(take_control_issues(), 0);
            assert!(v[2].1.same_handle(&held));
            assert_eq!(bits(&v[2].1), original);
        }
    }

    #[test]
    fn runtime_a03e0b2a_repeat_max_zero_stale_body_preflight() {
        let source = "Initial=X;repeat(N,0);X=cow_set_f64(X,1,1,-0);end;Y=X;";
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let v = input(0., vec![4., 8.]);
        let original = bits(&v[2].1);
        let held = v[2].1.clone();
        take_compiler_observations();
        take_source_ownership_count();
        let mut p = plan(source);
        assert_compiler_issued(3);
        let issued = p.regions.body.compiler_witness;
        let ins = p
            .regions
            .body
            .inst
            .iter_mut()
            .find(|i| matches!(i.op, Op::CowSet(..)))
            .unwrap();
        let Op::CowSet(_, edit) = &mut ins.op else {
            panic!()
        };
        edit.bits = 0f64.to_bits();
        p.regions.body.seal = fingerprint(&p.regions.body);
        p.seal = p.fingerprint();
        assert_eq!(p.regions.body.compiler_witness, issued);
        assert_ne!(Some(p.regions.body.seal), issued);
        let q = p.verify().unwrap();
        let base = bind_guards(&p.guards, &v, None).unwrap();
        job_quote(&p, &q, &base, &[], l, 0).unwrap();
        let e = execute_repeat(&p, &v, &[], l, &off).unwrap_err();
        assert_eq!(e, reject("R_IR_COMPILER_WITNESS", ROOT));
        assert_compiler_replay(0);
        let e = execute_repeat(&p, &input(1., vec![4., 8.]), &[], l, &off).unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_A03C_COUNT", 0));
        assert_compiler_replay(0);
        let e = execute_repeat(
            &p,
            &v,
            &[],
            JobLimits {
                resident_bytes: 0,
                ..l
            },
            &off,
        )
        .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_A03C_BACKING_LIMIT", 0));
        assert_compiler_replay(0);
        let e = execute_repeat(&p, &v, &[], l, &AtomicBool::new(true)).unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_CANCELLED", 0));
        assert_compiler_replay(0);
        assert!(v[2].1.same_handle(&held));
        assert_eq!(bits(&v[2].1), original);
        let good = plan(source);
        assert_compiler_issued(3);
        let r = execute_repeat(&good, &v, &[], l, &off).unwrap();
        assert_eq!(
            (r.receipt.total_kernels, r.receipt.iterations_completed),
            (0, 0)
        );
        assert!(r.get("Y").unwrap().same_handle(&held));
        assert_compiler_replay(2);
    }

    const SOURCE: &str = "Initial=X;\nrepeat(N,4)\nX=gemm_f64(A,X);\nend\nY=X;\n";
    fn specs() -> [InputSpec; 3] {
        [
            InputSpec::dense("A", [2, 2], 32, false),
            InputSpec::dense("N", [1, 1], 8, false),
            InputSpec::dense("X", [2, 1], 16, false),
        ]
    }
    fn plan(src: &str) -> RepeatPlan {
        RepeatPlan::compile(src, &specs()).unwrap()
    }
    fn input(n: f64, x: Vec<f64>) -> Named {
        vec![
            (
                "A".into(),
                Handle::dense([2, 2], vec![0.5, 0., 0.25, 0.5]).unwrap(),
            ),
            ("N".into(), Handle::dense([1, 1], vec![n]).unwrap()),
            ("X".into(), Handle::dense([2, 1], x).unwrap()),
        ]
    }
    fn bits(h: &Handle) -> Vec<u64> {
        h.as_f64().unwrap().iter().map(|v| v.to_bits()).collect()
    }
    fn exact(r: &RepeatReceipt) -> JobLimits {
        JobLimits {
            resident_bytes: r.combined_backing_bound,
            work: r.combined_work_bound,
            payload_bytes: r.combined_payload_bound,
            response_bytes: 0,
        }
    }
    fn check_caps(p: &RepeatPlan, v: &Named, pins: &[Handle], r: &RepeatReceipt) {
        let l = exact(r);
        let off = AtomicBool::new(false);
        assert_eq!(execute_repeat(p, v, pins, l, &off).unwrap().receipt, *r);
        for (tight, code) in [
            (
                JobLimits {
                    resident_bytes: l.resident_bytes - 1,
                    ..l
                },
                "R_A03C_BACKING_LIMIT",
            ),
            (
                JobLimits {
                    work: l.work - 1,
                    ..l
                },
                "R_A03C_WORK_LIMIT",
            ),
            (
                JobLimits {
                    payload_bytes: l.payload_bytes - 1,
                    ..l
                },
                "R_A03C_PAYLOAD_LIMIT",
            ),
        ] {
            let e = execute_repeat(p, v, pins, tight, &off).unwrap_err();
            assert_eq!(
                (e.code, e.stage, e.kernels_started, e.iterations_completed),
                (code, "preflight", 0, 0)
            );
        }
    }
    #[test]
    fn runtime_a03c_public_sliding_live_set_and_pin() {
        let p = plan(SOURCE);
        let id = p.identity();
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        for (n, x, wanted, peaks, live) in [
            (0., vec![8., 4.], [8., 4.], vec![56, 56], 56),
            (3., vec![4., 8.], [2., 1.], vec![56, 72, 88, 88, 72], 72),
            (
                4.,
                vec![4., 8.],
                [1.25, 0.5],
                vec![56, 72, 88, 88, 88, 72],
                72,
            ),
        ] {
            let v = input(n, x);
            let r = execute_repeat(&p, &v, &[], l, &off).unwrap();
            let b = &r.receipt;
            assert_eq!(
                (
                    b.combined_backing_bound,
                    b.combined_work_bound,
                    b.combined_payload_bound
                ),
                (120, 443, 1224)
            );
            assert_eq!(b.region_peak_numeric_backing_bytes, peaks);
            assert_eq!(b.final_live_numeric_backing_bytes, live);
            assert_eq!(b.generated_dense_bytes, 16 * n as u64);
            assert_eq!(b.after_region_numeric_backing_bytes.len(), n as usize + 2);
            assert_eq!(b.body_kernels, vec![1; n as usize]);
            assert_eq!(b.total_kernels, n as usize);
            assert_eq!(b.gemm_borrowed_bytes, 48 * n as u64);
            assert_eq!(b.gemm_work, 16 * n as u64);
            let x = r.get("X").unwrap();
            assert_eq!(bits(x), wanted.map(f64::to_bits));
            assert!(r.get("Y").unwrap().same_handle(x));
            assert!(r.get("Initial").unwrap().same_handle(&v[2].1));
            assert_eq!(x.same_handle(&v[2].1), n == 0.);
            check_caps(&p, &v, &[], b);
        }
        let prior = execute_repeat(&p, &input(3., vec![4., 8.]), &[], l, &off).unwrap();
        let old = prior.get("X").unwrap().clone();
        let pins = [old.clone(), prior.get("Y").unwrap().clone()];
        assert!(pins[0].same_handle(&pins[1]));
        let mut v = input(4., vec![4., 8.]);
        let r = execute_repeat(&p, &v, &pins, l, &off).unwrap();
        assert_eq!(
            (
                r.receipt.ingress_unique_capacity_bytes,
                r.receipt.pin_binding_work_bound,
                r.receipt.combined_backing_bound,
                r.receipt.combined_work_bound,
                r.receipt.combined_payload_bound,
                r.receipt.accounted_numeric_backing_peak_bytes,
                r.receipt.final_live_numeric_backing_bytes
            ),
            (72, 48, 136, 491, 1240, 104, 88)
        );
        check_caps(&p, &v, &pins, &r.receipt);
        v[2].1 = old.clone();
        let r = execute_repeat(&p, &v, &pins, l, &off).unwrap();
        assert_eq!(
            (
                r.receipt.ingress_unique_capacity_bytes,
                r.receipt.combined_backing_bound,
                r.receipt.combined_work_bound,
                r.receipt.combined_payload_bound
            ),
            (56, 120, 491, 1224)
        );
        assert_eq!(bits(&old), [2f64.to_bits(), 1f64.to_bits()]);
        assert_eq!(p.identity(), id);
    }
    #[test]
    fn runtime_a03c_closed_view_cap_and_cow_parent() {
        let p = plan("Initial=X; repeat(N,4); X=A(:,2); end; Y=X;");
        assert_eq!(
            (p.entry_carry_caps()["X"], p.closed_carry_caps()["X"]),
            (16, 32)
        );
        let off = AtomicBool::new(false);
        let v = input(3., vec![4., 8.]);
        let r = execute_repeat(&p, &v, &[], JobLimits::default(), &off).unwrap();
        let x = r.get("X").unwrap();
        assert!(x.shares_backing(&v[0].1));
        assert_eq!(x.descriptor().unwrap().backing_bytes, 32);
        assert_eq!(
            x.as_f64().unwrap().as_ptr(),
            v[0].1.as_f64().unwrap()[2..].as_ptr()
        );
        assert_eq!(
            (
                r.receipt.generated_dense_bytes,
                r.receipt.view_ops,
                r.receipt.view_numeric_bytes_copied
            ),
            (0, 3, 0)
        );
        assert!(r.get("Y").unwrap().same_handle(x));
        check_caps(&p, &v, &[], &r.receipt);
        let p = RepeatPlan::compile(
            "Initial=X; repeat(N,4); X=cow_set_f64(X,1,1,7); end; Y=X;",
            &[
                InputSpec::dense("N", [1, 1], 8, false),
                InputSpec::dense("X", [2, 1], 48, true),
            ],
        )
        .unwrap();
        let parent = Handle::dense([2, 3], vec![1., 4., -0., 5., 3., 6.]).unwrap();
        let view = parent.column(2).unwrap();
        let v = vec![
            ("N".into(), Handle::dense([1, 1], vec![2.]).unwrap()),
            ("X".into(), view.clone()),
        ];
        let pins = [parent.clone(), view.clone()];
        let old = bits(&parent);
        let r = execute_repeat(&p, &v, &pins, JobLimits::default(), &off).unwrap();
        assert_eq!(
            (
                r.receipt.ingress_unique_capacity_bytes,
                r.receipt.pin_binding_work_bound,
                r.receipt.combined_backing_bound,
                r.receipt.accounted_numeric_backing_peak_bytes,
                r.receipt.cow_copied_bytes,
                r.receipt.cow_written_bytes,
                r.receipt.cow_detaches
            ),
            (56, 56, 120, 88, 32, 16, 2)
        );
        assert_eq!(bits(&parent), old);
        assert!(r.get("Initial").unwrap().same_handle(&view));
        assert!(!r.get("X").unwrap().shares_backing(&parent));
        check_caps(&p, &v, &pins, &r.receipt);
    }
    #[test]
    fn runtime_a03c_zero_trip_literal_and_raw_signed_zero() {
        let off = AtomicBool::new(false);
        let p = plan("Initial=X; repeat(N,0); X=gemm_f64(A,X); end; Y=X;");
        let v = input(-0., vec![8., 4.]);
        let r = execute_repeat(&p, &v, &[], JobLimits::default(), &off).unwrap();
        assert_eq!(
            (
                r.receipt.combined_backing_bound,
                r.receipt.combined_work_bound,
                r.receipt.combined_payload_bound
            ),
            (56, 151, 360)
        );
        assert_eq!(bits(r.get("N").unwrap()), [(-0f64).to_bits()]);
        assert_eq!(r.receipt.total_kernels, 0);
        check_caps(&p, &v, &[], &r.receipt);
        let p = plan("Initial=X; repeat(N,4); X=[1;2]; end; Y=X;");
        for n in [0., 3.] {
            let v = input(n, vec![8., 4.]);
            let r = execute_repeat(&p, &v, &[], JobLimits::default(), &off).unwrap();
            assert_eq!(
                (
                    r.receipt.plan_literal_bytes,
                    r.receipt.combined_backing_bound,
                    r.receipt.generated_dense_bytes,
                    r.receipt.plan_literal_refs,
                    r.receipt.executed_literal_bytes,
                    r.receipt.total_kernels
                ),
                (16, 72, 0, n as usize, 16 * n as u64, n as usize)
            );
            check_caps(&p, &v, &[], &r.receipt);
        }
    }
    #[test]
    fn runtime_a03c_cancel_every_phase_and_late_overflow() {
        let p = plan(SOURCE);
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let v = input(3., vec![4., 8.]);
        let saved: Vec<_> = v
            .iter()
            .map(|(n, h)| (n.clone(), h.clone(), bits(h)))
            .collect();
        let previous = execute_repeat(&p, &v, &[], l, &off).unwrap();
        let old = previous.get("Y").unwrap().clone();
        let id = p.identity();
        let mut points = vec![
            (RepeatPhase::Entry, "preflight", 0, 0, 0),
            (RepeatPhase::BeforeCount, "preflight", 0, 0, 0),
            (RepeatPhase::AfterCount, "preflight", 0, 0, 0),
            (RepeatPhase::RegionEntry, "pre", 0, 0, 0),
            (RepeatPhase::RegionBoundary, "pre", 0, 0, 0),
        ];
        for i in 1..=3u64 {
            points.extend([
                (RepeatPhase::RegionEntry, "body", i, (i - 1) as usize, i - 1),
                (RepeatPhase::Kernel, "body", i, i as usize, i - 1),
                (RepeatPhase::RegionBoundary, "body", i, i as usize, i),
            ]);
        }
        points.extend([
            (RepeatPhase::RegionEntry, "post", 0, 3, 3),
            (RepeatPhase::RegionBoundary, "post", 0, 3, 3),
            (RepeatPhase::Commit, "commit", 0, 3, 3),
        ]);
        for point in points {
            let err = repeat_probed(&p, &v, &[], l, &mut |actual| actual == point).unwrap_err();
            assert_eq!(
                (
                    err.code,
                    err.stage,
                    err.iteration,
                    err.kernels_started,
                    err.iterations_completed
                ),
                ("R_CANCELLED", point.1, point.2, point.3, point.4)
            );
        }
        let zero = input(0., vec![8., 4.]);
        for point in [
            (RepeatPhase::RegionEntry, "post", 0, 0, 0),
            (RepeatPhase::Commit, "commit", 0, 0, 0),
        ] {
            let err = repeat_probed(&p, &zero, &[], l, &mut |actual| actual == point).unwrap_err();
            assert_eq!(
                (err.code, err.kernels_started, err.iterations_completed),
                ("R_CANCELLED", 0, 0)
            );
        }
        let mut broken = v.clone();
        broken[0].1 = Handle::dense([2, 2], vec![2., 0., 0., 2.]).unwrap();
        broken[2].1 = Handle::dense([2, 1], vec![f64::MAX / 3., 0.]).unwrap();
        let before: Vec<_> = broken.iter().map(|(_, h)| bits(h)).collect();
        let e = execute_repeat(&p, &broken, std::slice::from_ref(&old), l, &off).unwrap_err();
        assert_eq!(
            (
                e.code,
                e.stage,
                e.iteration,
                e.kernels_started,
                e.iterations_completed
            ),
            ("R4_GEMM_NONFINITE_OUTPUT", "body", 2, 2, 1)
        );
        for ((name, h, words), (actual_name, actual)) in saved.iter().zip(&v) {
            assert_eq!(name, actual_name);
            assert!(h.same_handle(actual));
            assert_eq!(*words, bits(actual));
        }
        for ((_, h), words) in broken.iter().zip(before) {
            assert_eq!(bits(h), words);
        }
        assert!(previous.get("Y").unwrap().same_handle(&old));
        assert_eq!(bits(&old), [2f64.to_bits(), 1f64.to_bits()]);
        assert_eq!(p.identity(), id);
        assert_eq!(
            execute_repeat(&p, &v, &[], l, &off).unwrap().receipt,
            previous.receipt
        );
        let p = plan("Initial=X; repeat(N,4); X=Initial; end; Y=X;");
        let e = repeat_probed(&p, &v, &[], l, &mut |x| {
            x == (RepeatPhase::RegionBoundary, "body", 2, 0, 2)
        })
        .unwrap_err();
        assert_eq!((e.kernels_started, e.iterations_completed), (0, 2));
    }
    #[test]
    fn runtime_a03c_static_count_body_and_invalid_bindings() {
        for raw in ["+4", "-0", "04", "4.0", "4e0", "A", "65"] {
            assert!(
                RepeatPlan::compile(&format!("repeat(N,{raw}); X=gemm_f64(A,X); end;"), &specs())
                    .is_err(),
                "{raw}"
            );
        }
        for src in [
            "repeat(N,4); end;",
            "repeat(N,4) X=A(:,1); end;",
            "repeat(N,4); repeat(N,1); X=A(:,1); end; end;",
            "repeat(N,4); if lt(N,1); X=A(:,1); else; X=A(:,2); end; end;",
            "N=1; repeat(N,4); X=A(:,1); end;",
            "repeat(N,4); N=1; end;",
            "repeat(N,4); X=A(:,1); end; N=0;",
            "repeat(N,0); K=1; end;",
            "repeat(N,0); X=[1]; X=A(:,1); end;",
            "repeat(N,4); X=A(:,1);",
            "repeat(N,4); X=missing; end;",
        ] {
            assert!(RepeatPlan::compile(src, &specs()).is_err(), "{src}");
        }
        let p = plan(SOURCE);
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        for n in [-1., 0.5, 5.] {
            let e = execute_repeat(&p, &input(n, vec![4., 8.]), &[], l, &off).unwrap_err();
            assert_eq!((e.code, e.kernels_started), ("R_A03C_COUNT", 0));
        }
        assert!(Handle::dense([1, 1], vec![f64::NAN]).is_err());
        let mut v = input(1., vec![4., 8.]);
        let dup = v[0].clone();
        v.push(dup);
        assert_eq!(
            execute_repeat(&p, &v, &[], l, &off).unwrap_err().code,
            "R_A03B_NAME"
        );
        v.pop();
        v[1].1 = Handle::dense([2, 1], vec![1., 2.]).unwrap();
        assert_eq!(
            execute_repeat(&p, &v, &[], l, &off)
                .unwrap_err()
                .kernels_started,
            0
        );
        let v = input(1., vec![4., 8.]);
        assert_eq!(
            execute_repeat(
                &p,
                &v,
                &[],
                JobLimits {
                    work: l.work + 1,
                    ..l
                },
                &off
            )
            .unwrap_err()
            .kernels_started,
            0
        );
    }
    #[test]
    fn runtime_a03c_forged_resealed_caps_count_profile_and_span() {
        let v = input(0., vec![4., 8.]);
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let check = |p: &RepeatPlan| {
            let e = execute_repeat(p, &v, &[], l, &off).unwrap_err();
            assert_eq!(
                (e.stage, e.kernels_started, e.iterations_completed),
                ("preflight", 0, 0)
            );
        };
        let mut p = plan(SOURCE);
        p.regions.meta.max = 0;
        p.seal = p.fingerprint();
        check(&p);
        let mut p = plan(SOURCE);
        p.regions.meta.count = "X".into();
        p.seal = p.fingerprint();
        check(&p);
        let mut p = plan("Initial=X; repeat(N,4); X=A(:,2); end; Y=X;");
        p.closed_caps.insert("X".into(), 16);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = plan(SOURCE);
        p.regions.body.binds[0].0 = "N".into();
        p.regions.body.seal = fingerprint(&p.regions.body);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = plan(SOURCE);
        p.regions.body.version = 5;
        p.regions.body.seal = fingerprint(&p.regions.body);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = plan(SOURCE);
        let i = p
            .regions
            .body
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::GemmF64 { .. }))
            .unwrap();
        p.regions.body.inst[i].span = Span {
            start: usize::MAX,
            end: usize::MAX,
        };
        p.regions.body.seal = fingerprint(&p.regions.body);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = plan(SOURCE);
        let i = p
            .regions
            .body
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::GemmF64 { .. }))
            .unwrap();
        p.regions.body.inst[i].desc = p.guards["N"].d;
        p.regions.body.seal = fingerprint(&p.regions.body);
        p.seal = p.fingerprint();
        check(&p);
    }
    #[test]
    fn runtime_a03c_releases_dead_generations_but_keeps_live_alias() {
        for (src, alias) in [
            (SOURCE, false),
            ("Old=X;repeat(N,4);Old=X;X=gemm_f64(A,X);end;Y=X;", true),
        ] {
            let p = plan(src);
            let v = input(3., vec![4., 8.]);
            let q = p.verify().unwrap();
            let base = bind_guards(&p.guards, &v, None).unwrap();
            let (fixed, r) = job_quote(&p, &q, &base, &[], JobLimits::default(), 3).unwrap();
            let mut probe = |_| false;
            let mut runner = Runner {
                staged: base,
                fixed: &fixed,
                state: EvalState {
                    bounds: vec![],
                    resident: CAP,
                    storage: StorageReceipt::default(),
                    sparse: None,
                },
                r,
                probe: &mut probe,
            };
            runner
                .region(&p.regions.pre, &q.pre, &q.entry, "pre", 0)
                .unwrap();
            runner
                .region(&p.regions.body, &q.body, &q.entry, "body", 1)
                .unwrap();
            let weak = Arc::downgrade(&runner.staged.bindings["X"]);
            runner
                .region(&p.regions.body, &q.body, &q.entry, "body", 2)
                .unwrap();
            assert_eq!(weak.upgrade().is_some(), alias);
            runner
                .region(&p.regions.body, &q.body, &q.entry, "body", 3)
                .unwrap();
            assert!(weak.upgrade().is_none());
        }
    }
    #[test]
    fn runtime_a03c_count_alias_detaches_without_mutating_count() {
        let p =
            plan("Initial=X; M=N; repeat(N,4); M=cow_set_f64(M,1,1,0); X=gemm_f64(A,X); end; Y=X;");
        let v = input(3., vec![4., 8.]);
        let n0 = bits(&v[1].1);
        let r = execute_repeat(&p, &v, &[], JobLimits::default(), &AtomicBool::new(false)).unwrap();
        assert_eq!(r.receipt.iterations_completed, 3);
        assert!(r.get("N").unwrap().same_handle(&v[1].1));
        assert_eq!(bits(r.get("N").unwrap()), n0);
        assert_eq!(bits(&v[1].1), n0);
        assert_eq!(bits(r.get("M").unwrap()), [0]);
        assert!(!r.get("M").unwrap().shares_backing(&v[1].1));
    }
}
