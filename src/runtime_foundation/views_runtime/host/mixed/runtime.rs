//! C6b private test-only runtime adapter for the already admitted C6a graph.
#![expect(
    clippy::result_large_err,
    reason = "mixed test abort retains a bounded inline origin diagnostic; boxing would allocate during rollback"
)]
use super::*;
use crate::runtime_foundation::views_runtime::{
    c2,
    region_execution::{RegionRun, RegisterLifetime, execute_numeric_region},
};
use std::cell::Cell;
#[cfg(test)]
use std::cell::RefCell;
mod observation;
pub(super) use observation::ScalarCensus;
use observation::{EvidenceSink, NoObservation, RowClass, ScalarAccounting, cut};
#[cfg(test)]
use observation::{Recording, observe};
#[cfg(test)]
pub(super) use observation::{SinkObservations, take_sink_observations};

fn cid(i: Id) -> c2::BlockId {
    c2::id(i.def, i.step)
}
fn mid(i: c2::BlockId) -> Id {
    Id {
        def: i.def,
        step: i.step,
    }
}
fn erole(r: KindOfEdge) -> c2::EdgeRole {
    use c2::EdgeRole as E;
    match r {
        KindOfEdge::Jump => E::Jump,
        KindOfEdge::True => E::True,
        KindOfEdge::False => E::False,
        KindOfEdge::LoopBody => E::LoopBody,
        KindOfEdge::LoopExit => E::LoopExit,
        KindOfEdge::Latch => E::Latch,
        KindOfEdge::Enter => E::Enter,
        KindOfEdge::Continue => E::Continue,
    }
}
fn add_path(a: c2::PathCount, b: c2::PathCount) -> M<c2::PathCount> {
    let add = |a: usize, b: usize| a.checked_add(b).ok_or(reject("C6_CONTROL_LIMIT"));
    Ok(c2::PathCount {
        visits: add(a.visits, b.visits)?,
        regions: add(a.regions, b.regions)?,
        calls: add(a.calls, b.calls)?,
    })
}
// Static path obligations, never used to select an arm or run a numeric region.
fn exact_path(seq: &[Resolved], selected: bool) -> M<c2::PathCount> {
    let mut r = c2::PathCount::default();
    for s in seq {
        let x = match s {
            Resolved::Numeric(_) => c2::PathCount {
                visits: 1,
                regions: 1,
                calls: 0,
            },
            Resolved::Identity(_) => c2::PathCount {
                visits: 1,
                ..Default::default()
            },
            Resolved::If { yes, no, .. } => add_path(
                c2::PathCount {
                    visits: 1,
                    ..Default::default()
                },
                exact_path(if selected { yes } else { no }, selected)?,
            )?,
            Resolved::Call { body, .. } => add_path(
                c2::PathCount {
                    visits: 2,
                    calls: 1,
                    regions: 0,
                },
                exact_path(body, selected)?,
            )?,
            Resolved::Loop { .. } => return Err(reject("C6_PATH")),
        };
        r = add_path(r, x)?;
    }
    Ok(r)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SiteKey {
    Numeric { block: Id, first: usize },
    Call(Id),
}
// Immutable static indices, not self-referential borrows or a second graph.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Directory {
    pub(super) frames: [usize; 2],
    pub(super) count: String,
    pub(super) spec: c2::MixedSpec,
    pub(super) sites: [Option<SiteKey>; MAX_BLOCKS],
    pub(super) predicate: (Id, usize, usize),
    pub(super) continuation: Id,
}
fn usize64(n: u64) -> M<usize> {
    usize::try_from(n).map_err(|_| reject("C6_CONTROL_LIMIT"))
}
impl Directory {
    pub(super) fn build(p: &MixedPlan, d: Dynamic) -> M<Self> {
        let g = &p.stat.graph;
        let frames = [g.frames[0].len(), g.frames[1].len()];
        need(
            frames[0]
                .checked_add(frames[1])
                .is_some_and(|n| n <= MAX_BLOCKS),
            "C6_CONTROL_LIMIT",
        )?;
        let mut outside = c2::PathCount {
            visits: 1,
            ..Default::default()
        };
        let mut body = None;
        let mut latch = None;
        for x in &p.stat.tree {
            if let Resolved::Loop {
                head,
                latch: l,
                body: b,
            } = x
            {
                need(body.is_none() && *head == p.stat.closure.head, "C6_GRAPH")?;
                body = Some(&b[..]);
                latch = Some(*l);
            } else {
                outside = add_path(outside, exact_path(std::slice::from_ref(x), false)?)?;
            }
        }
        let body = body.ok_or(reject("C6_GRAPH"))?;
        let call = g
            .iter()
            .find(|b| matches!(b.term, Term::Call { .. }))
            .ok_or(reject("C6_CALL"))?;
        let Term::Call { child_return, .. } = call.term else {
            return Err(reject("C6_CALL"));
        };
        let continuation = call
            .edges
            .iter()
            .find(|e| e.role == KindOfEdge::Continue)
            .ok_or(reject("C6_CALL"))?
            .to;
        let Term::Head { count, max } = &g.block(p.stat.closure.head)?.term else {
            return Err(reject("C6_GRAPH"));
        };
        let spec = c2::MixedSpec {
            requested: 0,
            max: *max,
            head: cid(p.stat.closure.head),
            latch: cid(latch.ok_or(reject("C6_GRAPH"))?),
            finish: cid(p.stat.finish),
            call: cid(call.id),
            child_end: child_return.step,
            budget: c2::PathCount {
                visits: usize64(d.visits)?,
                regions: usize64(d.regions)?,
                calls: usize64(d.calls)?,
            },
            true_body: exact_path(body, true)?,
            false_body: exact_path(body, false)?,
            outside,
        };
        let mut sites = [None; MAX_BLOCKS];
        let mut predicate = None;
        for b in g.iter() {
            let site = match &b.term {
                Term::Numeric(r) => {
                    plan_at(p, b.id)?;
                    p.stat.quotes.get(&b.id).ok_or(reject("C6_GUARD"))?;
                    Some(SiteKey::Numeric {
                        block: b.id,
                        first: r.first,
                    })
                }
                Term::Call { .. } => Some(SiteKey::Call(b.id)),
                Term::Lt { left, right } => {
                    need(predicate.is_none(), "C6_PREDICATE")?;
                    let index = |name: &String| {
                        b.input
                            .keys()
                            .position(|n| n == name)
                            .ok_or(reject("C6_PREDICATE"))
                    };
                    predicate = Some((b.id, index(left)?, index(right)?));
                    None
                }
                _ => None,
            };
            let i = directory_index(frames, b.id).ok_or(reject("C6_GRAPH"))?;
            sites[i] = site;
        }
        Ok(Self {
            frames,
            count: count.clone(),
            spec,
            sites,
            predicate: predicate.ok_or(reject("C6_PREDICATE"))?,
            continuation,
        })
    }
}
fn directory_index(frames: [usize; 2], i: Id) -> Option<usize> {
    if i.step >= *frames.get(i.def)? {
        return None;
    }
    let n = if i.def == 0 {
        i.step
    } else {
        frames[0].checked_add(i.step)?
    };
    (n < MAX_BLOCKS).then_some(n)
}
struct MixedView<'p, 'd> {
    p: &'p MixedPlan,
    directory: &'d Directory,
    spec: c2::MixedSpec,
}
impl<'p, 'd> MixedView<'p, 'd> {
    fn new(p: &'p MixedPlan, directory: &'d Directory, requested: u64) -> Self {
        Self {
            p,
            directory,
            spec: c2::MixedSpec {
                requested,
                ..directory.spec
            },
        }
    }
    fn site(&self, i: Id) -> c2::ControlResult<&SiteKey> {
        directory_index(self.directory.frames, i)
            .and_then(|n| self.directory.sites.get(n))
            .and_then(Option::as_ref)
            .ok_or(c2::fault("C6_CONTEXT", Some(cid(i))))
    }
    fn call_meta(&self, serial: usize) -> c2::ControlResult<c2::CallMeta> {
        let SiteKey::Call(b) = *self.site(mid(self.spec.call))? else {
            return Err(c2::fault("C6_CALL", Some(self.spec.call)));
        };
        if b != mid(self.spec.call) {
            return Err(c2::fault("C6_CALL", Some(self.spec.call)));
        }
        Ok(c2::CallMeta {
            id: serial,
            parent: 0,
            depth: 1,
            at: self.spec.call,
            callee: 1,
            continuation: cid(self.directory.continuation),
            child_end: self.spec.child_end,
        })
    }
}
impl c2::GraphView for MixedView<'_, '_> {
    type Quote = SiteKey;
    fn root_ok(&self) -> bool {
        self.p.stat.graph.frames[0]
            .first()
            .is_some_and(|b| b.id == Id { def: 0, step: 0 })
    }
    fn schedule(&self) -> c2::Schedule {
        c2::Schedule::Mixed(self.spec)
    }
    fn node(&self, pc: c2::BlockId) -> c2::ControlResult<c2::Node<'_, Self::Quote>> {
        Err(c2::fault("C6_ROUTE", Some(pc)))
    }
    fn node_at_mixed(
        &self,
        pos: c2::Position,
        iteration: u64,
        next_id: usize,
    ) -> c2::ControlResult<c2::Node<'_, Self::Quote>> {
        use c2::{Role as R, Terminator as T};
        let i = mid(pos.pc);
        if pos.depth != i.def
            || pos.depth > 1
            || (i.def == 0 && (pos.call_id != 0 || pos.path != [0, 0]))
            || (i.def == 1
                && (pos.call_id == 0
                    || pos.call_id > next_id
                    || iteration == 0
                    || pos.path != [self.spec.call.step, 0]))
        {
            return Err(c2::fault("C6_FRAME", Some(pos.pc)));
        }
        let b = self
            .p
            .stat
            .graph
            .block(i)
            .map_err(|_| c2::fault("C6_GRAPH", Some(pos.pc)))?;
        let mut region = None;
        let mut call = None;
        let (role, term, span) = match &b.term {
            Term::Numeric(a) => {
                let site = self.site(i)?;
                let SiteKey::Numeric { block, first } = *site else {
                    return Err(c2::fault("C6_CONTEXT", Some(pos.pc)));
                };
                if block != b.id || first != a.first {
                    return Err(c2::fault("C6_CONTEXT", Some(pos.pc)));
                }
                let plan = self
                    .p
                    .plans
                    .get(&first)
                    .ok_or(c2::fault("C6_CONTEXT", Some(pos.pc)))?;
                region = Some(c2::RegionRef { plan, quote: site });
                (R::Region, T::Jump, a.span)
            }
            Term::Identity => (R::Identity, T::Identity, ROOT),
            Term::Lt { .. } => {
                let (at, left, right) = self.directory.predicate;
                if at != i {
                    return Err(c2::fault("C6_PREDICATE", Some(pos.pc)));
                }
                (R::FramePredicate, T::FrameLt { left, right }, ROOT)
            }
            Term::Head { max, .. } => (
                R::Head,
                T::LoopHead {
                    max: *max,
                    count_span: ROOT,
                    max_span: ROOT,
                },
                ROOT,
            ),
            Term::Latch { .. } => (R::LoopLatch, T::PureLatch, ROOT),
            Term::Call { .. } => {
                call = Some(c2::CallRef {
                    meta: self.call_meta(next_id)?,
                    quote: self.site(i)?,
                });
                (R::Call, T::Call { callee: 1 }, ROOT)
            }
            Term::Return { .. } => {
                call = Some(c2::CallRef {
                    meta: self.call_meta(pos.call_id)?,
                    quote: self.site(mid(self.spec.call))?,
                });
                (R::Return, T::Return, ROOT)
            }
            Term::Finish => (R::Finish, T::Finish, ROOT),
        };
        let mut edges = [None; 2];
        for e in &b.edges {
            let (scope_delta, release) = match e.role {
                KindOfEdge::Enter => (1, c2::Release::PushFrame),
                KindOfEdge::Continue => (-1, c2::Release::PopFrame),
                _ => (0, c2::Release::KeepScope),
            };
            let slot = edges
                .get_mut(e.ordinal)
                .ok_or(c2::fault("C6_EDGE", Some(pos.pc)))?;
            if slot.is_some() {
                return Err(c2::fault("C6_EDGE", Some(pos.pc)));
            }
            *slot = Some(c2::StepEdge {
                role: erole(e.role),
                ordinal: e.ordinal,
                target: cid(e.to),
                scope_delta,
                release,
                span: Some(span),
            });
        }
        let mut node = c2::Node::new(
            c2::BlockMeta {
                id: pos.pc,
                role,
                span: Some(span),
                term,
                edges,
            },
            region,
        );
        node.call = call;
        node.frame = Some(c2::FrameMeta {
            call_id: pos.call_id,
            depth: pos.depth,
            end: if i.def == 0 {
                self.spec.finish.step
            } else {
                self.spec.child_end
            },
        });
        Ok(node)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ProbePhase {
    Entry,
    BeforeCount,
    AfterCount,
    RegionEntry,
    KernelBefore,
    KernelAfter,
    RegionBoundary,
    Head,
    BeforePredicate,
    AfterPredicate,
    BeforeEnter,
    AfterEnter,
    BeforeReturn,
    AfterReturn,
    BeforeLatch,
    BeforeCommit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Probe {
    pub(super) phase: ProbePhase,
    pub(super) instruction: Option<usize>,
    pub(super) block: Option<c2::BlockId>,
    pub(super) span: Span,
    pub(super) iteration: u64,
    pub(super) frame_call_id: usize,
    pub(super) frame_depth: usize,
    pub(super) occurrence: Option<usize>,
    pub(super) entry_prefix: usize,
    pub(super) active_frames: usize,
    pub(super) kernels: usize,
    pub(super) calls_started: usize,
    pub(super) calls_completed: usize,
    pub(super) latches: u64,
    pub(super) regions: usize,
    pub(super) predicates: usize,
    pub(super) choice: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MixedFailure {
    pub(super) code: &'static str,
    pub(super) span: Span,
    pub(super) kernels_started: usize,
    pub(super) origin: Probe,
}
type X<T> = Result<T, MixedFailure>;
impl Probe {
    fn error(self, code: &'static str, span: Span, k: usize) -> MixedFailure {
        MixedFailure {
            code,
            span,
            kernels_started: k,
            origin: Probe {
                span,
                kernels: k,
                ..self
            },
        }
    }
    fn failed(self, f: Failure) -> MixedFailure {
        self.error(f.kind, f.span, f.kernels_started)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Progress {
    pub(super) kernels: usize,
    pub(super) regions: usize,
    pub(super) started: usize,
    pub(super) returned: usize,
    pub(super) latches: u64,
    pub(super) predicates: usize,
    pub(super) peak: u64,
    pub(super) final_live: u64,
    pub(super) edge_pairs: u64,
    pub(super) edges: usize,
    pub(super) max_depth: usize,
    pub(super) frame_copy_bytes: u64,
    pub(super) return_copy_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Context {
    block: Option<c2::BlockId>,
    span: Span,
    iteration: u64,
    frame: usize,
    depth: usize,
    occurrence: Option<usize>,
    entry_prefix: usize,
}
impl Context {
    fn static_root() -> Self {
        Self {
            block: None,
            span: ROOT,
            iteration: 0,
            frame: 0,
            depth: 0,
            occurrence: None,
            entry_prefix: 0,
        }
    }
    fn node(b: &c2::BlockMeta, v: c2::Visit) -> M<Self> {
        let f = v.function.ok_or(reject("C6_FRAME"))?;
        Ok(Self {
            block: Some(b.id),
            span: b.span.unwrap_or(ROOT),
            iteration: v.iteration,
            frame: f.frame_call_id,
            depth: f.frame_depth,
            occurrence: f.occurrence,
            entry_prefix: f.entry_prefix,
        })
    }
    fn probe(self, phase: ProbePhase, p: Progress, frames: usize, choice: Option<bool>) -> Probe {
        Probe {
            phase,
            instruction: None,
            block: self.block,
            span: self.span,
            iteration: self.iteration,
            frame_call_id: self.frame,
            frame_depth: self.depth,
            occurrence: self.occurrence,
            entry_prefix: self.entry_prefix,
            active_frames: frames,
            kernels: p.kernels,
            calls_started: p.started,
            calls_completed: p.returned,
            latches: p.latches,
            regions: p.regions,
            predicates: p.predicates,
            choice,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg(test)]
pub(super) enum Row {
    Probe(Probe),
    Transition {
        event: c2::MixedTransition,
        span: Span,
    },
    Abort(MixedFailure),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum CutKind {
    BeforeBind,
    AfterBind,
    Enter,
    Return,
    Final,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[cfg(test)]
pub(super) struct CutHeader {
    pub(super) live_bytes: u64,
    pub(super) trace_index: u32,
    pub(super) first: u32,
    pub(super) count: u32,
    pub(super) kernels: u32,
    pub(super) kind: CutKind,
    pub(super) def: u8,
    pub(super) step: u8,
    pub(super) iteration: u8,
    pub(super) frames: u8,
    pub(super) started: u8,
    pub(super) returned: u8,
    pub(super) latches: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Scope {
    Fixed,
    Frame,
    Register,
}
#[derive(Clone, Copy)]
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] pub(super) struct LiveRef<'a> {
    pub(super) scope: Scope,
    pub(super) frame_call_id: usize,
    pub(super) slot: usize,
    pub(super) value: &'a Arc<Value>, #[cfg(all(test, feature = "runtime-mixed-array-experimental"))] pub(super) array_layout: Option<DenseBacking>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[cfg(test)]
pub(super) struct AliasRow {
    pub(super) scope: Scope,
    pub(super) frame_call_id: usize,
    pub(super) slot: usize,
    pub(super) handle_class: usize,
    pub(super) backing_class: usize,
    pub(super) offset_bytes: u64,
    pub(super) full_cap: u64,
    pub(super) rows: u64,
    pub(super) cols: u64,
}
#[derive(Debug, PartialEq, Eq)]
#[cfg(test)]
pub(super) struct MixedTrace {
    pub(super) rows: Vec<Row>,
    pub(super) cuts: Vec<CutHeader>,
    pub(super) aliases: Vec<AliasRow>,
    row_limit: usize,
    cut_limit: usize,
    alias_limit: usize,
    max_h: usize,
}
#[cfg(test)]
impl MixedTrace {
    fn initial() -> Self {
        #[cfg(test)]
        observe(|o| {
            o.record_initial += 1;
            o.allocation_calls += 1;
        });
        let trace = Self {
            rows: Vec::with_capacity(4),
            cuts: vec![],
            aliases: vec![],
            row_limit: 4,
            cut_limit: 0,
            alias_limit: 0,
            max_h: 0,
        };
        #[cfg(test)]
        observe(|o| {
            o.row_capacity = trace.rows.capacity();
            o.cut_capacity = trace.cuts.capacity();
            o.alias_capacity = trace.aliases.capacity();
        });
        trace
    }
    fn reserve(&mut self, q: &MixedQuote) -> M<()> {
        #[cfg(test)]
        observe(|o| o.record_reserve += 1);
        need(
            std::mem::size_of::<Row>() <= 512
                && std::mem::size_of::<CutHeader>() <= 32
                && std::mem::size_of::<AliasRow>() <= 80,
            "C6_TRACE_LIMIT",
        )?;
        self.row_limit = usize64(q.observer_rows)?;
        self.cut_limit = usize64(q.census.cuts)?;
        self.max_h = usize64(q.max_h)?;
        self.alias_limit = self
            .cut_limit
            .checked_mul(self.max_h)
            .ok_or(reject("C6_TRACE_LIMIT"))?;
        need(
            self.max_h <= 176 && self.rows.len() < self.row_limit,
            "C6_TRACE_LIMIT",
        )?;
        #[cfg(test)]
        observe(|o| o.allocation_calls += 1);
        self.rows
            .try_reserve_exact(self.row_limit - self.rows.len())
            .map_err(|_| reject("C6_TRACE_LIMIT"))?;
        #[cfg(test)]
        observe(|o| {
            o.row_capacity = self.rows.capacity();
            o.allocation_calls += 1;
        });
        self.cuts
            .try_reserve_exact(self.cut_limit)
            .map_err(|_| reject("C6_TRACE_LIMIT"))?;
        #[cfg(test)]
        observe(|o| {
            o.cut_capacity = self.cuts.capacity();
            o.allocation_calls += 1;
        });
        self.aliases
            .try_reserve_exact(self.alias_limit)
            .map_err(|_| reject("C6_TRACE_LIMIT"))?;
        #[cfg(test)]
        observe(|o| o.alias_capacity = self.aliases.capacity());
        need(
            self.rows.capacity() <= self.row_limit
                && self.cuts.capacity() <= self.cut_limit
                && self.aliases.capacity() <= self.alias_limit,
            "C6_TRACE_LIMIT",
        )
    }
    fn push(&mut self, row: Row) -> M<()> {
        #[cfg(test)]
        observe(|o| o.record_push += 1);
        // One row is reserved for the relational abort; no allocation on replay.
        let limit = self.row_limit - usize::from(!matches!(row, Row::Abort(_)));
        need(
            self.rows.len() < limit && self.rows.len() < self.rows.capacity(),
            "C6_TRACE_LIMIT",
        )?;
        self.rows.push(row);
        Ok(())
    }
}
fn emit_probe(
    accounting: &ScalarAccounting,
    sink: &impl EvidenceSink,
    callback: &mut impl FnMut(Probe) -> bool,
    p: Probe,
) -> X<()> {
    #[cfg(test)]
    observe(|o| o.probe_entries += 1);
    accounting
        .row(RowClass::Probe, || sink.probe(p))
        .map_err(|f| p.error(f.kind, f.span, p.kernels))?;
    if callback(p) {
        Err(p.error("R_CANCELLED", p.span, p.kernels))
    } else {
        Ok(())
    }
}
#[cfg(test)]
fn tiny(n: usize) -> M<u8> {
    u8::try_from(n).map_err(|_| reject("C6_TRACE_LIMIT"))
}
#[cfg(test)]
fn small(n: usize) -> M<u32> {
    u32::try_from(n).map_err(|_| reject("C6_TRACE_LIMIT"))
}
#[derive(Clone, Copy)]
struct CutPoint {
    kind: CutKind,
    origin: Probe,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) struct MixedReceipt {
    pub(super) quote: MixedQuote,
    pub(super) progress: Progress,
    pub(super) storage: StorageReceipt,
    pub(super) census_cuts: usize,
    pub(super) census_candidates: usize,
}
#[derive(Debug)]
pub(super) struct MixedResult {
    pub(super) bindings: BTreeMap<String, Handle>,
    pub(super) receipt: MixedReceipt,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct AttemptEvidence {
    pub(super) progress: Progress,
    pub(super) storage: StorageReceipt,
}
#[derive(Debug)]
#[cfg(test)]
pub(super) struct Attempt {
    pub(super) result: X<MixedResult>,
    pub(super) trace: MixedTrace,
    pub(super) evidence: Option<AttemptEvidence>,
}

#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] struct Runner<'p, 'r, P, S> {
    p: &'p MixedPlan,
    requested: u64,
    fixed: &'r Ledger,
    quote: &'r MixedQuote,
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    csc: Option<&'r csc_proof::CscExecution<'r>>, #[cfg(feature = "runtime-mixed-array-experimental")] array: Option<&'r array_proof::ArrayExecution>,
    active: Vec<Session>,
    child: Option<usize>,
    state: EvalState,
    progress: Progress,
    accounting: &'r ScalarAccounting,
    sink: &'r S,
    probe: &'r mut P,
    last: Cell<Probe>,
    trace_fault: Cell<bool>,
    committed: bool,
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] impl<'p, P: FnMut(Probe) -> bool, S: EvidenceSink> Runner<'p, '_, P, S> {
    fn context(&self, b: &c2::BlockMeta, v: c2::Visit) -> X<Context> {
        Context::node(b, v).map_err(|f| self.last.get().failed(f))
    }
    fn failure(&self, c: Context, phase: ProbePhase, code: &'static str) -> MixedFailure {
        c.probe(phase, self.progress, self.active.len(), None)
            .error(code, ROOT, self.progress.kernels)
    }
    fn poll(&mut self, c: Context, phase: ProbePhase, choice: Option<bool>) -> X<()> {
        let p = c.probe(phase, self.progress, self.active.len(), choice);
        self.last.set(p);
        if self.trace_fault.get() {
            return Err(p.error("C6_TRACE_LIMIT", ROOT, p.kernels));
        }
        emit_probe(self.accounting, self.sink, self.probe, p)
    }
    fn block(&self, id: c2::BlockId) -> X<&'p Block> {
        self.p
            .stat
            .graph
            .block(mid(id))
            .map_err(|f| self.last.get().failed(f))
    }
    fn rec_edge(&mut self, n: usize, origin: Probe) -> X<()> {
        self.progress.edges = self
            .progress
            .edges
            .checked_add(1)
            .ok_or_else(|| origin.error("C6_CONTROL_LIMIT", ROOT, origin.kernels))?;
        self.progress.edge_pairs = plus(
            self.progress.edge_pairs,
            num(n).map_err(|f| origin.failed(f))?,
        )
        .map_err(|f| origin.failed(f))?;
        if self.progress.edge_pairs > self.quote.edge_pairs {
            return Err(origin.error("C6_EDGE", ROOT, origin.kernels));
        }
        Ok(())
    }
    fn observe_live(&mut self, kind: CutKind, c: Context, phase: ProbePhase) -> X<u64> {
        let p = c.probe(phase, self.progress, self.active.len(), None);
        let live = cut(
            self.accounting,
            self.sink,
            self.fixed,
            &self.active,
            &[],
            self.child,
            CutPoint { kind, origin: p },
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            self.csc, #[cfg(feature = "runtime-mixed-array-experimental")] self.array,
        )
        .map_err(|f| p.error(f.kind, f.span, p.kernels))?;
        if live > self.quote.backing {
            return Err(p.error("C6_BACKING_LIMIT", ROOT, p.kernels));
        }
        self.progress.peak = self.progress.peak.max(live);
        self.progress.final_live = live;
        Ok(live)
    }
    fn numeric(&mut self, n: &c2::Node<'_, SiteKey>, v: c2::Visit) -> X<()> {
        #[cfg(test)]
        observe(|o| o.numeric_dispatches += 1);
        let c = self.context(&n.meta, v)?;
        let r = n
            .region
            .as_ref()
            .ok_or_else(|| self.failure(c, ProbePhase::RegionEntry, "C6_REGION"))?;
        let SiteKey::Numeric { block: at, first } = *r.quote else {
            return Err(self.failure(c, ProbePhase::RegionEntry, "C6_REGION"));
        };
        let block = self.block(cid(at))?;
        let plan = self
            .p
            .plans
            .get(&first)
            .ok_or_else(|| self.failure(c, ProbePhase::RegionEntry, "C6_REGION"))?;
        let quote = self
            .p
            .stat
            .quotes
            .get(&at)
            .ok_or_else(|| self.failure(c, ProbePhase::RegionEntry, "C6_REGION"))?;
        if !matches!(block.term, Term::Numeric(a) if a.first == first)
            || block.id != mid(n.meta.id)
            || !std::ptr::eq(plan, r.plan)
            || self.active.len() != c.depth + 1
        {
            return Err(self.failure(c, ProbePhase::RegionEntry, "C6_REGION"));
        }
        self.poll(c, ProbePhase::RegionEntry, None)?;
        let prior = self.progress.kernels;
        let progress = self.progress;
        let frames = self.active.len();
        let fixed = self.fixed;
        let child = self.child;
        let bound = self.quote.backing;
        let accounting = self.accounting;
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        let csc = self.csc; #[cfg(feature = "runtime-mixed-array-experimental")] let array = self.array;
        let sink = self.sink;
        let callback = &mut *self.probe;
        let last = &self.last;
        let probe_error = Cell::new(None);
        // Existing VM invokes its real callback before and after each instruction.
        // Count actual calls, distinguish parity, and never synthesize a post poll.
        let vm_polls = Cell::new(0usize);
        let kernel_prefix = Cell::new(prior);
        let outcome = execute_numeric_region(
            RegionRun {
                plan,
                limits: Limits::default(),
                estimate: quote.estimate,
                bounds: &quote.bounds,
                prior,
                lifetime: RegisterLifetime::Drop,
                #[cfg(feature = "runtime-mixed-csc-experimental")]
                csc, #[cfg(feature = "runtime-mixed-array-experimental")] array,
            },
            &mut self.state,
            &mut self.active,
            |span, k| {
                let ordinal = vm_polls.get();
                let at = ordinal / 2;
                let after = ordinal % 2 == 1;
                let phase = if after {
                    ProbePhase::KernelAfter
                } else {
                    ProbePhase::KernelBefore
                };
                let p = Probe {
                    span,
                    kernels: k,
                    instruction: Some(at),
                    ..c.probe(phase, progress, frames, None)
                };
                last.set(p);
                let Some(inst) = plan.inst.get(at) else {
                    probe_error.set(Some(p.error("C6_VM_PROTOCOL", span, k)));
                    return true;
                };
                let expected =
                    kernel_prefix.get() + usize::from(after && !matches!(inst.op, Op::Input(_)));
                if inst.span != span || expected != k {
                    probe_error.set(Some(p.error("C6_VM_PROTOCOL", span, k)));
                    return true;
                }
                if after {
                    kernel_prefix.set(k);
                }
                vm_polls.set(ordinal + 1);
                match emit_probe(accounting, sink, callback, p) {
                    Ok(()) => false,
                    Err(f) => {
                        probe_error.set(Some(f));
                        true
                    }
                }
            },
            |f| last.get().failed(f),
            |active, regs, total| {
                let p = Probe {
                    kernels: total,
                    ..c.probe(ProbePhase::RegionBoundary, progress, active.len(), None)
                };
                let live = cut(
                    accounting,
                    sink,
                    fixed,
                    active,
                    regs,
                    child,
                    CutPoint {
                        kind: CutKind::BeforeBind,
                        origin: p,
                    },
                    #[cfg(feature = "runtime-mixed-csc-experimental")]
                    csc, #[cfg(feature = "runtime-mixed-array-experimental")] array,
                )
                .map_err(|f| p.error(f.kind, f.span, total))?;
                if live > bound {
                    return Err(p.error("C6_BACKING_LIMIT", ROOT, total));
                }
                Ok(live)
            },
            |active, peak, total| {
                let p = Probe {
                    kernels: total,
                    ..c.probe(ProbePhase::RegionBoundary, progress, active.len(), None)
                };
                let frame = active
                    .last()
                    .ok_or_else(|| p.error("C6_FRAME", ROOT, total))?;
                check_region_boundary(
                    frame,
                    &block.output,
                    &quote.outputs,
                    "C6_BOUNDARY",
                    #[cfg(feature = "runtime-mixed-csc-experimental")]
                    csc, #[cfg(feature = "runtime-mixed-array-experimental")] array,
                )
                .map_err(|e| {
                    p.error(
                        e.code,
                        Span {
                            start: e.start,
                            end: e.end,
                        },
                        total,
                    )
                })?;
                let live = cut(
                    accounting,
                    sink,
                    fixed,
                    active,
                    &[],
                    child,
                    CutPoint {
                        kind: CutKind::AfterBind,
                        origin: p,
                    },
                    #[cfg(feature = "runtime-mixed-csc-experimental")]
                    csc, #[cfg(feature = "runtime-mixed-array-experimental")] array,
                )
                .map_err(|f| p.error(f.kind, f.span, total))?;
                if live > peak || live > bound {
                    return Err(p.error("C6_BACKING_LIMIT", ROOT, total));
                }
                Ok((peak, live))
            },
        );
        let out = match outcome {
            Ok(o) => o,
            Err(f) => return Err(probe_error.get().unwrap_or(f)),
        };
        if out.registers.is_some()
            || vm_polls.get() != 2 * plan.inst.len()
            || kernel_prefix.get() != out.total_kernels
        {
            let p = Probe {
                kernels: out.total_kernels,
                ..c.probe(ProbePhase::RegionBoundary, progress, frames, None)
            };
            return Err(p.error("C6_VM_PROTOCOL", ROOT, out.total_kernels));
        }
        self.progress.kernels = out.total_kernels;
        self.progress.regions += 1;
        let (peak, live) = out.witness;
        self.progress.peak = self.progress.peak.max(peak);
        self.progress.final_live = live;
        self.poll(c, ProbePhase::RegionBoundary, None)
    }
    fn normal_edge(&mut self, b: &c2::BlockMeta, role: c2::EdgeRole, v: c2::Visit) -> X<()> {
        let c = self.context(b, v)?;
        let p = c.probe(
            self.last.get().phase,
            self.progress,
            self.active.len(),
            None,
        );
        let source = self.block(b.id)?;
        let e = source
            .edges
            .iter()
            .find(|e| erole(e.role) == role)
            .ok_or_else(|| p.error("C6_EDGE", ROOT, p.kernels))?;
        let target = self
            .p
            .stat
            .graph
            .block(e.to)
            .map_err(|f| p.error(f.kind, f.span, p.kernels))?;
        if source.id.def != target.id.def
            || e.maps.iter().any(|m| {
                m.from.block != source.id
                    || m.from.side != Side::Output
                    || m.to.block != target.id
                    || m.to.side != Side::Input
                    || m.from.name != m.to.name
            })
        {
            return Err(p.error("C6_EDGE", ROOT, p.kernels));
        }
        let frame = self
            .active
            .last()
            .ok_or_else(|| p.error("C6_FRAME", ROOT, p.kernels))?;
        check_region_boundary(
            frame,
            &target.input,
            &target.in_caps,
            "C6_EDGE",
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            self.csc, #[cfg(feature = "runtime-mixed-array-experimental")] self.array,
        )
        .map_err(|e| {
            p.error(
                e.code,
                Span {
                    start: e.start,
                    end: e.end,
                },
                p.kernels,
            )
        })?;
        self.rec_edge(e.maps.len(), p)
    }
    fn enter_once(&mut self, n: &c2::Node<'_, SiteKey>, v: c2::Visit) -> X<usize> {
        let mut c = self.context(&n.meta, v)?;
        let prior = self.progress.kernels;
        c.entry_prefix = prior;
        let id = c
            .occurrence
            .ok_or_else(|| self.failure(c, ProbePhase::BeforeEnter, "C6_CALL"))?;
        let call = n
            .call
            .as_ref()
            .ok_or_else(|| self.failure(c, ProbePhase::BeforeEnter, "C6_CALL"))?;
        let SiteKey::Call(at) = *call.quote else {
            return Err(self.failure(c, ProbePhase::BeforeEnter, "C6_CALL"));
        };
        let b = self.block(cid(at))?;
        if b.id != mid(n.meta.id)
            || c.depth != 0
            || self.active.len() != 1
            || self.child.is_some()
            || id != self.progress.started + 1
        {
            return Err(self.failure(c, ProbePhase::BeforeEnter, "C6_CALL"));
        }
        self.poll(c, ProbePhase::BeforeEnter, None)?;
        let p = c.probe(ProbePhase::BeforeEnter, self.progress, 1, None);
        let Term::Call { args, formals, .. } = &b.term else {
            return Err(p.error("C6_CALL", ROOT, prior));
        };
        let e = b
            .edges
            .iter()
            .find(|e| e.role == KindOfEdge::Enter)
            .ok_or_else(|| p.error("C6_EDGE", ROOT, prior))?;
        let dest = self
            .p
            .stat
            .graph
            .block(e.to)
            .map_err(|f| p.error(f.kind, f.span, prior))?;
        if e.maps.len() != formals.len() || args.len() != formals.len() {
            return Err(p.error("C6_CALL", ROOT, prior));
        }
        let parent = self
            .active
            .last()
            .ok_or_else(|| p.error("C6_FRAME", ROOT, prior))?;
        let mut child = Session {
            bindings: BTreeMap::new(),
        };
        for ((arg, formal), m) in args.iter().zip(formals).zip(&e.maps) {
            if m.from.block != b.id
                || m.from.side != Side::Input
                || m.from.name != *arg
                || m.to.block != dest.id
                || m.to.side != Side::Input
                || m.to.name != *formal
            {
                return Err(p.error("C6_EDGE", ROOT, prior));
            }
            let x = parent
                .bindings
                .get(arg)
                .ok_or_else(|| p.error("C6_CALL", ROOT, prior))?;
            if child.bindings.insert(formal.clone(), x.clone()).is_some() {
                return Err(p.error("C6_CALL", ROOT, prior));
            }
            if !Arc::ptr_eq(&child.bindings[formal], x) {
                return Err(p.error("C6_COPY", ROOT, prior));
            }
        }
        check_region_boundary(
            &child,
            &dest.input,
            &dest.in_caps,
            "C6_CALL",
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            self.csc, #[cfg(feature = "runtime-mixed-array-experimental")] self.array,
        )
        .map_err(|e| p.error(e.code, ROOT, prior))?;
        self.active.push(child);
        self.child = Some(id);
        self.progress.started += 1;
        self.progress.max_depth = self.progress.max_depth.max(1);
        self.observe_live(CutKind::Enter, c, ProbePhase::AfterEnter)?;
        self.poll(c, ProbePhase::AfterEnter, None)?;
        self.rec_edge(
            e.maps.len(),
            c.probe(ProbePhase::AfterEnter, self.progress, 2, None),
        )?;
        Ok(prior)
    }
    fn return_once(&mut self, n: &c2::Node<'_, SiteKey>, v: c2::Visit, prior: usize) -> X<()> {
        let c = self.context(&n.meta, v)?;
        let call = n
            .call
            .as_ref()
            .ok_or_else(|| self.failure(c, ProbePhase::BeforeReturn, "C6_RETURN"))?;
        let SiteKey::Call(at) = *call.quote else {
            return Err(self.failure(c, ProbePhase::BeforeReturn, "C6_RETURN"));
        };
        let b = self.block(cid(at))?;
        if c.depth != 1
            || c.entry_prefix != prior
            || self.active.len() != 2
            || self.child != Some(c.frame)
            || c.occurrence != Some(c.frame)
            || self.progress.returned >= self.progress.started
        {
            return Err(self.failure(c, ProbePhase::BeforeReturn, "C6_RETURN"));
        }
        self.poll(c, ProbePhase::BeforeReturn, None)?;
        let p = c.probe(ProbePhase::BeforeReturn, self.progress, 2, None);
        let Term::Call {
            target,
            ret,
            child_return,
            ..
        } = &b.term
        else {
            return Err(p.error("C6_RETURN", ROOT, p.kernels));
        };
        if *child_return != mid(n.meta.id) {
            return Err(p.error("C6_RETURN", ROOT, p.kernels));
        }
        let child_block = self.block(n.meta.id)?;
        let e = b
            .edges
            .iter()
            .find(|e| e.role == KindOfEdge::Continue)
            .ok_or_else(|| p.error("C6_EDGE", ROOT, p.kernels))?;
        let next = self
            .p
            .stat
            .graph
            .block(e.to)
            .map_err(|f| p.error(f.kind, f.span, p.kernels))?;
        let child = self
            .active
            .last()
            .ok_or_else(|| p.error("C6_FRAME", ROOT, p.kernels))?;
        let returned = child
            .bindings
            .get(ret)
            .ok_or_else(|| p.error("C6_RETURN", ROOT, p.kernels))?
            .clone();
        let d = *child_block
            .output
            .get(ret)
            .ok_or_else(|| p.error("C6_RETURN", ROOT, p.kernels))?;
        let cap = *child_block
            .out_caps
            .get(ret)
            .ok_or_else(|| p.error("C6_RETURN", ROOT, p.kernels))?;
        #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
        verify_handle(
            &Handle(returned.clone()),
            Guard {
                d,
                cap,
                view: d.shape.axes()[1] == 1,
            },
        )
        .map_err(|e| p.error(e.code, ROOT, p.kernels))?; #[cfg(feature = "runtime-mixed-array-experimental")] if let Some(array) = self.array { array .check( &returned, Some((d, cap)), array_proof::MetaSite::Boundary, ROOT, ) .map_err(|f| p.error(f.kind, f.span, p.kernels))?; } else { self.check_csc_or_dense_return(&returned, d, cap, p)?; } #[cfg(not(feature = "runtime-mixed-array-experimental"))]
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        {
            if d.kind == Kind::CscF64 || matches!(returned.as_ref(), Value::SparseCsc(_)) {
                self.csc
                    .ok_or_else(|| p.error("C8_CSC_PROVENANCE", ROOT, p.kernels))?
                    .check(&returned, Some((d, cap)), ROOT)
                    .map_err(|f| p.error(f.kind, ROOT, p.kernels))?;
            } else {
                verify_handle(
                    &Handle(returned.clone()),
                    Guard {
                        d,
                        cap,
                        view: d.shape.axes()[1] == 1,
                    },
                )
                .map_err(|e| p.error(e.code, ROOT, p.kernels))?;
            }
        }
        // Exact admitted mapping: returned target from child, every other
        // destination from the suspended parent. Only target is overwritten.
        let mut found = false;
        for m in &e.maps {
            if m.to.block != next.id || m.to.side != Side::Input {
                return Err(p.error("C6_EDGE", ROOT, p.kernels));
            }
            if m.to.name == *target {
                if found
                    || m.from.block != *child_return
                    || m.from.side != Side::Output
                    || m.from.name != *ret
                {
                    return Err(p.error("C6_EDGE", ROOT, p.kernels));
                }
                found = true;
            } else if m.from.block != b.id
                || m.from.side != Side::Input
                || m.from.name != m.to.name
                || !self.active[0].bindings.contains_key(&m.from.name)
            {
                return Err(p.error("C6_EDGE", ROOT, p.kernels));
            }
        }
        if !found {
            return Err(p.error("C6_RETURN", ROOT, p.kernels));
        }
        drop(
            self.active
                .pop()
                .ok_or_else(|| p.error("C6_FRAME", ROOT, p.kernels))?,
        );
        self.child = None;
        let parent = self
            .active
            .last_mut()
            .ok_or_else(|| p.error("C6_FRAME", ROOT, p.kernels))?;
        parent.bindings.insert(target.clone(), returned.clone());
        if !Arc::ptr_eq(&parent.bindings[target], &returned) {
            return Err(p.error("C6_COPY", ROOT, p.kernels));
        }
        drop(returned);
        check_region_boundary(
            parent,
            &b.output,
            &b.out_caps,
            "C6_RETURN",
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            self.csc, #[cfg(feature = "runtime-mixed-array-experimental")] self.array,
        )
        .map_err(|e| p.error(e.code, ROOT, p.kernels))?;
        check_region_boundary(
            parent,
            &next.input,
            &next.in_caps,
            "C6_EDGE",
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            self.csc, #[cfg(feature = "runtime-mixed-array-experimental")] self.array,
        )
        .map_err(|e| p.error(e.code, ROOT, p.kernels))?;
        // Frozen order: post-pop census before calls_completed increment.
        self.observe_live(CutKind::Return, c, ProbePhase::AfterReturn)?;
        self.progress.returned += 1;
        self.poll(c, ProbePhase::AfterReturn, None)?;
        self.rec_edge(
            e.maps.len(),
            c.probe(ProbePhase::AfterReturn, self.progress, 1, None),
        )
    }
}

fn wrapped<T>(x: X<T>) -> c2::Result<T, MixedFailure> {
    x.map_err(c2::DispatchError::Legacy)
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] impl<P: FnMut(Probe) -> bool, S: EvidenceSink> c2::Hooks for Runner<'_, '_, P, S> {
    type Quote = SiteKey;
    type Bank = ();
    type Output = ();
    type RouteError = MixedFailure;
    fn region(
        &mut self,
        n: &c2::Node<'_, Self::Quote>,
        v: c2::Visit,
    ) -> c2::Result<(), MixedFailure> {
        wrapped(self.numeric(n, v))
    }
    fn predicate(
        &mut self,
        b: &c2::BlockMeta,
        _left: usize,
        _right: usize,
        _bank: (),
    ) -> c2::Result<bool, MixedFailure> {
        Err(c2::DispatchError::Internal(c2::fault(
            "C6_CONTEXT",
            Some(b.id),
        )))
    }
    fn jump(&mut self, _b: &c2::BlockMeta, _bank: ()) -> c2::Result<(), MixedFailure> {
        Ok(())
    }
    fn finish(&mut self, b: &c2::BlockMeta, _bank: ()) -> c2::Result<(), MixedFailure> {
        Err(c2::DispatchError::Internal(c2::fault(
            "C6_CONTEXT",
            Some(b.id),
        )))
    }
    fn frame_lt(
        &mut self,
        b: &c2::BlockMeta,
        left: usize,
        right: usize,
        v: c2::Visit,
    ) -> c2::Result<bool, MixedFailure> {
        wrapped((|| {
            let c = self.context(b, v)?;
            self.poll(c, ProbePhase::BeforePredicate, None)?;
            let p = c.probe(
                ProbePhase::BeforePredicate,
                self.progress,
                self.active.len(),
                None,
            );
            let block = self.block(b.id)?;
            let Term::Lt {
                left: lname,
                right: rname,
            } = &block.term
            else {
                return Err(p.error("C6_PREDICATE", ROOT, p.kernels));
            };
            let frame = self
                .active
                .last()
                .ok_or_else(|| p.error("C6_FRAME", ROOT, p.kernels))?;
            let (a, av) = frame
                .bindings
                .iter()
                .nth(left)
                .ok_or_else(|| p.error("C6_PREDICATE", ROOT, p.kernels))?;
            let (z, zv) = frame
                .bindings
                .iter()
                .nth(right)
                .ok_or_else(|| p.error("C6_PREDICATE", ROOT, p.kernels))?;
            if a != lname || z != rname {
                return Err(p.error("C6_PREDICATE", ROOT, p.kernels));
            } #[cfg(feature = "runtime-mixed-array-experimental")] let choice = if let Some(array) = self.array { array .scalar(av, ROOT) .map_err(|f| p.error(f.kind, f.span, p.kernels))? < array .scalar(zv, ROOT) .map_err(|f| p.error(f.kind, f.span, p.kernels))? } else { control::scalar(av, ROOT).map_err(|f| p.error(f.kind, f.span, p.kernels))? < control::scalar(zv, ROOT).map_err(|f| p.error(f.kind, f.span, p.kernels))? }; #[cfg(not(feature = "runtime-mixed-array-experimental"))]
            let choice = control::scalar(av, ROOT)
                .map_err(|f| p.error(f.kind, f.span, p.kernels))?
                < control::scalar(zv, ROOT).map_err(|f| p.error(f.kind, f.span, p.kernels))?;
            self.progress.predicates += 1;
            self.poll(c, ProbePhase::AfterPredicate, Some(choice))?;
            Ok(choice)
        })())
    }
    fn pure_identity(&mut self, b: &c2::BlockMeta, v: c2::Visit) -> c2::Result<(), MixedFailure> {
        wrapped((|| {
            let c = self.context(b, v)?;
            if self.trace_fault.get() {
                return Err(self.failure(c, self.last.get().phase, "C6_TRACE_LIMIT"));
            }
            if self.block(b.id)?.term != Term::Identity {
                return Err(self.failure(c, self.last.get().phase, "C6_CONTEXT"));
            }
            Ok(())
        })())
    }
    fn mixed_head(&mut self, b: &c2::BlockMeta, v: c2::Visit) -> c2::Result<(), MixedFailure> {
        wrapped((|| {
            let c = self.context(b, v)?;
            if c.iteration != 0 || v.completed != self.progress.latches {
                return Err(self.failure(c, ProbePhase::Head, "C6_HEAD"));
            }
            self.poll(c, ProbePhase::Head, None)
        })())
    }
    fn pure_latch(&mut self, b: &c2::BlockMeta, v: c2::Visit) -> c2::Result<(), MixedFailure> {
        wrapped((|| {
            let c = self.context(b, v)?;
            if self.child.is_some()
                || self.active.len() != 1
                || v.completed != self.progress.latches
                || c.iteration != self.progress.latches + 1
            {
                return Err(self.failure(c, ProbePhase::BeforeLatch, "C6_LATCH"));
            }
            self.poll(c, ProbePhase::BeforeLatch, None)
        })())
    }
    fn mixed_edge(
        &mut self,
        b: &c2::BlockMeta,
        role: c2::EdgeRole,
        v: c2::Visit,
    ) -> c2::Result<(), MixedFailure> {
        if self.trace_fault.get() {
            return wrapped(Err(self.last.get().error(
                "C6_TRACE_LIMIT",
                ROOT,
                self.progress.kernels,
            )));
        }
        wrapped(self.normal_edge(b, role, v))
    }
    fn mixed_latched(&mut self, completed: u64) -> c2::Result<(), MixedFailure> {
        if completed != self.progress.latches + 1 || completed > self.requested {
            return wrapped(Err(self.last.get().error(
                "C6_LATCH",
                ROOT,
                self.progress.kernels,
            )));
        }
        self.progress.latches = completed;
        Ok(())
    }
    fn enter(
        &mut self,
        n: &c2::Node<'_, Self::Quote>,
        v: c2::Visit,
    ) -> c2::Result<usize, MixedFailure> {
        wrapped(self.enter_once(n, v))
    }
    fn return_call(
        &mut self,
        n: &c2::Node<'_, Self::Quote>,
        v: c2::Visit,
        prior: usize,
    ) -> c2::Result<(), MixedFailure> {
        wrapped(self.return_once(n, v, prior))
    }
    fn finish_control(&mut self, b: &c2::BlockMeta) -> c2::Result<(), MixedFailure> {
        wrapped((|| {
            let c = Context {
                block: Some(b.id),
                span: ROOT,
                ..Context::static_root()
            };
            let p = c.probe(
                ProbePhase::BeforeCommit,
                self.progress,
                self.active.len(),
                None,
            );
            if self.trace_fault.get() {
                return Err(p.error("C6_TRACE_LIMIT", ROOT, p.kernels));
            }
            if self.committed
                || self.active.len() != 1
                || self.child.is_some()
                || self.progress.latches != self.requested
                || self.progress.started != self.progress.returned
                || self.progress.predicates as u64 != self.requested
                || mid(b.id) != self.p.stat.finish
            {
                return Err(p.error("C6_FINISH", ROOT, p.kernels));
            }
            let block = self.block(b.id)?;
            check_region_boundary(
                &self.active[0],
                &block.input,
                &block.in_caps,
                "C6_FINISH",
                #[cfg(feature = "runtime-mixed-csc-experimental")]
                self.csc, #[cfg(feature = "runtime-mixed-array-experimental")] self.array,
            )
            .map_err(|e| p.error(e.code, ROOT, p.kernels))?;
            self.observe_live(CutKind::Final, c, ProbePhase::BeforeCommit)?;
            self.poll(c, ProbePhase::BeforeCommit, None)?;
            self.committed = true;
            Ok(())
        })())
    }
    fn function_progress(&self) -> c2::FunctionProgress {
        c2::FunctionProgress {
            calls_started: self.progress.started,
            calls_completed: self.progress.returned,
            regions: self.progress.regions,
            active_frames: self.active.len(),
        }
    }
    fn kernels(&self) -> usize {
        self.progress.kernels
    }
    fn completed(&self) -> u64 {
        self.progress.latches
    }
    fn mixed_trace(&self, event: c2::MixedTransition) {
        #[cfg(test)]
        observe(|o| o.transition_entries += 1);
        // Observed at the actual common drive seam. A trace capacity fault
        // prevents any subsequent hook, and is checked after Finish as well.
        if self.trace_fault.get() {
            return;
        }
        let span = match self.p.stat.graph.block(mid(event.transition.block)) {
            Ok(b) => match b.term {
                Term::Numeric(a) => a.span,
                _ => ROOT,
            },
            Err(_) => {
                self.trace_fault.set(true);
                return;
            }
        };
        let source = event.source;
        let c = Context {
            block: Some(event.transition.block),
            span,
            iteration: event.iteration,
            frame: source.frame_call_id,
            depth: source.frame_depth,
            occurrence: source.occurrence,
            entry_prefix: source.entry_prefix,
        };
        self.last.set(c.probe(
            self.last.get().phase,
            self.progress,
            self.active.len(),
            None,
        ));
        if self
            .accounting
            .row(RowClass::Transition, || self.sink.transition(event, span))
            .is_err()
        {
            self.trace_fault.set(true);
        }
    }
}
/// The only test runtime entry. Static admission precedes one actual common
/// driver invocation. Output Session is moved only after a successful Finish
/// event; no intermediate result handles or receipt escape on any failure.
#[cfg(test)]
pub(super) fn run_mixed(
    p: &MixedPlan,
    values: &[(String, Handle)],
    limits: JobLimits,
    control_limits: ControlLimits,
    probe: &mut impl FnMut(Probe) -> bool,
    observer: &mut impl FnMut(&CutHeader, &[LiveRef<'_>]),
) -> Attempt {
    let sink = Recording::new(observer);
    let a = run_with_evidence(Target::Raw(p), values, limits, control_limits, probe, &sink);
    Attempt {
        result: a.result,
        trace: sink.into_trace(),
        evidence: a.evidence,
    }
}
#[cfg(test)]
pub(super) fn run_verified(
    p: &sealed::VerifiedMixedPlanV1,
    values: &[(String, Handle)],
    limits: JobLimits,
    control_limits: ControlLimits,
    probe: &mut impl FnMut(Probe) -> bool,
    observer: &mut impl FnMut(&CutHeader, &[LiveRef<'_>]),
) -> Attempt {
    let sink = Recording::new(observer);
    let a = run_with_evidence(
        Target::Verified(p),
        values,
        limits,
        control_limits,
        probe,
        &sink,
    );
    Attempt {
        result: a.result,
        trace: sink.into_trace(),
        evidence: a.evidence,
    }
}
#[derive(Debug)]
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] pub(super) struct QuietAttempt {
    pub(super) result: X<MixedResult>,
    pub(super) evidence: Option<AttemptEvidence>,
    pub(super) scalars: ScalarCensus,
    #[cfg(feature = "runtime-mixed-host-experimental")]
    pub(super) production_quote: Option<price::MixedJobQuoteV1>,
    #[cfg(feature = "runtime-mixed-host-experimental")]
    pub(super) ingress_unique_roots: usize,
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    pub(super) csc_receipts: Option<(csc_proof::CscProofReceiptV1, csc_proof::NativeSpmvReceiptV1)>, #[cfg(feature = "runtime-mixed-array-experimental")] pub(super) array_receipt: Option<array_proof::ArrayReceiptV1>,
}
#[cfg(test)]
pub(super) fn run_quiet_verified(
    p: &sealed::VerifiedMixedPlanV1,
    values: &[(String, Handle)],
    limits: JobLimits,
    control_limits: ControlLimits,
    probe: &mut impl FnMut(Probe) -> bool,
) -> QuietAttempt {
    run_with_evidence(
        Target::Verified(p),
        values,
        limits,
        control_limits,
        probe,
        &NoObservation,
    )
}
#[cfg(feature = "runtime-mixed-host-experimental")]
pub(super) fn run_priced(
    p: &price::ProductionPlan,
    values: &[(String, Handle)],
    limits: JobLimits,
    probe: &mut impl FnMut(Probe) -> bool,
) -> QuietAttempt {
    run_with_evidence(
        Target::Priced(p),
        values,
        limits,
        ControlLimits::default(),
        probe,
        &NoObservation,
    )
}
#[derive(Clone, Copy)]
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] enum Target<'a> {
    #[cfg(test)]
    Raw(&'a MixedPlan),
    #[cfg(test)]
    Verified(&'a sealed::VerifiedMixedPlanV1),
    #[cfg(feature = "runtime-mixed-host-experimental")]
    Priced(&'a price::ProductionPlan),
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    CscPriced(&'a price::csc::CscProductionPlan), #[cfg(feature = "runtime-mixed-array-experimental")] ArrayPriced(&'a price::array::ArrayProductionPlan),
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn run_with_evidence(
    target: Target<'_>,
    values: &[(String, Handle)],
    limits: JobLimits,
    control_limits: ControlLimits,
    probe: &mut impl FnMut(Probe) -> bool,
    sink: &impl EvidenceSink,
) -> QuietAttempt {
    #[cfg(test)]
    observe(|o| o.attempts += 1);
    let accounting = ScalarAccounting::initial();
    #[cfg(feature = "runtime-mixed-host-experimental")]
    let production_quote = Cell::new(None);
    #[cfg(feature = "runtime-mixed-host-experimental")]
    let ingress_unique_roots = Cell::new(0usize);
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let csc_receipts = Cell::new(None); #[cfg(feature = "runtime-mixed-array-experimental")] let array_receipt = Cell::new(None);
    let evidence = Cell::new(None);
    let last =
        Cell::new(Context::static_root().probe(ProbePhase::Entry, Progress::default(), 0, None));
    let result = (|| -> X<MixedResult> {
        let pre_error = Cell::new(None);
        let mut static_probe = |phase| {
            let phase = match phase {
                StaticPhase::Entry => ProbePhase::Entry,
                StaticPhase::BeforeCount => ProbePhase::BeforeCount,
                StaticPhase::AfterCount => ProbePhase::AfterCount,
            };
            let point = Context::static_root().probe(phase, Progress::default(), 0, None);
            last.set(point);
            match emit_probe(&accounting, sink, probe, point) {
                Ok(()) => false,
                Err(e) => {
                    pre_error.set(Some(e));
                    true
                }
            }
        };
        let a = match target {
            #[cfg(test)]
            Target::Raw(p) => {
                #[cfg(test)]
                observe(|o| o.raw_admissions += 1);
                admit_mixed(p, values, limits, control_limits, &mut static_probe)
            }
            #[cfg(test)]
            Target::Verified(p) => {
                #[cfg(test)]
                observe(|o| o.verified_admissions += 1);
                sealed::admit_verified(p, values, limits, control_limits, &mut static_probe)
            }
            #[cfg(feature = "runtime-mixed-host-experimental")]
            Target::Priced(p) => {
                #[cfg(test)]
                observe(|o| o.verified_admissions += 1);
                p.admit(values, limits, control_limits, &mut static_probe)
                    .map(|(a, q)| {
                        production_quote.set(Some(q));
                        ingress_unique_roots.set(a.fixed.values.len());
                        a
                    })
            }
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            Target::CscPriced(p) => {
                #[cfg(test)]
                observe(|o| o.verified_admissions += 1);
                p.admit(values, limits, control_limits, &mut static_probe)
                    .map(|(a, q)| {
                        production_quote.set(Some(q));
                        ingress_unique_roots.set(a.fixed.values.len());
                        a
                    })
            } #[cfg(feature = "runtime-mixed-array-experimental")] Target::ArrayPriced(p) => { #[cfg(test)] observe(|o| o.verified_admissions += 1); p.admit(values, limits, control_limits, &mut static_probe) .map(|(a, q)| { production_quote.set(Some(q)); ingress_unique_roots.set(a.fixed.values.len()); a }) }
        }
        .map_err(|f| pre_error.get().unwrap_or_else(|| last.get().failed(f)))?;
        accounting
            .reserve(&a.quote)
            .map_err(|f| last.get().failed(f))?;
        sink.reserve(&a.quote).map_err(|f| last.get().failed(f))?;
        #[cfg(test)]
        let legacy_directory;
        let directory = match target {
            #[cfg(test)]
            Target::Raw(_) => {
                legacy_directory =
                    Directory::build(a.plan, a.quote.dynamic).map_err(|f| last.get().failed(f))?;
                &legacy_directory
            }
            #[cfg(test)]
            Target::Verified(p) => p.directory(),
            #[cfg(feature = "runtime-mixed-host-experimental")]
            Target::Priced(p) => p.structural.directory(),
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            Target::CscPriced(p) => p.structural.directory(), #[cfg(feature = "runtime-mixed-array-experimental")] Target::ArrayPriced(p) => p.structural.directory(),
        };
        let view = MixedView::new(a.plan, directory, a.requested);
        let Admission {
            plan,
            requested,
            base,
            fixed,
            quote,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            csc_ingress, #[cfg(feature = "runtime-mixed-array-experimental")] array_ingress,
        } = a;
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        let csc = match (target, csc_ingress) {
            (Target::CscPriced(p), Some(ingress)) => {
                // Borrow the original physically deduplicated fixed roots only.
                // Final source/compiler/outer/price verification already passed.
                let q = &p.price;
                Some(
                    csc_proof::CscExecution::new(
                        fixed.values.iter().map(|h| &h.0),
                        ingress,
                        q.csc_execution_guard_work,
                        [
                            q.native_apply_calls_max,
                            q.native_apply_terms_max,
                            q.native_apply_output_bytes_max,
                        ],
                    )
                    .map_err(|f| last.get().failed(f))?,
                )
            }
            (Target::CscPriced(_), None) | (_, Some(_)) => {
                return Err(last.get().error("C7_PRICE_IDENTITY", ROOT, 0));
            }
            (_, None) => None,
        }; #[cfg(feature = "runtime-mixed-array-experimental")] let array = match (target, array_ingress) { (Target::ArrayPriced(p), Some(ingress)) => { let q = &p.price; Some( array_proof::ArrayExecution::new( ingress, fixed.array_capacity_checks, q.common.declared_roots, q.common.execution_layout_work, q.array_layout_extra_work, q.metadata_transform_calls_max, [ q.materialize_calls_max, q.materialize_words_max, q.materialize_copy_bytes_max, ], ) .map_err(|f| last.get().failed(f))?, ) } (Target::ArrayPriced(_), None) | (_, Some(_)) => { return Err(last.get().error("C7_PRICE_IDENTITY", ROOT, 0)); } (_, None) => None, };
        let mut active = Vec::new();
        active
            .try_reserve_exact(2)
            .map_err(|_| last.get().error("C6_TRACE_LIMIT", ROOT, 0))?;
        if active.capacity() != 2 {
            return Err(last.get().error("C6_TRACE_LIMIT", ROOT, 0));
        }
        active.push(base);
        let mut runner = Runner {
            p: plan,
            requested,
            fixed: &fixed,
            quote: &quote,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            csc: csc.as_ref(), #[cfg(feature = "runtime-mixed-array-experimental")] array: array.as_ref(),
            active,
            child: None,
            state: EvalState {
                bounds: vec![],
                resident: limits.resident_bytes,
                storage: StorageReceipt::default(),
                sparse: None,
            },
            progress: Progress {
                peak: fixed.bytes,
                final_live: fixed.bytes,
                ..Progress::default()
            },
            accounting: &accounting,
            sink,
            probe,
            last,
            trace_fault: Cell::new(false),
            committed: false,
        };
        #[cfg(test)]
        observe(|o| o.driver_calls += 1);
        let driven = c2::drive(&view, &mut runner);
        evidence.set(Some(AttemptEvidence {
            progress: runner.progress,
            storage: runner.state.storage,
        }));
        match driven {
            Ok(()) => {}
            Err(c2::DispatchError::Legacy(e)) => return Err(e),
            Err(c2::DispatchError::Internal(e)) => {
                let mut origin = runner.last.get();
                if let Some(id) = e.block {
                    origin.block = Some(id);
                    origin.span = match runner.p.stat.graph.block(mid(id)) {
                        Ok(b) => match b.term {
                            Term::Numeric(a) => a.span,
                            _ => ROOT,
                        },
                        Err(_) => ROOT,
                    };
                }
                return Err(origin.error(e.code, origin.span, runner.progress.kernels));
            }
        }
        let origin = runner.last.get();
        if runner.trace_fault.get()
            || !runner.committed
            || runner.active.len() != 1
            || runner.child.is_some()
        {
            return Err(origin.error("C6_FINISH", ROOT, runner.progress.kernels));
        }
        let final_frame = runner
            .active
            .pop()
            .ok_or_else(|| origin.error("C6_FINISH", ROOT, runner.progress.kernels))?;
        let progress = runner.progress;
        let storage = runner.state.storage;
        let totals = accounting.totals();
        sink.finalize(totals, fixed.values.len())
            .map_err(|f| origin.error(f.kind, ROOT, progress.kernels))?;
        let census_cuts = totals.cuts;
        let census_candidates = totals.candidates;
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        csc_receipts.set(
            csc.as_ref()
                .map(|proof| {
                    proof
                        .receipts()
                        .map_err(|f| origin.error(f.kind, f.span, progress.kernels))
                })
                .transpose()?,
        ); #[cfg(feature = "runtime-mixed-array-experimental")] array_receipt.set( array .as_ref() .map(|proof| { proof .receipt() .map_err(|f| origin.error(f.kind, f.span, progress.kernels)) }) .transpose()?, );
        drop(runner);
        let bindings = final_frame
            .bindings
            .into_iter()
            .map(|(n, v)| (n, Handle(v)))
            .collect();
        Ok(MixedResult {
            bindings,
            receipt: MixedReceipt {
                quote,
                progress,
                storage,
                census_cuts,
                census_candidates,
            },
        })
    })();
    let result = match result {
        Ok(r) => Ok(r),
        Err(e) => {
            // The reservation includes one relational abort row even when
            // failure occurs at the last probe. Never append a fake finish.
            if accounting.row(RowClass::Abort, || sink.abort(e)).is_err() {
                Err(e.origin.error("C6_TRACE_LIMIT", ROOT, e.kernels_started))
            } else {
                Err(e)
            }
        }
    };
    QuietAttempt {
        result,
        evidence: evidence.get(),
        scalars: accounting.totals(),
        #[cfg(feature = "runtime-mixed-host-experimental")]
        production_quote: production_quote.get(),
        #[cfg(feature = "runtime-mixed-host-experimental")]
        ingress_unique_roots: ingress_unique_roots.get(),
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        csc_receipts: csc_receipts.get(), #[cfg(feature = "runtime-mixed-array-experimental")] array_receipt: array_receipt.get(),
    }
}
#[cfg(test)]
mod observation_tests;

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub(super) fn run_csc_priced(
    p: &price::csc::CscProductionPlan,
    values: &[(String, Handle)],
    limits: JobLimits,
    probe: &mut impl FnMut(Probe) -> bool,
) -> QuietAttempt {
    run_with_evidence(
        Target::CscPriced(p),
        values,
        limits,
        ControlLimits::default(),
        probe,
        &NoObservation,
    )
}
#[cfg(all(test, feature = "runtime-mixed-csc-experimental"))]
pub(super) fn run_csc_priced_recorded(
    p: &price::csc::CscProductionPlan,
    values: &[(String, Handle)],
    limits: JobLimits,
    probe: &mut impl FnMut(Probe) -> bool,
    observer: &mut impl FnMut(&CutHeader, &[LiveRef<'_>]),
) -> (QuietAttempt, MixedTrace) {
    let sink = Recording::new(observer);
    let result = run_with_evidence(
        Target::CscPriced(p),
        values,
        limits,
        ControlLimits::default(),
        probe,
        &sink,
    );
    (result, sink.into_trace())
}

#[cfg(feature = "runtime-mixed-array-experimental")]
pub(super) fn run_array_priced(
    p: &price::array::ArrayProductionPlan,
    values: &[(String, Handle)],
    limits: JobLimits,
    probe: &mut impl FnMut(Probe) -> bool,
) -> QuietAttempt {
    run_with_evidence(
        Target::ArrayPriced(p),
        values,
        limits,
        ControlLimits::default(),
        probe,
        &NoObservation,
    )
}
#[cfg(all(test, feature = "runtime-mixed-array-experimental"))]
pub(super) fn run_array_priced_recorded(
    p: &price::array::ArrayProductionPlan,
    values: &[(String, Handle)],
    limits: JobLimits,
    probe: &mut impl FnMut(Probe) -> bool,
    observer: &mut impl FnMut(&CutHeader, &[LiveRef<'_>]),
) -> (QuietAttempt, MixedTrace) {
    let sink = Recording::new(observer);
    let result = run_with_evidence(
        Target::ArrayPriced(p),
        values,
        limits,
        ControlLimits::default(),
        probe,
        &sink,
    );
    (result, sink.into_trace())
}

#[cfg(feature = "runtime-mixed-array-experimental")]
impl<P: FnMut(Probe) -> bool, S: EvidenceSink> Runner<'_, '_, P, S> {
    #[cfg(feature = "runtime-mixed-array-experimental")]
    fn check_csc_or_dense_return(
        &self,
        returned: &Arc<Value>,
        d: Desc,
        cap: u64,
        p: Probe,
    ) -> X<()> {
        {
            if d.kind == Kind::CscF64 || matches!(returned.as_ref(), Value::SparseCsc(_)) {
                self.csc
                    .ok_or_else(|| p.error("C8_CSC_PROVENANCE", ROOT, p.kernels))?
                    .check(returned, Some((d, cap)), ROOT)
                    .map_err(|f| p.error(f.kind, ROOT, p.kernels))?;
            } else {
                verify_handle(
                    &Handle(returned.clone()),
                    Guard {
                        d,
                        cap,
                        view: d.shape.axes()[1] == 1,
                    },
                )
                .map_err(|e| p.error(e.code, ROOT, p.kernels))?;
            }
        }
        Ok(())
    }
}
