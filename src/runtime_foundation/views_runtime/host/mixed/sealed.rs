//! C7a2 private immutable sealed evidence plan; no public runtime feature.
use super::*;
use builder::{C7Failure, Fragment, IssuedRequestV1, RequestHasher, canonical_id};
use runtime::{Directory, SiteKey};

struct EvidenceTemplate {
    zero: MixedQuote,
}
impl EvidenceTemplate {
    fn build(p: &MixedPlan) -> M<Self> {
        Ok(Self {
            zero: mixed_quote_ingress(p, 0)?,
        })
    }
    fn for_job(&self, ingress: u64) -> M<MixedQuote> {
        let mut q = self.zero.clone();
        q.ingress = ingress;
        q.backing = plus(q.backing, ingress)?;
        q.legacy_p = plus(q.legacy_p, ingress)?;
        q.payload = plus(q.payload, ingress)?;
        Ok(q)
    }
}
struct VerifiedInnerV1 {
    core: MixedPlan,
    fragments: Vec<Fragment>,
    request_id: [u8; 32],
    request_bytes: usize,
    guards: BTreeMap<String, Guard>,
    template: EvidenceTemplate,
    directory: Directory,
    seal: [u8; 32],
    seal_bytes: usize,
    witness: Option<[u8; 32]>,
}
#[derive(Clone)]
pub(super) struct VerifiedMixedPlanV1(Arc<VerifiedInnerV1>);
impl fmt::Debug for VerifiedMixedPlanV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VerifiedMixedPlanV1")
            .field("seal", &self.0.seal)
            .finish_non_exhaustive()
    }
}
impl VerifiedMixedPlanV1 {
    pub(super) fn core(&self) -> &MixedPlan {
        &self.0.core
    }
    pub(super) fn request_id(&self) -> [u8; 32] {
        self.0.request_id
    }
    pub(super) fn seal_id(&self) -> [u8; 32] {
        self.0.seal
    }
    pub(super) fn seal_bytes(&self) -> usize {
        self.0.seal_bytes
    }
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    pub(super) fn request_bytes(&self) -> usize {
        self.0.request_bytes
    }
    pub(super) fn fragments(&self) -> &[Fragment] {
        &self.0.fragments
    }
    pub(super) fn directory(&self) -> &Directory {
        &self.0.directory
    }
    pub(super) fn template(&self) -> &MixedQuote {
        &self.0.template.zero
    }
}
#[rustfmt::skip] pub(super) fn seal(issued: IssuedRequestV1) -> M<VerifiedMixedPlanV1> {
    let IssuedRequestV1 {
        core,
        fragments,
        request_id,
        preimage_bytes: request_bytes,
    } = issued;
    need(
        core.seal == [0; 32] && core.witness.is_none(),
        "C7_IDENTITY",
    )?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    need(
        core.csc_specs.is_none() || core.specs.is_empty(),
        "C7_IDENTITY",
    )?; #[cfg(feature = "runtime-mixed-array-experimental")] need( core.array_specs.is_none() || (core.specs.is_empty() && core.csc_specs.is_none()), "C7_IDENTITY", )?;
    let actual = canonical_id(&core.source, &fragments, &core.request, core.catalog())
        .map_err(|e| reject(e.failure.kind))?;
    need(actual == (request_id, request_bytes), "C7_IDENTITY")?;
    let guards = core.catalog().guards()?;
    // Existing complete typed/cold verifier and capacity closure once at seal.
    recheck(&core, &guards)?;
    for p in core.plans.values() {
        verify_compiler_witness(p)?;
    }
    let template = EvidenceTemplate::build(&core)?;
    let directory = Directory::build(&core, template.zero.dynamic)?;
    let mut v = VerifiedInnerV1 {
        core,
        fragments,
        request_id,
        request_bytes,
        guards,
        template,
        directory,
        seal: [0; 32],
        seal_bytes: 0,
        witness: None,
    };
    (v.seal, v.seal_bytes) = outer_digest(&v)?;
    issue_control_witness(&mut v.witness, v.seal);
    Ok(VerifiedMixedPlanV1(Arc::new(v)))
}
#[rustfmt::skip] fn current_regions(p: &MixedPlan) -> M<()> {
    need(p.source.len() <= 4096 && p.source.is_ascii(), "C6_SOURCE")?;
    need(
        p.digest == crate::content_digest::sha256_direct(p.source.as_bytes()),
        "C6_SOURCE",
    )?;
    need(p.plans.len() <= MAX_BLOCKS, "C7_IDENTITY")?;
    let mut inst = 0usize;
    let mut binds = 0usize;
    // All source owner checks and shallow bounded sizes before any fingerprint.
    for r in p.plans.values() {
        need(
            Arc::ptr_eq(&r.source, &p.source) && r.source_digest == p.digest,
            "C6_SOURCE",
        )?;
        inst = inst
            .checked_add(r.inst.len())
            .ok_or(reject("C7_IDENTITY"))?;
        binds = binds
            .checked_add(r.binds.len())
            .ok_or(reject("C7_IDENTITY"))?;
        need(
            r.inputs.len() <= MAX_SLOTS && inst <= MAX_INST && binds <= MAX_BINDS,
            "C7_IDENTITY",
        )?;
        need(
            r.inputs.iter().all(|(n, _)| crate::identifier(n))
                && r.binds.iter().all(|(n, _)| crate::identifier(n)),
            "C7_IDENTITY",
        )?; #[cfg(feature="runtime-mixed-array-experimental")] if p.catalog().profile()==3 {crate::runtime_foundation::array_static::shallow_plan(r, Policy::default())?;}
    }
    // Every current seal in source order precedes ANY original numeric witness.
    for r in p.plans.values() {
        need(r.seal == fingerprint(r), "R_PLAN_IDENTITY")?;
    }
    for r in p.plans.values() {
        verify_compiler_witness(r)?;
    }
    Ok(())
}
pub(super) trait AdmissionPolicy {
    type Quote;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    fn profile(&self) -> u8 {
        1
    }
    fn before_bind(&self, limits: JobLimits) -> M<()>;
    fn check(
        &self,
        quote: &MixedQuote,
        limits: JobLimits,
        control_limits: ControlLimits,
    ) -> M<Self::Quote>;
    fn verify_price(&self) -> M<()>;
}
#[cfg(test)]
struct EvidencePolicy;
#[cfg(test)]
impl AdmissionPolicy for EvidencePolicy {
    type Quote = ();
    fn before_bind(&self, _limits: JobLimits) -> M<()> {
        Ok(())
    }
    fn check(&self, quote: &MixedQuote, limits: JobLimits, control_limits: ControlLimits) -> M<()> {
        admit_quote(quote, limits, control_limits)
    }
    fn verify_price(&self) -> M<()> {
        Ok(())
    }
}
#[cfg(test)]
pub(super) fn admit_verified<'a>(
    plan: &'a VerifiedMixedPlanV1,
    values: &[(String, Handle)],
    limits: JobLimits,
    control_limits: ControlLimits,
    probe: &mut impl FnMut(StaticPhase) -> bool,
) -> M<Admission<'a>> {
    admit_with_policy(plan, values, limits, control_limits, probe, &EvidencePolicy).map(|(a, ())| a)
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] pub(super) fn admit_with_policy<'a, P: AdmissionPolicy>(
    plan: &'a VerifiedMixedPlanV1,
    values: &[(String, Handle)],
    limits: JobLimits,
    control_limits: ControlLimits,
    probe: &mut impl FnMut(StaticPhase) -> bool,
    policy: &P,
) -> M<(Admission<'a>, P::Quote)> {
    poll(probe, StaticPhase::Entry)?;
    limits.validate().map_err(host)?;
    control_limits.validate()?;
    policy.before_bind(limits)?;
    let v = &plan.0;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    need(v.core.catalog().profile() == policy.profile(), "C7_PROFILE")?;
    // Bounded cached metadata used before current identity checks. No traversal
    // of the graph or revalidation of static closure, path or quote here.
    need(
        v.guards.len() <= MAX_SLOTS
            && crate::identifier(&v.directory.count)
            && v.directory.spec.max <= 64,
        "C7_IDENTITY",
    )?;
    need(
        v.guards.iter().all(|(n, g)| { #[cfg(feature = "runtime-mixed-array-experimental")] if policy.profile()==3 {return crate::identifier(n)&&crate::runtime_foundation::array_static::array_desc(g.d,Policy::default(),ROOT).is_ok();}
            let kind = g.d.kind == Kind::DenseF64;
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            let kind = kind || (policy.profile() == 2 && g.d.kind == Kind::CscF64 && !g.view);
            crate::identifier(n) && kind && g.d.shape.axes().len() == 2
        }),
        "C7_IDENTITY",
    )?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let mut csc_ingress =
        (policy.profile() == 2).then(super::super::super::csc_proof::CscIngress::default); #[cfg(feature = "runtime-mixed-array-experimental")] let mut array_ingress=(policy.profile()==3).then(super::super::super::array_proof::ArrayIngress::default);
    let base = bind_guards(
        &v.guards,
        values,
        None,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        csc_ingress.as_mut(), #[cfg(feature = "runtime-mixed-array-experimental")] array_ingress.as_mut(),
    )
    .map_err(host)?;
    let (requested, fixed) =
        count_and_fixed(&base, &v.directory.count, v.directory.spec.max, probe, #[cfg(feature = "runtime-mixed-array-experimental")] array_ingress.as_mut())?;
    let quote = v.template.for_job(fixed.bytes)?;
    let priced = policy.check(&quote, limits, control_limits)?;
    current_regions(&v.core)?;
    need(outer_digest(v)? == (v.seal, v.seal_bytes), "C7_IDENTITY")?;
    verify_control_witness(v.witness, v.seal)?;
    policy.verify_price()?;
    Ok((
        Admission {
            plan: &v.core,
            requested,
            base,
            fixed,
            quote,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            csc_ingress, #[cfg(feature = "runtime-mixed-array-experimental")] array_ingress,
        },
        priced,
    ))
}

// Stream the exact versioned public field schema; errors from private malformed
// metadata during current outer hashing are identity refusals, not loaders.
type E<T> = Result<T, C7Failure>;
fn enc_bound(ok: bool) -> E<()> {
    if ok {
        Ok(())
    } else {
        Err(C7Failure {
            failure: reject("C7_IDENTITY"),
            origin: None,
        })
    }
}
fn enc_add(a: usize, b: usize, cap: usize) -> E<usize> {
    let value = a.checked_add(b).filter(|&n| n <= cap);
    enc_bound(value.is_some())?;
    Ok(value.unwrap_or(0))
}
fn id(h: &mut RequestHasher, i: Id) -> E<()> {
    h.u32(i.def)?;
    h.u32(i.step)
}
fn cid(h: &mut RequestHasher, i: crate::runtime_foundation::views_runtime::c2::BlockId) -> E<()> {
    id(
        h,
        Id {
            def: i.def,
            step: i.step,
        },
    )
}
fn optional(h: &mut RequestHasher, value: Option<[u8; 32]>) -> E<()> {
    h.byte(u8::from(value.is_some()))?;
    if let Some(d) = value {
        h.bytes(&d)?;
    }
    Ok(())
}
#[rustfmt::skip] fn desc_record(h: &mut RequestHasher, d: Desc) -> E<()> { #[cfg(feature = "runtime-mixed-array-experimental")] if h.array_profile() { enc_bound( d.kind == Kind::DenseF64 && d.nnz == 0 && d.shape.checked_array(Policy::default()).is_ok(), )?; let axes = d.shape.axes(); h.byte(1)?; h.byte(axes.len() as u8)?; for &n in axes { h.u64(n)?; } return h.u64(0); }
    let axes = d.shape.axes();
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let kind = match d.kind {
        Kind::DenseF64 => 1,
        Kind::CscF64 if h.csc_profile() => 2,
        _ => 0,
    };
    #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
    let kind = if d.kind == Kind::DenseF64 { 1 } else { 0 };
    enc_bound(axes.len() == 2 && kind != 0)?;
    h.byte(kind)?;
    h.byte(2)?;
    for &n in axes {
        h.u64(n)?;
    }
    h.u64(d.nnz)
}
fn signature(h: &mut RequestHasher, s: &Sig) -> E<()> {
    enc_bound(s.len() <= MAX_SLOTS)?;
    h.u32(s.len())?;
    for (n, &d) in s {
        h.string(n)?;
        desc_record(h, d)?;
    }
    Ok(())
}
fn cap_map(h: &mut RequestHasher, caps: &Caps) -> E<()> {
    enc_bound(caps.len() <= MAX_SLOTS)?;
    h.u32(caps.len())?;
    for (n, &cap) in caps {
        h.string(n)?;
        h.u64(cap)?;
    }
    Ok(())
}
fn words(h: &mut RequestHasher, values: &[u64], limit: usize) -> E<()> {
    enc_bound(values.len() <= limit)?;
    h.u32(values.len())?;
    for &v in values {
        h.u64(v)?;
    }
    Ok(())
}
fn slot_record(h: &mut RequestHasher, s: &Slot) -> E<()> {
    id(h, s.block)?;
    h.byte(match s.side {
        Side::Input => 1,
        Side::Output => 2,
    })?;
    h.string(&s.name)
}
fn term_record(h: &mut RequestHasher, t: &Term) -> E<()> {
    match t {
        Term::Numeric(r) => {
            h.byte(1)?;
            h.range(*r)
        }
        Term::Identity => h.byte(2),
        Term::Lt { left, right } => {
            h.byte(3)?;
            h.string(left)?;
            h.string(right)
        }
        Term::Head { count, max } => {
            h.byte(4)?;
            h.string(count)?;
            h.u64(*max)
        }
        Term::Latch { head } => {
            h.byte(5)?;
            id(h, *head)
        }
        Term::Call {
            args,
            formals,
            target,
            ret,
            child_return,
        } => {
            h.byte(6)?;
            h.names(args)?;
            h.names(formals)?;
            h.string(target)?;
            h.string(ret)?;
            id(h, *child_return)
        }
        Term::Return { ret } => {
            h.byte(7)?;
            h.string(ret)
        }
        Term::Finish => h.byte(8),
    }
}
fn graph_record(h: &mut RequestHasher, graph: &Graph) -> E<()> {
    enc_add(graph.frames[0].len(), graph.frames[1].len(), MAX_BLOCKS)?;
    h.u32(2)?;
    let (mut edges, mut maps) = (0, 0);
    for (frame, blocks) in graph.frames.iter().enumerate() {
        h.u32(frame)?;
        h.u32(blocks.len())?;
        for block in blocks {
            id(h, block.id)?;
            term_record(h, &block.term)?;
            h.u64(block.weight)?;
            signature(h, &block.input)?;
            signature(h, &block.output)?;
            cap_map(h, &block.in_caps)?;
            cap_map(h, &block.out_caps)?;
            enc_bound(block.edges.len() <= 2)?;
            edges = enc_add(edges, block.edges.len(), MAX_EDGES)?;
            h.u32(block.edges.len())?;
            for e in &block.edges {
                h.byte(match e.role {
                    KindOfEdge::Jump => 1,
                    KindOfEdge::True => 2,
                    KindOfEdge::False => 3,
                    KindOfEdge::LoopBody => 4,
                    KindOfEdge::LoopExit => 5,
                    KindOfEdge::Latch => 6,
                    KindOfEdge::Enter => 7,
                    KindOfEdge::Continue => 8,
                })?;
                h.u32(e.ordinal)?;
                id(h, e.to)?;
                h.u64(e.weight)?;
                enc_bound(e.maps.len() <= MAX_SLOTS)?;
                maps = enc_add(maps, e.maps.len(), MAX_MAPS)?;
                h.u32(e.maps.len())?;
                for m in &e.maps {
                    slot_record(h, &m.from)?;
                    slot_record(h, &m.to)?;
                }
            }
        }
    }
    Ok(())
}

fn resolved_record(
    h: &mut RequestHasher,
    seq: &[Resolved],
    depth: usize,
    total: &mut usize,
) -> E<()> {
    enc_bound(depth <= 4)?;
    *total = enc_add(*total, seq.len(), MAX_BLOCKS)?;
    h.u32(seq.len())?;
    for r in seq {
        match r {
            Resolved::Numeric(at) => {
                h.byte(1)?;
                id(h, *at)?;
            }
            Resolved::Identity(at) => {
                h.byte(2)?;
                id(h, *at)?;
            }
            Resolved::If { at, yes, no } => {
                h.byte(3)?;
                id(h, *at)?;
                resolved_record(h, yes, depth + 1, total)?;
                resolved_record(h, no, depth + 1, total)?;
            }
            Resolved::Loop { head, latch, body } => {
                h.byte(4)?;
                id(h, *head)?;
                id(h, *latch)?;
                resolved_record(h, body, depth + 1, total)?;
            }
            Resolved::Call { at, body, ret } => {
                h.byte(5)?;
                id(h, *at)?;
                resolved_record(h, body, depth + 1, total)?;
                id(h, *ret)?;
            }
        }
    }
    Ok(())
}
fn template_record(h: &mut RequestHasher, q: &MixedQuote) -> E<()> {
    let c = &q.census;
    let d = q.dynamic;
    for v in [
        q.backing,
        q.work,
        q.payload,
        q.response,
        q.ingress,
        q.generated,
        q.legacy_w,
        q.legacy_p,
        q.control_w,
        q.numeric_visits_potential,
        q.edge_pairs,
        q.edge_w,
        q.edge_p,
        q.edge_boundary_w,
        q.final_boundary_w,
        q.fixed_roots,
        c.cuts,
        c.sum_m,
        c.max_m,
        c.work,
        q.reference_w,
        q.max_h,
        q.alias_w,
        q.alias_p,
        q.observer_rows,
        q.transition_rows,
        q.probe_rows,
        q.observer_w,
        q.observer_p,
        q.source_bytes,
        q.sites,
        q.inst,
        q.binds,
        q.blocks,
        q.edges,
        q.static_maps,
        q.carried,
        q.ranks,
        q.closure_limit,
        q.closure_passes,
        q.verifier_w,
        q.verifier_p,
        d.visits,
        d.regions,
        d.kernels,
        d.instructions,
        d.heads,
        d.predicates,
        d.calls,
        d.latches,
        d.depth,
        d.probes,
        d.transitions,
    ] {
        h.u64(v)?;
    }
    Ok(())
}
fn path_record(
    h: &mut RequestHasher,
    p: crate::runtime_foundation::views_runtime::c2::PathCount,
) -> E<()> {
    h.index64(p.visits)?;
    h.index64(p.regions)?;
    h.index64(p.calls)
}
fn directory_record(h: &mut RequestHasher, d: &Directory) -> E<()> {
    enc_add(d.frames[0], d.frames[1], MAX_BLOCKS)?;
    h.u32(d.frames[0])?;
    h.u32(d.frames[1])?;
    h.string(&d.count)?;
    let s = d.spec;
    h.u64(s.requested)?;
    h.u64(s.max)?;
    cid(h, s.head)?;
    cid(h, s.latch)?;
    cid(h, s.finish)?;
    cid(h, s.call)?;
    h.index64(s.child_end)?;
    for p in [s.budget, s.true_body, s.false_body, s.outside] {
        path_record(h, p)?;
    }
    h.u32(d.sites.len())?;
    for site in d.sites {
        match site {
            None => h.byte(0)?,
            Some(SiteKey::Numeric { block, first }) => {
                h.byte(1)?;
                id(h, block)?;
                h.index64(first)?;
            }
            Some(SiteKey::Call(block)) => {
                h.byte(2)?;
                id(h, block)?;
            }
        }
    }
    let (site, left, right) = d.predicate;
    id(h, site)?;
    h.index64(left)?;
    h.index64(right)?;
    id(h, d.continuation)
}
fn encode_outer(v: &VerifiedInnerV1) -> E<([u8; 32], usize)> {
    let p = &v.core;
    let mut h = RequestHasher::new();
    h.bytes(b"NUMVERIS-MIXED-SEALED\0")?;
    h.u32(1)?;
    h.byte(1)?;
    h.byte(1)?;
    h.select_profile(p.catalog().profile())?;
    h.bytes(&v.request_id)?;
    h.index64(v.request_bytes)?;
    h.bytes(&p.digest)?;
    h.index64(p.source.len())?;
    h.bytes(&p.seal)?;
    optional(&mut h, p.witness)?;
    h.byte(0x02)?;
    enc_bound(v.fragments.len() <= MAX_BLOCKS)?;
    h.u32(v.fragments.len())?;
    for f in &v.fragments {
        h.u32(f.ordinal)?;
        h.span(f.extent)?;
    }
    h.byte(0x03)?;
    h.specs(p.catalog())?;
    h.byte(0x04)?;
    h.exact_request(&p.request)?;
    h.byte(0x05)?;
    enc_bound(v.guards.len() <= MAX_SLOTS)?;
    h.u32(v.guards.len())?;
    for (n, g) in &v.guards {
        h.string(n)?;
        desc_record(&mut h, g.d)?;
        h.u64(g.cap)?;
        h.byte(u8::from(g.view))?;
    }
    h.byte(0x06)?;
    graph_record(&mut h, &p.stat.graph)?;
    h.byte(0x07)?;
    resolved_record(&mut h, &p.stat.tree, 0, &mut 0)?;
    id(&mut h, p.stat.finish)?;
    let c = &p.stat.closure;
    id(&mut h, c.head)?;
    cap_map(&mut h, &c.entry)?;
    cap_map(&mut h, &c.closed)?;
    words(&mut h, &c.ranks, 32)?;
    h.u64(c.limit)?;
    h.u64(c.passes)?;
    h.byte(0x08)?;
    enc_bound(p.plans.len() <= MAX_BLOCKS)?;
    h.u32(p.plans.len())?;
    for (&first, r) in &p.plans {
        h.index64(first)?;
        h.u32(r.version as usize)?;
        h.bytes(&r.source_digest)?;
        h.bytes(&r.seal)?;
        optional(&mut h, r.compiler_witness)?;
    }
    h.byte(0x09)?;
    enc_bound(p.stat.quotes.len() <= MAX_BLOCKS)?;
    h.u32(p.stat.quotes.len())?;
    for (&at, q) in &p.stat.quotes {
        id(&mut h, at)?;
        h.u64(q.estimate.work)?;
        h.u64(q.estimate.payload)?;
        words(&mut h, &q.bounds, MAX_INST)?;
        cap_map(&mut h, &q.outputs)?;
        h.u64(q.work)?;
        h.u64(q.generated)?;
    }
    h.byte(0x0A)?;
    template_record(&mut h, &v.template.zero)?;
    h.byte(0x0B)?;
    directory_record(&mut h, &v.directory)?;
    Ok(h.finish())
}
fn outer_digest(v: &VerifiedInnerV1) -> M<([u8; 32], usize)> {
    encode_outer(v).map_err(|_| reject("C7_IDENTITY"))
}
#[cfg(test)]
mod tests;
