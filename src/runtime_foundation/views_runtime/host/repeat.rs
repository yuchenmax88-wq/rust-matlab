//! Host-only bounded repeat over shared verified v7 numeric regions.
use super::super::c2;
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
#[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)] fn cancel(probe: &mut impl FnMut(ProbeArgs) -> bool, point: ProbeArgs) -> RR<()> {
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
    #[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)]    fn region(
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
                lifetime: RegisterLifetime::Drop, #[cfg(feature = "runtime-mixed-csc-experimental")] csc:None, #[cfg(feature = "runtime-mixed-array-experimental")] array:None,
            },
            &mut self.state,
            std::slice::from_mut(&mut self.staged),
            |_, k| (self.probe)((RepeatPhase::Kernel, stage, iteration, k, completed)),
            // Failure is ALREADY global from the common VM boundary.
            |f| tag(failed(f), stage, iteration, 0, completed),
            |active, regs, total| {
                let peak = live_numeric_backing(fixed, active, regs, #[cfg(feature = "runtime-mixed-array-experimental")] None)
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
                check_region_boundary(&active[0], expected, &q.outputs, "R_A03C_CARRY", #[cfg(feature = "runtime-mixed-csc-experimental")] None, #[cfg(feature = "runtime-mixed-array-experimental")] None)
                    .map_err(|e| tag(host_error(e), stage, iteration, total, completed))?;
                let live = live_numeric_backing(fixed, active, &[], #[cfg(feature = "runtime-mixed-array-experimental")] None)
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
// Fixed borrowed control directory; the old admitted closed quote owns all regions.
struct RepeatView<'a> {
    regions: &'a RepeatRegions,
    quote: &'a StaticQuote,
    directory: [c2::BlockMeta; 4],
    requested: u64,
}
impl<'a> RepeatView<'a> {
    fn new(regions: &'a RepeatRegions, quote: &'a StaticQuote, requested: u64) -> Self {
        Self {
            regions,
            quote,
            directory: c2::repeat_directory(&regions.meta),
            requested,
        }
    }
}
impl c2::GraphView for RepeatView<'_> {
    type Quote = RepeatRegion;
    fn root_ok(&self) -> bool {
        true
    }
    fn schedule(&self) -> c2::Schedule {
        c2::Schedule::Repeat {
            requested: self.requested,
            max: self.regions.meta.max,
        }
    }
    fn node(&self, pc: c2::BlockId) -> c2::ControlResult<c2::Node<'_, RepeatRegion>> {
        if pc.def != 0 {
            return Err(c2::fault("C4_PC", Some(pc)));
        }
        let meta = *self
            .directory
            .get(pc.step)
            .ok_or(c2::fault("C4_PC", Some(pc)))?;
        let r = self.regions;
        let q = self.quote;
        let region = match pc.step {
            0 => Some(c2::RegionRef {
                plan: &r.pre,
                quote: &q.pre,
            }),
            1 => None,
            2 => Some(c2::RegionRef {
                plan: &r.body,
                quote: &q.body,
            }),
            3 => Some(c2::RegionRef {
                plan: &r.post,
                quote: &q.post,
            }),
            _ => return Err(c2::fault("C4_PC", Some(pc))),
        };
        Ok(c2::Node::new(meta, region))
    }
}
struct RepeatHooks<'r, 'a, 'p, P> {
    runner: &'r mut Runner<'a, P>,
    plan: &'p RepeatPlan,
    quote: &'p StaticQuote,
    pins: &'p [Handle],
    stage: &'static str,
    iteration: u64,
}
fn repeat_fault(code: &'static str, b: c2::BlockId) -> c2::DispatchError<RepeatError> {
    c2::DispatchError::Internal(c2::fault(code, Some(b)))
}
impl<P: FnMut(ProbeArgs) -> bool> c2::Hooks for RepeatHooks<'_, '_, '_, P> {
    type Quote = RepeatRegion;
    type Bank = ();
    type Output = ();
    type RouteError = RepeatError;
    fn region(
        &mut self,
        b: &c2::Node<'_, RepeatRegion>,
        visit: c2::Visit,
    ) -> c2::Result<(), RepeatError> {
        let m = &b.meta;
        let region = b.region.as_ref().ok_or(repeat_fault("C4_CONTEXT", m.id))?;
        let r = &self.plan.regions;
        let q = self.quote;
        let (plan, quote, expected, stage, iteration) = match (m.id, m.role) {
            (id, c2::Role::RepeatPre) if id == c2::id(0, 0) && visit.iteration == 0 => {
                (&r.pre, &q.pre, &q.entry, "pre", 0)
            }
            (id, c2::Role::Body)
                if id == c2::id(0, 2)
                    && visit.iteration == visit.completed + 1
                    && visit.iteration <= self.runner.r.iterations_requested =>
            {
                (&r.body, &q.body, &q.entry, "body", visit.iteration)
            }
            (id, c2::Role::RepeatPost) if id == c2::id(0, 3) && visit.iteration == 0 => {
                (&r.post, &q.post, &q.final_sig, "post", 0)
            }
            _ => return Err(repeat_fault("C4_CONTEXT", m.id)),
        };
        if !std::ptr::eq(region.plan, plan)
            || !std::ptr::eq(region.quote, quote)
            || visit.completed != self.runner.r.iterations_completed
        {
            return Err(repeat_fault("C4_QUOTE", m.id));
        }
        self.stage = stage;
        self.iteration = iteration;
        // Keep old full numeric and boundary callback semantics, including receipt completion.
        Ok(self
            .runner
            .region(region.plan, region.quote, expected, stage, iteration)?)
    }
    fn predicate(
        &mut self,
        b: &c2::BlockMeta,
        _left: usize,
        _right: usize,
        _bank: (),
    ) -> c2::Result<bool, RepeatError> {
        Err(repeat_fault("C4_PREDICATE", b.id))
    }
    fn jump(&mut self, b: &c2::BlockMeta, _bank: ()) -> c2::Result<(), RepeatError> {
        if b.role != c2::Role::RepeatPre || self.runner.r.iterations_completed != 0 {
            return Err(repeat_fault("C4_JUMP", b.id));
        }
        Ok(())
    }
    fn latch(
        &mut self,
        b: &c2::BlockMeta,
        _bank: (),
        visit: c2::Visit,
    ) -> c2::Result<(), RepeatError> {
        // Runner already incremented receipt count before its successful boundary poll.
        // Only cursor advances its separate logical obligation after this check.
        if b.role != c2::Role::Body
            || visit.iteration != visit.completed + 1
            || self.runner.r.iterations_completed != visit.iteration
            || self.runner.r.body_kernels.len() != visit.iteration as usize
        {
            return Err(repeat_fault("C4_LATCH", b.id));
        }
        Ok(())
    }
    fn finish(&mut self, b: &c2::BlockMeta, _bank: ()) -> c2::Result<(), RepeatError> {
        let total = self.runner.r.total_kernels;
        let completed = self.runner.r.iterations_completed;
        if b.role != c2::Role::RepeatPost || completed != self.runner.r.iterations_requested {
            return Err(repeat_fault("C4_FINISH", b.id));
        }
        self.stage = "commit";
        self.iteration = 0;
        for h in self.pins {
            pin_check(h).map_err(|e| tag(host_error(e), "commit", 0, total, completed))?;
        }
        cancel(
            self.runner.probe,
            (RepeatPhase::Commit, "commit", 0, total, completed),
        )?;
        Ok(())
    }
    #[cfg(any(test, feature = "runtime-mixed-host-experimental"))]
    fn kernels(&self) -> usize {
        self.runner.r.total_kernels
    }
    #[cfg(any(test, feature = "runtime-mixed-host-experimental"))]
    fn completed(&self) -> u64 {
        self.runner.r.iterations_completed
    }
}

#[cfg(test)]
#[rustfmt::skip] fn repeat_probed_legacy_reference(
    p: &RepeatPlan,
    values: &Named,
    pins: &[Handle],
    limits: JobLimits,
    probe: &mut impl FnMut(ProbeArgs) -> bool,
) -> RR<RepeatResult> {
    cancel(probe, (RepeatPhase::Entry, "preflight", 0, 0, 0))?;
    limits.validate().map_err(host_error)?;
    let q = p.verify()?;
    let base = bind_guards(&p.guards, values, None, #[cfg(feature = "runtime-mixed-csc-experimental")] None, #[cfg(feature="runtime-mixed-array-experimental")] None).map_err(host_error)?;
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
#[rustfmt::skip] fn repeat_probed(
    p: &RepeatPlan,
    values: &Named,
    pins: &[Handle],
    limits: JobLimits,
    probe: &mut impl FnMut(ProbeArgs) -> bool,
) -> RR<RepeatResult> {
    cancel(probe, (RepeatPhase::Entry, "preflight", 0, 0, 0))?;
    limits.validate().map_err(host_error)?;
    let q = p.verify()?;
    let base = bind_guards(&p.guards, values, None, #[cfg(feature = "runtime-mixed-csc-experimental")] None, #[cfg(feature="runtime-mixed-array-experimental")] None).map_err(host_error)?;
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
    let g = RepeatView::new(&p.regions, &q, n);
    {
        let mut h = RepeatHooks {
            runner: &mut runner,
            plan: p,
            quote: &q,
            pins,
            stage: "preflight",
            iteration: 0,
        };
        match c2::drive(&g, &mut h) {
            Ok(()) => {}
            Err(c2::DispatchError::Legacy(e)) => return Err(e),
            Err(c2::DispatchError::Internal(mut e)) => {
                e.kernels = h.runner.r.total_kernels;
                #[cfg(test)]
                c2::observer::fault(e);
                let _ = (e.code, e.block);
                return Err(tag(
                    reject("R_A03C_CAPABILITY", ROOT),
                    h.stage,
                    h.iteration,
                    e.kernels,
                    h.runner.r.iterations_completed,
                ));
            }
        }
    }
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
    let scopes = [pre, (q.entry.clone(), q.entry.clone()), body, post];
    let plans = [Some(&r.pre), None, Some(&r.body), Some(&r.post)];
    let blocks = c2::repeat_directory(&r.meta)
        .into_iter()
        .map(|m| {
            let i = m.id.step;
            let term = match m.term {
                c2::Terminator::LoopHead {
                    max,
                    count_span,
                    max_span,
                } => Term::LoopHead {
                    count: r.meta.count.clone(),
                    max,
                    count_span,
                    max_span,
                },
                c2::Terminator::Latch => Term::Latch,
                c2::Terminator::Jump => Term::Jump,
                c2::Terminator::Finish => Term::Finish,
                c2::Terminator::Lt { left, right } => Term::Lt { left, right },
                c2::Terminator::Call { .. }
                | c2::Terminator::Return
                | c2::Terminator::FrameLt { .. }
                | c2::Terminator::Identity
                | c2::Terminator::PureLatch => {
                    unreachable!("repeat directory")
                }
            };
            let edges = m
                .edges
                .into_iter()
                .flatten()
                .map(|e| {
                    identity_edge(
                        e.role,
                        e.ordinal,
                        e.target,
                        &scopes[e.target.step].0,
                        e.span,
                    )
                })
                .collect();
            Block::new(
                m.id,
                m.role,
                m.span,
                scopes[i].clone(),
                plans[i],
                term,
                edges,
            )
        })
        .collect();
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
    fn c4_expected(n: u64) -> Vec<c2::RepeatTransition> {
        use c2::{EdgeRole as E, Phase as P, Role};
        let row = |phase,
                   step,
                   kernels,
                   edge: Option<(E, usize)>,
                   iteration,
                   receipt_completed,
                   cursor_completed| {
            let role = [Role::RepeatPre, Role::Head, Role::Body, Role::RepeatPost][step];
            c2::RepeatTransition {
                transition: c2::Transition {
                    phase,
                    block: c2::id(0, step),
                    role,
                    edge: edge.map(|e| e.0),
                    next: edge.map(|e| c2::id(0, e.1)),
                    kernels,
                    depth: 1,
                },
                requested: n,
                iteration,
                receipt_completed,
                cursor_completed,
            }
        };
        let mut a = vec![
            row(P::Dispatch, 0, 0, None, 0, 0, 0),
            row(P::RegionComplete, 0, 0, None, 0, 0, 0),
            row(P::Edge, 0, 0, Some((E::Jump, 1)), 0, 0, 0),
        ];
        for i in 0..=n {
            a.push(row(P::Dispatch, 1, i as usize, None, 0, i, i));
            if i < n {
                a.push(row(P::Edge, 1, i as usize, Some((E::LoopBody, 2)), 0, i, i));
                a.push(row(P::Dispatch, 2, i as usize, None, i + 1, i, i));
                a.push(row(
                    P::RegionComplete,
                    2,
                    (i + 1) as usize,
                    None,
                    i + 1,
                    i + 1,
                    i,
                ));
                a.push(row(
                    P::Edge,
                    2,
                    (i + 1) as usize,
                    Some((E::Latch, 1)),
                    i + 1,
                    i + 1,
                    i + 1,
                ));
            } else {
                a.push(row(P::Edge, 1, i as usize, Some((E::LoopExit, 3)), 0, i, i));
            }
        }
        a.extend([
            row(P::Dispatch, 3, n as usize, None, 0, n, n),
            row(P::RegionComplete, 3, n as usize, None, 0, n, n),
            row(P::Finish, 3, n as usize, None, 0, n, n),
        ]);
        a
    }
    struct C4Run {
        result: RR<RepeatResult>,
        probes: Vec<ProbeArgs>,
        counts: super::super::super::region_execution::observer::Counts,
        trace: Vec<c2::RepeatTransition>,
        values: Named,
    }
    fn c4_run(
        p: &RepeatPlan,
        n: f64,
        x: Vec<f64>,
        l: JobLimits,
        stop: Option<usize>,
        actual: bool,
    ) -> C4Run {
        use super::super::super::region_execution::observer as obs;
        let values = input(n, x);
        let saved = values.clone();
        let original: Vec<_> = values.iter().map(|(_, v)| bits(v)).collect();
        obs::take();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        c2::observer::start();
        let mut probes = vec![];
        let mut probe = |pt| {
            let i = probes.len();
            probes.push(pt);
            stop == Some(i)
        };
        let result = if actual {
            repeat_probed(p, &values, &[], l, &mut probe)
        } else {
            repeat_probed_legacy_reference(p, &values, &[], l, &mut probe)
        };
        let cap = c2::observer::take();
        assert!(cap.events.is_empty() && cap.fault.is_none());
        if !actual {
            assert!(cap.repeat_events.is_empty());
        }
        let counts = obs::take();
        assert_eq!(counts.entries, counts.evals);
        assert_eq!(take_compiler_observations(), (0, 0, counts.evals));
        assert_eq!(take_control_issues(), 0);
        assert_eq!(take_source_ownership_count(), 0);
        for ((a, x), (b, y)) in values.iter().zip(&saved) {
            assert_eq!(a, b);
            assert!(x.same_handle(y) && x.shares_backing(y));
        }
        assert_eq!(
            values.iter().map(|(_, h)| bits(h)).collect::<Vec<_>>(),
            original
        );
        C4Run {
            result,
            probes,
            counts,
            trace: cap.repeat_events,
            values,
        }
    }
    fn c4_same(a: &C4Run, b: &C4Run) {
        assert_eq!(a.probes, b.probes);
        assert_eq!(a.counts, b.counts);
        let mut x: Vec<_> = a.values.iter().map(|(n, h)| (n.as_str(), h)).collect();
        let mut y: Vec<_> = b.values.iter().map(|(n, h)| (n.as_str(), h)).collect();
        match (&a.result, &b.result) {
            (Ok(a), Ok(b)) => {
                assert_eq!(a.receipt, b.receipt);
                x.extend(a.bindings());
                y.extend(b.bindings());
            }
            (Err(a), Err(b)) => assert_eq!(a, b),
            _ => panic!("C4 old/new status mismatch"),
        }
        assert_eq!(x.len(), y.len());
        for i in 0..x.len() {
            assert_eq!(x[i].0, y[i].0);
            assert_eq!(bits(x[i].1), bits(y[i].1));
            for j in 0..x.len() {
                assert_eq!(x[i].1.same_handle(x[j].1), y[i].1.same_handle(y[j].1));
                assert_eq!(x[i].1.shares_backing(x[j].1), y[i].1.shares_backing(y[j].1));
            }
        }
    }
    #[test]
    fn runtime_a03e0c_c4_public_actual_loop_all_ordinals() {
        let p = plan(SOURCE);
        let l = JobLimits {
            resident_bytes: 120,
            work: 443,
            payload_bytes: 1224,
            response_bytes: 0,
        };
        let mut cancel_cases = 0;
        for (n, x, want, ordinals) in [
            (0u64, vec![8., 4.], [8., 4.], 22),
            (3, vec![4., 8.], [2., 1.], 58),
            (4, vec![4., 8.], [1.25, 0.5], 70),
        ] {
            let old = c4_run(&p, n as f64, x.clone(), l, None, false);
            let new = c4_run(&p, n as f64, x.clone(), l, None, true);
            c4_same(&old, &new);
            let trace = c4_expected(n);
            assert_eq!(new.trace, trace);
            assert_eq!(trace.len(), 5 * n as usize + 8);
            assert_eq!(new.probes.len(), ordinals);
            assert_eq!(new.counts.entries, n as usize + 2);
            let r = new.result.as_ref().unwrap();
            assert_eq!(bits(r.get("Y").unwrap()), want.map(f64::to_bits));
            assert_eq!(
                (r.receipt.iterations_completed, r.receipt.total_kernels),
                (n, n as usize)
            );
            assert_eq!(
                (
                    r.receipt.combined_backing_bound,
                    r.receipt.combined_work_bound,
                    r.receipt.combined_payload_bound
                ),
                (120, 443, 1224)
            );
            c2::observer::start();
            let api = execute_repeat(
                &p,
                &input(n as f64, x.clone()),
                &[],
                l,
                &AtomicBool::new(false),
            )
            .unwrap();
            let cap = c2::observer::take();
            assert!(cap.events.is_empty() && cap.fault.is_none());
            assert_eq!(cap.repeat_events, trace);
            assert_eq!(api.receipt, r.receipt);
            assert_eq!(bits(api.get("Y").unwrap()), bits(r.get("Y").unwrap()));
            for (i, pt) in old.probes.iter().copied().enumerate() {
                let old = c4_run(&p, n as f64, x.clone(), l, Some(i), false);
                let new = c4_run(&p, n as f64, x.clone(), l, Some(i), true);
                c4_same(&old, &new);
                let e = new.result.as_ref().unwrap_err();
                assert_eq!(
                    (
                        e.code,
                        e.stage,
                        e.iteration,
                        e.kernels_started,
                        e.iterations_completed
                    ),
                    ("R_CANCELLED", pt.1, pt.2, pt.3, pt.4)
                );
                assert_eq!(new.probes.len(), i + 1);
                let len = match pt.0 {
                    RepeatPhase::Entry | RepeatPhase::BeforeCount | RepeatPhase::AfterCount => 0,
                    RepeatPhase::Commit => 5 * n as usize + 7,
                    _ => match pt.1 {
                        "pre" => 1,
                        "body" => 5 * pt.2 as usize + 1,
                        "post" => 5 * n as usize + 6,
                        _ => panic!("old callback stage"),
                    },
                };
                assert_eq!(new.trace, trace[..len]);
                cancel_cases += 1;
            }
        }
        assert_eq!(cancel_cases, 150);
        for (short, code) in [
            (
                JobLimits {
                    resident_bytes: 119,
                    ..l
                },
                "R_A03C_BACKING_LIMIT",
            ),
            (JobLimits { work: 442, ..l }, "R_A03C_WORK_LIMIT"),
            (
                JobLimits {
                    payload_bytes: 1223,
                    ..l
                },
                "R_A03C_PAYLOAD_LIMIT",
            ),
        ] {
            let old = c4_run(&p, 0., vec![8., 4.], short, None, false);
            let new = c4_run(&p, 0., vec![8., 4.], short, None, true);
            c4_same(&old, &new);
            assert_eq!(new.result.unwrap_err().code, code);
            assert_eq!(new.counts.entries, 0);
            assert!(new.trace.is_empty());
        }
    }
    #[test]
    fn runtime_a03e0c_c4_max_zero_signed_and_64() {
        for (max, n, n_input) in [(0u64, 0u64, -0.0), (64, 64, 64.0)] {
            let source = SOURCE.replace("repeat(N,4)", &format!("repeat(N,{max})"));
            let p = plan(&source);
            let l = JobLimits::default();
            let x = vec![4., 8.];
            let old = c4_run(&p, n_input, x.clone(), l, None, false);
            let new = c4_run(&p, n_input, x, l, None, true);
            c4_same(&old, &new);
            assert_eq!(new.trace, c4_expected(n));
            assert_eq!(new.trace.len(), 5 * n as usize + 8);
            assert_eq!(new.counts.entries, n as usize + 2);
            assert_eq!(new.result.as_ref().unwrap().receipt.iterations_completed, n);
        }
    }
    #[test]
    fn runtime_a03e0c_c4_rich_compact_same_driver() {
        use super::super::super::region_execution::observer as obs;
        use c2::GraphView;
        let p = plan(SOURCE);
        let l = JobLimits {
            resident_bytes: 120,
            work: 443,
            payload_bytes: 1224,
            response_bytes: 0,
        };
        let values = input(3., vec![4., 8.]);
        let q = p.verify().unwrap();
        let base = bind_guards(
            &p.guards,
            &values,
            None,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            None,
            #[cfg(feature = "runtime-mixed-array-experimental")]
            None,
        )
        .unwrap();
        let (fixed, r) = job_quote(&p, &q, &base, &[], l, 3).unwrap();
        for plan in [&p.regions.pre, &p.regions.body, &p.regions.post] {
            verify_compiler_witness(plan).unwrap();
        }
        verify_control_witness(p.control_witness, p.seal).unwrap();
        obs::take();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let g = project_c1_repeat(&p, &q, &r, l).unwrap();
        let compact = RepeatView::new(&p.regions, &q, 3);
        let rich = c2::C1View::repeat(&g, [&q.pre, &q.body, &q.post], 3, 4);
        c2::assert_repeat_cursor_guards(&g, 4);
        for step in 0..4 {
            let a = compact.node(c2::id(0, step)).unwrap();
            let b = rich.node(c2::id(0, step)).unwrap();
            assert_eq!(a.meta, b.meta);
            match (a.region, b.region) {
                (Some(a), Some(b)) => {
                    assert!(std::ptr::eq(a.plan, b.plan) && std::ptr::eq(a.quote, b.quote));
                    let i = [0, 99, 1, 2][step];
                    let c = &g.contexts[i];
                    assert_eq!(c.estimate, b.quote.estimate);
                    assert!(
                        std::ptr::eq(c.bounds, b.quote.bounds.as_slice())
                            && std::ptr::eq(c.outputs, &b.quote.outputs)
                    );
                }
                (None, None) => assert_eq!(step, 1),
                _ => panic!("region presence mismatch"),
            }
        }
        assert_eq!(obs::take(), obs::Counts::default());
        assert_eq!(take_compiler_observations(), (0, 0, 0));
        assert_eq!(take_control_issues(), 0);
        assert_eq!(take_source_ownership_count(), 0);
        // Receipt clone only in this separate test trial because C1 borrows the original static receipt.
        let mut probe = |_: ProbeArgs| false;
        let mut runner = Runner {
            staged: base,
            fixed: &fixed,
            state: EvalState {
                bounds: vec![],
                resident: l.resident_bytes,
                storage: StorageReceipt::default(),
                sparse: None,
            },
            r: r.clone(),
            probe: &mut probe,
        };
        {
            let mut hooks = RepeatHooks {
                runner: &mut runner,
                plan: &p,
                quote: &q,
                pins: &[],
                stage: "preflight",
                iteration: 0,
            };
            c2::observer::start();
            c2::drive(&rich, &mut hooks).unwrap();
        }
        let cap = c2::observer::take();
        assert!(cap.events.is_empty() && cap.fault.is_none());
        assert_eq!(cap.repeat_events, c4_expected(3));
        assert_eq!(
            (runner.r.total_kernels, runner.r.iterations_completed),
            (3, 3)
        );
        assert_eq!(
            bits(&Handle(runner.staged.bindings["Y"].clone())),
            [2f64.to_bits(), 1f64.to_bits()]
        );
        assert_eq!(obs::take().entries, 5);
        assert_eq!(take_compiler_observations(), (0, 0, 5));
        assert_eq!(take_control_issues(), 0);
        assert_eq!(take_source_ownership_count(), 0);
    }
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
            let base = bind_guards(
                &p.guards,
                &v,
                None,
                #[cfg(feature = "runtime-mixed-csc-experimental")]
                None,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                None,
            )
            .unwrap();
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
        let base = bind_guards(
            &p.guards,
            &v,
            None,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            None,
            #[cfg(feature = "runtime-mixed-array-experimental")]
            None,
        )
        .unwrap();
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
            let base = bind_guards(
                &p.guards,
                &v,
                None,
                #[cfg(feature = "runtime-mixed-csc-experimental")]
                None,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                None,
            )
            .unwrap();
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
        let base = bind_guards(
            &p.guards,
            &v,
            None,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            None,
            #[cfg(feature = "runtime-mixed-array-experimental")]
            None,
        )
        .unwrap();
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
            let base = bind_guards(
                &p.guards,
                &v,
                None,
                #[cfg(feature = "runtime-mixed-csc-experimental")]
                None,
                #[cfg(feature = "runtime-mixed-array-experimental")]
                None,
            )
            .unwrap();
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
