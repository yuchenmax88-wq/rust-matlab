//! Opt-in v7 control envelope over the existing typed register VM.
//! All-region static admission deliberately includes the untaken arm.
use super::region_execution::{RegionRun, RegisterLifetime, execute_numeric_region};
use super::*;
use crate::runtime_foundation::control::{self, BranchPlan, Checkpoint, Sig};

type Caps = BTreeMap<String, u64>;
#[derive(Debug)]
struct Region {
    estimate: Estimate,
    bounds: Vec<u64>,
    outputs: Caps,
}
#[derive(Debug)]
pub(super) struct Admission {
    regions: [Region; 4],
    pub(super) estimate: ViewEstimate,
    pub(super) literal_bytes: u64,
    pub(super) output_bytes: u64,
    join_caps: Caps,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct BranchStats {
    pub(super) taken_then: bool,
    pub(super) kernels: [usize; 4],
    pub(super) literal_bytes: u64,
    pub(super) output_bytes: u64,
}
fn dense_capacity(v: &Value, l: Limits, s: Span) -> R<(Desc, u64)> {
    let (d, b) = inspect(v, l, s)?;
    if d.kind != Kind::DenseF64 || d.nnz != 0 {
        return Err(err("R_PLAN_PROFILE", s));
    }
    let b = b.ok_or(err("R3_BACKING_BOUND", s))?;
    Ok((d, b.capacity))
}
fn actual(base: &Session, l: Limits) -> R<(Sig, Caps)> {
    if base.bindings.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    let mut sig = Sig::new();
    let mut caps = Caps::new();
    for (name, v) in &base.bindings {
        let (d, c) = dense_capacity(v, l, ROOT)?;
        sig.insert(name.clone(), d);
        caps.insert(name.clone(), c);
    }
    Ok((sig, caps))
}
pub(super) fn compile_native(source: &str, base: &Session, l: ViewLimits) -> R<BranchPlan> {
    let p = control::compile_branch_regions(source, actual(base, l.legacy)?.0, l.legacy, 7)?;
    // Response is charged by the caller after choosing the final named result.
    admit(&p, base, l, 0)?;
    Ok(p)
}
pub(super) fn response_bound(d: Desc) -> R<u64> {
    if d.kind != Kind::DenseF64 || d.shape.axes().len() != 2 || d.shape.logical() == 0 {
        return Err(err("R5_RESULT_TYPE", ROOT));
    }
    let b = checked_add(4096, checked_mul(19, d.shape.logical(), ROOT)?, ROOT)?;
    if b > 2 * 1024 * 1024 {
        return Err(err("R5_RESPONSE_RESOURCE", ROOT));
    }
    Ok(b)
}
// Track backing identity only within the admission call. Never put addresses in seals/receipts.
fn remember<'a>(seen: &mut Vec<&'a Value>, v: &'a Value, cap: u64) -> u64 {
    if seen.iter().any(|old| old.shares_dense_backing(v)) {
        0
    } else {
        seen.push(v);
        cap
    }
}
struct Accounting<'a> {
    backing: Vec<&'a Value>,
    literals: Vec<&'a Value>,
    retained: u64,
    literal_bytes: u64,
    output_bytes: u64,
    view_work: u64,
}
impl<'a> Accounting<'a> {
    #[rustfmt::skip]    fn region(&mut self, p: &'a Plan, sig: &Sig, inputs: &Caps, l: Limits) -> R<Region> {
        #[cfg(feature = "runtime-mixed-csc-experimental")] let version=if p.version==8 {8} else {7}; #[cfg(not(feature = "runtime-mixed-csc-experimental"))] let version=7; #[cfg(feature="runtime-mixed-array-experimental")] let version=if p.version==9{9}else{version}; let estimate = verify_signature_version(p, &control::vector(sig), l, version)?;
        self.transfer(p, inputs, l, estimate)
    }
    #[rustfmt::skip]    fn transfer(&mut self, p: &'a Plan, inputs: &Caps, l: Limits, estimate: Estimate) -> R<Region> {
        let mut bounds = Vec::with_capacity(p.inst.len());
        for ins in &p.inst {
            let s = ins.span;
            let cap = match &ins.op { #[cfg(feature="runtime-mixed-array-experimental")] Op::ArrayTransform{source,transform} if p.version==9=>{if matches!(transform,crate::runtime_foundation::array_static::ArrayTransform::Materialize){let cap=checked_mul(ins.desc.shape.logical(),8,s)?;self.output_bytes=checked_add(self.output_bytes,cap,s)?;self.retained=checked_add(self.retained,cap,s)?;cap}else{*bounds.get(*source).ok_or(err("R_IR_REGISTER",s))?}}
                Op::Input(i) => *inputs
                    .get(&p.inputs.get(*i).ok_or(err("R_IR_INPUT", s))?.0)
                    .ok_or(err("R_INPUT_SIGNATURE", s))?,
                Op::Column(i, _) => {
                    self.view_work = checked_add(self.view_work, 8, s)?;
                    *bounds.get(*i).ok_or(err("R_IR_REGISTER", s))?
                }
                Op::Literal(lit) => {
                    let (_, cap) = dense_capacity(&lit.value, l, s)?;
                    self.literal_bytes = checked_add(
                        self.literal_bytes,
                        remember(&mut self.literals, &lit.value, cap),
                        s,
                    )?;
                    self.retained = checked_add(
                        self.retained,
                        remember(&mut self.backing, &lit.value, cap),
                        s,
                    )?;
                    cap
                }
                #[cfg(feature = "runtime-mixed-csc-experimental")] Op::NativeSpmv(..) if p.version==8 => { let cap=checked_mul(ins.desc.shape.logical(),8,s)?; self.output_bytes=checked_add(self.output_bytes,cap,s)?; self.retained=checked_add(self.retained,cap,s)?; cap } Op::CowSet(..) | Op::GemmF64 { .. } => {
                    let cap = checked_mul(ins.desc.shape.logical(), 8, s)?;
                    self.output_bytes = checked_add(self.output_bytes, cap, s)?;
                    self.retained = checked_add(self.retained, cap, s)?;
                    cap
                }
                _ => return Err(err("R_PLAN_PROFILE", s)),
            };
            bounds.push(cap);
        }
        let mut outputs = inputs.clone();
        for (n, i) in &p.binds {
            outputs.insert(
                n.clone(),
                *bounds.get(*i).ok_or(err("R_IR_REGISTER", ROOT))?,
            );
        }
        Ok(Region {
            estimate,
            bounds,
            outputs,
        })
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) struct RepeatRegion {
    pub(super) estimate: Estimate,
    pub(super) bounds: Vec<u64>,
    pub(super) outputs: Caps,
    pub(super) work: u64,
    pub(super) generated: u64,
}
#[cfg(feature = "runtime-foundation-experimental")]
fn fresh_accounting<'a>() -> Accounting<'a> {
    Accounting {
        backing: vec![],
        literals: vec![],
        retained: 0,
        literal_bytes: 0,
        output_bytes: 0,
        view_work: 0,
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
#[rustfmt::skip] pub(super) fn repeat_region(p: &Plan, sig: &Sig, caps: &Caps, l: Limits) -> R<RepeatRegion> {
    if !sig.keys().eq(caps.keys()) {
        return Err(err("R_INPUT_SIGNATURE", ROOT));
    }
    for (name, d) in sig {
        let cap = caps[name];
        #[cfg(feature = "runtime-mixed-csc-experimental")] let floor=if p.version==8 && d.kind==Kind::CscF64 { csc_backing_floor(*d,ROOT)? } else { checked_mul(d.shape.logical(),8,ROOT)? }; #[cfg(not(feature = "runtime-mixed-csc-experimental"))] let floor=checked_mul(d.shape.logical(),8,ROOT)?; if cap < floor || cap > ViewLimits::default().resident {
            return Err(err("R3_BACKING_BOUND", ROOT));
        }
    }
    let mut account = fresh_accounting();
    let r = account.region(p, sig, caps, l)?;
    Ok(RepeatRegion {
        estimate: r.estimate,
        bounds: r.bounds,
        outputs: r.outputs,
        work: checked_add(r.estimate.work, account.view_work, ROOT)?,
        generated: account.output_bytes,
    })
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn repeat_transfer_caps(p: &Plan, caps: &Caps, l: Limits) -> R<Caps> {
    // Only for already verified region; scalar metadata transfer, no execution.
    Ok(fresh_accounting()
        .transfer(
            p,
            caps,
            l,
            Estimate {
                work: 0,
                payload: 0,
            },
        )?
        .outputs)
}
fn admit(p: &BranchPlan, base: &Session, l: ViewLimits, response: u64) -> R<Admission> {
    let (sig, caps) = actual(base, l.legacy)?;
    let s = p.span;
    let mut budget = Accounting {
        backing: vec![],
        literals: vec![],
        retained: 0,
        literal_bytes: 0,
        output_bytes: 0,
        view_work: 0,
    };
    for (name, v) in &base.bindings {
        budget.retained = checked_add(
            budget.retained,
            remember(&mut budget.backing, v, caps[name]),
            s,
        )?;
    }
    admit_bounds(p, &sig, &caps, budget, l, response)
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn admit_declared(
    p: &BranchPlan,
    sig: &Sig,
    caps: &Caps,
    l: ViewLimits,
) -> R<Admission> {
    if !sig.keys().eq(caps.keys()) {
        return Err(err("R_INPUT_SIGNATURE", ROOT));
    }
    let budget = Accounting {
        backing: vec![],
        literals: vec![],
        retained: 0,
        literal_bytes: 0,
        output_bytes: 0,
        view_work: 0,
    };
    admit_bounds(p, sig, caps, budget, l, 0)
}
fn admit_bounds<'a>(
    p: &'a BranchPlan,
    sig: &Sig,
    caps: &Caps,
    mut budget: Accounting<'a>,
    l: ViewLimits,
    response: u64,
) -> R<Admission> {
    let s = p.span;
    if p.version != 7
        || p.source.len() > 128 * 1024
        || !p.source.is_ascii()
        || !control::valid_span(s, &p.source)
        || s.start == s.end
        || p.source_digest != crate::content_digest::sha256_direct(p.source.as_bytes())
        || p.seal != control::seal(p)
    {
        return Err(err("R2_IDENTITY", s));
    }
    let regions = [&p.pre, &p.yes, &p.no, &p.post];
    let mut instructions = 1;
    let mut binds = 0;
    let mut words = 0;
    for q in regions {
        if q.version != 7
            || q.source != p.source
            || q.inst
                .iter()
                .any(|i| !control::valid_span(i.span, &p.source))
        {
            return Err(err("R2_PLAN_SHAPE", s));
        }
        instructions = checked_add(instructions, q.inst.len() as u64, s)?;
        binds = checked_add(binds, q.binds.len() as u64, s)?;
        words = checked_add(words, literal_words(q)?, s)?;
    }
    if instructions > 4096 || binds > 512 || p.yes.binds.is_empty() || p.no.binds.is_empty() {
        return Err(err("R2_PLAN_SHAPE", s));
    }
    if words > MAX_LITERAL_WORDS {
        return Err(err("R_IR_LITERAL", s));
    }
    let a = budget.region(&p.pre, sig, caps, l.legacy)?;
    for i in [p.left, p.right] {
        if !control::scalar_desc(reg(&p.pre.inst, i, s)?.desc) {
            return Err(err("R2_PREDICATE_TYPE", s));
        }
    }
    let pre = control::output(&p.pre)?;
    if pre.contains_key("lt") {
        return Err(err(
            "R_A03_PREDICATE_SHADOW",
            Span {
                start: s.start,
                end: s.start + 2,
            },
        ));
    }
    let b = budget.region(&p.yes, &pre, &a.outputs, l.legacy)?;
    let c = budget.region(&p.no, &pre, &a.outputs, l.legacy)?;
    let join = control::joined(
        &control::output(&p.yes)?,
        &control::output(&p.no)?,
        l.legacy,
        s,
    )?;
    if join != p.join || p.post.inputs != control::vector(&join) {
        return Err(err("R2_JOIN_SIGNATURE", s));
    }
    let join_caps: Caps = join
        .keys()
        .map(|name| (name.clone(), b.outputs[name].max(c.outputs[name])))
        .collect();
    let d = budget.region(&p.post, &join, &join_caps, l.legacy)?;
    if budget.retained > l.resident.min(ViewLimits::default().resident) {
        return Err(err("R3_RESIDENT_LIMIT", ROOT));
    }
    let mut legacy = Estimate {
        work: 0,
        payload: 0,
    };
    for r in [&a, &b, &c, &d] {
        legacy.work = checked_add(legacy.work, r.estimate.work, s)?;
        legacy.payload = checked_add(legacy.payload, r.estimate.payload, s)?;
    }
    let work = checked_add(checked_add(legacy.work, budget.view_work, s)?, 4, s)?;
    let payload = checked_add(
        checked_add(legacy.payload, budget.retained, s)?,
        response,
        s,
    )?;
    if work > l.legacy.work {
        return Err(err("R_WORK_LIMIT", ROOT));
    }
    if payload > l.legacy.payload {
        return Err(err("R_PAYLOAD_LIMIT", ROOT));
    }
    Ok(Admission {
        regions: [a, b, c, d],
        estimate: ViewEstimate {
            legacy,
            retained_dense_bound: budget.retained,
            adapter_peak: 0,
            work,
            payload,
        },
        literal_bytes: budget.literal_bytes,
        output_bytes: budget.output_bytes,
        join_caps,
    })
}
fn boundary(base: &Session, expected: &Sig, caps: &Caps, l: Limits, s: Span, k: usize) -> R<()> {
    let (sig, actual_caps) = actual(base, l).map_err(|mut f| {
        f.kernels_started = k;
        f
    })?;
    if sig != *expected || !caps.keys().eq(actual_caps.keys()) {
        return Err(failure("R2_RUNTIME_JOIN", s, k));
    }
    if caps.iter().any(|(n, cap)| actual_caps[n] > *cap) {
        return Err(failure("R3_BACKING_BOUND", s, k));
    }
    Ok(())
}
struct Execution<'a, P> {
    staged: Session,
    state: EvalState,
    l: Limits,
    count: usize,
    stats: [usize; 4],
    probe: &'a mut P,
}
impl<P: FnMut(Checkpoint, usize) -> bool> Execution<'_, P> {
    #[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)]    fn region(&mut self, p: &Plan, r: &Region, at: usize) -> R<Vec<Arc<Value>>> {
        let l = self.l;
        let outcome = execute_numeric_region(
            RegionRun {
                plan: p,
                limits: l,
                estimate: r.estimate,
                bounds: &r.bounds,
                prior: self.count,
                lifetime: RegisterLifetime::Retain, #[cfg(feature = "runtime-mixed-csc-experimental")] csc:None, #[cfg(feature = "runtime-mixed-array-experimental")] array:None,
            },
            &mut self.state,
            std::slice::from_mut(&mut self.staged),
            |_, k| (self.probe)(Checkpoint::Kernel, k),
            std::convert::identity,
            |_, _, _| Ok(()),
            |active, (), total| {
                boundary(&active[0], &control::output(p)?, &r.outputs, l, ROOT, total)
            },
        )?;
        self.count = outcome.total_kernels;
        self.stats[at] = outcome.kernels;
        Ok(outcome.registers.expect("retaining branch region"))
    }

    fn check(&mut self, point: Checkpoint, s: Span) -> R<()> {
        control::check(self.probe, point, s, self.count)
    }
}
pub(super) fn execute_native(
    p: &BranchPlan,
    base: &mut Session,
    l: ViewLimits,
    response: u64,
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
) -> R<(ViewReceipt, BranchStats)> {
    execute_native_retaining(p, base, l, response, None, probe)
}
pub(super) fn execute_native_retaining(
    p: &BranchPlan,
    base: &mut Session,
    l: ViewLimits,
    response: u64,
    retained: Option<&mut Vec<Arc<Value>>>,
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
) -> R<(ViewReceipt, BranchStats)> {
    execute_native_retaining_enclosed(p, base, l, response, retained, None, probe)
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
fn execute_native_legacy_reference(
    p: &BranchPlan,
    base: &mut Session,
    l: ViewLimits,
    response: u64,
    retained: Option<&mut Vec<Arc<Value>>>,
    parent: Option<EnclosingWitness>,
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
) -> R<(ViewReceipt, BranchStats)> {
    control::check(probe, Checkpoint::Entry, p.span, 0)?;
    let mut pending = retained.is_some().then(Vec::new);
    let a = admit(p, base, l, response)?;
    control::verify_branch_witness(p)?;
    verify_control_witness(p.control_witness, p.seal)?;
    verify_enclosing_witness(parent)?;
    let mut x = Execution {
        staged: Session {
            bindings: base.bindings.clone(),
        },
        state: EvalState {
            bounds: vec![],
            resident: l.resident,
            storage: StorageReceipt::default(),
            sparse: None,
        },
        l: l.legacy,
        count: 0,
        stats: [0; 4],
        probe,
    };
    let regs = x.region(&p.pre, &a.regions[0], 0)?;
    x.check(Checkpoint::BeforePredicate, p.span)?;
    let taken = (|| {
        Ok::<_, Failure>(
            control::scalar(&regs[p.left], p.span)? < control::scalar(&regs[p.right], p.span)?,
        )
    })()
    .map_err(|mut f| {
        f.kernels_started = x.count;
        f
    })?;
    x.check(Checkpoint::AfterPredicate, p.span)?;
    if let Some(keep) = pending.as_mut() {
        keep.extend(regs.iter().cloned());
    }
    drop(regs);
    let at = if taken { 1 } else { 2 };
    let regs = x.region(if taken { &p.yes } else { &p.no }, &a.regions[at], at)?;
    if let Some(keep) = pending.as_mut() {
        keep.extend(regs);
    }

    boundary(&x.staged, &p.join, &a.join_caps, x.l, p.span, x.count)?;
    let regs = x.region(&p.post, &a.regions[3], 3)?;
    if let Some(keep) = pending.as_mut() {
        keep.extend(regs);
    }
    x.check(Checkpoint::BeforeCommit, p.span)?;
    if let (Some(target), Some(mut entries)) = (retained, pending) {
        target
            .try_reserve(entries.len())
            .map_err(|_| failure("R_PAYLOAD_LIMIT", p.span, x.count))?;
        target.append(&mut entries);
    }
    base.bindings = x.staged.bindings;
    Ok((
        ViewReceipt {
            legacy: Receipt {
                estimate: a.estimate.legacy,
                kernels: x.count,
                constructors: 0,
                csr_adapter_builds: 0,
                products: 0,
            },
            estimate: a.estimate,
            storage: x.state.storage,
            sparse: None,
        },
        BranchStats {
            taken_then: taken,
            kernels: x.stats,
            literal_bytes: a.literal_bytes,
            output_bytes: a.output_bytes,
        },
    ))
}

#[cfg(test)]
fn compare_trusted_native_branch(
    candidate: &BranchPlan,
    source: &str,
    base: &Session,
    l: ViewLimits,
) -> crate::runtime_foundation::trusted_compare::CompareResult {
    use crate::runtime_foundation::trusted_compare::{
        Comparison, MismatchKind::*, mismatch, require,
    };
    let route = "branch";
    require(
        candidate.source.as_bytes() == source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(candidate.version == 7, Profile, route, None)?;
    let expected =
        compile_native(source, base, l).map_err(|_| mismatch(TrustedCompile, route, None))?;
    let mut comparison = Comparison::default();
    control::compare_branch_structure(
        candidate,
        &expected,
        l.legacy.value,
        route,
        &mut comparison,
    )?;
    comparison.finish()
}

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
#[derive(Debug)]
struct C1Admission {
    inner: Admission,
    origin: super::c1::AdmissionOrigin,
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
impl std::ops::Deref for C1Admission {
    type Target = Admission;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
fn c1_admit_actual(p: &BranchPlan, base: &Session, l: ViewLimits, response: u64) -> R<C1Admission> {
    Ok(C1Admission {
        inner: admit(p, base, l, response)?,
        origin: super::c1::AdmissionOrigin::Actual,
    })
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
fn c1_admit_declared(p: &BranchPlan, sig: &Sig, caps: &Caps, l: ViewLimits) -> R<C1Admission> {
    Ok(C1Admission {
        inner: admit_declared(p, sig, caps, l)?,
        origin: super::c1::AdmissionOrigin::Declared,
    })
}

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
fn project_c1_branch<'a>(
    p: &'a BranchPlan,
    a: &'a C1Admission,
    l: ViewLimits,
    scope: super::c1::QuoteScope,
) -> super::c1::C1Result<super::c1::Graph<'a>> {
    use super::c1::*;
    let plans = [&p.pre, &p.yes, &p.no, &p.post];
    let scopes = [
        plan_scopes(plans[0])?,
        plan_scopes(plans[1])?,
        plan_scopes(plans[2])?,
        plan_scopes(plans[3])?,
    ];
    let entry = scopes[0].0.clone();
    let output = scopes[3].1.clone();
    let blocks = super::c2::branch_directory(p.span, p.left, p.right)
        .into_iter()
        .map(|m| {
            let i = m.id.step;
            let term = match m.term {
                super::c2::Terminator::Lt { left, right } => Term::Lt { left, right },
                super::c2::Terminator::Jump => Term::Jump,
                super::c2::Terminator::Finish => Term::Finish,
                super::c2::Terminator::LoopHead { .. }
                | super::c2::Terminator::Latch
                | super::c2::Terminator::Call { .. }
                | super::c2::Terminator::Return
                | super::c2::Terminator::FrameLt { .. }
                | super::c2::Terminator::Identity
                | super::c2::Terminator::PureLatch => {
                    return Err(refuse("C1_ROLE", Some(m.id)));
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
            Ok(Block::new(
                m.id,
                m.role,
                m.span,
                scopes[i].clone(),
                Some(plans[i]),
                term,
                edges,
            ))
        })
        .collect::<C1Result<Vec<_>>>()?;
    let mut contexts = Vec::with_capacity(4);
    for (i, (plan, q)) in [&p.pre, &p.yes, &p.no, &p.post]
        .into_iter()
        .zip(&a.regions)
        .enumerate()
    {
        contexts.push(RegionContext::from_quote(
            id(0, i),
            0,
            i,
            plan,
            Retention::Retain,
            QuoteOrigin {
                estimate: &q.estimate,
                bounds: &q.bounds,
                outputs: &q.outputs,
                expected_output: None,
                work: None,
                generated: None,
                guard: None,
            },
        )?);
    }
    let r = a
        .estimate
        .payload
        .checked_sub(a.estimate.legacy.payload)
        .and_then(|v| v.checked_sub(a.estimate.retained_dense_bound))
        .ok_or(refuse("C1_QUOTE", None))?;
    let g = Graph {
        route: Route::Branch,
        source: p.source.as_ref(),
        source_digest: p.source_digest,
        seal: p.seal,
        witness: p.control_witness,
        version: p.version,
        profile: GemmProfile::OrdinaryF64V1,
        scope,
        limits: LimitRecord::new(l.legacy, l.resident, None),
        aggregate: Aggregate {
            b: a.estimate.retained_dense_bound,
            w: a.estimate.work,
            p: a.estimate.payload,
            r,
            detail: AggregateDetail::Branch {
                estimate: &a.estimate,
                literals: a.literal_bytes,
                generated: a.output_bytes,
                origin: &a.origin,
            },
        },
        entry_caps: contexts[0].input_caps.clone(),
        boundary_caps: BoundaryCaps::Branch {
            join: &p.join,
            caps: &a.join_caps,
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

// Small immutable borrowed directory: no source, Value or quote copy, no heap graph.
struct BranchView<'a> {
    plan: &'a BranchPlan,
    admitted: &'a Admission,
    directory: [super::c2::BlockMeta; 4],
}
impl<'a> BranchView<'a> {
    fn new(plan: &'a BranchPlan, admitted: &'a Admission) -> Self {
        Self {
            plan,
            admitted,
            directory: super::c2::branch_directory(plan.span, plan.left, plan.right),
        }
    }
}
impl super::c2::GraphView for BranchView<'_> {
    type Quote = Region;
    fn root_ok(&self) -> bool {
        true
    }
    fn node(
        &self,
        pc: super::c2::BlockId,
    ) -> super::c2::ControlResult<super::c2::Node<'_, Region>> {
        use super::c2::fault;
        if pc.def != 0 {
            return Err(fault("C2_PC", Some(pc)));
        }
        let meta = *self
            .directory
            .get(pc.step)
            .ok_or(fault("C2_PC", Some(pc)))?;
        let p = [
            &self.plan.pre,
            &self.plan.yes,
            &self.plan.no,
            &self.plan.post,
        ];
        let plan = *p.get(pc.step).ok_or(fault("C2_PC", Some(pc)))?;
        let quote = self
            .admitted
            .regions
            .get(pc.step)
            .ok_or(fault("C2_CONTEXT", Some(pc)))?;
        Ok(super::c2::Node::new(
            meta,
            Some(super::c2::RegionRef { plan, quote }),
        ))
    }
}
struct BranchHooks<'a, 'b, 'c, P> {
    plan: &'a BranchPlan,
    admitted: &'a Admission,
    execution: Execution<'b, P>,
    base: &'c mut Session,
    retained: Option<&'c mut Vec<Arc<Value>>>,
    pending: Option<Vec<Arc<Value>>>,
    held_arm: Option<Vec<Arc<Value>>>,
    held_post: Option<Vec<Arc<Value>>>,
    taken: Option<bool>,
}
impl<P: FnMut(Checkpoint, usize) -> bool> super::c2::Hooks for BranchHooks<'_, '_, '_, P> {
    type Quote = Region;
    type RouteError = Failure;
    type Bank = Vec<Arc<Value>>;
    type Output = (ViewReceipt, BranchStats);
    #[cfg(any(
        all(test, feature = "runtime-foundation-experimental"),
        feature = "runtime-mixed-host-experimental"
    ))]
    fn kernels(&self) -> usize {
        self.execution.count
    }
    fn region(
        &mut self,
        b: &super::c2::Node<'_, Region>,
        _visit: super::c2::Visit,
    ) -> super::c2::Result<Self::Bank> {
        use super::c2::internal;
        let m = &b.meta;
        let r = b
            .region
            .as_ref()
            .ok_or(internal("C2_CONTEXT", Some(m.id)))?;
        let at = m.id.step;
        let q = self
            .admitted
            .regions
            .get(at)
            .ok_or(internal("C2_CONTEXT", Some(m.id)))?;
        let plans = [
            &self.plan.pre,
            &self.plan.yes,
            &self.plan.no,
            &self.plan.post,
        ];
        if m.id.def != 0
            || !std::ptr::eq(r.quote, q)
            || !plans.get(at).is_some_and(|p| std::ptr::eq(*p, r.plan))
        {
            return Err(internal("C2_QUOTE", Some(m.id)));
        }
        Ok(self.execution.region(r.plan, r.quote, at)?)
    }
    fn predicate(
        &mut self,
        b: &super::c2::BlockMeta,
        left: usize,
        right: usize,
        bank: Self::Bank,
    ) -> super::c2::Result<bool> {
        use super::c2::internal;
        let s = self.plan.span;
        if b.span != Some(s) || self.taken.is_some() {
            return Err(internal("C2_PREDICATE", Some(b.id)));
        }
        let x = &mut self.execution;
        x.check(Checkpoint::BeforePredicate, s)?;
        let lv = bank.get(left).ok_or(internal("C2_PREDICATE", Some(b.id)))?;
        let rv = bank
            .get(right)
            .ok_or(internal("C2_PREDICATE", Some(b.id)))?;
        let taken = (|| Ok::<_, Failure>(control::scalar(lv, s)? < control::scalar(rv, s)?))()
            .map_err(|mut f| {
                f.kernels_started = x.count;
                f
            })?;
        x.check(Checkpoint::AfterPredicate, s)?;
        if let Some(keep) = self.pending.as_mut() {
            keep.extend(bank.iter().cloned());
        }
        drop(bank);
        self.taken = Some(taken);
        Ok(taken)
    }
    fn jump(&mut self, b: &super::c2::BlockMeta, bank: Self::Bank) -> super::c2::Result<()> {
        if self.held_arm.is_some() {
            return Err(super::c2::internal("C2_RETENTION", Some(b.id)));
        }
        if let Some(keep) = self.pending.as_mut() {
            keep.extend(bank);
        } else {
            self.held_arm = Some(bank);
        }
        let x = &self.execution;
        boundary(
            &x.staged,
            &self.plan.join,
            &self.admitted.join_caps,
            x.l,
            self.plan.span,
            x.count,
        )?;
        Ok(())
    }
    fn finish(
        &mut self,
        b: &super::c2::BlockMeta,
        bank: Self::Bank,
    ) -> super::c2::Result<Self::Output> {
        use super::c2::internal;
        let taken = self.taken.ok_or(internal("C2_FINISH", Some(b.id)))?;
        if self.held_post.is_some() || self.retained.is_some() != self.pending.is_some() {
            return Err(internal("C2_RETENTION", Some(b.id)));
        }
        if let Some(keep) = self.pending.as_mut() {
            keep.extend(bank);
        } else {
            self.held_post = Some(bank);
        }
        let x = &mut self.execution;
        let a = self.admitted;
        let s = self.plan.span;
        x.check(Checkpoint::BeforeCommit, s)?;
        if let (Some(target), Some(mut entries)) = (self.retained.take(), self.pending.take()) {
            target
                .try_reserve(entries.len())
                .map_err(|_| failure("R_PAYLOAD_LIMIT", s, x.count))?;
            target.append(&mut entries);
        }
        self.base.bindings = std::mem::take(&mut x.staged.bindings);
        Ok((
            ViewReceipt {
                legacy: Receipt {
                    estimate: a.estimate.legacy,
                    kernels: x.count,
                    constructors: 0,
                    csr_adapter_builds: 0,
                    products: 0,
                },
                estimate: a.estimate,
                storage: x.state.storage,
                sparse: None,
            },
            BranchStats {
                taken_then: taken,
                kernels: x.stats,
                literal_bytes: a.literal_bytes,
                output_bytes: a.output_bytes,
            },
        ))
    }
}
pub(super) fn execute_native_retaining_enclosed(
    p: &BranchPlan,
    base: &mut Session,
    l: ViewLimits,
    response: u64,
    retained: Option<&mut Vec<Arc<Value>>>,
    parent: Option<EnclosingWitness>,
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
) -> R<(ViewReceipt, BranchStats)> {
    use super::c2::Error;
    control::check(probe, Checkpoint::Entry, p.span, 0)?;
    let pending = retained.is_some().then(Vec::new);
    let admitted = admit(p, base, l, response)?;
    control::verify_branch_witness(p)?;
    verify_control_witness(p.control_witness, p.seal)?;
    verify_enclosing_witness(parent)?;
    let g = BranchView::new(p, &admitted);
    let execution = Execution {
        staged: Session {
            bindings: base.bindings.clone(),
        },
        state: EvalState {
            bounds: vec![],
            resident: l.resident,
            storage: StorageReceipt::default(),
            sparse: None,
        },
        l: l.legacy,
        count: 0,
        stats: [0; 4],
        probe,
    };
    let mut h = BranchHooks {
        plan: p,
        admitted: &admitted,
        execution,
        base,
        retained,
        pending,
        held_arm: None,
        held_post: None,
        taken: None,
    };
    match super::c2::drive(&g, &mut h) {
        Ok(v) => Ok(v),
        Err(Error::Legacy(e)) => Err(e),
        Err(Error::Internal(mut e)) => {
            e.kernels = h.execution.count;
            #[cfg(all(test, feature = "runtime-foundation-experimental"))]
            super::c2::observer::fault(e);
            let _ = (e.code, e.block); // private invariant only; no new public code or fallback
            Err(failure("R2_IDENTITY", p.span, e.kernels))
        }
    }
}

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
#[allow(clippy::too_many_arguments)]
fn execute_c2_branch(
    p: &BranchPlan,
    base: &mut Session,
    l: ViewLimits,
    response: u64,
    retained: Option<&mut Vec<Arc<Value>>>,
    parent: Option<EnclosingWitness>,
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
    trace: &mut Vec<super::c2::Transition>,
) -> super::c2::Result<(ViewReceipt, BranchStats)> {
    use super::c2::{self, Error};
    if !trace.is_empty() {
        return Err(c2::internal("C2_TRACE", None));
    }
    c2::observer::start();
    let result = execute_native_retaining_enclosed(p, base, l, response, retained, parent, probe);
    let cap = c2::observer::take();
    *trace = cap.events;
    if let Some(f) = cap.fault {
        return Err(Error::Internal(f));
    }
    result.map_err(Error::Legacy)
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub(super) fn csc_backing_floor(d: Desc, s: Span) -> R<u64> {
    if d.kind != Kind::CscF64 || d.shape.axes().len() != 2 {
        return Err(err("R_PLAN_PROFILE", s));
    }
    let ptr = checked_mul(checked_add(d.dims().1, 1, s)?, 8, s)?;
    checked_add(ptr, checked_mul(d.nnz, 16, s)?, s)
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "runtime-foundation-experimental")]
    mod c2_public {
        use super::super::*;
        use crate::runtime_foundation::views_runtime::{
            c1::{self, EdgeRole, Role},
            c2::{self, Error, Phase, Transition},
            region_execution::observer::{self, Counts},
        };
        const A: &str = "if lt(X,T);Y=gemm_f64(X,[2]);Y=gemm_f64(Y,[3]);else;Y=X;end;";
        const B: &str = "Y=gemm_f64(X,[2]);Y=X;if lt(Y,T);Z=Y;else;Z=T;end;";
        fn scalar(x: f64) -> Arc<Value> {
            let v = Limits::default().value;
            Arc::new(
                Value::from_owned_dense_f64(Shape::new(&[1, 1], v).unwrap(), vec![x], v).unwrap(),
            )
        }
        fn seed(t: f64) -> Session {
            Session {
                bindings: [("T".into(), scalar(t)), ("X".into(), scalar(2.))].into(),
            }
        }
        fn raw(v: &Value) -> u64 {
            v.dense_f64_at(&[0, 0]).unwrap().to_bits()
        }
        fn sp(start: usize, end: usize) -> Span {
            Span { start, end }
        }
        fn limits(b: bool) -> ViewLimits {
            let (resident, work, payload) = if b { (32, 15, 464) } else { (48, 26, 432) };
            ViewLimits {
                resident,
                legacy: Limits {
                    work,
                    payload,
                    ..Limits::default()
                },
            }
        }
        type Check = (Checkpoint, usize, Span, usize);
        fn pair(a: &mut Vec<Check>, before: usize, after: usize, s: Span, e: usize) {
            a.extend([
                (Checkpoint::Kernel, before, s, e),
                (Checkpoint::Kernel, after, s, e),
            ]);
        }
        // Independent public old prereg's exact ordinal schedule, including both polls per instruction.
        fn checkpoints(b: bool, taken: bool) -> Vec<Check> {
            use Checkpoint::*;
            let p = if b { sp(25, 32) } else { sp(3, 10) };
            let mut a = vec![(Entry, 0, p, 0)];
            for _ in 0..2 {
                pair(&mut a, 0, 0, ROOT, 1);
            }
            if b {
                pair(&mut a, 0, 1, sp(13, 16), 1);
                pair(&mut a, 1, 2, sp(2, 17), 1);
            }
            let k = if b { 2 } else { 0 };
            a.extend([(BeforePredicate, k, p, 2), (AfterPredicate, k, p, 2)]);
            for _ in 0..if b { 3 } else { 2 } {
                pair(&mut a, k, k, ROOT, 3);
            }
            if !b && taken {
                pair(&mut a, 0, 1, sp(24, 27), 3);
                pair(&mut a, 1, 2, sp(13, 28), 3);
                pair(&mut a, 2, 3, sp(42, 45), 3);
                pair(&mut a, 3, 4, sp(31, 46), 3);
            }
            let k = if !b && taken { 4 } else { k };
            for _ in 0..if b { 4 } else { 3 } {
                pair(&mut a, k, k, ROOT, 5);
            }
            a.push((BeforeCommit, k, p, 6));
            a
        }
        fn row(
            phase: Phase,
            step: usize,
            kernels: usize,
            e: Option<(EdgeRole, usize)>,
        ) -> Transition {
            let role = [Role::BranchPre, Role::Then, Role::Else, Role::BranchPost][step];
            Transition {
                phase,
                block: c1::id(0, step),
                role,
                edge: e.map(|x| x.0),
                next: e.map(|x| c1::id(0, x.1)),
                kernels,
                depth: 1,
            }
        }
        fn expected(b: bool, taken: bool) -> Vec<Transition> {
            let a = if taken { 1 } else { 2 };
            let k = if b { 2 } else { 0 };
            let end = if !b && taken { 4 } else { k };
            let edge = if taken {
                EdgeRole::True
            } else {
                EdgeRole::False
            };
            use Phase::*;
            vec![
                row(Dispatch, 0, 0, None),
                row(RegionComplete, 0, k, None),
                row(Edge, 0, k, Some((edge, a))),
                row(Dispatch, a, k, None),
                row(RegionComplete, a, end, None),
                row(Edge, a, end, Some((EdgeRole::Jump, 3))),
                row(Dispatch, 3, end, None),
                row(RegionComplete, 3, end, None),
                row(Finish, 3, end, None),
            ]
        }
        struct Run {
            result: R<(ViewReceipt, BranchStats)>,
            count: Counts,
            trace: Vec<Transition>,
            probes: Vec<(Checkpoint, usize)>,
            base: Session,
            keep: Vec<Arc<Value>>,
        }
        fn run(
            p: &BranchPlan,
            t: f64,
            retain: bool,
            l: ViewLimits,
            stop: Option<usize>,
            candidate: bool,
        ) -> Run {
            let mut base = seed(t);
            let original = base.bindings.clone();
            let sentinel = scalar(99.);
            let mut keep = vec![sentinel.clone()];
            let mut trace = vec![];
            let mut probes = vec![];
            observer::take();
            take_compiler_observations();
            take_control_issues();
            take_source_ownership_count();
            let mut probe = |c, k| {
                let i = probes.len();
                probes.push((c, k));
                stop == Some(i)
            };
            let target = retain.then_some(&mut keep);
            let result = if candidate {
                match execute_c2_branch(p, &mut base, l, 0, target, None, &mut probe, &mut trace) {
                    Ok(v) => Ok(v),
                    Err(Error::Legacy(e)) => Err(e),
                    Err(Error::Internal(e)) => panic!("C2 HOLD {e:?}"),
                }
            } else {
                execute_native_legacy_reference(p, &mut base, l, 0, target, None, &mut probe)
            };
            let count = observer::take();
            assert_eq!(count.entries, count.evals);
            assert_eq!(take_compiler_observations(), (0, 0, count.evals));
            assert_eq!(take_control_issues(), 0);
            assert_eq!(take_source_ownership_count(), 0);
            assert!(trace.len() <= 9);
            assert!(Arc::ptr_eq(&keep[0], &sentinel));
            for (n, v) in &original {
                assert!(Arc::ptr_eq(v, &base.bindings[n]));
                assert!(v.shares_dense_backing(&base.bindings[n]));
            }
            if result.is_err() {
                assert!(base.bindings.keys().eq(original.keys()));
                assert_eq!(keep.len(), 1);
            }
            if !retain {
                assert_eq!(keep.len(), 1);
            }
            Run {
                result,
                count,
                trace,
                probes,
                base,
                keep,
            }
        }
        fn same(a: &Run, b: &Run) {
            match (&a.result, &b.result) {
                (Ok((ar, as_)), Ok((br, bs))) => {
                    assert_eq!(ar, br);
                    assert_eq!(
                        (
                            as_.taken_then,
                            as_.kernels,
                            as_.literal_bytes,
                            as_.output_bytes
                        ),
                        (bs.taken_then, bs.kernels, bs.literal_bytes, bs.output_bytes)
                    );
                }
                (Err(x), Err(y)) => assert_eq!(x, y),
                _ => panic!("legacy/candidate status mismatch"),
            }
            assert_eq!(a.count, b.count);
            assert_eq!(a.probes, b.probes);
            assert!(a.base.bindings.keys().eq(b.base.bindings.keys()));
            assert_eq!(a.keep.len(), b.keep.len());
            let x: Vec<_> = a.base.bindings.values().chain(&a.keep).collect();
            let y: Vec<_> = b.base.bindings.values().chain(&b.keep).collect();
            for i in 0..x.len() {
                assert_eq!(raw(x[i]), raw(y[i]));
                for j in 0..x.len() {
                    assert_eq!(Arc::ptr_eq(x[i], x[j]), Arc::ptr_eq(y[i], y[j]));
                    assert_eq!(
                        x[i].shares_dense_backing(x[j]),
                        y[i].shares_dense_backing(y[j])
                    );
                }
            }
        }
        fn success(r: &mut Run, b: bool, taken: bool, retained: bool) {
            let (receipt, st) = r.result.as_ref().unwrap();
            let ks = if b {
                [2, 0, 0, 0]
            } else if taken {
                [0, 4, 0, 0]
            } else {
                [0; 4]
            };
            assert_eq!(
                (st.taken_then, st.kernels, receipt.legacy.kernels),
                (taken, ks, ks.iter().sum::<usize>())
            );
            assert_eq!(r.count.entries, 3);
            assert_eq!(r.count.bindings, 3);
            let q = limits(b);
            assert_eq!(
                (
                    receipt.estimate.retained_dense_bound,
                    receipt.estimate.work,
                    receipt.estimate.payload
                ),
                (q.resident, q.legacy.work, q.legacy.payload)
            );
            if b {
                assert!(Arc::ptr_eq(&r.base.bindings["Y"], &r.base.bindings["X"]));
                assert!(Arc::ptr_eq(
                    &r.base.bindings["Z"],
                    &r.base.bindings[if taken { "X" } else { "T" }]
                ));
            } else {
                assert_eq!(
                    raw(&r.base.bindings["Y"]),
                    (if taken { 12f64 } else { 2f64 }).to_bits()
                );
                assert_eq!(
                    Arc::ptr_eq(&r.base.bindings["Y"], &r.base.bindings["X"]),
                    !taken
                );
            }
            if retained {
                assert_eq!(r.keep.len(), if b || taken { 12 } else { 8 });
                assert!(Arc::ptr_eq(
                    r.keep.last().unwrap(),
                    &r.base.bindings[if b { "Z" } else { "Y" }]
                ));
                if b || taken {
                    let v = &r.keep[if b { 4 } else { 6 }];
                    assert_eq!(raw(v), 4f64.to_bits());
                    let weak = Arc::downgrade(v);
                    let Value::Dense(d) = v.as_ref() else {
                        panic!("expected dense intermediate")
                    };
                    let dense = Arc::downgrade(d);
                    r.keep.clear();
                    assert_eq!(weak.strong_count(), 0);
                    assert_eq!(dense.strong_count(), 0);
                }
            }
        }
        #[test]
        fn runtime_a03e0c_c3_compact_c1_same_actual_step() {
            use c2::GraphView;
            for b in [false, true] {
                let l = limits(b);
                let p = compile_native(if b { B } else { A }, &seed(3.), ViewLimits::default())
                    .unwrap();
                for t in [3., 2.] {
                    let mut base = seed(t);
                    let mut keep = vec![scalar(99.)];
                    let mut probes = vec![];
                    let mut probe = |c, k| {
                        probes.push((c, k));
                        false
                    };
                    observer::take();
                    take_compiler_observations();
                    take_control_issues();
                    take_source_ownership_count();
                    control::check(&mut probe, Checkpoint::Entry, p.span, 0).unwrap();
                    let a = c1_admit_actual(&p, &base, l, 0).unwrap();
                    control::verify_branch_witness(&p).unwrap();
                    verify_control_witness(p.control_witness, p.seal).unwrap();
                    verify_enclosing_witness(None).unwrap();
                    let g = project_c1_branch(&p, &a, l, c1::QuoteScope::actual()).unwrap();
                    let compact = BranchView::new(&p, &a);
                    let rich = c2::C1View::new(&g, &a.regions);
                    for i in 0..4 {
                        let q = compact.node(c1::id(0, i)).unwrap();
                        let r = rich.node(c1::id(0, i)).unwrap();
                        assert_eq!(q.meta, r.meta);
                        let q = q.region.unwrap();
                        let r = r.region.unwrap();
                        assert!(std::ptr::eq(q.plan, r.plan));
                        assert!(std::ptr::eq(q.quote, r.quote));
                        assert!(std::ptr::eq(r.quote, &a.regions[i]));
                        let c = &g.contexts[i];
                        assert_eq!(c.estimate, r.quote.estimate);
                        assert!(std::ptr::eq(c.bounds, r.quote.bounds.as_slice()));
                        assert!(std::ptr::eq(c.outputs, &r.quote.outputs));
                    }
                    let execution = Execution {
                        staged: Session {
                            bindings: base.bindings.clone(),
                        },
                        state: EvalState {
                            bounds: vec![],
                            resident: l.resident,
                            storage: StorageReceipt::default(),
                            sparse: None,
                        },
                        l: l.legacy,
                        count: 0,
                        stats: [0; 4],
                        probe: &mut probe,
                    };
                    let mut h = BranchHooks {
                        plan: &p,
                        admitted: &a,
                        execution,
                        base: &mut base,
                        retained: Some(&mut keep),
                        pending: Some(Vec::new()),
                        held_arm: None,
                        held_post: None,
                        taken: None,
                    };
                    c2::observer::start();
                    let result = c2::drive(&rich, &mut h).unwrap();
                    let cap = c2::observer::take();
                    assert!(cap.fault.is_none());
                    drop(h);
                    let count = observer::take();
                    assert_eq!(count.entries, 3);
                    assert_eq!(take_compiler_observations(), (0, 0, 3));
                    assert_eq!(take_control_issues(), 0);
                    assert_eq!(take_source_ownership_count(), 0);
                    let rich = Run {
                        result: Ok(result),
                        count,
                        trace: cap.events,
                        probes,
                        base,
                        keep,
                    };
                    let actual = run(&p, t, true, l, None, true);
                    same(&rich, &actual);
                    assert_eq!(rich.trace, actual.trace);
                    assert_eq!(actual.trace, expected(b, t == 3.));
                }
            }
        }

        #[test]
        fn runtime_a03e0c_c2_public_actual_dispatch_and_all_ordinals() {
            let mut successes = 0;
            let mut cancels = 0;
            for b in [false, true] {
                let l = limits(b);
                let p = compile_native(if b { B } else { A }, &seed(3.), ViewLimits::default())
                    .unwrap();
                for (t, taken) in [(3., true), (2., false)] {
                    for retain in [false, true] {
                        let checks = checkpoints(b, taken);
                        let transitions = expected(b, taken);
                        let mut old = run(&p, t, retain, l, None, false);
                        let mut new = run(&p, t, retain, l, None, true);
                        same(&old, &new);
                        assert_eq!(
                            new.probes,
                            checks.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>()
                        );
                        assert_eq!(new.trace, transitions);
                        success(&mut old, b, taken, retain);
                        success(&mut new, b, taken, retain);
                        successes += 1;
                        for (i, (c, k, s, ne)) in checks.iter().copied().enumerate() {
                            let old = run(&p, t, retain, l, Some(i), false);
                            let new = run(&p, t, retain, l, Some(i), true);
                            same(&old, &new);
                            assert_eq!(new.result.unwrap_err(), failure("R_CANCELLED", s, k));
                            assert_eq!(new.probes.len(), i + 1);
                            assert_eq!(new.probes.last(), Some(&(c, k)));
                            let nt = match ne {
                                0 => 0,
                                1 => 1,
                                2 => 2,
                                3 => 4,
                                5 => 7,
                                6 => 8,
                                _ => panic!("frozen prefix"),
                            };
                            assert_eq!(new.trace, transitions[..nt]);
                            cancels += 1;
                        }
                    }
                }
            }
            assert_eq!((successes, cancels), (8, 192));
        }
        #[test]
        fn runtime_a03e0c_c2_public_early_limits_and_cursor_guards() {
            for b in [false, true] {
                let l = limits(b);
                let seed = seed(3.);
                let p =
                    compile_native(if b { B } else { A }, &seed, ViewLimits::default()).unwrap();
                let a = c1_admit_actual(&p, &seed, l, 0).unwrap();
                let g = project_c1_branch(&p, &a, l, c1::QuoteScope::actual()).unwrap();
                observer::take();
                take_compiler_observations();
                take_control_issues();
                take_source_ownership_count();
                c2::assert_cursor_guards(&g);
                assert_eq!(observer::take(), Counts::default());
                assert_compiler_replay(0);
                assert_eq!(take_control_issues(), 0);
                for (lim, kind) in [
                    (
                        ViewLimits {
                            resident: l.resident - 1,
                            ..l
                        },
                        "R3_RESIDENT_LIMIT",
                    ),
                    (
                        ViewLimits {
                            legacy: Limits {
                                work: l.legacy.work - 1,
                                ..l.legacy
                            },
                            ..l
                        },
                        "R_WORK_LIMIT",
                    ),
                    (
                        ViewLimits {
                            legacy: Limits {
                                payload: l.legacy.payload - 1,
                                ..l.legacy
                            },
                            ..l
                        },
                        "R_PAYLOAD_LIMIT",
                    ),
                ] {
                    let old = run(&p, 3., true, lim, None, false);
                    let new = run(&p, 3., true, lim, None, true);
                    same(&old, &new);
                    assert_eq!(new.result.unwrap_err(), failure(kind, ROOT, 0));
                    assert_eq!(new.count, Counts::default());
                    assert_eq!(new.probes, [(Checkpoint::Entry, 0)]);
                    assert!(new.trace.is_empty());
                }
            }
        }
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    #[test]
    fn runtime_a03e0c_c1_quote_origin_role_and_source_owner() {
        use super::super::c1::*;
        let l = ViewLimits::default();
        let base = seed(1, l);
        let source = "if lt(X,2);Y=A;Y=A;else;Y=B;end;";
        let p = compile_native(source, &base, l).unwrap();
        let a = c1_admit_actual(&p, &base, l, 0).unwrap();
        let g = project_c1_branch(&p, &a, l, QuoteScope::actual()).unwrap();
        assert_eq!(g.contexts[1].estimate.work, g.contexts[2].estimate.work);
        assert_ne!(
            g.contexts[1].estimate.payload,
            g.contexts[2].estimate.payload
        );
        let mut bad = g.clone();
        let old = bad.contexts[1].estimate;
        bad.contexts[1].estimate = bad.contexts[2].estimate;
        bad.contexts[2].estimate = old;
        assert_eq!(bad.verify().unwrap_err().code, "C1_QUOTE");
        // Inputs identical, but copying a different real role's equal bounds is not that role's quote.
        let mut bad = g.clone();
        assert_eq!(bad.contexts[1].bounds, bad.contexts[2].bounds);
        bad.contexts[1].bounds = g.contexts[2].bounds;
        assert_eq!(bad.verify().unwrap_err().code, "C1_QUOTE");
        let p2 = compile_native(source, &base, l).unwrap();
        let a2 = c1_admit_actual(&p2, &base, l, 0).unwrap();
        let g2 = project_c1_branch(&p2, &a2, l, QuoteScope::actual()).unwrap();
        assert!(!Arc::ptr_eq(&p.source, &p2.source));
        g.compare(&g2).unwrap();
        let mut bad = g.clone();
        bad.definitions[0].blocks[1].region = Some(&p2.yes);
        assert_eq!(bad.verify().unwrap_err().code, "C1_PLAN");
        let mut bad = g.clone();
        bad.scope = QuoteScope::Declared {
            stage: Stage::Consumer,
            case: None,
        };
        assert_eq!(bad.verify().unwrap_err().code, "C1_QUOTE");
        let empty = Session::default();
        let p0 = compile_native("if lt(1,2);Y=3;else;Y=4;end;", &empty, l).unwrap();
        let actual = c1_admit_actual(&p0, &empty, l, 0).unwrap();
        let declared = c1_admit_declared(&p0, &Sig::new(), &BTreeMap::new(), l).unwrap();
        assert_eq!(actual.estimate, declared.estimate);
        assert!(project_c1_branch(&p0, &actual, l, QuoteScope::actual()).is_ok());
        assert!(
            project_c1_branch(
                &p0,
                &declared,
                l,
                QuoteScope::Declared {
                    stage: Stage::Consumer,
                    case: None
                }
            )
            .is_ok()
        );
        assert_eq!(
            project_c1_branch(
                &p0,
                &actual,
                l,
                QuoteScope::Declared {
                    stage: Stage::Consumer,
                    case: None
                }
            )
            .err()
            .unwrap()
            .code,
            "C1_QUOTE"
        );
        assert_eq!(
            project_c1_branch(&p0, &declared, l, QuoteScope::actual())
                .err()
                .unwrap()
                .code,
            "C1_QUOTE"
        );
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        g.verify().unwrap();
        g.compare(&g2).unwrap();
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
    }

    #[cfg(feature = "runtime-foundation-experimental")]
    #[test]
    fn runtime_a03e0c_c1_public_branch_projection() {
        use super::super::c1::*;
        let l = ViewLimits::default();
        let make = |n: f64| {
            let v = |x: f64| {
                Arc::new(
                    Value::from_owned_dense_f64(
                        Shape::new(&[1, 1], l.legacy.value).unwrap(),
                        vec![x],
                        l.legacy.value,
                    )
                    .unwrap(),
                )
            };
            Session {
                bindings: BTreeMap::from([("N".into(), v(n)), ("X".into(), v(7.))]),
            }
        };
        let source = "if lt(N,0);Y=X;else;Y=N;end;";
        let base = make(-1.);
        let p = compile_native(source, &base, l).unwrap();
        let a = c1_admit_actual(&p, &base, l, 0).unwrap();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let g = project_c1_branch(&p, &a, l, QuoteScope::actual()).unwrap();
        assert_eq!(
            (g.aggregate.b, g.aggregate.w, g.aggregate.p, g.aggregate.r),
            (24, 7, 312, 0)
        );
        assert_eq!(
            g.contexts
                .iter()
                .map(|c| (c.estimate.work, c.estimate.payload))
                .collect::<Vec<_>>(),
            [(3, 72), (0, 72), (0, 72), (0, 72)]
        );
        assert!(g.contexts.iter().all(|c| c.retention == Retention::Retain));
        let b = &g.definitions[0].blocks;
        assert_eq!(
            b.iter().map(|b| b.role).collect::<Vec<_>>(),
            [Role::BranchPre, Role::Then, Role::Else, Role::BranchPost]
        );
        assert_eq!(b[0].term, Term::Lt { left: 0, right: 2 });
        assert_eq!(b[0].span, Some(Span { start: 3, end: 10 }));
        assert_eq!(
            b[0].edges.iter().map(|e| e.target).collect::<Vec<_>>(),
            [id(0, 1), id(0, 2)]
        );
        assert_eq!(b[1].binds, [("Y".to_owned(), 1)]);
        assert_eq!(b[2].binds, [("Y".to_owned(), 0)]);
        assert!(b[3].region.is_some() && b[3].binds.is_empty());
        assert_eq!(b[3].region.unwrap().inst.len(), 3);
        let ins = &b[0].region.unwrap().inst[2];
        assert_eq!(ins.span, Span { start: 8, end: 9 });
        let Op::Literal(lit) = &ins.op else { panic!() };
        assert_eq!(
            lit.lanes(l.legacy.value, ins.span).unwrap()[0].to_bits(),
            0f64.to_bits()
        );
        print!("{}", g.dump().unwrap());
        for variant in 0..9 {
            let mut bad = g.clone();
            match variant {
                0 => {
                    bad.definitions[0].blocks[0].edges.pop();
                }
                1 => bad.definitions[0].blocks[0].edges[1].target = id(0, 1),
                2 => bad.definitions[0].blocks[1].edges[0].target = id(0, 99),
                3 => bad.definitions[0].blocks[3].region = None,
                4 => bad.contexts[0].retention = Retention::Drop,
                5 => bad.contexts[0].bounds = &[8, 8, 16],
                6 => bad.definitions[0].blocks[0].ordered_inputs.swap(0, 1),
                7 => bad.definitions[0].blocks[1].binds[0].1 = 0,
                8 => {
                    bad.definitions[0].blocks[0].span = Some(Span {
                        start: 0,
                        end: source.len() + 1,
                    })
                }
                _ => unreachable!(),
            }
            assert!(bad.verify().is_err(), "invalid projection {variant}");
        }
        let mut alternative = g.clone();
        alternative.definitions[0].blocks[0].term = Term::Lt { left: 2, right: 0 };
        alternative.verify().unwrap();
        assert_eq!(
            alternative.compare(&g).unwrap_err().code,
            "C1_CORRESPONDENCE"
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let p2 = compile_native(source, &base, l).unwrap();
        let a2 = c1_admit_actual(&p2, &base, l, 0).unwrap();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        assert!(!Arc::ptr_eq(&p.source, &p2.source));
        let g2 = project_c1_branch(&p2, &a2, l, QuoteScope::actual()).unwrap();
        g.compare(&g2).unwrap();
        assert_eq!(g.dump().unwrap(), g2.dump().unwrap());
        let (sig, caps) = actual(&base, l.legacy).unwrap();
        let declared = c1_admit_declared(&p, &sig, &caps, l).unwrap();
        let gd = project_c1_branch(
            &p,
            &declared,
            l,
            QuoteScope::Declared {
                stage: Stage::Consumer,
                case: None,
            },
        )
        .unwrap();
        assert!(g.compare(&gd).is_err());
        let consumer = project_c1_branch(
            &p,
            &a,
            l,
            QuoteScope::Actual {
                stage: Stage::Consumer,
                case: Some(1),
            },
        )
        .unwrap();
        assert!(g.compare(&consumer).is_err());
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let alt = compile_native("if lt(0,N);Y=X;else;Y=N;end;", &base, l).unwrap();
        let aq = c1_admit_actual(&alt, &base, l, 0).unwrap();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let ag = project_c1_branch(&alt, &aq, l, QuoteScope::actual()).unwrap();
        ag.compare(&ag).unwrap();
        assert!(g.compare(&ag).is_err());
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        for n in [-1., 0., -0.] {
            let mut v = make(n);
            let saved = v.bindings[if n < 0. { "X" } else { "N" }].clone();
            let (_, r) = execute_native(&p, &mut v, l, 0, &mut |_, _| false).unwrap();
            assert_eq!(r.taken_then, n < 0.);
            assert_eq!(r.kernels.iter().sum::<usize>(), 1);
            assert!(Arc::ptr_eq(&saved, &v.bindings["Y"]));
            assert_compiler_replay(3);
            assert_eq!(take_control_issues(), 0);
        }
    }

    use super::*;

    #[test]
    fn runtime_a03e0b2b2_trusted_native_arm_role_and_global_identity_last() {
        use crate::runtime_foundation::trusted_compare::{MismatchKind, mismatch};
        let l = ViewLimits::default();
        let mut base = seed(1, l);
        let source = "if lt(X,2);Y=A;else;Y=B;end;";
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let p = compile_native(source, &base, l).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        let mut bad = p.clone();
        std::mem::swap(&mut bad.yes, &mut bad.no);
        bad.seal = control::seal(&bad);
        bad.control_witness = Some(bad.seal);
        admit(&bad, &base, l, 0).unwrap();
        control::verify_branch_witness(&bad).unwrap();
        verify_control_witness(bad.control_witness, bad.seal).unwrap();
        compare_trusted_native_branch(&p, source, &base, l).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        assert_eq!(
            compare_trusted_native_branch(&bad, source, &base, l).unwrap_err(),
            mismatch(MismatchKind::Bindings, "branch.then", Some(0))
        );
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        let mut mixed = p.clone();
        mixed.pre.compiler_witness = None;
        mixed.no.binds[0].1 = mixed.no.inputs.iter().position(|(n, _)| n == "A").unwrap();
        assert_eq!(
            compare_trusted_native_branch(&mixed, source, &base, l).unwrap_err(),
            mismatch(MismatchKind::Bindings, "branch.else", Some(0))
        );
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        let initial = base.bindings["B"].clone();
        let (_, r) = execute_native(&bad, &mut base, l, 0, &mut |_, _| false).unwrap();
        assert!(r.taken_then);
        assert!(Arc::ptr_eq(&initial, &base.bindings["Y"]));
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
    }

    #[test]
    fn runtime_a03e0b2b1_public_whole_arm_swap_and_priority() {
        let l = ViewLimits::default();
        let mk = |n: f64| {
            let value = |x: Vec<f64>| {
                Arc::new(
                    Value::from_owned_dense_f64(
                        Shape::new(&[x.len() as u64, 1], l.legacy.value).unwrap(),
                        x,
                        l.legacy.value,
                    )
                    .unwrap(),
                )
            };
            Session {
                bindings: BTreeMap::from([
                    ("A".into(), value(vec![3., 5.])),
                    ("B".into(), value(vec![7., 11.])),
                    ("N".into(), value(vec![n])),
                ]),
            }
        };
        let mut base = mk(-1.);
        let prior = base.bindings.clone();
        take_control_issues();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile_native("if lt(N,0);Y=A;else;Y=B;end;", &base, l).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        let mut bad = p.clone();
        std::mem::swap(&mut bad.yes, &mut bad.no);
        bad.seal = control::seal(&bad);
        assert_eq!(bad.control_witness, p.control_witness);
        assert_ne!(bad.seal, p.seal);
        assert_eq!(bad.source_digest, p.source_digest);
        control::verify_branch_witness(&bad).unwrap();
        admit(&bad, &base, l, 0).unwrap();
        let mut keep = vec![prior["A"].clone()];
        assert_eq!(
            execute_native_retaining(&bad, &mut base, l, 0, Some(&mut keep), &mut |_, _| false)
                .unwrap_err(),
            err("R_IR_CONTROL_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(keep.len(), 1);
        assert!(Arc::ptr_eq(&keep[0], &prior["A"]));
        assert!(prior.iter().all(|(n, v)| Arc::ptr_eq(v, &base.bindings[n])));
        assert!(base.bindings.keys().eq(prior.keys()));
        let tight = ViewLimits { resident: 0, ..l };
        let old = admit(&bad, &base, tight, 0).unwrap_err();
        assert_eq!(
            execute_native(&bad, &mut base, tight, 0, &mut |_, _| false).unwrap_err(),
            old
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let mut mixed = bad.clone();
        mixed.yes.binds[0].1 = mixed.yes.inputs.iter().position(|(n, _)| n == "A").unwrap();
        mixed.yes.seal = fingerprint(&mixed.yes);
        mixed.seal = control::seal(&mixed);
        admit(&mixed, &base, l, 0).unwrap();
        assert_eq!(
            execute_native(&mixed, &mut base, l, 0, &mut |_, _| false).unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        mixed.yes.binds[0].0 = "Other".into();
        mixed.yes.seal = fingerprint(&mixed.yes);
        mixed.seal = control::seal(&mixed);
        let old = admit(&mixed, &base, l, 0).unwrap_err();
        assert_eq!(old.kind, "R2_JOIN_NAMES");
        assert_eq!(
            execute_native(&mixed, &mut base, l, 0, &mut |_, _| false).unwrap_err(),
            old
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(
            execute_native(&bad, &mut base, l, 0, &mut |_, _| true)
                .unwrap_err()
                .kind,
            "R_CANCELLED"
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let q = compile_native("if lt(N,0);Y=B;else;Y=A;end;", &base, l).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        assert_ne!(p.source_digest, q.source_digest);
        let duplicate = compile_native("if lt(N,0);Y=A;else;Y=B;end;", &base, l).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        assert_eq!(
            (p.seal, p.control_witness),
            (duplicate.seal, duplicate.control_witness)
        );
        assert!(!Arc::ptr_eq(&p.source, &duplicate.source));
        for (plan, n, want) in [
            (&p, -1., [3., 5.]),
            (&q, -1., [7., 11.]),
            (&duplicate, 0., [7., 11.]),
        ] {
            let mut v = mk(n);
            let (_, r) = execute_native(plan, &mut v, l, 0, &mut |_, _| false).unwrap();
            assert_eq!(r.taken_then, n < 0.);
            assert_eq!(r.kernels.iter().sum::<usize>(), 1);
            assert_eq!(
                [
                    v.bindings["Y"].dense_f64_at(&[0, 0]).unwrap().to_bits(),
                    v.bindings["Y"].dense_f64_at(&[1, 0]).unwrap().to_bits()
                ],
                want.map(f64::to_bits)
            );
            assert_compiler_replay(3);
            assert_eq!(take_control_issues(), 0);
        }
    }

    #[test]
    fn runtime_a03e0b2a_native_v7_inactive_old_precedence_and_retained_atomic() {
        let l = ViewLimits::default();
        let mut base = seed(1, l);
        let prior = base.bindings.clone();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile_native("if lt(X,2);Y=A(:,1);else;Y=A(:,2);end;", &base, l).unwrap();
        assert_compiler_issued(4);
        let mut bad = p.clone();
        let ins = bad
            .no
            .inst
            .iter_mut()
            .find(|i| matches!(i.op, Op::Column(..)))
            .unwrap();
        let Op::Column(_, col) = &mut ins.op else {
            panic!()
        };
        *col = 0;
        bad.no.seal = fingerprint(&bad.no);
        bad.seal = control::seal(&bad);
        assert_ne!(bad.no.seal, p.no.seal);
        admit(&bad, &base, l, 0).unwrap();
        let mut retained = vec![prior["A"].clone()];
        assert_eq!(
            execute_native_retaining(&bad, &mut base, l, 0, Some(&mut retained), &mut |_, _| {
                false
            })
            .unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        same(&base, &prior);
        assert_eq!(retained.len(), 1);
        assert!(Arc::ptr_eq(&retained[0], &prior["A"]));
        let tight = ViewLimits { resident: 0, ..l };
        let old = admit(&bad, &base, tight, 0).unwrap_err();
        assert_eq!(old.kind, "R3_RESIDENT_LIMIT");
        assert_eq!(
            execute_native(&bad, &mut base, tight, 0, &mut |_, _| false).unwrap_err(),
            old
        );
        assert_compiler_replay(0);
        let mut wrong = bad.clone();
        wrong.no.binds[0].0 = "Other".into();
        wrong.no.seal = fingerprint(&wrong.no);
        wrong.seal = control::seal(&wrong);
        let old = admit(&wrong, &base, l, 0).unwrap_err();
        assert_eq!(old.kind, "R2_JOIN_NAMES");
        assert_eq!(
            execute_native(&wrong, &mut base, l, 0, &mut |_, _| false).unwrap_err(),
            old
        );
        assert_compiler_replay(0);
        same(&base, &prior);
        let (_, r) = execute_native(&p, &mut base, l, 0, &mut |_, _| false).unwrap();
        assert!(r.taken_then);
        assert_eq!(
            base.bindings["Y"].dense_f64_at(&[0, 0]).unwrap().to_bits(),
            1f64.to_bits()
        );
        assert_compiler_replay(3);
    }

    fn seed(x: usize, l: ViewLimits) -> Session {
        let mut s = Session::default();
        let p =
            compile_views_version(&format!("X={x};A=[1,2;3,4];B=A;C=A(:,2);"), &s, l, 5).unwrap();
        execute_views(&p, &mut s, l, &AtomicBool::new(false)).unwrap();
        s
    }
    fn same(s: &Session, b: &BTreeMap<String, Arc<Value>>) {
        assert!(s.bindings.keys().eq(b.keys()));
        assert!(
            b.iter()
                .all(|(k, v)| Arc::ptr_eq(v, &s.bindings[k])
                    && v.shares_dense_backing(&s.bindings[k]))
        );
        assert_eq!(
            s.bindings["A"].dense_f64_at(&[0, 1]).unwrap().to_bits(),
            2f64.to_bits()
        );
        assert!(s.bindings["A"].shares_dense_backing(&s.bindings["B"]));
        assert!(s.bindings["A"].shares_dense_backing(&s.bindings["C"]));
    }
    #[test]
    fn runtime_a03_same_plan_two_seeds_cancel_and_rollback() {
        let l = ViewLimits::default();
        let mut a = seed(1, l);
        let mut b = seed(3, l);
        let source = "T=3;if lt(X,T);B=cow_set_f64(B,1,2,-0);C=A(:,1);else;B=cow_set_f64(B,2,1,-7);C=A(:,2);end;Z=gemm_f64(C,[2]);";
        let p = compile_native(source, &a, l).unwrap();
        let frozen = p.seal;
        let before = a.bindings.clone();
        for (point, k) in [
            (Checkpoint::Entry, 0),
            (Checkpoint::BeforePredicate, 1),
            (Checkpoint::AfterPredicate, 1),
            (Checkpoint::Kernel, 2),
            (Checkpoint::BeforeCommit, 5),
        ] {
            let e = execute_native(&p, &mut a, l, 0, &mut |c, n| c == point && n >= k).unwrap_err();
            assert_eq!((e.kind, e.kernels_started), ("R_CANCELLED", k));
            same(&a, &before);
        }
        let mut wrong = seed(1, l);
        wrong.bindings.insert("X".into(), before["A"].clone());
        let e = execute_native(&p, &mut wrong, l, 0, &mut |_, _| false).unwrap_err();
        assert_eq!(e.kernels_started, 0);
        let (r, yes) = execute_native(&p, &mut a, l, 0, &mut |_, _| false).unwrap();
        let (_, no) = execute_native(&p, &mut b, l, 0, &mut |_, _| false).unwrap();
        assert_eq!(p.seal, frozen);
        assert!(yes.taken_then && !no.taken_then);
        assert_eq!((yes.literal_bytes, yes.output_bytes), (16, 80));
        assert_eq!((yes.kernels, no.kernels), ([1, 2, 0, 2], [1, 0, 2, 2]));
        assert_eq!(
            a.bindings["B"].dense_f64_at(&[0, 1]).unwrap().to_bits(),
            (-0.0f64).to_bits()
        );
        assert_eq!(*b.bindings["B"].dense_f64_at(&[1, 0]).unwrap(), -7.);
        assert_eq!(*a.bindings["Z"].dense_f64_at(&[0, 0]).unwrap(), 2.);
        assert_eq!(*b.bindings["Z"].dense_f64_at(&[0, 0]).unwrap(), 4.);
        assert!(a.bindings["A"].shares_dense_backing(&a.bindings["C"]));
        assert!(Arc::ptr_eq(&a.bindings["A"], &before["A"]));
        assert_eq!(
            (r.storage.cow_copied_bytes, r.storage.gemm_input_copy_bytes),
            (32, 0)
        );

        let mut bad = seed(1, l);
        let before = bad.bindings.clone();
        let p = compile_native(
            "if lt(X,2);B=cow_set_f64(B,1,1,-0);Z=gemm_f64([1e308],[2]);else;Z=7;end;",
            &bad,
            l,
        )
        .unwrap();
        let e = execute_native(&p, &mut bad, l, 0, &mut |_, _| false).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R4_GEMM_NONFINITE_OUTPUT", 5));
        same(&bad, &before);
    }
    #[test]
    fn runtime_a03_backing_join_and_global_limits() {
        let l = ViewLimits::default();
        let base = Session::default();
        let source = "A=[1,2;3,4];X=1;if lt(X,2);C=A(:,1);else;C=[5;6];end;Z=gemm_f64(C,[2]);";
        let p = compile_native(source, &base, l).unwrap();
        let response = response_bound(control::output(&p.post).unwrap()["Z"]).unwrap();
        let a = admit(&p, &base, l, response).unwrap();
        assert_eq!(a.join_caps["C"], 32);
        let tight = ViewLimits {
            resident: a.estimate.retained_dense_bound,
            legacy: Limits {
                work: a.estimate.work,
                payload: a.estimate.payload,
                ..l.legacy
            },
        };
        for (limited, why) in [
            (
                ViewLimits {
                    resident: tight.resident - 1,
                    ..tight
                },
                "R3_RESIDENT_LIMIT",
            ),
            (
                ViewLimits {
                    legacy: Limits {
                        work: tight.legacy.work - 1,
                        ..tight.legacy
                    },
                    ..tight
                },
                "R_WORK_LIMIT",
            ),
            (
                ViewLimits {
                    legacy: Limits {
                        payload: tight.legacy.payload - 1,
                        ..tight.legacy
                    },
                    ..tight
                },
                "R_PAYLOAD_LIMIT",
            ),
        ] {
            let mut base = Session::default();
            let f =
                execute_native(&p, &mut base, limited, response, &mut |_, _| false).unwrap_err();
            assert_eq!((f.kind, f.kernels_started), (why, 0));
            assert!(base.bindings.is_empty());
        }
        let mut base = Session::default();
        assert!(execute_native(&p, &mut base, tight, response, &mut |_, _| false).is_ok());
        let mut base = seed(1, l);
        let p = compile_native("X=1;if lt(X,2);Y=3;else;Y=4;end;", &base, l).unwrap();
        let b1 = admit(&p, &base, l, 0)
            .unwrap()
            .estimate
            .retained_dense_bound;
        let Op::Literal(lit) = &p
            .pre
            .inst
            .iter()
            .find(|i| matches!(&i.op, Op::Literal(_)))
            .unwrap()
            .op
        else {
            panic!()
        };
        base.bindings.insert("X".into(), lit.value.clone());
        assert_eq!(
            admit(&p, &base, l, 0)
                .unwrap()
                .estimate
                .retained_dense_bound,
            b1 - 8
        );
    }
    #[test]
    fn runtime_a03_resealed_inactive_and_aggregate_rejected() {
        let l = ViewLimits::default();
        let mut base = Session::default();
        let p = compile_native(
            "A=[1,2;3,4];if lt(0,1);Y=A(:,1);else;Y=A(:,2);end;Z=Y;",
            &base,
            l,
        )
        .unwrap();
        let blocked = |p: &BranchPlan, base: &mut Session, why| {
            let f = execute_native(p, base, l, 0, &mut |_, _| false).unwrap_err();
            assert_eq!((f.kind, f.kernels_started), (why, 0));
            assert!(base.bindings.is_empty());
        };
        for (op, why) in [
            (Op::Column(99999, 0), "R_IR_REGISTER"),
            (Op::Column(0, 99999), "R_INDEX"),
        ] {
            let mut q = p.clone();
            let i =
                q.no.inst
                    .iter()
                    .position(|i| matches!(&i.op, Op::Column(..)))
                    .unwrap();
            q.no.inst[i].op = op;
            q.no.seal = fingerprint(&q.no);
            q.seal = control::seal(&q);
            blocked(&q, &mut base, why);
        }
        let mut q = p.clone();
        q.left = usize::MAX;
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R_IR_REGISTER");
        let mut q = p.clone();
        q.left = 0; // pre matrix
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R2_PREDICATE_TYPE");
        let mut q = p.clone();
        let i =
            q.no.inst
                .iter()
                .position(|i| matches!(&i.op, Op::Column(..)))
                .unwrap();
        q.no.inst[i].desc = q.no.inputs[0].1;
        q.no.seal = fingerprint(&q.no);
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R_IR_TYPE");
        let mut q = p.clone();
        q.no.binds[0].0 = "Different".into();
        q.no.seal = fingerprint(&q.no);
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R2_JOIN_NAMES");
        let mut q = p.clone();
        q.post.inputs[0].1 = q.join["Y"];
        q.post.seal = fingerprint(&q.post);
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R2_JOIN_SIGNATURE");
        let mut q = p.clone();
        q.no.inputs[0].1 = q.join["Y"];
        q.no.seal = fingerprint(&q.no);
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R_INPUT_SIGNATURE");
        let mut q = p.clone();
        q.join.clear();
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R2_JOIN_SIGNATURE");
        let mut q = p.clone();
        q.no.version = 5;
        q.no.seal = fingerprint(&q.no);
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R2_PLAN_SHAPE");
        let mut q = compile_native(
            "if lt(0,1);Y=[1,2,3,4,5,6];else;Y=[1,2,3,4,5,6];end;",
            &base,
            l,
        )
        .unwrap();
        for r in [&mut q.yes, &mut q.no] {
            let one = r.inst[0].clone();
            for _ in 0..700 {
                r.inst.push(one.clone());
            }
            assert!(literal_words(r).unwrap() <= MAX_LITERAL_WORDS);
            r.seal = fingerprint(r);
        }
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R_IR_LITERAL");
        // Each arm below its own cap, aggregate must still refuse.
        let mut q = p.clone();
        for r in [&mut q.yes, &mut q.no] {
            let one = r.inst[0].clone();
            for _ in 0..2050 {
                r.inst.push(one.clone());
            }
            assert!(r.inst.len() < 4096);
            r.seal = fingerprint(r);
        }
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R2_PLAN_SHAPE");
        let mut q = p.clone();
        for r in [&mut q.yes, &mut q.no] {
            let one = r.binds[0].clone();
            for _ in 0..256 {
                r.binds.push(one.clone());
            }
            assert!(r.binds.len() < 512);
            r.seal = fingerprint(r);
        }
        q.seal = control::seal(&q);
        blocked(&q, &mut base, "R2_PLAN_SHAPE");
    }
}
