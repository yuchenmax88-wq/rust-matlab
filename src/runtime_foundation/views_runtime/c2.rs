//! Private shared structured control step, first production branch route.
//! Numeric work remains exclusively in the admitted region executor.
use super::{Failure, Plan, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct BlockId {
    pub(super) def: usize,
    pub(super) step: usize,
}
pub(super) const fn id(def: usize, step: usize) -> BlockId {
    BlockId { def, step }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    BranchPre,
    Then,
    Else,
    BranchPost,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    RepeatPre,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Head,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Body,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    RepeatPost,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Region,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Call,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Return,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Finish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EdgeRole {
    Jump,
    True,
    False,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    LoopBody,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    LoopExit,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Latch,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Enter,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    Continue,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Release {
    KeepScope,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    PushFrame,
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    PopFrame,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Terminator {
    Lt { left: usize, right: usize },
    Jump,
    Finish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StepEdge {
    pub(super) role: EdgeRole,
    pub(super) ordinal: usize,
    pub(super) target: BlockId,
    pub(super) scope_delta: i8,
    pub(super) release: Release,
    pub(super) span: Option<Span>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BlockMeta {
    pub(super) id: BlockId,
    pub(super) role: Role,
    pub(super) span: Option<Span>,
    pub(super) term: Terminator,
    pub(super) edges: [Option<StepEdge>; 2],
}
// The sole branch topology directory. Original plan provides operands and span.
// C1 attaches rich scope mappings in test builds to these very same records.
pub(super) fn branch_directory(span: Span, left: usize, right: usize) -> [BlockMeta; 4] {
    let edge = |role, ordinal, target, span| {
        Some(StepEdge {
            role,
            ordinal,
            target: id(0, target),
            scope_delta: 0,
            release: Release::KeepScope,
            span,
        })
    };
    let jump = [edge(EdgeRole::Jump, 0, 3, None), None];
    [
        BlockMeta {
            id: id(0, 0),
            role: Role::BranchPre,
            span: Some(span),
            term: Terminator::Lt { left, right },
            edges: [
                edge(EdgeRole::True, 0, 1, Some(span)),
                edge(EdgeRole::False, 1, 2, Some(span)),
            ],
        },
        BlockMeta {
            id: id(0, 1),
            role: Role::Then,
            span: None,
            term: Terminator::Jump,
            edges: jump,
        },
        BlockMeta {
            id: id(0, 2),
            role: Role::Else,
            span: None,
            term: Terminator::Jump,
            edges: jump,
        },
        BlockMeta {
            id: id(0, 3),
            role: Role::BranchPost,
            span: None,
            term: Terminator::Finish,
            edges: [None, None],
        },
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Internal {
    pub(super) code: &'static str,
    pub(super) block: Option<BlockId>,
    pub(super) kernels: usize,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Error {
    Legacy(Failure),
    Internal(Internal),
}
impl From<Failure> for Error {
    fn from(e: Failure) -> Self {
        Self::Legacy(e)
    }
}
pub(super) fn internal(code: &'static str, b: Option<BlockId>) -> Error {
    Error::Internal(Internal {
        code,
        block: b,
        kernels: 0,
    })
}
pub(super) type Result<T> = std::result::Result<T, Error>;

// Both compact production and rich C1 test providers expose borrowed nodes here.
// The quote reference is opaque to the cursor and bound by the real route adapter.
pub(super) struct Node<'a, Q> {
    pub(super) meta: BlockMeta,
    pub(super) plan: &'a Plan,
    pub(super) quote: &'a Q,
}
pub(super) trait GraphView {
    type Quote;
    fn root_ok(&self) -> bool;
    fn node(&self, pc: BlockId) -> Result<Node<'_, Self::Quote>>;
}
#[derive(Clone, Copy)]
struct Frame {
    pc: BlockId,
    obligation: Role,
}
struct Cursor {
    stack: [Frame; 1],
    depth: usize,
    visits: usize,
    visited: u8,
    arm: Option<Role>,
}
impl Cursor {
    fn new(graph: &impl GraphView) -> Result<Self> {
        if !graph.root_ok() {
            return Err(internal("C2_FRAME", None));
        }
        Ok(Self {
            stack: [Frame {
                pc: id(0, 0),
                obligation: Role::BranchPre,
            }],
            depth: 1,
            visits: 0,
            visited: 0,
            arm: None,
        })
    }
    fn prepare<'a, G: GraphView>(&mut self, graph: &'a G) -> Result<Node<'a, G::Quote>> {
        if self.depth != 1 || self.visits >= 3 {
            return Err(internal("C2_VISIT", Some(self.stack[0].pc)));
        }
        let Frame { pc, obligation } = self.stack[0];
        if pc.def != 0 || pc.step >= 4 || self.visited & (1u8 << pc.step) != 0 {
            return Err(internal("C2_PC", Some(pc)));
        }
        let b = graph.node(pc)?;
        let m = &b.meta;
        if m.id != pc
            || m.role != obligation
            || !matches!(
                (m.role, m.term),
                (Role::BranchPre, Terminator::Lt { .. })
                    | (Role::Then | Role::Else, Terminator::Jump)
                    | (Role::BranchPost, Terminator::Finish)
            )
        {
            return Err(internal("C2_OBLIGATION", Some(pc)));
        }
        self.visits += 1;
        self.visited |= 1u8 << pc.step;
        Ok(b)
    }
    fn follow(&mut self, graph: &impl GraphView, b: &BlockMeta, role: EdgeRole) -> Result<BlockId> {
        if self.depth != 1 || self.stack[0].pc != b.id {
            return Err(internal("C2_PC", Some(b.id)));
        }
        let need = match (b.role, role) {
            (Role::BranchPre, EdgeRole::True) if self.arm.is_none() => Role::Then,
            (Role::BranchPre, EdgeRole::False) if self.arm.is_none() => Role::Else,
            (Role::Then | Role::Else, EdgeRole::Jump) if self.arm == Some(b.role) => {
                Role::BranchPost
            }
            _ => return Err(internal("C2_EDGE", Some(b.id))),
        };
        let mut found = b.edges.iter().flatten().filter(|e| e.role == role);
        let e = found.next().ok_or(internal("C2_EDGE", Some(b.id)))?;
        let d = e.target;
        if found.next().is_some()
            || e.ordinal != usize::from(role == EdgeRole::False)
            || e.scope_delta != 0
            || e.release != Release::KeepScope
            || e.span
                != if b.role == Role::BranchPre {
                    b.span
                } else {
                    None
                }
            || d.def != 0
            || d.step >= 4
            || self.visited & (1u8 << d.step) != 0
        {
            return Err(internal("C2_EDGE", Some(b.id)));
        }
        let next = graph.node(d)?;
        if next.meta.id != d || next.meta.role != need {
            return Err(internal("C2_EDGE", Some(b.id)));
        }
        if b.role == Role::BranchPre {
            self.arm = Some(need);
        }
        self.stack[0] = Frame {
            pc: d,
            obligation: need,
        };
        Ok(d)
    }
    fn finish_ready(&self, b: &BlockMeta) -> Result<()> {
        let arm_mask = match self.arm {
            Some(Role::Then) => 2,
            Some(Role::Else) => 4,
            _ => 0,
        };
        if self.depth != 1
            || self.stack[0].pc != b.id
            || b.role != Role::BranchPost
            || b.id != id(0, 3)
            || self.visits != 3
            || arm_mask == 0
            || self.visited != (1 | arm_mask | 8)
            || b.edges.iter().any(Option::is_some)
        {
            return Err(internal("C2_FINISH", Some(b.id)));
        }
        Ok(())
    }
}

pub(super) trait Hooks {
    type Quote;
    type Bank;
    type Output;
    fn region(&mut self, b: &Node<'_, Self::Quote>) -> Result<Self::Bank>;
    fn predicate(
        &mut self,
        b: &BlockMeta,
        left: usize,
        right: usize,
        bank: Self::Bank,
    ) -> Result<bool>;
    fn jump(&mut self, b: &BlockMeta, bank: Self::Bank) -> Result<()>;
    fn finish(&mut self, b: &BlockMeta, bank: Self::Bank) -> Result<Self::Output>;
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    fn kernels(&self) -> usize;
}
// One common dispatch loop. Production has no observer, trace allocation or copied graph.
pub(super) fn drive<G: GraphView, H: Hooks<Quote = G::Quote>>(
    graph: &G,
    h: &mut H,
) -> Result<H::Output> {
    let mut cursor = Cursor::new(graph)?;
    loop {
        let node = cursor.prepare(graph)?;
        let b = &node.meta;
        if b.term == Terminator::Finish {
            cursor.finish_ready(b)?;
        }
        #[cfg(all(test, feature = "runtime-foundation-experimental"))]
        observer::emit(Phase::Dispatch, b, h.kernels(), None, cursor.depth);
        let bank = h.region(&node)?;
        #[cfg(all(test, feature = "runtime-foundation-experimental"))]
        observer::emit(Phase::RegionComplete, b, h.kernels(), None, cursor.depth);
        let role = match b.term {
            Terminator::Lt { left, right } => {
                if h.predicate(b, left, right, bank)? {
                    EdgeRole::True
                } else {
                    EdgeRole::False
                }
            }
            Terminator::Jump => {
                h.jump(b, bank)?;
                EdgeRole::Jump
            }
            Terminator::Finish => {
                let out = h.finish(b, bank)?;
                #[cfg(all(test, feature = "runtime-foundation-experimental"))]
                observer::emit(Phase::Finish, b, h.kernels(), None, cursor.depth);
                return Ok(out);
            }
        };
        let next = cursor.follow(graph, b, role)?;
        #[cfg(all(test, feature = "runtime-foundation-experimental"))]
        observer::emit(
            Phase::Edge,
            b,
            h.kernels(),
            Some((role, next)),
            cursor.depth,
        );
        #[cfg(not(all(test, feature = "runtime-foundation-experimental")))]
        let _ = next;
    }
}

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Dispatch,
    RegionComplete,
    Edge,
    Finish,
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Transition {
    pub(super) phase: Phase,
    pub(super) block: BlockId,
    pub(super) role: Role,
    pub(super) edge: Option<EdgeRole>,
    pub(super) next: Option<BlockId>,
    pub(super) kernels: usize,
    pub(super) depth: usize,
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
pub(super) mod observer {
    use super::*;
    use std::cell::RefCell;
    const TRACE_MAX: usize = 18;
    #[derive(Default)]
    pub(in crate::runtime_foundation::views_runtime) struct Capture {
        pub(in crate::runtime_foundation::views_runtime) events: Vec<Transition>,
        pub(in crate::runtime_foundation::views_runtime) fault: Option<Internal>,
    }
    thread_local! {static CAPTURE:RefCell<Option<Capture>>=const{RefCell::new(None)};}
    pub(in crate::runtime_foundation::views_runtime) fn start() {
        CAPTURE.with(|c| {
            assert!(c.borrow().is_none(), "observer already active");
            *c.borrow_mut() = Some(Capture {
                events: Vec::with_capacity(TRACE_MAX),
                fault: None,
            });
        });
    }
    pub(in crate::runtime_foundation::views_runtime) fn take() -> Capture {
        CAPTURE.with(|c| c.borrow_mut().take().unwrap_or_default())
    }
    pub(super) fn emit(
        phase: Phase,
        b: &BlockMeta,
        kernels: usize,
        e: Option<(EdgeRole, BlockId)>,
        depth: usize,
    ) {
        CAPTURE.with(|c| {
            if let Some(cap) = c.borrow_mut().as_mut() {
                assert!(cap.events.len() < TRACE_MAX, "C3 observer bound");
                cap.events.push(Transition {
                    phase,
                    block: b.id,
                    role: b.role,
                    edge: e.map(|x| x.0),
                    next: e.map(|x| x.1),
                    kernels,
                    depth,
                });
            }
        });
    }
    pub(in crate::runtime_foundation::views_runtime) fn fault(f: Internal) {
        CAPTURE.with(|c| {
            if let Some(cap) = c.borrow_mut().as_mut() {
                assert!(cap.fault.is_none());
                cap.fault = Some(f);
            }
        });
    }
}

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
pub(super) struct C1View<'a, 'p, Q> {
    graph: &'a super::c1::Graph<'p>,
    quotes: &'a [Q; 4],
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
impl<'a, 'p, Q> C1View<'a, 'p, Q> {
    pub(super) fn new(graph: &'a super::c1::Graph<'p>, quotes: &'a [Q; 4]) -> Self {
        Self { graph, quotes }
    }
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
impl<Q> GraphView for C1View<'_, '_, Q> {
    type Quote = Q;
    fn root_ok(&self) -> bool {
        use super::c1::Route;
        let g = self.graph;
        g.route == Route::Branch
            && g.definitions.len() == 1
            && g.definitions[0].id == 0
            && g.definitions[0].blocks.len() == 4
            && g.contexts.len() == 4
            && g.occurrences.is_empty()
    }
    fn node(&self, pc: BlockId) -> Result<Node<'_, Q>> {
        use super::c1::{Retention, Term};
        if pc.def != 0 || pc.step >= 4 {
            return Err(internal("C2_PC", Some(pc)));
        }
        let b = self
            .graph
            .definitions
            .first()
            .and_then(|d| d.blocks.get(pc.step))
            .ok_or(internal("C2_PC", Some(pc)))?;
        let c = self
            .graph
            .contexts
            .get(pc.step)
            .ok_or(internal("C2_CONTEXT", Some(pc)))?;
        if c.block != pc
            || c.call_id != 0
            || c.step_index != pc.step
            || c.retention != Retention::Retain
            || !b.region.is_some_and(|p| std::ptr::eq(p, c.plan))
        {
            return Err(internal("C2_CONTEXT", Some(pc)));
        }
        let term = match &b.term {
            Term::Lt { left, right } => Terminator::Lt {
                left: *left,
                right: *right,
            },
            Term::Jump => Terminator::Jump,
            Term::Finish => Terminator::Finish,
            _ => return Err(internal("C2_OBLIGATION", Some(pc))),
        };
        if b.edges.len() > 2 {
            return Err(internal("C2_EDGE", Some(pc)));
        }
        let mut edges = [None, None];
        for (i, e) in b.edges.iter().enumerate() {
            edges[i] = Some(StepEdge {
                role: e.role,
                ordinal: e.ordinal,
                target: e.target,
                scope_delta: e.scope_delta,
                release: e.release,
                span: e.span,
            });
        }
        Ok(Node {
            meta: BlockMeta {
                id: b.id,
                role: b.role,
                span: b.span,
                term,
                edges,
            },
            plan: c.plan,
            quote: &self.quotes[pc.step],
        })
    }
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
pub(super) fn assert_cursor_guards(g: &super::c1::Graph<'_>) {
    use super::c1::{Route, Term};
    fn code<T>(r: Result<T>, expected: &'static str) {
        assert!(matches!(r,Err(Error::Internal(e)) if e.code==expected));
    }
    let quotes = [(); 4];
    let v = C1View::new(g, &quotes);
    let mut bad = g.clone();
    bad.route = Route::Repeat;
    code(Cursor::new(&C1View::new(&bad, &quotes)), "C2_FRAME");
    let mut c = Cursor::new(&v).unwrap();
    c.depth = 2;
    code(c.prepare(&v), "C2_VISIT");
    let mut c = Cursor::new(&v).unwrap();
    c.stack[0].pc = id(0, 9);
    code(c.prepare(&v), "C2_PC");
    let mut c = Cursor::new(&v).unwrap();
    c.visits = 3;
    code(c.prepare(&v), "C2_VISIT");
    let mut c = Cursor::new(&v).unwrap();
    c.prepare(&v).unwrap();
    code(c.prepare(&v), "C2_PC");
    let mut bad = g.clone();
    bad.contexts.swap(0, 1);
    let b = C1View::new(&bad, &quotes);
    code(Cursor::new(&b).unwrap().prepare(&b), "C2_CONTEXT");
    let mut bad = g.clone();
    bad.definitions[0].blocks[0].term = Term::Finish;
    let b = C1View::new(&bad, &quotes);
    code(Cursor::new(&b).unwrap().prepare(&b), "C2_OBLIGATION");
    let mut bad = g.clone();
    bad.definitions[0].blocks[0].edges[0].target = id(0, 3);
    let b = C1View::new(&bad, &quotes);
    let mut c = Cursor::new(&b).unwrap();
    let n = c.prepare(&b).unwrap();
    code(c.follow(&b, &n.meta, EdgeRole::True), "C2_EDGE");
    let mut c = Cursor::new(&v).unwrap();
    c.stack[0] = Frame {
        pc: id(0, 3),
        obligation: Role::BranchPost,
    };
    let n = c.prepare(&v).unwrap();
    code(c.finish_ready(&n.meta), "C2_FINISH");
}
