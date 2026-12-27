//! Test-only mixed route of the actual shared Cursor/drive.
//! The existing c2 seam uses test-conditional rustfmt skips to preserve old
//! production panic source locations. Non-test compilation strips the attributes.
//! All new helper implementation is normally formatted.
// The graph provider is the already admitted immutable C6a graph.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::runtime_foundation::views_runtime) struct PathCount {
    pub(in crate::runtime_foundation::views_runtime) visits: usize,
    pub(in crate::runtime_foundation::views_runtime) regions: usize,
    pub(in crate::runtime_foundation::views_runtime) calls: usize,
}
impl PathCount {
    fn sum(self, b: Self) -> ControlResult<Self> {
        let add = |a: usize, b: usize| a.checked_add(b).ok_or(fault("C6_PATH", None));
        Ok(Self {
            visits: add(self.visits, b.visits)?,
            regions: add(self.regions, b.regions)?,
            calls: add(self.calls, b.calls)?,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::runtime_foundation::views_runtime) struct MixedSpec {
    pub(in crate::runtime_foundation::views_runtime) requested: u64,
    pub(in crate::runtime_foundation::views_runtime) max: u64,
    pub(in crate::runtime_foundation::views_runtime) head: BlockId,
    pub(in crate::runtime_foundation::views_runtime) latch: BlockId,
    pub(in crate::runtime_foundation::views_runtime) finish: BlockId,
    pub(in crate::runtime_foundation::views_runtime) call: BlockId,
    pub(in crate::runtime_foundation::views_runtime) child_end: usize,
    pub(in crate::runtime_foundation::views_runtime) budget: PathCount,
    // Body excludes head/latch. Outside includes root Finish.
    pub(in crate::runtime_foundation::views_runtime) true_body: PathCount,
    pub(in crate::runtime_foundation::views_runtime) false_body: PathCount,
    pub(in crate::runtime_foundation::views_runtime) outside: PathCount,
}
pub(super) struct MixedState {
    spec: MixedSpec,
    pub(super) function: FunctionState,
    completed: u64,
    heads: u64,
    pending: bool,
    exited: bool,
    choice: Option<bool>,
    trip_start: PathCount,
    body_done: PathCount,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::runtime_foundation::views_runtime) struct MixedTransition {
    pub(in crate::runtime_foundation::views_runtime) transition: Transition,
    pub(in crate::runtime_foundation::views_runtime) iteration: u64,
    pub(in crate::runtime_foundation::views_runtime) requested: u64,
    pub(in crate::runtime_foundation::views_runtime) source: FunctionVisit,
    pub(in crate::runtime_foundation::views_runtime) receipt_completed: u64,
    pub(in crate::runtime_foundation::views_runtime) cursor_completed: u64,
    pub(in crate::runtime_foundation::views_runtime) receipt: FunctionProgress,
    pub(in crate::runtime_foundation::views_runtime) cursor_calls_started: usize,
    pub(in crate::runtime_foundation::views_runtime) cursor_calls_completed: usize,
    pub(in crate::runtime_foundation::views_runtime) cursor_regions: usize,
    pub(in crate::runtime_foundation::views_runtime) cursor_frames: usize,
}
fn ck(ok: bool, code: &'static str, b: BlockId) -> ControlResult<()> {
    if ok {
        Ok(())
    } else {
        Err(fault(code, Some(b)))
    }
}
fn edge(
    b: &BlockMeta,
    role: EdgeRole,
    ordinal: usize,
    delta: i8,
    release: Release,
) -> ControlResult<StepEdge> {
    let mut found = b.edges.iter().flatten().filter(|e| e.role == role);
    let e = *found.next().ok_or(fault("C6_EDGE", Some(b.id)))?;
    ck(
        found.next().is_none()
            && e.ordinal == ordinal
            && e.scope_delta == delta
            && e.release == release,
        "C6_EDGE",
        b.id,
    )?;
    Ok(e)
}
impl Cursor {
    pub(super) fn is_mixed(&self) -> bool {
        matches!(self.route, RouteState::Mixed(_))
    }
    fn mixed(&self) -> ControlResult<&MixedState> {
        match &self.route {
            RouteState::Mixed(r) => Ok(r),
            _ => Err(fault("C6_ROUTE", None)),
        }
    }
    fn mixed_mut(&mut self) -> ControlResult<&mut MixedState> {
        match &mut self.route {
            RouteState::Mixed(r) => Ok(r),
            _ => Err(fault("C6_ROUTE", None)),
        }
    }
    pub(super) fn new_mixed(s: MixedSpec) -> ControlResult<Self> {
        let entry = id(0, 0);
        ck(
            s.requested <= s.max
                && s.max <= 64
                && s.head.def == 0
                && s.latch.def == 0
                && s.finish.def == 0
                && s.call.def == 0
                && s.head.step < s.latch.step
                && s.latch.step < s.finish.step
                && s.call.step > s.head.step
                && s.call.step < s.latch.step
                && s.finish.step < 16
                && s.child_end < 16
                && s.budget.visits > 0
                && s.budget.visits <= 1040
                && s.budget.calls <= 64
                && s.true_body.calls <= 1
                && s.false_body.calls <= 1,
            "C6_PATH",
            entry,
        )?;
        let root = Frame {
            pc: entry,
            obligation: Role::Finish,
            function: Some(FuncFrame {
                call_id: 0,
                path: [0; 2],
                end: s.finish.step,
                saved: None,
                status: FrameStatus::Ready,
            }),
        };
        Ok(Self {
            stack: [root; 3],
            depth: 1,
            visits: 0,
            budget: s.budget.visits,
            route: RouteState::Mixed(MixedState {
                spec: s,
                function: FunctionState {
                    calls: s.budget.calls,
                    regions: s.budget.regions,
                    max_depth: 1,
                    started: 0,
                    completed: 0,
                    regions_done: 0,
                    peak: 0,
                },
                completed: 0,
                heads: 0,
                pending: false,
                exited: false,
                choice: None,
                trip_start: PathCount::default(),
                body_done: PathCount::default(),
            }),
        })
    }
    fn mixed_lookup<'a, G: GraphView>(
        &self,
        g: &'a G,
        p: Position,
    ) -> ControlResult<Node<'a, G::Quote>> {
        let r = self.mixed()?;
        g.node_at_mixed(
            p,
            if r.pending { r.completed + 1 } else { 0 },
            r.function.started + 1,
        )
    }
    fn current(&self) -> ControlResult<(usize, Frame, FuncFrame)> {
        let i = self
            .depth
            .checked_sub(1)
            .filter(|&i| i < 2)
            .ok_or(fault("C6_FRAME", None))?;
        let f = *self.stack.get(i).ok_or(fault("C6_FRAME", None))?;
        Ok((i, f, f.function.ok_or(fault("C6_FRAME", Some(f.pc)))?))
    }
    pub(super) fn prepare_mixed<'a, G: GraphView>(
        &mut self,
        g: &'a G,
    ) -> ControlResult<Node<'a, G::Quote>> {
        let (i, f, c) = self.current()?;
        let r = self.mixed()?;
        ck(
            self.visits < self.budget
                && c.status == FrameStatus::Ready
                && f.pc.def == i
                && f.pc.step <= c.end
                && (i == 0) == (c.call_id == 0)
                && (i == 0) == c.saved.is_none(),
            "C6_PC",
            f.pc,
        )?;
        let n = self.mixed_lookup(g, self.position(i, f.pc)?)?;
        ck(
            n.meta.id == f.pc
                && n.frame
                    == Some(FrameMeta {
                        call_id: c.call_id,
                        depth: i,
                        end: c.end,
                    }),
            "C6_FRAME",
            f.pc,
        )?;
        let valid = match (
            n.meta.role,
            n.meta.term,
            n.region.is_some(),
            n.call.is_some(),
        ) {
            (Role::Region, Terminator::Jump, true, false) => {
                f.pc.step < c.end && (i == 0 || r.pending)
            }
            (Role::Identity, Terminator::Identity, false, false) => i == 0 && f.pc.step < c.end,
            (Role::Head, Terminator::LoopHead { max, .. }, false, false) => {
                i == 0
                    && f.pc == r.spec.head
                    && max == r.spec.max
                    && !r.pending
                    && !r.exited
                    && r.heads == r.completed
            }
            (Role::FramePredicate, Terminator::FrameLt { .. }, false, false) => {
                i == 0 && r.pending && r.choice.is_none()
            }
            (Role::Call, Terminator::Call { callee: 1 }, false, true) => {
                i == 0 && r.pending && f.pc == r.spec.call
            }
            (Role::Return, Terminator::Return, false, true) => {
                i == 1 && r.pending && f.pc.step == c.end
            }
            (Role::LoopLatch, Terminator::PureLatch, false, false) => {
                i == 0 && r.pending && f.pc == r.spec.latch && r.choice.is_some()
            }
            (Role::Finish, Terminator::Finish, false, false) => {
                i == 0 && r.exited && !r.pending && f.pc == r.spec.finish
            }
            _ => false,
        };
        ck(valid, "C6_OBLIGATION", f.pc)?;
        if n.meta.role == Role::Head {
            self.mixed_mut()?.heads += 1;
        }
        self.stack[i]
            .function
            .as_mut()
            .ok_or(fault("C6_FRAME", Some(f.pc)))?
            .status = FrameStatus::Attempted;
        self.visits += 1;
        Ok(n)
    }
    pub(super) fn source_mixed<Q>(&self, n: &Node<'_, Q>) -> ControlResult<Visit> {
        let (i, _, c) = self.current()?;
        let r = self.mixed()?;
        Ok(Visit {
            iteration: if r.pending { r.completed + 1 } else { 0 },
            completed: r.completed,
            function: Some(FunctionVisit {
                frame_call_id: c.call_id,
                frame_depth: i,
                entry_prefix: c.saved.map_or(0, |s| s.prior),
                occurrence: n.call.as_ref().map(|c| c.meta.id),
                region_ordinal: r.function.regions_done,
            }),
        })
    }
    pub(super) fn region_mixed(&mut self, b: &BlockMeta) -> ControlResult<()> {
        let (i, f, c) = self.current()?;
        let r = self.mixed()?;
        ck(
            f.pc == b.id
                && b.role == Role::Region
                && c.status == FrameStatus::Attempted
                && r.function.regions_done < r.function.regions,
            "C6_REGION",
            b.id,
        )?;
        self.stack[i]
            .function
            .as_mut()
            .ok_or(fault("C6_FRAME", Some(b.id)))?
            .status = FrameStatus::RegionDone;
        self.mixed_mut()?.function.regions_done += 1;
        Ok(())
    }
    pub(super) fn loop_role_mixed(&self, b: &BlockMeta) -> ControlResult<EdgeRole> {
        let r = self.mixed()?;
        ck(
            b.id == r.spec.head && !r.pending && !r.exited && r.heads == r.completed + 1,
            "C6_HEAD",
            b.id,
        )?;
        Ok(if r.completed < r.spec.requested {
            EdgeRole::LoopBody
        } else {
            EdgeRole::LoopExit
        })
    }
    fn counts(&self) -> ControlResult<PathCount> {
        let r = self.mixed()?;
        Ok(PathCount {
            visits: self.visits,
            regions: r.function.regions_done,
            calls: r.function.started,
        })
    }
    pub(super) fn follow_mixed(
        &mut self,
        g: &impl GraphView,
        b: &BlockMeta,
        role: EdgeRole,
    ) -> ControlResult<BlockId> {
        let (i, f, c) = self.current()?;
        let r = self.mixed()?;
        ck(f.pc == b.id, "C6_PC", b.id)?;
        let valid = match (b.term, role, c.status) {
            (Terminator::Jump, EdgeRole::Jump, FrameStatus::RegionDone) => b.role == Role::Region,
            (Terminator::Identity, EdgeRole::Jump, FrameStatus::Attempted) => {
                b.role == Role::Identity
            }
            (
                Terminator::FrameLt { .. },
                EdgeRole::True | EdgeRole::False,
                FrameStatus::Attempted,
            ) => r.pending && r.choice.is_none(),
            (
                Terminator::LoopHead { .. },
                EdgeRole::LoopBody | EdgeRole::LoopExit,
                FrameStatus::Attempted,
            ) => self.loop_role_mixed(b)? == role,
            (Terminator::PureLatch, EdgeRole::Latch, FrameStatus::Attempted) => {
                r.pending && i == 0 && r.function.started == r.function.completed
            }
            _ => false,
        };
        ck(valid, "C6_EDGE", b.id)?;
        let d = edge(
            b,
            role,
            usize::from(matches!(role, EdgeRole::False | EdgeRole::LoopExit)),
            0,
            Release::KeepScope,
        )?
        .target;
        ck(d.def == i, "C6_EDGE", b.id)?;
        let next = self.mixed_lookup(g, self.position(i, d)?)?;
        ck(
            next.meta.id == d
                && next.frame
                    == Some(FrameMeta {
                        call_id: c.call_id,
                        depth: i,
                        end: c.end,
                    }),
            "C6_EDGE",
            b.id,
        )?;
        let now = self.counts()?;
        let r = self.mixed_mut()?;
        match role {
            EdgeRole::LoopBody => {
                r.pending = true;
                r.choice = None;
                r.trip_start = now;
            }
            EdgeRole::LoopExit => {
                ck(r.completed == r.spec.requested, "C6_HEAD", b.id)?;
                r.exited = true;
            }
            EdgeRole::True | EdgeRole::False => r.choice = Some(role == EdgeRole::True),
            EdgeRole::Latch => {
                ck(
                    d == r.spec.head && r.completed < r.spec.requested,
                    "C6_LATCH",
                    b.id,
                )?;
                let body = if r.choice.ok_or(fault("C6_PATH", Some(b.id)))? {
                    r.spec.true_body
                } else {
                    r.spec.false_body
                };
                let with_latch = body.sum(PathCount {
                    visits: 1,
                    ..PathCount::default()
                })?;
                ck(r.trip_start.sum(with_latch)? == now, "C6_PATH", b.id)?;
                r.body_done = r.body_done.sum(body)?;
                r.completed += 1;
                r.pending = false;
                r.choice = None;
            }
            EdgeRole::Jump => {}
            _ => return Err(fault("C6_EDGE", Some(b.id))),
        }
        self.stack[i].pc = d;
        self.stack[i]
            .function
            .as_mut()
            .ok_or(fault("C6_FRAME", Some(d)))?
            .status = FrameStatus::Ready;
        Ok(d)
    }
    pub(super) fn enter_mixed<G: GraphView>(
        &self,
        g: &G,
        n: &Node<'_, G::Quote>,
    ) -> ControlResult<Frame> {
        let (i, f, c) = self.current()?;
        let r = self.mixed()?;
        let b = &n.meta;
        let m = n.call.as_ref().ok_or(fault("C6_CALL", Some(b.id)))?.meta;
        let child = edge(b, EdgeRole::Enter, 0, 1, Release::PushFrame)?.target;
        let continuation = edge(b, EdgeRole::Continue, 1, -1, Release::PopFrame)?.target;
        ck(
            i == 0
                && r.pending
                && f.pc == b.id
                && b.id == r.spec.call
                && c.status == FrameStatus::Attempted
                && m.at == b.id
                && m.id == r.function.started + 1
                && r.function.started < r.function.calls
                && m.parent == 0
                && m.depth == 1
                && m.callee == 1
                && m.child_end == r.spec.child_end
                && child == id(1, 0)
                && m.continuation == continuation
                && continuation.def == 0
                && continuation.step <= c.end
                && b.term == (Terminator::Call { callee: 1 }),
            "C6_ENTER",
            b.id,
        )?;
        let path = [b.id.step, 0];
        let ch = self.mixed_lookup(
            g,
            Position {
                pc: child,
                call_id: m.id,
                depth: 1,
                path,
            },
        )?;
        let next = self.mixed_lookup(g, self.position(0, continuation)?)?;
        ck(
            ch.meta.id == child
                && ch.frame
                    == Some(FrameMeta {
                        call_id: m.id,
                        depth: 1,
                        end: m.child_end,
                    })
                && next.meta.id == continuation
                && next.frame
                    == Some(FrameMeta {
                        call_id: 0,
                        depth: 0,
                        end: c.end,
                    }),
            "C6_ENTER",
            b.id,
        )?;
        Ok(Frame {
            pc: child,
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
    pub(super) fn return_mixed<G: GraphView>(
        &self,
        g: &G,
        n: &Node<'_, G::Quote>,
    ) -> ControlResult<SavedCall> {
        let (i, f, c) = self.current()?;
        let r = self.mixed()?;
        let b = &n.meta;
        let saved = c.saved.ok_or(fault("C6_RETURN", Some(b.id)))?;
        let m = n.call.as_ref().ok_or(fault("C6_RETURN", Some(b.id)))?.meta;
        let parent = self.stack[0];
        let p = parent.function.ok_or(fault("C6_FRAME", Some(b.id)))?;
        ck(
            i == 1
                && r.pending
                && f.pc == b.id
                && b.id == id(1, r.spec.child_end)
                && b.term == Terminator::Return
                && b.edges.iter().all(Option::is_none)
                && c.status == FrameStatus::Attempted
                && saved.meta == m
                && m.id == c.call_id
                && m.depth == 1
                && m.parent == 0
                && m.callee == 1
                && m.at == r.spec.call
                && parent.pc == m.at
                && p.status == FrameStatus::Suspended
                && r.function.completed < r.function.started,
            "C6_RETURN",
            b.id,
        )?;
        let next = self.mixed_lookup(g, self.position(0, m.continuation)?)?;
        ck(
            next.meta.id == m.continuation
                && next.frame
                    == Some(FrameMeta {
                        call_id: 0,
                        depth: 0,
                        end: p.end,
                    }),
            "C6_RETURN",
            b.id,
        )?;
        Ok(saved)
    }
    pub(super) fn finish_mixed(&self, b: &BlockMeta) -> ControlResult<()> {
        let (i, f, c) = self.current()?;
        let r = self.mixed()?;
        let heads_and_latches =
            usize::try_from(2 * r.completed + 1).map_err(|_| fault("C6_PATH", Some(b.id)))?;
        let expected = r.spec.outside.sum(r.body_done)?.sum(PathCount {
            visits: heads_and_latches,
            ..PathCount::default()
        })?;
        ck(
            i == 0
                && f.pc == b.id
                && b.id == r.spec.finish
                && b.term == Terminator::Finish
                && b.edges.iter().all(Option::is_none)
                && c.status == FrameStatus::Attempted
                && r.exited
                && !r.pending
                && r.completed == r.spec.requested
                && r.heads == r.completed + 1
                && r.function.started == r.function.completed
                && expected == self.counts()?,
            "C6_FINISH",
            b.id,
        )
    }
    pub(super) fn mixed_completed(&self) -> ControlResult<u64> {
        Ok(self.mixed()?.completed)
    }
    pub(super) fn emit_mixed<H: Hooks>(
        &self,
        phase: Phase,
        b: &BlockMeta,
        e: Option<(EdgeRole, BlockId)>,
        visit: Visit,
        h: &H,
    ) {
        let r = self.mixed().expect("mixed observer route");
        let mut source = visit.function.expect("mixed source visit");
        if b.role == Role::Call {
            source.entry_prefix = h.kernels();
        }
        h.mixed_trace(MixedTransition {
            transition: Transition {
                phase,
                block: b.id,
                role: b.role,
                edge: e.map(|x| x.0),
                next: e.map(|x| x.1),
                kernels: h.kernels(),
                depth: source.frame_depth + 1,
            },
            iteration: visit.iteration,
            requested: r.spec.requested,
            source,
            receipt_completed: h.completed(),
            cursor_completed: r.completed,
            receipt: h.function_progress(),
            cursor_calls_started: r.function.started,
            cursor_calls_completed: r.function.completed,
            cursor_regions: r.function.regions_done,
            cursor_frames: self.depth,
        });
    }
}
