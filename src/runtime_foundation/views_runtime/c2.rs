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
#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] pub(super) enum Role {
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
    #[cfg(feature = "runtime-foundation-experimental")]
    Region,
    #[cfg(feature = "runtime-foundation-experimental")]
    Call,
    #[cfg(feature = "runtime-foundation-experimental")]
    Return,
    #[cfg(feature = "runtime-foundation-experimental")]
    Finish, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] FramePredicate, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Identity, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] LoopLatch,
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
    #[cfg(feature = "runtime-foundation-experimental")]
    Enter,
    #[cfg(feature = "runtime-foundation-experimental")]
    Continue,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Release {
    KeepScope,
    #[cfg(feature = "runtime-foundation-experimental")]
    PushFrame,
    #[cfg(feature = "runtime-foundation-experimental")]
    PopFrame,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] pub(super) enum Terminator {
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
    #[cfg(feature = "runtime-foundation-experimental")]
    Call {
        callee: usize,
    },
    #[cfg(feature = "runtime-foundation-experimental")]
    Return, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] FrameLt { left: usize, right: usize }, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Identity, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] PureLatch,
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

#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn function_region_meta(at: BlockId, span: Span) -> BlockMeta {
    BlockMeta {
        id: at,
        role: Role::Region,
        span: Some(span),
        term: Terminator::Jump,
        edges: [
            Some(StepEdge {
                role: EdgeRole::Jump,
                ordinal: 0,
                target: id(at.def, at.step + 1),
                scope_delta: 0,
                release: Release::KeepScope,
                span: Some(span),
            }),
            None,
        ],
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn function_call_meta(at: BlockId, callee: usize, span: Span) -> BlockMeta {
    BlockMeta {
        id: at,
        role: Role::Call,
        span: Some(span),
        term: Terminator::Call { callee },
        edges: [
            Some(StepEdge {
                role: EdgeRole::Enter,
                ordinal: 0,
                target: id(callee, 0),
                scope_delta: 1,
                release: Release::PushFrame,
                span: Some(span),
            }),
            Some(StepEdge {
                role: EdgeRole::Continue,
                ordinal: 1,
                target: id(at.def, at.step + 1),
                scope_delta: -1,
                release: Release::PopFrame,
                span: Some(span),
            }),
        ],
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn function_terminal_meta(at: BlockId, end: Option<Span>) -> BlockMeta {
    BlockMeta {
        id: at,
        role: if end.is_some() {
            Role::Return
        } else {
            Role::Finish
        },
        span: end,
        term: if end.is_some() {
            Terminator::Return
        } else {
            Terminator::Finish
        },
        edges: [None, None],
    }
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
#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] pub(super) enum Schedule {
    Branch,
    #[cfg(feature = "runtime-foundation-experimental")]
    Repeat {
        requested: u64,
        max: u64,
    },
    #[cfg(feature = "runtime-foundation-experimental")]
    Functions {
        calls: usize,
        regions: usize,
        max_depth: usize,
        root_end: usize,
    }, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Mixed(MixedSpec),
}
// Both Plan and original quote present together, or pure control with neither.
pub(super) struct RegionRef<'a, Q> {
    pub(super) plan: &'a Plan,
    pub(super) quote: &'a Q,
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Position {
    pub(super) pc: BlockId,
    pub(super) call_id: usize,
    pub(super) depth: usize,
    pub(super) path: [usize; 2],
}
#[cfg(feature = "runtime-foundation-experimental")]
impl Position {
    pub(super) fn root(pc: BlockId) -> Self {
        Self {
            pc,
            call_id: 0,
            depth: 0,
            path: [0; 2],
        }
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FrameMeta {
    pub(super) call_id: usize,
    pub(super) depth: usize,
    pub(super) end: usize,
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CallMeta {
    pub(super) id: usize,
    pub(super) parent: usize,
    pub(super) depth: usize,
    pub(super) at: BlockId,
    pub(super) callee: usize,
    pub(super) continuation: BlockId,
    pub(super) child_end: usize,
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) struct CallRef<'a, Q> {
    pub(super) meta: CallMeta,
    pub(super) quote: &'a Q,
}
pub(super) struct Node<'a, Q> {
    pub(super) meta: BlockMeta,
    pub(super) region: Option<RegionRef<'a, Q>>,
    #[cfg(feature = "runtime-foundation-experimental")]
    pub(super) frame: Option<FrameMeta>,
    #[cfg(feature = "runtime-foundation-experimental")]
    pub(super) call: Option<CallRef<'a, Q>>,
}
impl<'a, Q> Node<'a, Q> {
    pub(super) fn new(meta: BlockMeta, region: Option<RegionRef<'a, Q>>) -> Self {
        Self {
            meta,
            region,
            #[cfg(feature = "runtime-foundation-experimental")]
            frame: None,
            #[cfg(feature = "runtime-foundation-experimental")]
            call: None,
        }
    }
}
#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] pub(super) trait GraphView {
    type Quote;
    fn root_ok(&self) -> bool;
    fn schedule(&self) -> Schedule {
        Schedule::Branch
    }
    fn node(&self, pc: BlockId) -> ControlResult<Node<'_, Self::Quote>>;
    #[cfg(feature = "runtime-foundation-experimental")]
    fn node_at(&self, p: Position) -> ControlResult<Node<'_, Self::Quote>> {
        self.node(p.pc)
    } #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn node_at_mixed(&self,p:Position,_iteration:u64,_next_id:usize)->ControlResult<Node<'_,Self::Quote>>{Err(fault("C6_ROUTE",Some(p.pc)))}
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FunctionVisit {
    pub(super) frame_call_id: usize,
    pub(super) frame_depth: usize,
    pub(super) entry_prefix: usize,
    pub(super) occurrence: Option<usize>,
    pub(super) region_ordinal: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Visit {
    #[cfg(feature = "runtime-foundation-experimental")]
    pub(super) iteration: u64,
    #[cfg(feature = "runtime-foundation-experimental")]
    pub(super) completed: u64,
    #[cfg(feature = "runtime-foundation-experimental")]
    pub(super) function: Option<FunctionVisit>,
}
#[derive(Clone, Copy)]
struct Frame {
    pc: BlockId,
    obligation: Role,
    #[cfg(feature = "runtime-foundation-experimental")]
    function: Option<FuncFrame>,
}
impl Frame {
    fn plain(pc: BlockId, obligation: Role) -> Self {
        Self {
            pc,
            obligation,
            #[cfg(feature = "runtime-foundation-experimental")]
            function: None,
        }
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameStatus {
    Ready,
    Attempted,
    RegionDone,
    Suspended,
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SavedCall {
    meta: CallMeta,
    prior: usize,
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Copy)]
struct FuncFrame {
    call_id: usize,
    path: [usize; 2],
    end: usize,
    saved: Option<SavedCall>,
    status: FrameStatus,
}
#[cfg(feature = "runtime-foundation-experimental")]
struct FunctionState {
    calls: usize,
    regions: usize,
    max_depth: usize,
    started: usize,
    completed: usize,
    regions_done: usize,
    peak: usize,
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
#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] #[cfg_attr(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"), expect(clippy::large_enum_variant, reason = "mixed cursor state is bounded inline metadata; do not add an unquoted heap allocation"))] enum RouteState {
    Branch {
        seen: u8,
        arm: Option<Role>,
    },
    #[cfg(feature = "runtime-foundation-experimental")]
    Repeat(LoopState),
    #[cfg(feature = "runtime-foundation-experimental")]
    Functions(FunctionState), #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Mixed(MixedState),
}
struct Cursor {
    stack: [Frame; 3],
    depth: usize,
    visits: usize,
    budget: usize,
    route: RouteState,
}
#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] impl Cursor {
    fn new(graph: &impl GraphView) -> ControlResult<Self> {
        if !graph.root_ok() {
            return Err(fault("C2_FRAME", None));
        }
        let schedule = graph.schedule(); #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if let Schedule::Mixed(spec)=schedule { return Self::new_mixed(spec); }
        let (obligation, budget, route) = match schedule {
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
            #[cfg(feature = "runtime-foundation-experimental")]
            Schedule::Functions {
                calls,
                regions,
                max_depth,
                root_end,
            } => {
                if calls > 64 || regions > 2 * calls + 1 || max_depth > 2 || root_end > 512 {
                    return Err(fault("C5_BUDGET", None));
                }
                (
                    Role::Finish,
                    regions + 2 * calls + 1,
                    RouteState::Functions(FunctionState {
                        calls,
                        regions,
                        max_depth,
                        started: 0,
                        completed: 0,
                        regions_done: 0,
                        peak: 0,
                    }),
                )
            }, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Schedule::Mixed(_)=>return Err(fault("C6_ROUTE",None)),
        };
        let root = Frame::plain(id(0, 0), obligation);
        #[cfg(feature = "runtime-foundation-experimental")]
        let root = if let Schedule::Functions { root_end, .. } = schedule {
            Frame {
                function: Some(FuncFrame {
                    call_id: 0,
                    path: [0; 2],
                    end: root_end,
                    saved: None,
                    status: FrameStatus::Ready,
                }),
                ..root
            }
        } else {
            root
        };
        Ok(Self {
            stack: [root; 3],
            depth: 1,
            visits: 0,
            budget,
            route,
        })
    }
    fn prepare<'a, G: GraphView>(&mut self, graph: &'a G) -> ControlResult<Node<'a, G::Quote>> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.prepare_mixed(graph); }
        #[cfg(feature = "runtime-foundation-experimental")]
        if matches!(&self.route, RouteState::Functions(_)) {
            return self.prepare_function(graph);
        }
        if self.depth != 1 || self.visits >= self.budget {
            return Err(fault("C2_VISIT", Some(self.stack[0].pc)));
        }
        let Frame { pc, obligation, .. } = self.stack[0];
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
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Functions(_) => return Err(fault("C5_ROUTE", Some(pc))), #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] RouteState::Mixed(_)=>return Err(fault("C6_ROUTE",Some(pc))),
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
                function: None,
            };
        }
        Visit::default()
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn loop_role(&self, b: &BlockMeta) -> ControlResult<EdgeRole> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.loop_role_mixed(b); }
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
    ) -> ControlResult<BlockId> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.follow_mixed(graph,b,role); }
        #[cfg(feature = "runtime-foundation-experimental")]
        if matches!(&self.route, RouteState::Functions(_)) {
            return self.follow_function(graph, b, role);
        }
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
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Functions(_) => return Err(fault("C5_ROUTE", Some(b.id))), #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] RouteState::Mixed(_)=>return Err(fault("C6_ROUTE",Some(b.id))),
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
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Functions(_) => return Err(fault("C5_ROUTE", Some(b.id))), #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] RouteState::Mixed(_)=>return Err(fault("C6_ROUTE",Some(b.id))),
        }
        self.stack[0] = Frame::plain(d, need);
        Ok(d)
    }
    fn finish_ready(&self, b: &BlockMeta) -> ControlResult<()> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.finish_mixed(b); }
        #[cfg(feature = "runtime-foundation-experimental")]
        if matches!(&self.route, RouteState::Functions(_)) {
            return self.finish_function(b);
        }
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
            #[cfg(feature = "runtime-foundation-experimental")]
            RouteState::Functions(_) => false, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] RouteState::Mixed(_)=>false,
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
    fn source_visit<Q>(&self, node: &Node<'_, Q>) -> ControlResult<Visit> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.source_mixed(node); }
        let v = self.visit(&node.meta);
        #[cfg(feature = "runtime-foundation-experimental")]
        if let RouteState::Functions(r) = &self.route {
            let i = self
                .depth
                .checked_sub(1)
                .ok_or(fault("C5_FRAME", Some(node.meta.id)))?;
            let f = self
                .stack
                .get(i)
                .and_then(|f| f.function)
                .ok_or(fault("C5_FRAME", Some(node.meta.id)))?;
            return Ok(Visit {
                function: Some(FunctionVisit {
                    frame_call_id: f.call_id,
                    frame_depth: i,
                    entry_prefix: f.saved.map_or(0, |s| s.prior),
                    occurrence: node.call.as_ref().map(|c| c.meta.id),
                    region_ordinal: r.regions_done,
                }),
                ..v
            });
        }
        Ok(v)
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn position(&self, index: usize, pc: BlockId) -> ControlResult<Position> {
        let f = self
            .stack
            .get(index)
            .and_then(|x| x.function)
            .ok_or(fault("C5_FRAME", Some(pc)))?;
        Ok(Position {
            pc,
            call_id: f.call_id,
            depth: index,
            path: f.path,
        })
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn prepare_function<'a, G: GraphView>(
        &mut self,
        graph: &'a G,
    ) -> ControlResult<Node<'a, G::Quote>> {
        let r = match &self.route {
            RouteState::Functions(r) => r,
            _ => return Err(fault("C5_ROUTE", None)),
        };
        let i = self.depth.checked_sub(1).ok_or(fault("C5_FRAME", None))?;
        if i > r.max_depth || i >= 3 || self.visits >= self.budget {
            return Err(fault("C5_VISIT", None));
        }
        let f = self.stack[i];
        let c = f.function.ok_or(fault("C5_FRAME", Some(f.pc)))?;
        if c.status != FrameStatus::Ready
            || f.pc.step > c.end
            || (i == 0) != (f.pc.def == 0)
            || (i == 0) != (c.call_id == 0)
            || (i == 0) != c.saved.is_none()
        {
            return Err(fault("C5_PC", Some(f.pc)));
        }
        let n = graph.node_at(self.position(i, f.pc)?)?;
        if n.meta.id != f.pc
            || n.frame
                != Some(FrameMeta {
                    call_id: c.call_id,
                    depth: i,
                    end: c.end,
                })
        {
            return Err(fault("C5_FRAME", Some(f.pc)));
        }
        let valid = if f.pc.step < c.end {
            matches!(
                (
                    n.meta.role,
                    n.meta.term,
                    n.region.is_some(),
                    n.call.is_some()
                ),
                (Role::Region, Terminator::Jump, true, false)
                    | (Role::Call, Terminator::Call { .. }, false, true)
            )
        } else if i == 0 {
            n.meta.role == Role::Finish
                && n.meta.term == Terminator::Finish
                && n.region.is_none()
                && n.call.is_none()
        } else {
            n.meta.role == Role::Return
                && n.meta.term == Terminator::Return
                && n.region.is_none()
                && n.call.is_some()
        };
        if !valid {
            return Err(fault("C5_OBLIGATION", Some(f.pc)));
        }
        self.stack[i]
            .function
            .as_mut()
            .ok_or(fault("C5_FRAME", Some(f.pc)))?
            .status = FrameStatus::Attempted;
        self.visits += 1;
        Ok(n)
    }
    fn region_success(&mut self, b: &BlockMeta) -> ControlResult<()> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.region_mixed(b); }
        #[cfg(feature = "runtime-foundation-experimental")]
        if let RouteState::Functions(r) = &mut self.route {
            let i = self
                .depth
                .checked_sub(1)
                .ok_or(fault("C5_FRAME", Some(b.id)))?;
            let f = self.stack.get_mut(i).ok_or(fault("C5_FRAME", Some(b.id)))?;
            let c = f.function.as_mut().ok_or(fault("C5_FRAME", Some(b.id)))?;
            if f.pc != b.id
                || b.role != Role::Region
                || c.status != FrameStatus::Attempted
                || r.regions_done >= r.regions
            {
                return Err(fault("C5_REGION", Some(b.id)));
            }
            c.status = FrameStatus::RegionDone;
            r.regions_done += 1;
        }
        #[cfg(not(feature = "runtime-foundation-experimental"))]
        let _ = b;
        Ok(())
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn follow_function(
        &mut self,
        graph: &impl GraphView,
        b: &BlockMeta,
        role: EdgeRole,
    ) -> ControlResult<BlockId> {
        let i = self
            .depth
            .checked_sub(1)
            .ok_or(fault("C5_FRAME", Some(b.id)))?;
        let f = *self.stack.get(i).ok_or(fault("C5_FRAME", Some(b.id)))?;
        let c = f.function.ok_or(fault("C5_FRAME", Some(b.id)))?;
        let span = b.span.ok_or(fault("C5_EDGE", Some(b.id)))?;
        if f.pc != b.id
            || c.status != FrameStatus::RegionDone
            || role != EdgeRole::Jump
            || b.role != Role::Region
            || f.pc.step >= c.end
            || *b != function_region_meta(f.pc, span)
        {
            return Err(fault("C5_EDGE", Some(b.id)));
        }
        let d = b.edges[0].ok_or(fault("C5_EDGE", Some(b.id)))?.target;
        let next = graph.node_at(self.position(i, d)?)?;
        if next.meta.id != d
            || next.frame
                != Some(FrameMeta {
                    call_id: c.call_id,
                    depth: i,
                    end: c.end,
                })
        {
            return Err(fault("C5_EDGE", Some(b.id)));
        }
        self.stack[i].pc = d;
        self.stack[i]
            .function
            .as_mut()
            .ok_or(fault("C5_FRAME", Some(d)))?
            .status = FrameStatus::Ready;
        Ok(d)
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn enter_ready<G: GraphView>(
        &self,
        graph: &G,
        node: &Node<'_, G::Quote>,
    ) -> ControlResult<Frame> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.enter_mixed(graph,node); }
        let b = &node.meta;
        let r = match &self.route {
            RouteState::Functions(r) => r,
            _ => return Err(fault("C5_ROUTE", Some(b.id))),
        };
        let i = self
            .depth
            .checked_sub(1)
            .ok_or(fault("C5_FRAME", Some(b.id)))?;
        if self.depth >= self.stack.len() || self.depth > r.max_depth || r.started >= r.calls {
            return Err(fault("C5_ENTER", Some(b.id)));
        }
        let f = self.stack[i];
        let c = f.function.ok_or(fault("C5_FRAME", Some(b.id)))?;
        let m = node.call.as_ref().ok_or(fault("C5_CALL", Some(b.id)))?.meta;
        let span = b.span.ok_or(fault("C5_CALL", Some(b.id)))?;
        if f.pc != b.id
            || c.status != FrameStatus::Attempted
            || m.at != b.id
            || m.parent != c.call_id
            || m.id != r.started + 1
            || m.depth != self.depth
            || m.callee == 0
            || m.child_end > 512
            || m.continuation != id(f.pc.def, f.pc.step + 1)
            || m.continuation.step > c.end
            || *b != function_call_meta(b.id, m.callee, span)
            || self.stack[..self.depth]
                .iter()
                .any(|f| f.pc.def == m.callee)
        {
            return Err(fault("C5_ENTER", Some(b.id)));
        }
        let mut path = c.path;
        path[i] = f.pc.step;
        let child_pc = b.edges[0].ok_or(fault("C5_EDGE", Some(b.id)))?.target;
        let child = graph.node_at(Position {
            pc: child_pc,
            call_id: m.id,
            depth: m.depth,
            path,
        })?;
        if child.meta.id != child_pc
            || child.frame
                != Some(FrameMeta {
                    call_id: m.id,
                    depth: m.depth,
                    end: m.child_end,
                })
        {
            return Err(fault("C5_ENTER", Some(b.id)));
        }
        let next = graph.node_at(self.position(i, m.continuation)?)?;
        if next.meta.id != m.continuation
            || next.frame
                != Some(FrameMeta {
                    call_id: c.call_id,
                    depth: i,
                    end: c.end,
                })
        {
            return Err(fault("C5_CONTINUATION", Some(b.id)));
        }
        Ok(Frame {
            pc: child_pc,
            obligation: Role::Finish,
            function: Some(FuncFrame {
                call_id: m.id,
                path,
                end: m.child_end,
                saved: Some(SavedCall { meta: m, prior: 0 }),
                status: FrameStatus::Ready,
            }),
        })
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn entered(&mut self, mut child: Frame, prior: usize) -> ControlResult<BlockId> {
        let i = self
            .depth
            .checked_sub(1)
            .ok_or(fault("C5_FRAME", Some(child.pc)))?;
        if self.depth >= self.stack.len() {
            return Err(fault("C5_ENTER", Some(child.pc)));
        }
        let parent = self.stack[i]
            .function
            .as_mut()
            .ok_or(fault("C5_FRAME", Some(child.pc)))?;
        let saved = child
            .function
            .as_mut()
            .and_then(|c| c.saved.as_mut())
            .ok_or(fault("C5_ENTER", Some(child.pc)))?;
        let r = match &mut self.route {
            RouteState::Functions(r) => r, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] RouteState::Mixed(r)=>&mut r.function,
            _ => return Err(fault("C5_ROUTE", Some(child.pc))),
        };
        if parent.status != FrameStatus::Attempted
            || saved.meta.parent != parent.call_id
            || saved.meta.id != r.started + 1
        {
            return Err(fault("C5_ENTER", Some(child.pc)));
        }
        saved.prior = prior;
        parent.status = FrameStatus::Suspended;
        self.stack[self.depth] = child;
        r.started += 1;
        r.peak = r.peak.max(self.depth);
        self.depth += 1;
        Ok(child.pc)
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn return_ready<G: GraphView>(
        &self,
        graph: &G,
        node: &Node<'_, G::Quote>,
    ) -> ControlResult<SavedCall> { #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if self.is_mixed() { return self.return_mixed(graph,node); }
        let b = &node.meta;
        let i = self
            .depth
            .checked_sub(1)
            .filter(|&i| i > 0 && i < 3)
            .ok_or(fault("C5_RETURN", Some(b.id)))?;
        let f = self.stack[i];
        let c = f.function.ok_or(fault("C5_FRAME", Some(b.id)))?;
        let saved = c.saved.ok_or(fault("C5_RETURN", Some(b.id)))?;
        let m = node
            .call
            .as_ref()
            .ok_or(fault("C5_RETURN", Some(b.id)))?
            .meta;
        let parent = self.stack[i - 1];
        let p = parent.function.ok_or(fault("C5_FRAME", Some(b.id)))?;
        if f.pc != b.id
            || c.status != FrameStatus::Attempted
            || f.pc.step != c.end
            || b.role != Role::Return
            || b.term != Terminator::Return
            || b.edges.iter().any(Option::is_some)
            || saved.meta != m
            || m.id != c.call_id
            || m.depth != i
            || m.callee != f.pc.def
            || m.parent != p.call_id
            || parent.pc != m.at
            || p.status != FrameStatus::Suspended
            || m.continuation != id(parent.pc.def, parent.pc.step + 1)
            || m.continuation.step > p.end
        {
            return Err(fault("C5_RETURN", Some(b.id)));
        }
        let next = graph.node_at(self.position(i - 1, m.continuation)?)?;
        if next.meta.id != m.continuation
            || next.frame
                != Some(FrameMeta {
                    call_id: p.call_id,
                    depth: i - 1,
                    end: p.end,
                })
        {
            return Err(fault("C5_CONTINUATION", Some(b.id)));
        }
        Ok(saved)
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn resumed(&mut self, saved: SavedCall) -> ControlResult<BlockId> {
        let i = self
            .depth
            .checked_sub(1)
            .filter(|&i| i > 0 && i < 3)
            .ok_or(fault("C5_RETURN", Some(saved.meta.at)))?;
        let child = self.stack[i]
            .function
            .ok_or(fault("C5_FRAME", Some(saved.meta.at)))?;
        let parent = &mut self.stack[i - 1];
        let p = parent
            .function
            .as_mut()
            .ok_or(fault("C5_FRAME", Some(saved.meta.at)))?;
        let r = match &mut self.route {
            RouteState::Functions(r) => r, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] RouteState::Mixed(r)=>&mut r.function,
            _ => return Err(fault("C5_ROUTE", Some(saved.meta.at))),
        };
        if child.status != FrameStatus::Attempted
            || child.saved != Some(saved)
            || parent.pc != saved.meta.at
            || p.status != FrameStatus::Suspended
            || r.completed >= r.started
        {
            return Err(fault("C5_RETURN", Some(saved.meta.at)));
        }
        p.status = FrameStatus::Ready;
        parent.pc = saved.meta.continuation;
        self.depth -= 1;
        r.completed += 1;
        Ok(parent.pc)
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn finish_function(&self, b: &BlockMeta) -> ControlResult<()> {
        let r = match &self.route {
            RouteState::Functions(r) => r,
            _ => return Err(fault("C5_ROUTE", Some(b.id))),
        };
        let f = self.stack[0];
        let c = f.function.ok_or(fault("C5_FRAME", Some(b.id)))?;
        if self.depth != 1
            || f.pc != b.id
            || f.pc.def != 0
            || f.pc.step != c.end
            || c.call_id != 0
            || c.saved.is_some()
            || c.status != FrameStatus::Attempted
            || *b != function_terminal_meta(f.pc, None)
            || self.visits != self.budget
            || r.started != r.calls
            || r.completed != r.calls
            || r.regions_done != r.regions
            || r.peak != r.max_depth
        {
            return Err(fault("C5_FINISH", Some(b.id)));
        }
        Ok(())
    }
}

#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] pub(super) trait Hooks {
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
    #[cfg(feature = "runtime-foundation-experimental")]
    fn enter(
        &mut self,
        b: &Node<'_, Self::Quote>,
        _visit: Visit,
    ) -> Result<usize, Self::RouteError> {
        Err(DispatchError::Internal(fault("C5_ENTER", Some(b.meta.id))))
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn return_call(
        &mut self,
        b: &Node<'_, Self::Quote>,
        _visit: Visit,
        _prior: usize,
    ) -> Result<(), Self::RouteError> {
        Err(DispatchError::Internal(fault("C5_RETURN", Some(b.meta.id))))
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    fn finish_control(&mut self, b: &BlockMeta) -> Result<Self::Output, Self::RouteError> {
        Err(DispatchError::Internal(fault("C5_FINISH", Some(b.id))))
    }
    #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
    fn function_progress(&self) -> FunctionProgress {
        FunctionProgress::default()
    }
    fn finish(&mut self, b: &BlockMeta, bank: Self::Bank)
    -> Result<Self::Output, Self::RouteError>;
    #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
    fn kernels(&self) -> usize;
    #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
    fn completed(&self) -> u64 {
        0
    }
#[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn frame_lt(&mut self,b:&BlockMeta,_left:usize,_right:usize,_visit:Visit)->Result<bool,Self::RouteError>{Err(DispatchError::Internal(fault("C6_CONTEXT",Some(b.id))))} #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn pure_identity(&mut self,b:&BlockMeta,_visit:Visit)->Result<(),Self::RouteError>{Err(DispatchError::Internal(fault("C6_CONTEXT",Some(b.id))))} #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn mixed_head(&mut self,b:&BlockMeta,_visit:Visit)->Result<(),Self::RouteError>{Err(DispatchError::Internal(fault("C6_CONTEXT",Some(b.id))))} #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn pure_latch(&mut self,b:&BlockMeta,_visit:Visit)->Result<(),Self::RouteError>{Err(DispatchError::Internal(fault("C6_CONTEXT",Some(b.id))))} #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn mixed_edge(&mut self,b:&BlockMeta,_role:EdgeRole,_visit:Visit)->Result<(),Self::RouteError>{Err(DispatchError::Internal(fault("C6_CONTEXT",Some(b.id))))} #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn mixed_latched(&mut self,_completed:u64)->Result<(),Self::RouteError>{Err(DispatchError::Internal(fault("C6_CONTEXT",None)))} #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] fn mixed_trace(&self,_event:MixedTransition){} }
// Single production dispatch loop. Head is pure control, no fake numeric step.
#[cfg_attr(all(test, feature = "runtime-foundation-experimental"), rustfmt::skip)] pub(super) fn drive<G: GraphView, H: Hooks<Quote = G::Quote>>(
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
        let visit = cursor
            .source_visit(&node)
            .map_err(DispatchError::Internal)?;
        #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
        emit_driver(Phase::Dispatch, b, None, &cursor, visit, h);
        let bank = if node.region.is_some() {
            let bank = h.region(&node, visit)?;
            cursor.region_success(b).map_err(DispatchError::Internal)?;
            #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
            emit_driver(Phase::RegionComplete, b, None, &cursor, visit, h);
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
            } #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Terminator::FrameLt{left,right}=>{if bank.is_some()||!cursor.is_mixed(){return Err(no_bank());}let chosen=h.frame_lt(b,left,right,visit)?;if chosen{EdgeRole::True}else{EdgeRole::False}}, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Terminator::Identity=>{if bank.is_some()||!cursor.is_mixed(){return Err(no_bank());}h.pure_identity(b,visit)?;EdgeRole::Jump}, #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] Terminator::PureLatch=>{if bank.is_some()||!cursor.is_mixed(){return Err(no_bank());}h.pure_latch(b,visit)?;EdgeRole::Latch},
            #[cfg(feature = "runtime-foundation-experimental")]
            Terminator::LoopHead { .. } => {
                if bank.is_some() {
                    return Err(DispatchError::Internal(fault("C4_HEAD", Some(b.id))));
                } #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if cursor.is_mixed() { h.mixed_head(b,visit)?; }
                cursor.loop_role(b).map_err(DispatchError::Internal)?
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            Terminator::Latch => {
                h.latch(b, bank.ok_or_else(no_bank)?, visit)?;
                EdgeRole::Latch
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            Terminator::Call { .. } => {
                if bank.is_some() {
                    return Err(DispatchError::Internal(fault("C5_CALL", Some(b.id))));
                }
                let child = cursor
                    .enter_ready(graph, &node)
                    .map_err(DispatchError::Internal)?;
                let prior = h.enter(&node, visit)?;
                let next = cursor
                    .entered(child, prior)
                    .map_err(DispatchError::Internal)?;
                #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
                emit_driver(
                    Phase::Edge,
                    b,
                    Some((EdgeRole::Enter, next)),
                    &cursor,
                    visit,
                    h,
                );
                #[cfg(not(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental")))]
                let _ = next;
                continue;
            }
            #[cfg(feature = "runtime-foundation-experimental")]
            Terminator::Return => {
                if bank.is_some() {
                    return Err(DispatchError::Internal(fault("C5_RETURN", Some(b.id))));
                }
                let saved = cursor
                    .return_ready(graph, &node)
                    .map_err(DispatchError::Internal)?;
                h.return_call(&node, visit, saved.prior)?;
                let next = cursor.resumed(saved).map_err(DispatchError::Internal)?;
                #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
                emit_driver(
                    Phase::Edge,
                    b,
                    Some((EdgeRole::Continue, next)),
                    &cursor,
                    visit,
                    h,
                );
                #[cfg(not(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental")))]
                let _ = next;
                continue;
            }
            Terminator::Finish => {
                let out = if let Some(bank) = bank {
                    h.finish(b, bank)?
                } else {
                    #[cfg(feature = "runtime-foundation-experimental")]
                    {
                        h.finish_control(b)?
                    }
                    #[cfg(not(feature = "runtime-foundation-experimental"))]
                    {
                        return Err(no_bank());
                    }
                };
                #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
                emit_driver(Phase::Finish, b, None, &cursor, visit, h);
                return Ok(out);
            }
        }; #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if cursor.is_mixed() { h.mixed_edge(b,role,visit)?; }
        let next = cursor
            .follow(graph, b, role)
            .map_err(DispatchError::Internal)?; #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))] if cursor.is_mixed() && role==EdgeRole::Latch { h.mixed_latched(cursor.mixed_completed().map_err(DispatchError::Internal)?)?; }
        #[cfg(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental"))]
        emit_driver(Phase::Edge, b, Some((role, next)), &cursor, visit, h);
        #[cfg(not(any(all(test, feature = "runtime-foundation-experimental"), feature = "runtime-mixed-host-experimental")))]
        let _ = next;
    }
}

#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Dispatch,
    RegionComplete,
    Edge,
    Finish,
}
#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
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
#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct FunctionProgress {
    pub(super) calls_started: usize,
    pub(super) calls_completed: usize,
    pub(super) regions: usize,
    pub(super) active_frames: usize,
}
#[cfg(all(test, feature = "runtime-foundation-experimental"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FunctionTransition {
    pub(super) transition: Transition,
    pub(super) frame_call_id: usize,
    pub(super) occurrence: Option<usize>,
    pub(super) frame_depth: usize,
    pub(super) entry_prefix: usize,
    pub(super) receipt_calls_started: usize,
    pub(super) receipt_calls_completed: usize,
    pub(super) receipt_regions: usize,
    pub(super) cursor_calls_started: usize,
    pub(super) cursor_calls_completed: usize,
    pub(super) cursor_regions: usize,
    pub(super) active_frames: usize,
    pub(super) cursor_frames: usize,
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
        pub(in crate::runtime_foundation::views_runtime) function_events: Vec<FunctionTransition>,
        pub(in crate::runtime_foundation::views_runtime) fault: Option<Internal>,
    }
    thread_local! {static CAPTURE:RefCell<Option<Capture>>=const{RefCell::new(None)};}
    pub(in crate::runtime_foundation::views_runtime) fn start() {
        CAPTURE.with(|c| {
            assert!(c.borrow().is_none(), "observer already active");
            *c.borrow_mut() = Some(Capture {
                events: Vec::with_capacity(TRACE_MAX),
                repeat_events: Vec::new(),
                function_events: Vec::new(),
                fault: None,
            });
        });
    }
    pub(in crate::runtime_foundation::views_runtime) fn take() -> Capture {
        CAPTURE.with(|c| c.borrow_mut().take().unwrap_or_default())
    }
    pub(super) fn emit<H: Hooks>(
        phase: Phase,
        b: &BlockMeta,
        e: Option<(EdgeRole, BlockId)>,
        cursor: &Cursor,
        visit: Visit,
        h: &H,
    ) {
        if cursor.is_mixed() {
            cursor.emit_mixed(phase, b, e, visit, h);
            return;
        }
        CAPTURE.with(|c| {
            if let Some(cap) = c.borrow_mut().as_mut() {
                let kernels = h.kernels();
                let t = Transition {
                    phase,
                    block: b.id,
                    role: b.role,
                    edge: e.map(|x| x.0),
                    next: e.map(|x| x.1),
                    kernels,
                    depth: visit.function.map_or(cursor.depth, |v| v.frame_depth + 1),
                };
                match &cursor.route {
                    RouteState::Functions(r) => {
                        const MAX: usize = 645;
                        if cap.function_events.is_empty() {
                            cap.function_events.reserve_exact(MAX);
                        }
                        assert!(cap.function_events.len() < MAX, "C5 observer bound");
                        let v = visit.function.expect("captured function source visit");
                        let p = h.function_progress();
                        cap.function_events.push(FunctionTransition {
                            transition: t,
                            frame_call_id: v.frame_call_id,
                            occurrence: v.occurrence,
                            frame_depth: v.frame_depth,
                            entry_prefix: if b.role == Role::Call {
                                kernels
                            } else {
                                v.entry_prefix
                            },
                            receipt_calls_started: p.calls_started,
                            receipt_calls_completed: p.calls_completed,
                            receipt_regions: p.regions,
                            cursor_calls_started: r.started,
                            cursor_calls_completed: r.completed,
                            cursor_regions: r.regions_done,
                            active_frames: p.active_frames,
                            cursor_frames: cursor.depth,
                        });
                    }
                    RouteState::Repeat(r) => {
                        const MAX: usize = 328;
                        if cap.repeat_events.is_empty() {
                            cap.repeat_events.reserve_exact(MAX);
                        }
                        assert!(cap.repeat_events.len() < MAX, "C4 observer bound");
                        cap.repeat_events.push(RepeatTransition {
                            transition: t,
                            requested: r.requested,
                            iteration: visit.iteration,
                            receipt_completed: h.completed(),
                            cursor_completed: r.completed,
                        });
                    }
                    RouteState::Mixed(_) => unreachable!("mixed trace handled at entry"),
                    RouteState::Branch { .. } => {
                        assert!(cap.events.len() < TRACE_MAX, "C3 observer bound");
                        cap.events.push(t);
                    }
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
            Schedule::Functions { .. } | Schedule::Mixed(_) => return false,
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
            Schedule::Functions { .. } | Schedule::Mixed(_) => {
                return Err(fault("C5_FRAME", Some(pc)));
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
        Ok(Node::new(
            BlockMeta {
                id: b.id,
                role: b.role,
                span: b.span,
                term,
                edges,
            },
            region,
        ))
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
    c.stack[0] = Frame::plain(id(0, 3), Role::BranchPost);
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
    c.stack[0] = Frame::plain(id(0, 3), Role::RepeatPost);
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

#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
mod mixed_cursor;
#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
use mixed_cursor::MixedState;
#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
pub(super) use mixed_cursor::{MixedSpec, MixedTransition, PathCount};

#[cfg(any(
    all(test, feature = "runtime-foundation-experimental"),
    feature = "runtime-mixed-host-experimental"
))]
fn emit_driver<H: Hooks>(
    phase: Phase,
    b: &BlockMeta,
    e: Option<(EdgeRole, BlockId)>,
    cursor: &Cursor,
    visit: Visit,
    h: &H,
) {
    // Mixed transition is necessary scalar origin/control metadata, even
    // with no test recorder. Nonmixed recording remains test-only.
    let is_mixed = cursor.is_mixed();
    if is_mixed {
        cursor.emit_mixed(phase, b, e, visit, h);
    }
    #[cfg(all(test, feature = "runtime-foundation-experimental"))]
    if !is_mixed {
        observer::emit(phase, b, e, cursor, visit, h);
    }
}
