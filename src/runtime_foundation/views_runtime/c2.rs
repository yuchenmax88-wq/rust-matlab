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
    #[cfg(feature = "runtime-foundation-experimental")]
    RepeatPre,
    #[cfg(feature = "runtime-foundation-experimental")]
    Head,
    #[cfg(feature = "runtime-foundation-experimental")]
    Body,
    #[cfg(feature = "runtime-foundation-experimental")]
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
    #[cfg(feature = "runtime-foundation-experimental")]
    LoopBody,
    #[cfg(feature = "runtime-foundation-experimental")]
    LoopExit,
    #[cfg(feature = "runtime-foundation-experimental")]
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
    Lt {
        left: usize,
        right: usize,
    },
    Jump,
    Finish,
    #[cfg(feature = "runtime-foundation-experimental")]
    LoopHead {
        max: u64,
        count_span: Span,
        max_span: Span,
    },
    #[cfg(feature = "runtime-foundation-experimental")]
    Latch,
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

#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn repeat_directory(
    m: &crate::runtime_foundation::control::RepeatMeta,
) -> [BlockMeta; 4] {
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
    [
        BlockMeta {
            id: id(0, 0),
            role: Role::RepeatPre,
            span: None,
            term: Terminator::Jump,
            edges: [edge(EdgeRole::Jump, 0, 1, None), None],
        },
        BlockMeta {
            id: id(0, 1),
            role: Role::Head,
            span: Some(m.header),
            term: Terminator::LoopHead {
                max: m.max,
                count_span: m.count_span,
                max_span: m.max_span,
            },
            edges: [
                edge(EdgeRole::LoopBody, 0, 2, Some(m.header)),
                edge(EdgeRole::LoopExit, 1, 3, Some(m.header)),
            ],
        },
        BlockMeta {
            id: id(0, 2),
            role: Role::Body,
            span: Some(m.end),
            term: Terminator::Latch,
            edges: [edge(EdgeRole::Latch, 0, 1, Some(m.end)), None],
        },
        BlockMeta {
            id: id(0, 3),
            role: Role::RepeatPost,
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
pub(super) enum DispatchError<E> {
    Legacy(E),
    Internal(Internal),
}
impl<E> From<E> for DispatchError<E> {
    fn from(e: E) -> Self {
        Self::Legacy(e)
    }
}
pub(super) type Error = DispatchError<Failure>;
pub(super) type Result<T, E = Failure> = std::result::Result<T, DispatchError<E>>;
pub(super) type ControlResult<T> = std::result::Result<T, Internal>;
pub(super) fn fault(code: &'static str, b: Option<BlockId>) -> Internal {
    Internal {
        code,
        block: b,
        kernels: 0,
    }
}
pub(super) fn internal(code: &'static str, b: Option<BlockId>) -> Error {
    Error::Internal(fault(code, b))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Schedule {
    Branch,
    #[cfg(feature = "runtime-foundation-experimental")]
    Repeat {
        requested: u64,
        max: u64,
    },
}
// Both Plan and original quote present together, or pure control with neither.
pub(super) struct RegionRef<'a, Q> {
    pub(super) plan: &'a Plan,
    pub(super) quote: &'a Q,
}
pub(super) struct Node<'a, Q> {
    pub(super) meta: BlockMeta,
    pub(super) region: Option<RegionRef<'a, Q>>,
}
pub(super) trait GraphView {
    type Quote;
    fn root_ok(&self) -> bool;
    fn schedule(&self) -> Schedule {
        Schedule::Branch
    }
    fn node(&self, pc: BlockId) -> ControlResult<Node<'_, Self::Quote>>;
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Visit {
    #[cfg(feature = "runtime-foundation-experimental")]
    pub(super) iteration: u64,
    #[cfg(feature = "runtime-foundation-experimental")]
    pub(super) completed: u64,
}
#[derive(Clone, Copy)]
struct Frame {
    pc: BlockId,
    obligation: Role,
}
#[cfg(feature = "runtime-foundation-experimental")]
struct LoopState {
    requested: u64,
    max: u64,
    completed: u64,
    heads: u64,
    bodies: u64,
    pre: bool,
    pending: bool,
    exited: bool,
    post: bool,
}
enum RouteState {
    Branch {
        seen: u8,
        arm: Option<Role>,
    },
    #[cfg(feature = "runtime-foundation-experimental")]
    Repeat(LoopState),
}
struct Cursor {
    stack: [Frame; 1],
    depth: usize,
    visits: usize,
    budget: usize,
    route: RouteState,
}
impl Cursor {
    fn new(graph: &impl GraphView) -> ControlResult<Self> {
        if !graph.root_ok() {
            return Err(fault("C2_FRAME", None));
        }
        let (obligation, budget, route) = match graph.schedule() {
            Schedule::Branch => (
                Role::BranchPre,
                3,
                RouteState::Branch { seen: 0, arm: None },
            ),
            #[cfg(feature = "runtime-foundation-experimental")]
            Schedule::Repeat { requested, max } => {
                if requested > max || max > 64 {
                    return Err(fault("C4_COUNT", None));
                }
                (
                    Role::RepeatPre,
                    2 * requested as usize + 3,
                    RouteState::Repeat(LoopState {
                        requested,
                        max,
                        completed: 0,
                        heads: 0,
                        bodies: 0,
                        pre: false,
                        pending: false,
                        exited: false,
                        post: false,
                    }),
                )
            }
        };
        Ok(Self {
            stack: [Frame {
                pc: id(0, 0),
                obligation,
            }],
            depth: 1,
            visits: 0,
            budget,
            route,
        })
    }
    fn prepare<'a, G: GraphView>(&mut self, graph: &'a G) -> ControlResult<Node<'a, G::Quote>> {
        if self.depth != 1 || self.visits >= self.budget {
            return Err(fault("C2_VISIT", Some(self.stack[0].pc)));
        }
        let Frame { pc, obligation } = self.stack[0];
        if pc.def != 0
            || pc.step >= 4
            || matches!(&self.route,RouteState::Branch{seen,..} if *seen&(1u8<<pc.step)!=0)
        {
            return Err(fault("C2_PC", Some(pc)));
        }
        let b = graph.node(pc)?;
        let m = &b.meta;
        if m.id != pc || m.role != obligation {
            return Err(fault("C2_OBLIGATION", Some(pc)));
        }
        match &mut self.route {
            RouteState::Branch { seen, .. } => {
                if b.region.is_none()
                    || !matches!(
                        (m.role, m.term),
                        (Role::BranchPre, Terminator::Lt { .. })
                            | (Role::Then | Role::Else, Terminator::Jump)
                            | (Role::BranchPost, Terminator::Finish)
                    )
                {
                    return Err(fault("C2_OBLIGATION", Some(pc)));
                }
                *seen |= 1u8 << pc.step;
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Repeat(r) => match (m.role, m.term, b.region.is_some()) {
                (Role::RepeatPre, Terminator::Jump, true)
                    if !r.pre
                        && !r.pending
                        && !r.exited
                        && r.heads == 0
                        && r.bodies == 0
                        && r.completed == 0 =>
                {
                    r.pre = true
                }
                (Role::Head, Terminator::LoopHead { max, .. }, false)
                    if max == r.max
                        && r.pre
                        && !r.pending
                        && !r.exited
                        && r.heads == r.completed
                        && r.bodies == r.completed
                        && r.completed <= r.requested =>
                {
                    r.heads += 1
                }
                (Role::Body, Terminator::Latch, true)
                    if r.pre
                        && r.pending
                        && !r.exited
                        && r.bodies == r.completed
                        && r.heads == r.completed + 1
                        && r.completed < r.requested =>
                {
                    r.bodies += 1
                }
                (Role::RepeatPost, Terminator::Finish, true)
                    if r.pre
                        && r.exited
                        && !r.pending
                        && !r.post
                        && r.completed == r.requested
                        && r.bodies == r.requested
                        && r.heads == r.requested + 1 =>
                {
                    r.post = true
                }
                _ => return Err(fault("C4_OBLIGATION", Some(pc))),
            },
        }
        self.visits += 1;
        Ok(b)
    }
    fn visit(&self, b: &BlockMeta) -> Visit {
        #[cfg(not(feature = "runtime-foundation-experimental"))]
        let _ = b;
        #[cfg(feature = "runtime-foundation-experimental")]
        if let RouteState::Repeat(r) = &self.route {
            return Visit {
                iteration: if b.role == Role::Body {
                    r.completed + 1
                } else {
                    0
                },
                completed: r.completed,
            };
        }
        Visit::default()
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn loop_role(&self, b: &BlockMeta) -> ControlResult<EdgeRole> {
        match &self.route {
            RouteState::Repeat(r)
                if b.role == Role::Head
                    && !r.pending
                    && !r.exited
                    && r.heads == r.completed + 1 =>
            {
                Ok(if r.completed < r.requested {
                    EdgeRole::LoopBody
                } else {
                    EdgeRole::LoopExit
                })
            }
            _ => Err(fault("C4_HEAD", Some(b.id))),
        }
    }
    fn follow(
        &mut self,
        graph: &impl GraphView,
        b: &BlockMeta,
        role: EdgeRole,
    ) -> ControlResult<BlockId> {
        if self.depth != 1 || self.stack[0].pc != b.id {
            return Err(fault("C2_PC", Some(b.id)));
        }
        let need = match &self.route {
            RouteState::Branch { arm, .. } => match (b.role, role) {
                (Role::BranchPre, EdgeRole::True) if arm.is_none() => Role::Then,
                (Role::BranchPre, EdgeRole::False) if arm.is_none() => Role::Else,
                (Role::Then | Role::Else, EdgeRole::Jump) if *arm == Some(b.role) => {
                    Role::BranchPost
                }
                _ => return Err(fault("C2_EDGE", Some(b.id))),
            },
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Repeat(r) => match (b.role, role) {
                (Role::RepeatPre, EdgeRole::Jump)
                    if r.pre && r.heads == 0 && !r.pending && !r.exited =>
                {
                    Role::Head
                }
                (Role::Head, EdgeRole::LoopBody)
                    if r.pre
                        && !r.pending
                        && !r.exited
                        && r.completed < r.requested
                        && r.heads == r.completed + 1
                        && r.bodies == r.completed =>
                {
                    Role::Body
                }
                (Role::Body, EdgeRole::Latch)
                    if r.pending
                        && r.completed < r.requested
                        && r.bodies == r.completed + 1
                        && r.heads == r.bodies =>
                {
                    Role::Head
                }
                (Role::Head, EdgeRole::LoopExit)
                    if r.pre
                        && !r.pending
                        && !r.exited
                        && r.completed == r.requested
                        && r.heads == r.completed + 1
                        && r.bodies == r.completed =>
                {
                    Role::RepeatPost
                }
                _ => return Err(fault("C4_EDGE", Some(b.id))),
            },
        };
        let mut found = b.edges.iter().flatten().filter(|e| e.role == role);
        let e = found.next().ok_or(fault("C2_EDGE", Some(b.id)))?;
        let d = e.target;
        let ordinal = match role {
            EdgeRole::False => 1,
            #[cfg(feature = "runtime-foundation-experimental")]
            EdgeRole::LoopExit => 1,
            _ => 0,
        };
        let span = match b.role {
            Role::BranchPre => b.span,
            #[cfg(feature = "runtime-foundation-experimental")]
            Role::Head | Role::Body => b.span,
            _ => None,
        };
        if found.next().is_some()
            || e.ordinal != ordinal
            || e.scope_delta != 0
            || e.release != Release::KeepScope
            || e.span != span
            || d.def != 0
            || d.step >= 4
            || matches!(&self.route,RouteState::Branch{seen,..} if *seen&(1u8<<d.step)!=0)
        {
            return Err(fault("C2_EDGE", Some(b.id)));
        }
        let next = graph.node(d)?;
        if next.meta.id != d || next.meta.role != need {
            return Err(fault("C2_EDGE", Some(b.id)));
        }
        match &mut self.route {
            RouteState::Branch { arm, .. } => {
                if b.role == Role::BranchPre {
                    *arm = Some(need);
                }
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Repeat(r) => match role {
                EdgeRole::LoopBody => r.pending = true,
                EdgeRole::Latch => {
                    r.completed += 1;
                    r.pending = false;
                }
                EdgeRole::LoopExit => r.exited = true,
                _ => {}
            },
        }
        self.stack[0] = Frame {
            pc: d,
            obligation: need,
        };
        Ok(d)
    }
    fn finish_ready(&self, b: &BlockMeta) -> ControlResult<()> {
        let ready = match &self.route {
            RouteState::Branch { seen, arm } => {
                let mask = match arm {
                    Some(Role::Then) => 2,
                    Some(Role::Else) => 4,
                    _ => 0,
                };
                b.role == Role::BranchPost && mask != 0 && *seen == (1 | mask | 8)
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Repeat(r) => {
                b.role == Role::RepeatPost
                    && r.pre
                    && r.post
                    && r.exited
                    && !r.pending
                    && r.completed == r.requested
                    && r.bodies == r.requested
                    && r.heads == r.requested + 1
            }
        };
        if self.depth != 1
            || self.stack[0].pc != b.id
            || b.id != id(0, 3)
            || self.visits != self.budget
            || !ready
            || b.edges.iter().any(Option::is_some)
        {
            return Err(fault("C2_FINISH", Some(b.id)));
        }
        Ok(())
    }
}

pub(super) trait Hooks {
    type Quote;
    type Bank;
    type Output;
    type RouteError;
    fn region(
        &mut self,
        b: &Node<'_, Self::Quote>,
        visit: Visit,
    ) -> Result<Self::Bank, Self::RouteError>;
    fn predicate(
        &mut self,
        b: &BlockMeta,
        left: usize,
        right: usize,
        bank: Self::Bank,
    ) -> Result<bool, Self::RouteError>;
    fn jump(&mut self, b: &BlockMeta, bank: Self::Bank) -> Result<(), Self::RouteError>;
    #[cfg(feature = "runtime-foundation-experimental")]
    fn latch(
        &mut self,
        b: &BlockMeta,
        _bank: Self::Bank,
        _visit: Visit,
    ) -> Result<(), Self::RouteError> {
        Err(DispatchError::Internal(fault("C4_LATCH", Some(b.id))))
    }
    fn finish(&mut self, b: &BlockMeta, bank: Self::Bank)
    -> Result<Self::Output, Self::RouteError>;
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    fn kernels(&self) -> usize;
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    fn completed(&self) -> u64 {
        0
    }
}
// Single production dispatch loop. Head is pure control, no fake numeric step.
pub(super) fn drive<G: GraphView, H: Hooks<Quote = G::Quote>>(
    graph: &G,
    h: &mut H,
) -> Result<H::Output, H::RouteError> {
    let mut cursor = Cursor::new(graph).map_err(DispatchError::Internal)?;
    loop {
        let node = cursor.prepare(graph).map_err(DispatchError::Internal)?;
        let b = &node.meta;
        if b.term == Terminator::Finish {
            cursor.finish_ready(b).map_err(DispatchError::Internal)?;
        }
        let visit = cursor.visit(b);
        #[cfg(all(test, feature = "runtime-foundation-experimental"))]
        observer::emit(
            Phase::Dispatch,
            b,
            h.kernels(),
            None,
            &cursor,
            visit,
            h.completed(),
        );
        let bank = if node.region.is_some() {
            let bank = h.region(&node, visit)?;
            #[cfg(all(test, feature = "runtime-foundation-experimental"))]
            observer::emit(
                Phase::RegionComplete,
                b,
                h.kernels(),
                None,
                &cursor,
                visit,
                h.completed(),
            );
            Some(bank)
        } else {
            None
        };
        let no_bank = || DispatchError::Internal(fault("C2_CONTEXT", Some(b.id)));
        let role = match b.term {
            Terminator::Lt { left, right } => {
                if h.predicate(b, left, right, bank.ok_or_else(no_bank)?)? {
                    EdgeRole::True
                } else {
                    EdgeRole::False
                }
            }
            Terminator::Jump => {
                h.jump(b, bank.ok_or_else(no_bank)?)?;
                EdgeRole::Jump
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            Terminator::LoopHead { .. } => {
                if bank.is_some() {
                    return Err(DispatchError::Internal(fault("C4_HEAD", Some(b.id))));
                }
                cursor.loop_role(b).map_err(DispatchError::Internal)?
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            Terminator::Latch => {
                h.latch(b, bank.ok_or_else(no_bank)?, visit)?;
                EdgeRole::Latch
            }
            Terminator::Finish => {
                let out = h.finish(b, bank.ok_or_else(no_bank)?)?;
                #[cfg(all(test, feature = "runtime-foundation-experimental"))]
                observer::emit(
                    Phase::Finish,
                    b,
                    h.kernels(),
                    None,
                    &cursor,
                    visit,
                    h.completed(),
                );
                return Ok(out);
            }
        };
        let next = cursor
            .follow(graph, b, role)
            .map_err(DispatchError::Internal)?;
        #[cfg(all(test, feature = "runtime-foundation-experimental"))]
        observer::emit(
            Phase::Edge,
            b,
            h.kernels(),
            Some((role, next)),
            &cursor,
            visit,
            h.completed(),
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RepeatTransition {
    pub(super) transition: Transition,
    pub(super) requested: u64,
    pub(super) iteration: u64,
    pub(super) receipt_completed: u64,
    pub(super) cursor_completed: u64,
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
pub(super) mod observer {
    use super::*;
    use std::cell::RefCell;
    const TRACE_MAX: usize = 18;
    #[derive(Default)]
    pub(in crate::runtime_foundation::views_runtime) struct Capture {
        pub(in crate::runtime_foundation::views_runtime) events: Vec<Transition>,
        pub(in crate::runtime_foundation::views_runtime) repeat_events: Vec<RepeatTransition>,
        pub(in crate::runtime_foundation::views_runtime) fault: Option<Internal>,
    }
    thread_local! {static CAPTURE:RefCell<Option<Capture>>=const{RefCell::new(None)};}
    pub(in crate::runtime_foundation::views_runtime) fn start() {
        CAPTURE.with(|c| {
            assert!(c.borrow().is_none(), "observer already active");
            *c.borrow_mut() = Some(Capture {
                events: Vec::with_capacity(TRACE_MAX),
                repeat_events: Vec::new(),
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
        cursor: &Cursor,
        visit: Visit,
        receipt_completed: u64,
    ) {
        CAPTURE.with(|c| {
            if let Some(cap) = c.borrow_mut().as_mut() {
                let t = Transition {
                    phase,
                    block: b.id,
                    role: b.role,
                    edge: e.map(|x| x.0),
                    next: e.map(|x| x.1),
                    kernels,
                    depth: cursor.depth,
                };
                if let RouteState::Repeat(r) = &cursor.route {
                    const REPEAT_TRACE_MAX: usize = 328;
                    if cap.repeat_events.is_empty() {
                        cap.repeat_events.reserve_exact(REPEAT_TRACE_MAX);
                    }
                    assert!(
                        cap.repeat_events.len() < REPEAT_TRACE_MAX,
                        "C4 observer bound"
                    );
                    cap.repeat_events.push(RepeatTransition {
                        transition: t,
                        requested: r.requested,
                        iteration: visit.iteration,
                        receipt_completed,
                        cursor_completed: r.completed,
                    });
                } else {
                    assert!(cap.events.len() < TRACE_MAX, "C3 observer bound");
                    cap.events.push(t);
                }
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
    quotes: [Option<&'a Q>; 4],
    schedule: Schedule,
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
impl<'a, 'p, Q> C1View<'a, 'p, Q> {
    pub(super) fn new(graph: &'a super::c1::Graph<'p>, quotes: &'a [Q; 4]) -> Self {
        Self {
            graph,
            quotes: [
                Some(&quotes[0]),
                Some(&quotes[1]),
                Some(&quotes[2]),
                Some(&quotes[3]),
            ],
            schedule: Schedule::Branch,
        }
    }
    pub(super) fn repeat(
        graph: &'a super::c1::Graph<'p>,
        quotes: [&'a Q; 3],
        requested: u64,
        max: u64,
    ) -> Self {
        Self {
            graph,
            quotes: [Some(quotes[0]), None, Some(quotes[1]), Some(quotes[2])],
            schedule: Schedule::Repeat { requested, max },
        }
    }
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
impl<Q> GraphView for C1View<'_, '_, Q> {
    type Quote = Q;
    fn root_ok(&self) -> bool {
        use super::c1::Route;
        let g = self.graph;
        let (route, n) = match self.schedule {
            Schedule::Branch => (Route::Branch, 4),
            Schedule::Repeat { .. } => (Route::Repeat, 3),
        };
        g.route == route
            && g.definitions.len() == 1
            && g.definitions[0].id == 0
            && g.definitions[0].blocks.len() == 4
            && g.contexts.len() == n
            && g.occurrences.is_empty()
    }
    fn schedule(&self) -> Schedule {
        self.schedule
    }
    fn node(&self, pc: BlockId) -> ControlResult<Node<'_, Q>> {
        use super::c1::{Retention, Term};
        if pc.def != 0 || pc.step >= 4 {
            return Err(fault("C2_PC", Some(pc)));
        }
        let b = self
            .graph
            .definitions
            .first()
            .and_then(|d| d.blocks.get(pc.step))
            .ok_or(fault("C2_PC", Some(pc)))?;
        let (ordinal, retention) = match self.schedule {
            Schedule::Branch => (Some(pc.step), Retention::Retain),
            Schedule::Repeat { .. } => {
                ([Some(0), None, Some(1), Some(2)][pc.step], Retention::Drop)
            }
        };
        let region = if let Some(i) = ordinal {
            let c = self
                .graph
                .contexts
                .get(i)
                .ok_or(fault("C2_CONTEXT", Some(pc)))?;
            let quote = self.quotes[pc.step].ok_or(fault("C2_CONTEXT", Some(pc)))?;
            if c.block != pc
                || c.call_id != 0
                || c.step_index != i
                || c.retention != retention
                || !b.region.is_some_and(|p| std::ptr::eq(p, c.plan))
            {
                return Err(fault("C2_CONTEXT", Some(pc)));
            }
            Some(RegionRef {
                plan: c.plan,
                quote,
            })
        } else {
            if b.region.is_some()
                || self.quotes[pc.step].is_some()
                || self.graph.contexts.iter().any(|c| c.block == pc)
            {
                return Err(fault("C2_CONTEXT", Some(pc)));
            }
            None
        };
        let term = match &b.term {
            Term::Lt { left, right } => Terminator::Lt {
                left: *left,
                right: *right,
            },
            Term::Jump => Terminator::Jump,
            Term::Finish => Terminator::Finish,
            Term::LoopHead {
                max,
                count_span,
                max_span,
                ..
            } => Terminator::LoopHead {
                max: *max,
                count_span: *count_span,
                max_span: *max_span,
            },
            Term::Latch => Terminator::Latch,
            _ => return Err(fault("C2_OBLIGATION", Some(pc))),
        };
        if b.edges.len() > 2 {
            return Err(fault("C2_EDGE", Some(pc)));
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
            region,
        })
    }
}

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
pub(super) fn assert_cursor_guards(g: &super::c1::Graph<'_>) {
    use super::c1::{Route, Term};
    fn code<T>(r: ControlResult<T>, expected: &'static str) {
        assert!(matches!(r,Err(e) if e.code==expected));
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

#[cfg(all(test, feature = "runtime-foundation-experimental"))]
pub(super) fn assert_repeat_cursor_guards(g: &super::c1::Graph<'_>, max: u64) {
    fn code<T>(r: ControlResult<T>, expected: &'static str) {
        assert!(matches!(r,Err(e) if e.code==expected));
    }
    let q = ();
    let quotes = [&q; 3];
    code(Cursor::new(&C1View::repeat(g, quotes, 0, 65)), "C4_COUNT");
    let v = C1View::repeat(g, quotes, 0, max);
    let mut c = Cursor::new(&v).unwrap();
    let pre = c.prepare(&v).unwrap();
    assert_eq!(c.follow(&v, &pre.meta, EdgeRole::Jump).unwrap(), id(0, 1));
    let head = c.prepare(&v).unwrap();
    assert!(head.region.is_none());
    assert_eq!(c.loop_role(&head.meta).unwrap(), EdgeRole::LoopExit);
    code(c.follow(&v, &head.meta, EdgeRole::LoopBody), "C4_EDGE");
    let mut c = Cursor::new(&v).unwrap();
    c.stack[0] = Frame {
        pc: id(0, 3),
        obligation: Role::RepeatPost,
    };
    code(c.prepare(&v), "C4_OBLIGATION");
    let mut bad = g.clone();
    bad.contexts.swap(0, 1);
    let v = C1View::repeat(&bad, quotes, 0, max);
    code(Cursor::new(&v).unwrap().prepare(&v), "C2_CONTEXT");
    let mut bad = g.clone();
    let plan = bad.definitions[0].blocks[0].region;
    bad.definitions[0].blocks[1].region = plan;
    let v = C1View::repeat(&bad, quotes, 0, max);
    let mut c = Cursor::new(&v).unwrap();
    let pre = c.prepare(&v).unwrap();
    code(c.follow(&v, &pre.meta, EdgeRole::Jump), "C2_CONTEXT");
    if max > 0 {
        let v = C1View::repeat(g, quotes, 1, max);
        let mut c = Cursor::new(&v).unwrap();
        let pre = c.prepare(&v).unwrap();
        c.follow(&v, &pre.meta, EdgeRole::Jump).unwrap();
        let head = c.prepare(&v).unwrap();
        c.follow(&v, &head.meta, EdgeRole::LoopBody).unwrap();
        let body = v.node(id(0, 2)).unwrap();
        code(c.follow(&v, &body.meta, EdgeRole::Latch), "C4_EDGE");
        let body = c.prepare(&v).unwrap();
        assert_eq!(c.visit(&body.meta).completed, 0);
        code(c.prepare(&v), "C4_OBLIGATION");
    }
}
