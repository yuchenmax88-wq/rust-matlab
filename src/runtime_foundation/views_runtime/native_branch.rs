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
    fn region(&mut self, p: &'a Plan, sig: &Sig, inputs: &Caps, l: Limits) -> R<Region> {
        let estimate = verify_signature_version(p, &control::vector(sig), l, 7)?;
        self.transfer(p, inputs, l, estimate)
    }
    fn transfer(&mut self, p: &'a Plan, inputs: &Caps, l: Limits, estimate: Estimate) -> R<Region> {
        let mut bounds = Vec::with_capacity(p.inst.len());
        for ins in &p.inst {
            let s = ins.span;
            let cap = match &ins.op {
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
                Op::CowSet(..) | Op::GemmF64 { .. } => {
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
pub(super) fn repeat_region(p: &Plan, sig: &Sig, caps: &Caps, l: Limits) -> R<RepeatRegion> {
    if !sig.keys().eq(caps.keys()) {
        return Err(err("R_INPUT_SIGNATURE", ROOT));
    }
    for (name, d) in sig {
        let cap = caps[name];
        if cap < checked_mul(d.shape.logical(), 8, ROOT)? || cap > ViewLimits::default().resident {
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
    fn region(&mut self, p: &Plan, r: &Region, at: usize) -> R<Vec<Arc<Value>>> {
        let l = self.l;
        let outcome = execute_numeric_region(
            RegionRun {
                plan: p,
                limits: l,
                estimate: r.estimate,
                bounds: &r.bounds,
                prior: self.count,
                lifetime: RegisterLifetime::Retain,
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
pub(super) fn execute_native_retaining_enclosed(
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

#[cfg(test)]
mod tests {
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
