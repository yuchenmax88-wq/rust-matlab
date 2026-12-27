//! Test-only C2 bounded structured cursor. C1 supplies the admitted graph.
//! No production route or numeric evaluation is defined here.
use super::Failure;
use super::c1::{
    self, Block, BlockId, C1Error, EdgeRole, Graph, RegionContext, Release, Retention, Role, Route,
    Term,
};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Error {
    Legacy(Failure),
    Internal(C1Error),
}
impl From<Failure> for Error {
    fn from(e: Failure) -> Self {
        Self::Legacy(e)
    }
}
impl From<C1Error> for Error {
    fn from(e: C1Error) -> Self {
        Self::Internal(e)
    }
}
pub(super) fn internal(code: &'static str, b: Option<BlockId>) -> Error {
    Error::Internal(c1::refuse(code, b))
}
pub(super) type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Dispatch,
    RegionComplete,
    Edge,
    Finish,
}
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
const TRACE_MAX: usize = 9;
#[derive(Clone, Copy)]
struct Frame {
    pc: BlockId,
    obligation: Role,
}
struct Cursor {
    stack: Vec<Frame>,
    visits: usize,
    visited: u8,
    arm: Option<Role>,
}
impl Cursor {
    fn new(graph: &Graph<'_>) -> Result<Self> {
        if graph.route != Route::Branch
            || graph.definitions.len() != 1
            || graph.definitions[0].id != 0
            || graph.definitions[0].blocks.len() != 4
            || graph.contexts.len() != 4
            || !graph.occurrences.is_empty()
        {
            return Err(internal("C2_FRAME", None));
        }
        Ok(Self {
            stack: vec![Frame {
                pc: c1::id(0, 0),
                obligation: Role::BranchPre,
            }],
            visits: 0,
            visited: 0,
            arm: None,
        })
    }
    fn prepare<'g, 'p>(
        &mut self,
        graph: &'g Graph<'p>,
    ) -> Result<(&'g Block<'p>, &'g RegionContext<'p>)> {
        if self.stack.len() != 1 || self.visits >= 3 {
            return Err(internal("C2_VISIT", self.stack.last().map(|f| f.pc)));
        }
        let Frame { pc, obligation } = self.stack[0];
        if pc.def != 0 || pc.step >= 4 || self.visited & (1u8 << pc.step) != 0 {
            return Err(internal("C2_PC", Some(pc)));
        }
        let b = graph.definitions[0]
            .blocks
            .get(pc.step)
            .ok_or(internal("C2_PC", Some(pc)))?;
        let c = graph
            .contexts
            .get(pc.step)
            .ok_or(internal("C2_CONTEXT", Some(pc)))?;
        if b.id != pc
            || b.role != obligation
            || !matches!(
                (b.role, &b.term),
                (Role::BranchPre, Term::Lt { .. })
                    | (Role::Then | Role::Else, Term::Jump)
                    | (Role::BranchPost, Term::Finish)
            )
        {
            return Err(internal("C2_OBLIGATION", Some(pc)));
        }
        if c.block != pc
            || c.call_id != 0
            || c.step_index != pc.step
            || c.retention != Retention::Retain
            || !b.region.is_some_and(|p| std::ptr::eq(p, c.plan))
        {
            return Err(internal("C2_CONTEXT", Some(pc)));
        }
        self.visits += 1;
        self.visited |= 1u8 << pc.step;
        Ok((b, c))
    }
    fn follow(&mut self, graph: &Graph<'_>, b: &Block<'_>, role: EdgeRole) -> Result<BlockId> {
        if self.stack.len() != 1 || self.stack[0].pc != b.id {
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
        let mut found = b.edges.iter().filter(|e| e.role == role);
        let e = found.next().ok_or(internal("C2_EDGE", Some(b.id)))?;
        let ordinal = usize::from(role == EdgeRole::False);
        let d = e.target;
        if found.next().is_some()
            || e.ordinal != ordinal
            || e.scope_delta != 0
            || e.release != Release::KeepScope
            || d.def != 0
            || d.step >= 4
            || self.visited & (1u8 << d.step) != 0
            || !graph.definitions[0]
                .blocks
                .get(d.step)
                .is_some_and(|n| n.id == d && n.role == need)
        {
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
    fn finish_ready(&self, b: &Block<'_>) -> Result<()> {
        let arm_mask = match self.arm {
            Some(Role::Then) => 2,
            Some(Role::Else) => 4,
            _ => 0,
        };
        if self.stack.len() != 1
            || self.stack[0].pc != b.id
            || b.role != Role::BranchPost
            || b.id != c1::id(0, 3)
            || self.visits != 3
            || arm_mask == 0
            || self.visited != (1 | arm_mask | 8)
            || !b.edges.is_empty()
        {
            return Err(internal("C2_FINISH", Some(b.id)));
        }
        Ok(())
    }
}

// Hooks expose one numeric region and the old route's lifecycle operations.
pub(super) trait Hooks {
    type Bank;
    type Output;
    fn kernels(&self) -> usize;
    fn region(&mut self, b: &Block<'_>, c: &RegionContext<'_>) -> Result<Self::Bank>;
    fn predicate(
        &mut self,
        b: &Block<'_>,
        left: usize,
        right: usize,
        bank: Self::Bank,
    ) -> Result<bool>;
    fn jump(&mut self, b: &Block<'_>, bank: Self::Bank) -> Result<()>;
    fn finish(&mut self, b: &Block<'_>, bank: Self::Bank) -> Result<Self::Output>;
}
fn event(
    phase: Phase,
    b: &Block<'_>,
    k: usize,
    edge: Option<(EdgeRole, BlockId)>,
    depth: usize,
) -> Transition {
    Transition {
        phase,
        block: b.id,
        role: b.role,
        edge: edge.map(|x| x.0),
        next: edge.map(|x| x.1),
        kernels: k,
        depth,
    }
}
// Already-admitted C1 graph (no externally supplied interchange/graph input).
// Trace capacity is acquired before numeric work and then bounded by 3 visits.
pub(super) fn drive<H: Hooks>(
    graph: &Graph<'_>,
    h: &mut H,
    trace: &mut Vec<Transition>,
) -> Result<H::Output> {
    if !trace.is_empty() || trace.try_reserve_exact(TRACE_MAX).is_err() {
        return Err(internal("C2_TRACE", None));
    }
    let mut cursor = Cursor::new(graph)?;
    loop {
        let (b, c) = cursor.prepare(graph)?;
        if matches!(b.term, Term::Finish) {
            cursor.finish_ready(b)?;
        }
        let depth = cursor.stack.len();
        trace.push(event(Phase::Dispatch, b, h.kernels(), None, depth));
        let bank = h.region(b, c)?;
        trace.push(event(Phase::RegionComplete, b, h.kernels(), None, depth));
        let role = match &b.term {
            Term::Lt { left, right } => {
                if h.predicate(b, *left, *right, bank)? {
                    EdgeRole::True
                } else {
                    EdgeRole::False
                }
            }
            Term::Jump => {
                h.jump(b, bank)?;
                EdgeRole::Jump
            }
            Term::Finish => {
                let out = h.finish(b, bank)?;
                trace.push(event(Phase::Finish, b, h.kernels(), None, depth));
                return Ok(out);
            }
            _ => return Err(internal("C2_TERMINATOR", Some(b.id))),
        };
        let next = cursor.follow(graph, b, role)?;
        trace.push(event(
            Phase::Edge,
            b,
            h.kernels(),
            Some((role, next)),
            depth,
        ));
    }
}

pub(super) fn assert_cursor_guards(g: &Graph<'_>) {
    fn code<T>(r: Result<T>, expected: &'static str) {
        assert!(matches!(r, Err(Error::Internal(e)) if e.code == expected));
    }
    let mut bad = g.clone();
    bad.route = Route::Repeat;
    code(Cursor::new(&bad), "C2_FRAME");
    let mut c = Cursor::new(g).unwrap();
    let f = c.stack[0];
    c.stack.push(f);
    code(c.prepare(g), "C2_VISIT");
    let mut c = Cursor::new(g).unwrap();
    c.stack[0].pc = c1::id(0, 9);
    code(c.prepare(g), "C2_PC");
    let mut c = Cursor::new(g).unwrap();
    c.visits = 3;
    code(c.prepare(g), "C2_VISIT");
    let mut c = Cursor::new(g).unwrap();
    c.prepare(g).unwrap();
    code(c.prepare(g), "C2_PC");
    let mut bad = g.clone();
    bad.contexts.swap(0, 1);
    code(Cursor::new(&bad).unwrap().prepare(&bad), "C2_CONTEXT");
    let mut bad = g.clone();
    bad.definitions[0].blocks[0].term = Term::Finish;
    code(Cursor::new(&bad).unwrap().prepare(&bad), "C2_OBLIGATION");
    let mut bad = g.clone();
    bad.definitions[0].blocks[0].edges[0].target = c1::id(0, 3);
    let mut c = Cursor::new(&bad).unwrap();
    let (b, _) = c.prepare(&bad).unwrap();
    code(c.follow(&bad, b, EdgeRole::True), "C2_EDGE");
    let mut c = Cursor::new(g).unwrap();
    c.stack[0] = Frame {
        pc: c1::id(0, 3),
        obligation: Role::BranchPost,
    };
    let (b, _) = c.prepare(g).unwrap();
    code(c.finish_ready(b), "C2_FINISH");
}
