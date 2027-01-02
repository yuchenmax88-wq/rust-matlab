//! Shared native structured syntax and typed region proof. No numeric evaluator.
use super::*;
use std::collections::BTreeSet;

pub(in crate::runtime_foundation::views_runtime) type Specs =
    BTreeMap<String, (NativeInputSpec, Span)>;
#[derive(Clone)]
enum Scalar {
    Named(String, Span),
    Literal(f64, Span),
}
impl Scalar {
    fn span(&self) -> Span {
        match self {
            Self::Named(_, s) | Self::Literal(_, s) => *s,
        }
    }
    fn reads(&self) -> u128 {
        u128::from(matches!(self, Self::Named(..)))
    }
}
type NameSpan = (String, Span);
struct CallSite {
    target: NameSpan,
    callee: NameSpan,
    args: Vec<NameSpan>,
    rhs: Span,
    span: Span,
}
struct Definition {
    name: NameSpan,
    result: NameSpan,
    formals: Vec<NameSpan>,
    body: Vec<Ast>,
    span: Span,
}
enum Ast {
    Call(CallSite),
    Region(Vec<(Stmt, Span)>),
    If {
        left: Scalar,
        right: Scalar,
        yes: Vec<Ast>,
        no: Vec<Ast>,
        span: Span,
    },
    Repeat {
        count: Scalar,
        max: u64,
        body: Vec<Ast>,
        span: Span,
    },
}
const RESERVED: &[&str] = &[
    "if", "else", "end", "repeat", "function", "call", "for", "while", "break", "continue",
    "return",
];

struct ControlParser<'a> {
    p: Parser,
    source: &'a str,
    statements: usize,
}
impl ControlParser<'_> {
    fn at(&self) -> Span {
        self.p.peek().map_or(
            Span {
                start: self.source.len(),
                end: self.source.len(),
            },
            |t| t.span,
        )
    }
    fn keyword(&self, k: &str) -> bool {
        self.p
            .peek()
            .is_some_and(|t| matches!(&t.kind,Tok::Name(n) if n==k))
    }
    fn take_keyword(&mut self, k: &str) -> R<Span> {
        if !self.keyword(k) {
            return Err(err("R_CONTROL_SYNTAX", self.at()));
        }
        Ok(self.p.next()?.span)
    }
    fn punctuation(&mut self, k: &Tok, code: &'static str) -> R<Span> {
        self.p
            .eat(k)
            .map(|t| t.span)
            .ok_or_else(|| err(code, self.at()))
    }
    fn skip(&mut self) -> bool {
        let mut had = false;
        while self.p.eat(&Tok::Semi).is_some() || self.p.eat(&Tok::Nl).is_some() {
            had = true;
        }
        had
    }
    fn sep(&mut self) -> R<()> {
        if !self.skip() {
            return Err(err("R_CONTROL_SYNTAX", self.at()));
        }
        Ok(())
    }
    fn scalar(&mut self, named_only: bool) -> R<Scalar> {
        let t = self
            .p
            .peek()
            .cloned()
            .ok_or_else(|| err("R_CONTROL_PREDICATE", self.at()))?;
        let v = match t.kind {
            Tok::Name(n) if !RESERVED.contains(&n.as_str()) => Scalar::Named(n, t.span),
            Tok::Num(v) if !named_only => Scalar::Literal(v, t.span),
            _ => return Err(err("R_CONTROL_PREDICATE", t.span)),
        };
        self.p.next()?;
        Ok(v)
    }
    fn max(&mut self) -> R<u64> {
        let t = self
            .p
            .peek()
            .ok_or_else(|| err("R_CONTROL_MAX", self.at()))?;
        let raw = &self.source[t.span.start..t.span.end];
        if !matches!(t.kind, Tok::Num(_))
            || raw.is_empty()
            || !raw.bytes().all(|b| b.is_ascii_digit())
            || (raw.len() > 1 && raw.starts_with('0'))
        {
            return Err(err("R_CONTROL_MAX", t.span));
        }
        let v = raw.parse().map_err(|_| err("R_CONTROL_MAX", t.span))?;
        self.p.next()?;
        Ok(v)
    }
    fn header_name(&mut self) -> R<NameSpan> {
        let at = self.at();
        let t = self.p.peek().ok_or_else(|| err("R_FUNCTION_SYNTAX", at))?;
        let Tok::Name(n) = &t.kind else {
            return Err(err("R_FUNCTION_SYNTAX", at));
        };
        if !crate::identifier(n) || RESERVED.contains(&n.as_str()) {
            return Err(err("R_FUNCTION_NAME", at));
        }
        let n = n.clone();
        self.p.next()?;
        Ok((n, at))
    }
    fn program(&mut self) -> R<(Vec<Definition>, Vec<Ast>)> {
        let mut defs: Vec<Definition> = Vec::new();
        self.skip();
        while self.keyword("function") {
            let start = self.at();
            if self.statements >= 512 {
                return Err(err("R_STATEMENT_LIMIT", start));
            }
            self.statements += 1;
            self.p.next()?;
            let result = self.header_name()?;
            self.punctuation(&Tok::Eq, "R_FUNCTION_SYNTAX")?;
            let name = self.header_name()?;
            if defs.iter().any(|d| d.name.0 == name.0) {
                return Err(err("R_FUNCTION_NAME", name.1));
            }
            self.punctuation(&Tok::LP, "R_FUNCTION_SYNTAX")?;
            let mut formals: Vec<NameSpan> = Vec::new();
            loop {
                let f = self.header_name()?;
                if f.0 == result.0 || formals.iter().any(|n| n.0 == f.0) {
                    return Err(err("R_FUNCTION_NAME", f.1));
                }
                if formals.len() == 8 {
                    return Err(err("R_FUNCTION_ARITY", f.1));
                }
                formals.push(f);
                if self.p.eat(&Tok::Comma).is_none() {
                    break;
                }
            }
            self.punctuation(&Tok::RP, "R_FUNCTION_SYNTAX")?;
            self.sep()?;
            let body = self.block(0, Some("end"))?;
            let end = self.take_keyword("end")?;
            if self.p.peek().is_some() {
                self.sep()?;
            }
            defs.push(Definition {
                name,
                result,
                formals,
                body,
                span: Span {
                    start: start.start,
                    end: end.end,
                },
            });
        }
        Ok((defs, self.block(0, None)?))
    }
    fn block(&mut self, depth: usize, stop: Option<&str>) -> R<Vec<Ast>> {
        let mut nodes = Vec::new();
        let mut region = Vec::new();
        self.skip();
        loop {
            if self.p.peek().is_none() {
                if stop.is_some() {
                    return Err(err("R_CONTROL_SYNTAX", self.at()));
                }
                break;
            }
            if stop.is_some_and(|w| self.keyword(w)) {
                break;
            }
            let at = self.at();
            if self.statements >= 512 {
                return Err(err("R_STATEMENT_LIMIT", at));
            }
            self.statements += 1;
            if self.keyword("if") || self.keyword("repeat") {
                if depth >= 32 {
                    return Err(err("R_CONTROL_DEPTH", at));
                }
                if !region.is_empty() {
                    nodes.push(Ast::Region(std::mem::take(&mut region)));
                }
                if self.keyword("if") {
                    self.p.next()?;
                    if !self.keyword("lt") {
                        return Err(err("R_CONTROL_PREDICATE", self.at()));
                    }
                    self.p.next()?;
                    self.punctuation(&Tok::LP, "R_CONTROL_PREDICATE")?;
                    let left = self.scalar(false)?;
                    self.punctuation(&Tok::Comma, "R_CONTROL_PREDICATE")?;
                    let right = self.scalar(false)?;
                    self.punctuation(&Tok::RP, "R_CONTROL_PREDICATE")?;
                    self.sep()?;
                    let yes = self.block(depth + 1, Some("else"))?;
                    self.take_keyword("else")?;
                    self.sep()?;
                    let no = self.block(depth + 1, Some("end"))?;
                    let end = self.take_keyword("end")?;
                    nodes.push(Ast::If {
                        left,
                        right,
                        yes,
                        no,
                        span: Span {
                            start: at.start,
                            end: end.end,
                        },
                    });
                } else {
                    self.p.next()?;
                    self.punctuation(&Tok::LP, "R_CONTROL_SYNTAX")?;
                    let count = self.scalar(true)?;
                    self.punctuation(&Tok::Comma, "R_CONTROL_SYNTAX")?;
                    let max = self.max()?;
                    self.punctuation(&Tok::RP, "R_CONTROL_SYNTAX")?;
                    self.sep()?;
                    let body = self.block(depth + 1, Some("end"))?;
                    let end = self.take_keyword("end")?;
                    nodes.push(Ast::Repeat {
                        count,
                        max,
                        body,
                        span: Span {
                            start: at.start,
                            end: end.end,
                        },
                    });
                }
            } else {
                if let Some(Token {
                    kind: Tok::Name(n),
                    span,
                }) = self.p.peek()
                {
                    if matches!(n.as_str(), "else" | "end") {
                        return Err(err("R_CONTROL_SYNTAX", *span));
                    }
                    if RESERVED.contains(&n.as_str()) {
                        return Err(err(
                            if n == "function" {
                                "R_FUNCTION_SYNTAX"
                            } else {
                                "R_CONTROL_UNSUPPORTED"
                            },
                            *span,
                        ));
                    }
                }
                let (stmt, target) = self.p.assignment()?;
                if let ExprKind::Apply(name, args) = &stmt.expr.kind
                    && name == "call"
                {
                    if args.len() < 2 {
                        return Err(err("R_FUNCTION_CALL", stmt.expr.span));
                    }
                    let mut names = Vec::with_capacity(args.len());
                    for a in args {
                        let at = match a {
                            Arg::All(s) | Arg::End(s) => *s,
                            Arg::Range(q) => q.span,
                            Arg::Expr(e) => e.span,
                        };
                        let Arg::Expr(Expr {
                            kind: ExprKind::Name(n),
                            ..
                        }) = a
                        else {
                            return Err(err("R_FUNCTION_CALL", at));
                        };
                        if !crate::identifier(n) || RESERVED.contains(&n.as_str()) {
                            return Err(err("R_FUNCTION_CALL", at));
                        }
                        names.push((n.clone(), at));
                    }
                    if !region.is_empty() {
                        nodes.push(Ast::Region(std::mem::take(&mut region)));
                    }
                    let callee = names.remove(0);
                    let rhs = stmt.expr.span;
                    nodes.push(Ast::Call(CallSite {
                        target: (stmt.name, target),
                        callee,
                        args: names,
                        rhs,
                        span: Span {
                            start: target.start,
                            end: rhs.end,
                        },
                    }));
                } else {
                    if let Some(at) = nested_call(&stmt.expr) {
                        return Err(err("R_FUNCTION_CALL", at));
                    }
                    region.push((stmt, target));
                }
            }
            // Delimiters before stopping keywords are mandatory. Only top EOF
            // may omit the final separator.
            if self.p.peek().is_none() && stop.is_none() {
                break;
            }
            self.sep()?;
        }
        if !region.is_empty() {
            nodes.push(Ast::Region(region));
        }
        if nodes.is_empty() {
            return Err(err(
                if stop.is_some() {
                    "R_CONTROL_SYNTAX"
                } else {
                    "R_EMPTY_SOURCE"
                },
                self.at(),
            ));
        }
        Ok(nodes)
    }
}

fn nested_call_arg(a: &Arg) -> Option<Span> {
    match a {
        Arg::Expr(e) => nested_call(e),
        Arg::Range(q) => nested_call_arg(&q.first)
            .or_else(|| q.step.as_ref().and_then(nested_call_arg))
            .or_else(|| nested_call_arg(&q.last)),
        _ => None,
    }
}
fn nested_call(e: &Expr) -> Option<Span> {
    if let ExprKind::Apply(n, args) = &e.kind {
        if n == "call" {
            return Some(e.span);
        }
        return args.iter().find_map(nested_call_arg);
    }
    match &e.kind {
        ExprKind::Group(inner) => nested_call(inner),
        ExprKind::IndexedAssign { args, rhs, .. } => args
            .iter()
            .find_map(nested_call_arg)
            .or_else(|| nested_call(rhs)),
        ExprKind::Infix(first, tail) => {
            nested_call(first).or_else(|| tail.iter().find_map(|(_, _, e)| nested_call(e)))
        }
        _ => None,
    }
}
pub(super) fn structured_tokens(tokens: &[Token]) -> bool {
    let mut start = true;
    for (i, t) in tokens.iter().enumerate() {
        if start && matches!(&t.kind,Tok::Name(n) if RESERVED.contains(&n.as_str())) {
            return true;
        }
        if matches!(&t.kind, Tok::Name(n) if n=="call")
            && matches!(tokens.get(i + 1).map(|t| &t.kind), Some(Tok::LP))
        {
            return true;
        }
        start = matches!(t.kind, Tok::Nl | Tok::Semi);
    }
    false
}

// All graph edges are collected once; lexical DFS does not expand a DAG.
type CallEdge = (String, Span, Span, usize, bool);
type FunctionGraph = (BTreeMap<String, usize>, Vec<bool>, Vec<usize>);
fn edges(ast: &[Ast], possible: bool, out: &mut Vec<CallEdge>) {
    for n in ast {
        match n {
            Ast::Call(c) => out.push((
                c.callee.0.clone(),
                c.callee.1,
                c.rhs,
                c.args.len(),
                possible,
            )),
            Ast::If { yes, no, .. } => {
                edges(yes, possible, out);
                edges(no, possible, out);
            }
            Ast::Repeat { max, body, .. } => edges(body, possible && *max != 0, out),
            Ast::Region(_) => {}
        }
    }
}
fn function_graph(defs: &[Definition], top: &[Ast]) -> O<FunctionGraph> {
    let ids: BTreeMap<_, _> = defs
        .iter()
        .enumerate()
        .map(|(i, d)| (d.name.0.clone(), i))
        .collect();
    let mut lists: Vec<Vec<CallEdge>> = Vec::with_capacity(defs.len() + 1);
    for d in defs {
        let mut e = Vec::new();
        edges(&d.body, true, &mut e);
        lists.push(e);
    }
    let mut e = Vec::new();
    edges(top, true, &mut e);
    lists.push(e);
    for (n, at, rhs, arity, _) in lists.iter().flatten() {
        let id = *ids
            .get(n)
            .ok_or_else(|| ctl_error("R_FUNCTION_UNDEFINED", *at))?;
        if *arity != defs[id].formals.len() {
            return Err(ctl_error("R_FUNCTION_ARITY", *rhs));
        }
    }
    let mut state = vec![0u8; defs.len()];
    let mut order = Vec::new();
    for i in 0..defs.len() {
        if state[i] != 0 {
            continue;
        }
        state[i] = 1;
        let mut stack = vec![(i, 0usize)];
        while let Some((id, next)) = stack.last_mut() {
            if let Some((n, at, ..)) = lists[*id].get(*next) {
                *next += 1;
                let child = ids[n];
                if state[child] == 1 {
                    return Err(ctl_error("R_FUNCTION_RECURSION", *at));
                }
                if state[child] == 0 {
                    state[child] = 1;
                    stack.push((child, 0));
                }
            } else {
                state[*id] = 2;
                order.push(*id);
                stack.pop();
            }
        }
    }
    let mut reachable = vec![false; defs.len()];
    let mut live = reachable.clone();
    for (n, _, _, _, p) in &lists[defs.len()] {
        reachable[ids[n]] = true;
        live[ids[n]] |= *p;
    }
    for &i in order.iter().rev() {
        let (r, l) = (reachable[i], live[i]);
        for (n, _, _, _, p) in &lists[i] {
            let child = ids[n];
            reachable[child] |= r;
            live[child] |= l && *p;
        }
    }
    for (i, d) in defs.iter().enumerate() {
        if !reachable[i] {
            return Err(ctl_error("R_FUNCTION_UNUSED", d.name.1));
        }
    }
    // Bound the recursive compiler's lexical stack without expanding the DAG.
    // Determine the first intrinsic crossing in the same source traversal.
    let mut depths = vec![Ok(0usize); defs.len()];
    fn depth(
        ast: &[Ast],
        ids: &BTreeMap<String, usize>,
        done: &[Result<usize, Span>],
    ) -> Result<usize, Span> {
        let mut d = 0;
        for n in ast {
            let (child, at) = match n {
                Ast::Call(site) => (
                    done[ids[&site.callee.0]]?,
                    Span {
                        start: site.rhs.start,
                        end: site.rhs.start + 4,
                    },
                ),
                Ast::If { yes, no, span, .. } => (
                    depth(yes, ids, done)?.max(depth(no, ids, done)?),
                    Span {
                        start: span.start,
                        end: span.start + 2,
                    },
                ),
                Ast::Repeat { body, span, .. } => (
                    depth(body, ids, done)?,
                    Span {
                        start: span.start,
                        end: span.start + 6,
                    },
                ),
                Ast::Region(_) => continue,
            };
            if child >= 32 {
                return Err(at);
            }
            d = d.max(child + 1);
        }
        Ok(d)
    }
    for &i in &order {
        depths[i] = depth(&defs[i].body, &ids, &depths);
    }
    depth(top, &ids, &depths).map_err(|at| ctl_error("R_CONTROL_DEPTH", at))?;
    Ok((ids, live, order))
}
struct TypedBlock {
    nodes: Vec<Node>,
    end: Specs,
    writes: BTreeSet<String>,
    work: u128,
    kernels: u128,
    two_sources: bool,
    depth: usize,
    call_depth: usize,
    // owner proof populated after compilation, before body import
}
struct FunctionPlan {
    name: NameSpan,
    result: NameSpan,
    formals: Vec<NameSpan>,
    signature: Specs,
    body: TypedBlock,
    span: Span,
    summary: FunctionSummary,
    final_owner: OwnerProof,
    possible: bool,
}
#[derive(Default, Clone, Copy)]
struct FunctionSummary {
    bytes: u128,
    slots: u128,
    formal: Option<usize>,
    result_bytes: u128,
    result_backing: u64,
}
enum Node {
    Call {
        site: Arc<CallSite>,
        id: usize,
        owner: OwnerProof,
    },
    Region {
        region: VerifiedNativeRegion,
        span: Span,
        ops: NativeOperationQuote,
        owner: OwnerProof,
    },
    If {
        left: Scalar,
        right: Scalar,
        yes: TypedBlock,
        no: TypedBlock,
        span: Span,
        owner: OwnerProof,
    },
    Repeat {
        count: Scalar,
        max: u64,
        body: TypedBlock,
        span: Span,
        owner: OwnerProof,
        carry: OwnerProof,
    },
}
impl Node {
    fn span(&self) -> Span {
        match self {
            Self::Call { site, .. } => site.span,
            Self::Region { span, .. } | Self::If { span, .. } | Self::Repeat { span, .. } => *span,
        }
    }
}
fn ctl_error(code: &'static str, span: Span) -> CalcDiagnostic {
    from_failure(err(code, span), "compile")
}
fn resource(span: Span) -> CalcDiagnostic {
    ctl_error("R_CONTROL_RESOURCE", span)
}
fn scalar_proof(s: &Scalar, env: &Specs) -> O<()> {
    if let Scalar::Named(n, at) = s {
        let a = &env
            .get(n)
            .ok_or_else(|| ctl_error("R_UNKNOWN_NAME", *at))?
            .0;
        if !native_layout::canonical(a.layout.expect("dense control signature"))
            || !matches!(a.desc.shape.axes(), [] | [1, 1])
        {
            return Err(ctl_error("R_CONTROL_SCALAR", *at));
        }
    }
    Ok(())
}
fn same_specs(a: &Specs, b: &Specs) -> bool {
    a.iter().zip(b).all(|((_, (a, _)), (_, (b, _)))| a == b)
}
fn checked_join(a: &Specs, b: &Specs, span: Span, carry: bool) -> O<()> {
    if !a.keys().eq(b.keys()) {
        return Err(ctl_error(
            if carry {
                "R_CONTROL_CARRY_NAMES"
            } else {
                "R_CONTROL_JOIN_NAMES"
            },
            span,
        ));
    }
    if !same_specs(a, b) {
        return Err(ctl_error(
            if carry {
                "R_CONTROL_CARRY_LAYOUT"
            } else {
                "R_CONTROL_JOIN_LAYOUT"
            },
            span,
        ));
    }
    Ok(())
}
struct CompileTree {
    source: Arc<str>,
    digest: [u8; 32],
    l: Limits,
    frozen: BTreeSet<String>,
    inst: usize,
    binds: usize,
    last: Option<String>,
    array: bool,
    ids: BTreeMap<String, usize>,
    live: Vec<bool>,
    defs: Vec<Option<Definition>>,
    functions: Vec<Option<FunctionPlan>>,
    gemm_profile: GemmProfile,
}
#[cfg(test)]
type FunctionCompileProbe = Box<dyn FnMut(usize, Span)>;
#[cfg(test)]
thread_local! {static FUNCTION_COMPILE_PROBE:std::cell::RefCell<Option<FunctionCompileProbe>>=std::cell::RefCell::new(None);}
#[cfg(test)]
#[allow(dead_code)]
pub(in crate::runtime_foundation::views_runtime) fn set_function_compile_probe(
    p: Option<FunctionCompileProbe>,
) {
    FUNCTION_COMPILE_PROBE.with(|s| *s.borrow_mut() = p);
}
impl CompileTree {
    fn block(&mut self, ast: Vec<Ast>, mut env: Specs, possible: bool) -> O<TypedBlock> {
        let mut nodes = Vec::with_capacity(ast.len());
        let mut writes = BTreeSet::new();
        let (mut work, mut kernels) = (0u128, 0u128);
        let mut gemm = false;
        let (mut depth, mut call_depth) = (0usize, 0usize);
        for item in ast {
            let (node, w, k, g) = match item {
                Ast::Call(site) => {
                    if self.frozen.contains(&site.target.0) {
                        return Err(ctl_error("R_CONTROL_FROZEN_BINDING", site.target.1));
                    }
                    let id = self.ids[&site.callee.0];
                    let actual: Vec<_> = site
                        .args
                        .iter()
                        .map(|(n, at)| {
                            env.get(n)
                                .map(|(s, _)| *s)
                                .ok_or_else(|| ctl_error("R_UNKNOWN_NAME", *at))
                        })
                        .collect::<O<_>>()?;
                    if self.functions[id].is_none() {
                        let def = self.defs[id].take().expect("acyclic unique definition");
                        let signature: Specs = def
                            .formals
                            .iter()
                            .zip(&actual)
                            .map(|((n, at), spec)| (n.clone(), (*spec, *at)))
                            .collect();
                        let frozen = std::mem::take(&mut self.frozen);
                        let last = self.last.take();
                        #[cfg(test)]
                        FUNCTION_COMPILE_PROBE.with(|s| {
                            if let Some(p) = s.borrow_mut().as_mut() {
                                p(id, def.span);
                            }
                        });
                        let body = self.block(def.body, signature.clone(), self.live[id])?;
                        self.frozen = frozen;
                        self.last = last;
                        if !body.end.contains_key(&def.result.0) {
                            return Err(ctl_error("R_FUNCTION_RETURN", def.result.1));
                        }
                        self.functions[id] = Some(FunctionPlan {
                            name: def.name,
                            result: def.result,
                            formals: def.formals,
                            signature,
                            body,
                            span: def.span,
                            summary: FunctionSummary::default(),
                            final_owner: OwnerProof::default(),
                            possible: self.live[id],
                        });
                    }
                    let f = self.functions[id].as_ref().expect("compiled");
                    for ((n, _), (spec, (_, at))) in
                        f.formals.iter().zip(actual.iter().zip(&site.args))
                    {
                        if f.signature[n].0 != *spec {
                            return Err(ctl_error("R_FUNCTION_SIGNATURE", *at));
                        }
                    }
                    let d = 1 + f.body.depth;
                    if d > 32 {
                        return Err(ctl_error(
                            "R_CONTROL_DEPTH",
                            Span {
                                start: site.rhs.start,
                                end: site.rhs.start + 4,
                            },
                        ));
                    }
                    depth = depth.max(d);
                    call_depth = call_depth.max(1 + f.body.call_depth);
                    let w = if possible {
                        f.body
                            .work
                            .checked_add(2)
                            .ok_or_else(|| resource(site.span))?
                    } else {
                        0
                    };
                    let k = if possible { f.body.kernels } else { 0 };
                    let g = possible && f.body.two_sources;
                    env.insert(site.target.0.clone(), (f.body.end[&f.result.0].0, site.rhs));
                    if env.len() > 128 {
                        return Err(ctl_error("R_BINDINGS", ROOT));
                    }
                    self.binds += 1;
                    if self.binds > 512 {
                        return Err(ctl_error("R_STATEMENT_LIMIT", site.span));
                    }
                    writes.insert(site.target.0.clone());
                    self.last = Some(site.target.0.clone());
                    (
                        Node::Call {
                            site: Arc::new(site),
                            id,
                            owner: OwnerProof::default(),
                        },
                        w,
                        k,
                        g,
                    )
                }
                Ast::Region(stmts) => {
                    let first = stmts.first().expect("nonempty parsed region").1;
                    let last = stmts.last().expect("nonempty parsed region").0.expr.span;
                    let span = Span {
                        start: first.start,
                        end: last.end,
                    };
                    let mut syntax = Vec::with_capacity(stmts.len());
                    let mut origins = Vec::with_capacity(stmts.len());
                    for (stmt, target) in stmts {
                        if self.frozen.contains(&stmt.name) {
                            return Err(ctl_error("R_CONTROL_FROZEN_BINDING", target));
                        }
                        writes.insert(stmt.name.clone());
                        self.last = Some(stmt.name.clone());
                        origins.push(match &stmt.expr.kind {
                            ExprKind::IndexedAssign { lhs, .. } => *lhs,
                            _ => stmt.expr.span,
                        });
                        syntax.push(stmt);
                    }
                    let inputs = env
                        .iter()
                        .map(|(n, (spec, _))| (n.clone(), *spec))
                        .collect();
                    let plan = compile_native_region(
                        self.source.clone(),
                        self.digest,
                        syntax,
                        inputs,
                        self.l,
                        NativeBindingPolicy::SessionMutable,
                        self.gemm_profile,
                        false,
                    )
                    .map_err(|f| from_failure(f, "compile"))?;
                    verify_compiler_witness(&plan).map_err(|f| from_failure(f, "compile"))?;
                    let estimate = verify_signature_version(&plan, &plan.inputs, self.l, 10)
                        .map_err(|f| from_failure(f, "compile"))?;
                    self.inst = self
                        .inst
                        .checked_add(plan.inst.len())
                        .ok_or_else(|| resource(span))?;
                    self.binds = self
                        .binds
                        .checked_add(plan.binds.len())
                        .ok_or_else(|| resource(span))?;
                    if self.inst > 4096 {
                        return Err(ctl_error("R_REGISTER_LIMIT", span));
                    }
                    if self.binds > 512 {
                        return Err(ctl_error("R_STATEMENT_LIMIT", span));
                    }
                    for ((n, r), at) in plan.binds.iter().zip(origins) {
                        let i = &plan.inst[*r];
                        env.insert(
                            n.clone(),
                            (
                                NativeInputSpec {
                                    desc: i.desc,
                                    layout: i.native_layout,
                                },
                                at,
                            ),
                        );
                    }
                    self.array |= plan.inst.iter().any(|i| {
                        matches!(
                            i.op,
                            Op::ArrayTransform { .. }
                                | Op::NativeIndex { .. }
                                | Op::NativeIndexAssign { .. }
                                | Op::NativeDynamicIndex { .. }
                        ) || matches!(
                            i.op,
                            Op::NativeLiteral { .. }
                                | Op::NativeFill { .. }
                                | Op::NativeBinary { .. }
                        ) && i.desc.shape.axes().len() != 2
                    });
                    let ops = if possible {
                        quote_native_plan_ops(&plan)?
                    } else {
                        NativeOperationQuote::default()
                    };
                    let (w, k, g) = (
                        ops.work,
                        if possible {
                            (plan.inst.len() - plan.inputs.len()) as u128
                        } else {
                            0
                        },
                        ops.two_sources,
                    );
                    (
                        Node::Region {
                            region: VerifiedNativeRegion { plan, estimate },
                            span,
                            ops,
                            owner: OwnerProof::default(),
                        },
                        w,
                        k,
                        g,
                    )
                }
                Ast::If {
                    left,
                    right,
                    yes,
                    no,
                    span,
                } => {
                    scalar_proof(&left, &env)?;
                    scalar_proof(&right, &env)?;
                    let yes = self.block(yes, env.clone(), possible)?;
                    let no = self.block(no, env.clone(), possible)?;
                    let d = 1 + yes.depth.max(no.depth);
                    if d > 32 {
                        return Err(ctl_error(
                            "R_CONTROL_DEPTH",
                            Span {
                                start: span.start,
                                end: span.start + 2,
                            },
                        ));
                    }
                    depth = depth.max(d);
                    call_depth = call_depth.max(yes.call_depth.max(no.call_depth));
                    checked_join(&yes.end, &no.end, span, false)?;
                    // Latest syntactic declaration is in else where present.
                    env = yes.end.clone();
                    for name in &no.writes {
                        env.insert(name.clone(), no.end[name]);
                    }
                    writes.extend(yes.writes.iter().cloned());
                    writes.extend(no.writes.iter().cloned());
                    let w = if possible {
                        (1 + left.reads() + right.reads())
                            .checked_add(yes.work.max(no.work))
                            .ok_or_else(|| resource(span))?
                    } else {
                        0
                    };
                    let k = yes.kernels.max(no.kernels);
                    let g = yes.two_sources || no.two_sources;
                    (
                        Node::If {
                            left,
                            right,
                            yes,
                            no,
                            span,
                            owner: OwnerProof::default(),
                        },
                        w,
                        k,
                        g,
                    )
                }
                Ast::Repeat {
                    count,
                    max,
                    body,
                    span,
                } => {
                    scalar_proof(&count, &env)?;
                    let body = self.block(body, env.clone(), possible && max != 0)?;
                    let d = 1 + body.depth;
                    if d > 32 {
                        return Err(ctl_error(
                            "R_CONTROL_DEPTH",
                            Span {
                                start: span.start,
                                end: span.start + 6,
                            },
                        ));
                    }
                    depth = depth.max(d);
                    call_depth = call_depth.max(body.call_depth);
                    checked_join(&env, &body.end, span, true)?;
                    env = body.end.clone();
                    writes.extend(body.writes.iter().cloned());
                    let w = if possible {
                        body.work
                            .checked_add(1)
                            .and_then(|x| x.checked_mul(max as u128))
                            .and_then(|x| x.checked_add(2))
                            .ok_or_else(|| resource(span))?
                    } else {
                        0
                    };
                    let k = body
                        .kernels
                        .checked_mul(max as u128)
                        .ok_or_else(|| resource(span))?;
                    let g = max != 0 && body.two_sources;
                    (
                        Node::Repeat {
                            count,
                            max,
                            body,
                            span,
                            owner: OwnerProof::default(),
                            carry: OwnerProof::default(),
                        },
                        w,
                        k,
                        g,
                    )
                }
            };
            work = work.checked_add(w).ok_or_else(|| resource(node.span()))?;
            kernels = kernels
                .checked_add(k)
                .ok_or_else(|| resource(node.span()))?;
            if kernels > usize::MAX as u128 {
                return Err(resource(node.span()));
            }
            gemm |= g;
            nodes.push(node);
        }
        Ok(TypedBlock {
            nodes,
            end: env,
            writes,
            work,
            kernels,
            two_sources: gemm,
            depth,
            call_depth,
        })
    }
}

// Symbolic owner proof independent of numerical contents. Class identifiers
// explicitly do not require physically distinct owners.
#[derive(Clone)]
struct Class {
    id: usize,
    bytes: u128,
    backing: u64,
    root: Option<String>,
    physical_slots: u128,
}
type Classes = BTreeMap<String, Class>;
struct PairClasses {
    bundle: usize,
    components: [Class; 2],
}
// QR-only transient owner proof metadata. Pair vector capacity is
// checked separately; this fixed role covers its actual local classes,
// expansion borrows and owner-map iterator, without enlarging Class.
const QR_PAIR_ANALYSIS_ROLE: usize = std::mem::size_of::<Vec<PairClasses>>()
    + 3 * std::mem::size_of::<Class>()
    + std::mem::size_of::<PairClasses>()
    + std::mem::size_of::<&[PairClasses]>()
    + std::mem::size_of::<&[Class]>()
    + std::mem::size_of::<BTreeMap<usize, (u128, u128)>>()
    + std::mem::size_of::<(usize, (u128, u128))>()
    + std::mem::size_of::<(u128, u128)>()
    + 2 * std::mem::size_of::<u128>()
    + std::mem::size_of::<usize>();
// Additional actual root table/header, local component selector and admission iteration.
const COMPLEX_ROOT_PAIR_ROLE: usize = QR_PAIR_ANALYSIS_ROLE
    + std::mem::size_of::<Vec<PairClasses>>()
    + 2 * std::mem::size_of::<
        std::collections::btree_map::Iter<'static, String, (NativeInputSpec, Span)>,
    >()
    + std::mem::size_of::<String>()
    + std::mem::size_of::<[Class; 2]>()
    + 3 * std::mem::size_of::<usize>()
    + std::mem::size_of::<u64>()
    + std::mem::size_of::<&mut BTreeMap<usize, (u128, u128)>>()
    + std::mem::size_of::<&Vec<PairClasses>>()
    + std::mem::size_of::<&[PairClasses]>()
    + std::mem::size_of::<
        std::iter::Chain<
            std::slice::Iter<'static, PairClasses>,
            std::slice::Iter<'static, PairClasses>,
        >,
    >()
    + std::mem::size_of::<std::collections::btree_map::Values<'static, String, Class>>();
// One additional distinct physical row per imported pair beyond the
// existing root-map row estimate. Use the existing 1024-byte conservative
// per-name map-entry convention, plus the actual PairClasses and root names.
const COMPLEX_ROOT_PAIR_ROW_BYTES: u64 = std::mem::size_of::<PairClasses>() as u64 + 100 + 1024;
enum OwnerScope<'a> {
    Root(&'a Session),
    Formal {
        caller: &'a Session,
        site: &'a CallSite,
        formals: &'a [NameSpan],
    },
}
impl OwnerScope<'_> {
    fn lookup(&self, n: &str) -> Option<&Arc<Value>> {
        match self {
            Self::Root(base) => base.bindings.get(n),
            Self::Formal {
                caller,
                site,
                formals,
            } => {
                let i = formals.iter().position(|(f, _)| f == n)?;
                caller.bindings.get(&site.args[i].0)
            }
        }
    }
}
#[derive(Default)]
struct OwnerProof(Vec<(String, String, Option<String>)>);
impl OwnerProof {
    fn new(classes: &Classes) -> Self {
        let mut first = BTreeMap::<usize, String>::new();
        Self(
            classes
                .iter()
                .filter_map(|(n, c)| {
                    let rep = first.entry(c.id).or_insert_with(|| n.clone());
                    (n != rep || c.root.is_some()).then(|| (n.clone(), rep.clone(), c.root.clone()))
                })
                .collect(),
        )
    }
    fn check(&self, stage: &Session, scope: OwnerScope<'_>, at: Span, k: usize) -> O<()> {
        let bad = || {
            let mut d = from_failure(err("R_CONTROL_PROOF", at), "execute");
            d.kernels_started = k;
            d
        };
        fn same_owner(a: &Value, b: &Value) -> bool {
            match (a, b) {
                (Value::TrackedCsc(_, a), Value::TrackedCsc(_, b)) => a.same_owner(b),
                (Value::TrackedLu(_, a), Value::TrackedLu(_, b)) => a.same_owner(b),
                (Value::TrackedDenseLu(_, a), Value::TrackedDenseLu(_, b)) => a.same_owner(b),
                (Value::TrackedDenseChol(_, a), Value::TrackedDenseChol(_, b)) => a.same_owner(b),
                (Value::TrackedDenseQr(_, a), Value::TrackedDenseQr(_, b)) => a.same_owner(b),
                (Value::TrackedDenseQrRanked(_, a), Value::TrackedDenseQrRanked(_, b)) => {
                    a.same_owner(b)
                }
                (Value::TrackedQrResult(_, a), Value::TrackedQrResult(_, b)) => a.same_owner(b),
                (Value::TrackedDenseQrCod(_, a), Value::TrackedDenseQrCod(_, b)) => a.same_owner(b),
                _ if a.native_complex_owners().is_some() || b.native_complex_owners().is_some() => {
                    match (a.native_complex_owners(), b.native_complex_owners()) {
                        (Some(a), Some(b)) => a[0].same_owner(&b[0]) && a[1].same_owner(&b[1]),
                        _ => false,
                    }
                }
                _ => match (
                    a.native_parts().and_then(|(d, _)| d.tracked_f64_owner()),
                    b.native_parts().and_then(|(d, _)| d.tracked_f64_owner()),
                ) {
                    (Some(a), Some(b)) => a.same_owner(b),
                    _ => false,
                },
            }
        }
        for (n, rep, root) in &self.0 {
            let a = stage.bindings.get(n).ok_or_else(bad)?;
            let b = stage.bindings.get(rep).ok_or_else(bad)?;
            if !same_owner(a, b) {
                return Err(bad());
            }
            if let Some(r) = root {
                if let Some(marker) = r.strip_prefix('\0') {
                    let (plane, name) = if let Some(name) = marker.strip_prefix('R') {
                        (0, name)
                    } else if let Some(name) = marker.strip_prefix('I') {
                        (1, name)
                    } else {
                        return Err(bad());
                    };
                    if !crate::identifier(name) {
                        return Err(bad());
                    }
                    let root = scope
                        .lookup(name)
                        .and_then(|v| v.native_complex_owners())
                        .ok_or_else(bad)?;
                    let actual = a
                        .native_parts()
                        .and_then(|(d, _)| d.tracked_f64_owner())
                        .ok_or_else(bad)?;
                    if !actual.same_owner(&root[plane]) {
                        return Err(bad());
                    }
                } else {
                    let r = scope.lookup(r).ok_or_else(bad)?;
                    if !same_owner(a, r) {
                        return Err(bad());
                    }
                }
            }
        }
        Ok(())
    }
}
/// Source identity supplied by already checked exact-path header dedup or
/// actual initial tracked owners. No numeric data read to quote.
#[derive(Clone, Copy)]
pub(in crate::runtime_foundation) struct OwnerSeed {
    pub class: usize,
    pub bytes: u64,
}
#[derive(Clone, Copy, Default)]
pub(in crate::runtime_foundation) struct ControlQuote {
    pub work: u128,
    pub resident: u128,
    pub owners: u128,
    pub two_sources: bool,
    pub fft_pins: u8,
    pub lu_factors: usize,
    pub lu_solves: usize,
    pub lu_reservations: u32,
    pub dense_factors: DenseOpCount,
    pub dense_solves: DenseOpCount,
    pub chol_factors: DenseOpCount,
    pub chol_solves: DenseOpCount,
    pub qr_factors: DenseOpCount,
    pub qr_solves: DenseOpCount,
    pub qr_solution_calls: DenseOpCount,
    pub qr_residual_calls: DenseOpCount,
}
// Count unique exact-path classes without another temporary set or table.
fn root_pair_count(specs: &Specs, seeds: &BTreeMap<String, OwnerSeed>) -> O<usize> {
    let mut count = 0usize;
    for (name, (spec, _)) in specs {
        if spec.desc.kind != Kind::DenseC64 {
            continue;
        }
        let seed = seeds.get(name).ok_or_else(|| resource(ROOT))?;
        let mut first = true;
        for (prior, (other, _)) in specs {
            if prior == name {
                break;
            }
            let old = seeds.get(prior).ok_or_else(|| resource(ROOT))?;
            if old.class == seed.class {
                if other.desc.kind != Kind::DenseC64
                    || old.bytes != seed.bytes
                    || other.desc.shape != spec.desc.shape
                {
                    return Err(resource(ROOT));
                }
                first = false;
            }
        }
        if first {
            count = count.checked_add(1).ok_or_else(|| resource(ROOT))?;
        }
    }
    Ok(count)
}
struct OwnerAnalysis {
    roots: Classes,
    root_pairs: Vec<PairClasses>,
    next: usize,
    peak: u128,
    slots: u128,
    exclude_roots: bool,
    fft_pins: u8,
    envelope: BTreeMap<u64, u128>,
}
// OwnerAnalysis is a transient frontend role, not retained in the plan.
// The additional empty Vec header in old lanes fits the existing fixed
// compiler metadata phase; actual dynamic pair storage is priced separately.
const _: () = assert!(std::mem::size_of::<OwnerAnalysis>() <= 512);
impl OwnerAnalysis {
    fn new(specs: &Specs, seeds: &BTreeMap<String, OwnerSeed>) -> O<Self> {
        let mut first = BTreeMap::<usize, String>::new();
        let mut roots = Classes::new();
        let mut root_pairs = Vec::<PairClasses>::new();
        let pair_count = root_pair_count(specs, seeds)?;
        root_pairs
            .try_reserve_exact(pair_count)
            .map_err(|_| metadata_refusal())?;
        if root_pairs.capacity() != pair_count {
            return Err(metadata_refusal());
        }
        let mut next = seeds
            .values()
            .map(|s| s.class)
            .max()
            .map_or(Some(0), |x| x.checked_add(1))
            .ok_or_else(|| resource(ROOT))?;
        for (n, (s, _)) in specs {
            let seed = seeds.get(n).ok_or_else(|| resource(ROOT))?;
            let r = first.entry(seed.class).or_insert_with(|| n.clone()).clone();
            if s.desc.kind == Kind::DenseC64 {
                let logical = s.desc.shape.logical();
                let bytes = logical.checked_mul(8).ok_or_else(|| resource(ROOT))?;
                if seed.bytes != bytes.checked_mul(2).ok_or_else(|| resource(ROOT))? || r.len() > 48
                {
                    return Err(resource(ROOT));
                }
                if let Some(p) = root_pairs.iter().find(|p| p.bundle == seed.class) {
                    if p.components
                        .iter()
                        .any(|c| c.bytes != u128::from(bytes) || c.backing != logical)
                    {
                        return Err(resource(ROOT));
                    }
                } else {
                    let mut component = |plane: char| -> O<Class> {
                        let id = next;
                        next = next.checked_add(1).ok_or_else(|| resource(ROOT))?;
                        let mut root = String::with_capacity(r.len() + 2);
                        root.push('\0');
                        root.push(plane);
                        root.push_str(&r);
                        if root.capacity() > 50 {
                            return Err(metadata_refusal());
                        }
                        Ok(Class {
                            id,
                            bytes: u128::from(bytes),
                            backing: logical,
                            root: Some(root),
                            physical_slots: 1,
                        })
                    };
                    let components = [component('R')?, component('I')?];
                    if root_pairs.len() == root_pairs.capacity() {
                        return Err(metadata_refusal());
                    }
                    root_pairs.push(PairClasses {
                        bundle: seed.class,
                        components,
                    });
                }
                roots.insert(
                    n.clone(),
                    Class {
                        id: seed.class,
                        bytes: 0,
                        backing: 0,
                        root: Some(r),
                        physical_slots: 0,
                    },
                );
            } else {
                if root_pairs.iter().any(|p| p.bundle == seed.class) {
                    return Err(resource(ROOT));
                }
                roots.insert(
                    n.clone(),
                    Class {
                        id: seed.class,
                        bytes: seed.bytes as u128,
                        backing: s.layout.map_or(seed.bytes / 8, |l| l.backing_len),
                        root: Some(r),
                        physical_slots: if s.desc.kind == Kind::CscF64 { 3 } else { 1 },
                    },
                );
            }
        }
        let mut a = Self {
            roots,
            root_pairs,
            next,
            peak: 0,
            slots: 0,
            exclude_roots: false,
            fft_pins: 0,
            envelope: BTreeMap::new(),
        };
        for c in a
            .roots
            .values()
            .chain(a.root_pairs.iter().flat_map(|p| p.components.iter()))
        {
            let b = a.envelope.entry(c.backing).or_default();
            *b = (*b).max(c.bytes);
        }
        a.observe(a.roots.clone().values(), std::iter::empty())?;
        Ok(a)
    }
    fn formal(f: &FunctionPlan, envelope: &BTreeMap<u64, u128>) -> Self {
        let mut roots = Classes::new();
        for (id, (n, _)) in f.formals.iter().enumerate() {
            let backing = f.signature[n].0.layout.expect("dense formal").backing_len;
            let bytes = (backing as u128 * 8).max(envelope.get(&backing).copied().unwrap_or(0));
            roots.insert(
                n.clone(),
                Class {
                    id,
                    bytes,
                    backing,
                    root: Some(n.clone()),
                    physical_slots: 1,
                },
            );
        }
        Self {
            roots,
            root_pairs: Vec::new(),
            next: f.formals.len(),
            peak: 0,
            slots: 0,
            exclude_roots: true,
            fft_pins: 0,
            envelope: envelope.clone(),
        }
    }
    fn fresh(&mut self, bytes: u128, backing: u64) -> O<Class> {
        let id = self.next;
        self.next = self.next.checked_add(1).ok_or_else(|| resource(ROOT))?;
        Ok(Class {
            id,
            bytes,
            backing,
            root: None,
            physical_slots: 1,
        })
    }
    fn observe<'a>(
        &mut self,
        stage: impl Iterator<Item = &'a Class>,
        regs: impl Iterator<Item = &'a Class>,
    ) -> O<()> {
        self.observe_extra(stage, regs, 0, 0)
    }
    fn observe_extra<'a>(
        &mut self,
        stage: impl Iterator<Item = &'a Class>,
        regs: impl Iterator<Item = &'a Class>,
        extra_bytes: u128,
        extra_slots: u128,
    ) -> O<()> {
        self.observe_pairs(stage, regs, extra_bytes, extra_slots, &[])
    }
    fn observe_pairs<'a>(
        &mut self,
        stage: impl Iterator<Item = &'a Class>,
        regs: impl Iterator<Item = &'a Class>,
        extra_bytes: u128,
        extra_slots: u128,
        pairs: &[PairClasses],
    ) -> O<()> {
        let mut unique = BTreeMap::<usize, (u128, u128)>::new();
        let mut observe = |c: &Class| {
            let actual = if let Some(p) = self
                .root_pairs
                .iter()
                .chain(pairs)
                .find(|p| p.bundle == c.id)
            {
                &p.components[..]
            } else {
                std::slice::from_ref(c)
            };
            for c in actual {
                let v = unique.entry(c.id).or_insert((c.bytes, c.physical_slots));
                v.0 = v.0.max(c.bytes);
                v.1 = v.1.max(c.physical_slots);
            }
        };
        for c in self.roots.values() {
            observe(c);
        }
        for c in stage.chain(regs) {
            observe(c);
        }
        if self.exclude_roots {
            for c in self.roots.values() {
                unique.remove(&c.id);
            }
        }
        let mut b = extra_bytes;
        let mut slots = extra_slots;
        for &(bytes, physical_slots) in unique.values() {
            b = b.checked_add(bytes).ok_or_else(|| resource(ROOT))?;
            slots = slots
                .checked_add(physical_slots)
                .ok_or_else(|| resource(ROOT))?;
        }
        self.peak = self.peak.max(b);
        self.slots = self.slots.max(slots);
        Ok(())
    }
    fn join(&mut self, a: &Classes, b: &Classes) -> O<Classes> {
        let mut out = Classes::new();
        let mut pairs = BTreeMap::<(usize, usize), Class>::new();
        for (n, x) in a {
            let y = &b[n];
            let c = if x.id == y.id {
                x.clone()
            } else if let Some(c) = pairs.get(&(x.id, y.id)) {
                c.clone()
            } else {
                let bytes = x.bytes.max(y.bytes);
                let bytes = if self.exclude_roots {
                    bytes
                        .max(self.envelope.get(&x.backing).copied().unwrap_or(0))
                        .max(x.backing as u128 * 8)
                } else {
                    bytes
                };
                let c = self.fresh(bytes, x.backing)?;
                pairs.insert((x.id, y.id), c.clone());
                c
            };
            out.insert(n.clone(), c);
        }
        Ok(out)
    }
    fn block(
        &mut self,
        block: &mut TypedBlock,
        mut env: Classes,
        summaries: &[Option<FunctionSummary>],
    ) -> O<Classes> {
        for node in &mut block.nodes {
            match node {
                Node::Call { site, id, owner } => {
                    let summary = summaries[*id].expect("reverse DAG");
                    self.observe_extra(
                        env.values(),
                        std::iter::empty(),
                        summary.bytes,
                        summary.slots,
                    )?;
                    let class = if let Some(i) = summary.formal {
                        env[&site.args[i].0].clone()
                    } else {
                        // A later write may change target shape; use sealed returned layout from summary.
                        self.fresh(summary.result_bytes, summary.result_backing)?
                    };
                    env.insert(site.target.0.clone(), class);
                    self.observe(env.values(), std::iter::empty())?;
                    *owner = OwnerProof::new(&env);
                }
                Node::Region {
                    region, owner, ops, ..
                } => {
                    let plan = &region.plan;
                    let mut pairs = Vec::<PairClasses>::new();
                    let pair_count = usize::from(ops.qr_solves)
                        .checked_add(
                            plan.inst
                                .iter()
                                .filter(|i| {
                                    matches!(
                                        i.op,
                                        Op::NativeQrCodSolve { .. }
                                            | Op::NativeComplex { .. }
                                            | Op::NativeFft { .. }
                                    )
                                })
                                .count(),
                        )
                        .ok_or_else(metadata_refusal)?;
                    if pair_count != 0 {
                        pairs
                            .try_reserve_exact(pair_count)
                            .map_err(|_| metadata_refusal())?;
                        if pairs.capacity() != pair_count {
                            return Err(metadata_refusal());
                        }
                    }
                    let mut regs = Vec::<Class>::with_capacity(plan.inst.len());
                    for ins in &plan.inst {
                        let c = match ins.op {
                            Op::Input(i) => env[&plan.inputs[i].0].clone(),
                            Op::NativeIndexAssign {
                                source, ref plan, ..
                            } if plan.empty => regs[source].clone(),
                            Op::NativeIndex {
                                source, view: true, ..
                            } => regs[source].clone(),
                            Op::ArrayTransform { source, transform }
                                if !matches!(transform, ArrayTransform::Materialize) =>
                            {
                                regs[source].clone()
                            }
                            Op::NativeDenseLu(matrix) => {
                                let d = plan.inst[matrix].desc;
                                let n = d.dims().0;
                                let words = n
                                    .checked_mul(n)
                                    .and_then(|v| v.checked_add(n))
                                    .ok_or_else(|| resource(ins.span))?;
                                let mut c = self.fresh(u128::from(words) * 8, words)?;
                                c.physical_slots = 2;
                                c
                            }
                            Op::NativeDenseChol(matrix) => {
                                let d = plan.inst[matrix].desc;
                                let n = d.dims().0;
                                let words = n
                                    .checked_add(1)
                                    .and_then(|v| v.checked_mul(n))
                                    .map(|v| v / 2)
                                    .ok_or_else(|| resource(ins.span))?;
                                self.fresh(u128::from(words) * 8, words)?
                            }
                            Op::NativeDenseQr(matrix) | Op::NativeDenseQrRanked(matrix) => {
                                let d = plan.inst[matrix].desc;
                                let (m, n) = d.dims();
                                let words = m
                                    .checked_mul(n)
                                    .and_then(|v| n.checked_mul(2).and_then(|t| v.checked_add(t)))
                                    .ok_or_else(|| resource(ins.span))?;
                                let mut c = self.fresh(u128::from(words) * 8, words)?;
                                c.physical_slots = 3;
                                c
                            }
                            Op::NativeQrCodFactor {
                                matrix, capacity, ..
                            } => {
                                let n = plan.inst[matrix].desc.dims().1;
                                let words = n
                                    .checked_mul(capacity)
                                    .and_then(|x| {
                                        capacity.checked_mul(2).and_then(|z| x.checked_add(z))
                                    })
                                    .ok_or_else(|| resource(ins.span))?;
                                let mut c = self.fresh(u128::from(words) * 8, words)?;
                                c.physical_slots = if capacity == 0 { 0 } else { 3 };
                                c
                            }
                            Op::NativeDenseQrSolve { matrix, rhs, .. }
                            | Op::NativeQrCodSolve { matrix, rhs, .. } => {
                                let (m, n) = plan.inst[matrix].desc.dims();
                                let p = plan.inst[rhs].desc.dims().1;
                                let x = n.checked_mul(p).ok_or_else(|| resource(ins.span))?;
                                let sum = u128::from(match ins.op {
                                    Op::NativeQrCodSolve { cod, .. } if matches!(plan.inst[cod].op,Op::NativeQrCodFactor{capacity,..} if capacity>0) => {
                                        m.max(n)
                                    }
                                    _ => m,
                                }) + u128::from(x)
                                    + u128::from(p);
                                self.observe_pairs(env.values(), regs.iter(), sum * 8, 2, &pairs)?;
                                let mut bundle = self.fresh(0, 0)?;
                                bundle.physical_slots = 0;
                                let xc = self.fresh(u128::from(x) * 8, x)?;
                                let rc = self.fresh(u128::from(p) * 8, p)?;
                                if pairs.len() == pairs.capacity() {
                                    return Err(metadata_refusal());
                                }
                                pairs.push(PairClasses {
                                    bundle: bundle.id,
                                    components: [xc, rc],
                                });
                                bundle
                            }
                            Op::NativeComplex { real, imag } => {
                                let mut bundle = self.fresh(0, 0)?;
                                bundle.physical_slots = 0;
                                let components = [regs[real].clone(), regs[imag].clone()];
                                if pairs.len() == pairs.capacity()
                                    || components.iter().any(|c| {
                                        c.root.as_ref().is_some_and(|n| {
                                            n.capacity() > if n.starts_with('\0') { 50 } else { 48 }
                                        })
                                    })
                                {
                                    return Err(metadata_refusal());
                                }
                                pairs.push(PairClasses {
                                    bundle: bundle.id,
                                    components,
                                });
                                bundle
                            }
                            Op::NativeFft { source, .. } => {
                                let n = ins.desc.shape.logical();
                                let pins = if plan.inst[source].desc.kind == Kind::DenseC64 {
                                    let p = self
                                        .root_pairs
                                        .iter()
                                        .chain(&pairs)
                                        .find(|p| p.bundle == regs[source].id)
                                        .ok_or_else(|| resource(ins.span))?;
                                    if p.components[0].id == p.components[1].id {
                                        3
                                    } else {
                                        4
                                    }
                                } else {
                                    3
                                };
                                self.fft_pins = self.fft_pins.max(pins);
                                self.observe_pairs(
                                    env.values(),
                                    regs.iter(),
                                    u128::from(n) * 16,
                                    2,
                                    &pairs,
                                )?;
                                let mut bundle = self.fresh(0, 0)?;
                                bundle.physical_slots = 0;
                                let components = [
                                    self.fresh(u128::from(n) * 8, n)?,
                                    self.fresh(u128::from(n) * 8, n)?,
                                ];
                                if pairs.len() == pairs.capacity() {
                                    return Err(metadata_refusal());
                                }
                                pairs.push(PairClasses {
                                    bundle: bundle.id,
                                    components,
                                });
                                bundle
                            }
                            Op::NativeComplexProject { source, imag } => {
                                let p = self
                                    .root_pairs
                                    .iter()
                                    .chain(&pairs)
                                    .find(|p| p.bundle == regs[source].id)
                                    .ok_or_else(|| resource(ins.span))?;
                                p.components[usize::from(imag)].clone()
                            }
                            Op::NativeQrProject { pair, residual } => {
                                let p = pairs
                                    .iter()
                                    .find(|p| p.bundle == regs[pair].id)
                                    .ok_or_else(|| resource(ins.span))?;
                                p.components[usize::from(residual)].clone()
                            }
                            Op::NativeCscLu { matrix, policy } => {
                                let d = plan.inst[matrix].desc;
                                let ls=crate::resource_context_v1::ledger_v1::native_csc_lu_factor_lengths_v1(d.dims().0,d.nnz,policy).map_err(|_| resource(ins.span))?;
                                self.observe_pairs(
                                    env.values(),
                                    regs.iter(),
                                    ls.iter().map(|&x| u128::from(x) * 8).sum(),
                                    2,
                                    &pairs,
                                )?;
                                let n =
                                    ls[0].checked_add(ls[1]).ok_or_else(|| resource(ins.span))?;
                                let mut c = self.fresh(u128::from(n) * 8, n)?;
                                c.physical_slots = 2;
                                c
                            }
                            Op::NativeCscSolve { matrix, .. } => {
                                let d = plan.inst[matrix].desc;
                                let [n,l]=crate::resource_context_v1::ledger_v1::native_csc_lu_solve_lengths_v1(d.dims().0,d.nnz).ok_or_else(||resource(ins.span))?;
                                self.observe_pairs(
                                    env.values(),
                                    regs.iter(),
                                    (u128::from(n) + u128::from(l)) * 8,
                                    1,
                                    &pairs,
                                )?;
                                self.fresh(u128::from(n) * 8, n)?
                            }
                            _ => {
                                let n = ins.native_layout.expect("verified").backing_len;
                                self.fresh(n as u128 * 8, n)?
                            }
                        };
                        regs.push(c);
                    }
                    self.observe_pairs(env.values(), regs.iter(), 0, 0, &pairs)?;
                    for (n, r) in &plan.binds {
                        env.insert(n.clone(), regs[*r].clone());
                    }
                    *owner = OwnerProof::new(&env);
                }
                Node::If { yes, no, owner, .. } => {
                    let a = self.block(yes, env.clone(), summaries)?;
                    let b = self.block(no, env.clone(), summaries)?;
                    env = self.join(&a, &b)?;
                    *owner = OwnerProof::new(&env);
                }
                Node::Repeat {
                    max,
                    body,
                    owner,
                    carry,
                    ..
                } => {
                    if *max == 1 {
                        let a = self.block(body, env.clone(), summaries)?;
                        *carry = OwnerProof::new(&a);
                        env = self.join(&env, &a)?;
                    } else if *max >= 2 {
                        let mut closure = env.clone();
                        for n in &body.writes {
                            let c = &env[n];
                            let max = self
                                .envelope
                                .get(&c.backing)
                                .copied()
                                .unwrap_or(0)
                                .max(c.bytes.max(c.backing as u128 * 8));
                            closure.insert(n.clone(), self.fresh(max, c.backing)?);
                        }
                        self.observe(closure.values(), std::iter::empty())?;
                        self.block(body, closure.clone(), summaries)?;
                        *carry = OwnerProof::new(&closure);
                        env = closure;
                    }
                    *owner = OwnerProof::new(&env);
                }
            }
        }
        if self.exclude_roots {
            self.observe(env.values(), std::iter::empty())?;
        }
        Ok(env)
    }
}

struct SuspendedFrame {
    stage: Session,
    site: Arc<CallSite>,
    id: usize,
}
pub(in crate::runtime_foundation) struct StructuredProgram {
    tree: TypedBlock,
    functions: Vec<FunctionPlan>,
    frames: std::cell::RefCell<Vec<SuspendedFrame>>,
    initial: Specs,
    root_owner: OwnerProof,
    last: String,
    pub digest: [u8; 32],
    pub quote: ControlQuote,
    pub structured: bool,
    pub array: bool,
    frozen_inputs: bool,
    witness: [u8; 32],
    pub metadata: u64,
    gemm_profile: GemmProfile,
}
impl StructuredProgram {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::runtime_foundation::views_runtime) fn compile_profiled(
        source: &str,
        inputs: Vec<(String, NativeInputSpec)>,
        l: Limits,
        binding: NativeBindingPolicy,
        owners: &BTreeMap<String, OwnerSeed>,
        retired: u128,
        metadata_cap: u64,
        gemm_profile: GemmProfile,
    ) -> O<Self> {
        let lexical = lexical_metadata(source, metadata_cap)?;
        let tokens = lex_mode(source, true).map_err(|f| from_failure(f, "compile"))?;
        let metadata = program_metadata(&tokens, lexical, inputs.len(), metadata_cap)?;
        let structured = structured_tokens(&tokens);
        let calls = |name: &str| {
            tokens.windows(2).any(|p| {
                matches!(&p[0].kind,Tok::Name(n) if n==name) && matches!(p[1].kind, Tok::LP)
            })
        };
        let has_cod = calls("qr_cod_factor") || calls("qr_cod_solve");
        let has_complex = inputs.iter().any(|(_, s)| s.desc.kind == Kind::DenseC64)
            || ["complex", "real", "imag", "fft", "ifft"]
                .iter()
                .any(|n| calls(n));
        if has_complex
            && (structured
                || binding != NativeBindingPolicy::FreshInputsFrozen
                || gemm_profile != GemmProfile::OrdinaryF64V1
                || inputs.iter().any(|(_, s)| s.desc.kind == Kind::CscF64)
                || [
                    "dense_qr",
                    "dense_qr_ranked",
                    "dense_qr_solve",
                    "qr_cod_factor",
                    "qr_cod_solve",
                    "dense_lu",
                    "dense_solve",
                    "dense_chol",
                    "dense_chol_solve",
                    "csc_lu",
                    "csc_solve",
                    "spmv",
                ]
                .iter()
                .any(|n| calls(n)))
        {
            return Err(ctl_error("R_NATIVE_COMPLEX_SCOPE", ROOT));
        }

        if has_cod
            && (structured
                || binding != NativeBindingPolicy::FreshInputsFrozen
                || gemm_profile != GemmProfile::OrdinaryF64V1
                || inputs.iter().any(|(_, s)| s.desc.kind == Kind::CscF64)
                || [
                    "dense_qr",
                    "dense_qr_solve",
                    "dense_lu",
                    "dense_solve",
                    "dense_chol",
                    "dense_chol_solve",
                    "csc_lu",
                    "csc_solve",
                    "spmv",
                ]
                .iter()
                .any(|n| calls(n)))
        {
            return Err(ctl_error("R_NATIVE_DENSE_QR_COD_SCOPE", ROOT));
        }

        if inputs.iter().any(|(_, s)| s.desc.kind == Kind::CscF64)
            && (structured
                || binding != NativeBindingPolicy::FreshInputsFrozen
                || gemm_profile != GemmProfile::OrdinaryF64V1)
        {
            return Err(ctl_error("R_NATIVE_CSC_SCOPE", ROOT));
        }
        let (owned, digest) = own_source(source);
        let initial: Specs = inputs
            .iter()
            .map(|(n, s)| (n.clone(), (*s, ROOT)))
            .collect();
        let (mut tree, last, array, mut functions, order) = if structured {
            let (defs, ast) = ControlParser {
                p: Parser {
                    tokens,
                    at: 0,
                    native_infix: true,
                    array_args: true,
                },
                source,
                statements: 0,
            }
            .program()
            .map_err(|f| from_failure(f, "compile"))?;
            let (ids, live, order) = function_graph(&defs, &ast)?;
            let functions = (0..defs.len()).map(|_| None).collect();
            let mut c = CompileTree {
                source: owned,
                digest,
                l,
                frozen: if binding == NativeBindingPolicy::FreshInputsFrozen {
                    initial.keys().cloned().collect()
                } else {
                    BTreeSet::new()
                },
                inst: 0,
                binds: 0,
                last: None,
                array: false,
                ids,
                live,
                defs: defs.into_iter().map(Some).collect(),
                functions,
                gemm_profile,
            };
            let tree = c.block(ast, initial.clone(), true)?;
            (
                tree,
                c.last.ok_or_else(|| ctl_error("R_EMPTY_SOURCE", ROOT))?,
                c.array,
                c.functions
                    .into_iter()
                    .map(|f| f.expect("reachable"))
                    .collect::<Vec<_>>(),
                order,
            )
        } else {
            let ast = Parser {
                tokens,
                at: 0,
                native_infix: true,
                array_args: true,
            }
            .parse()
            .map_err(|f| from_failure(f, "compile"))?;
            if ast.is_empty() {
                return Err(ctl_error("R_EMPTY_SOURCE", ROOT));
            }
            let origins: Vec<_> = ast.iter().map(|s| s.expr.span).collect();
            let plan = compile_native_region(
                owned,
                digest,
                ast,
                inputs,
                l,
                binding,
                gemm_profile,
                has_cod,
            )
            .map_err(|f| {
                let mut d = from_failure(f, "compile");
                if has_cod && d.code == "R_NATIVE_DENSE_QR_SCOPE" {
                    d.code = "R_NATIVE_DENSE_QR_COD_SCOPE";
                }
                d
            })?;
            verify_compiler_witness(&plan).map_err(|f| from_failure(f, "compile"))?;
            let estimate = verify_signature_version(&plan, &plan.inputs, l, 10)
                .map_err(|f| from_failure(f, "compile"))?;
            let mut end = initial.clone();
            let mut writes = BTreeSet::new();
            for ((n, r), _) in plan.binds.iter().zip(origins) {
                let ins = &plan.inst[*r];
                // Preserve prior straight-line selected-result source span,
                // including a direct alias of an input register (ROOT).
                end.insert(
                    n.clone(),
                    (
                        NativeInputSpec {
                            desc: ins.desc,
                            layout: ins.native_layout,
                        },
                        ins.span,
                    ),
                );
                writes.insert(n.clone());
            }
            let last = plan.binds.last().expect("nonempty").0.clone();
            let array = plan.inst.iter().any(|i| {
                matches!(
                    i.op,
                    Op::ArrayTransform { .. }
                        | Op::NativeIndex { .. }
                        | Op::NativeIndexAssign { .. }
                        | Op::NativeDynamicIndex { .. }
                ) || matches!(
                    i.op,
                    Op::NativeLiteral { .. } | Op::NativeFill { .. } | Op::NativeBinary { .. }
                ) && i.desc.shape.axes().len() != 2
            });
            let ops = quote_native_plan_ops(&plan)?;
            let (work, kernels, gemm) = (
                ops.work,
                (plan.inst.len() - plan.inputs.len()) as u128,
                ops.two_sources,
            );
            let region = Node::Region {
                region: VerifiedNativeRegion { plan, estimate },
                span: ROOT,
                ops,
                owner: OwnerProof::default(),
            };
            (
                TypedBlock {
                    nodes: vec![region],
                    end,
                    writes,
                    work,
                    kernels,
                    two_sources: gemm,
                    depth: 0,
                    call_depth: 0,
                },
                last,
                array,
                Vec::new(),
                Vec::new(),
            )
        };
        let qr_count = if !structured {
            match &tree.nodes[0] {
                Node::Region { ops, region, .. } => u64::from(ops.qr_solves)
                    .checked_add(
                        region
                            .plan
                            .inst
                            .iter()
                            .filter(|i| {
                                matches!(
                                    i.op,
                                    Op::NativeQrCodSolve { .. }
                                        | Op::NativeComplex { .. }
                                        | Op::NativeFft { .. }
                                )
                            })
                            .count() as u64,
                    )
                    .ok_or_else(metadata_refusal)?,
                _ => 0,
            }
        } else {
            0
        };
        let complex_pair_count = if !structured {
            match &tree.nodes[0] {
                Node::Region { region, .. } => region
                    .plan
                    .inst
                    .iter()
                    .filter(|i| matches!(i.op, Op::NativeComplex { .. }))
                    .count() as u64,
                _ => 0,
            }
        } else {
            0
        };
        let root_pair_count = root_pair_count(&initial, owners)? as u64;
        let metadata = if root_pair_count != 0 {
            // The same root and region tables coexist, but their shared
            // expansion/observation locals are a single phase. Root markers
            // can be two bytes longer than ordinary identifier roots.
            metadata
                .checked_add(
                    qr_count
                        .checked_mul(std::mem::size_of::<PairClasses>() as u64)
                        .ok_or_else(metadata_refusal)?,
                )
                .and_then(|v| v.checked_add(complex_pair_count.checked_mul(100)?))
                .and_then(|v| {
                    v.checked_add(root_pair_count.checked_mul(COMPLEX_ROOT_PAIR_ROW_BYTES)?)
                })
                .and_then(|v| v.checked_add(COMPLEX_ROOT_PAIR_ROLE as u64))
                .filter(|v| *v <= metadata_cap)
                .ok_or_else(metadata_refusal)?
        } else if qr_count != 0 {
            metadata
                .checked_add(
                    qr_count
                        .checked_mul(std::mem::size_of::<PairClasses>() as u64)
                        .ok_or_else(metadata_refusal)?,
                )
                .and_then(|v| v.checked_add(QR_PAIR_ANALYSIS_ROLE as u64))
                .and_then(|v| v.checked_add(complex_pair_count.checked_mul(96)?))
                .filter(|v| *v <= metadata_cap)
                .ok_or_else(metadata_refusal)?
        } else {
            metadata
        };
        let mut a = OwnerAnalysis::new(&initial, owners)?;
        let root_owner = OwnerProof::new(&a.roots);
        let roots = a.roots.clone();
        let mut summaries = vec![None; functions.len()];
        for id in order {
            let f = &mut functions[id];
            if !f.possible {
                summaries[id] = Some(FunctionSummary::default());
                continue;
            }
            let mut fa = OwnerAnalysis::formal(f, &a.envelope);
            let formal_roots = fa.roots.clone();
            let end = fa.block(&mut f.body, formal_roots, &summaries)?;
            let ret = &end[&f.result.0];
            let summary = FunctionSummary {
                bytes: fa.peak,
                slots: fa.slots,
                formal: ret
                    .root
                    .as_ref()
                    .and_then(|n| f.formals.iter().position(|(f, _)| f == n)),
                result_bytes: ret.bytes,
                result_backing: ret.backing,
            };
            f.final_owner = OwnerProof::new(&end);
            f.summary = summary;
            summaries[id] = Some(summary);
        }
        a.block(&mut tree, roots, &summaries)?;
        let mut frames = Vec::new();
        frames
            .try_reserve_exact(tree.call_depth)
            .map_err(|_| metadata_refusal())?;
        let (lu_factors, lu_solves, lu_reservations) = if !structured {
            match &tree.nodes[0] {
                Node::Region { ops, .. } => (ops.lu_factors, ops.lu_solves, ops.lu_reservations),
                _ => return Err(resource(ROOT)),
            }
        } else {
            (0, 0, 0)
        };
        let (dense_factors, dense_solves) = if !structured {
            match &tree.nodes[0] {
                Node::Region { ops, .. } => (ops.dense_factors, ops.dense_solves),
                _ => return Err(resource(ROOT)),
            }
        } else {
            (0, 0)
        };
        let (chol_factors, chol_solves) = if !structured {
            match &tree.nodes[0] {
                Node::Region { ops, .. } => (ops.chol_factors, ops.chol_solves),
                _ => return Err(resource(ROOT)),
            }
        } else {
            (0, 0)
        };
        let (qr_factors, qr_solves, qr_solution_calls, qr_residual_calls) = if !structured {
            match &tree.nodes[0] {
                Node::Region { ops, .. } => (
                    ops.qr_factors,
                    ops.qr_solves,
                    ops.qr_solution_calls,
                    ops.qr_residual_calls,
                ),
                _ => return Err(resource(ROOT)),
            }
        } else {
            (0, 0, 0, 0)
        };
        let quote = ControlQuote {
            work: tree.work,
            resident: a.peak,
            owners: a.slots.checked_add(retired).ok_or_else(|| resource(ROOT))?,
            two_sources: tree.two_sources,
            fft_pins: a.fft_pins,
            lu_factors,
            lu_solves,
            lu_reservations,
            dense_factors,
            dense_solves,
            chol_factors,
            chol_solves,
            qr_factors,
            qr_solves,
            qr_solution_calls,
            qr_residual_calls,
        };
        let mut p = Self {
            tree,
            functions,
            frames: std::cell::RefCell::new(frames),
            initial,
            root_owner,
            last,
            digest,
            quote,
            structured,
            array,
            frozen_inputs: binding == NativeBindingPolicy::FreshInputsFrozen,
            witness: [0; 32],
            metadata,
            gemm_profile,
        };
        if p.retained_metadata(source.len()) > metadata as u128 {
            return Err(metadata_refusal());
        }
        p.witness = p.seal();
        Ok(p)
    }
    pub(in crate::runtime_foundation::views_runtime) fn verify_witness(&self) -> O<()> {
        if self.witness != self.seal() {
            return Err(ctl_error("R_CONTROL_PROOF", ROOT));
        }
        Ok(())
    }
    pub(in crate::runtime_foundation::views_runtime) fn input_names(
        &self,
    ) -> impl Iterator<Item = &String> {
        self.initial.keys()
    }
    pub(in crate::runtime_foundation::views_runtime) fn qr_modes(&self) -> (bool, bool) {
        let mut strict = false;
        let mut ranked = false;
        for n in &self.tree.nodes {
            if let Node::Region { region, .. } = n {
                for i in &region.plan.inst {
                    match i.op {
                        Op::NativeDenseQr(..) => strict = true,
                        Op::NativeDenseQrRanked(..) => ranked = true,
                        _ => {}
                    }
                }
            }
        }
        (strict, ranked)
    }
    pub(in crate::runtime_foundation::views_runtime) fn cod_counts(
        &self,
    ) -> O<(usize, usize, u32)> {
        let (mut f, mut s, mut pins) = (0usize, 0usize, 4u32);
        for node in &self.tree.nodes {
            if let Node::Region { region, .. } = node {
                for i in &region.plan.inst {
                    match i.op {
                        Op::NativeQrCodFactor { capacity, .. } => {
                            f = f.checked_add(1).ok_or_else(|| resource(ROOT))?;
                            if capacity > 0 {
                                pins = pins.max(7);
                            }
                        }
                        Op::NativeQrCodSolve { cod, .. } => {
                            s = s.checked_add(1).ok_or_else(|| resource(ROOT))?;
                            if matches!(region.plan.inst[cod].op,Op::NativeQrCodFactor{capacity,..} if capacity>0)
                            {
                                pins = 10;
                            } else {
                                pins = pins.max(7);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok((f, s, pins))
    }
    pub(in crate::runtime_foundation::views_runtime) fn fft_counts(&self) -> O<[usize; 2]> {
        let mut counts = [0usize; 2];
        for node in &self.tree.nodes {
            if let Node::Region { region, .. } = node {
                for ins in &region.plan.inst {
                    if let Op::NativeFft { inverse, .. } = ins.op {
                        let i = usize::from(inverse);
                        counts[i] = counts[i].checked_add(1).ok_or_else(|| resource(ROOT))?;
                    }
                }
            }
        }
        Ok(counts)
    }
    pub(in crate::runtime_foundation::views_runtime) fn complex_counts(&self) -> O<[usize; 3]> {
        let mut counts = [0usize; 3];
        for node in &self.tree.nodes {
            if let Node::Region { region, .. } = node {
                for i in &region.plan.inst {
                    let slot = match i.op {
                        Op::NativeComplex { .. } => 0,
                        Op::NativeComplexProject { imag, .. } => {
                            if imag {
                                2
                            } else {
                                1
                            }
                        }
                        _ => continue,
                    };
                    counts[slot] = counts[slot].checked_add(1).ok_or_else(|| resource(ROOT))?;
                }
            }
        }
        Ok(counts)
    }
    pub(in crate::runtime_foundation::views_runtime) fn final_specs(&self) -> &Specs {
        &self.tree.end
    }
    pub(in crate::runtime_foundation::views_runtime) fn last(&self) -> &str {
        &self.last
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(in crate::runtime_foundation) struct ControlReceipt {
    pub if_entries: u128,
    pub if_true: u128,
    pub if_false: u128,
    pub repeat_entries: u128,
    pub repeat_iterations_started: u128,
    pub repeat_iterations_completed: u128,
    pub scalar_reads: u128,
    pub work_credits: u128,
    pub work_bound_credits: u128,
    pub resident_bound_bytes: u128,
    pub owner_bound_slots: u128,
    functions: bool,
    pub call_entries: u128,
    pub call_completed: u128,
    pub max_call_depth: u128,
}
pub(in crate::runtime_foundation) fn write_control(
    out: &mut impl std::fmt::Write,
    c: Option<ControlReceipt>,
) -> std::fmt::Result {
    if let Some(c) = c {
        write!(
            out,
            r#","control":{{"if_entries":{},"if_true":{},"if_false":{},"repeat_entries":{},"repeat_iterations_started":{},"repeat_iterations_completed":{},"scalar_reads":{},"work_credits":{},"work_bound_credits":{},"resident_bound_bytes":{},"owner_bound_slots":{}"#,
            c.if_entries,
            c.if_true,
            c.if_false,
            c.repeat_entries,
            c.repeat_iterations_started,
            c.repeat_iterations_completed,
            c.scalar_reads,
            c.work_credits,
            c.work_bound_credits,
            c.resident_bound_bytes,
            c.owner_bound_slots
        )?;
        if c.functions {
            write!(
                out,
                r#","call_entries":{},"call_completed":{},"max_call_depth":{}"#,
                c.call_entries, c.call_completed, c.max_call_depth
            )?;
        }
        out.write_char('}')?;
    }
    Ok(())
}

use crate::resource_context_v1::ledger_v1::ResourceContextV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(in crate::runtime_foundation::views_runtime) enum ControlPhase {
    BeforeDispatchIf,
    AfterDispatchIf,
    BeforeDispatchRepeat,
    AfterDispatchRepeat,
    BeforeScalarRead,
    AfterScalarDebit,
    AfterScalarRead,
    BeforeIteration,
    AfterIterationDebit,
    AfterIterationComplete,
    BeforeRegion,
    AfterRegionBind,
    AfterRegionDrop,
    BeforeControlFinal,
    BeforeCallDispatch,
    AfterCallDebit,
    AfterCallPush,
    BeforeReturn,
    AfterReturnDebit,
    AfterCallPop,
}
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // Private observer fields are consumed by the independent R adapter.
pub(in crate::runtime_foundation::views_runtime) struct ControlEvent {
    pub phase: ControlPhase,
    pub node: Span,
    pub operand: Option<u8>,
    pub operand_span: Option<Span>,
    pub iteration: Option<u64>,
    pub raw_bits: Option<u64>,
    pub kernels_started: usize,
    pub call_depth: Option<u8>,
    pub function: Option<Span>,
}
#[cfg(test)]
type ControlProbe = Box<dyn FnMut(ControlEvent, &ResourceContextV1, &AtomicBool)>;
#[cfg(test)]
thread_local! {static CONTROL_PROBE:std::cell::RefCell<Option<ControlProbe>>=std::cell::RefCell::new(None);}
#[cfg(test)]
#[allow(dead_code)]
pub(in crate::runtime_foundation::views_runtime) fn set_control_probe(p: Option<ControlProbe>) {
    CONTROL_PROBE.with(|s| *s.borrow_mut() = p);
}
fn observe(e: ControlEvent, context: &ResourceContextV1, cancel: &AtomicBool) {
    #[cfg(test)]
    CONTROL_PROBE.with(|s| {
        if let Some(p) = s.borrow_mut().as_mut() {
            p(e, context, cancel)
        }
    });
    #[cfg(not(test))]
    let _ = (e, context, cancel);
}

fn runtime_proof(at: Span, k: usize) -> CalcDiagnostic {
    let mut d = from_failure(err("R_CONTROL_PROOF", at), "execute");
    d.kernels_started = k;
    d
}
fn check_specs(specs: &Specs, frame: &Session, at: Span, k: usize) -> O<()> {
    if frame.bindings.len() != specs.len() {
        return Err(runtime_proof(at, k));
    }
    for (n, (s, _)) in specs {
        let v = frame.bindings.get(n).ok_or_else(|| runtime_proof(at, k))?;
        if native_layout::actual(v, at).ok().as_ref() != Some(s) {
            return Err(runtime_proof(at, k));
        }
    }
    Ok(())
}
// Recheck live output directly against the already proven register/input
// layouts. Keep no second full signature map for every numeric region.
fn check_region_specs(plan: &Plan, frame: &Session, at: Span, k: usize) -> O<()> {
    let bad = || runtime_proof(at, k);
    if plan
        .inputs
        .iter()
        .map(|(n, _)| n)
        .chain(plan.binds.iter().map(|(n, _)| n))
        .any(|n| !frame.bindings.contains_key(n))
    {
        return Err(bad());
    }
    for (n, v) in &frame.bindings {
        let spec = if let Some((_, r)) = plan.binds.iter().rev().find(|(name, _)| name == n) {
            let i = &plan.inst[*r];
            NativeInputSpec {
                desc: i.desc,
                layout: i.native_layout,
            }
        } else {
            let i = plan
                .inputs
                .binary_search_by(|(name, _)| name.cmp(n))
                .map_err(|_| bad())?;
            plan.native_signature.as_ref().expect("native plan").specs[i]
        };
        if native_layout::actual(v, at).ok() != Some(spec) {
            return Err(bad());
        }
    }
    Ok(())
}
pub(in crate::runtime_foundation) struct ProgramExecution {
    pub stage: Session,
    pub kernels: usize,
    pub ops: NativeOperationQuote,
    pub control: Option<ControlReceipt>,
}
struct Run<'a> {
    base: &'a Session,
    functions: &'a [FunctionPlan],
    frames: Vec<SuspendedFrame>,
    l: Limits,
    context: &'a ResourceContextV1,
    job: &'a JobBudgetV1,
    cancel: &'a AtomicBool,
    stage: Session,
    k: usize,
    ops: NativeOperationQuote,
    control: ControlReceipt,
    structured: bool,
    audit: &'a mut GemmAudit,
}
impl Run<'_> {
    fn scope(&self) -> OwnerScope<'_> {
        self.frames
            .last()
            .map_or(OwnerScope::Root(self.base), |f| OwnerScope::Formal {
                caller: &f.stage,
                site: &f.site,
                formals: &self.functions[f.id].formals,
            })
    }
    fn call_event(&self, phase: ControlPhase, site: &CallSite, f: &FunctionPlan) {
        observe(
            ControlEvent {
                phase,
                node: site.span,
                operand: None,
                operand_span: None,
                iteration: None,
                raw_bits: None,
                kernels_started: self.k,
                call_depth: Some(self.frames.len() as u8),
                function: Some(f.span),
            },
            self.context,
            self.cancel,
        );
    }
    fn push_call(&mut self, site: &Arc<CallSite>, id: usize) -> O<()> {
        let functions = self.functions;
        let f = &functions[id];
        if !f.possible {
            return Err(runtime_proof(site.span, self.k));
        }
        self.call_event(ControlPhase::BeforeCallDispatch, site, f);
        self.debit()?;
        self.control.call_entries += 1;
        self.call_event(ControlPhase::AfterCallDebit, site, f);
        self.alive()?;
        let mut child = Session::default();
        for ((formal, _), (arg, _)) in f.formals.iter().zip(&site.args) {
            let value = self
                .stage
                .bindings
                .get(arg)
                .ok_or_else(|| runtime_proof(site.span, self.k))?;
            child.bindings.insert(formal.clone(), value.clone());
        }
        check_specs(&f.signature, &child, site.span, self.k)?;
        // Actual underlying allocation equality against the immutable caller.
        for ((formal, _), (arg, _)) in f.formals.iter().zip(&site.args) {
            fn owner(
                v: &Arc<Value>,
            ) -> Option<&crate::resource_context_v1::ledger_v1::TrackedF64V1> {
                v.native_parts().and_then(|(d, _)| d.tracked_f64_owner())
            }
            let a =
                owner(&child.bindings[formal]).ok_or_else(|| runtime_proof(site.span, self.k))?;
            let b =
                owner(&self.stage.bindings[arg]).ok_or_else(|| runtime_proof(site.span, self.k))?;
            if !a.same_owner(b) {
                return Err(runtime_proof(site.span, self.k));
            }
        }
        if self.frames.len() == self.frames.capacity() {
            return Err(runtime_proof(site.span, self.k));
        }
        let stage = std::mem::replace(&mut self.stage, child);
        self.frames.push(SuspendedFrame {
            stage,
            site: site.clone(),
            id,
        });
        self.control.max_call_depth = self.control.max_call_depth.max(self.frames.len() as u128);
        self.call_event(ControlPhase::AfterCallPush, site, f);
        self.alive()
    }
    fn pop_call(&mut self, site: &CallSite, id: usize, owner: &OwnerProof) -> O<()> {
        let functions = self.functions;
        let f = &functions[id];
        check_specs(&f.body.end, &self.stage, site.span, self.k)?;
        f.final_owner
            .check(&self.stage, self.scope(), site.span, self.k)?;
        self.call_event(ControlPhase::BeforeReturn, site, f);
        self.debit()?;
        self.call_event(ControlPhase::AfterReturnDebit, site, f);
        self.alive()?;
        let val = self
            .stage
            .bindings
            .remove(&f.result.0)
            .ok_or_else(|| runtime_proof(site.span, self.k))?;
        let frame = self
            .frames
            .pop()
            .ok_or_else(|| runtime_proof(site.span, self.k))?;
        if frame.id != id {
            return Err(runtime_proof(site.span, self.k));
        }
        self.stage = frame.stage;
        if native_layout::actual(&val, site.span).ok() != Some(f.body.end[&f.result.0].0) {
            return Err(runtime_proof(site.span, self.k));
        }
        self.stage.bindings.insert(site.target.0.clone(), val);
        owner.check(&self.stage, self.scope(), site.span, self.k)?;
        self.control.call_completed += 1;
        self.call_event(ControlPhase::AfterCallPop, site, f);
        self.alive()
    }

    fn event(
        &self,
        phase: ControlPhase,
        node: Span,
        operand: Option<u8>,
        iteration: Option<u64>,
        raw_bits: Option<u64>,
    ) {
        if self.structured {
            observe(
                ControlEvent {
                    phase,
                    node,
                    operand,
                    operand_span: None,
                    iteration,
                    raw_bits,
                    kernels_started: self.k,
                    call_depth: None,
                    function: None,
                },
                self.context,
                self.cancel,
            );
        }
    }
    fn alive(&self) -> O<()> {
        cancel_check(self.cancel, self.k)
    }
    fn debit(&mut self) -> O<()> {
        self.alive()?;
        self.job
            .debit_work(1, self.cancel)
            .map_err(|e| ledger(e, "execute", self.k))?;
        self.control.work_credits += 1;
        Ok(())
    }
    fn scalar_event(&self, phase: ControlPhase, node: Span, at: Span, i: u8, bits: Option<u64>) {
        if self.structured {
            observe(
                ControlEvent {
                    phase,
                    node,
                    operand: Some(i),
                    operand_span: Some(at),
                    iteration: None,
                    raw_bits: bits,
                    kernels_started: self.k,
                    call_depth: None,
                    function: None,
                },
                self.context,
                self.cancel,
            );
        }
    }
    fn scalar(&mut self, s: &Scalar, i: u8, node: Span) -> O<f64> {
        match s {
            Scalar::Literal(v, _) => Ok(*v),
            Scalar::Named(n, at) => {
                let v = self
                    .stage
                    .bindings
                    .get(n)
                    .ok_or_else(|| runtime_proof(*at, self.k))?;
                let h =
                    NativeArrayHandleV1::from_value(v).map_err(|_| runtime_proof(*at, self.k))?;
                let job = self.job;
                let pin = h.canonical_pin(job, self.cancel).map_err(|e| match e {
                    NativeArrayErrorV1::Ledger(e) => ledger(e, "execute", self.k),
                    _ => runtime_proof(*at, self.k),
                })?;
                self.scalar_event(ControlPhase::BeforeScalarRead, node, *at, i, None);
                self.debit()?;
                self.scalar_event(ControlPhase::AfterScalarDebit, node, *at, i, None);
                self.alive()?;
                let value = pin.as_slice()[0];
                drop(pin);
                drop(h);
                self.control.scalar_reads += 1;
                self.scalar_event(
                    ControlPhase::AfterScalarRead,
                    node,
                    *at,
                    i,
                    Some(value.to_bits()),
                );
                self.alive()?;
                Ok(value)
            }
        }
    }
    fn start_iteration(&mut self, span: Span, i: u64) -> O<()> {
        self.event(ControlPhase::BeforeIteration, span, None, Some(i), None);
        self.debit()?;
        self.control.repeat_iterations_started += 1;
        self.event(ControlPhase::AfterIterationDebit, span, None, Some(i), None);
        self.alive()
    }
    fn region(
        &mut self,
        region: &VerifiedNativeRegion,
        span: Span,
        ops: NativeOperationQuote,
        owner: &OwnerProof,
    ) -> O<()> {
        self.event(ControlPhase::BeforeRegion, span, None, None, None);
        self.alive()?;
        let (regs, r) = execute_native_registers(
            region,
            &self.stage,
            self.l,
            self.job,
            self.cancel,
            self.audit,
        )
        .map_err(|mut d| {
            d.kernels_started = d
                .kernels_started
                .checked_add(self.k)
                .expect("proved kernel bound");
            d
        })?;
        self.k = self.k.checked_add(r.kernels).expect("proved kernel bound");
        self.ops.scale_calls += ops.scale_calls;
        self.ops.gemm_calls += ops.gemm_calls;
        self.ops.view_calls += ops.view_calls;
        self.ops.materialize_calls += ops.materialize_calls;
        self.ops.dynamic_index_calls = self
            .ops
            .dynamic_index_calls
            .checked_add(ops.dynamic_index_calls)
            .ok_or_else(|| resource(span))?;
        self.ops.dynamic_selector_reads = self
            .ops
            .dynamic_selector_reads
            .checked_add(ops.dynamic_selector_reads)
            .ok_or_else(|| resource(span))?;
        // Count newly allocated owners/words only where needed by current
        // reporting; preflight uses the independent live-owner bound.
        self.ops.new_owners = self
            .ops
            .new_owners
            .checked_add(ops.new_owners)
            .expect("proved kernel bound");
        self.ops.new_words = self
            .ops
            .new_words
            .checked_add(ops.new_words)
            .expect("proved numeric work bound");
        self.ops.work = self
            .ops
            .work
            .checked_add(ops.work)
            .expect("proved numeric work bound");
        region_execution::bind_numeric_registers(&region.plan, &mut self.stage, &regs);
        self.event(ControlPhase::AfterRegionBind, span, None, None, None);
        self.alive()?;
        drop(regs);
        self.event(ControlPhase::AfterRegionDrop, span, None, None, None);
        self.alive()?;
        check_region_specs(&region.plan, &self.stage, span, self.k)?;
        owner.check(&self.stage, self.scope(), span, self.k)
    }
}
#[derive(Clone, Copy)]
enum Finish<'a> {
    Root,
    If(&'a Node),
    Call(&'a Node),
    Repeat { node: &'a Node, i: u64, count: u64 },
}
#[derive(Clone, Copy)]
struct Cursor<'a> {
    block: &'a TypedBlock,
    next: usize,
    finish: Finish<'a>,
}
struct CursorStack<'a> {
    entries: [Option<Cursor<'a>>; 33],
    len: usize,
}
impl<'a> CursorStack<'a> {
    fn new() -> Self {
        Self {
            entries: [None; 33],
            len: 0,
        }
    }
    fn push(&mut self, c: Cursor<'a>) {
        assert!(self.len < self.entries.len(), "verified control depth");
        self.entries[self.len] = Some(c);
        self.len += 1;
    }
    fn last_mut(&mut self) -> Option<&mut Cursor<'a>> {
        self.len
            .checked_sub(1)
            .and_then(|i| self.entries[i].as_mut())
    }
    fn pop(&mut self) {
        assert!(self.len > 0);
        self.len -= 1;
        self.entries[self.len] = None;
    }
}

impl StructuredProgram {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::runtime_foundation::views_runtime) fn execute_profiled(
        &self,
        base: &Session,
        l: Limits,
        context: &ResourceContextV1,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
        work_bound: u128,
        audit: &mut GemmAudit,
    ) -> O<ProgramExecution> {
        if self.gemm_profile != audit.requested {
            return Err(ctl_error("R_PLAN_PROFILE", ROOT));
        }
        let mut r = Run {
            base,
            functions: &self.functions,
            frames: std::mem::take(&mut *self.frames.borrow_mut()),
            l,
            context,
            job,
            cancel,
            stage: Session {
                bindings: base.bindings.clone(),
            },
            k: 0,
            ops: NativeOperationQuote::default(),
            control: ControlReceipt {
                work_bound_credits: work_bound,
                resident_bound_bytes: self.quote.resident,
                owner_bound_slots: self.quote.owners,
                functions: !self.functions.is_empty(),
                ..Default::default()
            },
            structured: self.structured,
            audit,
        };
        check_specs(&self.initial, &r.stage, ROOT, 0)?;
        self.root_owner
            .check(&r.stage, OwnerScope::Root(base), ROOT, 0)?;
        // One fixed inline cursor array, one frame per syntactic nesting.
        // No frame growth by actual trip count and no recursive native calls.
        let mut stack = CursorStack::new();
        stack.push(Cursor {
            block: &self.tree,
            next: 0,
            finish: Finish::Root,
        });
        while let Some(cur) = stack.last_mut() {
            if let Some(node) = cur.block.nodes.get(cur.next) {
                cur.next += 1;
                match node {
                    Node::Call { site, id, .. } => {
                        r.push_call(site, *id)?;
                        stack.push(Cursor {
                            block: &self.functions[*id].body,
                            next: 0,
                            finish: Finish::Call(node),
                        });
                    }
                    Node::Region {
                        region,
                        span,
                        ops,
                        owner,
                    } => r.region(region, *span, *ops, owner)?,
                    Node::If {
                        left,
                        right,
                        yes,
                        no,
                        span,
                        ..
                    } => {
                        r.event(ControlPhase::BeforeDispatchIf, *span, None, None, None);
                        r.debit()?;
                        r.control.if_entries += 1;
                        r.event(ControlPhase::AfterDispatchIf, *span, None, None, None);
                        r.alive()?;
                        let a = r.scalar(left, 0, *span)?;
                        let b = r.scalar(right, 1, *span)?;
                        r.alive()?;
                        let branch = if a < b {
                            r.control.if_true += 1;
                            yes
                        } else {
                            r.control.if_false += 1;
                            no
                        };
                        stack.push(Cursor {
                            block: branch,
                            next: 0,
                            finish: Finish::If(node),
                        });
                    }
                    Node::Repeat {
                        count,
                        max,
                        body,
                        span,
                        owner,
                        ..
                    } => {
                        r.event(ControlPhase::BeforeDispatchRepeat, *span, None, None, None);
                        r.debit()?;
                        r.control.repeat_entries += 1;
                        r.event(ControlPhase::AfterDispatchRepeat, *span, None, None, None);
                        r.alive()?;
                        let n = r.scalar(count, 0, *span)?;
                        if !(n.is_finite()
                            && n >= 0.0
                            && n.trunc() == n
                            && n < 18446744073709551616.0
                            && n as u64 <= *max)
                        {
                            let mut d =
                                from_failure(err("R_CONTROL_COUNT", count.span()), "execute");
                            d.kernels_started = r.k;
                            d.element_index = Some(0);
                            d.raw_bits = Some(n.to_bits());
                            return Err(d);
                        }
                        let n = n as u64;
                        if n == 0 {
                            check_specs(&body.end, &r.stage, *span, r.k)?;
                            owner.check(&r.stage, r.scope(), *span, r.k)?;
                        } else {
                            r.start_iteration(*span, 0)?;
                            stack.push(Cursor {
                                block: body,
                                next: 0,
                                finish: Finish::Repeat {
                                    node,
                                    i: 0,
                                    count: n,
                                },
                            });
                        }
                    }
                }
                continue;
            }
            r.alive()?;
            match cur.finish {
                Finish::Root => {
                    stack.pop();
                    break;
                }
                Finish::Call(Node::Call { site, id, owner }) => {
                    r.pop_call(site, *id, owner)?;
                    stack.pop();
                }
                Finish::If(Node::If {
                    yes, span, owner, ..
                }) => {
                    check_specs(&yes.end, &r.stage, *span, r.k)?;
                    owner.check(&r.stage, r.scope(), *span, r.k)?;
                    stack.pop();
                }
                Finish::Repeat {
                    node:
                        Node::Repeat {
                            body,
                            span,
                            owner,
                            carry,
                            ..
                        },
                    i,
                    count,
                } => {
                    check_specs(&body.end, &r.stage, *span, r.k)?;
                    carry.check(&r.stage, r.scope(), *span, r.k)?;
                    r.control.repeat_iterations_completed += 1;
                    r.event(
                        ControlPhase::AfterIterationComplete,
                        *span,
                        None,
                        Some(i),
                        None,
                    );
                    r.alive()?;
                    if i + 1 < count {
                        let i = i + 1;
                        r.start_iteration(*span, i)?;
                        cur.next = 0;
                        if let Finish::Repeat { node, .. } = cur.finish {
                            cur.finish = Finish::Repeat { node, i, count };
                        }
                    } else {
                        owner.check(&r.stage, r.scope(), *span, r.k)?;
                        stack.pop();
                    }
                }
                _ => return Err(runtime_proof(ROOT, r.k)),
            }
        }
        check_specs(&self.tree.end, &r.stage, ROOT, r.k)?;
        r.event(ControlPhase::BeforeControlFinal, ROOT, None, None, None);
        r.alive()?;
        *self.frames.borrow_mut() = r.frames;
        Ok(ProgramExecution {
            stage: r.stage,
            kernels: r.k,
            ops: r.ops,
            control: self.structured.then_some(r.control),
        })
    }
}

fn seal_bytes(h: &mut crate::content_digest::StreamSha, b: &[u8]) {
    h.update(b).expect("bounded compiler metadata");
}
fn seal_u(h: &mut crate::content_digest::StreamSha, v: u128) {
    seal_bytes(h, &v.to_le_bytes());
}
fn seal_name(h: &mut crate::content_digest::StreamSha, n: &str) {
    seal_u(h, n.len() as u128);
    seal_bytes(h, n.as_bytes());
}
fn seal_span(h: &mut crate::content_digest::StreamSha, s: Span) {
    seal_u(h, s.start as u128);
    seal_u(h, s.end as u128);
}
fn seal_specs(h: &mut crate::content_digest::StreamSha, s: &Specs) {
    seal_u(h, s.len() as u128);
    for (n, (a, span)) in s {
        seal_name(h, n);
        seal_span(h, *span);
        seal_u(h, a.desc.kind as u128);
        seal_u(h, a.desc.shape.axes().len() as u128);
        for &x in a.desc.shape.axes() {
            seal_u(h, x as u128);
        }
        seal_u(h, a.desc.nnz as u128);
        if let Some(layout) = a.layout {
            seal_u(h, layout.backing_len as u128);
            seal_u(h, layout.layout.offset as u128);
            for x in layout.layout.strides {
                seal_bytes(h, &x.to_le_bytes());
            }
        } else if a.desc.kind == Kind::DenseC64 {
            seal_bytes(h, b"canonical-c64-planar-v1");
        } else {
            seal_bytes(h, b"canonical-csc-v1");
        }
    }
}
fn seal_owner(h: &mut crate::content_digest::StreamSha, o: &OwnerProof) {
    seal_u(h, o.0.len() as u128);
    for (n, rep, root) in &o.0 {
        seal_name(h, n);
        seal_name(h, rep);
        if let Some(root) = root {
            seal_u(h, 1);
            seal_name(h, root);
        } else {
            seal_u(h, 0);
        }
    }
}
fn seal_scalar(h: &mut crate::content_digest::StreamSha, s: &Scalar) {
    seal_span(h, s.span());
    match s {
        Scalar::Named(n, _) => {
            seal_u(h, 1);
            seal_name(h, n);
        }
        Scalar::Literal(x, _) => {
            seal_u(h, 2);
            seal_u(h, x.to_bits() as u128);
        }
    }
}
fn seal_block(h: &mut crate::content_digest::StreamSha, b: &TypedBlock) {
    seal_u(h, b.nodes.len() as u128);
    seal_specs(h, &b.end);
    seal_u(h, b.work);
    seal_u(h, b.kernels);
    seal_u(h, b.two_sources as u128);
    seal_u(h, b.depth as u128);
    seal_u(h, b.call_depth as u128);
    seal_u(h, b.writes.len() as u128);
    for n in &b.writes {
        seal_name(h, n);
    }
    for n in &b.nodes {
        seal_span(h, n.span());
        match n {
            Node::Call { site, id, owner } => {
                seal_u(h, 4);
                seal_u(h, *id as u128);
                seal_name(h, &site.target.0);
                seal_span(h, site.target.1);
                seal_name(h, &site.callee.0);
                seal_span(h, site.callee.1);
                seal_span(h, site.rhs);
                seal_u(h, site.args.len() as u128);
                for (n, at) in &site.args {
                    seal_name(h, n);
                    seal_span(h, *at);
                }
                seal_owner(h, owner);
            }
            Node::Region {
                region, ops, owner, ..
            } => {
                seal_u(h, 1);
                seal_bytes(h, &region.plan.seal);
                seal_u(h, ops.work);
                seal_u(h, ops.new_words);
                seal_u(h, ops.scale_calls as u128);
                seal_u(h, ops.gemm_calls as u128);
                seal_u(h, ops.two_sources as u128);
                seal_u(h, ops.view_calls as u128);
                seal_u(h, ops.materialize_calls as u128);
                seal_u(h, ops.dynamic_index_calls);
                seal_u(h, ops.dynamic_selector_reads);
                seal_u(h, ops.new_owners as u128);
                if ops.lu_factors != 0 || ops.lu_solves != 0 || ops.lu_reservations != 0 {
                    seal_u(h, ops.lu_factors as u128);
                    seal_u(h, ops.lu_solves as u128);
                    seal_u(h, ops.lu_reservations as u128);
                }
                if ops.dense_factors != 0 || ops.dense_solves != 0 {
                    seal_u(h, ops.dense_factors as u128);
                    seal_u(h, ops.dense_solves as u128);
                }
                if ops.chol_factors != 0 || ops.chol_solves != 0 {
                    seal_u(h, ops.chol_factors as u128);
                    seal_u(h, ops.chol_solves as u128);
                }
                if ops.qr_factors != 0
                    || ops.qr_solves != 0
                    || ops.qr_solution_calls != 0
                    || ops.qr_residual_calls != 0
                {
                    seal_u(h, ops.qr_factors as u128);
                    seal_u(h, ops.qr_solves as u128);
                    seal_u(h, ops.qr_solution_calls as u128);
                    seal_u(h, ops.qr_residual_calls as u128);
                }
                seal_owner(h, owner);
            }
            Node::If {
                left,
                right,
                yes,
                no,
                owner,
                ..
            } => {
                seal_u(h, 2);
                seal_scalar(h, left);
                seal_scalar(h, right);
                seal_block(h, yes);
                seal_block(h, no);
                seal_owner(h, owner);
            }
            Node::Repeat {
                count,
                max,
                body,
                owner,
                carry,
                ..
            } => {
                seal_u(h, 3);
                seal_scalar(h, count);
                seal_u(h, *max as u128);
                seal_block(h, body);
                seal_owner(h, owner);
                seal_owner(h, carry);
            }
        }
    }
}
impl StructuredProgram {
    fn seal(&self) -> [u8; 32] {
        let mut h = crate::content_digest::StreamSha::new();
        seal_bytes(&mut h, b"NUMVERIS-NATIVE-CONTROL-V1\0");
        seal_bytes(&mut h, &self.digest);
        seal_u(&mut h, self.structured as u128);
        seal_u(&mut h, self.array as u128);
        seal_u(&mut h, self.frozen_inputs as u128);
        seal_u(&mut h, self.metadata as u128);
        if self.gemm_profile != GemmProfile::OrdinaryF64V1 {
            seal_u(&mut h, gemm_profile_tag(self.gemm_profile) as u128);
        }
        // Root input set ordered and sealed; if frozen all original names
        // are frozen, otherwise none. Leaf native signature is separately sealed.
        seal_specs(&mut h, &self.initial);
        seal_owner(&mut h, &self.root_owner);
        seal_name(&mut h, &self.last);
        seal_u(&mut h, self.quote.work);
        seal_u(&mut h, self.quote.resident);
        seal_u(&mut h, self.quote.owners);
        seal_u(&mut h, self.quote.two_sources as u128);
        if self.quote.fft_pins != 0 {
            seal_bytes(&mut h, b"fft-pins-v1");
            seal_u(&mut h, u128::from(self.quote.fft_pins));
        }
        if self.quote.lu_factors != 0
            || self.quote.lu_solves != 0
            || self.quote.lu_reservations != 0
        {
            seal_u(&mut h, self.quote.lu_factors as u128);
            seal_u(&mut h, self.quote.lu_solves as u128);
            seal_u(&mut h, self.quote.lu_reservations as u128);
        }
        if self.quote.dense_factors != 0 || self.quote.dense_solves != 0 {
            seal_u(&mut h, self.quote.dense_factors as u128);
            seal_u(&mut h, self.quote.dense_solves as u128);
        }
        if self.quote.chol_factors != 0 || self.quote.chol_solves != 0 {
            seal_u(&mut h, self.quote.chol_factors as u128);
            seal_u(&mut h, self.quote.chol_solves as u128);
        }
        if self.quote.qr_factors != 0
            || self.quote.qr_solves != 0
            || self.quote.qr_solution_calls != 0
            || self.quote.qr_residual_calls != 0
        {
            seal_u(&mut h, self.quote.qr_factors as u128);
            seal_u(&mut h, self.quote.qr_solves as u128);
            seal_u(&mut h, self.quote.qr_solution_calls as u128);
            seal_u(&mut h, self.quote.qr_residual_calls as u128);
        }
        seal_block(&mut h, &self.tree);
        seal_u(&mut h, self.functions.len() as u128);
        for f in &self.functions {
            seal_u(&mut h, f.possible as u128);
            seal_name(&mut h, &f.name.0);
            seal_span(&mut h, f.name.1);
            seal_name(&mut h, &f.result.0);
            seal_span(&mut h, f.result.1);
            seal_span(&mut h, f.span);
            seal_u(&mut h, f.formals.len() as u128);
            for (n, at) in &f.formals {
                seal_name(&mut h, n);
                seal_span(&mut h, *at);
            }
            seal_specs(&mut h, &f.signature);
            seal_block(&mut h, &f.body);
            seal_owner(&mut h, &f.final_owner);
            seal_u(&mut h, f.summary.bytes);
            seal_u(&mut h, f.summary.slots);
            seal_u(&mut h, f.summary.formal.map_or(0, |i| i + 1) as u128);
            seal_u(&mut h, f.summary.result_bytes);
            seal_u(&mut h, f.summary.result_backing as u128);
        }
        h.finish()
    }
}

#[cfg(test)]
#[test]
fn control_static_role_sizes() {
    use std::mem::size_of;
    eprintln!(
        "control_role program={} run={} cursor={} cursor_stack={} inline_array={} receipt={} execution={} node={} spec={} owner_proof={} calc_caller={} function_plan={} suspended_frame={} call_site={} run_caller={} present_caller={} call_extra={}",
        size_of::<StructuredProgram>(),
        size_of::<Run<'static>>(),
        size_of::<Cursor<'static>>(),
        size_of::<CursorStack<'static>>(),
        size_of::<[Option<Cursor<'static>>; 33]>(),
        size_of::<ControlReceipt>(),
        size_of::<ProgramExecution>(),
        size_of::<Node>(),
        size_of::<NativeInputSpec>(),
        size_of::<OwnerProof>(),
        super::super::NATIVE_CALC_CALLER_ROLE,
        size_of::<FunctionPlan>(),
        size_of::<SuspendedFrame>(),
        size_of::<CallSite>(),
        NATIVE_PROGRAM_RUN_CALLER_ROLE,
        NATIVE_PROGRAM_PRESENT_CALLER_ROLE,
        NATIVE_PROGRAM_CALL_EXTRA_ROLE
    );
}

pub(in crate::runtime_foundation::views_runtime) const NATIVE_PROGRAM_RUN_CALLER_ROLE: usize =
    super::super::NATIVE_CALC_CALLER_ROLE
        - std::mem::size_of::<Plan>()
        - std::mem::size_of::<Session>()
        - std::mem::size_of::<NativeOperationQuote>()
        + std::mem::size_of::<StructuredProgram>()
        + std::mem::size_of::<Run<'static>>()
        + std::mem::size_of::<CursorStack<'static>>()
        + std::mem::size_of::<GemmAudit>();

// The actual lexical transition owns no active numeric VM/backend frame.
// Price its additional simultaneously live fixed shells separately rather
// than pretending they overlap every numeric backend.
pub(in crate::runtime_foundation::views_runtime) const NATIVE_PROGRAM_CALL_EXTRA_ROLE: usize =
    std::mem::size_of::<SuspendedFrame>()
        + std::mem::size_of::<Session>()
        + std::mem::size_of::<OwnerScope<'static>>()
        + std::mem::size_of::<ControlEvent>()
        + 2 * std::mem::size_of::<Arc<Value>>()
        + std::mem::size_of::<NativeInputSpec>();

fn metadata_refusal() -> CalcDiagnostic {
    diag("R_NATIVE_METADATA_LIMIT", "admission", 0)
}
fn lexical_metadata(source: &str, cap: u64) -> O<u128> {
    if source.len() > 128 * 1024 || !source.is_ascii() {
        return Err(ctl_error("R_SOURCE", ROOT));
    }
    let bytes = 512 + source.len() as u128 + 256 * source.len().min(8192) as u128;
    if bytes > cap as u128 {
        return Err(metadata_refusal());
    }
    Ok(bytes)
}
// The source compiler and the later sealed-wide verification are
// alternative fixed frontend phases, not retained numeric metadata. The
// outer lexical hint and forwarded parameter coexist with Compiler's own
// single boolean, but there is no extra Plan field. The real verified
// descriptor scan holds only borrowed instructions/axes. Existing per-node,
// token and name terms cover their already admitted variable bodies.
const QR_RECT_COMPILER_LOCAL_ROLE: usize = std::mem::size_of::<Compiler>()
    + 2 * std::mem::size_of::<bool>()
    + std::mem::size_of::<&native_layout::NativeSignature>()
    + std::mem::size_of::<&[u64]>();
const QR_RECT_VERIFY_LOCAL_ROLE: usize = std::mem::size_of::<Option<&Inst>>()
    + std::mem::size_of::<&native_layout::NativeSignature>()
    + std::mem::size_of::<std::slice::Iter<'static, Inst>>()
    + std::mem::size_of::<&[u64]>();
const _: () = {
    assert!(QR_RECT_COMPILER_LOCAL_ROLE <= 512);
    assert!(QR_RECT_VERIFY_LOCAL_ROLE <= 512);
};
// Conservative source-derived logical metadata lease before parsing or
// compiling the typed tree. All dimensions are bounded by frontend limits.
// No numerical body access, no per-trip multiplication, no RSS claim.
fn program_metadata(tokens: &[Token], lexical: u128, initial: usize, cap: u64) -> O<u64> {
    let t = tokens.len() as u128;
    let a = tokens
        .iter()
        .filter(|t| matches!(t.kind, Tok::Eq))
        .count()
        .min(512) as u128;
    let (mut i, mut q) = (0u128, 0u128);
    let mut start = true;
    for token in tokens {
        if start {
            if matches!(&token.kind,Tok::Name(n) if n=="if") {
                i += 1;
            }
            if matches!(&token.kind,Tok::Name(n) if n=="repeat") {
                q += 1;
            }
        }
        start = matches!(token.kind, Tok::Nl | Tok::Semi);
    }
    let (i, q) = (i.min(512), q.min(512));
    let (mut f, mut c, mut p, mut m, mut u) = (0u128, 0u128, 0u128, 0u128, 0u128);
    for segment in tokens.split(|t| matches!(t.kind, Tok::Semi | Tok::Nl)) {
        let n = segment.len() as u128;
        if matches!(segment.first().map(|t|&t.kind),Some(Tok::Name(s)) if s=="function") {
            f += 1;
            p += n;
            m = m.max(n);
        }
        let calls = segment
            .windows(2)
            .filter(|w| {
                matches!(&w[0].kind,Tok::Name(s) if s=="call") && matches!(w[1].kind, Tok::LP)
            })
            .count() as u128;
        if calls != 0 {
            c += calls;
            u += n;
        }
    }
    let (f, c) = (f.min(512), c.min(512));
    let function_tokens = f != 0 || c != 0;
    let v = ((initial as u128).max(m) + a).min(128);
    let r = a.max(1);
    let k = 1 + 2 * i + q + f;
    let nodes = (a + i + q).min(512);
    let j = (r * v + t).min(8192);
    let depth = (i + q + c).min(32);
    let h = 32u128.min(f).min(c);
    let extra = if function_tokens {
        2048 * f + 1024 * p + 1024 * c + 256 * u + 256 * (f + c) + 4096 * (h + 1) + 1024 * h * v
    } else {
        0
    };
    // Wide arithmetic is bounded: T≤8192, A/I/Q≤512, V≤128, J≤8192.
    let terms = [
        lexical,
        256 * t,
        1024 * nodes,
        1024 * j,
        1024 * (r * v).min(8192),
        256 * a,
        1024 * k * v,
        512 * (1 + r + i + 2 * q + c) * v,
        256 * k * v,
        1024 * (3 * (depth + 1) + 4) * v,
        256 * k,
        512,
        extra,
    ];
    let bytes = terms
        .into_iter()
        .try_fold(0u128, |sum, x| sum.checked_add(x))
        .ok_or_else(metadata_refusal)?;
    if bytes > cap as u128 {
        return Err(metadata_refusal());
    }
    u64::try_from(bytes).map_err(|_| metadata_refusal())
}
// Check the actually retained variable-size metadata (Vec capacities and
// String capacities; BTree collections conservatively priced by live entries).
// Frontend scratch is admitted conservatively above. There is no guarantee
// about allocator internals, stack ABI padding, or process RSS.
fn retained_specs(s: &Specs) -> u128 {
    s.len() as u128 * 1024 + s.keys().map(|n| n.capacity() as u128).sum::<u128>()
}
fn retained_owner(o: &OwnerProof) -> u128 {
    o.0.capacity() as u128 * std::mem::size_of::<(String, String, Option<String>)>() as u128
        + o.0
            .iter()
            .map(|(n, r, b)| {
                n.capacity() as u128
                    + r.capacity() as u128
                    + b.as_ref().map_or(0, |s| s.capacity()) as u128
            })
            .sum::<u128>()
}
fn retained_scalar(s: &Scalar) -> u128 {
    match s {
        Scalar::Named(n, _) => n.capacity() as u128,
        _ => 0,
    }
}
fn retained_block(b: &TypedBlock) -> u128 {
    let mut bytes = b.nodes.capacity() as u128 * std::mem::size_of::<Node>() as u128
        + retained_specs(&b.end)
        + b.writes.len() as u128 * 256
        + b.writes.iter().map(|n| n.capacity() as u128).sum::<u128>();
    for n in &b.nodes {
        bytes += match n {
            Node::Call { site, owner, .. } => {
                std::mem::size_of::<CallSite>() as u128
                    + 64
                    + site.target.0.capacity() as u128
                    + site.callee.0.capacity() as u128
                    + site.args.capacity() as u128 * std::mem::size_of::<NameSpan>() as u128
                    + site
                        .args
                        .iter()
                        .map(|(n, _)| n.capacity() as u128)
                        .sum::<u128>()
                    + retained_owner(owner)
            }
            Node::Region { region, owner, .. } => {
                let p = &region.plan;
                p.inst.capacity() as u128 * std::mem::size_of::<Inst>() as u128
                    + p.inputs.capacity() as u128 * std::mem::size_of::<(String, Desc)>() as u128
                    + p.binds.capacity() as u128 * std::mem::size_of::<(String, usize)>() as u128
                    + p.native_signature
                        .as_ref()
                        .expect("native")
                        .specs
                        .capacity() as u128
                        * std::mem::size_of::<NativeInputSpec>() as u128
                    + p.inputs
                        .iter()
                        .map(|(n, _)| n.capacity() as u128)
                        .sum::<u128>()
                    + p.binds
                        .iter()
                        .map(|(n, _)| n.capacity() as u128)
                        .sum::<u128>()
                    + p.inst
                        .iter()
                        .map(|i| match &i.op {
                            Op::NativeLiteral { words, .. } => words.capacity() as u128 * 8,
                            Op::NativeDynamicIndex { .. } => {
                                std::mem::size_of::<native_layout::NativeDynamicIndexPlan>() as u128
                            }
                            Op::NativeIndexAssign { .. } => std::mem::size_of::<
                                crate::value_foundation::views::NativeAssignmentPlan,
                            >() as u128,
                            Op::NativeIndex { .. } => std::mem::size_of::<
                                crate::value_foundation::views::NativeIndexPlan,
                            >() as u128,
                            _ => 0,
                        })
                        .sum::<u128>()
                    + retained_owner(owner)
            }
            Node::If {
                left,
                right,
                yes,
                no,
                owner,
                ..
            } => {
                retained_scalar(left)
                    + retained_scalar(right)
                    + retained_block(yes)
                    + retained_block(no)
                    + retained_owner(owner)
            }
            Node::Repeat {
                count,
                body,
                owner,
                carry,
                ..
            } => {
                retained_scalar(count)
                    + retained_block(body)
                    + retained_owner(owner)
                    + retained_owner(carry)
            }
        };
    }
    bytes
}
impl StructuredProgram {
    fn max_frame_names(&self) -> usize {
        fn count(b: &TypedBlock) -> usize {
            b.nodes.iter().fold(b.end.len(), |v, n| {
                v.max(match n {
                    Node::If { yes, no, .. } => count(yes).max(count(no)),
                    Node::Repeat { body, .. } => count(body),
                    _ => 0,
                })
            })
        }
        self.functions
            .iter()
            .fold(count(&self.tree).max(self.initial.len()), |v, f| {
                v.max(count(&f.body)).max(f.signature.len())
            })
    }
    fn retained_metadata(&self, source_len: usize) -> u128 {
        64 + source_len as u128
            + retained_specs(&self.initial)
            + retained_owner(&self.root_owner)
            + self.last.capacity() as u128
            + retained_block(&self.tree)
            + self.functions.capacity() as u128 * std::mem::size_of::<FunctionPlan>() as u128
            + self
                .functions
                .iter()
                .map(|f| {
                    f.name.0.capacity() as u128
                        + f.result.0.capacity() as u128
                        + f.formals.capacity() as u128 * std::mem::size_of::<NameSpan>() as u128
                        + f.formals
                            .iter()
                            .map(|(n, _)| n.capacity() as u128)
                            .sum::<u128>()
                        + retained_specs(&f.signature)
                        + retained_block(&f.body)
                        + retained_owner(&f.final_owner)
                })
                .sum::<u128>()
            + self.frames.borrow().capacity() as u128
                * (std::mem::size_of::<SuspendedFrame>() as u128
                    + 1024 * self.max_frame_names() as u128)
    }
}

pub(in crate::runtime_foundation::views_runtime) const NATIVE_PROGRAM_PRESENT_CALLER_ROLE: usize =
    super::super::NATIVE_CALC_CALLER_ROLE - std::mem::size_of::<Plan>()
        + std::mem::size_of::<StructuredProgram>()
        + 2 * std::mem::size_of::<Option<ControlReceipt>>()
        + 2 * std::mem::size_of::<u64>();

#[cfg(test)]
#[path = "n7a2_lu_witness_r.rs"]
mod n7a2_lu_witness_r;

#[cfg(test)]
#[path = "n7b1_dense_lu_witness_r.rs"]
mod n7b1_dense_lu_witness_r;

#[cfg(test)]
#[path = "n7c1_dense_chol_witness_r.rs"]
mod n7c1_dense_chol_witness_r;

#[cfg(test)]
#[path = "n7d1_qr_pair_witness_r.rs"]
mod n7d1_qr_pair_witness_r;

#[cfg(test)]
#[path = "n7d2_qr_ranked_witness_r.rs"]
mod n7d2_qr_ranked_witness_r;

#[cfg(test)]
#[path = "n7d3b_cod_witness_r.rs"]
mod n7d3b_cod_witness_r;

#[cfg(test)]
#[path = "n7d4b_rect_cod_witness_r.rs"]
mod n7d4b_rect_cod_witness_r;

#[cfg(test)]
#[path = "n7d4b_rect_cod_exact_roles_r.rs"]
mod n7d4b_rect_cod_exact_roles_r;

#[cfg(test)]
#[path = "n7e0_complex_witness_r.rs"]
mod n7e0_complex_witness_r;

#[cfg(test)]
#[path = "n7e0_complex_pair_roles_r.rs"]
mod n7e0_complex_pair_roles_r;

#[cfg(test)]
#[path = "n7e1_complex_root_witness_r.rs"]
mod n7e1_complex_root_witness_r;

#[cfg(test)]
#[path = "n7e1_complex_root_auth_r.rs"]
mod n7e1_complex_root_auth_r;

#[cfg(test)]
#[path = "n7e1_complex_exact_root_roles_r.rs"]
mod n7e1_complex_exact_root_roles_r;

#[cfg(test)]
#[path = "n7e2_fft_owner_witness_r.rs"]
mod n7e2_fft_owner_witness_r;

#[cfg(test)]
#[path = "n7e2_fft_old_quote_layout_r.rs"]
mod n7e2_fft_old_quote_layout_r;
