//! C1 test-only structured projection of already verified legacy plans/quotes.
//! No execution, import, alternate lowering or public control representation.
use super::*;
use crate::runtime_foundation::control::{CallSite, Sig};
use crate::runtime_foundation::trusted_compare::{Comparison, compare_numeric_structure};

pub(super) type Caps = BTreeMap<String, u64>;
pub(super) type C1Result<T> = Result<T, C1Error>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct C1Error {
    pub(super) code: &'static str,
    pub(super) block: Option<BlockId>,
}
pub(super) fn refuse(code: &'static str, block: Option<BlockId>) -> C1Error {
    C1Error { code, block }
}
fn must(ok: bool, code: &'static str, block: Option<BlockId>) -> C1Result<()> {
    if ok { Ok(()) } else { Err(refuse(code, block)) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct BlockId {
    pub(super) def: usize,
    pub(super) step: usize,
}
pub(super) fn id(def: usize, step: usize) -> BlockId {
    BlockId { def, step }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Route {
    Branch,
    Repeat,
    Functions,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Standalone,
    Consumer,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AdmissionOrigin {
    Actual,
    Declared,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum QuoteScope {
    Actual { stage: Stage, case: Option<usize> },
    Declared { stage: Stage, case: Option<usize> },
}
impl QuoteScope {
    pub(super) fn actual() -> Self {
        Self::Actual {
            stage: Stage::Standalone,
            case: None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LimitRecord {
    pub(super) policy: [u64; 6],
    pub(super) resident: u64,
    pub(super) work: u64,
    pub(super) payload: u64,
    pub(super) response: Option<u64>,
}
impl LimitRecord {
    pub(super) fn new(l: Limits, resident: u64, response: Option<u64>) -> Self {
        let p = l.value;
        Self {
            policy: [
                p.max_axis,
                p.max_logical,
                p.max_dense,
                p.max_nnz,
                p.max_payload,
                p.max_validation,
            ],
            resident,
            work: l.work,
            payload: l.payload,
            response,
        }
    }
    fn value(self) -> Policy {
        let [
            max_axis,
            max_logical,
            max_dense,
            max_nnz,
            max_payload,
            max_validation,
        ] = self.policy;
        Policy {
            max_axis,
            max_logical,
            max_dense,
            max_nnz,
            max_payload,
            max_validation,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum AggregateDetail<'a> {
    Branch {
        estimate: &'a ViewEstimate,
        literals: u64,
        generated: u64,
        origin: &'a AdmissionOrigin,
    },
    Repeat(&'a super::host::RepeatReceipt),
    Functions(&'a super::host::FunctionReceipt),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Aggregate<'a> {
    pub(super) b: u64,
    pub(super) w: u64,
    pub(super) p: u64,
    pub(super) r: u64,
    pub(super) detail: AggregateDetail<'a>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Header {
    pub(super) name: String,
    pub(super) ret: String,
    pub(super) formals: Vec<String>,
    pub(super) span: Span,
    pub(super) end: Span,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    BranchPre,
    Then,
    Else,
    BranchPost,
    RepeatPre,
    Head,
    Body,
    RepeatPost,
    Region,
    Call,
    Return,
    Finish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EdgeRole {
    Jump,
    True,
    False,
    LoopBody,
    LoopExit,
    Latch,
    Enter,
    Continue,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Release {
    KeepScope,
    PushFrame,
    PopFrame,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SlotSource {
    Local(String),
    Returned(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Mapping {
    pub(super) destination: String,
    pub(super) source: SlotSource,
    pub(super) desc: Desc,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Edge {
    pub(super) role: EdgeRole,
    pub(super) ordinal: usize,
    pub(super) target: BlockId,
    pub(super) mappings: Vec<Mapping>,
    pub(super) scope_delta: i8,
    pub(super) release: Release,
    pub(super) span: Option<Span>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Term {
    Jump,
    Lt {
        left: usize,
        right: usize,
    },
    LoopHead {
        count: String,
        max: u64,
        count_span: Span,
        max_span: Span,
    },
    Latch,
    Call {
        callee: usize,
        target: String,
        args: Vec<String>,
        ret: String,
    },
    Return {
        slot: String,
    },
    Finish,
}
#[derive(Clone)]
pub(super) struct Block<'a> {
    pub(super) id: BlockId,
    pub(super) role: Role,
    pub(super) span: Option<Span>,
    pub(super) input: Sig,
    pub(super) output: Sig,
    pub(super) ordered_inputs: Vec<(String, Desc)>,
    pub(super) binds: Vec<(String, usize)>,
    pub(super) region: Option<&'a Plan>,
    pub(super) term: Term,
    pub(super) edges: Vec<Edge>,
}
#[derive(Clone)]
pub(super) struct Definition<'a> {
    pub(super) id: usize,
    pub(super) header: Option<Header>,
    pub(super) entry: Sig,
    pub(super) output: Sig,
    pub(super) blocks: Vec<Block<'a>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Retention {
    Retain,
    Drop,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct GuardRef<'a> {
    pub(super) call_id: usize,
    pub(super) step_index: usize,
    pub(super) bounds: &'a [u64],
    pub(super) outputs: &'a Caps,
}
#[derive(Clone)]
pub(super) struct QuoteOrigin<'a> {
    pub(super) estimate: &'a Estimate,
    pub(super) bounds: &'a [u64],
    pub(super) outputs: &'a Caps,
    pub(super) expected_output: Option<&'a Sig>,
    pub(super) work: Option<&'a u64>,
    pub(super) generated: Option<&'a u64>,
    pub(super) guard: Option<GuardRef<'a>>,
}
#[derive(Clone)]
struct RegionAnchor<'a> {
    block: BlockId,
    call_id: usize,
    step_index: usize,
    plan: &'a Plan,
    retention: Retention,
    quote: QuoteOrigin<'a>,
}
#[derive(Clone)]
pub(super) struct RegionContext<'a> {
    pub(super) block: BlockId,
    pub(super) call_id: usize,
    pub(super) step_index: usize,
    pub(super) plan: &'a Plan,
    pub(super) input_caps: Caps,
    pub(super) bounds: &'a [u64],
    pub(super) outputs: &'a Caps,
    pub(super) expected_output: Option<&'a Sig>,
    pub(super) estimate: Estimate,
    pub(super) work: Option<u64>,
    pub(super) generated: Option<u64>,
    pub(super) retention: Retention,
    pub(super) guard: Option<GuardRef<'a>>,
    anchor: RegionAnchor<'a>,
}
impl<'a> RegionContext<'a> {
    pub(super) fn from_quote(
        block: BlockId,
        call_id: usize,
        step_index: usize,
        plan: &'a Plan,
        retention: Retention,
        quote: QuoteOrigin<'a>,
    ) -> C1Result<Self> {
        Ok(Self {
            block,
            call_id,
            step_index,
            plan,
            input_caps: input_caps(plan, quote.bounds)?,
            bounds: quote.bounds,
            outputs: quote.outputs,
            expected_output: quote.expected_output,
            estimate: *quote.estimate,
            work: quote.work.copied(),
            generated: quote.generated.copied(),
            retention,
            guard: quote.guard.clone(),
            anchor: RegionAnchor {
                block,
                call_id,
                step_index,
                plan,
                retention,
                quote,
            },
        })
    }
    fn check_origin(
        &self,
        block: BlockId,
        call_id: usize,
        step_index: usize,
        plan: &Plan,
        retention: Retention,
    ) -> C1Result<()> {
        let a = &self.anchor;
        let q = &a.quote;
        let loc = Some(block);
        let expected_same = match (self.expected_output, q.expected_output) {
            (Some(x), Some(y)) => std::ptr::eq(x, y),
            (None, None) => true,
            _ => false,
        };
        let guard_same = match (&self.guard, &q.guard) {
            (Some(x), Some(y)) => {
                x.call_id == y.call_id
                    && x.step_index == y.step_index
                    && std::ptr::eq(x.bounds, y.bounds)
                    && std::ptr::eq(x.outputs, y.outputs)
            }
            (None, None) => true,
            _ => false,
        };
        must(
            a.retention == retention && self.retention == retention,
            "C1_RETENTION",
            loc,
        )?;
        must(
            a.block == block
                && a.call_id == call_id
                && a.step_index == step_index
                && std::ptr::eq(a.plan, plan)
                && std::ptr::eq(self.plan, a.plan)
                && self.estimate == *q.estimate
                && std::ptr::eq(self.bounds, q.bounds)
                && std::ptr::eq(self.outputs, q.outputs)
                && expected_same
                && self.work == q.work.copied()
                && self.generated == q.generated.copied()
                && guard_same,
            "C1_QUOTE",
            loc,
        )
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Occurrence<'a> {
    pub(super) id: usize,
    pub(super) parent: usize,
    pub(super) depth: usize,
    pub(super) at: BlockId,
    pub(super) callee: usize,
    pub(super) continuation: BlockId,
    pub(super) site: &'a CallSite,
    pub(super) formal_sig: &'a Sig,
    pub(super) formal_caps: &'a Caps,
    pub(super) return_name: &'a str,
    pub(super) return_desc: Desc,
    pub(super) return_cap: u64,
    pub(super) caller_sig: &'a Sig,
    pub(super) caller_caps: &'a Caps,
    pub(super) out_caps: &'a Caps,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum BoundaryCaps<'a> {
    Branch { join: &'a Sig, caps: &'a Caps },
    Repeat { entry: &'a Caps, closed: &'a Caps },
    Functions { out: &'a Caps },
}
#[derive(Clone)]
pub(super) struct Graph<'a> {
    pub(super) route: Route,
    pub(super) source: &'a str,
    pub(super) source_digest: [u8; 32],
    pub(super) seal: [u8; 32],
    pub(super) witness: Option<[u8; 32]>,
    pub(super) version: u32,
    pub(super) profile: GemmProfile,
    pub(super) scope: QuoteScope,
    pub(super) limits: LimitRecord,
    pub(super) aggregate: Aggregate<'a>,
    pub(super) entry_caps: Caps,
    pub(super) boundary_caps: BoundaryCaps<'a>,
    pub(super) definitions: Vec<Definition<'a>>,
    pub(super) contexts: Vec<RegionContext<'a>>,
    pub(super) occurrences: Vec<Occurrence<'a>>,
}

pub(super) fn plan_scopes(plan: &Plan) -> C1Result<(Sig, Sig)> {
    Ok((
        plan.inputs.iter().cloned().collect(),
        crate::runtime_foundation::control::output(plan).map_err(|_| refuse("C1_SLOT", None))?,
    ))
}
impl<'a> Block<'a> {
    pub(super) fn new(
        id: BlockId,
        role: Role,
        span: Option<Span>,
        scopes: (Sig, Sig),
        region: Option<&'a Plan>,
        term: Term,
        edges: Vec<Edge>,
    ) -> Self {
        let (input, output) = scopes;
        let ordered_inputs = input.iter().map(|(n, d)| (n.clone(), *d)).collect();
        let binds = region.map_or_else(Vec::new, |p| p.binds.clone());
        Self {
            id,
            role,
            span,
            input,
            output,
            ordered_inputs,
            binds,
            region,
            term,
            edges,
        }
    }
}
pub(super) fn identity_edge(
    role: EdgeRole,
    ordinal: usize,
    target: BlockId,
    destination: &Sig,
    span: Option<Span>,
) -> Edge {
    Edge {
        role,
        ordinal,
        target,
        mappings: destination
            .iter()
            .map(|(n, d)| Mapping {
                destination: n.clone(),
                source: SlotSource::Local(n.clone()),
                desc: *d,
            })
            .collect(),
        scope_delta: 0,
        release: Release::KeepScope,
        span,
    }
}
pub(super) fn enter_edge(
    target: BlockId,
    formals: &[String],
    args: &[String],
    input: &Sig,
    span: Span,
) -> C1Result<Edge> {
    must(formals.len() == args.len(), "C1_OCCURRENCE", None)?;
    let mappings = formals
        .iter()
        .zip(args)
        .map(|(f, a)| {
            Ok(Mapping {
                destination: f.clone(),
                source: SlotSource::Local(a.clone()),
                desc: *input.get(f).ok_or(refuse("C1_SLOT", None))?,
            })
        })
        .collect::<C1Result<Vec<_>>>()?;
    Ok(Edge {
        role: EdgeRole::Enter,
        ordinal: 0,
        target,
        mappings,
        scope_delta: 1,
        release: Release::PushFrame,
        span: Some(span),
    })
}
pub(super) fn continuation_edge(
    target: BlockId,
    output: &Sig,
    assign: &str,
    ret: &str,
    span: Span,
) -> Edge {
    Edge {
        role: EdgeRole::Continue,
        ordinal: 1,
        target,
        mappings: output
            .iter()
            .map(|(n, d)| Mapping {
                destination: n.clone(),
                source: if n == assign {
                    SlotSource::Returned(ret.into())
                } else {
                    SlotSource::Local(n.clone())
                },
                desc: *d,
            })
            .collect(),
        scope_delta: -1,
        release: Release::PopFrame,
        span: Some(span),
    }
}
// Metadata only. Old compiler has precisely the sorted input registers first.
pub(super) fn input_caps(plan: &Plan, bounds: &[u64]) -> C1Result<Caps> {
    must(
        bounds.len() == plan.inst.len() && plan.inputs.len() <= bounds.len(),
        "C1_QUOTE",
        None,
    )?;
    Ok(plan
        .inputs
        .iter()
        .zip(bounds)
        .map(|((name, _), cap)| (name.clone(), *cap))
        .collect())
}
fn span_ok(s: Span, source: &str) -> bool {
    s.start < s.end
        && s.end <= source.len()
        && source.is_char_boundary(s.start)
        && source.is_char_boundary(s.end)
}
fn typed(d: Desc) -> bool {
    d.kind == Kind::DenseF64 && d.nnz == 0 && d.shape.axes().len() == 2 && d.shape.logical() > 0
}
fn scalar(d: Desc) -> bool {
    typed(d) && d.shape.axes() == [1, 1]
}
fn width(d: Desc) -> Option<u64> {
    typed(d)
        .then_some(d.shape.logical())
        .and_then(|n| n.checked_mul(8))
}
fn caps_fit(sig: &Sig, caps: &Caps) -> bool {
    sig.keys().eq(caps.keys())
        && sig.iter().all(|(n, d)| {
            width(*d).is_some_and(|w| w <= caps[n]) && caps[n] <= ViewLimits::default().resident
        })
}
fn caps_le(a: &Caps, b: &Caps) -> bool {
    a.keys().eq(b.keys()) && a.iter().all(|(n, c)| *c <= b[n])
}
fn valid_sig(s: &Sig) -> bool {
    s.len() <= 128 && s.iter().all(|(n, d)| crate::identifier(n) && typed(*d))
}
fn sum(xs: impl IntoIterator<Item = u64>) -> Option<u64> {
    xs.into_iter().try_fold(0u64, u64::checked_add)
}
fn add(a: u64, b: u64) -> C1Result<u64> {
    a.checked_add(b).ok_or(refuse("C1_QUOTE", None))
}
fn mul(a: u64, b: u64) -> C1Result<u64> {
    a.checked_mul(b).ok_or(refuse("C1_QUOTE", None))
}
fn require_sum(xs: impl IntoIterator<Item = u64>, want: u64) -> C1Result<()> {
    must(sum(xs) == Some(want), "C1_QUOTE", None)
}

// Verify a borrowed, already admitted v7 Plan against projected slots. This is
// a structural type/operand check only; it uses no compiler/estimator/VM.
fn check_block(b: &Block<'_>, source: &str, digest: [u8; 32], policy: Policy) -> C1Result<()> {
    let loc = Some(b.id);
    must(valid_sig(&b.input) && valid_sig(&b.output), "C1_SLOT", loc)?;
    must(
        b.ordered_inputs == crate::runtime_foundation::control::vector(&b.input),
        "C1_SLOT",
        loc,
    )?;
    if let Some(s) = b.span {
        must(span_ok(s, source), "C1_SPAN", loc)?;
    }
    let Some(p) = b.region else {
        must(b.binds.is_empty(), "C1_BIND", loc)?;
        return Ok(());
    };
    must(
        p.version == 7
            && p.source.as_bytes() == source.as_bytes()
            && p.source_digest == digest
            && std::ptr::eq(p.source.as_ref(), source),
        "C1_PLAN",
        loc,
    )?;
    must(
        p.compiler_witness == Some(p.seal) && p.inst.len() <= 4096 && p.binds.len() <= 512,
        "C1_PLAN",
        loc,
    )?;
    must(
        p.inputs == b.ordered_inputs && b.binds == p.binds && p.inputs.len() <= p.inst.len(),
        "C1_BIND",
        loc,
    )?;
    for (at, ins) in p.inst.iter().enumerate() {
        must(typed(ins.desc), "C1_SLOT", loc)?;
        let prior = |i: usize| {
            p.inst
                .get(i)
                .filter(|_| i < at)
                .map(|v| v.desc)
                .ok_or(refuse("C1_SLOT", loc))
        };
        if at < p.inputs.len() {
            must(
                matches!(ins.op,Op::Input(i) if i==at)
                    && ins.span == ROOT
                    && ins.desc == p.inputs[at].1,
                "C1_SLOT",
                loc,
            )?;
            continue;
        }
        must(span_ok(ins.span, source), "C1_SPAN", loc)?;
        if b.role == Role::Region {
            let s = b.span.ok_or(refuse("C1_SPAN", loc))?;
            must(
                ins.span.start >= s.start && ins.span.end <= s.end,
                "C1_SPAN",
                loc,
            )?;
        }
        let axes = ins.desc.shape.axes();
        match &ins.op {
            Op::Literal(lit) => {
                let lanes = lit
                    .lanes(policy, ins.span)
                    .map_err(|_| refuse("C1_SLOT", loc))?;
                must(
                    lit.shape == ins.desc.shape
                        && lanes.len() as u64 == ins.desc.shape.logical()
                        && lanes.iter().all(|x| x.is_finite()),
                    "C1_SLOT",
                    loc,
                )?;
            }
            Op::Column(i, c) => {
                let d = prior(*i)?;
                let [r, n] = d.shape.axes() else {
                    return Err(refuse("C1_SLOT", loc));
                };
                must(*c < *n && axes == [*r, 1], "C1_SLOT", loc)?;
            }
            Op::CowSet(i, edit) => {
                let d = prior(*i)?;
                let [r, c] = d.shape.axes() else {
                    return Err(refuse("C1_SLOT", loc));
                };
                must(
                    ins.desc == d
                        && edit.row < *r
                        && edit.col < *c
                        && f64::from_bits(edit.bits).is_finite(),
                    "C1_SLOT",
                    loc,
                )?;
            }
            Op::GemmF64 {
                left,
                right,
                profile,
            } => {
                let a = prior(*left)?;
                let z = prior(*right)?;
                let [ar, ac] = a.shape.axes() else {
                    return Err(refuse("C1_SLOT", loc));
                };
                let [zr, zc] = z.shape.axes() else {
                    return Err(refuse("C1_SLOT", loc));
                };
                must(
                    ac == zr && axes == [*ar, *zc] && *profile == GemmProfile::OrdinaryF64V1,
                    "C1_SLOT",
                    loc,
                )?;
            }
            _ => return Err(refuse("C1_PLAN", loc)),
        }
    }
    let mut out = b.input.clone();
    for (n, r) in &b.binds {
        must(crate::identifier(n), "C1_BIND", loc)?;
        let d = p.inst.get(*r).ok_or(refuse("C1_BIND", loc))?.desc;
        out.insert(n.clone(), d);
    }
    must(out == b.output, "C1_BIND", loc)
}
fn check_context(
    ctx: &RegionContext<'_>,
    b: &Block<'_>,
    call_id: usize,
    step_index: usize,
    retention: Retention,
    policy: Policy,
) -> C1Result<()> {
    let loc = Some(b.id);
    let Some(p) = b.region else {
        return Err(refuse("C1_QUOTE", loc));
    };
    must(
        ctx.block == b.id
            && ctx.call_id == call_id
            && ctx.step_index == step_index
            && std::ptr::eq(ctx.plan, p),
        "C1_QUOTE",
        loc,
    )?;
    ctx.check_origin(b.id, call_id, step_index, p, retention)?;
    must(
        ctx.bounds.len() == p.inst.len() && caps_fit(&b.input, &ctx.input_caps),
        "C1_QUOTE",
        loc,
    )?;
    let mut view_work = 0;
    let mut generated = 0;
    for (i, ins) in p.inst.iter().enumerate() {
        let cap = match &ins.op {
            Op::Input(n) => {
                let (name, _) = p.inputs.get(*n).ok_or(refuse("C1_QUOTE", loc))?;
                *ctx.input_caps.get(name).ok_or(refuse("C1_QUOTE", loc))?
            }
            Op::Column(n, _) => {
                view_work = add(view_work, 8)?;
                *ctx.bounds.get(*n).ok_or(refuse("C1_QUOTE", loc))?
            }
            Op::Literal(lit) => {
                let lanes = lit
                    .lanes(policy, ins.span)
                    .map_err(|_| refuse("C1_QUOTE", loc))?;
                mul(lanes.len() as u64, 8)?
            }
            Op::CowSet(..) | Op::GemmF64 { .. } => {
                let n = width(ins.desc).ok_or(refuse("C1_QUOTE", loc))?;
                generated = add(generated, n)?;
                n
            }
            _ => return Err(refuse("C1_QUOTE", loc)),
        };
        must(cap == ctx.bounds[i], "C1_QUOTE", loc)?;
    }
    let mut out = ctx.input_caps.clone();
    for (n, r) in &b.binds {
        out.insert(
            n.clone(),
            *ctx.bounds.get(*r).ok_or(refuse("C1_QUOTE", loc))?,
        );
    }
    must(
        &out == ctx.outputs && caps_fit(&b.output, ctx.outputs),
        "C1_QUOTE",
        loc,
    )?;
    match retention {
        Retention::Retain => must(
            ctx.work.is_none()
                && ctx.generated.is_none()
                && ctx.guard.is_none()
                && ctx.expected_output.is_none(),
            "C1_QUOTE",
            loc,
        )?,
        Retention::Drop => {
            must(
                ctx.work == Some(add(ctx.estimate.work, view_work)?)
                    && ctx.generated == Some(generated),
                "C1_QUOTE",
                loc,
            )?;
            if let Some(g) = &ctx.guard {
                must(
                    g.call_id == call_id
                        && g.step_index == step_index
                        && g.bounds == ctx.bounds
                        && g.outputs == ctx.outputs
                        && ctx.expected_output == Some(&b.output),
                    "C1_QUOTE",
                    loc,
                )?;
            } else {
                must(ctx.expected_output.is_none(), "C1_QUOTE", loc)?;
            }
        }
    }
    Ok(())
}
fn same_edge(b: &Block<'_>, index: usize, wanted: Edge) -> C1Result<()> {
    must(b.edges.get(index) == Some(&wanted), "C1_EDGE", Some(b.id))
}
fn same_slots(a: &Sig, b: &Sig, loc: BlockId) -> C1Result<()> {
    must(a == b, "C1_SCOPE", Some(loc))
}
#[derive(Default)]
struct Walk {
    regions: usize,
    calls: usize,
    seen: std::collections::BTreeSet<usize>,
    stack: Vec<usize>,
    max_depth: usize,
}
impl Graph<'_> {
    pub(super) fn verify(&self) -> C1Result<()> {
        must(
            self.source.is_ascii()
                && self.source.len() <= 128 * 1024
                && self.profile == GemmProfile::OrdinaryF64V1,
            "C1_PLAN",
            None,
        )?;
        must(
            self.version == if self.route == Route::Branch { 7 } else { 1 },
            "C1_PLAN",
            None,
        )?;
        must(
            self.witness == Some(self.seal)
                && !self.definitions.is_empty()
                && self.definitions.len() <= 3,
            "C1_PLAN",
            None,
        )?;
        must(
            match self.scope {
                QuoteScope::Actual {
                    stage: Stage::Standalone,
                    case: None,
                } => true,
                QuoteScope::Actual {
                    stage: Stage::Consumer,
                    case: Some(n),
                } => self.route == Route::Branch && (n == 1 || n == 2),
                QuoteScope::Declared {
                    stage: Stage::Standalone | Stage::Consumer,
                    case: None,
                } => self.route == Route::Branch,
                _ => false,
            },
            "C1_QUOTE",
            None,
        )?;
        must(
            self.route == Route::Branch
                || matches!(
                    self.scope,
                    QuoteScope::Actual {
                        stage: Stage::Standalone,
                        case: None
                    }
                ),
            "C1_QUOTE",
            None,
        )?;
        must(
            self.aggregate.b <= self.limits.resident
                && self.aggregate.w <= self.limits.work
                && self.aggregate.p <= self.limits.payload
                && self.limits.response.is_none_or(|n| self.aggregate.r <= n),
            "C1_QUOTE",
            None,
        )?;
        let policy = self.limits.value();
        let mut last_name: Option<&str> = None;
        for (i, d) in self.definitions.iter().enumerate() {
            must(
                d.id == i
                    && !d.blocks.is_empty()
                    && d.blocks.len() <= 513
                    && valid_sig(&d.entry)
                    && valid_sig(&d.output),
                "C1_STRUCTURE",
                None,
            )?;
            if i == 0 {
                must(d.header.is_none(), "C1_SCOPE", None)?;
            } else {
                let h = d.header.as_ref().ok_or(refuse("C1_SCOPE", None))?;
                must(
                    crate::identifier(&h.name)
                        && crate::identifier(&h.ret)
                        && last_name.is_none_or(|n| n < h.name.as_str())
                        && span_ok(h.span, self.source)
                        && span_ok(h.end, self.source)
                        && h.span.end <= h.end.start,
                    "C1_SCOPE",
                    None,
                )?;
                last_name = Some(&h.name);
                let formals: std::collections::BTreeSet<_> = h.formals.iter().collect();
                must(
                    formals.len() == h.formals.len()
                        && formals.into_iter().eq(d.entry.keys())
                        && d.output.contains_key(&h.ret),
                    "C1_SCOPE",
                    None,
                )?;
            }
            for (j, b) in d.blocks.iter().enumerate() {
                must(b.id == id(i, j), "C1_STRUCTURE", Some(b.id))?;
                check_block(b, self.source, self.source_digest, policy)?;
                for (k, e) in b.edges.iter().enumerate() {
                    must(
                        e.ordinal == k
                            && self
                                .definitions
                                .get(e.target.def)
                                .and_then(|d| d.blocks.get(e.target.step))
                                .is_some(),
                        "C1_EDGE",
                        Some(b.id),
                    )?;
                    if let Some(s) = e.span {
                        must(span_ok(s, self.source), "C1_SPAN", Some(b.id))?;
                    }
                }
            }
            same_slots(&d.entry, &d.blocks[0].input, id(i, 0))?;
            same_slots(
                &d.output,
                &d.blocks.last().unwrap().output,
                d.blocks.last().unwrap().id,
            )?;
        }
        must(
            caps_fit(&self.definitions[0].entry, &self.entry_caps),
            "C1_QUOTE",
            None,
        )?;
        match self.route {
            Route::Branch => self.verify_branch()?,
            Route::Repeat => self.verify_repeat()?,
            Route::Functions => self.verify_functions()?,
        }
        self.verify_aggregate()
    }
    fn verify_branch(&self) -> C1Result<()> {
        must(
            self.definitions.len() == 1 && self.contexts.len() == 4 && self.occurrences.is_empty(),
            "C1_STRUCTURE",
            None,
        )?;
        let d = &self.definitions[0];
        let [pre, yes, no, post] = d.blocks.as_slice() else {
            return Err(refuse("C1_ROLE", None));
        };
        must(
            [pre.role, yes.role, no.role, post.role]
                == [Role::BranchPre, Role::Then, Role::Else, Role::BranchPost],
            "C1_ROLE",
            None,
        )?;
        let Term::Lt { left, right } = &pre.term else {
            return Err(refuse("C1_ROLE", Some(pre.id)));
        };
        let p = pre.region.ok_or(refuse("C1_PLAN", Some(pre.id)))?;
        must(
            [*left, *right]
                .into_iter()
                .all(|i| p.inst.get(i).is_some_and(|x| scalar(x.desc)))
                && pre.span.is_some(),
            "C1_SLOT",
            Some(pre.id),
        )?;
        must(
            yes.term == Term::Jump
                && no.term == Term::Jump
                && post.term == Term::Finish
                && yes.span.is_none()
                && no.span.is_none()
                && post.span.is_none(),
            "C1_ROLE",
            None,
        )?;
        must(
            pre.edges.len() == 2
                && yes.edges.len() == 1
                && no.edges.len() == 1
                && post.edges.is_empty(),
            "C1_EDGE",
            None,
        )?;
        same_slots(&pre.output, &yes.input, yes.id)?;
        same_slots(&pre.output, &no.input, no.id)?;
        same_slots(&yes.output, &post.input, post.id)?;
        same_slots(&no.output, &post.input, post.id)?;
        same_edge(
            pre,
            0,
            identity_edge(EdgeRole::True, 0, yes.id, &yes.input, pre.span),
        )?;
        same_edge(
            pre,
            1,
            identity_edge(EdgeRole::False, 1, no.id, &no.input, pre.span),
        )?;
        same_edge(
            yes,
            0,
            identity_edge(EdgeRole::Jump, 0, post.id, &post.input, None),
        )?;
        same_edge(
            no,
            0,
            identity_edge(EdgeRole::Jump, 0, post.id, &post.input, None),
        )?;
        for (i, b) in d.blocks.iter().enumerate() {
            check_context(
                &self.contexts[i],
                b,
                0,
                i,
                Retention::Retain,
                self.limits.value(),
            )?;
        }
        let [a, b, c, z] = self.contexts.as_slice() else {
            unreachable!()
        };
        must(
            a.input_caps == self.entry_caps
                && &b.input_caps == a.outputs
                && &c.input_caps == a.outputs,
            "C1_QUOTE",
            None,
        )?;
        let join: Caps = post
            .input
            .keys()
            .map(|n| (n.clone(), b.outputs[n].max(c.outputs[n])))
            .collect();
        let BoundaryCaps::Branch {
            join: old_join,
            caps: old_caps,
        } = &self.boundary_caps
        else {
            return Err(refuse("C1_QUOTE", None));
        };
        must(
            *old_join == &post.input && *old_caps == &join && z.input_caps == join,
            "C1_QUOTE",
            Some(post.id),
        )
    }
    fn verify_repeat(&self) -> C1Result<()> {
        must(
            self.definitions.len() == 1 && self.contexts.len() == 3 && self.occurrences.is_empty(),
            "C1_STRUCTURE",
            None,
        )?;
        let d = &self.definitions[0];
        let [pre, head, body, post] = d.blocks.as_slice() else {
            return Err(refuse("C1_ROLE", None));
        };
        must(
            [pre.role, head.role, body.role, post.role]
                == [Role::RepeatPre, Role::Head, Role::Body, Role::RepeatPost],
            "C1_ROLE",
            None,
        )?;
        let Term::LoopHead {
            count,
            max,
            count_span,
            max_span,
        } = &head.term
        else {
            return Err(refuse("C1_ROLE", Some(head.id)));
        };
        let h = head.span.ok_or(refuse("C1_SPAN", Some(head.id)))?;
        let end = body.span.ok_or(refuse("C1_SPAN", Some(body.id)))?;
        must(
            *max <= 64
                && head.input.get(count).is_some_and(|d| scalar(*d))
                && span_ok(*count_span, self.source)
                && span_ok(*max_span, self.source)
                && h.start <= count_span.start
                && count_span.end <= max_span.start
                && max_span.end <= h.end
                && h.end <= end.start,
            "C1_SLOT",
            Some(head.id),
        )?;
        must(
            pre.term == Term::Jump
                && body.term == Term::Latch
                && post.term == Term::Finish
                && pre.span.is_none()
                && post.span.is_none()
                && head.region.is_none()
                && body.region.is_some(),
            "C1_ROLE",
            None,
        )?;
        must(
            pre.edges.len() == 1
                && head.edges.len() == 2
                && body.edges.len() == 1
                && post.edges.is_empty(),
            "C1_EDGE",
            None,
        )?;
        same_slots(&pre.output, &head.input, head.id)?;
        same_slots(&head.input, &head.output, head.id)?;
        same_slots(&head.output, &body.input, body.id)?;
        same_slots(&body.output, &head.input, head.id)?;
        same_slots(&head.output, &post.input, post.id)?;
        must(
            [pre, body, post]
                .into_iter()
                .all(|b| b.binds.iter().all(|(n, _)| n != count)),
            "C1_BIND",
            Some(head.id),
        )?;
        same_edge(
            pre,
            0,
            identity_edge(EdgeRole::Jump, 0, head.id, &head.input, None),
        )?;
        same_edge(
            head,
            0,
            identity_edge(EdgeRole::LoopBody, 0, body.id, &body.input, Some(h)),
        )?;
        same_edge(
            head,
            1,
            identity_edge(EdgeRole::LoopExit, 1, post.id, &post.input, Some(h)),
        )?;
        same_edge(
            body,
            0,
            identity_edge(EdgeRole::Latch, 0, head.id, &head.input, Some(end)),
        )?;
        for (i, b) in [pre, body, post].into_iter().enumerate() {
            check_context(
                &self.contexts[i],
                b,
                0,
                i,
                Retention::Drop,
                self.limits.value(),
            )?;
            must(self.contexts[i].guard.is_none(), "C1_QUOTE", Some(b.id))?;
        }
        let [a, b, z] = self.contexts.as_slice() else {
            unreachable!()
        };
        let BoundaryCaps::Repeat { entry, closed } = &self.boundary_caps else {
            return Err(refuse("C1_QUOTE", None));
        };
        must(
            *entry == a.outputs
                && *closed == &b.input_caps
                && a.input_caps == self.entry_caps
                && b.input_caps == z.input_caps
                && caps_le(a.outputs, &b.input_caps)
                && caps_le(b.outputs, &b.input_caps),
            "C1_QUOTE",
            None,
        )
    }
    fn verify_functions(&self) -> C1Result<()> {
        let BoundaryCaps::Functions { out } = &self.boundary_caps else {
            return Err(refuse("C1_QUOTE", None));
        };
        must(
            self.occurrences.len() <= 64 && !self.occurrences.is_empty(),
            "C1_OCCURRENCE",
            None,
        )?;
        for d in &self.definitions {
            let last = d.blocks.len() - 1;
            for (i, b) in d.blocks.iter().enumerate() {
                if i == last {
                    must(
                        b.region.is_none() && b.edges.is_empty() && b.input == b.output,
                        "C1_ROLE",
                        Some(b.id),
                    )?;
                    match &d.header {
                        None => must(
                            b.role == Role::Finish && b.term == Term::Finish && b.span.is_none(),
                            "C1_ROLE",
                            Some(b.id),
                        )?,
                        Some(h) => must(
                            b.role == Role::Return
                                && b.term
                                    == (Term::Return {
                                        slot: h.ret.clone(),
                                    })
                                && b.span == Some(h.end)
                                && b.input.contains_key(&h.ret),
                            "C1_ROLE",
                            Some(b.id),
                        )?,
                    }
                    continue;
                }
                let next = &d.blocks[i + 1];
                same_slots(&b.output, &next.input, next.id)?;
                let span = b.span.ok_or(refuse("C1_SPAN", Some(b.id)))?;
                if let Some(h) = &d.header {
                    must(
                        span.start >= h.span.end && span.end <= h.end.start,
                        "C1_SPAN",
                        Some(b.id),
                    )?;
                }
                match &b.term {
                    Term::Jump => {
                        must(
                            b.role == Role::Region && b.region.is_some() && b.edges.len() == 1,
                            "C1_ROLE",
                            Some(b.id),
                        )?;
                        same_edge(
                            b,
                            0,
                            identity_edge(EdgeRole::Jump, 0, next.id, &next.input, Some(span)),
                        )?;
                    }
                    Term::Call {
                        callee,
                        target,
                        args,
                        ret,
                    } => {
                        must(
                            b.role == Role::Call
                                && b.region.is_none()
                                && b.edges.len() == 2
                                && *callee > 0,
                            "C1_ROLE",
                            Some(b.id),
                        )?;
                        let child = self
                            .definitions
                            .get(*callee)
                            .ok_or(refuse("C1_EDGE", Some(b.id)))?;
                        let header = child
                            .header
                            .as_ref()
                            .ok_or(refuse("C1_SCOPE", Some(b.id)))?;
                        must(
                            crate::identifier(target)
                                && ret == &header.ret
                                && args.len() == header.formals.len(),
                            "C1_SCOPE",
                            Some(b.id),
                        )?;
                        for (formal, arg) in header.formals.iter().zip(args) {
                            must(
                                b.input.contains_key(arg)
                                    && b.input.get(arg) == child.entry.get(formal),
                                "C1_SLOT",
                                Some(b.id),
                            )?;
                        }
                        let ret_desc =
                            *child.output.get(ret).ok_or(refuse("C1_SLOT", Some(b.id)))?;
                        let mut out = b.input.clone();
                        out.insert(target.clone(), ret_desc);
                        same_slots(&out, &b.output, b.id)?;
                        same_edge(
                            b,
                            0,
                            enter_edge(id(*callee, 0), &header.formals, args, &child.entry, span)?,
                        )?;
                        same_edge(
                            b,
                            1,
                            continuation_edge(next.id, &b.output, target, ret, span),
                        )?;
                    }
                    _ => return Err(refuse("C1_ROLE", Some(b.id))),
                }
            }
        }
        let mut walk = Walk::default();
        let final_caps = self.walk_frame(0, 0, 0, self.entry_caps.clone(), &mut walk)?;
        must(&final_caps == *out, "C1_QUOTE", None)?;
        must(
            walk.regions == self.contexts.len()
                && walk.calls == self.occurrences.len()
                && walk.seen.len() == self.definitions.len()
                && walk.stack.is_empty(),
            "C1_OCCURRENCE",
            None,
        )?;
        if let AggregateDetail::Functions(r) = &self.aggregate.detail {
            must(r.max_call_depth == walk.max_depth, "C1_OCCURRENCE", None)?;
        }
        Ok(())
    }
    fn walk_frame(
        &self,
        definition: usize,
        call_id: usize,
        depth: usize,
        mut caps: Caps,
        walk: &mut Walk,
    ) -> C1Result<Caps> {
        must(
            depth <= 2 && !walk.stack.contains(&definition),
            "C1_OCCURRENCE",
            None,
        )?;
        let d = &self.definitions[definition];
        must(caps_fit(&d.entry, &caps), "C1_QUOTE", None)?;
        walk.seen.insert(definition);
        walk.stack.push(definition);
        walk.max_depth = walk.max_depth.max(depth);
        for b in &d.blocks {
            match &b.term {
                Term::Jump => {
                    let ctx = self
                        .contexts
                        .get(walk.regions)
                        .ok_or(refuse("C1_QUOTE", Some(b.id)))?;
                    walk.regions += 1;
                    check_context(
                        ctx,
                        b,
                        call_id,
                        b.id.step,
                        Retention::Drop,
                        self.limits.value(),
                    )?;
                    must(
                        ctx.guard.is_some() && ctx.input_caps == caps,
                        "C1_QUOTE",
                        Some(b.id),
                    )?;
                    caps = ctx.outputs.clone();
                }
                Term::Call {
                    callee,
                    target,
                    args,
                    ret,
                } => {
                    let child = &self.definitions[*callee];
                    let header = child
                        .header
                        .as_ref()
                        .ok_or(refuse("C1_SCOPE", Some(b.id)))?;
                    let o = self
                        .occurrences
                        .get(walk.calls)
                        .ok_or(refuse("C1_OCCURRENCE", Some(b.id)))?;
                    walk.calls += 1;
                    must(
                        o.id == walk.calls
                            && o.parent == call_id
                            && o.depth == depth + 1
                            && o.at == b.id
                            && o.callee == *callee
                            && o.continuation == id(definition, b.id.step + 1)
                            && o.site.target == *target
                            && o.site.callee == header.name
                            && o.site.args == *args
                            && Some(o.site.span) == b.span,
                        "C1_OCCURRENCE",
                        Some(b.id),
                    )?;
                    let formal_caps: Caps = header
                        .formals
                        .iter()
                        .zip(args)
                        .map(|(f, a)| {
                            Ok((
                                f.clone(),
                                *caps.get(a).ok_or(refuse("C1_QUOTE", Some(b.id)))?,
                            ))
                        })
                        .collect::<C1Result<_>>()?;
                    must(
                        o.formal_sig == &child.entry && o.formal_caps == &formal_caps,
                        "C1_QUOTE",
                        Some(b.id),
                    )?;
                    let child_caps = self.walk_frame(*callee, o.id, o.depth, formal_caps, walk)?;
                    must(&child_caps == o.out_caps, "C1_QUOTE", Some(b.id))?;
                    let return_cap = *child_caps.get(ret).ok_or(refuse("C1_QUOTE", Some(b.id)))?;
                    let return_desc = child.output[ret];
                    caps.insert(target.clone(), return_cap);
                    must(
                        o.return_name == ret
                            && o.return_desc == return_desc
                            && o.return_cap == return_cap
                            && o.caller_sig == &b.output
                            && o.caller_caps == &caps,
                        "C1_QUOTE",
                        Some(b.id),
                    )?;
                }
                Term::Return { .. } | Term::Finish => {}
                _ => return Err(refuse("C1_ROLE", Some(b.id))),
            }
        }
        must(
            caps_fit(&d.output, &caps) && walk.stack.pop() == Some(definition),
            "C1_SCOPE",
            None,
        )?;
        Ok(caps)
    }
    fn verify_aggregate(&self) -> C1Result<()> {
        let g = &self.aggregate;
        match &g.detail {
            AggregateDetail::Branch {
                estimate,
                literals,
                generated,
                origin,
            } => {
                must(
                    self.route == Route::Branch
                        && g.b == estimate.retained_dense_bound
                        && g.w == estimate.work
                        && g.p == estimate.payload
                        && estimate.adapter_peak == 0,
                    "C1_QUOTE",
                    None,
                )?;
                require_sum(
                    self.contexts.iter().map(|c| c.estimate.work),
                    estimate.legacy.work,
                )?;
                require_sum(
                    self.contexts.iter().map(|c| c.estimate.payload),
                    estimate.legacy.payload,
                )?;
                let mut view_work = 0;
                let mut generated_bytes = 0;
                let mut lit_bytes = 0;
                let mut seen: Vec<&Value> = vec![];
                for ctx in &self.contexts {
                    for (i, ins) in ctx.plan.inst.iter().enumerate() {
                        match &ins.op {
                            Op::Column(..) => view_work = add(view_work, 8)?,
                            Op::CowSet(..) | Op::GemmF64 { .. } => {
                                generated_bytes = add(generated_bytes, ctx.bounds[i])?
                            }
                            Op::Literal(lit)
                                if !seen.iter().any(|v| v.shares_dense_backing(&lit.value)) =>
                            {
                                seen.push(lit.value.as_ref());
                                lit_bytes = add(lit_bytes, ctx.bounds[i])?;
                            }
                            _ => {}
                        }
                    }
                }
                must(
                    lit_bytes == *literals && generated_bytes == *generated,
                    "C1_QUOTE",
                    None,
                )?;
                let generated_and_literals = add(*literals, *generated)?;
                match (**origin, self.scope) {
                    (AdmissionOrigin::Actual, QuoteScope::Actual { .. }) => {
                        must(g.b >= generated_and_literals, "C1_QUOTE", None)?
                    }
                    (AdmissionOrigin::Declared, QuoteScope::Declared { .. }) => {
                        must(g.b == generated_and_literals && g.r == 0, "C1_QUOTE", None)?
                    }
                    _ => return Err(refuse("C1_QUOTE", None)),
                }
                require_sum([estimate.legacy.work, view_work, 4], g.w)?;
                require_sum([estimate.legacy.payload, g.b, g.r], g.p)?;
            }
            AggregateDetail::Repeat(r) => {
                must(
                    self.route == Route::Repeat
                        && g.b == r.combined_backing_bound
                        && g.w == r.combined_work_bound
                        && g.p == r.combined_payload_bound
                        && g.r == r.response_bound_bytes
                        && g.r == 0,
                    "C1_QUOTE",
                    None,
                )?;
                let Term::LoopHead { max, .. } = &self.definitions[0].blocks[1].term else {
                    return Err(refuse("C1_ROLE", None));
                };
                let [a, b, z] = self.contexts.as_slice() else {
                    return Err(refuse("C1_QUOTE", None));
                };
                must(
                    *max == r.max_iterations
                        && r.iterations_requested <= *max
                        && r.iterations_completed == 0
                        && r.total_kernels == 0,
                    "C1_QUOTE",
                    None,
                )?;
                must(
                    [a.work, b.work, z.work]
                        == [
                            Some(r.pre_region_work),
                            Some(r.body_region_work),
                            Some(r.post_region_work),
                        ]
                        && [a.estimate.payload, b.estimate.payload, z.estimate.payload]
                            == [
                                r.pre_region_payload,
                                r.body_region_payload,
                                r.post_region_payload,
                            ]
                        && [a.generated, b.generated, z.generated]
                            == [
                                Some(r.pre_potential_generated_bytes),
                                Some(r.body_potential_generated_bytes_per_iteration),
                                Some(r.post_potential_generated_bytes),
                            ],
                    "C1_QUOTE",
                    None,
                )?;
                require_sum(
                    [
                        r.ingress_unique_capacity_bytes,
                        r.plan_literal_bytes,
                        r.pre_potential_generated_bytes,
                        mul(*max, r.body_potential_generated_bytes_per_iteration)?,
                        r.post_potential_generated_bytes,
                    ],
                    g.b,
                )?;
                let body = add(
                    add(r.iteration_control_work, r.body_region_work)?,
                    r.body_boundary_work,
                )?;
                require_sum(
                    [
                        r.host_binding_work_bound,
                        r.pin_binding_work_bound,
                        r.count_control_work,
                        r.pre_region_work,
                        r.pre_boundary_work,
                        mul(*max, body)?,
                        r.post_region_work,
                        r.post_boundary_work,
                    ],
                    g.w,
                )?;
                require_sum(
                    [
                        g.b,
                        r.pre_region_payload,
                        mul(*max, r.body_region_payload)?,
                        r.post_region_payload,
                    ],
                    g.p,
                )?;
            }
            AggregateDetail::Functions(r) => {
                must(
                    self.route == Route::Functions
                        && g.b == r.combined_backing_bound
                        && g.w == r.combined_work_bound
                        && g.p == r.combined_payload_bound
                        && g.r == r.response_bound_bytes
                        && g.r == 0,
                    "C1_QUOTE",
                    None,
                )?;
                let compiled = self
                    .definitions
                    .iter()
                    .flat_map(|d| &d.blocks)
                    .filter(|b| b.region.is_some())
                    .count();
                must(
                    r.function_definitions == self.definitions.len() - 1
                        && r.compiled_numeric_regions == compiled
                        && r.expanded_call_count == self.occurrences.len()
                        && r.numeric_regions_executed == 0
                        && r.calls_started == 0
                        && r.calls_completed == 0
                        && r.total_kernels == 0,
                    "C1_QUOTE",
                    None,
                )?;
                let mut work = 0;
                let mut payload = 0;
                let mut generated = 0;
                for c in &self.contexts {
                    work = add(work, c.work.ok_or(refuse("C1_QUOTE", Some(c.block)))?)?;
                    payload = add(payload, c.estimate.payload)?;
                    generated = add(
                        generated,
                        c.generated.ok_or(refuse("C1_QUOTE", Some(c.block)))?,
                    )?;
                }
                must(
                    work == r.region_compute_work_bound
                        && payload == r.region_payload_bound
                        && generated == r.potential_generated_bytes,
                    "C1_QUOTE",
                    None,
                )?;
                require_sum(
                    [
                        r.ingress_unique_capacity_bytes,
                        r.plan_literal_bytes,
                        generated,
                    ],
                    g.b,
                )?;
                require_sum(
                    [
                        r.host_binding_work_bound,
                        r.pin_binding_work_bound,
                        r.region_compute_work_bound,
                        r.region_boundary_work_bound,
                        r.call_entry_control_work_bound,
                        r.call_return_control_work_bound,
                        r.call_formal_binding_work_bound,
                        r.call_return_binding_work_bound,
                        r.call_caller_boundary_work_bound,
                    ],
                    g.w,
                )?;
                require_sum(
                    [g.b, r.region_payload_bound, r.call_frame_payload_bound],
                    g.p,
                )?;
            }
        }
        Ok(())
    }
    /// Independent correspondence lane: expected graph must be supplied separately
    /// (normally compiled from trusted source/specs and independent old admission).
    pub(super) fn compare(&self, e: &Graph<'_>) -> C1Result<()> {
        self.verify()?;
        e.verify()?;
        let code = "C1_CORRESPONDENCE";
        must(
            self.route == e.route
                && self.source.as_bytes() == e.source.as_bytes()
                && self.version == e.version
                && self.profile == e.profile
                && self.scope == e.scope
                && self.limits == e.limits
                && self.aggregate == e.aggregate
                && self.entry_caps == e.entry_caps
                && self.boundary_caps == e.boundary_caps
                && self.definitions.len() == e.definitions.len()
                && self.contexts.len() == e.contexts.len()
                && self.occurrences == e.occurrences,
            code,
            None,
        )?;
        let mut cmp = Comparison::default();
        for (a, e) in self.definitions.iter().zip(&e.definitions) {
            must(
                a.id == e.id
                    && a.header == e.header
                    && a.entry == e.entry
                    && a.output == e.output
                    && a.blocks.len() == e.blocks.len(),
                code,
                None,
            )?;
            for (a, e) in a.blocks.iter().zip(&e.blocks) {
                must(
                    a.id == e.id
                        && a.role == e.role
                        && a.span == e.span
                        && a.input == e.input
                        && a.output == e.output
                        && a.ordered_inputs == e.ordered_inputs
                        && a.binds == e.binds
                        && a.term == e.term
                        && a.edges == e.edges,
                    code,
                    Some(a.id),
                )?;
                match (a.region, e.region) {
                    (Some(x), Some(y)) => compare_numeric_structure(
                        x,
                        y,
                        self.limits.value(),
                        &format!("c1.{}.{}", a.id.def, a.id.step),
                        &mut cmp,
                    )
                    .map_err(|_| refuse(code, Some(a.id)))?,
                    (None, None) => {}
                    _ => return Err(refuse(code, Some(a.id))),
                }
            }
        }
        for (a, e) in self.contexts.iter().zip(&e.contexts) {
            must(
                a.block == e.block
                    && a.call_id == e.call_id
                    && a.step_index == e.step_index
                    && a.input_caps == e.input_caps
                    && a.bounds == e.bounds
                    && a.outputs == e.outputs
                    && a.expected_output == e.expected_output
                    && a.estimate == e.estimate
                    && a.work == e.work
                    && a.generated == e.generated
                    && a.retention == e.retention
                    && a.guard == e.guard,
                code,
                Some(a.block),
            )?;
        }
        cmp.identity("c1", None, Some(self.source_digest), Some(e.source_digest));
        cmp.identity("c1", None, Some(self.seal), Some(e.seal));
        cmp.identity("c1", None, self.witness, e.witness);
        cmp.finish().map_err(|_| refuse(code, None))
    }
    /// Deterministic human/test-only observation; not wire data or authority.
    pub(super) fn dump(&self) -> C1Result<String> {
        use std::fmt::Write;
        self.verify()?;
        let mut out = String::new();
        writeln!(&mut out,"C1_PROGRAM|{:?}|version{}|{:?}|bytes{}|digest{:02x?}|seal{:02x?}|witness{:02x?}|scope{:?}|limits{:?}|entry{:?}|aggregate{:?}|boundary{:?}",self.route,self.version,self.profile,self.source.len(),self.source_digest,self.seal,self.witness,self.scope,self.limits,self.entry_caps,self.aggregate,self.boundary_caps).unwrap();
        for d in &self.definitions {
            writeln!(
                &mut out,
                "C1_DEF|{}|{:?}|entry{:?}|out{:?}",
                d.id, d.header, d.entry, d.output
            )
            .unwrap();
            for b in &d.blocks {
                writeln!(
                    &mut out,
                    "C1_BLOCK|{:?}|{:?}|span{:?}|in{:?}|out{:?}|bind{:?}|region{}|{:?}|edges{:?}",
                    b.id,
                    b.role,
                    b.span,
                    b.ordered_inputs,
                    b.output,
                    b.binds,
                    b.region.is_some(),
                    b.term,
                    b.edges
                )
                .unwrap();
                if let Some(p) = b.region {
                    writeln!(&mut out,"C1_PLAN|{:?}|version{}|digest{:02x?}|seal{:02x?}|witness{:02x?}|inputs{:?}|binds{:?}",b.id,p.version,p.source_digest,p.seal,p.compiler_witness,p.inputs,p.binds).unwrap();
                    for (i, ins) in p.inst.iter().enumerate() {
                        write!(
                            &mut out,
                            "C1_INST|{:?}|{}|{:?}|{}..{}|",
                            b.id, i, ins.desc, ins.span.start, ins.span.end
                        )
                        .unwrap();
                        if let Op::Literal(lit) = &ins.op {
                            write!(
                                &mut out,
                                "Literal({:?},{:02x?})|bits",
                                lit.shape, lit.raw_le_sha
                            )
                            .unwrap();
                            for w in lit
                                .lanes(self.limits.value(), ins.span)
                                .map_err(|_| refuse("C1_SLOT", Some(b.id)))?
                            {
                                write!(&mut out, " {:016x}", w.to_bits()).unwrap();
                            }
                        } else {
                            write!(&mut out, "{:?}", ins.op).unwrap();
                        }
                        out.push('\n');
                    }
                }
            }
        }
        for c in &self.contexts {
            writeln!(&mut out,"C1_CTX|{:?}|call{}|step{}|{:?}|input{:?}|bounds{:?}|outputs{:?}|expect{:?}|estimate{:?}|work{:?}|gen{:?}|guard{:?}",c.block,c.call_id,c.step_index,c.retention,c.input_caps,c.bounds,c.outputs,c.expected_output,c.estimate,c.work,c.generated,c.guard).unwrap();
        }
        for o in &self.occurrences {
            writeln!(&mut out, "C1_OCC|{:?}", o).unwrap();
        }
        Ok(out)
    }
}
