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
enum Ast {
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
                        return Err(err("R_CONTROL_UNSUPPORTED", *span));
                    }
                }
                let (stmt, target) = self.p.assignment()?;
                if let ExprKind::Apply(name, _) = &stmt.expr.kind
                    && name == "call"
                {
                    return Err(err("R_CONTROL_UNSUPPORTED", stmt.expr.span));
                }
                region.push((stmt, target));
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

pub(super) fn structured_tokens(tokens: &[Token]) -> bool {
    let mut start = true;
    for (i, t) in tokens.iter().enumerate() {
        if start && matches!(&t.kind,Tok::Name(n) if RESERVED.contains(&n.as_str())) {
            return true;
        }
        if matches!(t.kind, Tok::Eq)
            && matches!(tokens.get(i+1).map(|t|&t.kind),Some(Tok::Name(n)) if n=="call")
            && matches!(tokens.get(i + 2).map(|t| &t.kind), Some(Tok::LP))
        {
            return true;
        }
        start = matches!(t.kind, Tok::Nl | Tok::Semi);
    }
    false
}

struct TypedBlock {
    nodes: Vec<Node>,
    end: Specs,
    writes: BTreeSet<String>,
    work: u128,
    kernels: u128,
    gemm: bool,
    // owner proof populated after compilation, before body import
}
enum Node {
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
        if !native_layout::canonical(a.layout) || !matches!(a.desc.shape.axes(), [] | [1, 1]) {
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
}
impl CompileTree {
    fn block(&mut self, ast: Vec<Ast>, mut env: Specs, possible: bool) -> O<TypedBlock> {
        let mut nodes = Vec::with_capacity(ast.len());
        let mut writes = BTreeSet::new();
        let (mut work, mut kernels) = (0u128, 0u128);
        let mut gemm = false;
        for item in ast {
            let (node, w, k, g) = match item {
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
                        origins.push(stmt.expr.span);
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
                                    layout: i.native_layout.expect("verified"),
                                },
                                at,
                            ),
                        );
                    }
                    self.array |= plan
                        .inst
                        .iter()
                        .any(|i| matches!(i.op, Op::ArrayTransform { .. }));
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
                        ops.gemm_calls != 0,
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
                    let g = yes.gemm || no.gemm;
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
                    let g = max != 0 && body.gemm;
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
            gemm,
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
}
type Classes = BTreeMap<String, Class>;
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
    fn check(&self, stage: &Session, base: &Session, at: Span, k: usize) -> O<()> {
        let bad = || {
            let mut d = from_failure(err("R_CONTROL_PROOF", at), "execute");
            d.kernels_started = k;
            d
        };
        fn owner(v: &Arc<Value>) -> Option<&crate::resource_context_v1::ledger_v1::TrackedF64V1> {
            v.native_parts().and_then(|(d, _)| d.tracked_f64_owner())
        }
        for (n, rep, root) in &self.0 {
            let a = stage.bindings.get(n).ok_or_else(bad)?;
            let b = stage.bindings.get(rep).ok_or_else(bad)?;
            if !owner(a)
                .ok_or_else(bad)?
                .same_owner(owner(b).ok_or_else(bad)?)
            {
                return Err(bad());
            }
            if let Some(r) = root {
                let r = base.bindings.get(r).ok_or_else(bad)?;
                if !owner(a)
                    .ok_or_else(bad)?
                    .same_owner(owner(r).ok_or_else(bad)?)
                {
                    return Err(bad());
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
    pub gemm: bool,
}
struct OwnerAnalysis {
    roots: Classes,
    next: usize,
    peak: u128,
    slots: u128,
}
impl OwnerAnalysis {
    fn new(specs: &Specs, seeds: &BTreeMap<String, OwnerSeed>) -> O<Self> {
        let mut first = BTreeMap::<usize, String>::new();
        let mut roots = Classes::new();
        for (n, (s, _)) in specs {
            let seed = seeds.get(n).ok_or_else(|| resource(ROOT))?;
            let r = first.entry(seed.class).or_insert_with(|| n.clone()).clone();
            roots.insert(
                n.clone(),
                Class {
                    id: seed.class,
                    bytes: seed.bytes as u128,
                    backing: s.layout.backing_len,
                    root: Some(r),
                },
            );
        }
        let next = seeds
            .values()
            .map(|s| s.class)
            .max()
            .map_or(Some(0), |x| x.checked_add(1))
            .ok_or_else(|| resource(ROOT))?;
        let mut a = Self {
            roots,
            next,
            peak: 0,
            slots: 0,
        };
        a.observe(a.roots.clone().values(), std::iter::empty())?;
        Ok(a)
    }
    fn fresh(&mut self, bytes: u128, backing: u64) -> O<Class> {
        let id = self.next;
        self.next = self.next.checked_add(1).ok_or_else(|| resource(ROOT))?;
        Ok(Class {
            id,
            bytes,
            backing,
            root: None,
        })
    }
    fn observe<'a>(
        &mut self,
        stage: impl Iterator<Item = &'a Class>,
        regs: impl Iterator<Item = &'a Class>,
    ) -> O<()> {
        let mut unique = BTreeMap::<usize, u128>::new();
        for c in self.roots.values() {
            unique.insert(c.id, c.bytes);
        }
        for c in stage.chain(regs) {
            let b = unique.entry(c.id).or_insert(c.bytes);
            *b = (*b).max(c.bytes);
        }
        let mut b = 0u128;
        for v in unique.values() {
            b = b.checked_add(*v).ok_or_else(|| resource(ROOT))?;
        }
        self.peak = self.peak.max(b);
        self.slots = self.slots.max(unique.len() as u128);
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
                let c = self.fresh(x.bytes.max(y.bytes), x.backing)?;
                pairs.insert((x.id, y.id), c.clone());
                c
            };
            out.insert(n.clone(), c);
        }
        Ok(out)
    }
    fn block(&mut self, block: &mut TypedBlock, mut env: Classes) -> O<Classes> {
        for node in &mut block.nodes {
            match node {
                Node::Region { region, owner, .. } => {
                    let plan = &region.plan;
                    let mut regs = Vec::<Class>::with_capacity(plan.inst.len());
                    for ins in &plan.inst {
                        let c = match ins.op {
                            Op::Input(i) => env[&plan.inputs[i].0].clone(),
                            Op::ArrayTransform { source, transform }
                                if !matches!(transform, ArrayTransform::Materialize) =>
                            {
                                regs[source].clone()
                            }
                            _ => {
                                let n = ins.native_layout.expect("verified").backing_len;
                                self.fresh(n as u128 * 8, n)?
                            }
                        };
                        regs.push(c);
                    }
                    self.observe(env.values(), regs.iter())?;
                    for (n, r) in &plan.binds {
                        env.insert(n.clone(), regs[*r].clone());
                    }
                    *owner = OwnerProof::new(&env);
                }
                Node::If { yes, no, owner, .. } => {
                    let a = self.block(yes, env.clone())?;
                    let b = self.block(no, env.clone())?;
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
                        let a = self.block(body, env.clone())?;
                        *carry = OwnerProof::new(&a);
                        env = self.join(&env, &a)?;
                    } else if *max >= 2 {
                        let mut closure = env.clone();
                        for n in &body.writes {
                            let c = &env[n];
                            let max = self
                                .roots
                                .values()
                                .filter(|r| r.backing == c.backing)
                                .map(|r| r.bytes)
                                .chain(std::iter::once(c.bytes.max(c.backing as u128 * 8)))
                                .max()
                                .expect("nominal");
                            closure.insert(n.clone(), self.fresh(max, c.backing)?);
                        }
                        self.observe(closure.values(), std::iter::empty())?;
                        self.block(body, closure.clone())?;
                        *carry = OwnerProof::new(&closure);
                        env = closure;
                    }
                    *owner = OwnerProof::new(&env);
                }
            }
        }
        Ok(env)
    }
}

pub(in crate::runtime_foundation) struct StructuredProgram {
    tree: TypedBlock,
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
}
impl StructuredProgram {
    pub(in crate::runtime_foundation::views_runtime) fn compile(
        source: &str,
        inputs: Vec<(String, NativeInputSpec)>,
        l: Limits,
        binding: NativeBindingPolicy,
        owners: &BTreeMap<String, OwnerSeed>,
        retired: u128,
        metadata_cap: u64,
    ) -> O<Self> {
        let lexical = lexical_metadata(source, metadata_cap)?;
        let tokens = lex(source).map_err(|f| from_failure(f, "compile"))?;
        let metadata = program_metadata(&tokens, lexical, inputs.len(), metadata_cap)?;
        let structured = structured_tokens(&tokens);
        let (owned, digest) = own_source(source);
        let initial: Specs = inputs
            .iter()
            .map(|(n, s)| (n.clone(), (*s, ROOT)))
            .collect();
        let (mut tree, last, array) = if structured {
            let ast = ControlParser {
                p: Parser {
                    tokens,
                    at: 0,
                    array_args: true,
                },
                source,
                statements: 0,
            }
            .block(0, None)
            .map_err(|f| from_failure(f, "compile"))?;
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
            };
            let tree = c.block(ast, initial.clone(), true)?;
            (
                tree,
                c.last.ok_or_else(|| ctl_error("R_EMPTY_SOURCE", ROOT))?,
                c.array,
            )
        } else {
            let ast = Parser {
                tokens,
                at: 0,
                array_args: true,
            }
            .parse()
            .map_err(|f| from_failure(f, "compile"))?;
            if ast.is_empty() {
                return Err(ctl_error("R_EMPTY_SOURCE", ROOT));
            }
            let origins: Vec<_> = ast.iter().map(|s| s.expr.span).collect();
            let plan = compile_native_region(owned, digest, ast, inputs, l, binding)
                .map_err(|f| from_failure(f, "compile"))?;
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
                            layout: ins.native_layout.expect("verified"),
                        },
                        ins.span,
                    ),
                );
                writes.insert(n.clone());
            }
            let last = plan.binds.last().expect("nonempty").0.clone();
            let array = plan
                .inst
                .iter()
                .any(|i| matches!(i.op, Op::ArrayTransform { .. }));
            let ops = quote_native_plan_ops(&plan)?;
            let (work, kernels, gemm) = (
                ops.work,
                (plan.inst.len() - plan.inputs.len()) as u128,
                ops.gemm_calls != 0,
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
                    gemm,
                },
                last,
                array,
            )
        };
        let mut a = OwnerAnalysis::new(&initial, owners)?;
        let root_owner = OwnerProof::new(&a.roots);
        let roots = a.roots.clone();
        a.block(&mut tree, roots)?;
        let quote = ControlQuote {
            work: tree.work,
            resident: a.peak,
            owners: a.slots.checked_add(retired).ok_or_else(|| resource(ROOT))?,
            gemm: tree.gemm,
        };
        let mut p = Self {
            tree,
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
}
pub(in crate::runtime_foundation) fn write_control(
    out: &mut impl std::fmt::Write,
    c: Option<ControlReceipt>,
) -> std::fmt::Result {
    if let Some(c) = c {
        write!(
            out,
            r#","control":{{"if_entries":{},"if_true":{},"if_false":{},"repeat_entries":{},"repeat_iterations_started":{},"repeat_iterations_completed":{},"scalar_reads":{},"work_credits":{},"work_bound_credits":{},"resident_bound_bytes":{},"owner_bound_slots":{}}}"#,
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
                layout: i.native_layout.expect("verified"),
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
    l: Limits,
    context: &'a ResourceContextV1,
    job: &'a JobBudgetV1,
    cancel: &'a AtomicBool,
    stage: Session,
    k: usize,
    ops: NativeOperationQuote,
    control: ControlReceipt,
    structured: bool,
}
impl Run<'_> {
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
        let (regs, r) =
            execute_native_registers(region, &self.stage, self.l, self.job, self.cancel).map_err(
                |mut d| {
                    d.kernels_started = d
                        .kernels_started
                        .checked_add(self.k)
                        .expect("proved kernel bound");
                    d
                },
            )?;
        self.k = self.k.checked_add(r.kernels).expect("proved kernel bound");
        self.ops.scale_calls += ops.scale_calls;
        self.ops.gemm_calls += ops.gemm_calls;
        self.ops.view_calls += ops.view_calls;
        self.ops.materialize_calls += ops.materialize_calls;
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
        owner.check(&self.stage, self.base, span, self.k)
    }
}
#[derive(Clone, Copy)]
enum Finish<'a> {
    Root,
    If(&'a Node),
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
    pub(in crate::runtime_foundation::views_runtime) fn execute(
        &self,
        base: &Session,
        l: Limits,
        context: &ResourceContextV1,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
        work_bound: u128,
    ) -> O<ProgramExecution> {
        let mut r = Run {
            base,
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
                ..Default::default()
            },
            structured: self.structured,
        };
        check_specs(&self.initial, &r.stage, ROOT, 0)?;
        self.root_owner.check(&r.stage, base, ROOT, 0)?;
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
                            owner.check(&r.stage, base, *span, r.k)?;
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
                Finish::If(Node::If {
                    yes, span, owner, ..
                }) => {
                    check_specs(&yes.end, &r.stage, *span, r.k)?;
                    owner.check(&r.stage, base, *span, r.k)?;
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
                    carry.check(&r.stage, base, *span, r.k)?;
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
                        owner.check(&r.stage, base, *span, r.k)?;
                        stack.pop();
                    }
                }
                _ => return Err(runtime_proof(ROOT, r.k)),
            }
        }
        check_specs(&self.tree.end, &r.stage, ROOT, r.k)?;
        r.event(ControlPhase::BeforeControlFinal, ROOT, None, None, None);
        r.alive()?;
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
        seal_u(h, a.desc.shape.axes().len() as u128);
        for &x in a.desc.shape.axes() {
            seal_u(h, x as u128);
        }
        seal_u(h, a.desc.nnz as u128);
        seal_u(h, a.layout.backing_len as u128);
        seal_u(h, a.layout.layout.offset as u128);
        for x in a.layout.layout.strides {
            seal_bytes(h, &x.to_le_bytes());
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
    seal_u(h, b.gemm as u128);
    seal_u(h, b.writes.len() as u128);
    for n in &b.writes {
        seal_name(h, n);
    }
    for n in &b.nodes {
        seal_span(h, n.span());
        match n {
            Node::Region {
                region, ops, owner, ..
            } => {
                seal_u(h, 1);
                seal_bytes(h, &region.plan.seal);
                seal_u(h, ops.work);
                seal_u(h, ops.new_words);
                seal_u(h, ops.scale_calls as u128);
                seal_u(h, ops.gemm_calls as u128);
                seal_u(h, ops.view_calls as u128);
                seal_u(h, ops.materialize_calls as u128);
                seal_u(h, ops.new_owners as u128);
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
        // Root input set ordered and sealed; if frozen all original names
        // are frozen, otherwise none. Leaf native signature is separately sealed.
        seal_specs(&mut h, &self.initial);
        seal_owner(&mut h, &self.root_owner);
        seal_name(&mut h, &self.last);
        seal_u(&mut h, self.quote.work);
        seal_u(&mut h, self.quote.resident);
        seal_u(&mut h, self.quote.owners);
        seal_u(&mut h, self.quote.gemm as u128);
        seal_block(&mut h, &self.tree);
        h.finish()
    }
}

#[cfg(test)]
#[test]
fn control_static_role_sizes() {
    use std::mem::size_of;
    eprintln!(
        "control_role program={} run={} cursor={} cursor_stack={} inline_array={} receipt={} execution={} node={} spec={} owner_proof={} calc_caller={}",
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
        super::super::NATIVE_CALC_CALLER_ROLE
    );
}

pub(in crate::runtime_foundation::views_runtime) const NATIVE_PROGRAM_RUN_CALLER_ROLE: usize =
    super::super::NATIVE_CALC_CALLER_ROLE
        - std::mem::size_of::<Plan>()
        - std::mem::size_of::<Session>()
        - std::mem::size_of::<NativeOperationQuote>()
        + std::mem::size_of::<StructuredProgram>()
        + std::mem::size_of::<Run<'static>>()
        + std::mem::size_of::<CursorStack<'static>>();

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
    let v = (initial as u128 + a).min(128);
    let r = a.max(1);
    let k = 1 + 2 * i + q;
    let nodes = (a + i + q).min(512);
    let j = (r * v + t).min(8192);
    let depth = (i + q).min(32);
    // Wide arithmetic is bounded: T≤8192, A/I/Q≤512, V≤128, J≤8192.
    let terms = [
        lexical,
        256 * t,
        1024 * nodes,
        1024 * j,
        1024 * (r * v).min(8192),
        256 * a,
        1024 * k * v,
        512 * (1 + r + i + 2 * q) * v,
        256 * k * v,
        1024 * (3 * (depth + 1) + 4) * v,
        256 * k,
        512,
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
    fn retained_metadata(&self, source_len: usize) -> u128 {
        64 + source_len as u128
            + retained_specs(&self.initial)
            + retained_owner(&self.root_owner)
            + self.last.capacity() as u128
            + retained_block(&self.tree)
    }
}

pub(in crate::runtime_foundation::views_runtime) const NATIVE_PROGRAM_PRESENT_CALLER_ROLE: usize =
    super::super::NATIVE_CALC_CALLER_ROLE - std::mem::size_of::<Plan>()
        + std::mem::size_of::<StructuredProgram>()
        + 2 * std::mem::size_of::<Option<ControlReceipt>>()
        + 2 * std::mem::size_of::<u64>();
