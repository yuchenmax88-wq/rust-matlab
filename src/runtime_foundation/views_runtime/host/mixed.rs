//! Test-only C6a static typed composition and C6b/C6c private mixed execution.
use super::super::native_branch::{RepeatRegion, repeat_region, repeat_transfer_caps};
use super::*;
use std::collections::BTreeSet;
type M<T> = Result<T, Failure>;
type Caps = BTreeMap<String, u64>;
const MAX_BLOCKS: usize = 16;
const MAX_EDGES: usize = 24;
const MAX_MAPS: usize = 512;
const MAX_SLOTS: usize = 16;
const MAX_INST: usize = 128;
const MAX_BINDS: usize = 32;
fn reject(k: &'static str) -> Failure {
    err(k, ROOT)
}
fn need(ok: bool, k: &'static str) -> M<()> {
    if ok { Ok(()) } else { Err(reject(k)) }
}
fn host(e: HostError) -> Failure {
    err(
        e.code,
        Span {
            start: e.start,
            end: e.end,
        },
    )
}
fn plus(a: u64, b: u64) -> M<u64> {
    checked_add(a, b, ROOT)
}
fn times(a: u64, b: u64) -> M<u64> {
    checked_mul(a, b, ROOT)
}
fn num(n: usize) -> M<u64> {
    u64::try_from(n).map_err(|_| reject("C6_CONTROL_LIMIT"))
}
fn hsum(s: &Sig) -> M<u64> {
    s.values()
        .try_fold(0, |a, &d| plus(a, binding_cost(d).map_err(host)?))
}
fn psum(s: &Sig) -> M<u64> {
    s.values().try_fold(0, |a, &d| {
        plus(a, d.quote(Policy::default(), ROOT)?.payload_bytes)
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Range {
    first: usize,
    count: usize,
    span: Span,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Numeric(Range),
    Identity,
    If {
        left: String,
        right: String,
        yes: Vec<Piece>,
        no: Vec<Piece>,
    },
    Loop {
        count: String,
        max: u64,
        body: Vec<Piece>,
    },
    Call {
        callee: String,
        args: Vec<String>,
        target: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Definition {
    name: String,
    formals: Vec<String>,
    ret: String,
    body: Vec<Range>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Request {
    root: Vec<Piece>,
    child: Definition,
}
#[derive(Debug)]
struct RequestInfo {
    count: String,
    max: u64,
    #[cfg(test)]
    ranges: Vec<Range>,
}
fn request_info(r: &Request, raw: &str) -> M<RequestInfo> {
    need(raw.len() <= 4096 && raw.is_ascii(), "C6_SOURCE")?;
    need(
        crate::identifier(&r.child.name)
            && crate::identifier(&r.child.ret)
            && !r.child.formals.is_empty()
            && r.child.formals.len() <= MAX_SLOTS
            && r.child.formals.iter().all(|s| crate::identifier(s))
            && r.child.formals.iter().collect::<BTreeSet<_>>().len() == r.child.formals.len()
            && !r.child.body.is_empty()
            && r.child.body.len() <= MAX_BLOCKS,
        "C6_GRAPH",
    )?;
    let mut ranges = r.child.body.clone();
    let mut stack = vec![(&r.root[..], false, 0usize)];
    let (mut blocks, mut loops, mut ifs, mut calls) = (r.child.body.len() + 2, 0, 0, 0);
    let mut info = None;
    while let Some((seq, in_loop, depth)) = stack.pop() {
        need(
            !seq.is_empty() && seq.len() <= MAX_BLOCKS && depth <= 4,
            "C6_CONTROL_LIMIT",
        )?;
        for p in seq {
            blocks += 1;
            need(blocks <= MAX_BLOCKS, "C6_CONTROL_LIMIT")?;
            match p {
                Piece::Numeric(a) => ranges.push(*a),
                Piece::Identity => {}
                Piece::Loop { count, max, body } => {
                    loops += 1;
                    need(
                        loops == 1 && !in_loop && *max <= 64 && crate::identifier(count),
                        "C6_GRAPH",
                    )?;
                    blocks += 1;
                    need(blocks <= MAX_BLOCKS, "C6_CONTROL_LIMIT")?;
                    info = Some((count.clone(), *max));
                    stack.push((body, true, depth + 1));
                }
                Piece::If {
                    left,
                    right,
                    yes,
                    no,
                } => {
                    ifs += 1;
                    need(
                        ifs == 1 && in_loop && crate::identifier(left) && crate::identifier(right),
                        "C6_GRAPH",
                    )?;
                    stack.push((no, true, depth + 1));
                    stack.push((yes, true, depth + 1));
                }
                Piece::Call {
                    callee,
                    args,
                    target,
                } => {
                    calls += 1;
                    need(
                        calls == 1
                            && in_loop
                            && callee == &r.child.name
                            && args.len() == r.child.formals.len()
                            && args.iter().all(|s| crate::identifier(s))
                            && crate::identifier(target),
                        "C6_CALL",
                    )?;
                }
            }
        }
    }
    need(loops == 1 && ifs == 1 && calls == 1, "C6_GRAPH")?;
    ranges.sort_by_key(|a| a.first);
    let (mut n, mut end) = (0usize, 0usize);
    for a in &ranges {
        need(
            a.first == n
                && a.count > 0
                && a.span.start >= end
                && a.span.start < a.span.end
                && a.span.end <= raw.len(),
            "C6_SOURCE",
        )?;
        n = n.checked_add(a.count).ok_or(reject("C6_CONTROL_LIMIT"))?;
        need(n <= MAX_BINDS, "C6_CONTROL_LIMIT")?;
        end = a.span.end;
    }
    let (count, max) = info.ok_or(reject("C6_GRAPH"))?;
    Ok(RequestInfo {
        count,
        max,
        #[cfg(test)]
        ranges,
    })
}
// The existing ordinary parser consumes the full transcript ONCE. Comments
// never supply control. Recover assignment extent from original tokens.
#[rustfmt::skip] fn parse_catalog(raw: &str, #[cfg(feature="runtime-mixed-array-experimental")] array_args:bool) -> M<(Vec<Stmt>, Vec<Span>)> {
    let tokens = lex(raw)?;
    let ast = Parser {
        tokens: tokens.clone(),
        at: 0, native_infix:false, #[cfg(feature="runtime-mixed-array-experimental")] array_args,
    }
    .parse()?;
    need(ast.len() <= MAX_BINDS, "C6_CONTROL_LIMIT")?;
    let mut spans = Vec::with_capacity(ast.len());
    for s in &ast {
        let i = tokens
            .iter()
            .position(|t| t.span.start == s.expr.span.start)
            .ok_or(reject("C6_SOURCE"))?;
        need(
            i >= 2
                && matches!(&tokens[i-2].kind,Tok::Name(n) if n==&s.name)
                && tokens[i - 1].kind == Tok::Eq,
            "C6_SOURCE",
        )?;
        let end = tokens[i..]
            .iter()
            .find(|t| t.span.start >= s.expr.span.end)
            .filter(|t| t.kind == Tok::Semi)
            .map_or(s.expr.span.end, |t| t.span.end);
        spans.push(Span {
            start: tokens[i - 2].span.start,
            end,
        });
    }
    Ok((ast, spans))
}
#[cfg(test)]
#[rustfmt::skip] fn catalog(raw: &str, info: &RequestInfo) -> M<Vec<Option<Stmt>>> {
    let (ast, spans) = parse_catalog( raw, #[cfg(feature = "runtime-mixed-array-experimental")] false, )?;
    let mut covered = 0;
    for a in &info.ranges {
        let end = a
            .first
            .checked_add(a.count)
            .ok_or(reject("C6_CONTROL_LIMIT"))?;
        let group = spans.get(a.first..end).ok_or(reject("C6_SOURCE"))?;
        need(
            group.first().is_some_and(|s| s.start == a.span.start)
                && group.last().is_some_and(|s| s.end == a.span.end),
            "C6_SOURCE",
        )?;
        covered = end;
    }
    need(covered == ast.len(), "C6_SOURCE")?;
    Ok(ast.into_iter().map(Some).collect())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Id {
    def: usize,
    step: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KindOfEdge {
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
enum Side {
    Input,
    Output,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Slot {
    block: Id,
    side: Side,
    name: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct MapPair {
    from: Slot,
    to: Slot,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct EdgeRecord {
    role: KindOfEdge,
    ordinal: usize,
    to: Id,
    weight: u64,
    maps: Vec<MapPair>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Term {
    Numeric(Range),
    Identity,
    Lt {
        left: String,
        right: String,
    },
    Head {
        count: String,
        max: u64,
    },
    Latch {
        head: Id,
    },
    Call {
        args: Vec<String>,
        formals: Vec<String>,
        target: String,
        ret: String,
        child_return: Id,
    },
    Return {
        ret: String,
    },
    Finish,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Block {
    id: Id,
    term: Term,
    weight: u64,
    input: Sig,
    output: Sig,
    in_caps: Caps,
    out_caps: Caps,
    edges: Vec<EdgeRecord>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Graph {
    frames: [Vec<Block>; 2],
}
impl Graph {
    fn block(&self, id: Id) -> M<&Block> {
        self.frames
            .get(id.def)
            .and_then(|f| f.get(id.step))
            .ok_or(reject("C6_GRAPH"))
    }
    fn block_mut(&mut self, id: Id) -> M<&mut Block> {
        self.frames
            .get_mut(id.def)
            .and_then(|f| f.get_mut(id.step))
            .ok_or(reject("C6_GRAPH"))
    }
    fn iter(&self) -> impl Iterator<Item = &Block> {
        self.frames.iter().flatten()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Resolved {
    Numeric(Id),
    Identity(Id),
    If {
        at: Id,
        yes: Vec<Resolved>,
        no: Vec<Resolved>,
    },
    Loop {
        head: Id,
        latch: Id,
        body: Vec<Resolved>,
    },
    Call {
        at: Id,
        body: Vec<Resolved>,
        ret: Id,
    },
}
#[derive(Clone, Copy)]
struct Pending {
    from: Id,
    role: KindOfEdge,
    ordinal: usize,
    weight: u64,
}
struct Flow {
    entry: Id,
    exits: Vec<Pending>,
    out: Sig,
    tree: Vec<Resolved>,
}
enum Provider<'a> {
    Issue {
        stmts: Vec<Option<Stmt>>,
        plans: BTreeMap<usize, Plan>,
    },
    Replay {
        plans: &'a BTreeMap<usize, Plan>,
        seen: BTreeSet<usize>,
    },
}
// Metadata census of how many register records the admitted AST can emit.
// No parser, descriptor inference, arithmetic or IR construction is duplicated.
#[rustfmt::skip] fn expr_records(e: &Expr, names: &BTreeSet<String>, version: u32) -> M<usize> { #[cfg(feature="runtime-mixed-array-experimental")] if version==9{return super::super::super::array_static::expr_records(e,names);}
    let profile = if cfg!(feature = "runtime-mixed-csc-experimental") && version == 8 {
        "C7_PROFILE"
    } else {
        "C6_PROFILE"
    };
    let arg = |a: &Arg| match a {
        Arg::Expr(x) => expr_records(x, names, version),
        _ => Err(reject(profile)),
    };
    match &e.kind {
        ExprKind::Name(_) => Ok(0),
        ExprKind::Number(_) | ExprKind::Literal { .. } | ExprKind::Infix(..) | ExprKind::Group(..) | ExprKind::IndexedAssign{..} => Err(reject(profile)),
        ExprKind::Apply(n, args) if names.contains(n) => {
            need(matches!(args.as_slice(), [Arg::All(_), _]), profile)?;
            Ok(1)
        }
        ExprKind::Apply(n, args) => match (n.as_str(), args.as_slice()) {
            ("gemm_f64", [a, b]) => arg(a)?
                .checked_add(arg(b)?)
                .and_then(|z| z.checked_add(1))
                .ok_or(reject("C6_CONTROL_LIMIT")),
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            ("spmv", [a, b]) if version == 8 => arg(a)?
                .checked_add(arg(b)?)
                .and_then(|z| z.checked_add(1))
                .ok_or(reject("C6_CONTROL_LIMIT")),
            ("cow_set_f64", [a, _, _, _]) => {
                arg(a)?.checked_add(1).ok_or(reject("C6_CONTROL_LIMIT"))
            }
            _ => Err(reject(profile)),
        },
    }
}
#[cfg(test)]
fn prealloc_records(body: &[Stmt], input: &Sig, prior_inst: usize, prior_binds: usize) -> M<usize> {
    prealloc_records_for(body, input, prior_inst, prior_binds, 7)
}
fn prealloc_records_for(
    body: &[Stmt],
    input: &Sig,
    prior_inst: usize,
    prior_binds: usize,
    version: u32,
) -> M<usize> {
    let mut names = input.keys().cloned().collect::<BTreeSet<_>>();
    let mut inst = input.len();
    need(
        prior_binds
            .checked_add(body.len())
            .is_some_and(|n| n <= MAX_BINDS),
        "C6_CONTROL_LIMIT",
    )?;
    for s in body {
        inst = inst
            .checked_add(expr_records(&s.expr, &names, version)?)
            .ok_or(reject("C6_CONTROL_LIMIT"))?;
        names.insert(s.name.clone());
        need(
            names.len() <= MAX_SLOTS && prior_inst.checked_add(inst).is_some_and(|n| n <= MAX_INST),
            "C6_CONTROL_LIMIT",
        )?;
    }
    Ok(inst)
}
struct Builder<'a> {
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    version: u32,
    carry: Option<Sig>,
    source: &'a Arc<str>,
    digest: [u8; 32],
    request: &'a Request,
    info: &'a RequestInfo,
    provider: Provider<'a>,
    graph: Graph,
    inst: usize,
    binds: usize,
    edges: usize,
    maps: usize,
}
impl Builder<'_> {
    fn numeric_version(&self) -> u32 {
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        {
            self.version
        }
        #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
        {
            7
        }
    }
    fn emit(&mut self, def: usize, term: Term, weight: u64, input: Sig, output: Sig) -> M<Id> {
        need(
            input.len() <= MAX_SLOTS
                && output.len() <= MAX_SLOTS
                && self.graph.iter().count() < MAX_BLOCKS,
            "C6_CONTROL_LIMIT",
        )?;
        let frame = self.graph.frames.get_mut(def).ok_or(reject("C6_GRAPH"))?;
        let id = Id {
            def,
            step: frame.len(),
        };
        frame.push(Block {
            id,
            term,
            weight,
            input,
            output,
            in_caps: Caps::new(),
            out_caps: Caps::new(),
            edges: vec![],
        });
        Ok(id)
    }
    #[rustfmt::skip]    fn numeric(&mut self, def: usize, a: Range, weight: u64, input: Sig) -> M<Flow> {
        let version = self.numeric_version();
        let p = match &mut self.provider {
            Provider::Issue { stmts, plans } => {
                let end = a
                    .first
                    .checked_add(a.count)
                    .ok_or(reject("C6_CONTROL_LIMIT"))?;
                let body = stmts
                    .get_mut(a.first..end)
                    .ok_or(reject("C6_SOURCE"))?
                    .iter_mut()
                    .map(|s| s.take().ok_or(reject("C6_SOURCE")))
                    .collect::<M<Vec<_>>>()?;
                need(
                    def != 0 || body.iter().all(|s| s.name != self.info.count),
                    "C6_COUNT_WRITE",
                )?;
                let records = prealloc_records_for(&body, &input, self.inst, self.binds, version)?;
                #[cfg(feature="runtime-mixed-array-experimental")] let plan=match version{9=>control::compile_array_mixed_region(self.source,self.digest,&input,body,Limits::default())?,8=>control::compile_csc_mixed_region(self.source,self.digest,&input,body,Limits::default())?,_=>control::compile_function_region(self.source,self.digest,&input,body,Limits::default())?}; #[cfg(all(feature = "runtime-mixed-csc-experimental",not(feature="runtime-mixed-array-experimental")))]
                let plan = if version == 8 {
                    control::compile_csc_mixed_region(
                        self.source,
                        self.digest,
                        &input,
                        body,
                        Limits::default(),
                    )?
                } else {
                    control::compile_function_region(
                        self.source,
                        self.digest,
                        &input,
                        body,
                        Limits::default(),
                    )?
                };
                #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
                let plan = control::compile_function_region(
                    self.source,
                    self.digest,
                    &input,
                    body,
                    Limits::default(),
                )?;
                need(plan.inst.len() == records, "C6_CONTROL_LIMIT")?;
                need(plans.insert(a.first, plan).is_none(), "C6_SOURCE")?;
                plans.get(&a.first).ok_or(reject("C6_SOURCE"))?
            }
            Provider::Replay { plans, seen } => {
                need(seen.insert(a.first), "C6_SOURCE")?;
                let p = plans.get(&a.first).ok_or(reject("C6_GRAPH"))?;
                need(
                    Arc::ptr_eq(&p.source, self.source) && p.source_digest == self.digest,
                    "C6_SOURCE",
                )?;
                verify_signature_version(p, &control::vector(&input), Limits::default(), version)?;
                p
            }
        };
        need(
            p.binds.len() == a.count
                && p.inst.iter().all(|i| match &i.op {
                    Op::Input(_) => i.span == ROOT,
                    Op::Literal(_) => false,
                    _ => {
                        i.span.start >= a.span.start
                            && i.span.end <= a.span.end
                            && i.span.start < i.span.end
                    }
                }),
            "C6_SOURCE",
        )?;
        need(
            def != 0 || p.binds.iter().all(|(n, _)| n != &self.info.count),
            "C6_COUNT_WRITE",
        )?;
        self.inst = self
            .inst
            .checked_add(p.inst.len())
            .ok_or(reject("C6_CONTROL_LIMIT"))?;
        self.binds = self
            .binds
            .checked_add(p.binds.len())
            .ok_or(reject("C6_CONTROL_LIMIT"))?;
        need(
            self.inst <= MAX_INST && self.binds <= MAX_BINDS,
            "C6_CONTROL_LIMIT",
        )?;
        if def == 0
            && let Some(carry) = &self.carry
        {
            for (name, reg) in &p.binds {
                need(
                    carry.contains_key(name)
                        && carry.get(name) == p.inst.get(*reg).map(|i| &i.desc),
                    "C6_CARRY",
                )?;
            }
        }
        let out = control::output(p)?;
        let id = self.emit(def, Term::Numeric(a), weight, input, out.clone())?;
        Ok(Flow {
            entry: id,
            exits: vec![Pending {
                from: id,
                role: KindOfEdge::Jump,
                ordinal: 0,
                weight,
            }],
            out,
            tree: vec![Resolved::Numeric(id)],
        })
    }
    fn link(&mut self, p: Pending, to: Id) -> M<()> {
        let dst = self.graph.block(to)?.input.clone();
        let src = self.graph.block(p.from)?;
        let source = |block: Id, side: Side, name: &str| Slot {
            block,
            side,
            name: name.to_owned(),
        };
        need(
            self.edges.checked_add(1).is_some_and(|n| n <= MAX_EDGES)
                && self
                    .maps
                    .checked_add(dst.len())
                    .is_some_and(|n| n <= MAX_MAPS),
            "C6_CONTROL_LIMIT",
        )?;
        let mut mappings = Vec::with_capacity(dst.len());
        match (&src.term, p.role) {
            (Term::Call { args, formals, .. }, KindOfEdge::Enter) => {
                need(
                    to.def == 1 && args.len() == formals.len() && dst.len() == formals.len(),
                    "C6_CALL",
                )?;
                for (a, f) in args.iter().zip(formals) {
                    need(
                        src.input.get(a) == dst.get(f) && dst.contains_key(f),
                        "C6_SIGNATURE",
                    )?;
                    mappings.push(MapPair {
                        from: source(p.from, Side::Input, a),
                        to: source(to, Side::Input, f),
                    });
                }
            }
            (
                Term::Call {
                    target,
                    ret,
                    child_return,
                    ..
                },
                KindOfEdge::Continue,
            ) => {
                need(to.def == p.from.def && src.output == dst, "C6_CALL")?;
                for (name, d) in &dst {
                    let (from, desc) = if name == target {
                        (
                            source(*child_return, Side::Output, ret),
                            self.graph.block(*child_return)?.output.get(ret),
                        )
                    } else {
                        (source(p.from, Side::Input, name), src.input.get(name))
                    };
                    need(desc == Some(d), "C6_SIGNATURE")?;
                    mappings.push(MapPair {
                        from,
                        to: source(to, Side::Input, name),
                    });
                }
            }
            _ => {
                need(
                    p.role != KindOfEdge::Enter
                        && p.role != KindOfEdge::Continue
                        && src.output == dst
                        && to.def == p.from.def,
                    "C6_SIGNATURE",
                )?;
                for name in dst.keys() {
                    mappings.push(MapPair {
                        from: source(p.from, Side::Output, name),
                        to: source(to, Side::Input, name),
                    });
                }
            }
        }
        self.edges += 1;
        self.maps += mappings.len();
        need(
            self.edges <= MAX_EDGES && self.maps <= MAX_MAPS,
            "C6_CONTROL_LIMIT",
        )?;
        let edges = &mut self.graph.block_mut(p.from)?.edges;
        need(
            !edges
                .iter()
                .any(|e| e.ordinal == p.ordinal || e.role == p.role),
            "C6_GRAPH",
        )?;
        edges.push(EdgeRecord {
            role: p.role,
            ordinal: p.ordinal,
            to,
            weight: p.weight,
            maps: mappings,
        });
        edges.sort_by_key(|e| e.ordinal);
        Ok(())
    }
    fn connect(&mut self, exits: Vec<Pending>, to: Id) -> M<()> {
        for e in exits {
            self.link(e, to)?;
        }
        Ok(())
    }
    fn seq(&mut self, def: usize, seq: &[Piece], mut current: Sig, weight: u64) -> M<Flow> {
        let mut entry = None;
        let mut exits = vec![];
        let mut tree = vec![];
        for p in seq {
            let f = self.piece(def, p, current, weight)?;
            if entry.is_none() {
                entry = Some(f.entry);
            } else {
                self.connect(exits, f.entry)?;
            }
            current = f.out;
            exits = f.exits;
            tree.extend(f.tree);
        }
        Ok(Flow {
            entry: entry.ok_or(reject("C6_GRAPH"))?,
            exits,
            out: current,
            tree,
        })
    }
    fn piece(&mut self, def: usize, p: &Piece, input: Sig, weight: u64) -> M<Flow> {
        match p {
            Piece::Numeric(a) => self.numeric(def, *a, weight, input),
            Piece::Identity => {
                let id = self.emit(def, Term::Identity, weight, input.clone(), input.clone())?;
                Ok(Flow {
                    entry: id,
                    exits: vec![Pending {
                        from: id,
                        role: KindOfEdge::Jump,
                        ordinal: 0,
                        weight,
                    }],
                    out: input,
                    tree: vec![Resolved::Identity(id)],
                })
            }
            Piece::If {
                left,
                right,
                yes,
                no,
            } => {
                need(
                    [left, right]
                        .into_iter()
                        .all(|n| input.get(n).is_some_and(|&d| control::scalar_desc(d))),
                    "C6_PREDICATE",
                )?;
                let id = self.emit(
                    def,
                    Term::Lt {
                        left: left.clone(),
                        right: right.clone(),
                    },
                    weight,
                    input.clone(),
                    input.clone(),
                )?;
                let y = self.seq(def, yes, input.clone(), weight)?;
                let n = self.seq(def, no, input, weight)?;
                let out = control::joined(&y.out, &n.out, Limits::default(), ROOT)?;
                self.link(
                    Pending {
                        from: id,
                        role: KindOfEdge::True,
                        ordinal: 0,
                        weight,
                    },
                    y.entry,
                )?;
                self.link(
                    Pending {
                        from: id,
                        role: KindOfEdge::False,
                        ordinal: 1,
                        weight,
                    },
                    n.entry,
                )?;
                let mut exits = y.exits;
                exits.extend(n.exits);
                Ok(Flow {
                    entry: id,
                    exits,
                    out,
                    tree: vec![Resolved::If {
                        at: id,
                        yes: y.tree,
                        no: n.tree,
                    }],
                })
            }
            Piece::Loop { count, max, body } => {
                need(
                    def == 0
                        && count == &self.info.count
                        && *max == self.info.max
                        && input.get(count).is_some_and(|&d| control::scalar_desc(d)),
                    "C6_COUNT",
                )?;
                let head = self.emit(
                    def,
                    Term::Head {
                        count: count.clone(),
                        max: *max,
                    },
                    plus(*max, 1)?,
                    input.clone(),
                    input.clone(),
                )?;
                need(self.carry.is_none(), "C6_GRAPH")?;
                self.carry = Some(input.clone());
                let f = self.seq(def, body, input.clone(), *max)?;
                self.carry = None;
                need(f.out == input, "C6_CARRY")?;
                let latch = self.emit(
                    def,
                    Term::Latch { head },
                    *max,
                    input.clone(),
                    input.clone(),
                )?;
                self.link(
                    Pending {
                        from: head,
                        role: KindOfEdge::LoopBody,
                        ordinal: 0,
                        weight: *max,
                    },
                    f.entry,
                )?;
                self.connect(f.exits, latch)?;
                self.link(
                    Pending {
                        from: latch,
                        role: KindOfEdge::Latch,
                        ordinal: 0,
                        weight: *max,
                    },
                    head,
                )?;
                Ok(Flow {
                    entry: head,
                    exits: vec![Pending {
                        from: head,
                        role: KindOfEdge::LoopExit,
                        ordinal: 1,
                        weight: 1,
                    }],
                    out: input,
                    tree: vec![Resolved::Loop {
                        head,
                        latch,
                        body: f.tree,
                    }],
                })
            }
            Piece::Call {
                callee,
                args,
                target,
            } => {
                need(
                    def == 0
                        && callee == &self.request.child.name
                        && target != &self.info.count
                        && self.graph.frames[1].is_empty(),
                    "C6_CALL",
                )?;
                let formals = self.request.child.formals.clone();
                let ret = self.request.child.ret.clone();
                let body = self
                    .request
                    .child
                    .body
                    .iter()
                    .copied()
                    .map(Piece::Numeric)
                    .collect::<Vec<_>>();
                let mut formal = Sig::new();
                for (a, f) in args.iter().zip(&formals) {
                    formal.insert(f.clone(), *input.get(a).ok_or(reject("C6_CALL"))?);
                }
                let f = self.seq(1, &body, formal, weight)?;
                let returned = *f.out.get(&ret).ok_or(reject("C6_RETURN"))?;
                need(
                    self.carry.as_ref().and_then(|s| s.get(target)) == Some(&returned),
                    "C6_CARRY",
                )?;
                let mut out = input.clone();
                out.insert(target.clone(), returned);
                let child_return = self.emit(
                    1,
                    Term::Return { ret: ret.clone() },
                    weight,
                    f.out.clone(),
                    f.out,
                )?;
                self.connect(f.exits, child_return)?;
                let id = self.emit(
                    0,
                    Term::Call {
                        args: args.clone(),
                        formals,
                        target: target.clone(),
                        ret,
                        child_return,
                    },
                    weight,
                    input,
                    out.clone(),
                )?;
                self.link(
                    Pending {
                        from: id,
                        role: KindOfEdge::Enter,
                        ordinal: 0,
                        weight,
                    },
                    f.entry,
                )?;
                Ok(Flow {
                    entry: id,
                    exits: vec![Pending {
                        from: id,
                        role: KindOfEdge::Continue,
                        ordinal: 1,
                        weight,
                    }],
                    out,
                    tree: vec![Resolved::Call {
                        at: id,
                        body: f.tree,
                        ret: child_return,
                    }],
                })
            }
        }
    }
    fn finish(&mut self, input: Sig) -> M<(Vec<Resolved>, Id)> {
        let f = self.seq(0, &self.request.root.clone(), input, 1)?;
        need(f.entry == (Id { def: 0, step: 0 }), "C6_GRAPH")?;
        let finish = self.emit(0, Term::Finish, 1, f.out.clone(), f.out)?;
        self.connect(f.exits, finish)?;
        match &self.provider {
            Provider::Issue { stmts, .. } => need(stmts.iter().all(Option::is_none), "C6_SOURCE")?,
            Provider::Replay { plans, seen } => need(plans.len() == seen.len(), "C6_GRAPH")?,
        }
        Ok((f.tree, finish))
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Closure {
    head: Id,
    entry: Caps,
    closed: Caps,
    ranks: Vec<u64>,
    limit: u64,
    passes: u64,
}
#[rustfmt::skip] fn cap_ranks(plans: &BTreeMap<usize, Plan>, ingress: &Caps) -> M<Vec<u64>> {
    let mut ranks: BTreeSet<u64> = ingress.values().copied().collect();
    for p in plans.values() {
        for i in &p.inst {
            match &i.op { #[cfg(feature="runtime-mixed-array-experimental")] Op::ArrayTransform{transform,..} if p.version==9=>{if matches!(transform,super::super::super::array_static::ArrayTransform::Materialize){ranks.insert(times(i.desc.shape.logical(),8)?);}}
                Op::Input(_) | Op::Column(..) => {}
                #[cfg(feature = "runtime-mixed-csc-experimental")]
                Op::NativeSpmv(..) if p.version == 8 => {
                    ranks.insert(times(i.desc.shape.logical(), 8)?);
                }
                Op::CowSet(..) | Op::GemmF64 { .. } => {
                    ranks.insert(times(i.desc.shape.logical(), 8)?);
                }
                _ => return Err(reject("C6_PROFILE")),
            }
        }
    }
    need(
        !ranks.is_empty()
            && ranks.len() <= 32
            && ranks.iter().all(|&x| x > 0 && x <= CAP && x % 8 == 0),
        "C6_CONTROL_LIMIT",
    )?;
    Ok(ranks.into_iter().collect())
}
#[rustfmt::skip] fn guard_caps(sig: &Sig, caps: &Caps, ranks: &[u64], _version: u32) -> M<()> {
    need(sig.keys().eq(caps.keys()), "C6_GUARD")?;
    for (n, d) in sig {
        let c = caps[n]; #[cfg(feature="runtime-mixed-array-experimental")] if _version==9{super::super::super::array_static::array_desc(*d,Policy::default(),ROOT)?;need(c>=times(d.shape.logical(),8)?&&ranks.binary_search(&c).is_ok(),"C6_GUARD")?;continue;}
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        if _version == 8 && d.kind == Kind::CscF64 {
            need(
                c >= super::super::native_branch::csc_backing_floor(*d, ROOT)?
                    && ranks.binary_search(&c).is_ok(),
                "C6_GUARD",
            )?;
            continue;
        }
        need(
            d.kind == Kind::DenseF64
                && d.nnz == 0
                && d.shape.axes().len() == 2
                && c >= times(d.shape.logical(), 8)?
                && ranks.binary_search(&c).is_ok()
                && (c == times(d.shape.logical(), 8)? || d.shape.axes()[1] == 1),
            "C6_GUARD",
        )?;
    }
    Ok(())
}
fn join_caps(a: &Caps, b: &Caps) -> M<Caps> {
    need(a.keys().eq(b.keys()), "C6_CARRY")?;
    Ok(a.iter().map(|(n, &x)| (n.clone(), x.max(b[n]))).collect())
}
fn fits(a: &Caps, b: &Caps) -> bool {
    a.keys().eq(b.keys()) && a.iter().all(|(n, c)| *c <= b[n])
}
fn quote_fields(q: &RepeatRegion) -> (Estimate, &[u64], &Caps, u64, u64) {
    (q.estimate, &q.bounds, &q.outputs, q.work, q.generated)
}
struct CapPass<'a> {
    version: u32,
    graph: &'a mut Graph,
    plans: &'a BTreeMap<usize, Plan>,
    ranks: Vec<u64>,
    quotes: BTreeMap<Id, RepeatRegion>,
    closure: Option<Closure>,
}
impl CapPass<'_> {
    fn record(&mut self, id: Id, input: &Caps, out: &Caps, commit: bool) -> M<()> {
        let b = self.graph.block(id)?;
        guard_caps(&b.input, input, &self.ranks, self.version)?;
        guard_caps(&b.output, out, &self.ranks, self.version)?;
        if commit {
            let b = self.graph.block_mut(id)?;
            need(b.in_caps.is_empty() && b.out_caps.is_empty(), "C6_GUARD")?;
            b.in_caps = input.clone();
            b.out_caps = out.clone();
        }
        Ok(())
    }
    fn seq(&mut self, seq: &[Resolved], mut current: Caps, commit: bool) -> M<Caps> {
        for p in seq {
            current = self.piece(p, current, commit)?;
        }
        Ok(current)
    }
    fn piece(&mut self, p: &Resolved, input: Caps, commit: bool) -> M<Caps> {
        match p {
            Resolved::Numeric(id) => {
                let b = self.graph.block(*id)?;
                let Term::Numeric(a) = b.term else {
                    return Err(reject("C6_GRAPH"));
                };
                let p = self.plans.get(&a.first).ok_or(reject("C6_GRAPH"))?;
                guard_caps(&b.input, &input, &self.ranks, self.version)?;
                let out = if commit {
                    let q = repeat_region(p, &b.input, &input, Limits::default())?;
                    let out = q.outputs.clone();
                    need(self.quotes.insert(*id, q).is_none(), "C6_GUARD")?;
                    out
                } else {
                    repeat_transfer_caps(p, &input, Limits::default())?
                };
                self.record(*id, &input, &out, commit)?;
                Ok(out)
            }
            Resolved::Identity(id) => {
                self.record(*id, &input, &input, commit)?;
                Ok(input)
            }
            Resolved::If { at, yes, no } => {
                self.record(*at, &input, &input, commit)?;
                let y = self.seq(yes, input.clone(), commit)?;
                let n = self.seq(no, input, commit)?;
                join_caps(&y, &n)
            }
            Resolved::Loop { head, latch, body } => {
                need(commit && self.closure.is_none(), "C6_GRAPH")?;
                let l = num(input.len())?;
                let d = num(self.ranks.len())?;
                let limit = plus(
                    1,
                    times(l, d.checked_sub(1).ok_or(reject("C6_CONTROL_LIMIT"))?)?,
                )?;
                let mut closed = input.clone();
                let mut passes = 0;
                let mut stable = false;
                for _ in 0..limit {
                    passes = plus(passes, 1)?;
                    let out = self.seq(body, closed.clone(), false)?;
                    let next = join_caps(&closed, &out)?;
                    if next == closed {
                        stable = true;
                        break;
                    }
                    closed = next;
                }
                need(stable, "C6_CARRY")?;
                self.record(*head, &closed, &closed, true)?;
                let out = self.seq(body, closed.clone(), true)?;
                need(fits(&out, &closed), "C6_CARRY")?;
                self.record(*latch, &out, &out, true)?;
                self.closure = Some(Closure {
                    head: *head,
                    entry: input,
                    closed: closed.clone(),
                    ranks: self.ranks.clone(),
                    limit,
                    passes,
                });
                Ok(closed)
            }
            Resolved::Call { at, body, ret } => {
                let Term::Call {
                    args,
                    formals,
                    target,
                    ret: name,
                    ..
                } = self.graph.block(*at)?.term.clone()
                else {
                    return Err(reject("C6_CALL"));
                };
                let formal = args
                    .iter()
                    .zip(&formals)
                    .map(|(a, f)| Ok((f.clone(), *input.get(a).ok_or(reject("C6_CALL"))?)))
                    .collect::<M<Caps>>()?;
                let child = self.seq(body, formal, commit)?;
                self.record(*ret, &child, &child, commit)?;
                let mut out = input.clone();
                out.insert(target, *child.get(&name).ok_or(reject("C6_RETURN"))?);
                self.record(*at, &input, &out, commit)?;
                Ok(out)
            }
        }
    }
}
fn slot<'a>(g: &'a Graph, s: &Slot) -> M<(&'a Desc, u64)> {
    let b = g.block(s.block)?;
    let (sig, caps) = match s.side {
        Side::Input => (&b.input, &b.in_caps),
        Side::Output => (&b.output, &b.out_caps),
    };
    Ok((
        sig.get(&s.name).ok_or(reject("C6_GRAPH"))?,
        *caps.get(&s.name).ok_or(reject("C6_GUARD"))?,
    ))
}
fn check_edges(g: &Graph) -> M<()> {
    for b in g.iter() {
        for e in &b.edges {
            let d = g.block(e.to)?;
            let mut seen = BTreeSet::new();
            for m in &e.maps {
                let (a, ac) = slot(g, &m.from)?;
                let (z, zc) = slot(g, &m.to)?;
                need(
                    m.to.block == e.to
                        && m.to.side == Side::Input
                        && a == z
                        && ac <= zc
                        && seen.insert(&m.to.name),
                    "C6_EDGE",
                )?;
            }
            need(
                seen.len() == d.input.len() && d.input.keys().all(|n| seen.contains(n)),
                "C6_EDGE",
            )?;
        }
    }
    Ok(())
}
struct Static {
    graph: Graph,
    tree: Vec<Resolved>,
    finish: Id,
    closure: Closure,
    quotes: BTreeMap<Id, RepeatRegion>,
}
impl Static {
    fn equivalent(&self, other: &Self) -> bool {
        self.graph == other.graph
            && self.tree == other.tree
            && self.finish == other.finish
            && self.closure == other.closure
            && self.quotes.len() == other.quotes.len()
            && self.quotes.iter().all(|(id, q)| {
                other
                    .quotes
                    .get(id)
                    .is_some_and(|o| quote_fields(q) == quote_fields(o))
            })
    }
}
fn quote_graph(
    mut graph: Graph,
    tree: Vec<Resolved>,
    finish: Id,
    plans: &BTreeMap<usize, Plan>,
    ingress: Caps,
    version: u32,
) -> M<Static> {
    need(plans.values().all(|p| p.version == version), "C6_PROFILE")?;
    let ranks = cap_ranks(plans, &ingress)?;
    let (closure, quotes) = {
        let mut pass = CapPass {
            version,
            graph: &mut graph,
            plans,
            ranks,
            quotes: BTreeMap::new(),
            closure: None,
        };
        let out = pass.seq(&tree, ingress, true)?;
        pass.record(finish, &out, &out, true)?;
        need(pass.quotes.len() == plans.len(), "C6_GUARD")?;
        (pass.closure.ok_or(reject("C6_GRAPH"))?, pass.quotes)
    };
    check_edges(&graph)?;
    Ok(Static {
        graph,
        tree,
        finish,
        closure,
        quotes,
    })
}
#[rustfmt::skip] struct MixedPlan {
    source: Arc<str>,
    digest: [u8; 32],
    specs: Vec<InputSpec>,
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    csc_specs: Option<Vec<super::canonical_csc::MixedCscInputSpecV1>>, #[cfg(feature = "runtime-mixed-array-experimental")] array_specs: Option<Vec<super::array_value::MixedValueSpecV1>>,
    request: Request,
    plans: BTreeMap<usize, Plan>,
    stat: Static,
    seal: [u8; 32],
    witness: Option<[u8; 32]>,
}
impl fmt::Debug for MixedPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MixedPlan")
            .field("seal", &self.seal)
            .finish_non_exhaustive()
    }
}
fn mixed_guards(specs: &[InputSpec]) -> M<BTreeMap<String, Guard>> {
    need(
        !specs.is_empty() && specs.len() <= MAX_SLOTS,
        "C6_CONTROL_LIMIT",
    )?;
    let g = guards_for(specs).map_err(host)?;
    need(g.values().all(|x| x.d.kind == Kind::DenseF64), "C6_PROFILE")?;
    Ok(g)
}
#[cfg(test)]
fn fingerprint_mixed(p: &MixedPlan) -> [u8; 32] {
    let ids = p
        .plans
        .iter()
        .map(|(i, p)| (*i, p.seal))
        .collect::<Vec<_>>();
    let q = p
        .stat
        .quotes
        .iter()
        .map(|(id, q)| (*id, quote_fields(q)))
        .collect::<Vec<_>>();
    crate::content_digest::sha256(
        format!(
            "{:?}",
            (
                p.digest,
                &p.specs,
                &p.request,
                &p.stat.graph,
                &p.stat.tree,
                p.stat.finish,
                &p.stat.closure,
                ids,
                q
            )
        )
        .as_bytes(),
    )
}
#[cfg(test)]
fn compile_mixed(raw: &str, request: &Request, specs: &[InputSpec]) -> M<MixedPlan> {
    let g = mixed_guards(specs)?;
    let info = request_info(request, raw)?;
    let stmts = catalog(raw, &info)?;
    let mut p = issue_mixed_parsed(raw, request, specs, &g, &info, stmts)?;
    p.seal = fingerprint_mixed(&p);
    issue_control_witness(&mut p.witness, p.seal);
    Ok(p)
}
// One shared issuer, called only after the ordinary parser and exact region
// partition. The unsealed core has original numeric witnesses but no outer one.
#[cfg(test)]
fn issue_mixed_parsed(
    raw: &str,
    request: &Request,
    specs: &[InputSpec],
    g: &BTreeMap<String, Guard>,
    info: &RequestInfo,
    stmts: Vec<Option<Stmt>>,
) -> M<MixedPlan> {
    issue_mixed_catalog(raw, request, CatalogRef::Legacy(specs), g, info, stmts)
}
#[rustfmt::skip] fn issue_mixed_catalog(
    raw: &str,
    request: &Request,
    catalog: CatalogRef<'_>,
    g: &BTreeMap<String, Guard>,
    info: &RequestInfo,
    stmts: Vec<Option<Stmt>>,
) -> M<MixedPlan> {
    let (source, digest) = own_source(raw);
    let mut b = Builder {
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        version: catalog.version(),
        carry: None,
        source: &source,
        digest,
        request,
        info,
        provider: Provider::Issue {
            stmts,
            plans: BTreeMap::new(),
        },
        graph: Graph::default(),
        inst: 0,
        binds: 0,
        edges: 0,
        maps: 0,
    };
    let (tree, finish) = b.finish(sig(g))?;
    let Provider::Issue { plans, .. } = b.provider else {
        return Err(reject("C6_GRAPH"));
    };
    let stat = quote_graph(b.graph, tree, finish, &plans, caps(g), catalog.version())?;
    Ok(MixedPlan {
        source,
        digest,
        specs: catalog.legacy().to_vec(),
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        csc_specs: catalog.csc().map(<[_]>::to_vec), #[cfg(feature = "runtime-mixed-array-experimental")] array_specs: catalog.array().map(<[_]>::to_vec),
        request: request.clone(),
        plans,
        stat,
        seal: [0; 32],
        witness: None,
    })
}
// Whole structural/type/cold validation before binding. No source parse or
// compiler lowering/issuance on ordinary replay. The typed request describes
// control; exact independent source correspondence is a separate test gate.
fn recheck(p: &MixedPlan, g: &BTreeMap<String, Guard>) -> M<()> {
    let info = request_info(&p.request, &p.source)?;
    need(
        p.digest == crate::content_digest::sha256_direct(p.source.as_bytes()),
        "C6_SOURCE",
    )?;
    need(
        p.plans.len() <= MAX_BLOCKS
            && p.stat.graph.iter().count() <= MAX_BLOCKS
            && p.stat.quotes.len() <= MAX_BLOCKS,
        "C6_CONTROL_LIMIT",
    )?;
    let mut edge_count = 0;
    let mut maps = 0;
    for b in p.stat.graph.iter() {
        need(
            b.input.len() <= MAX_SLOTS
                && b.output.len() <= MAX_SLOTS
                && b.in_caps.len() <= MAX_SLOTS
                && b.out_caps.len() <= MAX_SLOTS
                && b.edges.len() <= 2,
            "C6_CONTROL_LIMIT",
        )?;
        edge_count += b.edges.len();
        for e in &b.edges {
            maps += e.maps.len();
            need(maps <= MAX_MAPS, "C6_CONTROL_LIMIT")?;
        }
    }
    need(edge_count <= MAX_EDGES, "C6_CONTROL_LIMIT")?;
    let mut inst = 0;
    let mut binds = 0;
    for p in p.plans.values() {
        need(p.inputs.len() <= MAX_SLOTS, "C6_CONTROL_LIMIT")?;
        inst += p.inst.len();
        binds += p.binds.len();
        need(inst <= MAX_INST && binds <= MAX_BINDS, "C6_CONTROL_LIMIT")?;
    }
    need(
        p.stat.closure.ranks.len() <= 32
            && p.stat.closure.entry.len() <= MAX_SLOTS
            && p.stat.closure.closed.len() <= MAX_SLOTS,
        "C6_CONTROL_LIMIT",
    )?;
    for q in p.stat.quotes.values() {
        need(
            q.bounds.len() <= MAX_INST && q.outputs.len() <= MAX_SLOTS,
            "C6_CONTROL_LIMIT",
        )?;
    }
    let mut todo = vec![(&p.stat.tree[..], 0usize)];
    let mut resolved = 0;
    while let Some((seq, depth)) = todo.pop() {
        need(seq.len() <= MAX_BLOCKS && depth <= 4, "C6_CONTROL_LIMIT")?;
        for item in seq {
            resolved += 1;
            need(resolved <= MAX_BLOCKS, "C6_CONTROL_LIMIT")?;
            match item {
                Resolved::If { yes, no, .. } => {
                    todo.push((yes, depth + 1));
                    todo.push((no, depth + 1));
                }
                Resolved::Loop { body, .. } | Resolved::Call { body, .. } => {
                    todo.push((body, depth + 1))
                }
                _ => {}
            }
        }
    }
    let mut b = Builder {
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        version: p.catalog().version(),
        carry: None,
        source: &p.source,
        digest: p.digest,
        request: &p.request,
        info: &info,
        provider: Provider::Replay {
            plans: &p.plans,
            seen: BTreeSet::new(),
        },
        graph: Graph::default(),
        inst: 0,
        binds: 0,
        edges: 0,
        maps: 0,
    };
    let (tree, finish) = b.finish(sig(g))?;
    let expected = quote_graph(
        b.graph,
        tree,
        finish,
        &p.plans,
        caps(g),
        p.catalog().version(),
    )?;
    need(p.stat.equivalent(&expected), "C6_GRAPH")
}
#[cfg(test)]
fn compare_trusted_mixed(
    a: &MixedPlan,
    e: &MixedPlan,
) -> crate::runtime_foundation::trusted_compare::CompareResult {
    use crate::runtime_foundation::trusted_compare::{
        Comparison, MismatchKind::*, compare_numeric_structure, require,
    };
    let route = "mixed-c6a";
    require(
        a.source.as_bytes() == e.source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(a.specs == e.specs, Specs, route, None)?;
    require(a.request == e.request, Structure, route, None)?;
    require(a.plans.keys().eq(e.plans.keys()), Structure, route, None)?;
    let mut c = Comparison::default();
    for (i, p) in &a.plans {
        compare_numeric_structure(p, &e.plans[i], Policy::default(), route, &mut c)?;
    }
    require(a.stat.equivalent(&e.stat), Guards, route, None)?;
    c.identity(route, None, Some(a.digest), Some(e.digest));
    c.identity(route, None, Some(a.seal), Some(e.seal));
    c.identity(route, None, a.witness, e.witness);
    c.finish()
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Dynamic {
    visits: u64,
    regions: u64,
    kernels: u64,
    instructions: u64,
    heads: u64,
    predicates: u64,
    calls: u64,
    latches: u64,
    depth: u64,
    probes: u64,
    transitions: u64,
}
impl Dynamic {
    fn sum(self, b: Self) -> M<Self> {
        Ok(Self {
            visits: plus(self.visits, b.visits)?,
            regions: plus(self.regions, b.regions)?,
            kernels: plus(self.kernels, b.kernels)?,
            instructions: plus(self.instructions, b.instructions)?,
            heads: plus(self.heads, b.heads)?,
            predicates: plus(self.predicates, b.predicates)?,
            calls: plus(self.calls, b.calls)?,
            latches: plus(self.latches, b.latches)?,
            depth: self.depth.max(b.depth),
            probes: plus(self.probes, b.probes)?,
            transitions: plus(self.transitions, b.transitions)?,
        })
    }
    fn either(self, b: Self) -> Self {
        Self {
            visits: self.visits.max(b.visits),
            regions: self.regions.max(b.regions),
            kernels: self.kernels.max(b.kernels),
            instructions: self.instructions.max(b.instructions),
            heads: self.heads.max(b.heads),
            predicates: self.predicates.max(b.predicates),
            calls: self.calls.max(b.calls),
            latches: self.latches.max(b.latches),
            depth: self.depth.max(b.depth),
            probes: self.probes.max(b.probes),
            transitions: self.transitions.max(b.transitions),
        }
    }
    fn scale(self, n: u64) -> M<Self> {
        Ok(Self {
            visits: times(self.visits, n)?,
            regions: times(self.regions, n)?,
            kernels: times(self.kernels, n)?,
            instructions: times(self.instructions, n)?,
            heads: times(self.heads, n)?,
            predicates: times(self.predicates, n)?,
            calls: times(self.calls, n)?,
            latches: times(self.latches, n)?,
            depth: if n == 0 { 0 } else { self.depth },
            probes: times(self.probes, n)?,
            transitions: times(self.transitions, n)?,
        })
    }
}
fn plan_at(p: &MixedPlan, id: Id) -> M<&Plan> {
    let Term::Numeric(a) = p.stat.graph.block(id)?.term else {
        return Err(reject("C6_GRAPH"));
    };
    p.plans.get(&a.first).ok_or(reject("C6_GRAPH"))
}
fn dynamic(p: &MixedPlan, tree: &[Resolved]) -> M<Dynamic> {
    let mut sum = Dynamic::default();
    for r in tree {
        let d = match r {
            Resolved::Numeric(id) => {
                let plan = plan_at(p, *id)?;
                Dynamic {
                    visits: 1,
                    regions: 1,
                    kernels: num(plan
                        .inst
                        .iter()
                        .filter(|i| !matches!(i.op, Op::Input(_)))
                        .count())?,
                    instructions: num(plan.inst.len())?,
                    probes: plus(2, times(2, num(plan.inst.len())?)?)?,
                    transitions: 3,
                    ..Dynamic::default()
                }
            }
            Resolved::Identity(_) => Dynamic {
                visits: 1,
                transitions: 2,
                ..Dynamic::default()
            },
            Resolved::If { yes, no, .. } => Dynamic {
                visits: 1,
                predicates: 1,
                probes: 2,
                transitions: 2,
                ..Dynamic::default()
            }
            .sum(dynamic(p, yes)?.either(dynamic(p, no)?))?,
            Resolved::Loop { head, body, .. } => {
                let Term::Head { max, .. } = p.stat.graph.block(*head)?.term else {
                    return Err(reject("C6_GRAPH"));
                };
                Dynamic {
                    visits: plus(1, times(2, max)?)?,
                    heads: plus(1, max)?,
                    latches: max,
                    probes: plus(1, times(2, max)?)?,
                    transitions: times(2, plus(1, times(2, max)?)?)?,
                    ..Dynamic::default()
                }
                .sum(dynamic(p, body)?.scale(max)?)?
            }
            Resolved::Call { body, .. } => Dynamic {
                visits: 2,
                calls: 1,
                depth: 1,
                probes: 4,
                transitions: 4,
                ..Dynamic::default()
            }
            .sum(dynamic(p, body)?)?,
        };
        sum = sum.sum(d)?;
    }
    Ok(sum)
}
fn choose2(n: u64) -> M<u64> {
    Ok(times(n, n.saturating_sub(1))? / 2)
}
fn ledger_units(f: u64, m: u64) -> M<u64> {
    plus(plus(times(f, m)?, choose2(m)?)?, times(2, m)?)
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Census {
    cuts: u64,
    sum_m: u64,
    max_m: u64,
    work: u64,
}
impl Census {
    fn cut(&mut self, f: u64, m: u64, w: u64) -> M<()> {
        self.cuts = plus(self.cuts, w)?;
        self.sum_m = plus(self.sum_m, times(m, w)?)?;
        self.max_m = self.max_m.max(m);
        self.work = plus(self.work, times(ledger_units(f, m)?, w)?)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct MixedQuote {
    backing: u64,
    work: u64,
    payload: u64,
    response: u64,
    ingress: u64,
    generated: u64,
    legacy_w: u64,
    legacy_p: u64,
    control_w: u64,
    numeric_visits_potential: u64,
    edge_pairs: u64,
    edge_w: u64,
    edge_p: u64,
    edge_boundary_w: u64,
    final_boundary_w: u64,
    fixed_roots: u64,
    census: Census,
    reference_w: u64,
    max_h: u64,
    alias_w: u64,
    alias_p: u64,
    observer_rows: u64,
    transition_rows: u64,
    probe_rows: u64,
    observer_w: u64,
    observer_p: u64,
    source_bytes: u64,
    sites: u64,
    inst: u64,
    binds: u64,
    blocks: u64,
    edges: u64,
    static_maps: u64,
    carried: u64,
    ranks: u64,
    closure_limit: u64,
    closure_passes: u64,
    verifier_w: u64,
    verifier_p: u64,
    dynamic: Dynamic,
}
#[cfg(test)]
fn mixed_quote(p: &MixedPlan, fixed: &Ledger) -> M<MixedQuote> {
    mixed_quote_ingress(p, fixed.bytes)
}
fn mixed_quote_ingress(p: &MixedPlan, ingress: u64) -> M<MixedQuote> {
    let g = &p.stat.graph;
    let root = g.block(Id { def: 0, step: 0 })?;
    let final_block = g.block(p.stat.finish)?;
    let calls = g
        .iter()
        .filter(|b| matches!(b.term, Term::Call { .. }))
        .collect::<Vec<_>>();
    need(calls.len() == 1, "C6_CALL")?;
    let parent = num(calls[0].input.len())?;
    let f = num(root.input.len())?;
    let mut legacy_w = hsum(&root.input)?;
    let mut legacy_payload = 0;
    let (mut generated, mut potential, mut ep, mut eh, mut edge_count, mut static_maps) =
        (0, 0, 0, 0, 0, 0);
    let mut census = Census {
        work: ledger_units(0, f)?,
        ..Census::default()
    };
    for b in g.iter() {
        for e in &b.edges {
            let m = num(e.maps.len())?;
            edge_count = plus(edge_count, 1)?;
            static_maps = plus(static_maps, m)?;
            ep = plus(ep, times(m, e.weight)?)?;
            eh = plus(eh, times(hsum(&g.block(e.to)?.input)?, e.weight)?)?;
        }
        match &b.term {
            Term::Numeric(_) => {
                let plan = plan_at(p, b.id)?;
                let q = p.stat.quotes.get(&b.id).ok_or(reject("C6_GUARD"))?;
                potential = plus(potential, b.weight)?;
                generated = plus(generated, times(q.generated, b.weight)?)?;
                legacy_w = plus(legacy_w, times(plus(q.work, hsum(&b.output)?)?, b.weight)?)?;
                legacy_payload = plus(legacy_payload, times(q.estimate.payload, b.weight)?)?;
                let ancestor = if b.id.def == 0 { 0 } else { parent };
                census.cut(
                    f,
                    plus(plus(ancestor, num(b.input.len())?)?, num(plan.inst.len())?)?,
                    b.weight,
                )?;
                census.cut(f, plus(ancestor, num(b.output.len())?)?, b.weight)?;
            }
            Term::Call {
                target,
                ret,
                child_return,
                ..
            } => {
                let child = &g.block(Id { def: 1, step: 0 })?.input;
                let d = *g
                    .block(*child_return)?
                    .output
                    .get(ret)
                    .ok_or(reject("C6_RETURN"))?;
                need(b.output.get(target) == Some(&d), "C6_RETURN")?;
                let cw = plus(
                    plus(plus(8, hsum(child)?)?, binding_cost(d).map_err(host)?)?,
                    hsum(&b.output)?,
                )?;
                let cp = plus(
                    psum(child)?,
                    d.quote(Policy::default(), ROOT)?.payload_bytes,
                )?;
                legacy_w = plus(legacy_w, times(cw, b.weight)?)?;
                legacy_payload = plus(legacy_payload, times(cp, b.weight)?)?;
                census.cut(f, plus(num(b.input.len())?, num(child.len())?)?, b.weight)?;
                census.cut(f, num(b.output.len())?, b.weight)?;
            }
            _ => {}
        }
    }
    census.cut(f, num(final_block.input.len())?, 1)?;
    let backing = plus(ingress, generated)?;
    let legacy_p = plus(backing, legacy_payload)?;
    let dyns = dynamic(p, &p.stat.tree)?.sum(Dynamic {
        visits: 1,
        probes: 4,
        transitions: 2,
        ..Dynamic::default()
    })?;
    let control_w = [
        4,
        times(4, dyns.heads)?,
        times(4, dyns.predicates)?,
        times(4, dyns.latches)?,
        dyns.visits,
    ]
    .into_iter()
    .try_fold(0, plus)?;
    let edge_w = times(4, ep)?;
    let edge_p = times(16, ep)?;
    let final_boundary_w = hsum(&final_block.input)?;
    // Sum only path-correlated costs within each observer bucket.
    let transition_rows = dyns.transitions;
    let probe_rows = dyns.probes;
    let observer_rows = plus(plus(transition_rows, probe_rows)?, 1)?;
    let observer_w = times(64, observer_rows)?;
    let observer_p = times(512, observer_rows)?;
    let max_h = plus(f, census.max_m)?;
    let alias_w = times(
        census.cuts,
        plus(times(max_h, max_h.saturating_sub(1))?, times(8, max_h)?)?,
    )?;
    let alias_p = times(census.cuts, plus(32, times(80, max_h)?)?)?;
    let reference_w = [
        times(times(2, f)?, census.cuts)?,
        times(4, census.sum_m)?,
        times(4, f)?,
    ]
    .into_iter()
    .try_fold(0, plus)?;
    let source_bytes = num(p.source.len())?;
    let sites = num(p.plans.len())?;
    let inst = p
        .plans
        .values()
        .try_fold(0, |a, x| plus(a, num(x.inst.len())?))?;
    let binds = p
        .plans
        .values()
        .try_fold(0, |a, x| plus(a, num(x.binds.len())?))?;
    let blocks = num(g.iter().count())?;
    let carried = num(p.stat.closure.closed.len())?;
    let ranks = num(p.stat.closure.ranks.len())?;
    let closure_limit = p.stat.closure.limit;
    let closure_passes = p.stat.closure.passes;
    need(
        closure_passes > 0 && closure_passes <= closure_limit,
        "C6_CONTROL_LIMIT",
    )?;
    let ia = plus(inst, binds)?;
    let be = plus(blocks, edge_count)?;
    let verifier_w = [
        times(source_bytes, plus(times(2, sites)?, 1)?)?,
        times(16, ia)?,
        times(8, be)?,
        times(4, static_maps)?,
        times(
            times(4, closure_limit)?,
            plus(plus(ia, static_maps)?, carried)?,
        )?,
    ]
    .into_iter()
    .try_fold(0, plus)?;
    let verifier_p = plus(
        times(16, plus(plus(ia, be)?, static_maps)?)?,
        times(times(16, carried)?, ranks)?,
    )?;
    let work = [
        legacy_w,
        control_w,
        edge_w,
        eh,
        final_boundary_w,
        census.work,
        observer_w,
        verifier_w,
        alias_w,
        reference_w,
    ]
    .into_iter()
    .try_fold(0, plus)?;
    let payload = [legacy_p, edge_p, observer_p, verifier_p, alias_p]
        .into_iter()
        .try_fold(0, plus)?;
    Ok(MixedQuote {
        backing,
        work,
        payload,
        response: 0,
        ingress,
        generated,
        legacy_w,
        legacy_p,
        control_w,
        numeric_visits_potential: potential,
        edge_pairs: ep,
        edge_w,
        edge_p,
        edge_boundary_w: eh,
        final_boundary_w,
        fixed_roots: f,
        census,
        reference_w,
        max_h,
        alias_w,
        alias_p,
        observer_rows,
        transition_rows,
        probe_rows,
        observer_w,
        observer_p,
        source_bytes,
        sites,
        inst,
        binds,
        blocks,
        edges: edge_count,
        static_maps,
        carried,
        ranks,
        closure_limit,
        closure_passes,
        verifier_w,
        verifier_p,
        dynamic: dyns,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ControlLimits {
    visits: u64,
    observer_rows: u64,
    alias_cuts: u64,
    live_slots: u64,
    closure_passes: u64,
}
impl Default for ControlLimits {
    fn default() -> Self {
        Self {
            visits: 1040,
            observer_rows: 32768,
            alias_cuts: 2177,
            live_slots: 176,
            closure_passes: 497,
        }
    }
}
impl ControlLimits {
    fn validate(self) -> M<()> {
        let d = Self::default();
        need(
            self.visits <= d.visits
                && self.observer_rows <= d.observer_rows
                && self.alias_cuts <= d.alias_cuts
                && self.live_slots <= d.live_slots
                && self.closure_passes <= d.closure_passes,
            "C6_CONTROL_LIMIT",
        )
    }
    fn admits(self, q: &MixedQuote) -> M<()> {
        need(
            q.dynamic.visits <= self.visits
                && q.dynamic.calls <= 64
                && q.dynamic.depth <= 1
                && q.observer_rows <= self.observer_rows
                && q.census.cuts <= self.alias_cuts
                && q.max_h <= self.live_slots
                && q.closure_limit <= self.closure_passes,
            "C6_CONTROL_LIMIT",
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StaticPhase {
    Entry,
    BeforeCount,
    AfterCount,
}
fn poll(probe: &mut impl FnMut(StaticPhase) -> bool, p: StaticPhase) -> M<()> {
    need(!probe(p), "R_CANCELLED")
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] struct Admission<'a> {
    plan: &'a MixedPlan,
    requested: u64,
    base: Session,
    fixed: Ledger,
    quote: MixedQuote,
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    csc_ingress: Option<super::super::csc_proof::CscIngress>, #[cfg(feature = "runtime-mixed-array-experimental")] array_ingress: Option<super::super::array_proof::ArrayIngress>,
}
impl fmt::Debug for Admission<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MixedStaticAdmission")
            .field("requested", &self.requested)
            .field("quote", &self.quote)
            .finish_non_exhaustive()
    }
}
#[cfg_attr(feature="runtime-mixed-array-experimental",rustfmt::skip)] fn count_and_fixed(
    base: &Session,
    count: &str,
    max: u64,
    probe: &mut impl FnMut(StaticPhase) -> bool, #[cfg(feature="runtime-mixed-array-experimental")] mut array:Option<&mut super::super::array_proof::ArrayIngress>,
) -> M<(u64, Ledger)> {
    poll(probe, StaticPhase::BeforeCount)?; #[cfg(feature="runtime-mixed-array-experimental")] let n=if let Some(a)=array.as_deref_mut(){a.count(base.bindings.get(count).ok_or(reject("C6_COUNT"))?,ROOT)?}else{control::scalar(base.bindings.get(count).ok_or(reject("C6_COUNT"))?,ROOT)?}; #[cfg(not(feature="runtime-mixed-array-experimental"))]
    let n = control::scalar(base.bindings.get(count).ok_or(reject("C6_COUNT"))?, ROOT)?;
    need(
        n.is_finite() && n >= 0.0 && n <= max as f64 && n.fract() == 0.0,
        "C6_COUNT",
    )?;
    let requested = n as u64;
    poll(probe, StaticPhase::AfterCount)?;
    let mut fixed = Ledger::default(); #[cfg(feature="runtime-mixed-array-experimental")] {fixed.array_layout=array.is_some();}
    for v in base.bindings.values() {
        fixed.add(&Handle(v.clone())).map_err(host)?;
    }
    Ok((requested, fixed))
}
#[cfg(test)]
fn admit_quote(quote: &MixedQuote, limits: JobLimits, control_limits: ControlLimits) -> M<()> {
    for (value, cap, code) in [
        (quote.backing, limits.resident_bytes, "C6_BACKING_LIMIT"),
        (quote.work, limits.work, "C6_WORK_LIMIT"),
        (quote.payload, limits.payload_bytes, "C6_PAYLOAD_LIMIT"),
        (quote.response, limits.response_bytes, "C6_RESPONSE_LIMIT"),
    ] {
        need(value <= cap, code)?;
    }
    control_limits.admits(quote)
}
#[cfg(test)]
#[rustfmt::skip] fn admit_mixed<'a>(
    p: &'a MixedPlan,
    values: &[(String, Handle)],
    limits: JobLimits,
    control_limits: ControlLimits,
    probe: &mut impl FnMut(StaticPhase) -> bool,
) -> M<Admission<'a>> {
    poll(probe, StaticPhase::Entry)?;
    limits.validate().map_err(host)?;
    control_limits.validate()?; #[cfg(feature = "runtime-mixed-array-experimental")] need(p.catalog().profile() != 3, "C7_PROFILE")?;
    let guards = mixed_guards(&p.specs)?;
    recheck(p, &guards)?;
    let base = bind_guards(
        &guards,
        values,
        None,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        None, #[cfg(feature="runtime-mixed-array-experimental")] None,
    )
    .map_err(host)?;
    let Term::Head { count, max } = &p.stat.graph.block(p.stat.closure.head)?.term else {
        return Err(reject("C6_GRAPH"));
    };
    let (requested, fixed) = count_and_fixed(&base, count, *max, probe, #[cfg(feature="runtime-mixed-array-experimental")] None)?;
    let quote = mixed_quote(p, &fixed)?;
    admit_quote(&quote, limits, control_limits)?;
    for r in p.plans.values() {
        verify_compiler_witness(r)?;
    }
    need(p.seal == fingerprint_mixed(p), "C6_IDENTITY")?;
    verify_control_witness(p.witness, p.seal)?;
    Ok(Admission {
        plan: p,
        requested,
        base,
        fixed,
        quote,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        csc_ingress: None, #[cfg(feature="runtime-mixed-array-experimental")] array_ingress:None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    const RAW: &str = concat!(
        "% B0 (root)\n",
        "Saved=X; M=B; P=Z;\n",
        "% B2 (root)\n",
        "P=gemm_f64(H,X);\n",
        "% B4 (root, true arm)\n",
        "M=A;\n",
        "% B5 (root, false arm)\n",
        "M=B;\n",
        "% B8 (root)\n",
        "Y=X;\n",
        "% F0 (child)\n",
        "R=gemm_f64(U,V);\n"
    );
    fn range(first: usize, count: usize, start: usize, end: usize) -> Range {
        Range {
            first,
            count,
            span: Span { start, end },
        }
    }
    fn request(max: u64) -> Request {
        Request {
            root: vec![
                Piece::Numeric(range(0, 3, 12, 30)),
                Piece::Loop {
                    count: "N".into(),
                    max,
                    body: vec![
                        Piece::Numeric(range(3, 1, 43, 59)),
                        Piece::If {
                            left: "P".into(),
                            right: "Z".into(),
                            yes: vec![Piece::Numeric(range(4, 1, 82, 86))],
                            no: vec![Piece::Numeric(range(5, 1, 110, 114))],
                        },
                        Piece::Call {
                            callee: "step".into(),
                            args: vec!["M".into(), "X".into()],
                            target: "X".into(),
                        },
                    ],
                },
                Piece::Numeric(range(6, 1, 127, 131)),
            ],
            child: Definition {
                name: "step".into(),
                formals: vec!["U".into(), "V".into()],
                ret: "R".into(),
                body: vec![range(7, 1, 145, 161)],
            },
        }
    }
    fn specs() -> Vec<InputSpec> {
        [
            ("A", [2, 2], 32),
            ("B", [2, 2], 32),
            ("H", [1, 2], 16),
            ("X", [2, 1], 16),
            ("Z", [1, 1], 8),
            ("N", [1, 1], 8),
        ]
        .into_iter()
        .map(|(n, s, b)| InputSpec::dense(n, s, b, false))
        .collect()
    }
    fn values(n: f64) -> Vec<(String, Handle)> {
        [
            ("A", [2, 2], vec![0.5, -0.5, 0.5, 0.5]),
            ("B", [2, 2], vec![0.0, -1.0, 0.5, 0.5]),
            ("H", [1, 2], vec![1.0, 0.0]),
            ("X", [2, 1], vec![2.0, 0.0]),
            ("Z", [1, 1], vec![0.0]),
            ("N", [1, 1], vec![n]),
        ]
        .into_iter()
        .map(|(n, s, x)| (n.to_owned(), Handle::dense(s, x).unwrap()))
        .collect()
    }
    fn compile(max: u64) -> MixedPlan {
        compile_mixed(RAW, &request(max), &specs()).unwrap()
    }
    fn quiet(p: &MixedPlan, n: f64, l: JobLimits) -> M<Admission<'_>> {
        admit_mixed(p, &values(n), l, ControlLimits::default(), &mut |_| false)
    }
    fn reset() {
        take_compiler_observations();
        take_source_ownership_count();
        take_control_issues();
        crate::runtime_foundation::views_runtime::region_execution::observer::take();
    }
    fn no_numeric() {
        assert_eq!(take_compiler_observations(), (0, 0, 0));
        assert_eq!(take_source_ownership_count(), 0);
        assert_eq!(take_control_issues(), 0);
        assert_eq!(
            crate::runtime_foundation::views_runtime::region_execution::observer::take(),
            Default::default()
        );
    }
    #[test]
    fn runtime_a03e0c_c6a_issued_static_regions_and_graph() {
        reset();
        assert_eq!(RAW.len(), 162);
        assert_eq!(
            hex(crate::content_digest::sha256_direct(RAW.as_bytes())),
            "b14b188efa8c4379c1556e5ae6a94b4c4197a39a407a38421b828c087ba11aab"
        );
        let p = compile(6);
        assert_eq!(take_compiler_observations(), (6, 12, 0));
        assert_eq!(take_source_ownership_count(), 1);
        assert_eq!(take_control_issues(), 1);
        let weak = Arc::downgrade(&p.source);
        let expected = [
            (
                0,
                "483fbf446f853620af3d7a03840d532b546145c3522b4f91d7b7eeb6adeb23a8",
                Id { def: 0, step: 0 },
                312,
                0,
                0,
            ),
            (
                3,
                "1b9a4fde72f64e421a62674a2c88a753432db3aa09ae3f7effdcf4c66b9c5aca",
                Id { def: 0, step: 2 },
                360,
                12,
                8,
            ),
            (
                4,
                "34a99ccc28d725750e0cbd272865aa838688ceb6b3f25b4b673987ceaddeeac7",
                Id { def: 0, step: 4 },
                360,
                0,
                0,
            ),
            (
                5,
                "753755054fbbc030390cd4d76f62818a8388f763a4e151f25d4aedcfac5f8f49",
                Id { def: 0, step: 5 },
                360,
                0,
                0,
            ),
            (
                6,
                "c628aeb15e4ef59428b1f155e2884558cd9a4223a4ec8d51d6e3f3c683eda3e3",
                Id { def: 0, step: 8 },
                344,
                0,
                0,
            ),
            (
                7,
                "4447fe113e8b766f1feac5ef2e79a279cbfaca9d5093f0b67ff35b2eeb7b1b2d",
                Id { def: 1, step: 0 },
                144,
                20,
                16,
            ),
        ];
        for (i, seal, id, payload, work, generated) in expected {
            let plan = &p.plans[&i];
            assert!(Arc::ptr_eq(&plan.source, &p.source));
            assert_eq!(hex(plan.seal), seal);
            let q = &p.stat.quotes[&id];
            assert_eq!(
                (q.estimate.payload, q.work, q.generated),
                (payload, work, generated)
            );
        }
        assert_eq!(
            (p.stat.graph.frames[0].len(), p.stat.graph.frames[1].len()),
            (10, 2)
        );
        assert_eq!(p.stat.closure.ranks, vec![8, 16, 32]);
        assert_eq!((p.stat.closure.limit, p.stat.closure.passes), (19, 1));
        let g = &p.stat.graph;
        let edges = [
            (
                Id { def: 0, step: 0 },
                KindOfEdge::Jump,
                Id { def: 0, step: 1 },
                9,
            ),
            (
                Id { def: 0, step: 1 },
                KindOfEdge::LoopBody,
                Id { def: 0, step: 2 },
                9,
            ),
            (
                Id { def: 0, step: 1 },
                KindOfEdge::LoopExit,
                Id { def: 0, step: 8 },
                9,
            ),
            (
                Id { def: 0, step: 2 },
                KindOfEdge::Jump,
                Id { def: 0, step: 3 },
                9,
            ),
            (
                Id { def: 0, step: 3 },
                KindOfEdge::True,
                Id { def: 0, step: 4 },
                9,
            ),
            (
                Id { def: 0, step: 3 },
                KindOfEdge::False,
                Id { def: 0, step: 5 },
                9,
            ),
            (
                Id { def: 0, step: 4 },
                KindOfEdge::Jump,
                Id { def: 0, step: 6 },
                9,
            ),
            (
                Id { def: 0, step: 5 },
                KindOfEdge::Jump,
                Id { def: 0, step: 6 },
                9,
            ),
            (
                Id { def: 0, step: 6 },
                KindOfEdge::Enter,
                Id { def: 1, step: 0 },
                2,
            ),
            (
                Id { def: 0, step: 6 },
                KindOfEdge::Continue,
                Id { def: 0, step: 7 },
                9,
            ),
            (
                Id { def: 0, step: 7 },
                KindOfEdge::Latch,
                Id { def: 0, step: 1 },
                9,
            ),
            (
                Id { def: 0, step: 8 },
                KindOfEdge::Jump,
                Id { def: 0, step: 9 },
                10,
            ),
            (
                Id { def: 1, step: 0 },
                KindOfEdge::Jump,
                Id { def: 1, step: 1 },
                3,
            ),
        ];
        assert_eq!(
            g.iter()
                .flat_map(|b| b
                    .edges
                    .iter()
                    .map(move |e| (b.id, e.role, e.to, e.maps.len())))
                .collect::<Vec<_>>(),
            edges
        );
        let call = g.block(Id { def: 0, step: 6 }).unwrap();
        assert_eq!(
            call.edges[0]
                .maps
                .iter()
                .map(|m| (m.from.name.as_str(), m.to.name.as_str()))
                .collect::<Vec<_>>(),
            [("M", "U"), ("X", "V")]
        );
        let ret = call.edges[1]
            .maps
            .iter()
            .find(|m| m.to.name == "X")
            .unwrap();
        assert_eq!(
            (ret.from.block, ret.from.side, ret.from.name.as_str()),
            (Id { def: 1, step: 1 }, Side::Output, "R")
        );
        let q = compile(6);
        assert!(!Arc::ptr_eq(&p.source, &q.source));
        assert_eq!(p.seal, q.seal);
        compare_trusted_mixed(&p, &q).unwrap();
        drop(q);
        drop(p);
        assert!(weak.upgrade().is_none());
        assert_eq!(take_compiler_observations(), (6, 12, 0));
        assert_eq!(take_source_ownership_count(), 1);
        assert_eq!(take_control_issues(), 1);
    }
    #[test]
    fn runtime_a03e0c_c6a_all_static_max_quotes_and_limits() {
        for max in [0, 1, 6] {
            let p = compile(max);
            reset();
            for n in [0, max] {
                let v = values(n as f64);
                let mut probes = vec![];
                let a = admit_mixed(
                    &p,
                    &v,
                    JobLimits::default(),
                    ControlLimits::default(),
                    &mut |phase| {
                        probes.push(phase);
                        false
                    },
                )
                .unwrap();
                assert_eq!(
                    probes,
                    [
                        StaticPhase::Entry,
                        StaticPhase::BeforeCount,
                        StaticPhase::AfterCount
                    ]
                );
                assert!(std::ptr::eq(a.plan, &p));
                assert_eq!(a.requested, n);
                assert_eq!(a.fixed.bytes, 112);
                for (name, h) in &v {
                    assert!(Arc::ptr_eq(&a.base.bindings[name], &h.0));
                }
                let q = &a.quote;
                assert_eq!(
                    (q.backing, q.work, q.payload, q.response),
                    (112 + 24 * max, 25622 + 17257 * max, 40352 + 62336 * max, 0)
                );
                assert_eq!(
                    (
                        q.blocks,
                        q.edges,
                        q.static_maps,
                        q.sites,
                        q.inst,
                        q.binds,
                        q.carried,
                        q.ranks,
                        q.closure_limit,
                        q.closure_passes
                    ),
                    (12, 13, 105, 6, 46, 8, 9, 3, 19, 1)
                );
                if max == 6 {
                    assert_eq!(
                        (
                            q.legacy_w,
                            q.legacy_p,
                            q.control_w,
                            q.edge_pairs,
                            q.edge_w,
                            q.edge_p,
                            q.edge_boundary_w,
                            q.final_boundary_w,
                            q.numeric_visits_potential
                        ),
                        (3668, 8928, 132, 490, 1960, 7840, 6057, 123, 26)
                    );
                    assert_eq!(
                        (
                            q.census.work,
                            q.census.cuts,
                            q.census.sum_m,
                            q.max_h,
                            q.reference_w
                        ),
                        (11986, 65, 827, 25, 4112)
                    );
                    assert_eq!(
                        (
                            q.transition_rows,
                            q.probe_rows,
                            q.observer_rows,
                            q.observer_w,
                            q.observer_p,
                            q.verifier_w,
                            q.verifier_p,
                            q.alias_w,
                            q.alias_p
                        ),
                        (124, 387, 512, 32768, 262144, 16358, 3376, 52000, 132080)
                    );
                    assert_eq!(
                        (
                            q.dynamic.visits,
                            q.dynamic.regions,
                            q.dynamic.kernels,
                            q.dynamic.instructions,
                            q.dynamic.calls
                        ),
                        (52, 20, 12, 147, 6)
                    );
                }
                let exact = JobLimits {
                    resident_bytes: q.backing,
                    work: q.work,
                    payload_bytes: q.payload,
                    response_bytes: 0,
                };
                quiet(&p, n as f64, exact).unwrap();
                for (l, code) in [
                    (
                        JobLimits {
                            resident_bytes: q.backing - 1,
                            ..exact
                        },
                        "C6_BACKING_LIMIT",
                    ),
                    (
                        JobLimits {
                            work: q.work - 1,
                            ..exact
                        },
                        "C6_WORK_LIMIT",
                    ),
                    (
                        JobLimits {
                            payload_bytes: q.payload - 1,
                            ..exact
                        },
                        "C6_PAYLOAD_LIMIT",
                    ),
                ] {
                    assert_eq!(quiet(&p, n as f64, l).unwrap_err().kind, code);
                }
                assert_eq!(
                    admit_mixed(
                        &p,
                        &v,
                        exact,
                        ControlLimits {
                            visits: q.dynamic.visits - 1,
                            ..ControlLimits::default()
                        },
                        &mut |_| false
                    )
                    .unwrap_err()
                    .kind,
                    "C6_CONTROL_LIMIT"
                );
                no_numeric();
            }
        }
    }
    #[test]
    fn runtime_a03e0c_c6a_count_probe_and_witness_precedence() {
        let mut p = compile(6);
        reset();
        assert_eq!(quiet(&p, -0.0, JobLimits::default()).unwrap().requested, 0);
        for n in [-1.0, 1.5, 7.0] {
            let mut seen = vec![];
            let e = admit_mixed(
                &p,
                &values(n),
                JobLimits::default(),
                ControlLimits::default(),
                &mut |x| {
                    seen.push(x);
                    false
                },
            )
            .unwrap_err();
            assert_eq!((e.kind, e.span, e.kernels_started), ("C6_COUNT", ROOT, 0));
            assert_eq!(seen, [StaticPhase::Entry, StaticPhase::BeforeCount]);
        }
        for stop in [
            StaticPhase::Entry,
            StaticPhase::BeforeCount,
            StaticPhase::AfterCount,
        ] {
            let mut seen = vec![];
            let e = admit_mixed(
                &p,
                &values(0.0),
                JobLimits::default(),
                ControlLimits::default(),
                &mut |x| {
                    seen.push(x);
                    x == stop
                },
            )
            .unwrap_err();
            assert_eq!(
                (e.kind, e.span, e.kernels_started),
                ("R_CANCELLED", ROOT, 0)
            );
            assert_eq!(seen.last(), Some(&stop));
        }
        let arm = p.plans.get_mut(&4).unwrap();
        arm.binds[0].1 = 1;
        arm.seal = fingerprint(arm);
        p.seal = fingerprint_mixed(&p);
        assert_eq!(
            quiet(&p, 7.0, JobLimits::default()).unwrap_err().kind,
            "C6_COUNT"
        );
        assert_eq!(
            quiet(
                &p,
                0.0,
                JobLimits {
                    resident_bytes: 255,
                    ..JobLimits::default()
                }
            )
            .unwrap_err()
            .kind,
            "C6_BACKING_LIMIT"
        );
        assert_eq!(
            quiet(&p, 0.0, JobLimits::default()).unwrap_err().kind,
            "R_IR_COMPILER_WITNESS"
        );
        no_numeric();
        let mut p = compile(6);
        p.witness = None;
        reset();
        assert_eq!(
            quiet(&p, 0.0, JobLimits::default()).unwrap_err().kind,
            "R_IR_CONTROL_WITNESS"
        );
        no_numeric();
    }
    #[test]
    fn runtime_a03e0c_c6a_cold_structure_and_trusted_request() {
        for kind in 0..6 {
            let mut p = compile(6);
            match kind {
                0 => {
                    p.stat.graph.frames[0][3].edges.pop();
                }
                1 => {
                    p.stat.graph.frames[0][3].edges[0].to = Id { def: 0, step: 5 };
                }
                2 => {
                    p.stat.graph.frames[0][6].edges[0].maps.swap(0, 1);
                }
                3 => {
                    p.stat.graph.frames[0][7].edges[0].to = Id { def: 0, step: 8 };
                }
                4 => {
                    p.stat
                        .quotes
                        .get_mut(&Id { def: 0, step: 4 })
                        .unwrap()
                        .outputs
                        .insert("M".into(), 64);
                }
                _ => {
                    p.stat.graph.frames[0][8].edges[0].maps.pop();
                }
            }
            p.seal = fingerprint_mixed(&p);
            reset();
            let mut seen = vec![];
            let e = admit_mixed(
                &p,
                &values(0.0),
                JobLimits::default(),
                ControlLimits::default(),
                &mut |x| {
                    seen.push(x);
                    false
                },
            )
            .unwrap_err();
            assert_eq!(e.kind, "C6_GRAPH");
            assert_eq!(seen, [StaticPhase::Entry]);
            no_numeric();
        }
        let original = compile(6);
        let mut alternate = request(6);
        let Piece::Loop { body, .. } = &mut alternate.root[1] else {
            panic!()
        };
        let Piece::If { left, right, .. } = &mut body[1] else {
            panic!()
        };
        std::mem::swap(left, right);
        let other = compile_mixed(RAW, &alternate, &specs()).unwrap();
        quiet(&other, 0.0, JobLimits::default()).unwrap();
        assert_eq!(
            compare_trusted_mixed(&other, &original).unwrap_err().kind,
            crate::runtime_foundation::trusted_compare::MismatchKind::Structure
        );
        let mut wrong = specs();
        wrong[0] = InputSpec::dense("A", [1, 2], 16, false);
        assert!(compile_mixed(RAW, &request(6), &wrong).is_err());
        let mut bad = request(6);
        let Piece::Numeric(a) = &mut bad.root[0] else {
            panic!()
        };
        a.span.end -= 1;
        assert_eq!(
            compile_mixed(RAW, &bad, &specs()).unwrap_err().kind,
            "C6_SOURCE"
        );
        assert_eq!(
            crate::runtime_foundation::views_runtime::region_execution::observer::take(),
            Default::default()
        );
    }
    #[test]
    fn runtime_a03e0c_c6a_explicit_identity_is_pure_and_cold() {
        let mut r = request(6);
        let Piece::Loop { body, .. } = &mut r.root[1] else {
            panic!()
        };
        let Piece::If { no, .. } = &mut body[1] else {
            panic!()
        };
        *no = vec![Piece::Identity];
        let Piece::Numeric(a) = &mut r.root[2] else {
            panic!()
        };
        a.first = 5;
        r.child.body[0].first = 6;
        let mut raw = RAW.to_owned();
        raw.replace_range(110..114, "%B5!");
        reset();
        let p = compile_mixed(&raw, &r, &specs()).unwrap();
        assert_eq!(take_compiler_observations().0, 5);
        assert_eq!(take_source_ownership_count(), 1);
        assert_eq!(take_control_issues(), 1);
        let id = Id { def: 0, step: 5 };
        let b = p.stat.graph.block(id).unwrap();
        assert_eq!(b.term, Term::Identity);
        assert_eq!(b.input, b.output);
        assert_eq!(b.in_caps, b.out_caps);
        assert!(!p.stat.quotes.contains_key(&id));
        assert_eq!(b.edges[0].maps.len(), 9);
        let a = quiet(&p, 0.0, JobLimits::default()).unwrap();
        assert_eq!(a.quote.sites, 5);
        assert_eq!(a.quote.numeric_visits_potential, 20);
        assert_eq!(a.quote.dynamic.regions, 20);
        assert_eq!(a.quote.closure_passes, 1);
        no_numeric();
    }
    #[test]
    fn runtime_a03e0c_c6a_correlated_arm_probe_quote() {
        let raw = concat!(
            "Saved=X; P=Z;\n",
            "P=gemm_f64(H,X);\n",
            "X=gemm_f64(A,gemm_f64(B,X));\n",
            "Y=X;\n",
            "R=gemm_f64(U,V);\n"
        );
        let r = Request {
            root: vec![
                Piece::Numeric(range(0, 2, 0, 13)),
                Piece::Loop {
                    count: "N".into(),
                    max: 1,
                    body: vec![
                        Piece::Numeric(range(2, 1, 14, 30)),
                        Piece::If {
                            left: "P".into(),
                            right: "Z".into(),
                            yes: vec![Piece::Call {
                                callee: "step".into(),
                                args: vec!["A".into(), "X".into()],
                                target: "X".into(),
                            }],
                            no: vec![Piece::Numeric(range(3, 1, 31, 59))],
                        },
                    ],
                },
                Piece::Numeric(range(4, 1, 60, 64)),
            ],
            child: Definition {
                name: "step".into(),
                formals: vec!["U".into(), "V".into()],
                ret: "R".into(),
                body: vec![range(5, 1, 65, 81)],
            },
        };
        let p = compile_mixed(raw, &r, &specs()).unwrap();
        reset();
        let a = quiet(&p, 0.0, JobLimits::default()).unwrap();
        let q = &a.quote;
        // False route has more instruction polls; true has more calls.
        assert_eq!(
            (
                q.dynamic.visits,
                q.dynamic.regions,
                q.dynamic.instructions,
                q.dynamic.calls
            ),
            (11, 4, 33, 1)
        );
        assert_eq!(
            (q.probe_rows, q.transition_rows, q.observer_rows),
            (83, 26, 110)
        );
        no_numeric();
    }
    #[test]
    fn runtime_a03e0c_c6a_reject_temporarily_changed_carry_shape() {
        let raw = concat!(
            "Saved=X; M=B; P=Z;\n",
            "X=H; X=Saved; P=gemm_f64(H,X);\n",
            "M=A;\n",
            "M=B;\n",
            "Y=X;\n",
            "R=gemm_f64(U,V);\n"
        );
        let mut r = request(0);
        let ranges: Vec<_> = raw
            .split_inclusive('\n')
            .scan(0, |i, line| {
                let start = *i;
                *i += line.len();
                Some((start, *i - 1))
            })
            .collect();
        let rr = |i: usize, first, count| range(first, count, ranges[i].0, ranges[i].1);
        r.root[0] = Piece::Numeric(rr(0, 0, 3));
        let Piece::Loop { body, .. } = &mut r.root[1] else {
            panic!()
        };
        body[0] = Piece::Numeric(rr(1, 3, 3));
        let Piece::If { yes, no, .. } = &mut body[1] else {
            panic!()
        };
        yes[0] = Piece::Numeric(rr(2, 6, 1));
        no[0] = Piece::Numeric(rr(3, 7, 1));
        r.root[2] = Piece::Numeric(rr(4, 8, 1));
        r.child.body[0] = rr(5, 9, 1);
        reset();
        assert_eq!(
            compile_mixed(raw, &r, &specs()).unwrap_err().kind,
            "C6_CARRY"
        );
        assert_eq!(region_execution::observer::take(), Default::default());
    }
    #[test]
    #[rustfmt::skip] fn runtime_a03e0c_c6a_prealloc_before_numeric_issuance() {
        let input = sig(&mixed_guards(&specs()).unwrap());
        let parsed = |raw: &str| {
            Parser {
                tokens: lex(raw).unwrap(),
                at: 0, native_infix:false, #[cfg(feature = "runtime-mixed-array-experimental")] array_args: false,
            }
            .parse()
            .unwrap()
        };
        reset();
        let body = parsed("Y=gemm_f64(A,X);");
        assert_eq!(prealloc_records(&body, &input, 121, 31).unwrap(), 7);
        assert_eq!(
            prealloc_records(&body, &input, 122, 31).unwrap_err().kind,
            "C6_CONTROL_LIMIT"
        );
        assert_eq!(
            prealloc_records(&body, &input, 121, 32).unwrap_err().kind,
            "C6_CONTROL_LIMIT"
        );
        for raw in ["Y=2;", "Y=[1,2];", "Y=A(1,1);"] {
            assert_eq!(
                prealloc_records(&parsed(raw), &input, 0, 0)
                    .unwrap_err()
                    .kind,
                "C6_PROFILE"
            );
        }
        no_numeric();
    }
    #[test]
    fn runtime_a03e0c_c6b_successful_m1_all_counts_and_identity() {
        use super::runtime::{CutKind, ProbePhase, Row, Scope, run_mixed};
        use crate::runtime_foundation::views_runtime::c2::{Phase, id};
        use std::sync::Weak;
        struct Gen {
            trip: u8,
            def: u8,
            object: Weak<Value>,
            backing: Weak<Dense>,
        }
        let p = compile(6);
        let mut previous = Vec::new();
        let expected = [
            ("", 0, 0x4000000000000000, 0),
            ("B", 0x4000000000000000, 0, 0xc000000000000000),
            ("BB", 0, 0xbff0000000000000, 0xbff0000000000000),
            ("BBA", 0xbff0000000000000, 0xbff0000000000000, 0),
            (
                "BBAA",
                0xbff0000000000000,
                0xbfe0000000000000,
                0x3fe0000000000000,
            ),
            ("BBAAA", 0xbfe0000000000000, 0, 0x3fe0000000000000),
            ("BBAAAB", 0, 0x3fd0000000000000, 0x3fd0000000000000),
        ];
        for (n, (path, pbits, e, v)) in expected.into_iter().enumerate() {
            reset();
            let input = values(n as f64);
            let mut generated = Vec::<Gen>::new();
            let a = run_mixed(
                &p,
                &input,
                JobLimits::default(),
                ControlLimits::default(),
                &mut |_| false,
                &mut |h, refs| {
                    if h.kind == CutKind::BeforeBind
                        && ((h.def == 0 && h.step == 2) || (h.def == 1 && h.step == 0))
                    {
                        let r = refs
                            .iter()
                            .rev()
                            .find(|r| r.scope == Scope::Register)
                            .unwrap();
                        let Value::Dense(d) = r.value.as_ref() else {
                            panic!("actual generated dense")
                        };
                        generated.push(Gen {
                            trip: h.iteration,
                            def: h.def,
                            object: Arc::downgrade(r.value),
                            backing: Arc::downgrade(d),
                        });
                    }
                    if h.iteration > 1
                        && ((h.kind == CutKind::AfterBind && h.def == 0 && h.step == 2)
                            || h.kind == CutKind::Return)
                    {
                        let def = if h.kind == CutKind::Return { 1 } else { 0 };
                        let old = generated
                            .iter()
                            .find(|x| x.trip == h.iteration - 1 && x.def == def)
                            .unwrap();
                        assert!(old.object.upgrade().is_none() && old.backing.upgrade().is_none());
                    }
                },
            );
            let r = a.result.unwrap_or_else(|e| panic!("n{n}: {e:?}"));
            let q = &r.receipt.quote;
            assert_eq!(
                (q.backing, q.work, q.payload, q.response),
                (256, 129164, 414368, 0)
            );
            let x = &r.bindings["X"];
            assert_eq!(
                x.as_f64()
                    .unwrap()
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                [e, v]
            );
            assert_eq!(r.bindings["P"].as_f64().unwrap()[0].to_bits(), pbits);
            assert!(r.bindings["Y"].same_handle(x) && r.bindings["Saved"].same_handle(&input[3].1));
            assert_eq!(x.same_handle(&r.bindings["Saved"]), n == 0);
            let selected = usize::from(path.as_bytes().last() == Some(&b'B') || n == 0);
            assert!(r.bindings["M"].same_handle(&input[selected].1));
            assert_eq!(r.bindings["P"].same_handle(&input[4].1), n == 0);
            for (name, h) in &input {
                if name != "X" {
                    assert!(r.bindings[name].same_handle(h));
                }
            }
            assert_eq!(r.bindings["Saved"].as_f64().unwrap(), [2.0, 0.0]);
            assert_eq!(r.bindings.len(), 10);
            let pr = r.receipt.progress;
            let st = r.receipt.storage;
            assert_eq!(
                (
                    pr.kernels,
                    pr.regions,
                    pr.started,
                    pr.returned,
                    pr.latches,
                    pr.predicates,
                    pr.max_depth
                ),
                (2 * n, 3 * n + 2, n, n, n as u64, n, usize::from(n > 0))
            );
            assert_eq!(
                (
                    pr.edges,
                    pr.edge_pairs,
                    pr.frame_copy_bytes,
                    pr.return_copy_bytes
                ),
                (8 * n + 3, (28 + 59 * n) as u64, 0, 0)
            );
            assert_eq!(
                (
                    st.gemm_calls,
                    st.gemm_adopted_buffers,
                    st.gemm_work,
                    st.gemm_borrowed_bytes,
                    st.gemm_output_bytes,
                    st.gemm_input_copy_bytes,
                    st.gemm_scratch_heap_peak
                ),
                (
                    2 * n,
                    2 * n,
                    25 * n as u64,
                    80 * n as u64,
                    24 * n as u64,
                    0,
                    0
                )
            );
            assert_eq!(
                (pr.peak, pr.final_live),
                if n == 0 {
                    (112, 112)
                } else if n == 1 {
                    (136, 136)
                } else {
                    (152, 136)
                }
            );
            assert_eq!(
                (r.receipt.census_cuts, r.receipt.census_candidates),
                (5 + 8 * n, 59 + 101 * n)
            );
            let mut want = vec![(id(0, 0), 0)];
            for (i, arm) in path.bytes().enumerate() {
                let i = (i + 1) as u64;
                want.extend([
                    (id(0, 1), 0),
                    (id(0, 2), i),
                    (id(0, 3), i),
                    (id(0, if arm == b'A' { 4 } else { 5 }), i),
                    (id(0, 6), i),
                    (id(1, 0), i),
                    (id(1, 1), i),
                    (id(0, 7), i),
                ]);
            }
            want.extend([(id(0, 1), 0), (id(0, 8), 0), (id(0, 9), 0)]);
            let got = a
                .trace
                .rows
                .iter()
                .filter_map(|row| match row {
                    Row::Transition { event, .. } if event.transition.phase == Phase::Dispatch => {
                        Some((event.transition.block, event.iteration))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(got, want);
            let polls = a
                .trace
                .rows
                .iter()
                .filter_map(|r| if let Row::Probe(p) = r { Some(p) } else { None })
                .collect::<Vec<_>>();
            assert_eq!(polls.len(), 39 + 58 * n);
            assert_eq!(a.trace.rows.len(), 39 + 58 * n + 19 * n + 10);
            assert_eq!(
                polls
                    .iter()
                    .filter_map(|p| if p.phase == ProbePhase::AfterPredicate {
                        p.choice.map(|x| if x { 'A' } else { 'B' })
                    } else {
                        None
                    })
                    .collect::<String>(),
                path
            );
            let mut live = vec![112, 112];
            for i in 1..=n {
                if i == 1 {
                    live.extend([120, 120, 120, 120, 120, 136, 136, 136]);
                } else {
                    live.extend([144, 136, 136, 136, 136, 152, 152, 136]);
                }
            }
            live.extend([pr.final_live; 3]);
            assert_eq!(
                a.trace
                    .cuts
                    .iter()
                    .map(|h| h.live_bytes)
                    .collect::<Vec<_>>(),
                live
            );
            assert_eq!(generated.len(), 2 * n);
            for g in &generated {
                assert_eq!(
                    (g.object.upgrade().is_some(), g.backing.upgrade().is_some()),
                    (g.trip as usize == n, g.trip as usize == n)
                );
            }
            assert_eq!(take_compiler_observations(), (0, 0, 3 * n + 2));
            assert_eq!(take_source_ownership_count(), 0);
            assert_eq!(take_control_issues(), 0);
            let obs = crate::runtime_foundation::views_runtime::region_execution::observer::take();
            assert_eq!(
                (obs.entries, obs.evals, obs.bindings, obs.inserts),
                (3 * n + 2, 3 * n + 2, 3 * n + 2, 4 + 3 * n)
            );
            previous.push((r, [e, v]));
        }
        for (r, bits) in previous {
            assert_eq!(
                r.bindings["X"]
                    .as_f64()
                    .unwrap()
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                bits
            );
        }
    }
    #[test]
    fn runtime_a03e0c_c6b_signed_zero_and_actual_cold_max0() {
        use super::runtime::run_mixed;
        for max in [0, 6] {
            let p = compile(max);
            reset();
            let mut input = values(-0.0);
            input[4].1 = Handle::dense([1, 1], vec![-0.0]).unwrap();
            let a = run_mixed(
                &p,
                &input,
                JobLimits::default(),
                ControlLimits::default(),
                &mut |_| false,
                &mut |_, _| {},
            );
            let r = a.result.unwrap();
            assert_eq!(
                (
                    r.receipt.quote.backing,
                    r.receipt.quote.work,
                    r.receipt.quote.payload
                ),
                (112 + 24 * max, 25622 + 17257 * max, 40352 + 62336 * max)
            );
            assert_eq!(
                (
                    r.receipt.progress.kernels,
                    r.receipt.progress.started,
                    r.receipt.progress.regions
                ),
                (0, 0, 2)
            );
            assert!(r.bindings["P"].same_handle(&input[4].1));
            assert_eq!(
                r.bindings["P"].as_f64().unwrap()[0].to_bits(),
                (-0.0f64).to_bits()
            );
            assert_eq!(take_compiler_observations(), (0, 0, 2));
            assert_eq!(take_source_ownership_count(), 0);
            assert_eq!(take_control_issues(), 0);
            let c = crate::runtime_foundation::views_runtime::region_execution::observer::take();
            assert_eq!((c.entries, c.evals, c.bindings, c.inserts), (2, 2, 2, 4));
        }
    }
    #[test]
    fn runtime_a03e0c_c6b_overflow_and_selected_late_stops() {
        use super::runtime::{CutKind, ProbePhase, Row, Scope, run_mixed};
        use crate::runtime_foundation::views_runtime::c2::Phase;
        let p = compile(6);
        let original = values(6.0);
        let previous = run_mixed(
            &p,
            &original,
            JobLimits::default(),
            ControlLimits::default(),
            &mut |_| false,
            &mut |_, _| {},
        )
        .result
        .unwrap();
        let run_fail = |input: &[(String, Handle)], stop: Option<ProbePhase>| {
            reset();
            let mut weak = vec![];
            let a = run_mixed(
                &p,
                input,
                JobLimits::default(),
                ControlLimits::default(),
                &mut |p| stop == Some(p.phase) && p.occurrence == Some(2),
                &mut |h, refs| {
                    if h.kind == CutKind::BeforeBind
                        && ((h.def == 0 && h.step == 2) || (h.def == 1 && h.step == 0))
                    {
                        let r = refs
                            .iter()
                            .rev()
                            .find(|r| r.scope == Scope::Register)
                            .unwrap();
                        if let Value::Dense(d) = r.value.as_ref() {
                            weak.push((Arc::downgrade(r.value), Arc::downgrade(d)));
                        }
                    }
                },
            );
            assert!(
                weak.iter()
                    .all(|(a, b)| a.upgrade().is_none() && b.upgrade().is_none())
            );
            let e = a.result.unwrap_err();
            assert!(matches!(a.trace.rows.last(),Some(Row::Abort(x)) if *x==e));
            assert!(!a.trace.rows.iter().any(
                |r| matches!(r,Row::Transition{event,..} if event.transition.phase==Phase::Finish)
            ));
            let obs = crate::runtime_foundation::views_runtime::region_execution::observer::take();
            assert_eq!(take_compiler_observations(), (0, 0, obs.evals));
            assert_eq!(take_source_ownership_count(), 0);
            assert_eq!(take_control_issues(), 0);
            (e, a.evidence.unwrap(), obs)
        };
        for n in 0..=2 {
            let mut cold = values(n as f64);
            cold[0].1 = Handle::dense([2, 2], vec![f64::MAX, -0.5, f64::MAX, 0.5]).unwrap();
            let a = run_mixed(
                &p,
                &cold,
                JobLimits::default(),
                ControlLimits::default(),
                &mut |_| false,
                &mut |_, _| {},
            );
            assert!(a.result.is_ok());
        }
        let mut bad = values(3.0);
        bad[0].1 = Handle::dense([2, 2], vec![f64::MAX, -0.5, f64::MAX, 0.5]).unwrap();
        let (e, ev, obs) = run_fail(&bad, None);
        assert_eq!(
            (e.code, e.span, e.kernels_started),
            (
                "R4_GEMM_NONFINITE_OUTPUT",
                Span {
                    start: 147,
                    end: 160
                },
                6
            )
        );
        assert_eq!(
            (
                e.origin.calls_started,
                e.origin.calls_completed,
                e.origin.latches
            ),
            (3, 2, 2)
        );
        assert_eq!(
            (obs.entries, obs.evals, obs.bindings, obs.inserts),
            (10, 10, 9, 11)
        );
        assert_eq!(
            (ev.storage.gemm_calls, ev.storage.gemm_adopted_buffers),
            (5, 5)
        );
        for (phase, done) in [(ProbePhase::BeforeReturn, 1), (ProbePhase::AfterReturn, 2)] {
            let (e, _, _) = run_fail(&original, Some(phase));
            assert_eq!(
                (
                    e.code,
                    e.span,
                    e.kernels_started,
                    e.origin.phase,
                    e.origin.iteration,
                    e.origin.calls_started,
                    e.origin.calls_completed,
                    e.origin.latches
                ),
                ("R_CANCELLED", ROOT, 4, phase, 2, 2, done, 1)
            );
        }
        assert_eq!(previous.bindings["X"].as_f64().unwrap(), [0.25, 0.25]);
        reset();
        let a = run_mixed(
            &p,
            &original,
            JobLimits::default(),
            ControlLimits::default(),
            &mut |_| false,
            &mut |_, _| {},
        );
        assert_eq!(
            a.result.unwrap().bindings["X"].as_f64().unwrap(),
            [0.25, 0.25]
        );
        assert_eq!(take_compiler_observations(), (0, 0, 20));
    }
    #[test]
    fn runtime_a03e0c_c6b_public_identity_bypass_no_numeric_child() {
        use super::runtime::run_mixed;
        let raw = concat!(
            "Saved=X; P=Z;\n",
            "P=gemm_f64(H,X);\n",
            "Y=X;\n",
            "R=gemm_f64(U,V);\n"
        );
        let r = Request {
            root: vec![
                Piece::Numeric(range(0, 2, 0, 13)),
                Piece::Loop {
                    count: "N".into(),
                    max: 3,
                    body: vec![
                        Piece::Numeric(range(2, 1, 14, 30)),
                        Piece::If {
                            left: "P".into(),
                            right: "Z".into(),
                            yes: vec![Piece::Call {
                                callee: "step".into(),
                                args: vec!["A".into(), "X".into()],
                                target: "X".into(),
                            }],
                            no: vec![Piece::Identity],
                        },
                    ],
                },
                Piece::Numeric(range(3, 1, 31, 35)),
            ],
            child: Definition {
                name: "step".into(),
                formals: vec!["U".into(), "V".into()],
                ret: "R".into(),
                body: vec![range(4, 1, 36, 52)],
            },
        };
        let p = compile_mixed(raw, &r, &specs()).unwrap();
        let input = values(3.0);
        reset();
        let a = run_mixed(
            &p,
            &input,
            JobLimits::default(),
            ControlLimits::default(),
            &mut |_| false,
            &mut |_, _| {},
        );
        let r = a.result.unwrap();
        let pr = r.receipt.progress;
        assert_eq!(
            (
                pr.started,
                pr.returned,
                pr.max_depth,
                pr.kernels,
                pr.regions,
                pr.latches,
                pr.predicates
            ),
            (0, 0, 0, 3, 5, 3, 3)
        );
        assert!(
            r.bindings["X"].same_handle(&input[3].1) && r.bindings["Y"].same_handle(&input[3].1)
        );
        assert_eq!(r.receipt.quote.dynamic.calls, 3);
        assert_eq!(take_compiler_observations(), (0, 0, 5));
    }
}

mod runtime;

mod builder;

mod sealed;

#[cfg(feature = "runtime-mixed-host-experimental")]
mod price;

#[cfg(feature = "runtime-mixed-host-experimental")]
pub(super) mod api;

#[derive(Clone, Copy)]
#[rustfmt::skip] enum CatalogRef<'a> {
    Legacy(&'a [InputSpec]),
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    Csc(&'a [super::canonical_csc::MixedCscInputSpecV1]), #[cfg(feature = "runtime-mixed-array-experimental")] Array(&'a [super::array_value::MixedValueSpecV1]),
}
#[rustfmt::skip] impl<'a> CatalogRef<'a> {
    fn legacy(self) -> &'a [InputSpec] {
        match self {
            Self::Legacy(v) => v,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            Self::Csc(_) => &[], #[cfg(feature = "runtime-mixed-array-experimental")] Self::Array(_) => &[],
        }
    }
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    fn csc(self) -> Option<&'a [super::canonical_csc::MixedCscInputSpecV1]> {
        match self {
            Self::Legacy(_) => None,
            Self::Csc(v) => Some(v), #[cfg(feature = "runtime-mixed-array-experimental")] Self::Array(_) => None, } } #[cfg(feature = "runtime-mixed-array-experimental")] fn array(self) -> Option<&'a [super::array_value::MixedValueSpecV1]> { match self { Self::Array(v) => Some(v), _ => None,
        }
    }
    fn len(self) -> usize {
        match self {
            Self::Legacy(v) => v.len(),
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            Self::Csc(v) => v.len(), #[cfg(feature = "runtime-mixed-array-experimental")] Self::Array(v) => v.len(),
        }
    }
    fn profile(self) -> u8 {
        match self {
            Self::Legacy(_) => 1,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            Self::Csc(_) => 2, #[cfg(feature = "runtime-mixed-array-experimental")] Self::Array(_) => 3,
        }
    }
    fn version(self) -> u32 { #[cfg(feature = "runtime-mixed-array-experimental")] if self.profile() == 3 { return 9; }
        if self.profile() == 2 { 8 } else { 7 }
    }
    fn guards(self) -> M<BTreeMap<String, Guard>> {
        match self {
            Self::Legacy(v) => mixed_guards(v),
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            Self::Csc(v) => {
                need(!v.is_empty() && v.len() <= MAX_SLOTS, "C6_CONTROL_LIMIT")?;
                super::canonical_csc::csc_guards(v).map_err(host)
            } #[cfg(feature = "runtime-mixed-array-experimental")] Self::Array(v) => super::array_value::array_guards(v).map_err(host),
        }
    }
}
#[rustfmt::skip] impl MixedPlan {
    fn catalog(&self) -> CatalogRef<'_> { #[cfg(feature = "runtime-mixed-array-experimental")] if let Some(v) = &self.array_specs { return CatalogRef::Array(v); }
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        if let Some(s) = &self.csc_specs {
            return CatalogRef::Csc(s);
        }
        CatalogRef::Legacy(&self.specs)
    }
}
