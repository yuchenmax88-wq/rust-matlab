//! Bounded native direct function/call frames over verified v7 numeric regions.
use super::super::c2;
use super::super::native_branch::{RepeatRegion, repeat_region};
use super::super::region_execution::{RegionRun, RegisterLifetime, execute_numeric_region};
use super::*;
use crate::runtime_foundation::control::{CallSite, FunctionAst, FunctionChunk, FunctionHeader};
use std::fmt;
type FResult<T> = Result<T, FunctionError>;
type Carry = BTreeMap<String, u64>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionError {
    pub code: &'static str,
    pub stage: &'static str,
    pub call_id: usize,
    pub depth: usize,
    pub kernels_started: usize,
    pub calls_completed: usize,
    pub start: usize,
    pub end: usize,
}
impl fmt::Display for FunctionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} call {} depth {} ({} kernels, {} completed)",
            self.code,
            self.stage,
            self.call_id,
            self.depth,
            self.kernels_started,
            self.calls_completed
        )
    }
}
impl std::error::Error for FunctionError {}
impl FunctionError {
    pub fn json(&self) -> String {
        format!(
            r#"{{"schema":1,"status":"error","scope":"typed-functions-experimental","code":{},"stage":{},"call_id":{},"depth":{},"kernels_started":{},"calls_completed":{},"start":{},"end":{}}}"#,
            crate::report::quote(self.code),
            crate::report::quote(self.stage),
            self.call_id,
            self.depth,
            self.kernels_started,
            self.calls_completed,
            self.start,
            self.end
        )
    }
}
fn reject(code: &'static str, s: Span) -> FunctionError {
    FunctionError {
        code,
        stage: "preflight",
        call_id: 0,
        depth: 0,
        kernels_started: 0,
        calls_completed: 0,
        start: s.start,
        end: s.end,
    }
}
fn failed(f: Failure) -> FunctionError {
    FunctionError {
        kernels_started: f.kernels_started,
        ..reject(f.kind, f.span)
    }
}
fn host_error(e: HostError) -> FunctionError {
    FunctionError {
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
fn tagged(
    mut e: FunctionError,
    stage: &'static str,
    call_id: usize,
    depth: usize,
    k: usize,
    completed: usize,
) -> FunctionError {
    e.stage = stage;
    e.call_id = call_id;
    e.depth = depth;
    e.kernels_started += k;
    e.calls_completed = completed;
    e
}
fn plus(a: u64, b: u64) -> FResult<u64> {
    checked_add(a, b, ROOT).map_err(failed)
}
fn payload(d: Desc) -> FResult<u64> {
    Ok(d.quote(Policy::default(), ROOT)
        .map_err(failed)?
        .payload_bytes)
}
fn h(d: Desc) -> FResult<u64> {
    binding_cost(d).map_err(host_error)
}
fn hsum(s: &Sig) -> FResult<u64> {
    s.values().try_fold(0, |acc, &d| plus(acc, h(d)?))
}
fn qsum(s: &Sig) -> FResult<u64> {
    s.values().try_fold(0, |acc, &d| plus(acc, payload(d)?))
}
#[derive(Debug)]
enum Step {
    Region { span: Span, plan: Box<Plan> },
    Call(CallSite),
}
#[derive(Debug)]
struct Frame {
    entry: Sig,
    out: Sig,
    steps: Vec<Step>,
}
fn check_sig(s: &Sig) -> FResult<()> {
    if s.len() > 128 {
        return Err(reject("R_A03D_CAPABILITY", ROOT));
    }
    for (n, d) in s {
        if !crate::identifier(n)
            || d.kind != Kind::DenseF64
            || d.nnz != 0
            || d.shape.axes().len() != 2
            || d.shape.logical() == 0
        {
            return Err(reject("R_A03D_SIGNATURE", ROOT));
        }
        d.quote(Policy::default(), ROOT).map_err(failed)?;
    }
    Ok(())
}
fn formal_sig(header: &FunctionHeader, c: &CallSite, current: &Sig) -> FResult<Sig> {
    if header.name != c.callee || header.formals.len() != c.args.len() {
        return Err(reject("R_A03D_SIGNATURE", c.span));
    }
    let s = header
        .formals
        .iter()
        .zip(&c.args)
        .map(|(formal, arg)| {
            Ok((
                formal.clone(),
                *current
                    .get(arg)
                    .ok_or_else(|| reject("R_A03D_CAPTURE", c.span))?,
            ))
        })
        .collect::<FResult<Sig>>()?;
    check_sig(&s)?;
    Ok(s)
}
fn call_output(
    header: &FunctionHeader,
    c: &CallSite,
    child: &Frame,
    current: &mut Sig,
) -> FResult<()> {
    let d = child
        .out
        .get(&header.ret)
        .copied()
        .ok_or_else(|| reject("R_A03D_RETURN", c.span))?;
    current.insert(c.target.clone(), d);
    check_sig(current)
}
fn compile_frame(
    source: &Arc<str>,
    digest: [u8; 32],
    ast: &FunctionAst,
    items: &[FunctionChunk],
    entry: Sig,
    done: &mut BTreeMap<String, Frame>,
) -> FResult<Frame> {
    check_sig(&entry)?;
    let mut current = entry.clone();
    let mut steps = vec![];
    for item in items {
        match item {
            FunctionChunk::Region { span, stmts } => {
                let p = control::compile_function_region(
                    source,
                    digest,
                    &current,
                    stmts.clone(),
                    Limits::default(),
                )
                .map_err(failed)?;
                current = control::output(&p).map_err(failed)?;
                check_sig(&current)?;
                steps.push(Step::Region {
                    span: *span,
                    plan: Box::new(p),
                });
            }
            FunctionChunk::Call(c) => {
                let (header, body) = ast
                    .defs
                    .get(&c.callee)
                    .ok_or_else(|| reject("R_A03D_CALL", c.span))?;
                let sig = formal_sig(header, c, &current)?;
                if !done.contains_key(&c.callee) {
                    let frame = compile_frame(source, digest, ast, body, sig.clone(), done)?;
                    done.insert(c.callee.clone(), frame);
                }
                let child = &done[&c.callee];
                if child.entry != sig {
                    return Err(reject("R_A03D_SIGNATURE", c.span));
                }
                call_output(header, c, child, &mut current)?;
                steps.push(Step::Call(c.clone()));
            }
        }
    }
    Ok(Frame {
        entry,
        out: current,
        steps,
    })
}
// Structural source verification, not lowering or re-compiling. A valid maliciously re-sealed alternate private numeric IR remains explicitly outside this contract.
struct FrameVerifier<'a> {
    source: &'a str,
    digest: [u8; 32],
    ast: &'a FunctionAst,
    frames: &'a BTreeMap<String, Frame>,
    seen: std::collections::BTreeSet<String>,
    instructions: u64,
    binds: u64,
    words: u64,
    regions: usize,
}
impl FrameVerifier<'_> {
    fn region(&mut self, p: &Plan, span: Span, stmts: &[Stmt], current: &Sig) -> FResult<Sig> {
        if p.inst.len() > 4096
            || p.binds.len() > 512
            || p.version != 7
            || p.source.as_ref() != self.source
            || p.source_digest != self.digest
            || p.seal != fingerprint(p)
            || p.inputs != control::vector(current)
            || !p
                .binds
                .iter()
                .map(|(n, _)| n)
                .eq(stmts.iter().map(|s| &s.name))
            || p.inst.iter().any(|i| {
                if matches!(i.op, Op::Input(_)) {
                    i.span != ROOT
                } else {
                    i.span.start < span.start || i.span.end > span.end || i.span.start >= i.span.end
                }
            })
        {
            return Err(reject("R_A03D_CAPABILITY", span));
        }
        self.instructions = plus(self.instructions, p.inst.len() as u64)?;
        self.binds = plus(self.binds, p.binds.len() as u64)?;
        self.words = plus(self.words, literal_words(p).map_err(failed)?)?;
        self.regions += 1;
        self.limits()?;
        verify_signature_version(p, &control::vector(current), Limits::default(), 7)
            .map_err(failed)?;
        let out = control::output(p).map_err(failed)?;
        check_sig(&out)?;
        Ok(out)
    }
    fn limits(&self) -> FResult<()> {
        if self.instructions > 4096 || self.binds > 512 {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        if self.words > MAX_LITERAL_WORDS {
            return Err(reject("R_IR_LITERAL", ROOT));
        }
        Ok(())
    }
    fn frame(&mut self, frame: &Frame, items: &[FunctionChunk], entry: &Sig) -> FResult<()> {
        check_sig(entry)?;
        if &frame.entry != entry || frame.steps.len() != items.len() {
            return Err(reject("R_A03D_SIGNATURE", ROOT));
        }
        let mut current = entry.clone();
        for (step, item) in frame.steps.iter().zip(items) {
            match (step, item) {
                (
                    Step::Region { span, plan },
                    FunctionChunk::Region {
                        span: source_span,
                        stmts,
                    },
                ) if span == source_span => {
                    current = self.region(plan, *span, stmts, &current)?;
                }
                (Step::Call(c), FunctionChunk::Call(source_call)) if c == source_call => {
                    self.instructions = plus(self.instructions, 1)?;
                    self.binds = plus(self.binds, 1)?;
                    self.words = plus(self.words, plus(1, c.args.len() as u64)?)?;
                    self.limits()?;
                    let (header, body) = self
                        .ast
                        .defs
                        .get(&c.callee)
                        .ok_or_else(|| reject("R_A03D_CALL", c.span))?;
                    let expected = formal_sig(header, c, &current)?;
                    let child = self
                        .frames
                        .get(&c.callee)
                        .ok_or_else(|| reject("R_A03D_CALL", c.span))?;
                    if child.entry != expected {
                        return Err(reject("R_A03D_SIGNATURE", c.span));
                    }
                    if self.seen.insert(c.callee.clone()) {
                        self.frame(child, body, &expected)?;
                    }
                    call_output(header, c, child, &mut current)?;
                }
                _ => return Err(reject("R_A03D_CAPABILITY", ROOT)),
            }
        }
        if frame.out != current {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        Ok(())
    }
}
fn verify_frames(
    source: &str,
    digest: [u8; 32],
    ast: &FunctionAst,
    frames: &BTreeMap<String, Frame>,
    top: &Frame,
    entry: &Sig,
) -> FResult<usize> {
    if frames.keys().ne(ast.defs.keys()) {
        return Err(reject("R_A03D_CAPABILITY", ROOT));
    }
    let mut v = FrameVerifier {
        source,
        digest,
        ast,
        frames,
        seen: std::collections::BTreeSet::new(),
        instructions: 0,
        binds: 0,
        words: 0,
        regions: 0,
    };
    v.frame(top, &ast.top, entry)?;
    if v.seen.len() != frames.len() {
        return Err(reject("R_A03D_CALL", ROOT));
    }
    Ok(v.regions)
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct OccurrenceGuard {
    id: usize,
    parent: usize,
    depth: usize,
    call: CallSite,
    formal_sig: Sig,
    formal_caps: Carry,
    return_name: String,
    return_desc: Desc,
    return_cap: u64,
    caller_sig: Sig,
    caller_caps: Carry,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct RegionGuard {
    call_id: usize,
    step_index: usize,
    bounds: Vec<u64>,
    outputs: Carry,
}
struct FrameQuote {
    steps: Vec<QuoteStep>,
    out_caps: Carry,
}
enum QuoteStep {
    Region { q: RepeatRegion, expected: Sig },
    Call(Box<CallQuote>),
}
struct CallQuote {
    guard: OccurrenceGuard,
    child: FrameQuote,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Totals {
    region_work: u64,
    region_boundary: u64,
    region_payload: u64,
    generated: u64,
    call_enter: u64,
    call_return: u64,
    call_formal: u64,
    call_return_bind: u64,
    call_caller: u64,
    call_payload: u64,
}
struct Quoted {
    top: FrameQuote,
    totals: Totals,
    occurrences: Vec<OccurrenceGuard>,
    regions: Vec<RegionGuard>,
}
struct QuoteBuilder<'a> {
    headers: &'a BTreeMap<String, FunctionHeader>,
    frames: &'a BTreeMap<String, Frame>,
    next: usize,
    totals: Totals,
    occurrences: Vec<OccurrenceGuard>,
    regions: Vec<RegionGuard>,
}
impl QuoteBuilder<'_> {
    fn frame(
        &mut self,
        frame: &Frame,
        mut caps: Carry,
        call_id: usize,
        depth: usize,
    ) -> FResult<FrameQuote> {
        if !frame.entry.keys().eq(caps.keys()) {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        let mut current = frame.entry.clone();
        let mut steps = vec![];
        for (step_index, step) in frame.steps.iter().enumerate() {
            match step {
                Step::Region { plan, .. } => {
                    let q =
                        repeat_region(plan, &current, &caps, Limits::default()).map_err(failed)?;
                    current = control::output(plan).map_err(failed)?;
                    caps = q.outputs.clone();
                    self.totals.region_work = plus(self.totals.region_work, q.work)?;
                    self.totals.region_boundary =
                        plus(self.totals.region_boundary, hsum(&current)?)?;
                    self.totals.region_payload =
                        plus(self.totals.region_payload, q.estimate.payload)?;
                    self.totals.generated = plus(self.totals.generated, q.generated)?;
                    self.regions.push(RegionGuard {
                        call_id,
                        step_index,
                        bounds: q.bounds.clone(),
                        outputs: caps.clone(),
                    });
                    steps.push(QuoteStep::Region {
                        q,
                        expected: current.clone(),
                    });
                }
                Step::Call(c) => {
                    if depth >= 2 || self.next >= 64 {
                        return Err(reject("R_A03D_DEPTH", c.span));
                    }
                    self.next += 1;
                    let id = self.next;
                    let headers = self.headers;
                    let frames = self.frames;
                    let header = headers
                        .get(&c.callee)
                        .ok_or_else(|| reject("R_A03D_CALL", c.span))?;
                    let child_frame = frames
                        .get(&c.callee)
                        .ok_or_else(|| reject("R_A03D_CALL", c.span))?;
                    let formal_sig = formal_sig(header, c, &current)?;
                    if child_frame.entry != formal_sig {
                        return Err(reject("R_A03D_SIGNATURE", c.span));
                    }
                    let formal_caps = header
                        .formals
                        .iter()
                        .zip(&c.args)
                        .map(|(n, arg)| {
                            Ok((
                                n.clone(),
                                *caps
                                    .get(arg)
                                    .ok_or_else(|| reject("R_A03D_CAPTURE", c.span))?,
                            ))
                        })
                        .collect::<FResult<Carry>>()?;
                    let child = self.frame(child_frame, formal_caps.clone(), id, depth + 1)?;
                    let return_desc = child_frame.out[&header.ret];
                    let return_cap = *child
                        .out_caps
                        .get(&header.ret)
                        .ok_or_else(|| reject("R_A03D_RETURN", c.span))?;
                    call_output(header, c, child_frame, &mut current)?;
                    caps.insert(c.target.clone(), return_cap);
                    self.totals.call_enter = plus(self.totals.call_enter, 4)?;
                    self.totals.call_return = plus(self.totals.call_return, 4)?;
                    self.totals.call_formal = plus(self.totals.call_formal, hsum(&formal_sig)?)?;
                    self.totals.call_return_bind =
                        plus(self.totals.call_return_bind, h(return_desc)?)?;
                    self.totals.call_caller = plus(self.totals.call_caller, hsum(&current)?)?;
                    self.totals.call_payload = plus(
                        self.totals.call_payload,
                        plus(qsum(&formal_sig)?, payload(return_desc)?)?,
                    )?;
                    let guard = OccurrenceGuard {
                        id,
                        parent: call_id,
                        depth: depth + 1,
                        call: c.clone(),
                        formal_sig,
                        formal_caps,
                        return_name: header.ret.clone(),
                        return_desc,
                        return_cap,
                        caller_sig: current.clone(),
                        caller_caps: caps.clone(),
                    };
                    self.occurrences.push(guard.clone());
                    steps.push(QuoteStep::Call(Box::new(CallQuote { guard, child })));
                }
            }
        }
        if current != frame.out || !caps.keys().eq(current.keys()) {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        Ok(FrameQuote {
            steps,
            out_caps: caps,
        })
    }
}
fn quote_all(p: &FunctionPlan) -> FResult<Quoted> {
    let mut b = QuoteBuilder {
        headers: &p.headers,
        frames: &p.frames,
        next: 0,
        totals: Totals::default(),
        occurrences: vec![],
        regions: vec![],
    };
    let top = b.frame(&p.top, caps(&p.guards), 0, 0)?;
    b.occurrences.sort_by_key(|o| o.id);
    if b.next != p.call_count {
        return Err(reject("R_A03D_CAPABILITY", ROOT));
    }
    Ok(Quoted {
        top,
        totals: b.totals,
        occurrences: b.occurrences,
        regions: b.regions,
    })
}
type FrameIdentity<'a> = (
    &'a Sig,
    &'a Sig,
    Vec<(Span, [u8; 32], Option<&'a CallSite>)>,
);
fn frame_identity(f: &Frame) -> FrameIdentity<'_> {
    (
        &f.entry,
        &f.out,
        f.steps
            .iter()
            .map(|step| match step {
                Step::Region { span, plan } => (*span, plan.seal, None),
                Step::Call(c) => (c.span, [0; 32], Some(c)),
            })
            .collect(),
    )
}
pub struct FunctionPlan {
    version: u32,
    source: Arc<str>,
    digest: [u8; 32],
    specs: Vec<InputSpec>,
    guards: BTreeMap<String, Guard>,
    headers: BTreeMap<String, FunctionHeader>,
    frames: BTreeMap<String, Frame>,
    top: Frame,
    call_count: usize,
    max_depth: usize,
    region_count: usize,
    occurrences: Vec<OccurrenceGuard>,
    region_guards: Vec<RegionGuard>,
    seal: [u8; 32],
    control_witness: Option<[u8; 32]>,
}
impl fmt::Debug for FunctionPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FunctionPlan")
            .field("id", &self.seal)
            .field("definitions", &self.headers.len())
            .field("expanded_calls", &self.call_count)
            .finish_non_exhaustive()
    }
}
impl FunctionPlan {
    pub fn compile(source: &str, specs: &[InputSpec]) -> FResult<Self> {
        let guards = guards_for(specs).map_err(host_error)?;
        if guards.values().any(|g| g.d.kind != Kind::DenseF64) {
            return Err(reject("R_A03B_TYPE", ROOT));
        }
        let ast = control::parse_functions(source).map_err(failed)?;
        let (call_count, max_depth) = control::function_graph(&ast).map_err(failed)?;
        let (source, digest) = own_source(source);
        let mut frames = BTreeMap::new();
        let top = compile_frame(&source, digest, &ast, &ast.top, sig(&guards), &mut frames)?;
        let region_count = verify_frames(&source, digest, &ast, &frames, &top, &sig(&guards))?;
        let headers = ast
            .defs
            .iter()
            .map(|(n, (h, _))| (n.clone(), h.clone()))
            .collect();
        let mut p = Self {
            version: 1,
            source,
            digest,
            specs: specs.to_vec(),
            guards,
            headers,
            frames,
            top,
            call_count,
            max_depth,
            region_count,
            occurrences: vec![],
            region_guards: vec![],
            seal: [0; 32],
            control_witness: None,
        };
        let q = quote_all(&p)?;
        p.occurrences = q.occurrences;
        p.region_guards = q.regions;
        p.seal = p.fingerprint();
        issue_control_witness(&mut p.control_witness, p.seal);
        Ok(p)
    }
    pub fn identity(&self) -> [u8; 32] {
        self.seal
    }
    pub fn source_sha256(&self) -> [u8; 32] {
        self.digest
    }
    pub fn definition_count(&self) -> usize {
        self.headers.len()
    }
    pub fn expanded_call_count(&self) -> usize {
        self.call_count
    }
    pub fn max_call_depth(&self) -> usize {
        self.max_depth
    }
    pub fn compiled_region_count(&self) -> usize {
        self.region_count
    }
    fn fingerprint(&self) -> [u8; 32] {
        let frames: Vec<_> = self
            .frames
            .iter()
            .map(|(n, f)| (n, frame_identity(f)))
            .collect();
        crate::content_digest::sha256(
            format!(
                "{:?}",
                (
                    (
                        self.version,
                        self.digest,
                        &self.specs,
                        &self.guards,
                        &self.headers
                    ),
                    (
                        frame_identity(&self.top),
                        frames,
                        self.call_count,
                        self.max_depth,
                        self.region_count
                    ),
                    (&self.occurrences, &self.region_guards)
                )
            )
            .as_bytes(),
        )
    }
    fn verify(&self) -> FResult<Quoted> {
        if self.version != 1
            || self.source.len() > 128 * 1024
            || !self.source.is_ascii()
            || self.digest != crate::content_digest::sha256_direct(self.source.as_bytes())
            || self.guards != guards_for(&self.specs).map_err(host_error)?
            || self.guards.values().any(|g| g.d.kind != Kind::DenseF64)
            || self.headers.len() > 2
            || self.occurrences.len() > 64
        {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        let ast = control::parse_functions(&self.source).map_err(failed)?;
        let counts = control::function_graph(&ast).map_err(failed)?;
        if counts != (self.call_count, self.max_depth)
            || !self
                .headers
                .iter()
                .eq(ast.defs.iter().map(|(n, (h, _))| (n, h)))
        {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        let count = verify_frames(
            &self.source,
            self.digest,
            &ast,
            &self.frames,
            &self.top,
            &sig(&self.guards),
        )?;
        if count != self.region_count {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        let q = quote_all(self)?;
        if q.occurrences != self.occurrences
            || q.regions != self.region_guards
            || self.seal != self.fingerprint()
        {
            return Err(reject("R_A03D_CAPABILITY", ROOT));
        }
        Ok(q)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionReceipt {
    pub ingress_unique_capacity_bytes: u64,
    pub pin_binding_work_bound: u64,
    pub host_binding_work_bound: u64,
    pub plan_literal_bytes: u64,
    pub potential_generated_bytes: u64,
    pub combined_backing_bound: u64,
    pub combined_work_bound: u64,
    pub combined_payload_bound: u64,
    pub response_bound_bytes: u64,
    pub region_compute_work_bound: u64,
    pub region_boundary_work_bound: u64,
    pub region_payload_bound: u64,
    pub call_entry_control_work_bound: u64,
    pub call_return_control_work_bound: u64,
    pub call_formal_binding_work_bound: u64,
    pub call_return_binding_work_bound: u64,
    pub call_caller_boundary_work_bound: u64,
    pub call_frame_payload_bound: u64,
    pub function_definitions: usize,
    pub compiled_numeric_regions: usize,
    pub expanded_call_count: usize,
    pub max_call_depth: usize,
    pub calls_started: usize,
    pub calls_completed: usize,
    pub numeric_regions_executed: usize,
    pub max_call_depth_seen: usize,
    pub total_kernels: usize,
    pub region_call_ids: Vec<usize>,
    pub region_kernels: Vec<usize>,
    pub region_peak_numeric_backing_bytes: Vec<u64>,
    pub after_region_numeric_backing_bytes: Vec<u64>,
    pub call_entry_occurrence_ids: Vec<usize>,
    pub call_entry_depths: Vec<usize>,
    pub call_entry_live_numeric_backing_bytes: Vec<u64>,
    pub call_return_occurrence_ids: Vec<usize>,
    pub call_return_depths: Vec<usize>,
    pub call_return_live_numeric_backing_bytes: Vec<u64>,
    pub call_return_kernel_counts: Vec<usize>,
    pub accounted_numeric_backing_peak_bytes: u64,
    pub final_live_numeric_backing_bytes: u64,
    pub frame_numeric_copy_bytes: u64,
    pub return_numeric_copy_bytes: u64,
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
pub struct FunctionResult {
    bindings: BTreeMap<String, Handle>,
    pub receipt: FunctionReceipt,
}
impl FunctionResult {
    pub fn get(&self, name: &str) -> Option<&Handle> {
        self.bindings.get(name)
    }
    pub fn bindings(&self) -> impl Iterator<Item = (&str, &Handle)> {
        self.bindings.iter().map(|(n, v)| (n.as_str(), v))
    }
}
fn job_quote(
    p: &FunctionPlan,
    q: &Quoted,
    base: &Session,
    pins: &[Handle],
    limits: JobLimits,
) -> FResult<(Ledger, FunctionReceipt)> {
    if pins.len() > 128 {
        return Err(reject("R_A03B_BINDINGS", ROOT));
    }
    let mut fixed = Ledger::default();
    for v in base.bindings.values() {
        fixed.add(&Handle(v.clone())).map_err(host_error)?;
    }
    let mut pin_work = 0;
    for pin in pins {
        pin_check(pin).map_err(host_error)?;
        fixed.add(pin).map_err(host_error)?;
        pin_work = plus(
            pin_work,
            plus(pin.0.quote().validation_words, 8)?
                .checked_mul(2)
                .ok_or_else(|| reject("R_A03D_CAPABILITY", ROOT))?,
        )?;
    }
    let ingress = fixed.bytes;
    for frame in std::iter::once(&p.top).chain(p.frames.values()) {
        for step in &frame.steps {
            if let Step::Region { plan, .. } = step {
                for ins in &plan.inst {
                    if let Op::Literal(lit) = &ins.op {
                        fixed.add(&Handle(lit.value.clone())).map_err(host_error)?;
                    }
                }
            }
        }
    }
    let l = fixed
        .bytes
        .checked_sub(ingress)
        .ok_or_else(|| reject("R_A03D_CAPABILITY", ROOT))?;
    let t = q.totals;
    let b = plus(fixed.bytes, t.generated)?;
    let host = hsum(&sig(&p.guards))?;
    let w = [
        host,
        pin_work,
        t.region_work,
        t.region_boundary,
        t.call_enter,
        t.call_return,
        t.call_formal,
        t.call_return_bind,
        t.call_caller,
    ]
    .into_iter()
    .try_fold(0, plus)?;
    let payload = plus(plus(b, t.region_payload)?, t.call_payload)?;
    for (v, cap, code) in [
        (b, limits.resident_bytes, "R_A03D_BACKING_LIMIT"),
        (w, limits.work, "R_A03D_WORK_LIMIT"),
        (payload, limits.payload_bytes, "R_A03D_PAYLOAD_LIMIT"),
    ] {
        if v > cap {
            return Err(reject(code, ROOT));
        }
    }
    let nr = q.regions.len();
    let nc = q.occurrences.len();
    let r = FunctionReceipt {
        ingress_unique_capacity_bytes: ingress,
        pin_binding_work_bound: pin_work,
        host_binding_work_bound: host,
        plan_literal_bytes: l,
        potential_generated_bytes: t.generated,
        combined_backing_bound: b,
        combined_work_bound: w,
        combined_payload_bound: payload,
        response_bound_bytes: 0,
        region_compute_work_bound: t.region_work,
        region_boundary_work_bound: t.region_boundary,
        region_payload_bound: t.region_payload,
        call_entry_control_work_bound: t.call_enter,
        call_return_control_work_bound: t.call_return,
        call_formal_binding_work_bound: t.call_formal,
        call_return_binding_work_bound: t.call_return_bind,
        call_caller_boundary_work_bound: t.call_caller,
        call_frame_payload_bound: t.call_payload,
        function_definitions: p.definition_count(),
        compiled_numeric_regions: p.compiled_region_count(),
        expanded_call_count: p.expanded_call_count(),
        max_call_depth: p.max_call_depth(),
        calls_started: 0,
        calls_completed: 0,
        numeric_regions_executed: 0,
        max_call_depth_seen: 0,
        total_kernels: 0,
        region_call_ids: Vec::with_capacity(nr),
        region_kernels: Vec::with_capacity(nr),
        region_peak_numeric_backing_bytes: Vec::with_capacity(nr),
        after_region_numeric_backing_bytes: Vec::with_capacity(nr),
        call_entry_occurrence_ids: Vec::with_capacity(nc),
        call_entry_depths: Vec::with_capacity(nc),
        call_entry_live_numeric_backing_bytes: Vec::with_capacity(nc),
        call_return_occurrence_ids: Vec::with_capacity(nc),
        call_return_depths: Vec::with_capacity(nc),
        call_return_live_numeric_backing_bytes: Vec::with_capacity(nc),
        call_return_kernel_counts: Vec::with_capacity(nc),
        accounted_numeric_backing_peak_bytes: fixed.bytes,
        final_live_numeric_backing_bytes: fixed.bytes,
        frame_numeric_copy_bytes: 0,
        return_numeric_copy_bytes: 0,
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
    Ok((fixed, r))
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn live_bytes(fixed: &Ledger, active: &[Session], regs: &[Arc<Value>]) -> FResult<u64> {
    live_numeric_backing(fixed, active, regs, #[cfg(feature = "runtime-mixed-array-experimental")] None).map_err(host_error)
}
fn check_value(v: &Arc<Value>, d: Desc, cap: u64) -> FResult<()> {
    verify_handle(
        &Handle(v.clone()),
        Guard {
            d,
            cap,
            view: d.shape.axes()[1] == 1,
        },
    )
    .map_err(host_error)
}
#[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)] fn check_boundary(base: &Session, expected: &Sig, caps: &Carry) -> FResult<()> {
    check_region_boundary(base, expected, caps, "R_A03D_CAPABILITY", #[cfg(feature = "runtime-mixed-csc-experimental")] None, #[cfg(feature = "runtime-mixed-array-experimental")] None).map_err(host_error)
}
// Zero charged bytes only after actual Arc, backing and visible borrowed span identity checks.
fn copy_charge(a: &Arc<Value>, b: &Arc<Value>) -> FResult<u64> {
    let ha = Handle(a.clone());
    let hb = Handle(b.clone());
    let x = ha.as_f64().map_err(host_error)?;
    let y = hb.as_f64().map_err(host_error)?;
    if !ha.same_handle(&hb)
        || !ha.shares_backing(&hb)
        || x.len() != y.len()
        || x.as_ptr() != y.as_ptr()
    {
        return Err(reject("R_A03D_CAPABILITY", ROOT));
    }
    Ok(0)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FunctionPhase {
    Entry,
    RegionEntry,
    Kernel,
    RegionBoundary,
    BeforeEnter,
    AfterEnter,
    BeforeReturn,
    AfterReturn,
    Commit,
}
type ProbeArgs = (FunctionPhase, &'static str, usize, usize, usize, usize);
fn cancel(probe: &mut impl FnMut(ProbeArgs) -> bool, point: ProbeArgs) -> FResult<()> {
    if probe(point) {
        Err(tagged(
            reject("R_CANCELLED", ROOT),
            point.1,
            point.2,
            point.3,
            point.4,
            point.5,
        ))
    } else {
        Ok(())
    }
}
fn cancel_span(
    probe: &mut impl FnMut(ProbeArgs) -> bool,
    point: ProbeArgs,
    s: Span,
) -> FResult<()> {
    if probe(point) {
        Err(tagged(
            reject("R_CANCELLED", s),
            point.1,
            point.2,
            point.3,
            point.4,
            point.5,
        ))
    } else {
        Ok(())
    }
}
#[cfg(test)]
struct PopWitness {
    call_id: usize,
    values: BTreeMap<String, std::sync::Weak<Value>>,
    dense: BTreeMap<String, std::sync::Weak<Dense>>,
    alive: BTreeMap<String, (bool, bool)>,
}
#[cfg(test)]
impl PopWitness {
    fn before(call_id: usize, child: &Session) -> Self {
        let values = child
            .bindings
            .iter()
            .map(|(n, v)| (n.clone(), Arc::downgrade(v)))
            .collect();
        let dense = child
            .bindings
            .iter()
            .filter_map(|(n, v)| match v.as_ref() {
                Value::Dense(d) => Some((n.clone(), Arc::downgrade(d))),
                _ => None,
            })
            .collect();
        Self {
            call_id,
            values,
            dense,
            alive: BTreeMap::new(),
        }
    }
    fn after(&mut self) {
        self.alive = self
            .values
            .iter()
            .map(|(n, w)| {
                (
                    n.clone(),
                    (
                        w.upgrade().is_some(),
                        self.dense.get(n).is_some_and(|v| v.upgrade().is_some()),
                    ),
                )
            })
            .collect();
    }
}
struct Runner<'a, P> {
    active: Vec<Session>,
    fixed: &'a Ledger,
    state: EvalState,
    r: FunctionReceipt,
    probe: &'a mut P,
    #[cfg(test)]
    pops: Vec<PopWitness>,
}
impl<P: FnMut(ProbeArgs) -> bool> Runner<'_, P> {
    fn observe_live(
        &mut self,
        v: u64,
        stage: &'static str,
        id: usize,
        depth: usize,
    ) -> FResult<()> {
        if v > self.r.combined_backing_bound {
            return Err(tagged(
                reject("R_A03D_BACKING_LIMIT", ROOT),
                stage,
                id,
                depth,
                self.r.total_kernels,
                self.r.calls_completed,
            ));
        }
        self.r.accounted_numeric_backing_peak_bytes =
            self.r.accounted_numeric_backing_peak_bytes.max(v);
        Ok(())
    }
    #[cfg_attr(all(test, feature = "runtime-mixed-csc-experimental"), rustfmt::skip)]    fn region(
        &mut self,
        plan: &Plan,
        q: &RepeatRegion,
        expected: &Sig,
        span: Span,
        id: usize,
        depth: usize,
    ) -> FResult<()> {
        let prior = self.r.total_kernels;
        let done = self.r.calls_completed;
        cancel_span(
            self.probe,
            (FunctionPhase::RegionEntry, "region", id, depth, prior, done),
            span,
        )?;
        if self.active.is_empty() {
            return Err(tagged(
                reject("R_A03D_CAPABILITY", span),
                "region",
                id,
                depth,
                prior,
                done,
            ));
        }
        let fixed = self.fixed;
        let bound = self.r.combined_backing_bound;
        let outcome = execute_numeric_region(
            RegionRun {
                plan,
                limits: Limits::default(),
                estimate: q.estimate,
                bounds: &q.bounds,
                prior,
                lifetime: RegisterLifetime::Drop, #[cfg(feature = "runtime-mixed-csc-experimental")] csc:None, #[cfg(feature = "runtime-mixed-array-experimental")] array:None,
            },
            &mut self.state,
            &mut self.active,
            |_, k| (self.probe)((FunctionPhase::Kernel, "region", id, depth, k, done)),
            // Already globally prefixed by the common numeric boundary.
            |f| tagged(failed(f), "region", id, depth, 0, done),
            |active, regs, total| {
                let peak = live_bytes(fixed, active, regs)
                    .map_err(|e| tagged(e, "region", id, depth, total, done))?;
                if peak > bound {
                    return Err(tagged(
                        reject("R_A03D_BACKING_LIMIT", ROOT),
                        "region",
                        id,
                        depth,
                        total,
                        done,
                    ));
                }
                Ok(peak)
            },
            |active, peak, total| {
                let frame = active.last().ok_or_else(|| {
                    tagged(
                        reject("R_A03D_CAPABILITY", span),
                        "region",
                        id,
                        depth,
                        total,
                        done,
                    )
                })?;
                check_boundary(frame, expected, &q.outputs)
                    .map_err(|e| tagged(e, "region", id, depth, total, done))?;
                let live = live_bytes(fixed, active, &[])
                    .map_err(|e| tagged(e, "region", id, depth, total, done))?;
                if live > peak {
                    return Err(tagged(
                        reject("R_A03D_CAPABILITY", span),
                        "region",
                        id,
                        depth,
                        total,
                        done,
                    ));
                }
                Ok((peak, live))
            },
        )?;
        debug_assert!(outcome.registers.is_none());
        let total = outcome.total_kernels;
        self.r.total_kernels = total;
        let (peak, live) = outcome.witness;
        self.r.accounted_numeric_backing_peak_bytes =
            self.r.accounted_numeric_backing_peak_bytes.max(peak);
        self.r.region_call_ids.push(id);
        self.r.region_kernels.push(outcome.kernels);
        self.r.region_peak_numeric_backing_bytes.push(peak);
        self.r.after_region_numeric_backing_bytes.push(live);
        self.r.numeric_regions_executed += 1;
        self.r.final_live_numeric_backing_bytes = live;
        cancel_span(
            self.probe,
            (
                FunctionPhase::RegionBoundary,
                "region",
                id,
                depth,
                total,
                done,
            ),
            span,
        )
    }
    fn enter_once(
        &mut self,
        q: &CallQuote,
        p: &FunctionPlan,
        parent: usize,
        parent_depth: usize,
    ) -> FResult<usize> {
        let g = &q.guard;
        let id = g.id;
        let depth = g.depth;
        let span = g.call.span;
        let prior = self.r.total_kernels;
        let done = self.r.calls_completed;
        if g.parent != parent
            || depth != parent_depth + 1
            || depth > 2
            || self.active.len() != depth
        {
            return Err(tagged(
                reject("R_A03D_CAPABILITY", span),
                "call_enter",
                id,
                depth,
                prior,
                done,
            ));
        }
        cancel_span(
            self.probe,
            (
                FunctionPhase::BeforeEnter,
                "call_enter",
                id,
                depth,
                prior,
                done,
            ),
            span,
        )?;
        let entering = (|| -> FResult<(Session, u64)> {
            let parent_frame = self
                .active
                .last()
                .ok_or_else(|| reject("R_A03D_CALL", span))?;
            let header = p
                .headers
                .get(&g.call.callee)
                .ok_or_else(|| reject("R_A03D_CALL", span))?;
            let mut bindings = BTreeMap::new();
            let mut copied = 0;
            for (formal, arg) in header.formals.iter().zip(&g.call.args) {
                let original = parent_frame
                    .bindings
                    .get(arg)
                    .ok_or_else(|| reject("R_A03D_CAPTURE", span))?;
                let v = original.clone();
                check_value(&v, g.formal_sig[formal], g.formal_caps[formal])?;
                copied = plus(copied, copy_charge(original, &v)?)?;
                bindings.insert(formal.clone(), v);
            }
            if !bindings.keys().eq(g.formal_sig.keys()) {
                return Err(reject("R_A03D_CAPABILITY", span));
            }
            Ok((Session { bindings }, copied))
        })();
        let (child, copied) =
            entering.map_err(|e| tagged(e, "call_enter", id, depth, prior, done))?;
        self.r.frame_numeric_copy_bytes = plus(self.r.frame_numeric_copy_bytes, copied)
            .map_err(|e| tagged(e, "call_enter", id, depth, prior, done))?;
        self.active.push(child);
        self.r.calls_started += 1;
        self.r.max_call_depth_seen = self.r.max_call_depth_seen.max(depth);
        let live = live_bytes(self.fixed, &self.active, &[])
            .map_err(|e| tagged(e, "call_enter", id, depth, prior, done))?;
        self.observe_live(live, "call_enter", id, depth)?;
        self.r.call_entry_occurrence_ids.push(id);
        self.r.call_entry_depths.push(depth);
        self.r.call_entry_live_numeric_backing_bytes.push(live);
        cancel_span(
            self.probe,
            (
                FunctionPhase::AfterEnter,
                "call_enter",
                id,
                depth,
                prior,
                done,
            ),
            span,
        )?;
        Ok(prior)
    }
    fn return_once(&mut self, q: &CallQuote, prior: usize) -> FResult<()> {
        let g = &q.guard;
        let id = g.id;
        let depth = g.depth;
        let span = g.call.span;
        let total = self.r.total_kernels;
        let done = self.r.calls_completed;
        cancel_span(
            self.probe,
            (
                FunctionPhase::BeforeReturn,
                "call_return",
                id,
                depth,
                total,
                done,
            ),
            span,
        )?;
        let returning = (|| -> FResult<u64> {
            let child = self
                .active
                .last()
                .ok_or_else(|| reject("R_A03D_RETURN", span))?;
            let ret = child
                .bindings
                .get(&g.return_name)
                .ok_or_else(|| reject("R_A03D_RETURN", span))?
                .clone();
            check_value(&ret, g.return_desc, g.return_cap)?;
            #[cfg(test)]
            let mut witness = PopWitness::before(id, child);
            drop(
                self.active
                    .pop()
                    .ok_or_else(|| reject("R_A03D_RETURN", span))?,
            );
            let parent = self
                .active
                .last_mut()
                .ok_or_else(|| reject("R_A03D_RETURN", span))?;
            parent.bindings.insert(g.call.target.clone(), ret.clone());
            let returned = parent
                .bindings
                .get(&g.call.target)
                .ok_or_else(|| reject("R_A03D_RETURN", span))?;
            let copied = copy_charge(&ret, returned)?;
            drop(ret);
            check_boundary(parent, &g.caller_sig, &g.caller_caps)?;
            #[cfg(test)]
            {
                witness.after();
                self.pops.push(witness);
            }
            Ok(copied)
        })();
        let copied = returning.map_err(|e| tagged(e, "call_return", id, depth, total, done))?;
        self.r.return_numeric_copy_bytes = plus(self.r.return_numeric_copy_bytes, copied)
            .map_err(|e| tagged(e, "call_return", id, depth, total, done))?;
        let live = live_bytes(self.fixed, &self.active, &[])
            .map_err(|e| tagged(e, "call_return", id, depth, total, done))?;
        self.observe_live(live, "call_return", id, depth)?;
        self.r.call_return_occurrence_ids.push(id);
        self.r.call_return_depths.push(depth);
        self.r.call_return_live_numeric_backing_bytes.push(live);
        self.r.call_return_kernel_counts.push(total - prior);
        self.r.calls_completed += 1;
        self.r.final_live_numeric_backing_bytes = live;
        cancel_span(
            self.probe,
            (
                FunctionPhase::AfterReturn,
                "call_return",
                id,
                depth,
                total,
                self.r.calls_completed,
            ),
            span,
        )
    }
    #[cfg(test)]
    fn call(
        &mut self,
        q: &CallQuote,
        p: &FunctionPlan,
        parent: usize,
        parent_depth: usize,
    ) -> FResult<()> {
        let g = &q.guard;
        let id = g.id;
        let depth = g.depth;
        let span = g.call.span;
        let done = self.r.calls_completed;
        let prior = self.enter_once(q, p, parent, parent_depth)?;
        let child_plan = p.frames.get(&g.call.callee).ok_or_else(|| {
            tagged(
                reject("R_A03D_CALL", span),
                "call_enter",
                id,
                depth,
                prior,
                done,
            )
        })?;
        self.frame(child_plan, &q.child, p, id, depth)?;
        self.return_once(q, prior)
    }
    #[cfg(test)]
    fn frame(
        &mut self,
        frame: &Frame,
        q: &FrameQuote,
        p: &FunctionPlan,
        id: usize,
        depth: usize,
    ) -> FResult<()> {
        if self.active.len() != depth + 1 || frame.steps.len() != q.steps.len() {
            return Err(tagged(
                reject("R_A03D_CAPABILITY", ROOT),
                "region",
                id,
                depth,
                self.r.total_kernels,
                self.r.calls_completed,
            ));
        }
        for (step, quote) in frame.steps.iter().zip(&q.steps) {
            match (step, quote) {
                (Step::Region { span, plan }, QuoteStep::Region { q, expected }) => {
                    self.region(plan, q, expected, *span, id, depth)?
                }
                (Step::Call(c), QuoteStep::Call(q)) if c == &q.guard.call => {
                    self.call(q, p, id, depth)?
                }
                _ => {
                    return Err(tagged(
                        reject("R_A03D_CAPABILITY", ROOT),
                        "region",
                        id,
                        depth,
                        self.r.total_kernels,
                        self.r.calls_completed,
                    ));
                }
            }
        }
        Ok(())
    }
}
struct FunctionView<'a> {
    plan: &'a FunctionPlan,
    quote: &'a Quoted,
}
struct FrameView<'a> {
    frame: &'a Frame,
    quote: &'a FrameQuote,
    definition: usize,
    header: Option<&'a FunctionHeader>,
    incoming: Option<(c2::CallMeta, &'a QuoteStep)>,
}
impl<'a> FunctionView<'a> {
    fn new(plan: &'a FunctionPlan, quote: &'a Quoted) -> Self {
        Self { plan, quote }
    }
    fn occurrence(
        &self,
        at: c2::BlockId,
        parent: usize,
        parent_depth: usize,
        site: &CallSite,
        quoted: &CallQuote,
    ) -> c2::ControlResult<(c2::CallMeta, &'a Frame, &'a FunctionHeader)> {
        let p = self.plan;
        let g = &quoted.guard;
        let (index, (name, child)) = p
            .frames
            .iter()
            .enumerate()
            .find(|(_, (n, _))| n.as_str() == site.callee.as_str())
            .ok_or(c2::fault("C5_CALL", Some(at)))?;
        let header = p.headers.get(name).ok_or(c2::fault("C5_CALL", Some(at)))?;
        let stored =
            g.id.checked_sub(1)
                .and_then(|i| p.occurrences.get(i))
                .ok_or(c2::fault("C5_OCCURRENCE", Some(at)))?;
        if &g.call != site
            || g.parent != parent
            || g.depth != parent_depth + 1
            || g.depth > 2
            || stored.id != g.id
            || stored.parent != g.parent
            || stored.depth != g.depth
            || stored.call != g.call
            || child.steps.len() != quoted.child.steps.len()
        {
            return Err(c2::fault("C5_OCCURRENCE", Some(at)));
        }
        Ok((
            c2::CallMeta {
                id: g.id,
                parent,
                depth: g.depth,
                at,
                callee: index + 1,
                continuation: c2::id(at.def, at.step + 1),
                child_end: child.steps.len(),
            },
            child,
            header,
        ))
    }
    fn resolve(&self, pos: c2::Position) -> c2::ControlResult<FrameView<'a>> {
        if pos.depth > 2 || pos.depth > self.plan.max_depth {
            return Err(c2::fault("C5_FRAME", Some(pos.pc)));
        }
        let mut frame = &self.plan.top;
        let mut quote = &self.quote.top;
        let mut definition = 0;
        let mut call_id = 0;
        let mut header = None;
        let mut incoming = None;
        for (depth, &step) in pos.path[..pos.depth].iter().enumerate() {
            let at = c2::id(definition, step);
            let site = frame
                .steps
                .get(step)
                .ok_or(c2::fault("C5_PATH", Some(at)))?;
            let q = quote
                .steps
                .get(step)
                .ok_or(c2::fault("C5_PATH", Some(at)))?;
            let (Step::Call(site), QuoteStep::Call(quoted)) = (site, q) else {
                return Err(c2::fault("C5_PATH", Some(at)));
            };
            let (meta, child, h) = self.occurrence(at, call_id, depth, site, quoted)?;
            definition = meta.callee;
            call_id = meta.id;
            header = Some(h);
            incoming = Some((meta, q));
            frame = child;
            quote = &quoted.child;
        }
        if pos.pc.def != definition
            || pos.call_id != call_id
            || frame.steps.len() != quote.steps.len()
            || pos.pc.step > frame.steps.len()
        {
            return Err(c2::fault("C5_FRAME", Some(pos.pc)));
        }
        Ok(FrameView {
            frame,
            quote,
            definition,
            header,
            incoming,
        })
    }
}
impl c2::GraphView for FunctionView<'_> {
    type Quote = QuoteStep;
    fn root_ok(&self) -> bool {
        self.plan.frames.len() <= 2
            && self.plan.top.steps.len() == self.quote.top.steps.len()
            && self.plan.call_count == self.quote.occurrences.len()
    }
    fn schedule(&self) -> c2::Schedule {
        c2::Schedule::Functions {
            calls: self.quote.occurrences.len(),
            regions: self.quote.regions.len(),
            max_depth: self.plan.max_depth,
            root_end: self.plan.top.steps.len(),
        }
    }
    fn node(&self, pc: c2::BlockId) -> c2::ControlResult<c2::Node<'_, QuoteStep>> {
        self.node_at(c2::Position::root(pc))
    }
    fn node_at(&self, pos: c2::Position) -> c2::ControlResult<c2::Node<'_, QuoteStep>> {
        let f = self.resolve(pos)?;
        let at = c2::id(f.definition, pos.pc.step);
        let i = at.step;
        let mut node = if i < f.frame.steps.len() {
            let step = &f.frame.steps[i];
            let q = &f.quote.steps[i];
            match (step, q) {
                (Step::Region { span, plan }, QuoteStep::Region { .. }) => c2::Node::new(
                    c2::function_region_meta(at, *span),
                    Some(c2::RegionRef {
                        plan: plan.as_ref(),
                        quote: q,
                    }),
                ),
                (Step::Call(site), QuoteStep::Call(quoted)) => {
                    let (meta, _, _) = self.occurrence(at, pos.call_id, pos.depth, site, quoted)?;
                    let mut n =
                        c2::Node::new(c2::function_call_meta(at, meta.callee, site.span), None);
                    n.call = Some(c2::CallRef { meta, quote: q });
                    n
                }
                _ => return Err(c2::fault("C5_QUOTE", Some(at))),
            }
        } else {
            let mut n = c2::Node::new(
                c2::function_terminal_meta(at, f.header.map(|h| h.end)),
                None,
            );
            if let Some((meta, q)) = f.incoming {
                n.call = Some(c2::CallRef { meta, quote: q });
            }
            n
        };
        node.frame = Some(c2::FrameMeta {
            call_id: pos.call_id,
            depth: pos.depth,
            end: f.frame.steps.len(),
        });
        Ok(node)
    }
}

struct FunctionHooks<'r, 'a, 'p, P> {
    runner: &'r mut Runner<'a, P>,
    plan: &'p FunctionPlan,
    quote: &'p Quoted,
    pins: &'p [Handle],
    stage: &'static str,
    call_id: usize,
    depth: usize,
    span: Span,
}
fn function_fault(code: &'static str, b: c2::BlockId) -> c2::DispatchError<FunctionError> {
    c2::DispatchError::Internal(c2::fault(code, Some(b)))
}
impl<P: FnMut(ProbeArgs) -> bool> c2::Hooks for FunctionHooks<'_, '_, '_, P> {
    type Quote = QuoteStep;
    type Bank = ();
    type Output = ();
    type RouteError = FunctionError;
    fn region(
        &mut self,
        b: &c2::Node<'_, QuoteStep>,
        visit: c2::Visit,
    ) -> c2::Result<(), FunctionError> {
        let at = b.meta.id;
        let v = visit.function.ok_or(function_fault("C5_REGION", at))?;
        let r = b.region.as_ref().ok_or(function_fault("C5_REGION", at))?;
        let QuoteStep::Region { q, expected } = r.quote else {
            return Err(function_fault("C5_QUOTE", at));
        };
        let span = b.meta.span.ok_or(function_fault("C5_REGION", at))?;
        let g = self
            .plan
            .region_guards
            .get(v.region_ordinal)
            .ok_or(function_fault("C5_REGION_GUARD", at))?;
        let actual = self
            .quote
            .regions
            .get(v.region_ordinal)
            .ok_or(function_fault("C5_REGION_GUARD", at))?;
        if b.meta.role != c2::Role::Region
            || v.occurrence.is_some()
            || self.runner.active.len() != v.frame_depth + 1
            || self.runner.r.numeric_regions_executed != v.region_ordinal
            || g.call_id != v.frame_call_id
            || g.step_index != at.step
            || actual.call_id != v.frame_call_id
            || actual.step_index != at.step
        {
            return Err(function_fault("C5_REGION_GUARD", at));
        }
        self.stage = "region";
        self.call_id = v.frame_call_id;
        self.depth = v.frame_depth;
        self.span = span;
        Ok(self
            .runner
            .region(r.plan, q, expected, span, v.frame_call_id, v.frame_depth)?)
    }
    fn predicate(
        &mut self,
        b: &c2::BlockMeta,
        _left: usize,
        _right: usize,
        _bank: (),
    ) -> c2::Result<bool, FunctionError> {
        Err(function_fault("C5_PREDICATE", b.id))
    }
    fn jump(&mut self, b: &c2::BlockMeta, _bank: ()) -> c2::Result<(), FunctionError> {
        if b.role != c2::Role::Region {
            return Err(function_fault("C5_JUMP", b.id));
        }
        Ok(())
    }
    fn enter(
        &mut self,
        b: &c2::Node<'_, QuoteStep>,
        visit: c2::Visit,
    ) -> c2::Result<usize, FunctionError> {
        let at = b.meta.id;
        let v = visit.function.ok_or(function_fault("C5_CALL", at))?;
        let c = b.call.as_ref().ok_or(function_fault("C5_CALL", at))?;
        let QuoteStep::Call(q) = c.quote else {
            return Err(function_fault("C5_CALL", at));
        };
        let g = &q.guard;
        if b.meta.role != c2::Role::Call
            || v.occurrence != Some(g.id)
            || c.meta.id != g.id
            || g.parent != v.frame_call_id
            || g.depth != v.frame_depth + 1
            || self.runner.r.calls_started + 1 != g.id
        {
            return Err(function_fault("C5_OCCURRENCE", at));
        }
        self.stage = "call_enter";
        self.call_id = g.id;
        self.depth = g.depth;
        self.span = g.call.span;
        Ok(self
            .runner
            .enter_once(q, self.plan, v.frame_call_id, v.frame_depth)?)
    }
    fn return_call(
        &mut self,
        b: &c2::Node<'_, QuoteStep>,
        visit: c2::Visit,
        prior: usize,
    ) -> c2::Result<(), FunctionError> {
        let at = b.meta.id;
        let v = visit.function.ok_or(function_fault("C5_RETURN", at))?;
        let c = b.call.as_ref().ok_or(function_fault("C5_RETURN", at))?;
        let QuoteStep::Call(q) = c.quote else {
            return Err(function_fault("C5_RETURN", at));
        };
        let g = &q.guard;
        if b.meta.role != c2::Role::Return
            || v.occurrence != Some(g.id)
            || g.id != v.frame_call_id
            || g.depth != v.frame_depth
            || c.meta.id != g.id
            || prior != v.entry_prefix
            || self.runner.active.len() != v.frame_depth + 1
        {
            return Err(function_fault("C5_RETURN", at));
        }
        self.stage = "call_return";
        self.call_id = g.id;
        self.depth = g.depth;
        self.span = g.call.span;
        Ok(self.runner.return_once(q, prior)?)
    }
    fn finish(&mut self, b: &c2::BlockMeta, _bank: ()) -> c2::Result<(), FunctionError> {
        Err(function_fault("C5_FINISH", b.id))
    }
    fn finish_control(&mut self, b: &c2::BlockMeta) -> c2::Result<(), FunctionError> {
        if b.role != c2::Role::Finish {
            return Err(function_fault("C5_FINISH", b.id));
        }
        self.stage = "commit";
        self.call_id = 0;
        self.depth = 0;
        self.span = ROOT;
        let runner = &mut self.runner;
        let total = runner.r.total_kernels;
        let done = runner.r.calls_completed;
        if runner.active.len() != 1
            || done != self.plan.expanded_call_count()
            || runner.r.calls_started != done
            || runner.r.numeric_regions_executed != self.quote.regions.len()
            || runner.r.max_call_depth_seen != self.plan.max_call_depth()
        {
            return Err(tagged(
                reject("R_A03D_CAPABILITY", ROOT),
                "commit",
                0,
                0,
                total,
                done,
            )
            .into());
        }
        for pin in self.pins {
            pin_check(pin).map_err(|e| tagged(host_error(e), "commit", 0, 0, total, done))?;
        }
        let live = live_bytes(runner.fixed, &runner.active, &[])
            .map_err(|e| tagged(e, "commit", 0, 0, total, done))?;
        runner.observe_live(live, "commit", 0, 0)?;
        runner.r.final_live_numeric_backing_bytes = live;
        cancel(
            runner.probe,
            (FunctionPhase::Commit, "commit", 0, 0, total, done),
        )?;
        Ok(())
    }
    #[cfg(any(test, feature = "runtime-mixed-host-experimental"))]
    fn kernels(&self) -> usize {
        self.runner.r.total_kernels
    }
    #[cfg(any(test, feature = "runtime-mixed-host-experimental"))]
    fn function_progress(&self) -> c2::FunctionProgress {
        c2::FunctionProgress {
            calls_started: self.runner.r.calls_started,
            calls_completed: self.runner.r.calls_completed,
            regions: self.runner.r.numeric_regions_executed,
            active_frames: self.runner.active.len(),
        }
    }
}
fn run_function_steps(
    p: &FunctionPlan,
    q: &Quoted,
    runner: &mut Runner<'_, impl FnMut(ProbeArgs) -> bool>,
    pins: &[Handle],
) -> FResult<()> {
    let view = FunctionView::new(p, q);
    let mut h = FunctionHooks {
        runner,
        plan: p,
        quote: q,
        pins,
        stage: "preflight",
        call_id: 0,
        depth: 0,
        span: ROOT,
    };
    match c2::drive(&view, &mut h) {
        Ok(()) => Ok(()),
        Err(c2::DispatchError::Legacy(e)) => Err(e),
        Err(c2::DispatchError::Internal(mut e)) => {
            e.kernels = h.runner.r.total_kernels;
            #[cfg(test)]
            c2::observer::fault(e);
            let _ = (e.code, e.block);
            Err(tagged(
                reject("R_A03D_CAPABILITY", h.span),
                h.stage,
                h.call_id,
                h.depth,
                e.kernels,
                h.runner.r.calls_completed,
            ))
        }
    }
}

#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn functions_probed(
    p: &FunctionPlan,
    values: &Named,
    pins: &[Handle],
    limits: JobLimits,
    probe: &mut impl FnMut(ProbeArgs) -> bool,
) -> FResult<FunctionResult> {
    cancel(probe, (FunctionPhase::Entry, "preflight", 0, 0, 0, 0))?;
    limits.validate().map_err(host_error)?;
    let q = p.verify()?;
    let base = bind_guards(
        &p.guards,
        values,
        None,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        None, #[cfg(feature = "runtime-mixed-array-experimental")] None,
    )
    .map_err(host_error)?;
    let (fixed, r) = job_quote(p, &q, &base, pins, limits)?;
    for frame in std::iter::once(&p.top).chain(p.frames.values()) {
        for step in &frame.steps {
            if let Step::Region { plan, .. } = step {
                verify_compiler_witness(plan).map_err(failed)?;
            }
        }
    }
    verify_control_witness(p.control_witness, p.seal).map_err(failed)?;
    let mut runner = Runner {
        active: vec![base],
        fixed: &fixed,
        state: EvalState {
            bounds: vec![],
            resident: limits.resident_bytes,
            storage: StorageReceipt::default(),
            sparse: None,
        },
        r,
        probe,
        #[cfg(test)]
        pops: vec![],
    };
    run_function_steps(p, &q, &mut runner, pins)?;
    let total = runner.r.total_kernels;
    let done = runner.r.calls_completed;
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
    let top = runner.active.pop().ok_or_else(|| {
        tagged(
            reject("R_A03D_CAPABILITY", ROOT),
            "commit",
            0,
            0,
            total,
            done,
        )
    })?;
    Ok(FunctionResult {
        bindings: top
            .bindings
            .into_iter()
            .map(|(n, v)| (n, Handle(v)))
            .collect(),
        receipt: runner.r,
    })
}
#[cfg(test)]
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn functions_probed_legacy_reference(
    p: &FunctionPlan,
    values: &Named,
    pins: &[Handle],
    limits: JobLimits,
    probe: &mut impl FnMut(ProbeArgs) -> bool,
) -> FResult<FunctionResult> {
    cancel(probe, (FunctionPhase::Entry, "preflight", 0, 0, 0, 0))?;
    limits.validate().map_err(host_error)?;
    let q = p.verify()?;
    let base = bind_guards(
        &p.guards,
        values,
        None,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        None, #[cfg(feature = "runtime-mixed-array-experimental")] None,
    )
    .map_err(host_error)?;
    let (fixed, r) = job_quote(p, &q, &base, pins, limits)?;
    for frame in std::iter::once(&p.top).chain(p.frames.values()) {
        for step in &frame.steps {
            if let Step::Region { plan, .. } = step {
                verify_compiler_witness(plan).map_err(failed)?;
            }
        }
    }
    verify_control_witness(p.control_witness, p.seal).map_err(failed)?;
    let mut runner = Runner {
        active: vec![base],
        fixed: &fixed,
        state: EvalState {
            bounds: vec![],
            resident: limits.resident_bytes,
            storage: StorageReceipt::default(),
            sparse: None,
        },
        r,
        probe,
        #[cfg(test)]
        pops: vec![],
    };
    runner.frame(&p.top, &q.top, p, 0, 0)?;
    let total = runner.r.total_kernels;
    let done = runner.r.calls_completed;
    if runner.active.len() != 1
        || done != p.expanded_call_count()
        || runner.r.calls_started != done
        || runner.r.numeric_regions_executed != q.regions.len()
        || runner.r.max_call_depth_seen != p.max_call_depth()
    {
        return Err(tagged(
            reject("R_A03D_CAPABILITY", ROOT),
            "commit",
            0,
            0,
            total,
            done,
        ));
    }
    for pin in pins {
        pin_check(pin).map_err(|e| tagged(host_error(e), "commit", 0, 0, total, done))?;
    }
    let live = live_bytes(&fixed, &runner.active, &[])
        .map_err(|e| tagged(e, "commit", 0, 0, total, done))?;
    runner.observe_live(live, "commit", 0, 0)?;
    runner.r.final_live_numeric_backing_bytes = live;
    cancel(
        runner.probe,
        (FunctionPhase::Commit, "commit", 0, 0, total, done),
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
    let top = runner.active.pop().ok_or_else(|| {
        tagged(
            reject("R_A03D_CAPABILITY", ROOT),
            "commit",
            0,
            0,
            total,
            done,
        )
    })?;
    Ok(FunctionResult {
        bindings: top
            .bindings
            .into_iter()
            .map(|(n, v)| (n, Handle(v)))
            .collect(),
        receipt: runner.r,
    })
}
/// Execute the whole verified call program as one fresh typed transaction.
pub fn execute_functions(
    p: &FunctionPlan,
    values: &Named,
    pins: &[Handle],
    limits: JobLimits,
    cancel_flag: &AtomicBool,
) -> FResult<FunctionResult> {
    functions_probed(p, values, pins, limits, &mut |_| {
        cancel_flag.load(Ordering::Acquire)
    })
}
#[cfg(test)]
fn compare_trusted_frame(
    a: &Frame,
    e: &Frame,
    route: &str,
    comparison: &mut crate::runtime_foundation::trusted_compare::Comparison,
) -> crate::runtime_foundation::trusted_compare::CompareResult {
    use crate::runtime_foundation::trusted_compare::{
        MismatchKind::*, compare_numeric_structure, mismatch, require,
    };
    require(a.entry == e.entry, InputSignature, route, None)?;
    require(a.out == e.out, Descriptor, route, None)?;
    require(
        a.steps.len() == e.steps.len(),
        Structure,
        route,
        Some(a.steps.len().min(e.steps.len())),
    )?;
    for (index, (a, e)) in a.steps.iter().zip(&e.steps).enumerate() {
        let path = format!("{route}.steps.{index}");
        match e {
            Step::Region { span, plan } => {
                let Step::Region {
                    span: actual_span,
                    plan: actual_plan,
                } = a
                else {
                    return Err(mismatch(Structure, &path, Some(index)));
                };
                require(actual_span == span, Span, &path, Some(index))?;
                compare_numeric_structure(actual_plan, plan, Policy::default(), &path, comparison)?;
            }
            Step::Call(expected) => {
                let Step::Call(actual) = a else {
                    return Err(mismatch(Structure, &path, Some(index)));
                };
                require(actual == expected, CallSite, &path, Some(index))?;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
fn compare_trusted_functions(
    candidate: &FunctionPlan,
    source: &str,
    specs: &[InputSpec],
) -> crate::runtime_foundation::trusted_compare::CompareResult {
    use crate::runtime_foundation::trusted_compare::{
        Comparison, MismatchKind::*, mismatch, ordered, require,
    };
    let route = "functions";
    require(
        candidate.source.as_bytes() == source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(candidate.version == 1, Profile, route, None)?;
    let expected =
        FunctionPlan::compile(source, specs).map_err(|_| mismatch(TrustedCompile, route, None))?;
    ordered(&candidate.specs, &expected.specs, Specs, route)?;
    require(candidate.guards == expected.guards, Guards, route, None)?;
    require(
        candidate.headers.keys().eq(expected.headers.keys()),
        Structure,
        "functions.headers",
        None,
    )?;
    for (name, a) in &candidate.headers {
        let e = &expected.headers[name];
        let path = format!("functions.defs.{name}.header");
        require(
            a.name == e.name && a.ret == e.ret && a.formals == e.formals,
            Structure,
            &path,
            None,
        )?;
        require(a.span == e.span && a.end == e.end, Span, &path, None)?;
    }
    require(
        candidate.call_count == expected.call_count
            && candidate.max_depth == expected.max_depth
            && candidate.region_count == expected.region_count,
        Structure,
        route,
        None,
    )?;
    require(
        candidate.frames.keys().eq(expected.frames.keys()),
        Structure,
        "functions.defs",
        None,
    )?;
    let mut comparison = Comparison::default();
    compare_trusted_frame(
        &candidate.top,
        &expected.top,
        "functions.top",
        &mut comparison,
    )?;
    for (name, a) in &candidate.frames {
        compare_trusted_frame(
            a,
            &expected.frames[name],
            &format!("functions.defs.{name}"),
            &mut comparison,
        )?;
    }
    require(
        candidate.occurrences.len() == expected.occurrences.len(),
        Guards,
        "functions.occurrences",
        Some(candidate.occurrences.len().min(expected.occurrences.len())),
    )?;
    for (i, (a, e)) in candidate
        .occurrences
        .iter()
        .zip(&expected.occurrences)
        .enumerate()
    {
        require(a.call == e.call, CallSite, "functions.occurrences", Some(i))?;
        require(a == e, Guards, "functions.occurrences", Some(i))?;
    }
    ordered(
        &candidate.region_guards,
        &expected.region_guards,
        Guards,
        "functions.region_guards",
    )?;
    comparison.identity(route, None, Some(candidate.digest), Some(expected.digest));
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
mod tests {
    #[test]
    fn runtime_a03e0c_c5_compact_c1_occurrence_paths() {
        use super::super::super::{c1, region_execution::observer as obs};
        use c2::GraphView;
        let p = public_plan();
        let q = p.verify().unwrap();
        let l = JobLimits::default();
        let values = input(vec![8., 4.]);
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
        let (_, receipt) = job_quote(&p, &q, &base, &[], l).unwrap();
        obs::take();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let g = project_c1_functions(&p, &q, &receipt, l).unwrap();
        let view = FunctionView::new(&p, &q);
        let groups = [
            (0, 0, 0, [0, 0], 2),
            (2, 1, 1, [1, 0], 2),
            (1, 2, 2, [1, 0], 1),
            (1, 3, 2, [1, 1], 1),
        ];
        for (def, call_id, depth, path, end) in groups {
            for step in 0..=end {
                let pc = c2::id(def, step);
                let n = view
                    .node_at(c2::Position {
                        pc,
                        call_id,
                        depth,
                        path,
                    })
                    .unwrap();
                let b = &g.definitions[def].blocks[step];
                assert_eq!(
                    (n.meta.id, n.meta.role, n.meta.span),
                    (b.id, b.role, b.span)
                );
                assert_eq!(
                    n.frame,
                    Some(c2::FrameMeta {
                        call_id,
                        depth,
                        end
                    })
                );
                assert_eq!(n.meta.edges.iter().flatten().count(), b.edges.len());
                for (a, b) in n.meta.edges.iter().flatten().zip(&b.edges) {
                    assert_eq!(
                        (
                            a.role,
                            a.ordinal,
                            a.target,
                            a.scope_delta,
                            a.release,
                            a.span
                        ),
                        (
                            b.role,
                            b.ordinal,
                            b.target,
                            b.scope_delta,
                            b.release,
                            b.span
                        )
                    );
                }
                match (&b.term, n.meta.term) {
                    (c1::Term::Jump, c2::Terminator::Jump)
                    | (c1::Term::Finish, c2::Terminator::Finish)
                    | (c1::Term::Return { .. }, c2::Terminator::Return) => {}
                    (c1::Term::Call { callee, .. }, c2::Terminator::Call { callee: actual }) => {
                        assert_eq!(*callee, actual)
                    }
                    _ => panic!("compact C1 terminator mismatch"),
                }
                if let Some(r) = n.region.as_ref() {
                    let ctx = g
                        .contexts
                        .iter()
                        .find(|c| c.call_id == call_id && c.block == pc)
                        .unwrap();
                    let QuoteStep::Region { q, expected } = r.quote else {
                        panic!("actual quote kind")
                    };
                    assert!(
                        std::ptr::eq(r.plan, b.region.unwrap()) && std::ptr::eq(r.plan, ctx.plan)
                    );
                    assert_eq!(q.estimate, ctx.estimate);
                    assert!(
                        std::ptr::eq(q.bounds.as_slice(), ctx.bounds)
                            && std::ptr::eq(&q.outputs, ctx.outputs)
                            && std::ptr::eq(expected, ctx.expected_output.unwrap())
                    );
                    let stored = ctx.guard.as_ref().unwrap();
                    assert_eq!((stored.call_id, stored.step_index), (call_id, step));
                } else {
                    assert!(b.region.is_none());
                }
                if let Some(c) = n.call.as_ref() {
                    let o = &g.occurrences[c.meta.id - 1];
                    let QuoteStep::Call(q) = c.quote else {
                        panic!("actual call quote kind")
                    };
                    assert_eq!(
                        (
                            c.meta.id,
                            c.meta.parent,
                            c.meta.depth,
                            c.meta.at,
                            c.meta.callee,
                            c.meta.continuation
                        ),
                        (o.id, o.parent, o.depth, o.at, o.callee, o.continuation)
                    );
                    assert!(std::ptr::eq(o.site, &q.guard.call));
                    assert!(std::ptr::eq(o.formal_caps, &q.guard.formal_caps));
                    assert!(std::ptr::eq(o.out_caps, &q.child.out_caps));
                    if n.meta.role == c2::Role::Return {
                        assert_eq!(c.meta.id, call_id);
                        let c1::Term::Return { slot } = &b.term else {
                            panic!("return")
                        };
                        assert_eq!(slot, &q.guard.return_name);
                    }
                }
            }
        }
        let leaf_a = c2::Position {
            pc: c2::id(1, 0),
            call_id: 2,
            depth: 2,
            path: [1, 0],
        };
        let leaf_b = c2::Position {
            pc: c2::id(1, 0),
            call_id: 3,
            depth: 2,
            path: [1, 1],
        };
        let a = view.node_at(leaf_a).unwrap().region.unwrap();
        let b = view.node_at(leaf_b).unwrap().region.unwrap();
        assert!(std::ptr::eq(a.plan, b.plan));
        assert!(!std::ptr::eq(a.quote, b.quote));
        let enter = view
            .node_at(c2::Position {
                pc: c2::id(2, 0),
                call_id: 1,
                depth: 1,
                path: [1, 0],
            })
            .unwrap()
            .call
            .unwrap();
        let ret = view
            .node_at(c2::Position {
                pc: c2::id(1, 1),
                ..leaf_a
            })
            .unwrap()
            .call
            .unwrap();
        assert_eq!(enter.meta, ret.meta);
        assert!(std::ptr::eq(enter.quote, ret.quote));
        let bad = c2::Position {
            path: leaf_b.path,
            ..leaf_a
        };
        assert_eq!(view.node_at(bad).err().unwrap().code, "C5_FRAME");
        assert_eq!(obs::take(), obs::Counts::default());
        assert_eq!(take_compiler_observations(), (0, 0, 0));
        assert_eq!(take_control_issues(), 0);
        assert_eq!(take_source_ownership_count(), 0);
    }
    fn c5_expected() -> Vec<c2::FunctionTransition> {
        use c2::{EdgeRole as E, Phase as P, Role as R};
        fn row(
            phase: c2::Phase,
            at: (usize, usize, c2::Role),
            edge: Option<(c2::EdgeRole, usize, usize)>,
            source: (usize, usize, Option<usize>, usize),
            kernels: usize,
            state: (usize, usize, usize, usize),
        ) -> c2::FunctionTransition {
            c2::FunctionTransition {
                transition: c2::Transition {
                    phase,
                    block: c2::id(at.0, at.1),
                    role: at.2,
                    edge: edge.map(|e| e.0),
                    next: edge.map(|e| c2::id(e.1, e.2)),
                    kernels,
                    depth: source.1 + 1,
                },
                frame_call_id: source.0,
                occurrence: source.2,
                frame_depth: source.1,
                entry_prefix: source.3,
                receipt_calls_started: state.0,
                receipt_calls_completed: state.1,
                receipt_regions: state.2,
                cursor_calls_started: state.0,
                cursor_calls_completed: state.1,
                cursor_regions: state.2,
                active_frames: state.3,
                cursor_frames: state.3,
            }
        }
        vec![
            row(
                P::Dispatch,
                (0, 0, R::Region),
                None,
                (0, 0, None, 0),
                0,
                (0, 0, 0, 1),
            ),
            row(
                P::RegionComplete,
                (0, 0, R::Region),
                None,
                (0, 0, None, 0),
                0,
                (0, 0, 1, 1),
            ),
            row(
                P::Edge,
                (0, 0, R::Region),
                Some((E::Jump, 0, 1)),
                (0, 0, None, 0),
                0,
                (0, 0, 1, 1),
            ),
            row(
                P::Dispatch,
                (0, 1, R::Call),
                None,
                (0, 0, Some(1), 0),
                0,
                (0, 0, 1, 1),
            ),
            row(
                P::Edge,
                (0, 1, R::Call),
                Some((E::Enter, 2, 0)),
                (0, 0, Some(1), 0),
                0,
                (1, 0, 1, 2),
            ),
            row(
                P::Dispatch,
                (2, 0, R::Call),
                None,
                (1, 1, Some(2), 0),
                0,
                (1, 0, 1, 2),
            ),
            row(
                P::Edge,
                (2, 0, R::Call),
                Some((E::Enter, 1, 0)),
                (1, 1, Some(2), 0),
                0,
                (2, 0, 1, 3),
            ),
            row(
                P::Dispatch,
                (1, 0, R::Region),
                None,
                (2, 2, None, 0),
                0,
                (2, 0, 1, 3),
            ),
            row(
                P::RegionComplete,
                (1, 0, R::Region),
                None,
                (2, 2, None, 0),
                2,
                (2, 0, 2, 3),
            ),
            row(
                P::Edge,
                (1, 0, R::Region),
                Some((E::Jump, 1, 1)),
                (2, 2, None, 0),
                2,
                (2, 0, 2, 3),
            ),
            row(
                P::Dispatch,
                (1, 1, R::Return),
                None,
                (2, 2, Some(2), 0),
                2,
                (2, 0, 2, 3),
            ),
            row(
                P::Edge,
                (1, 1, R::Return),
                Some((E::Continue, 2, 1)),
                (2, 2, Some(2), 0),
                2,
                (2, 1, 2, 2),
            ),
            row(
                P::Dispatch,
                (2, 1, R::Call),
                None,
                (1, 1, Some(3), 2),
                2,
                (2, 1, 2, 2),
            ),
            row(
                P::Edge,
                (2, 1, R::Call),
                Some((E::Enter, 1, 0)),
                (1, 1, Some(3), 2),
                2,
                (3, 1, 2, 3),
            ),
            row(
                P::Dispatch,
                (1, 0, R::Region),
                None,
                (3, 2, None, 2),
                2,
                (3, 1, 2, 3),
            ),
            row(
                P::RegionComplete,
                (1, 0, R::Region),
                None,
                (3, 2, None, 2),
                4,
                (3, 1, 3, 3),
            ),
            row(
                P::Edge,
                (1, 0, R::Region),
                Some((E::Jump, 1, 1)),
                (3, 2, None, 2),
                4,
                (3, 1, 3, 3),
            ),
            row(
                P::Dispatch,
                (1, 1, R::Return),
                None,
                (3, 2, Some(3), 2),
                4,
                (3, 1, 3, 3),
            ),
            row(
                P::Edge,
                (1, 1, R::Return),
                Some((E::Continue, 2, 2)),
                (3, 2, Some(3), 2),
                4,
                (3, 2, 3, 2),
            ),
            row(
                P::Dispatch,
                (2, 2, R::Return),
                None,
                (1, 1, Some(1), 0),
                4,
                (3, 2, 3, 2),
            ),
            row(
                P::Edge,
                (2, 2, R::Return),
                Some((E::Continue, 0, 2)),
                (1, 1, Some(1), 0),
                4,
                (3, 3, 3, 1),
            ),
            row(
                P::Dispatch,
                (0, 2, R::Finish),
                None,
                (0, 0, None, 0),
                4,
                (3, 3, 3, 1),
            ),
            row(
                P::Finish,
                (0, 2, R::Finish),
                None,
                (0, 0, None, 0),
                4,
                (3, 3, 3, 1),
            ),
        ]
    }
    struct C5Run {
        result: FResult<FunctionResult>,
        probes: Vec<ProbeArgs>,
        counts: super::super::super::region_execution::observer::Counts,
        trace: Vec<c2::FunctionTransition>,
        values: Named,
    }
    fn c5_run(
        p: &FunctionPlan,
        values: Named,
        l: JobLimits,
        stop: Option<usize>,
        actual: bool,
    ) -> C5Run {
        use super::super::super::region_execution::observer as obs;
        let saved = values.clone();
        let original: Vec<_> = values.iter().map(|(_, h)| bits(h)).collect();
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
            functions_probed(p, &values, &[], l, &mut probe)
        } else {
            functions_probed_legacy_reference(p, &values, &[], l, &mut probe)
        };
        let cap = c2::observer::take();
        assert!(cap.events.is_empty() && cap.repeat_events.is_empty() && cap.fault.is_none());
        if !actual {
            assert!(cap.function_events.is_empty());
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
        C5Run {
            result,
            probes,
            counts,
            trace: cap.function_events,
            values,
        }
    }
    fn c5_same(a: &C5Run, b: &C5Run) {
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
            _ => panic!("C5 old/new status mismatch"),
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
    fn runtime_a03e0c_c5_public_actual_calls_all_ordinals() {
        let p = public_plan();
        let l = JobLimits {
            resident_bytes: 112,
            work: 500,
            payload_bytes: 1040,
            response_bytes: 0,
        };
        let trace = c5_expected();
        let mut cancels = 0;
        assert_eq!(trace.len(), 23);
        for (x, y) in [(vec![8., 4.], 2f64), (vec![4., 8.], 1f64)] {
            let old = c5_run(&p, input(x.clone()), l, None, false);
            let new = c5_run(&p, input(x.clone()), l, None, true);
            c5_same(&old, &new);
            assert_eq!(new.trace, trace);
            assert_eq!(new.probes.len(), 40);
            assert_eq!(new.counts.entries, 3);
            let r = new.result.as_ref().unwrap();
            assert_eq!(bits(r.get("Y").unwrap()), [y.to_bits(), 0]);
            assert_eq!(r.receipt.call_return_kernel_counts, [2, 2, 4]);
            assert_eq!(r.receipt.call_entry_occurrence_ids, [1, 2, 3]);
            assert_eq!(r.receipt.call_return_occurrence_ids, [2, 3, 1]);
            assert_eq!(
                (
                    r.receipt.combined_backing_bound,
                    r.receipt.combined_work_bound,
                    r.receipt.combined_payload_bound
                ),
                (112, 500, 1040)
            );
            c2::observer::start();
            let api =
                execute_functions(&p, &input(x.clone()), &[], l, &AtomicBool::new(false)).unwrap();
            let cap = c2::observer::take();
            assert!(cap.events.is_empty() && cap.repeat_events.is_empty() && cap.fault.is_none());
            assert_eq!(cap.function_events, trace);
            assert_eq!(api.receipt, r.receipt);
            assert_eq!(bits(api.get("Y").unwrap()), bits(r.get("Y").unwrap()));
            for (i, pt) in old.probes.iter().copied().enumerate() {
                let old = c5_run(&p, input(x.clone()), l, Some(i), false);
                let new = c5_run(&p, input(x.clone()), l, Some(i), true);
                c5_same(&old, &new);
                let e = new.result.as_ref().unwrap_err();
                assert_eq!(
                    (
                        e.code,
                        e.stage,
                        e.call_id,
                        e.depth,
                        e.kernels_started,
                        e.calls_completed
                    ),
                    ("R_CANCELLED", pt.1, pt.2, pt.3, pt.4, pt.5)
                );
                assert_eq!(new.probes.len(), i + 1);
                let len = match (pt.1, pt.2) {
                    ("preflight", 0) => 0,
                    ("region", 0) => 1,
                    ("call_enter", 1) => 4,
                    ("call_enter", 2) => 6,
                    ("region", 2) => 8,
                    ("call_return", 2) => 11,
                    ("call_enter", 3) => 13,
                    ("region", 3) => 15,
                    ("call_return", 3) => 18,
                    ("call_return", 1) => 20,
                    ("commit", 0) => 22,
                    _ => panic!("old callback stage"),
                };
                assert_eq!(new.trace, trace[..len]);
                cancels += 1;
            }
        }
        assert_eq!(cancels, 80);
        for (short, code) in [
            (
                JobLimits {
                    resident_bytes: 111,
                    ..l
                },
                "R_A03D_BACKING_LIMIT",
            ),
            (JobLimits { work: 499, ..l }, "R_A03D_WORK_LIMIT"),
            (
                JobLimits {
                    payload_bytes: 1039,
                    ..l
                },
                "R_A03D_PAYLOAD_LIMIT",
            ),
        ] {
            let old = c5_run(&p, input(vec![8., 4.]), short, None, false);
            let new = c5_run(&p, input(vec![8., 4.]), short, None, true);
            c5_same(&old, &new);
            assert_eq!(new.result.unwrap_err().code, code);
            assert_eq!(new.counts.entries, 0);
            assert!(new.trace.is_empty());
        }
    }
    #[test]
    fn runtime_a03e0c_c5_max_calls_regions_and_trace() {
        let mut source = String::from("function R=f(U);R=U;end;S=X;");
        for _ in 0..64 {
            source.push_str("T=call(f,S);S=T;");
        }
        source.push_str("Y=S;");
        let p = FunctionPlan::compile(&source, &[InputSpec::dense("X", [1, 1], 8, false)]).unwrap();
        let values = || vec![("X".into(), Handle::dense([1, 1], vec![-0.]).unwrap())];
        let l = JobLimits::default();
        let old = c5_run(&p, values(), l, None, false);
        let new = c5_run(&p, values(), l, None, true);
        c5_same(&old, &new);
        let r = new.result.as_ref().unwrap();
        assert_eq!(
            (
                r.receipt.calls_started,
                r.receipt.calls_completed,
                r.receipt.numeric_regions_executed,
                r.receipt.max_call_depth_seen,
                r.receipt.total_kernels
            ),
            (64, 64, 129, 1, 0)
        );
        assert_eq!(new.trace.len(), 645);
        assert_eq!(new.counts.entries, 129);
        assert!(r.get("Y").unwrap().same_handle(&new.values[0].1));
        assert_eq!(bits(r.get("Y").unwrap()), [(-0f64).to_bits()]);
    }
    #[test]
    fn runtime_a03e0c_c1_public_function_projection() {
        use super::super::super::c1::*;
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let specs = [
            InputSpec::dense("M", [1, 1], 8, false),
            InputSpec::dense("X", [1, 1], 8, false),
        ];
        let v = vec![
            ("M".into(), Handle::dense([1, 1], vec![2.]).unwrap()),
            ("X".into(), Handle::dense([1, 1], vec![7.]).unwrap()),
        ];
        let direct = "function R=pick(B,A);R=B;end;Y=call(pick,X,M);Z=call(pick,M,X);";
        let nested = "function R=pick(B,A);R=B;end;function R=wrap(U,V);R=call(pick,V,U);end;Y=call(wrap,M,X);";
        for (source, nest) in [(direct, false), (nested, true)] {
            let p = FunctionPlan::compile(source, &specs).unwrap();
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
            let (_, r) = job_quote(&p, &q, &base, &[], l).unwrap();
            take_compiler_observations();
            take_control_issues();
            take_source_ownership_count();
            let g = project_c1_functions(&p, &q, &r, l).unwrap();
            assert_eq!(
                (g.aggregate.b, g.aggregate.w, g.aggregate.p, g.aggregate.r),
                if nest {
                    (16, 203, 232, 0)
                } else {
                    (16, 247, 304, 0)
                }
            );
            assert_eq!(g.definitions.len(), if nest { 3 } else { 2 });
            let pick = &g.definitions[1];
            assert_eq!(pick.header.as_ref().unwrap().name, "pick");
            assert_eq!(pick.header.as_ref().unwrap().formals, ["B", "A"]);
            assert_eq!(
                pick.blocks[0]
                    .ordered_inputs
                    .iter()
                    .map(|(n, _)| n.as_str())
                    .collect::<Vec<_>>(),
                ["A", "B"]
            );
            assert_eq!(pick.blocks[0].binds, [("R".to_owned(), 1)]);
            assert_eq!(pick.blocks[0].span, Some(Span { start: 21, end: 24 }));
            assert_eq!(pick.blocks[0].region.unwrap().inst.len(), 2);
            assert_eq!(pick.blocks[1].term, Term::Return { slot: "R".into() });
            assert!(g.definitions[0].blocks.iter().all(|b| b.region.is_none()));
            if nest {
                assert_eq!(g.definitions[2].header.as_ref().unwrap().name, "wrap");
                assert!(g.definitions[2].blocks.iter().all(|b| b.region.is_none()));
            }
            assert_eq!(
                g.occurrences
                    .iter()
                    .map(|o| (o.id, o.parent, o.depth))
                    .collect::<Vec<_>>(),
                if nest {
                    vec![(1, 0, 1), (2, 1, 2)]
                } else {
                    vec![(1, 0, 1), (2, 0, 1)]
                }
            );
            assert_eq!(g.contexts.len(), if nest { 1 } else { 2 });
            assert_eq!(
                g.contexts.iter().map(|c| c.call_id).collect::<Vec<_>>(),
                if nest { vec![2] } else { vec![1, 2] }
            );
            for c in &g.contexts {
                assert_eq!(
                    (
                        c.step_index,
                        c.estimate.work,
                        c.estimate.payload,
                        c.generated
                    ),
                    (0, 0, 72, Some(0))
                );
                assert_eq!(c.bounds, [8, 8]);
                assert_eq!(c.block, id(1, 0));
                assert_eq!(c.retention, Retention::Drop);
                assert!(c.guard.is_some());
                assert!(std::ptr::eq(c.plan, pick.blocks[0].region.unwrap()));
            }
            let t = &g.definitions[0].blocks[0];
            assert_eq!(
                t.span,
                Some(if nest {
                    Span { start: 71, end: 87 }
                } else {
                    Span { start: 29, end: 45 }
                })
            );
            assert_eq!(t.edges[0].scope_delta, 1);
            assert_eq!(t.edges[1].scope_delta, -1);
            assert_eq!(t.edges[0].target, id(if nest { 2 } else { 1 }, 0));
            assert_eq!(t.edges[1].target, id(0, 1));
            if nest {
                assert_eq!(
                    g.definitions[2].blocks[0].span,
                    Some(Span { start: 50, end: 66 })
                );
                assert_eq!(
                    g.definitions[2].blocks[0].edges[0].mappings[0].source,
                    SlotSource::Local("V".into())
                );
            } else {
                assert_eq!(
                    g.definitions[0].blocks[1].span,
                    Some(Span { start: 46, end: 62 })
                );
                assert_eq!(t.edges[0].mappings[0].destination, "B");
                assert_eq!(t.edges[0].mappings[0].source, SlotSource::Local("X".into()));
                assert_eq!(t.edges[0].mappings[1].source, SlotSource::Local("M".into()));
            }
            print!("{}", g.dump().unwrap());
            for variant in 0..10 {
                let mut bad = g.clone();
                match variant {
                    0 => {
                        bad.definitions[1].header.as_mut().unwrap().formals.pop();
                    }
                    1 => bad.definitions[1]
                        .header
                        .as_mut()
                        .unwrap()
                        .formals
                        .swap(0, 1),
                    2 => bad.definitions[0].blocks[0].edges[1].target = id(0, 0),
                    3 => bad.definitions[1].blocks[1].term = Term::Return { slot: "A".into() },
                    4 => bad.occurrences[0].parent = 1,
                    5 => bad.contexts[0].call_id = 0,
                    6 => bad.contexts[0].guard.as_mut().unwrap().bounds = &[16, 8],
                    7 => bad.definitions[1].blocks[0].region = None,
                    8 => bad.definitions[0].blocks[0].edges[0].mappings.swap(0, 1),
                    9 => {
                        bad.definitions[0].blocks[0].span = Some(Span {
                            start: 0,
                            end: source.len() + 1,
                        })
                    }
                    _ => unreachable!(),
                }
                assert!(bad.verify().is_err(), "function invalid {variant}");
            }
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let p2 = FunctionPlan::compile(source, &specs).unwrap();
            let q2 = p2.verify().unwrap();
            let (_, r2) = job_quote(&p2, &q2, &base, &[], l).unwrap();
            take_compiler_observations();
            take_control_issues();
            take_source_ownership_count();
            assert!(!Arc::ptr_eq(&p.source, &p2.source));
            g.compare(&project_c1_functions(&p2, &q2, &r2, l).unwrap())
                .unwrap();
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let alt = source.replace(
                if nest {
                    "call(wrap,M,X)"
                } else {
                    "call(pick,X,M)"
                },
                if nest {
                    "call(wrap,X,M)"
                } else {
                    "call(pick,M,X)"
                },
            );
            let p3 = FunctionPlan::compile(&alt, &specs).unwrap();
            let q3 = p3.verify().unwrap();
            let (_, r3) = job_quote(&p3, &q3, &base, &[], l).unwrap();
            take_compiler_observations();
            take_control_issues();
            take_source_ownership_count();
            let ag = project_c1_functions(&p3, &q3, &r3, l).unwrap();
            ag.compare(&ag).unwrap();
            assert!(g.compare(&ag).is_err());
            assert_compiler_replay(0);
            assert_eq!(take_control_issues(), 0);
            let result = execute_functions(&p, &v, &[], l, &off).unwrap();
            assert!(result.get("Y").unwrap().same_handle(&v[1].1));
            if !nest {
                assert!(result.get("Z").unwrap().same_handle(&v[0].1));
            }
            assert_eq!(result.receipt.total_kernels, 0);
            assert_eq!(result.receipt.call_entry_occurrence_ids, [1, 2]);
            assert_eq!(
                result.receipt.call_return_occurrence_ids,
                if nest { [2, 1] } else { [1, 2] }
            );
            assert_eq!(
                (
                    result.receipt.accounted_numeric_backing_peak_bytes,
                    result.receipt.final_live_numeric_backing_bytes
                ),
                (16, 16)
            );
            assert_compiler_replay(if nest { 1 } else { 2 });
            assert_eq!(take_control_issues(), 0);
        }
    }

    use super::*;

    #[test]
    fn runtime_a03e0b2b2_trusted_function_nested_body_and_callsite() {
        use crate::runtime_foundation::trusted_compare::{MismatchKind, mismatch};
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let v = input(vec![8., 4.]);
        let trusted = specs();
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let mut p = FunctionPlan::compile(SOURCE, &trusted).unwrap();
        assert_compiler_issued(2);
        assert_eq!(take_control_issues(), 1);
        compare_trusted_functions(&p, SOURCE, &trusted).unwrap();
        assert_compiler_issued(2);
        assert_eq!(take_control_issues(), 1);
        let Step::Region { plan, .. } = &mut p.frames.get_mut("step").unwrap().steps[0] else {
            panic!()
        };
        let index = plan
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::CowSet(..)))
            .unwrap();
        let Op::CowSet(_, e) = &mut plan.inst[index].op else {
            panic!()
        };
        e.bits = 0f64.to_bits();
        plan.seal = fingerprint(plan);
        plan.compiler_witness = Some(plan.seal);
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
        job_quote(&p, &q, &base, &[], l).unwrap();
        assert_eq!(
            compare_trusted_functions(&p, SOURCE, &trusted).unwrap_err(),
            mismatch(
                MismatchKind::Operands,
                "functions.defs.step.steps.0",
                Some(index)
            )
        );
        assert_compiler_issued(2);
        assert_eq!(take_control_issues(), 1);
        let r = execute_functions(&p, &v, &[], l, &off).unwrap();
        assert_eq!((r.receipt.total_kernels, r.receipt.calls_completed), (4, 3));
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
        let i = p.top.steps.len() - 1;
        let Step::Call(c) = &mut p.top.steps[i] else {
            panic!()
        };
        c.target = "Saved".into();
        p.seal = p.fingerprint();
        p.control_witness = Some(p.seal);
        assert_eq!(
            execute_functions(&p, &v, &[], l, &off).unwrap_err().code,
            "R_A03D_CAPABILITY"
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(
            compare_trusted_functions(&p, SOURCE, &trusted).unwrap_err(),
            mismatch(
                MismatchKind::CallSite,
                &format!("functions.top.steps.{i}"),
                Some(i)
            )
        );
        assert_compiler_issued(2);
        assert_eq!(take_control_issues(), 1);
    }

    #[test]
    fn runtime_a03e0b2b1_functions_coherent_alternate_envelope_and_old_control() {
        let v = input(vec![8., 4.]);
        let held = v[1].1.clone();
        let original = bits(&held);
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let alternate = SOURCE.replace("-0", "-7");
        take_control_issues();
        take_compiler_observations();
        take_source_ownership_count();
        let mut p = public_plan();
        assert_compiler_issued(2);
        assert_eq!(take_control_issues(), 1);
        let q = FunctionPlan::compile(&alternate, &specs()).unwrap();
        assert_compiler_issued(2);
        assert_eq!(take_control_issues(), 1);
        let original_outer = p.control_witness;
        let alt_id = q.identity();
        p.version = q.version;
        p.source = q.source;
        p.digest = q.digest;
        p.specs = q.specs;
        p.guards = q.guards;
        p.headers = q.headers;
        p.frames = q.frames;
        p.top = q.top;
        p.call_count = q.call_count;
        p.max_depth = q.max_depth;
        p.region_count = q.region_count;
        p.occurrences = q.occurrences;
        p.region_guards = q.region_guards;
        p.seal = p.fingerprint();
        assert_eq!(p.identity(), alt_id);
        assert_eq!(p.control_witness, original_outer);
        assert_ne!(Some(p.seal), original_outer);
        for f in std::iter::once(&p.top).chain(p.frames.values()) {
            for s in &f.steps {
                if let Step::Region { plan, .. } = s {
                    verify_compiler_witness(plan).unwrap();
                }
            }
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
        job_quote(&p, &q, &base, &[], l).unwrap();
        assert_eq!(
            execute_functions(&p, &v, &[], l, &off).unwrap_err(),
            reject("R_IR_CONTROL_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let e = execute_functions(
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
        assert_eq!((e.code, e.kernels_started), ("R_A03D_BACKING_LIMIT", 0));
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let Step::Call(c) = p.top.steps.last_mut().unwrap() else {
            panic!("fixture call")
        };
        c.target = "Saved".into();
        p.seal = p.fingerprint();
        let old = p.verify().err().unwrap();
        assert_eq!(old.code, "R_A03D_CAPABILITY");
        assert_eq!(execute_functions(&p, &v, &[], l, &off).unwrap_err(), old);
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let good = FunctionPlan::compile(&alternate, &specs()).unwrap();
        assert_compiler_issued(2);
        assert_eq!(take_control_issues(), 1);
        assert_eq!(good.identity(), alt_id);
        let r = execute_functions(&good, &v, &[], l, &off).unwrap();
        assert_eq!(
            bits(r.get("Y").unwrap()),
            [(-0.625f64).to_bits(), (-3.5f64).to_bits()]
        );
        assert_eq!((r.receipt.total_kernels, r.receipt.calls_completed), (4, 3));
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
        assert!(v[1].1.same_handle(&held));
        assert_eq!(bits(&v[1].1), original);
    }

    #[test]
    fn runtime_a03e0b2a_nested_function_witness_before_top_numeric() {
        let v = input(vec![8., 4.]);
        let l = JobLimits::default();
        let off = AtomicBool::new(false);
        let original = bits(&v[1].1);
        let held = v[1].1.clone();
        take_compiler_observations();
        take_source_ownership_count();
        let mut p = public_plan();
        assert_compiler_issued(2);
        let Step::Region { plan, .. } = &mut p.frames.get_mut("step").unwrap().steps[0] else {
            panic!()
        };
        let issued = plan.compiler_witness;
        let ins = plan
            .inst
            .iter_mut()
            .find(|i| matches!(i.op, Op::CowSet(..)))
            .unwrap();
        let Op::CowSet(_, edit) = &mut ins.op else {
            panic!()
        };
        edit.bits = 0f64.to_bits();
        plan.seal = fingerprint(plan);
        assert_eq!(plan.compiler_witness, issued);
        assert_ne!(Some(plan.seal), issued);
        p.seal = p.fingerprint();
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
        job_quote(&p, &q, &base, &[], l).unwrap();
        assert_eq!(
            execute_functions(&p, &v, &[], l, &off).unwrap_err(),
            reject("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        let e = execute_functions(&p, &v[..1].to_vec(), &[], l, &off).unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_A03B_BINDINGS", 0));
        assert_compiler_replay(0);
        let e = execute_functions(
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
        assert_eq!((e.code, e.kernels_started), ("R_A03D_BACKING_LIMIT", 0));
        assert_compiler_replay(0);
        let e = execute_functions(&p, &v, &[], l, &AtomicBool::new(true)).unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_CANCELLED", 0));
        assert_compiler_replay(0);
        assert!(v[1].1.same_handle(&held));
        assert_eq!(bits(&v[1].1), original);
        let good = public_plan();
        assert_compiler_issued(2);
        let r = execute_functions(&good, &v, &[], l, &off).unwrap();
        assert_eq!((r.receipt.total_kernels, r.receipt.calls_completed), (4, 3));
        assert!(r.get("Saved").unwrap().same_handle(&held));
        assert_compiler_replay(3);
    }

    const SOURCE: &str = "function R=step(M,S)\nKeep=S;\nS=cow_set_f64(S,2,1,-0);\nR=gemm_f64(M,S);\nend\nfunction R=twice(M,S)\nT=call(step,M,S);\nR=call(step,M,T);\nend\nSaved=X;\nY=call(twice,A,X);\n";
    fn specs() -> [InputSpec; 2] {
        [
            InputSpec::dense("A", [2, 2], 32, false),
            InputSpec::dense("X", [2, 1], 16, false),
        ]
    }
    fn public_plan() -> FunctionPlan {
        FunctionPlan::compile(SOURCE, &specs()).unwrap()
    }
    fn input(x: Vec<f64>) -> Named {
        vec![
            (
                "A".into(),
                Handle::dense([2, 2], vec![0.5, 0., 0.25, 0.5]).unwrap(),
            ),
            ("X".into(), Handle::dense([2, 1], x).unwrap()),
        ]
    }
    fn bits(h: &Handle) -> Vec<u64> {
        h.as_f64().unwrap().iter().map(|v| v.to_bits()).collect()
    }
    fn caps_test(p: &FunctionPlan, v: &Named, pins: &[Handle], r: &FunctionReceipt) {
        let l = JobLimits {
            resident_bytes: r.combined_backing_bound,
            work: r.combined_work_bound,
            payload_bytes: r.combined_payload_bound,
            response_bytes: 0,
        };
        let off = AtomicBool::new(false);
        assert_eq!(execute_functions(p, v, pins, l, &off).unwrap().receipt, *r);
        for (tight, code) in [
            (
                JobLimits {
                    resident_bytes: l.resident_bytes - 1,
                    ..l
                },
                "R_A03D_BACKING_LIMIT",
            ),
            (
                JobLimits {
                    work: l.work - 1,
                    ..l
                },
                "R_A03D_WORK_LIMIT",
            ),
            (
                JobLimits {
                    payload_bytes: l.payload_bytes - 1,
                    ..l
                },
                "R_A03D_PAYLOAD_LIMIT",
            ),
        ] {
            let e = execute_functions(p, v, pins, tight, &off).unwrap_err();
            assert_eq!(
                (e.code, e.stage, e.kernels_started, e.calls_completed),
                (code, "preflight", 0, 0)
            );
        }
    }
    #[test]
    fn runtime_a03d_public_exact_caps_liveness_and_pin() {
        let p = public_plan();
        let id = p.identity();
        assert_eq!(
            (
                p.definition_count(),
                p.compiled_region_count(),
                p.expanded_call_count(),
                p.max_call_depth()
            ),
            (2, 2, 3, 2)
        );
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        for (x, wanted) in [(vec![8., 4.], 2.), (vec![4., 8.], 1.)] {
            let v = input(x);
            let r = execute_functions(&p, &v, &[], l, &off).unwrap();
            let b = &r.receipt;
            assert_eq!(
                (
                    b.combined_backing_bound,
                    b.combined_work_bound,
                    b.combined_payload_bound
                ),
                (112, 500, 1040)
            );
            assert_eq!(
                (
                    b.region_compute_work_bound,
                    b.region_boundary_work_bound,
                    b.region_payload_bound,
                    b.call_frame_payload_bound,
                    b.call_caller_boundary_work_bound
                ),
                (60, 138, 592, 336, 138)
            );
            assert_eq!(b.region_call_ids, [0, 2, 3]);
            assert_eq!(b.region_kernels, [0, 2, 2]);
            assert_eq!(b.region_peak_numeric_backing_bytes, [48, 80, 96]);
            assert_eq!(b.after_region_numeric_backing_bytes, [48, 80, 96]);
            assert_eq!(b.call_entry_occurrence_ids, [1, 2, 3]);
            assert_eq!(b.call_entry_depths, [1, 2, 2]);
            assert_eq!(b.call_entry_live_numeric_backing_bytes, [48, 48, 64]);
            assert_eq!(b.call_return_occurrence_ids, [2, 3, 1]);
            assert_eq!(b.call_return_depths, [2, 2, 1]);
            assert_eq!(b.call_return_live_numeric_backing_bytes, [64, 80, 64]);
            assert_eq!(b.call_return_kernel_counts, [2, 2, 4]);
            assert_eq!(
                (
                    b.accounted_numeric_backing_peak_bytes,
                    b.final_live_numeric_backing_bytes,
                    b.calls_completed,
                    b.total_kernels,
                    b.generated_dense_bytes,
                    b.cow_copied_bytes,
                    b.gemm_borrowed_bytes
                ),
                (96, 64, 3, 4, 64, 32, 96)
            );
            assert_eq!(
                (b.frame_numeric_copy_bytes, b.return_numeric_copy_bytes),
                (0, 0)
            );
            assert_eq!(
                r.bindings().map(|(n, _)| n).collect::<Vec<_>>(),
                ["A", "Saved", "X", "Y"]
            );
            assert!(r.get("Saved").unwrap().same_handle(&v[1].1));
            assert!(r.get("X").unwrap().same_handle(&v[1].1));
            assert_eq!(bits(r.get("Y").unwrap()), [f64::to_bits(wanted), 0]);
            caps_test(&p, &v, &[], b);
        }
        let old = execute_functions(&p, &input(vec![8., 4.]), &[], l, &off).unwrap();
        let y = old.get("Y").unwrap().clone();
        let pins = [y.clone(), y.clone()];
        let mut v = input(vec![4., 8.]);
        let r = execute_functions(&p, &v, &pins, l, &off).unwrap();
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
            (64, 48, 128, 548, 1056, 112, 80)
        );
        caps_test(&p, &v, &pins, &r.receipt);
        v[1].1 = y.clone();
        let r = execute_functions(&p, &v, &pins, l, &off).unwrap();
        assert_eq!(
            (
                r.receipt.ingress_unique_capacity_bytes,
                r.receipt.combined_backing_bound,
                r.receipt.combined_work_bound,
                r.receipt.combined_payload_bound
            ),
            (48, 112, 548, 1040)
        );
        assert_eq!(bits(r.get("Y").unwrap()), [0.5f64.to_bits(), 0]);
        assert_eq!(bits(&y), [2f64.to_bits(), 0]);
        assert!(old.get("Y").unwrap().same_handle(&y));
        assert_eq!(p.identity(), id);
    }
    #[test]
    fn runtime_a03d_actual_occurrence_view_caps_and_literal_pin() {
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let p = FunctionPlan::compile(
            "function R=alias(S); R=S; end; U=call(alias,X); V=A(:,2); Y=call(alias,V);",
            &[
                InputSpec::dense("A", [2, 3], 48, false),
                InputSpec::dense("X", [2, 1], 16, false),
            ],
        )
        .unwrap();
        assert_eq!((p.compiled_region_count(), p.expanded_call_count()), (2, 2));
        assert_eq!(
            (
                p.occurrences[0].formal_caps["S"],
                p.occurrences[1].formal_caps["S"]
            ),
            (16, 48)
        );
        assert_eq!(
            (p.occurrences[0].return_cap, p.occurrences[1].return_cap),
            (16, 48)
        );
        let a = Handle::dense([2, 3], vec![1., 2., -0., 4., 5., 6.]).unwrap();
        let x = Handle::dense([2, 1], vec![7., 8.]).unwrap();
        let v = vec![("A".into(), a.clone()), ("X".into(), x.clone())];
        let r = execute_functions(&p, &v, &[], l, &off).unwrap();
        let y = r.get("Y").unwrap();
        assert!(r.get("U").unwrap().same_handle(&x));
        assert!(y.same_handle(r.get("V").unwrap()) && y.shares_backing(&a));
        assert_eq!(y.offset_bytes().unwrap(), 16);
        assert_eq!(y.descriptor().unwrap().backing_bytes, 48);
        assert_eq!(bits(y), [(-0f64).to_bits(), 4f64.to_bits()]);
        assert_eq!(
            (
                r.receipt.generated_dense_bytes,
                r.receipt.view_ops,
                r.receipt.accounted_numeric_backing_peak_bytes
            ),
            (0, 1, 64)
        );
        caps_test(&p, &v, &[], &r.receipt);
        let p = FunctionPlan::compile(
            "function R=literal(S); R=[1;2]; end; Y=call(literal,X); Z=call(literal,X);",
            &[InputSpec::dense("X", [2, 1], 16, false)],
        )
        .unwrap();
        let v = vec![("X".into(), x.clone())];
        let r = execute_functions(&p, &v, &[], l, &off).unwrap();
        let y = r.get("Y").unwrap().clone();
        assert!(y.same_handle(r.get("Z").unwrap()));
        assert_eq!(
            (
                r.receipt.plan_literal_bytes,
                r.receipt.plan_literal_refs,
                r.receipt.executed_literal_bytes,
                r.receipt.combined_backing_bound
            ),
            (16, 2, 32, 32)
        );
        let pins = [y.clone()];
        let r = execute_functions(&p, &v, &pins, l, &off).unwrap();
        assert!(r.get("Y").unwrap().same_handle(&y));
        assert_eq!(
            (
                r.receipt.ingress_unique_capacity_bytes,
                r.receipt.plan_literal_bytes,
                r.receipt.combined_backing_bound,
                r.receipt.pin_binding_work_bound
            ),
            (32, 0, 32, 24)
        );
        caps_test(&p, &v, &pins, &r.receipt);
    }
    #[test]
    fn runtime_a03d_weak_pop_releases_detached_temporaries() {
        let p = public_plan();
        let v = input(vec![8., 4.]);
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
        let (fixed, r) = job_quote(&p, &q, &base, &[], JobLimits::default()).unwrap();
        let mut probe = |_| false;
        let mut x = Runner {
            active: vec![base],
            fixed: &fixed,
            state: EvalState {
                bounds: vec![],
                resident: CAP,
                storage: StorageReceipt::default(),
                sparse: None,
            },
            r,
            probe: &mut probe,
            pops: vec![],
        };
        run_function_steps(&p, &q, &mut x, &[]).unwrap();
        assert_eq!(
            x.pops.iter().map(|w| w.call_id).collect::<Vec<_>>(),
            [2, 3, 1]
        );
        let first = &x.pops[0];
        assert_eq!(first.alive["S"], (false, false));
        assert_eq!(first.alive["R"], (true, true));
        assert!(first.values["R"].upgrade().is_none());
        assert!(first.dense["R"].upgrade().is_none());
        let last = &x.pops[1];
        assert_eq!(last.alive["S"], (false, false));
        assert_eq!(last.alive["R"], (true, true));
        assert!(last.values["R"].upgrade().is_some());
        assert!(last.dense["R"].upgrade().is_some());
        assert_eq!(x.pops[2].alive["T"], (false, false));
        assert_eq!(x.pops[2].alive["R"], (true, true));
        let p = FunctionPlan::compile(
            "function R=f(U,V); U=cow_set_f64(U,1,1,7); R=V; end; Y=call(f,X,X);",
            &[InputSpec::dense("X", [2, 1], 16, false)],
        )
        .unwrap();
        let h = Handle::dense([2, 1], vec![-0., 5.]).unwrap();
        let v = vec![("X".into(), h.clone())];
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
        let (fixed, r) = job_quote(&p, &q, &base, &[], JobLimits::default()).unwrap();
        let mut probe = |_| false;
        let mut x = Runner {
            active: vec![base],
            fixed: &fixed,
            state: EvalState {
                bounds: vec![],
                resident: CAP,
                storage: StorageReceipt::default(),
                sparse: None,
            },
            r,
            probe: &mut probe,
            pops: vec![],
        };
        run_function_steps(&p, &q, &mut x, &[]).unwrap();
        assert_eq!(x.pops[0].alive["U"], (false, false));
        assert_eq!(x.pops[0].alive["R"], (true, true));
        assert!(h.same_handle(&Handle(x.active[0].bindings["Y"].clone())));
        assert_eq!(bits(&h), [(-0f64).to_bits(), 5f64.to_bits()]);
    }
    #[test]
    fn runtime_a03d_cancel_every_call_phase_and_late_overflow() {
        let p = public_plan();
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let v = input(vec![8., 4.]);
        let old = execute_functions(&p, &v, &[], l, &off).unwrap();
        let saved: Vec<_> = v
            .iter()
            .map(|(n, h)| (n.clone(), h.clone(), bits(h)))
            .collect();
        let prior: Vec<_> = old
            .bindings()
            .map(|(n, h)| (n.to_owned(), h.clone(), bits(h)))
            .collect();
        let identity = p.identity();
        let mut points = vec![
            (FunctionPhase::Entry, "preflight", 0, 0, 0, 0),
            (FunctionPhase::RegionEntry, "region", 0, 0, 0, 0),
            (FunctionPhase::RegionBoundary, "region", 0, 0, 0, 0),
            (FunctionPhase::BeforeEnter, "call_enter", 1, 1, 0, 0),
            (FunctionPhase::AfterEnter, "call_enter", 1, 1, 0, 0),
        ];
        for (id, k, done) in [(2, 0, 0), (3, 2, 1)] {
            points.extend([
                (FunctionPhase::BeforeEnter, "call_enter", id, 2, k, done),
                (FunctionPhase::AfterEnter, "call_enter", id, 2, k, done),
                (FunctionPhase::RegionEntry, "region", id, 2, k, done),
                (FunctionPhase::Kernel, "region", id, 2, k + 1, done),
                (FunctionPhase::Kernel, "region", id, 2, k + 2, done),
                (FunctionPhase::RegionBoundary, "region", id, 2, k + 2, done),
                (
                    FunctionPhase::BeforeReturn,
                    "call_return",
                    id,
                    2,
                    k + 2,
                    done,
                ),
                (
                    FunctionPhase::AfterReturn,
                    "call_return",
                    id,
                    2,
                    k + 2,
                    done + 1,
                ),
            ]);
        }
        points.extend([
            (FunctionPhase::BeforeReturn, "call_return", 1, 1, 4, 2),
            (FunctionPhase::AfterReturn, "call_return", 1, 1, 4, 3),
            (FunctionPhase::Commit, "commit", 0, 0, 4, 3),
        ]);
        for point in points {
            let e = functions_probed(&p, &v, &[], l, &mut |actual| actual == point).unwrap_err();
            assert_eq!(
                (
                    e.code,
                    e.stage,
                    e.call_id,
                    e.depth,
                    e.kernels_started,
                    e.calls_completed
                ),
                ("R_CANCELLED", point.1, point.2, point.3, point.4, point.5)
            );
            for ((name, h, raw), (n, current)) in saved.iter().zip(&v) {
                assert_eq!(name, n);
                assert!(h.same_handle(current));
                assert_eq!(*raw, bits(current));
            }
            for ((name, h, raw), (n, current)) in prior.iter().zip(old.bindings()) {
                assert_eq!(name, n);
                assert!(h.same_handle(current));
                assert_eq!(*raw, bits(current));
            }
        }
        let broken = vec![
            (
                "A".into(),
                Handle::dense([2, 2], vec![2., 0., 0., 2.]).unwrap(),
            ),
            (
                "X".into(),
                Handle::dense([2, 1], vec![f64::MAX / 3., 1.]).unwrap(),
            ),
        ];
        let before: Vec<_> = broken.iter().map(|(_, h)| bits(h)).collect();
        let e = execute_functions(&p, &broken, &[], l, &off).unwrap_err();
        assert_eq!(
            (
                e.code,
                e.stage,
                e.call_id,
                e.depth,
                e.kernels_started,
                e.calls_completed
            ),
            ("R4_GEMM_NONFINITE_OUTPUT", "region", 3, 2, 4, 1)
        );
        let Step::Region { plan, .. } = &p.frames["step"].steps[0] else {
            panic!()
        };
        let span = plan
            .inst
            .iter()
            .find(|i| matches!(i.op, Op::GemmF64 { .. }))
            .unwrap()
            .span;
        assert_eq!((e.start, e.end), (span.start, span.end));
        for ((_, h), b) in broken.iter().zip(before) {
            assert_eq!(bits(h), b);
        }
        assert_eq!(p.identity(), identity);
        assert_eq!(
            execute_functions(&p, &v, &[], l, &off).unwrap().receipt,
            old.receipt
        );
        let p = FunctionPlan::compile(
            "function R=alias(S); R=S; end; Y=call(alias,X);",
            &[InputSpec::dense("X", [2, 1], 16, false)],
        )
        .unwrap();
        let v = vec![("X".into(), Handle::dense([2, 1], vec![-0., 1.]).unwrap())];
        let r = execute_functions(&p, &v, &[], l, &off).unwrap();
        assert_eq!(r.receipt.total_kernels, 0);
        caps_test(&p, &v, &[], &r.receipt);
        for (point, done) in [
            (FunctionPhase::BeforeReturn, 0),
            (FunctionPhase::AfterReturn, 1),
        ] {
            let e = functions_probed(&p, &v, &[], l, &mut |a| {
                a == (point, "call_return", 1, 1, 0, done)
            })
            .unwrap_err();
            assert_eq!(
                (e.code, e.kernels_started, e.calls_completed),
                ("R_CANCELLED", 0, done)
            );
        }
    }
    #[test]
    fn runtime_a03d_static_graph_scope_signature_and_forgery() {
        let invalid = [
            "function S=f(S); S=S; end; Y=call(f,X);",
            "function R=f(S,S); R=S; end; Y=call(f,X);",
            "function R=f(S); Keep=S; end; Y=call(f,X);",
            "function R=f(S); R=X; end; Y=call(f,X);",
            "function R=f(S); R=S; end; Y=call(missing,X);",
            "function R=f(S); R=S; end; Y=call(f,A,X);",
            "function R=f(S); R=S; end; U=call(f,A); Y=call(f,X);",
            "function R=f(S); R=S; end; Y=call(f,1);",
            "function R=f(S); R=S; end; Y=gemm_f64(A,call(f,X));",
            "function R=f(S); R=call(f,S); end; Y=call(f,X);",
            "function R=f(S); R=call(g,S); end; function R=g(S); R=call(f,S); end; Y=call(f,X);",
            "function R=f(S); R=S; end; function R=g(S); R=S; end; Y=call(f,X);",
            "Y=X; function R=f(S); R=S; end; Z=call(f,X);",
            "function R=f(S); repeat(S,2); R=S; end; end; Y=call(f,X);",
        ];
        for source in invalid {
            assert!(FunctionPlan::compile(source, &specs()).is_err(), "{source}");
        }
        let over = format!("function R=f(S); R=S; end; {}", "Y=call(f,X);".repeat(65));
        assert!(FunctionPlan::compile(&over, &specs()).is_err());
        let p = FunctionPlan::compile(
            "function R=f(S); R=call(g,S); end; function R=g(S); R=S; end; f=X; Y=call(f,f);",
            &specs(),
        )
        .unwrap();
        let v = input(vec![1., 2.]);
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let r = execute_functions(&p, &v, &[], l, &off).unwrap();
        assert!(r.get("Y").unwrap().same_handle(&v[1].1));
        assert_eq!(
            (
                r.receipt.calls_completed,
                r.receipt.max_call_depth_seen,
                r.receipt.total_kernels
            ),
            (2, 2, 0)
        );
        let check = |p: &FunctionPlan| {
            let e = execute_functions(p, &v, &[], l, &off).unwrap_err();
            assert_eq!(
                (e.stage, e.kernels_started, e.calls_completed),
                ("preflight", 0, 0)
            );
        };
        let mut p = public_plan();
        p.occurrences[0].formal_caps.insert("S".into(), 48);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = public_plan();
        p.occurrences[1].return_cap = 48;
        p.seal = p.fingerprint();
        check(&p);
        let mut p = public_plan();
        p.occurrences[1].parent = 0;
        p.seal = p.fingerprint();
        check(&p);
        let mut p = public_plan();
        p.headers.get_mut("step").unwrap().ret = "Keep".into();
        p.seal = p.fingerprint();
        check(&p);
        let mut p = public_plan();
        let Step::Call(c) = p.top.steps.last_mut().unwrap() else {
            panic!()
        };
        c.target = "Saved".into();
        p.seal = p.fingerprint();
        check(&p);
        let mut p = public_plan();
        let Step::Call(c) = p.top.steps.last_mut().unwrap() else {
            panic!()
        };
        c.args.swap(0, 1);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = FunctionPlan::compile(
            "function R=f(U,V); R=U; end; Y=call(f,X,X); Z=call(f,X,Y);",
            &specs(),
        )
        .unwrap();
        let Step::Call(c) = p.top.steps.last_mut().unwrap() else {
            panic!()
        };
        c.args.swap(0, 1);
        p.seal = p.fingerprint();
        check(&p); // same descriptor and compatible name order, source control stale
        let mut p = public_plan();
        let Step::Region { plan, .. } = &mut p.frames.get_mut("step").unwrap().steps[0] else {
            panic!()
        };
        plan.version = 5;
        plan.seal = fingerprint(plan);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = public_plan();
        let Step::Region { plan, .. } = &mut p.frames.get_mut("step").unwrap().steps[0] else {
            panic!()
        };
        let i = plan
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::GemmF64 { .. }))
            .unwrap();
        plan.inst[i].span = Span {
            start: usize::MAX,
            end: usize::MAX,
        };
        plan.seal = fingerprint(plan);
        p.seal = p.fingerprint();
        check(&p);
        let mut p = public_plan();
        let Step::Region { plan, .. } = &mut p.frames.get_mut("step").unwrap().steps[0] else {
            panic!()
        };
        let i = plan
            .inst
            .iter()
            .position(|i| matches!(i.op, Op::GemmF64 { .. }))
            .unwrap();
        plan.inst[i].desc = p.guards["A"].d;
        plan.seal = fingerprint(plan);
        p.seal = p.fingerprint();
        check(&p);
    }
}
#[cfg(test)]
mod source_ownership_host_tests {
    use super::*;
    use crate::runtime_foundation::source_ownership_tests::{padded, unit};
    fn static_plans(p: &FunctionPlan) -> Vec<&Plan> {
        std::iter::once(&p.top)
            .chain(p.frames.values())
            .flat_map(|f| {
                f.steps.iter().filter_map(|s| match s {
                    Step::Region { plan, .. } => Some(plan.as_ref()),
                    Step::Call(_) => None,
                })
            })
            .collect()
    }
    #[test]
    fn runtime_a03e0b1_functions_source_owner_top_split_and_call_only() {
        let specs = [
            InputSpec::dense("M", [1, 1], 8, false),
            InputSpec::dense("X", [1, 1], 8, false),
        ];
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        for (outer, regions, calls) in [
            ("T=call(leaf,M,S);\nR=gemm_f64(M,T);\n", 4, 2),
            ("T=call(leaf,M,S);\nR=call(leaf,M,T);\n", 3, 3),
        ] {
            let body = format!(
                "function R=leaf(M,S)\nR=gemm_f64(M,S);\nend\nfunction R=twice(M,S)\n{outer}end\nSaved=X;\nY=call(twice,M,X);\nOut=Y;\n"
            );
            let raw = padded(&body, "\r\n");
            let mut caller = raw.clone();
            take_source_ownership_count();
            let mut p = FunctionPlan::compile(&caller, &specs).unwrap();
            assert_eq!(take_source_ownership_count(), 1);
            caller.clear();
            caller.push_str("rewritten caller");
            drop(caller);
            let inner = static_plans(&p);
            assert_eq!(
                (
                    inner.len(),
                    p.compiled_region_count(),
                    p.expanded_call_count()
                ),
                (regions, regions, calls)
            );
            unit(&p.source, &inner, &raw);
            assert_eq!(
                p.frames["twice"]
                    .steps
                    .iter()
                    .filter(|s| matches!(s, Step::Region { .. }))
                    .count(),
                usize::from(regions == 4)
            );
            assert_eq!(
                p.top
                    .steps
                    .iter()
                    .filter(|s| matches!(s, Step::Region { .. }))
                    .count(),
                2
            );
            let q = FunctionPlan::compile(&raw, &specs).unwrap();
            assert_eq!(take_source_ownership_count(), 1);
            assert!(!Arc::ptr_eq(&p.source, &q.source));
            assert_ne!(p.source.as_ptr(), q.source.as_ptr());
            assert_eq!(
                (p.identity(), p.source_sha256()),
                (q.identity(), q.source_sha256())
            );
            assert_eq!(
                inner.iter().map(|s| s.seal).collect::<Vec<_>>(),
                static_plans(&q).iter().map(|s| s.seal).collect::<Vec<_>>()
            );
            unit(&q.source, &static_plans(&q), &raw);
            let id = p.identity();
            let weak = Arc::downgrade(&p.source);
            let child = (*inner[0]).clone();
            drop(inner);
            let Step::Region { plan, .. } = &mut p.top.steps[0] else {
                panic!("fixture top region")
            };
            plan.source = Arc::clone(&q.source);
            assert!(!Arc::ptr_eq(&p.source, &plan.source));
            p.verify().unwrap(); // owner identity is not an admission input
            for (x, expected) in [(3., 12.), (5., 20.)] {
                let input = vec![
                    ("M".into(), Handle::dense([1, 1], vec![2.]).unwrap()),
                    ("X".into(), Handle::dense([1, 1], vec![x]).unwrap()),
                ];
                let first = execute_functions(&p, &input, &[], l, &off).unwrap();
                let second = execute_functions(&q, &input, &[], l, &off).unwrap();
                assert_eq!(first.receipt, second.receipt);
                assert_eq!(first.get("Out").unwrap().as_f64().unwrap(), [expected]);
                assert_eq!(first.get("Y").unwrap().as_f64().unwrap(), [expected]);
                assert!(first.get("Saved").unwrap().same_handle(&input[1].1));
                assert_eq!(
                    (first.receipt.total_kernels, first.receipt.calls_completed),
                    (2, calls)
                );
                assert_eq!(p.identity(), id);
                assert_eq!(take_source_ownership_count(), 0);
            }
            drop(p);
            assert!(weak.upgrade().is_some());
            drop(child);
            assert!(weak.upgrade().is_none());
        }
        for bad in [
            format!(
                "{}q",
                padded("function R=leaf(S);R=S;end;Y=call(leaf,X);\n", "\n")
            ),
            "function R=leaf(S);R=S;end;Y=call(leaf,X); % 非 ASCII".to_owned(),
        ] {
            take_source_ownership_count();
            assert_eq!(
                FunctionPlan::compile(&bad, &specs).unwrap_err().code,
                "R_SOURCE"
            );
            assert_eq!(take_source_ownership_count(), 0);
        }
    }
    #[test]
    fn runtime_a03e0b1_actual_host_branch_sparse_source_owners_replay() {
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let branch_spec = [InputSpec::dense("N", [1, 1], 8, false)];
        let raw = padded(
            "A=[1,2;3,4];\nif lt(N,2);\nC=A(:,2);\nelse;\nC=A(:,1);\nend;\nY=C;\n",
            "\n",
        );
        take_source_ownership_count();
        let mut p = HostPlan::compile(PlanKind::Branch, &raw, &branch_spec).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        let q = HostPlan::compile(PlanKind::Branch, &raw, &branch_spec).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        assert_eq!(
            (p.identity(), p.source_sha256()),
            (q.identity(), q.source_sha256())
        );
        let Engine::Branch(b) = &mut p.body else {
            panic!("fixture branch")
        };
        let Engine::Branch(c) = &q.body else {
            panic!("fixture branch")
        };
        unit(&b.source, &[&b.pre, &b.yes, &b.no, &b.post], &raw);
        unit(&c.source, &[&c.pre, &c.yes, &c.no, &c.post], &raw);
        assert!(!Arc::ptr_eq(&b.source, &c.source));
        b.yes.source = Arc::clone(&c.source);
        p.verify().unwrap();
        for (n, expected) in [(1., [2., 4.]), (2., [1., 3.])] {
            let input = vec![("N".into(), Handle::dense([1, 1], vec![n]).unwrap())];
            let r = execute_stage(&p, &input, l, &off).unwrap();
            let s = execute_stage(&q, &input, l, &off).unwrap();
            assert_eq!(r.receipt, s.receipt);
            assert_eq!(r.receipt.taken_then, Some(n < 2.));
            assert_eq!(r.get("Y").unwrap().as_f64().unwrap(), expected);
            assert_eq!(take_source_ownership_count(), 0);
        }
        let specs = [
            InputSpec::coo("T", [3, 3], 2),
            InputSpec::dense("X", [3, 1], 24, false),
        ];
        let raw = padded("S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n", "\n");
        let mut caller = raw.clone();
        let p = HostPlan::compile(PlanKind::Sparse, &caller, &specs).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        caller.clear();
        caller.push_str("caller overwritten");
        drop(caller);
        let q = HostPlan::compile(PlanKind::Sparse, &raw, &specs).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        let Engine::Sparse(b) = &p.body else {
            panic!("fixture sparse")
        };
        let Engine::Sparse(c) = &q.body else {
            panic!("fixture sparse")
        };
        unit(&b.linear.source, &[&b.linear], &raw);
        unit(&c.linear.source, &[&c.linear], &raw);
        assert!(!Arc::ptr_eq(&b.linear.source, &c.linear.source));
        assert_eq!(
            (p.identity(), p.source_sha256()),
            (q.identity(), q.source_sha256())
        );
        let input = vec![
            (
                "T".into(),
                Handle::coo([3, 3], vec![[1, 1, 1f64.to_bits()], [2, 3, 4f64.to_bits()]]).unwrap(),
            ),
            ("X".into(), Handle::dense([3, 1], vec![3., 0., 7.]).unwrap()),
        ];
        let r = execute_stage(&p, &input, l, &off).unwrap();
        let s = execute_stage(&q, &input, l, &off).unwrap();
        assert_eq!(r.receipt, s.receipt);
        assert_eq!(r.receipt.kernels_started, 2);
        assert_eq!(r.get("Y").unwrap().as_f64().unwrap(), [3., 28., 0.]);
        assert!(r.get("S").unwrap().same_handle(r.get("Alias").unwrap()));
        assert_eq!(take_source_ownership_count(), 0);
        let weak = Arc::downgrade(&b.linear.source);
        let child = b.linear.clone();
        drop(p);
        assert!(weak.upgrade().is_some());
        drop(child);
        assert!(weak.upgrade().is_none());
    }
}

#[cfg(test)]
fn project_c1_frame<'a>(
    p: &'a FunctionPlan,
    frame: &'a Frame,
    header: Option<&FunctionHeader>,
    definition: usize,
    ids: &BTreeMap<String, usize>,
) -> super::super::c1::C1Result<super::super::c1::Definition<'a>> {
    use super::super::c1::*;
    let mut current = frame.entry.clone();
    let mut blocks = Vec::with_capacity(frame.steps.len() + 1);
    for (i, step) in frame.steps.iter().enumerate() {
        let at = id(definition, i);
        match step {
            Step::Region { span, plan } => {
                let scopes = plan_scopes(plan)?;
                if scopes.0 != current {
                    return Err(refuse("C1_SCOPE", Some(at)));
                }
                let m = c2::function_region_meta(at, *span);
                let e = m.edges[0].ok_or(refuse("C1_ROLE", Some(at)))?;
                let edges = vec![identity_edge(
                    e.role, e.ordinal, e.target, &scopes.1, e.span,
                )];
                current = scopes.1.clone();
                blocks.push(Block::new(
                    m.id,
                    m.role,
                    m.span,
                    scopes,
                    Some(plan.as_ref()),
                    Term::Jump,
                    edges,
                ));
            }
            Step::Call(site) => {
                let child_id = *ids.get(&site.callee).ok_or(refuse("C1_SCOPE", Some(at)))?;
                let child = p
                    .frames
                    .get(&site.callee)
                    .ok_or(refuse("C1_SCOPE", Some(at)))?;
                let h = p
                    .headers
                    .get(&site.callee)
                    .ok_or(refuse("C1_SCOPE", Some(at)))?;
                let mut out = current.clone();
                out.insert(
                    site.target.clone(),
                    *child.out.get(&h.ret).ok_or(refuse("C1_SLOT", Some(at)))?,
                );
                let m = c2::function_call_meta(at, child_id, site.span);
                let [Some(enter), Some(cont)] = m.edges else {
                    return Err(refuse("C1_ROLE", Some(at)));
                };
                let edges = vec![
                    enter_edge(
                        enter.target,
                        &h.formals,
                        &site.args,
                        &child.entry,
                        site.span,
                    )?,
                    continuation_edge(cont.target, &out, &site.target, &h.ret, site.span),
                ];
                blocks.push(Block::new(
                    m.id,
                    m.role,
                    m.span,
                    (current, out.clone()),
                    None,
                    Term::Call {
                        callee: child_id,
                        target: site.target.clone(),
                        args: site.args.clone(),
                        ret: h.ret.clone(),
                    },
                    edges,
                ));
                current = out;
            }
        }
    }
    if current != frame.out {
        return Err(refuse("C1_SCOPE", Some(id(definition, frame.steps.len()))));
    }
    let at = id(definition, frame.steps.len());
    let m = c2::function_terminal_meta(at, header.map(|h| h.end));
    let term = if let Some(h) = header {
        Term::Return {
            slot: h.ret.clone(),
        }
    } else {
        Term::Finish
    };
    blocks.push(Block::new(
        m.id,
        m.role,
        m.span,
        (current.clone(), current),
        None,
        term,
        vec![],
    ));
    let header = header.map(|h| Header {
        name: h.name.clone(),
        ret: h.ret.clone(),
        formals: h.formals.clone(),
        span: h.span,
        end: h.end,
    });
    Ok(Definition {
        id: definition,
        header,
        entry: frame.entry.clone(),
        output: frame.out.clone(),
        blocks,
    })
}
#[cfg(test)]
#[derive(Default)]
struct C1QuoteProjection<'a> {
    contexts: Vec<super::super::c1::RegionContext<'a>>,
    occurrences: Vec<super::super::c1::Occurrence<'a>>,
}
#[cfg(test)]
fn project_c1_quote_walk<'a>(
    p: &'a FunctionPlan,
    frame: &'a Frame,
    q: &'a FrameQuote,
    definition: usize,
    call_id: usize,
    ids: &BTreeMap<String, usize>,
    out: &mut C1QuoteProjection<'a>,
) -> super::super::c1::C1Result<()> {
    use super::super::c1::*;
    if frame.steps.len() != q.steps.len() {
        return Err(refuse("C1_QUOTE", None));
    }
    for (i, (step, quoted)) in frame.steps.iter().zip(&q.steps).enumerate() {
        let at = id(definition, i);
        match (step, quoted) {
            (Step::Region { plan, .. }, QuoteStep::Region { q, expected }) => {
                let g = p
                    .region_guards
                    .get(out.contexts.len())
                    .ok_or(refuse("C1_QUOTE", Some(at)))?;
                if g.call_id != call_id
                    || g.step_index != i
                    || g.bounds != q.bounds
                    || g.outputs != q.outputs
                {
                    return Err(refuse("C1_QUOTE", Some(at)));
                }
                out.contexts.push(RegionContext::from_quote(
                    at,
                    call_id,
                    i,
                    plan.as_ref(),
                    Retention::Drop,
                    QuoteOrigin {
                        estimate: &q.estimate,
                        bounds: &q.bounds,
                        outputs: &q.outputs,
                        expected_output: Some(expected),
                        work: Some(&q.work),
                        generated: Some(&q.generated),
                        guard: Some(GuardRef {
                            call_id: g.call_id,
                            step_index: g.step_index,
                            bounds: &g.bounds,
                            outputs: &g.outputs,
                        }),
                    },
                )?);
            }
            (Step::Call(site), QuoteStep::Call(quoted)) => {
                let g = &quoted.guard;
                let stored = p
                    .occurrences
                    .get(out.occurrences.len())
                    .ok_or(refuse("C1_OCCURRENCE", Some(at)))?;
                if stored != g
                    || &g.call != site
                    || g.parent != call_id
                    || g.id != out.occurrences.len() + 1
                {
                    return Err(refuse("C1_OCCURRENCE", Some(at)));
                }
                let child_id = *ids.get(&site.callee).ok_or(refuse("C1_SCOPE", Some(at)))?;
                let child = p
                    .frames
                    .get(&site.callee)
                    .ok_or(refuse("C1_SCOPE", Some(at)))?;
                out.occurrences.push(Occurrence {
                    id: g.id,
                    parent: g.parent,
                    depth: g.depth,
                    at,
                    callee: child_id,
                    continuation: id(definition, i + 1),
                    site: &g.call,
                    formal_sig: &g.formal_sig,
                    formal_caps: &g.formal_caps,
                    return_name: &g.return_name,
                    return_desc: g.return_desc,
                    return_cap: g.return_cap,
                    caller_sig: &g.caller_sig,
                    caller_caps: &g.caller_caps,
                    out_caps: &quoted.child.out_caps,
                });
                project_c1_quote_walk(p, child, &quoted.child, child_id, g.id, ids, out)?;
            }
            _ => return Err(refuse("C1_QUOTE", Some(at))),
        }
    }
    Ok(())
}
#[cfg(test)]
fn project_c1_functions<'a>(
    p: &'a FunctionPlan,
    q: &'a Quoted,
    receipt: &'a FunctionReceipt,
    limits: JobLimits,
) -> super::super::c1::C1Result<super::super::c1::Graph<'a>> {
    use super::super::c1::*;
    if p.occurrences != q.occurrences || p.region_guards != q.regions {
        return Err(refuse("C1_QUOTE", None));
    }
    let t = q.totals;
    if [
        t.region_work,
        t.region_boundary,
        t.region_payload,
        t.generated,
        t.call_enter,
        t.call_return,
        t.call_formal,
        t.call_return_bind,
        t.call_caller,
        t.call_payload,
    ] != [
        receipt.region_compute_work_bound,
        receipt.region_boundary_work_bound,
        receipt.region_payload_bound,
        receipt.potential_generated_bytes,
        receipt.call_entry_control_work_bound,
        receipt.call_return_control_work_bound,
        receipt.call_formal_binding_work_bound,
        receipt.call_return_binding_work_bound,
        receipt.call_caller_boundary_work_bound,
        receipt.call_frame_payload_bound,
    ] {
        return Err(refuse("C1_QUOTE", None));
    }
    let ids: BTreeMap<_, _> = p
        .frames
        .keys()
        .enumerate()
        .map(|(i, n)| (n.clone(), i + 1))
        .collect();
    let mut definitions = vec![project_c1_frame(p, &p.top, None, 0, &ids)?];
    for (n, f) in &p.frames {
        let h = p.headers.get(n).ok_or(refuse("C1_SCOPE", None))?;
        definitions.push(project_c1_frame(p, f, Some(h), ids[n], &ids)?);
    }
    let mut out = C1QuoteProjection::default();
    project_c1_quote_walk(p, &p.top, &q.top, 0, 0, &ids, &mut out)?;
    if out.contexts.len() != p.region_guards.len() || out.occurrences.len() != p.occurrences.len() {
        return Err(refuse("C1_OCCURRENCE", None));
    }
    let g = Graph {
        route: Route::Functions,
        source: p.source.as_ref(),
        source_digest: p.digest,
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
            detail: AggregateDetail::Functions(receipt),
        },
        entry_caps: caps(&p.guards),
        boundary_caps: BoundaryCaps::Functions {
            out: &q.top.out_caps,
        },
        definitions,
        contexts: out.contexts,
        occurrences: out.occurrences,
    };
    g.verify()?;
    Ok(g)
}
