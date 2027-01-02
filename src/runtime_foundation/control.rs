//! Private R2: one structured branch, no unrestricted jumps or loops.
use super::*;
#[cfg(test)]
use std::sync::atomic::{AtomicBool, Ordering};
pub(super) type Sig = BTreeMap<String, Desc>;
#[derive(Clone, Debug)]
pub(super) struct BranchPlan {
    pub(super) version: u32,
    pub(super) source: Arc<str>,
    pub(super) source_digest: [u8; 32],
    pub(super) seal: [u8; 32],
    pub(super) control_witness: Option<[u8; 32]>,
    pub(super) pre: Plan,
    pub(super) yes: Plan,
    pub(super) no: Plan,
    pub(super) post: Plan,
    pub(super) left: usize,
    pub(super) right: usize,
    pub(super) span: Span,
    pub(super) join: Sig,
}
pub(super) fn verify_branch_witness(p: &BranchPlan) -> R<()> {
    for region in [&p.pre, &p.yes, &p.no, &p.post] {
        verify_compiler_witness(region)?;
    }
    Ok(())
}
struct Ast {
    pre: Vec<Stmt>,
    yes: Vec<Stmt>,
    no: Vec<Stmt>,
    post: Vec<Stmt>,
    left: Expr,
    right: Expr,
    span: Span,
}
fn skip(p: &mut Parser) {
    while p.eat(&Tok::Semi).is_some() || p.eat(&Tok::Nl).is_some() {}
}
fn keyword(p: &Parser, k: &str) -> bool {
    p.peek()
        .is_some_and(|t| matches!(&t.kind,Tok::Name(n) if n==k))
}
fn separator(p: &mut Parser, s: Span) -> R<()> {
    if p.eat(&Tok::Semi).is_none() && p.eat(&Tok::Nl).is_none() {
        return Err(err("R2_SEPARATOR", s));
    }
    skip(p);
    Ok(())
}
fn assignments(p: &mut Parser, stop: Option<&str>, count: &mut usize) -> R<Vec<Stmt>> {
    let mut out = vec![];
    skip(p);
    while p.peek().is_some() && !stop.is_some_and(|k| keyword(p, k)) {
        if let Some(t) = p.peek()
            && matches!(&t.kind, Tok::Name(name) if matches!(name.as_str(),
                "if" | "else" | "end" | "for" | "while" | "function" | "return" | "break" | "continue"))
        {
            return Err(err("R2_CONTROL", t.span));
        }
        let (stmt, _) = p.assignment()?;
        if p.peek().is_some() {
            separator(p, stmt.expr.span)?;
        }
        if *count >= 512 {
            return Err(err("R_STATEMENT_LIMIT", stmt.expr.span));
        }
        *count += 1;
        out.push(stmt);
    }
    if stop.is_some() && p.peek().is_none() {
        return Err(err("R2_CONTROL", ROOT));
    }
    Ok(out)
}
#[rustfmt::skip] fn parse(source: &str) -> R<Ast> {
    let mut p = Parser {
        tokens: lex(source)?,
        at: 0, native_infix:false, #[cfg(feature="runtime-mixed-array-experimental")] array_args:false,
    };
    let mut count = 0;
    let pre = assignments(&mut p, Some("if"), &mut count)?;
    p.next()?;
    let e = p.expr(0)?;
    let span = e.span;
    let ExprKind::Apply(name, args) = e.kind else {
        return Err(err("R2_PREDICATE", span));
    };
    if name != "lt" || args.len() != 2 {
        return Err(err("R2_PREDICATE", span));
    }
    let mut it = args.into_iter();
    let (Some(Arg::Expr(left)), Some(Arg::Expr(right))) = (it.next(), it.next()) else {
        return Err(err("R2_PREDICATE", span));
    };
    separator(&mut p, span)?;
    let yes = assignments(&mut p, Some("else"), &mut count)?;
    let t = p.next()?;
    separator(&mut p, t.span)?;
    let no = assignments(&mut p, Some("end"), &mut count)?;
    let t = p.next()?;
    if p.peek().is_some() {
        separator(&mut p, t.span)?;
    }
    if yes.is_empty() || no.is_empty() {
        return Err(err("R2_EMPTY_ARM", span));
    }
    let post = assignments(&mut p, None, &mut count)?;
    Ok(Ast {
        pre,
        yes,
        no,
        post,
        left,
        right,
        span,
    })
}
pub(super) fn vector(s: &Sig) -> Vec<(String, Desc)> {
    s.iter().map(|(n, d)| (n.clone(), *d)).collect()
}
#[cfg(test)]
fn session_sig(s: &Session) -> R<Sig> {
    s.bindings
        .iter()
        .map(|(n, v)| Ok((n.clone(), desc(v, ROOT)?)))
        .collect()
}
fn region(
    source: &Arc<str>,
    source_digest: [u8; 32],
    inputs: &Sig,
    body: Vec<Stmt>,
    pred: Option<(Expr, Expr)>,
    l: Limits,
    version: u32,
) -> R<(Plan, Option<(usize, usize)>)> {
    if inputs.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    let mut c = Compiler {
        p: l.value,
        env: BTreeMap::new(),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        allow_wide_cod: false,
        plan: Plan {
            version,
            source: Arc::clone(source),
            source_digest,
            seal: [0; 32],
            compiler_witness: None,
            inputs: vector(inputs),
            inst: vec![],
            binds: vec![],
            #[cfg(feature = "runtime-scalable-value-experimental")]
            native_signature: None,
        },
    };
    for i in 0..c.plan.inputs.len() {
        let name = c.plan.inputs[i].0.clone();
        let r = c.emit(Op::Input(i), ROOT)?;
        c.env.insert(name, r);
    }
    for Stmt { name, expr } in body {
        let r = c.lower(expr)?;
        c.env.insert(name.clone(), r);
        c.plan.binds.push((name, r));
        if c.env.len() > 128 {
            return Err(err("R_BINDINGS", ROOT));
        }
    }
    let pred = match pred {
        Some((a, b)) => Some((c.lower(a)?, c.lower(b)?)),
        None => None,
    };
    Ok((c.finish(), pred))
}
pub(super) fn output(p: &Plan) -> R<Sig> {
    let mut s: Sig = p.inputs.iter().cloned().collect();
    for (n, r) in &p.binds {
        s.insert(n.clone(), reg(&p.inst, *r, ROOT)?.desc);
    }
    Ok(s)
}
pub(super) fn joined(a: &Sig, b: &Sig, l: Limits, s: Span) -> R<Sig> {
    if !a.keys().eq(b.keys()) {
        return Err(err("R2_JOIN_NAMES", s));
    }
    a.iter()
        .map(|(n, d)| {
            let other = b[n];
            if d.kind != other.kind || d.shape != other.shape {
                return Err(err("R2_JOIN_TYPE", s));
            }
            let v = Desc {
                nnz: d.nnz.max(other.nnz),
                ..*d
            };
            v.quote(l.value, s)?;
            Ok((n.clone(), v))
        })
        .collect()
}
pub(super) fn seal(p: &BranchPlan) -> [u8; 32] {
    crate::content_digest::sha256(
        format!(
            "{:?}",
            (
                p.version,
                p.source_digest,
                p.pre.seal,
                p.yes.seal,
                p.no.seal,
                p.post.seal,
                p.left,
                p.right,
                p.span,
                &p.join
            )
        )
        .as_bytes(),
    )
}
pub(super) fn valid_span(s: Span, source: &str) -> bool {
    s.start <= s.end && s.end <= source.len()
}
pub(super) fn scalar_desc(d: Desc) -> bool {
    d.kind == Kind::DenseF64 && d.shape.axes() == [1, 1] && d.nnz == 0
}
#[cfg(test)]
fn verify_branch(p: &BranchPlan, base: &Session, l: Limits) -> R<Estimate> {
    let s = p.span;
    if p.version != 2
        || p.source.len() > 128 * 1024
        || !p.source.is_ascii()
        || !valid_span(s, &p.source)
        || s.start == s.end
        || p.source_digest != crate::content_digest::sha256_direct(p.source.as_bytes())
        || p.seal != seal(p)
    {
        return Err(err("R2_IDENTITY", s));
    }
    let regions = [&p.pre, &p.yes, &p.no, &p.post];
    if regions
        .iter()
        .any(|q| q.source != p.source || q.inst.iter().any(|i| !valid_span(i.span, &p.source)))
        || regions.iter().map(|q| q.inst.len()).sum::<usize>() > 4096
        || regions.iter().map(|q| q.binds.len()).sum::<usize>() > 512
        || p.yes.binds.is_empty()
        || p.no.binds.is_empty()
    {
        return Err(err("R2_PLAN_SHAPE", s));
    }
    let mut words = 0;
    for q in regions {
        words = checked_add(words, literal_words(q)?, s)?;
    }
    if words > MAX_LITERAL_WORDS {
        return Err(err("R_IR_LITERAL", s));
    }
    let a = verify_signature(&p.pre, &vector(&session_sig(base)?), l)?;
    if !scalar_desc(reg(&p.pre.inst, p.left, s)?.desc)
        || !scalar_desc(reg(&p.pre.inst, p.right, s)?.desc)
    {
        return Err(err("R2_PREDICATE_TYPE", s));
    }
    let pre = output(&p.pre)?;
    let input = vector(&pre);
    if p.yes.inputs != input || p.no.inputs != input {
        return Err(err("R2_ARM_SIGNATURE", s));
    }
    let b = verify_signature(&p.yes, &input, l)?;
    let c = verify_signature(&p.no, &input, l)?;
    let j = joined(&output(&p.yes)?, &output(&p.no)?, l, s)?;
    if p.join != j || p.post.inputs != vector(&j) {
        return Err(err("R2_JOIN_SIGNATURE", s));
    }
    let d = verify_signature(&p.post, &vector(&j), l)?;
    let shape = Shape::new(&[1, 1], l.value).map_err(|_| err("R2_LOGICAL", s))?;
    let q = dense_quote(shape, DType::Logical, l.value).map_err(|_| err("R2_LOGICAL", s))?;
    let (mut work, mut payload) = (checked_add(q.validation_words, 4, s)?, q.payload_bytes);
    for e in [a, b, c, d] {
        work = checked_add(work, e.work, s)?;
        payload = checked_add(payload, e.payload, s)?;
    }
    if work > l.work {
        return Err(err("R_WORK_LIMIT", s));
    }
    if payload > l.payload {
        return Err(err("R_PAYLOAD_LIMIT", s));
    }
    Ok(Estimate { work, payload })
}
pub(super) fn compile_branch_regions(
    source: &str,
    inputs: Sig,
    l: Limits,
    version: u32,
) -> R<BranchPlan> {
    let a = parse(source)?;
    if version == 7 {
        if inputs.contains_key("lt") || a.pre.iter().any(|s| s.name == "lt") {
            return Err(err(
                "R_A03_PREDICATE_SHADOW",
                Span {
                    start: a.span.start,
                    end: a.span.start + 2,
                },
            ));
        }
        if [&a.left, &a.right]
            .iter()
            .any(|e| !matches!(e.kind, ExprKind::Name(_) | ExprKind::Number(_)))
        {
            return Err(err("R2_PREDICATE", a.span));
        }
    }
    let region_version = if version == 7 { 7 } else { 1 };
    if inputs.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    let (source, source_digest) = own_source(source);
    let (pre, pred) = region(
        &source,
        source_digest,
        &inputs,
        a.pre,
        Some((a.left, a.right)),
        l,
        region_version,
    )?;
    let (left, right) = pred.ok_or(err("R2_PREDICATE", a.span))?;
    let input = output(&pre)?;
    let (yes, _) = region(
        &source,
        source_digest,
        &input,
        a.yes,
        None,
        l,
        region_version,
    )?;
    let (no, _) = region(
        &source,
        source_digest,
        &input,
        a.no,
        None,
        l,
        region_version,
    )?;
    let join = joined(&output(&yes)?, &output(&no)?, l, a.span)?;
    let (post, _) = region(
        &source,
        source_digest,
        &join,
        a.post,
        None,
        l,
        region_version,
    )?;
    let mut p = BranchPlan {
        version,
        source,
        source_digest,
        seal: [0; 32],
        control_witness: None,
        pre,
        yes,
        no,
        post,
        left,
        right,
        span: a.span,
        join,
    };
    p.seal = seal(&p);
    issue_control_witness(&mut p.control_witness, p.seal);
    Ok(p)
}
#[cfg(test)]
fn compile_branch(source: &str, base: &Session, l: Limits) -> R<BranchPlan> {
    let p = compile_branch_regions(source, session_sig(base)?, l, 2)?;
    verify_branch(&p, base, l)?;
    Ok(p)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Checkpoint {
    Entry,
    Kernel,
    BeforePredicate,
    AfterPredicate,
    BeforeCommit,
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BranchReceipt {
    estimate: Estimate,
    kernels: usize,
    constructors: usize,
    csr_adapter_builds: usize,
    products: usize,
    predicate_evaluations: usize,
    taken_then: bool,
}
pub(super) fn check(
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
    c: Checkpoint,
    s: Span,
    k: usize,
) -> R<()> {
    if probe(c, k) {
        Err(Failure {
            kind: "R_CANCELLED",
            span: s,
            kernels_started: k,
        })
    } else {
        Ok(())
    }
}
#[cfg(test)]
fn run_region(
    p: &Plan,
    base: &mut Session,
    l: Limits,
    r: &mut BranchReceipt,
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
) -> R<Vec<Arc<Value>>> {
    let offset = r.kernels;
    let with_offset = |mut f: Failure| {
        f.kernels_started += offset;
        f
    };
    let estimate = verify(p, base, l).map_err(with_offset)?;
    let (regs, actual) = eval_verified(p, base, l, estimate, &mut |s, k| {
        if probe(Checkpoint::Kernel, offset + k) {
            Err(Failure {
                kind: "R_CANCELLED",
                span: s,
                kernels_started: k,
            })
        } else {
            Ok(())
        }
    })
    .map_err(with_offset)?;
    r.kernels += actual.kernels;
    r.constructors += actual.constructors;
    r.csr_adapter_builds += actual.csr_adapter_builds;
    r.products += actual.products;
    for (n, i) in &p.binds {
        base.bindings.insert(n.clone(), regs[*i].clone());
    }
    Ok(regs)
}
pub(super) fn scalar(v: &Value, s: Span) -> R<f64> {
    if !scalar_desc(super::views_runtime::inspect(v, Limits::default(), s)?.0) {
        return Err(err("R2_PREDICATE_TYPE", s));
    }
    let x = *v
        .dense_f64_at(&[0, 0])
        .map_err(|_| err("R2_PREDICATE_TYPE", s))?;
    if !x.is_finite() {
        return Err(err("R2_PREDICATE_TYPE", s));
    }
    Ok(x)
}
#[cfg(test)]
fn assert_signature(expected: &Sig, base: &Session, s: Span, k: usize) -> R<()> {
    let actual = session_sig(base).map_err(|mut f| {
        f.kernels_started = k;
        f
    })?;
    if !expected.keys().eq(actual.keys()) || expected.iter().any(|(n, d)| !d.admits(actual[n])) {
        return Err(Failure {
            kind: "R2_RUNTIME_JOIN",
            span: s,
            kernels_started: k,
        });
    }
    Ok(())
}
#[cfg(test)]
fn execute_branch_with_probe(
    p: &BranchPlan,
    base: &mut Session,
    l: Limits,
    probe: &mut impl FnMut(Checkpoint, usize) -> bool,
) -> R<BranchReceipt> {
    check(probe, Checkpoint::Entry, p.span, 0)?;
    let estimate = verify_branch(p, base, l)?;
    verify_branch_witness(p)?;
    verify_control_witness(p.control_witness, p.seal)?;
    let mut r = BranchReceipt {
        estimate,
        kernels: 0,
        constructors: 0,
        csr_adapter_builds: 0,
        products: 0,
        predicate_evaluations: 0,
        taken_then: false,
    };
    let mut staged = Session {
        bindings: base.bindings.clone(),
    };
    let regs = run_region(&p.pre, &mut staged, l, &mut r, probe)?;
    check(probe, Checkpoint::BeforePredicate, p.span, r.kernels)?;
    let pred = (|| -> R<Value> {
        let a = scalar(&regs[p.left], p.span)?;
        let b = scalar(&regs[p.right], p.span)?;
        let shape = Shape::new(&[1, 1], l.value).map_err(|_| err("R2_LOGICAL", p.span))?;
        Ok(Value::dense(
            Dense::from_wire(
                shape,
                DType::Logical,
                &[u8::from(a < b)],
                Endian::Little,
                FloatPolicy::Finite,
                l.value,
            )
            .map_err(|_| err("R2_LOGICAL", p.span))?,
        ))
    })();
    let Value::Dense(logical) = pred.map_err(|mut f| {
        f.kernels_started = r.kernels;
        f
    })?
    else {
        unreachable!()
    };
    let word = logical.word(&[0, 0], 0).map_err(|_| Failure {
        kind: "R2_LOGICAL",
        span: p.span,
        kernels_started: r.kernels,
    })?;
    r.taken_then = match word.as_bytes() {
        [0] => false,
        [1] => true,
        _ => {
            return Err(Failure {
                kind: "R2_LOGICAL",
                span: p.span,
                kernels_started: r.kernels,
            });
        }
    };
    r.predicate_evaluations = 1;
    check(probe, Checkpoint::AfterPredicate, p.span, r.kernels)?;
    drop(regs);
    run_region(
        if r.taken_then { &p.yes } else { &p.no },
        &mut staged,
        l,
        &mut r,
        probe,
    )?;
    assert_signature(&p.join, &staged, p.span, r.kernels)?;
    run_region(&p.post, &mut staged, l, &mut r, probe)?;
    assert_signature(&output(&p.post)?, &staged, p.span, r.kernels)?;
    check(probe, Checkpoint::BeforeCommit, p.span, r.kernels)?;
    base.bindings = staged.bindings;
    Ok(r)
}
#[cfg(test)]
fn execute_branch(
    p: &BranchPlan,
    base: &mut Session,
    l: Limits,
    cancel: &AtomicBool,
) -> R<BranchReceipt> {
    execute_branch_with_probe(p, base, l, &mut |_, _| cancel.load(Ordering::Acquire))
}
#[cfg(test)]
pub(super) fn compare_branch_structure(
    a: &BranchPlan,
    e: &BranchPlan,
    policy: Policy,
    route: &str,
    comparison: &mut super::trusted_compare::Comparison,
) -> super::trusted_compare::CompareResult {
    use super::trusted_compare::{MismatchKind::*, compare_numeric_structure, require};
    require(
        a.source.as_bytes() == e.source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(a.version == e.version, Profile, route, None)?;
    require(
        a.left == e.left && a.right == e.right,
        Predicate,
        route,
        None,
    )?;
    require(a.span == e.span, Span, route, None)?;
    require(a.join == e.join, Structure, route, None)?;
    for (role, a, e) in [
        ("pre", &a.pre, &e.pre),
        ("then", &a.yes, &e.yes),
        ("else", &a.no, &e.no),
        ("post", &a.post, &e.post),
    ] {
        compare_numeric_structure(a, e, policy, &format!("{route}.{role}"), comparison)?;
    }
    comparison.identity(route, None, Some(a.source_digest), Some(e.source_digest));
    comparison.identity(route, None, Some(a.seal), Some(e.seal));
    comparison.identity(route, None, a.control_witness, e.control_witness);
    Ok(())
}
#[cfg(test)]
pub(super) fn compare_trusted_branch(
    candidate: &BranchPlan,
    source: &str,
    inputs: &Sig,
    limits: Limits,
    version: u32,
) -> super::trusted_compare::CompareResult {
    use super::trusted_compare::{Comparison, MismatchKind::*, mismatch, require};
    let route = "branch";
    require(
        candidate.source.as_bytes() == source.as_bytes(),
        SourceBytes,
        route,
        None,
    )?;
    require(candidate.version == version, Profile, route, None)?;
    let expected = compile_branch_regions(source, inputs.clone(), limits, version)
        .map_err(|_| mismatch(TrustedCompile, route, None))?;
    let mut comparison = Comparison::default();
    compare_branch_structure(candidate, &expected, limits.value, route, &mut comparison)?;
    comparison.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_a03e0b2b2_trusted_v2_predicate() {
        use crate::runtime_foundation::trusted_compare::{MismatchKind, mismatch};
        let l = Limits::default();
        let off = AtomicBool::new(false);
        let mut base = Session::default();
        base.bindings.insert("N".into(), input(1, 1, vec![-1.], l));
        let inputs = session_sig(&base).unwrap();
        let source = "if lt(N,0);Y=3;else;Y=7;end;";
        take_compiler_observations();
        take_control_issues();
        take_source_ownership_count();
        let p = compile_branch(source, &base, l).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        let mut bad = p.clone();
        std::mem::swap(&mut bad.left, &mut bad.right);
        bad.seal = seal(&bad);
        bad.control_witness = Some(bad.seal);
        verify_branch(&bad, &base, l).unwrap();
        verify_branch_witness(&bad).unwrap();
        verify_control_witness(bad.control_witness, bad.seal).unwrap();
        compare_trusted_branch(&p, source, &inputs, l, 2).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        assert_eq!(
            compare_trusted_branch(&bad, source, &inputs, l, 2).unwrap_err(),
            mismatch(MismatchKind::Predicate, "branch", None)
        );
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        let r = execute_branch(&bad, &mut base, l, &off).unwrap();
        assert!(!r.taken_then);
        assert_eq!(scalar(&base.bindings["Y"], ROOT).unwrap(), 7.);
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
    }

    #[test]
    fn runtime_a03e0b2b1_legacy_v2_issued_arm_swap_unissued() {
        let l = Limits::default();
        let off = AtomicBool::new(false);
        let mut base = Session::default();
        base.bindings.insert("N".into(), input(1, 1, vec![-1.], l));
        let prior = base.bindings.clone();
        take_control_issues();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile_branch("if lt(N,0);Y=3;else;Y=7;end;", &base, l).unwrap();
        assert_compiler_issued(4);
        assert_eq!(take_control_issues(), 1);
        let mut bad = p.clone();
        std::mem::swap(&mut bad.yes, &mut bad.no);
        bad.seal = seal(&bad);
        assert_ne!(bad.seal, p.seal);
        assert_eq!(bad.control_witness, p.control_witness);
        verify_branch(&bad, &base, l).unwrap();
        verify_branch_witness(&bad).unwrap();
        assert_eq!(
            execute_branch(&bad, &mut base, l, &off).unwrap_err(),
            err("R_IR_CONTROL_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        unchanged(&base, &prior);
        let mut draft = p.clone();
        draft.control_witness = None;
        assert_eq!(
            execute_branch(&draft, &mut base, l, &off).unwrap_err(),
            err("R_IR_CONTROL_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        assert_eq!(take_control_issues(), 0);
        let r = execute_branch(&p, &mut base, l, &off).unwrap();
        assert!(r.taken_then);
        assert_eq!(scalar(&base.bindings["Y"], ROOT).unwrap(), 3.);
        assert_compiler_replay(3);
        assert_eq!(take_control_issues(), 0);
    }

    #[test]
    fn runtime_a03e0b2a_legacy_v2_inactive_witness() {
        let l = Limits::default();
        let off = AtomicBool::new(false);
        let mut base = Session::default();
        base.bindings.insert("A".into(), input(1, 1, vec![1.], l));
        base.bindings.insert("B".into(), input(1, 1, vec![2.], l));
        base.bindings.insert("N".into(), input(1, 1, vec![1.], l));
        let prior = base.bindings.clone();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile_branch("if lt(N,2);Y=A;else;Y=B;end;", &base, l).unwrap();
        assert_compiler_issued(4);
        let mut bad = p.clone();
        bad.no.binds[0].1 = bad.no.inputs.iter().position(|(n, _)| n == "A").unwrap();
        bad.no.seal = fingerprint(&bad.no);
        bad.seal = seal(&bad);
        assert_ne!(bad.no.seal, p.no.seal);
        verify_branch(&bad, &base, l).unwrap();
        assert_eq!(
            execute_branch(&bad, &mut base, l, &off).unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        unchanged(&base, &prior);
        let mut wrong = bad.clone();
        wrong.no.binds[0].0 = "Other".into();
        wrong.no.seal = fingerprint(&wrong.no);
        wrong.seal = seal(&wrong);
        let old = verify_branch(&wrong, &base, l).unwrap_err();
        assert_eq!(old.kind, "R2_JOIN_NAMES");
        assert_eq!(execute_branch(&wrong, &mut base, l, &off).unwrap_err(), old);
        assert_compiler_replay(0);
        unchanged(&base, &prior);
        let r = execute_branch(&p, &mut base, l, &off).unwrap();
        assert!(r.taken_then);
        assert!(Arc::ptr_eq(&base.bindings["Y"], &prior["A"]));
        assert_compiler_replay(3);
    }

    use crate::Matrix;
    fn input(rows: usize, cols: usize, v: Vec<f64>, l: Limits) -> Arc<Value> {
        Arc::new(Value::dense(
            Dense::from_legacy_numeric(
                &Numeric::from(Matrix::new(rows, cols, v).unwrap()),
                l.value,
            )
            .unwrap(),
        ))
    }
    fn num(s: &Session, n: &str, l: Limits) -> Numeric {
        s.bindings[n].to_numeric(l.value).unwrap()
    }
    fn unchanged(s: &Session, b: &BTreeMap<String, Arc<Value>>) {
        assert!(s.bindings.keys().eq(b.keys()));
        for (n, v) in b {
            assert!(Arc::ptr_eq(v, &s.bindings[n]));
        }
    }
    #[test]
    fn runtime_r2_branch_taken_only_and_replay() {
        let l = Limits::default();
        let mut a = Session::default();
        let mut b = Session::default();
        a.bindings.insert("X".into(), input(2, 1, vec![-1., 4.], l));
        b.bindings.insert("X".into(), input(2, 1, vec![0., 4.], l));
        let original_b = b.bindings["X"].clone();
        let source =
            "T=[1 1 2;2 2 3];S=sparse(T,2,2);if lt(X(1),0);Y=spmv(S,X);else;Y=X;end;Z=Y(end);";
        let p = compile_branch(source, &a, l).unwrap();
        let cancel = AtomicBool::new(false);
        let yes = execute_branch(&p, &mut a, l, &cancel).unwrap();
        let no = execute_branch(&p, &mut b, l, &cancel).unwrap();
        assert_eq!((yes.taken_then, no.taken_then), (true, false));
        assert_eq!(
            (yes.predicate_evaluations, no.predicate_evaluations),
            (1, 1)
        );
        assert_eq!((yes.products, no.products), (1, 0));
        assert_eq!((yes.csr_adapter_builds, no.csr_adapter_builds), (1, 0));
        assert_eq!((yes.constructors, no.constructors), (1, 1));
        assert_eq!(yes.kernels, no.kernels + 1);
        assert_eq!(yes.estimate, no.estimate);
        assert_eq!(num(&a, "Y", l).real().values(), &[-2., 12.]);
        assert_eq!(num(&a, "Z", l).scalar().unwrap(), 12.);
        assert_eq!(num(&b, "Y", l).real().values(), &[0., 4.]);
        assert_eq!(num(&b, "Z", l).scalar().unwrap(), 4.);
        assert!(Arc::ptr_eq(&original_b, &b.bindings["Y"]));
        let mut z = Session::default();
        let p = compile_branch("if lt(-0,0);Y=1;else;Y=-0;end;", &z, l).unwrap();
        let r = execute_branch(&p, &mut z, l, &cancel).unwrap();
        assert!(!r.taken_then);
        assert_eq!(
            num(&z, "Y", l).scalar().unwrap().to_bits(),
            (-0.0f64).to_bits()
        );
        println!(
            "RUNTIME_R2 exact true/false branch replay, one product vs zero, signed-zero false, alias pointer equality, conservative shared estimate: {yes:?} {no:?}"
        );
    }
    #[test]
    fn runtime_r2_static_typed_join_and_control_refusals() {
        let l = Limits::default();
        let base = Session::default();
        for (source, kind) in [
            ("if lt(0,1);Y=1;else;Z=2;end;", "R2_JOIN_NAMES"),
            ("if lt(0,1);Y=1;else;Y=[1 2];end;", "R2_JOIN_TYPE"),
            ("if lt([1 2],1);Y=1;else;Y=2;end;", "R2_PREDICATE_TYPE"),
            ("if 1;Y=1;else;Y=2;end;", "R2_PREDICATE"),
            ("if lt(0,1);Y=1;else;Q=missing;Y=2;end;", "R_UNKNOWN_NAME"),
            ("if lt(0,1);Y=1;else;end;", "R2_EMPTY_ARM"),
            (
                "if lt(0,1);if lt(0,1);Y=1;else;Y=2;end;else;Y=3;end;",
                "R2_CONTROL",
            ),
            ("if lt(0,1);Y=1;else;Y=2;end;for i=1;", "R2_CONTROL"),
            ("if lt(0,1);Y=1;else;Y=2;end;while q;", "R2_CONTROL"),
            ("if lt(0,1);Y=1;else;Y=2;", "R2_CONTROL"),
        ] {
            let e = compile_branch(source, &base, l).unwrap_err();
            assert_eq!((e.kind, e.kernels_started), (kind, 0), "{source}");
        }
        let source = "if lt(1,0);S=sparse([1 1 2;2 2 3],2,2);else;S=sparse([1 1 2],2,2);end;";
        let p = compile_branch(source, &base, l).unwrap();
        assert_eq!(p.join["S"].nnz, 2);
        let mut b = Session::default();
        let r = execute_branch(&p, &mut b, l, &AtomicBool::new(false)).unwrap();
        assert!(!r.taken_then);
        let Value::SparseCsc(c) = b.bindings["S"].as_ref() else {
            panic!()
        };
        assert_eq!(c.stored_entries(), 1);
        let tight = Limits {
            value: Policy {
                max_nnz: 1,
                ..l.value
            },
            ..l
        };
        assert!(compile_branch(source, &base, tight).is_err());
        println!(
            "RUNTIME_R2 ten exact zero-kernel static refusals, sparse join upper nnz=2, selected=1, max_nnz=1 fails closed even dead arm"
        );
    }
    #[test]
    fn runtime_r2_resealed_shape_bounds_and_aggregate_limits() {
        let l = Limits::default();
        let mut base = Session::default();
        let p = compile_branch("if lt(0,1);Y=1;else;Y=2;end;", &base, l).unwrap();
        let cancel = AtomicBool::new(false);
        let mut q = p.clone();
        q.left = usize::MAX;
        q.seal = seal(&q);
        assert_eq!(
            execute_branch(&q, &mut base, l, &cancel).unwrap_err().kind,
            "R_IR_REGISTER"
        );
        let mut q = p.clone();
        q.join.clear();
        q.seal = seal(&q);
        assert_eq!(
            execute_branch(&q, &mut base, l, &cancel).unwrap_err().kind,
            "R2_JOIN_SIGNATURE"
        );
        let mut q = p.clone();
        q.no.inst[0].op = Op::Flatten(99999);
        q.no.seal = fingerprint(&q.no);
        q.seal = seal(&q);
        assert_eq!(
            execute_branch(&q, &mut base, l, &cancel).unwrap_err().kind,
            "R_IR_REGISTER"
        );
        let mut q = p.clone();
        q.span.end = usize::MAX;
        q.seal = seal(&q);
        assert_eq!(
            execute_branch(&q, &mut base, l, &cancel).unwrap_err().kind,
            "R2_IDENTITY"
        );
        let e = verify_branch(&p, &base, l).unwrap();
        for (l, kind) in [
            (
                Limits {
                    work: e.work - 1,
                    ..l
                },
                "R_WORK_LIMIT",
            ),
            (
                Limits {
                    payload: e.payload - 1,
                    ..l
                },
                "R_PAYLOAD_LIMIT",
            ),
        ] {
            let f = execute_branch(&p, &mut base, l, &cancel).unwrap_err();
            assert_eq!((f.kind, f.kernels_started), (kind, 0));
        }
        assert!(base.bindings.is_empty());
        println!(
            "RUNTIME_R2 malformed resealed dead-arm register, predicate, join, span and one-short aggregate resource limit refused before execution"
        );
    }
    #[test]
    fn runtime_r2_late_failure_and_cooperative_cancel_transaction() {
        let l = Limits::default();
        let mut bad = Session::default();
        bad.bindings.insert("X".into(), input(1, 1, vec![1.], l));
        bad.bindings
            .insert("T".into(), input(1, 3, vec![0., 1., 2.], l));
        let before = bad.bindings.clone();
        let source = "A=7;if lt(X,2);S=sparse(T,1,1);else;S=sparse([1 1 5],1,1);end;Y=spmv(S,X);";
        let p = compile_branch(source, &bad, l).unwrap();
        let f = execute_branch(&p, &mut bad, l, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(f.kind, "R_TRIPLET_INDEX");
        assert!(f.kernels_started >= 3);
        unchanged(&bad, &before);
        let mut good = Session {
            bindings: before.clone(),
        };
        good.bindings.insert("X".into(), input(1, 1, vec![3.], l));
        let before = good.bindings.clone();
        for point in [
            Checkpoint::Entry,
            Checkpoint::Kernel,
            Checkpoint::BeforePredicate,
            Checkpoint::AfterPredicate,
            Checkpoint::BeforeCommit,
        ] {
            let fail = execute_branch_with_probe(&p, &mut good, l, &mut |c, k| {
                c == point && (c != Checkpoint::Kernel || k >= 1)
            })
            .unwrap_err();
            assert_eq!(fail.kind, "R_CANCELLED");
            if point == Checkpoint::Entry {
                assert_eq!(fail.kernels_started, 0);
            }
            if point == Checkpoint::BeforeCommit {
                assert!(fail.kernels_started >= 4);
            }
            unchanged(&good, &before);
        }
        let r = execute_branch(&p, &mut good, l, &AtomicBool::new(false)).unwrap();
        assert!(!r.taken_then);
        assert_eq!(num(&good, "Y", l).scalar().unwrap(), 15.);
        assert_eq!(r.products, 1);
        assert!(Arc::ptr_eq(&before["T"], &good.bindings["T"]));
        println!(
            "RUNTIME_R2 selected dynamic triplet failure rolled back, unselected invalid indices never executed, five cooperative cancellation phases rolled back, valid alternate yields15. {r:?}"
        );
    }
}

#[test]
fn runtime_r21_cumulative_cancellation_across_regions() {
    let l = Limits::default();
    let source = "A=3;if lt(A,4);Y=5;else;Y=9;end;Z=Y(1);";
    let mut base = Session::default();
    let plan = compile_branch(source, &base, l).unwrap();
    let mut seen = Vec::new();
    let f = execute_branch_with_probe(&plan, &mut base, l, &mut |c, k| {
        if c == Checkpoint::Kernel {
            seen.push(k);
            k >= 3
        } else {
            false
        }
    })
    .unwrap_err();
    assert_eq!((f.kind, f.kernels_started), ("R_CANCELLED", 3));
    assert!(seen.windows(2).all(|w| w[0] <= w[1]));
    assert!(base.bindings.is_empty());
    // With no cancellation: A literal, comparison literal, selected Y literal,
    // post scalar indexing. The original session stays empty until commit.
    let r = execute_branch(&plan, &mut base, l, &AtomicBool::new(false)).unwrap();
    assert_eq!(r.kernels, 4);
    assert_eq!(scalar(&base.bindings["Z"], ROOT).unwrap(), 5.);
    println!("RUNTIME_R21 cumulative cancellation count3, no mutation; successful 4 kernels");
}

#[test]
fn runtime_r4_legacy_branch_has_no_ordinary_gemm() {
    let l = Limits::default();
    let source = "if lt(0,1);Y=gemm_f64([1],[2]);else;Y=0;end;";
    let f = compile_branch(source, &Session::default(), l).unwrap_err();
    assert_eq!((f.kind, f.kernels_started), ("R_UNSUPPORTED_CALL", 0));
}

#[test]
fn runtime_r7_literal_branch_aggregate_bound() {
    let l = Limits::default();
    let base = Session::default();
    let mut p = compile_branch(
        "if lt(1,2)\nY=[1 2 3 4 5 6];\nelse\nY=[1 2 3 4 5 6];\nend\n",
        &base,
        l,
    )
    .unwrap();
    for q in [&mut p.yes, &mut p.no] {
        let one = q
            .inst
            .iter()
            .find(|i| matches!(&i.op,Op::Literal(l) if l.shape.logical()==6))
            .unwrap()
            .clone();
        for _ in 0..700 {
            q.inst.push(one.clone());
        }
        assert!(literal_words(q).unwrap() <= MAX_LITERAL_WORDS);
        q.seal = fingerprint(q);
    }
    p.seal = seal(&p);
    let e = verify_branch(&p, &base, l).unwrap_err();
    assert_eq!((e.kind, e.kernels_started), ("R_IR_LITERAL", 0));
}

#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RepeatMeta {
    pub(super) count: String,
    pub(super) count_span: Span,
    pub(super) max: u64,
    pub(super) max_span: Span,
    pub(super) header: Span,
    pub(super) end: Span,
}
#[cfg(feature = "runtime-foundation-experimental")]
struct RepeatAst {
    pre: Vec<Stmt>,
    body: Vec<Stmt>,
    post: Vec<Stmt>,
    meta: RepeatMeta,
}
#[cfg(feature = "runtime-foundation-experimental")]
#[rustfmt::skip] fn parse_repeat(source: &str) -> R<RepeatAst> {
    let mut p = Parser {
        tokens: lex(source)?,
        at: 0, native_infix:false, #[cfg(feature="runtime-mixed-array-experimental")] array_args:false,
    };
    let mut count = 0;
    let pre = assignments(&mut p, Some("repeat"), &mut count)?;
    let start = p.next()?.span.start;
    p.expect(&Tok::LP)?;
    let t = p.next()?;
    let Tok::Name(name) = t.kind else {
        return Err(err("R_A03C_COUNT", t.span));
    };
    let count_span = t.span;
    p.expect(&Tok::Comma)?;
    let t = p.next()?;
    let max_span = t.span;
    let raw = source
        .get(max_span.start..max_span.end)
        .ok_or(err("R_A03C_MAX", max_span))?;
    if !matches!(t.kind, Tok::Num(_))
        || raw.is_empty()
        || !raw.bytes().all(|b| b.is_ascii_digit())
        || (raw.len() > 1 && raw.starts_with('0'))
    {
        return Err(err("R_A03C_MAX", max_span));
    }
    let max = raw
        .parse::<u64>()
        .ok()
        .filter(|n| *n <= 64)
        .ok_or(err("R_A03C_MAX", max_span))?;
    let header = Span {
        start,
        end: p.expect(&Tok::RP)?.span.end,
    };
    separator(&mut p, header)?;
    let body = assignments(&mut p, Some("end"), &mut count)?;
    let end = p.next()?.span;
    if p.peek().is_some() {
        separator(&mut p, end)?;
    }
    let post = assignments(&mut p, None, &mut count)?;
    if body.is_empty() {
        return Err(err("R_A03C_SYNTAX", header));
    }
    if pre.iter().chain(&body).chain(&post).any(|s| s.name == name) {
        return Err(err("R_A03C_READONLY", count_span));
    }
    Ok(RepeatAst {
        pre,
        body,
        post,
        meta: RepeatMeta {
            count: name,
            count_span,
            max,
            max_span,
            header,
            end,
        },
    })
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Debug)]
pub(super) struct RepeatRegions {
    pub(super) source: Arc<str>,
    pub(super) source_digest: [u8; 32],
    pub(super) meta: RepeatMeta,
    pub(super) pre: Plan,
    pub(super) body: Plan,
    pub(super) post: Plan,
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn compile_repeat_regions(source: &str, inputs: &Sig, l: Limits) -> R<RepeatRegions> {
    let a = parse_repeat(source)?;
    if !inputs.get(&a.meta.count).copied().is_some_and(scalar_desc) {
        return Err(err("R_A03C_COUNT", a.meta.count_span));
    }
    if inputs.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    let (source, source_digest) = own_source(source);
    let (pre, _) = region(&source, source_digest, inputs, a.pre, None, l, 7)?;
    let entry = output(&pre)?;
    let (body, _) = region(&source, source_digest, &entry, a.body, None, l, 7)?;
    // Post uses loop-entry descriptors, including zero-trip. Verify each body bind separately below.
    let (post, _) = region(&source, source_digest, &entry, a.post, None, l, 7)?;
    let r = RepeatRegions {
        source,
        source_digest,
        meta: a.meta,
        pre,
        body,
        post,
    };
    verify_repeat_source(&r, inputs)?;
    Ok(r)
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn verify_repeat_source(r: &RepeatRegions, inputs: &Sig) -> R<()> {
    if r.source.len() > 128 * 1024
        || !r.source.is_ascii()
        || r.source_digest != crate::content_digest::sha256_direct(r.source.as_bytes())
    {
        return Err(err("R_A03C_CAPABILITY", ROOT));
    }
    let a = parse_repeat(&r.source)?;
    if a.meta != r.meta {
        return Err(err("R_A03C_CAPABILITY", r.meta.header));
    }
    if !inputs.get(&r.meta.count).copied().is_some_and(scalar_desc) {
        return Err(err("R_A03C_COUNT", r.meta.count_span));
    }
    let mut instructions = 1;
    let mut binds = 0;
    let mut words = 1; // repeat control plus one inline MAX word
    for (p, ast, start, end) in [
        (&r.pre, &a.pre, 0, r.meta.header.start),
        (&r.body, &a.body, r.meta.header.end, r.meta.end.start),
        (&r.post, &a.post, r.meta.end.end, r.source.len()),
    ] {
        if p.inst.len() > 4096
            || p.binds.len() > 512
            || p.inputs.len() > 128
            || p.version != 7
            || p.source != r.source
            || p.source_digest != r.source_digest
            || p.seal != fingerprint(p)
            || !p
                .binds
                .iter()
                .map(|(n, _)| n)
                .eq(ast.iter().map(|s| &s.name))
            || p.inst.iter().any(|i| {
                if matches!(i.op, Op::Input(_)) {
                    i.span != ROOT
                } else {
                    i.span.start < start || i.span.end > end || i.span.start >= i.span.end
                }
            })
        {
            return Err(err("R_A03C_CAPABILITY", r.meta.header));
        }
        if p.binds.iter().any(|(n, _)| n == &r.meta.count) {
            return Err(err("R_A03C_READONLY", r.meta.count_span));
        }
        instructions = checked_add(instructions, p.inst.len() as u64, ROOT)?;
        binds = checked_add(binds, p.binds.len() as u64, ROOT)?;
        words = checked_add(words, literal_words(p)?, ROOT)?;
    }
    if instructions > 4096 || binds > 512 || r.body.binds.is_empty() {
        return Err(err("R_A03C_CAPABILITY", r.meta.header));
    }
    if words > MAX_LITERAL_WORDS {
        return Err(err("R_IR_LITERAL", r.meta.max_span));
    }
    if r.pre.inputs != vector(inputs) {
        return Err(err("R_A03C_CAPABILITY", ROOT));
    }
    let entry = output(&r.pre)?;
    for (n, i) in &r.body.binds {
        let d = reg(&r.body.inst, *i, ROOT)?;
        if entry.get(n) != Some(&d.desc) {
            return Err(err("R_A03C_CARRY", d.span));
        }
    }
    if r.body.inputs != vector(&entry)
        || r.post.inputs != vector(&entry)
        || output(&r.body)? != entry
    {
        return Err(err("R_A03C_CARRY", r.meta.header));
    }
    Ok(())
}

#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CallSite {
    pub(super) target: String,
    pub(super) callee: String,
    pub(super) args: Vec<String>,
    pub(super) span: Span,
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FunctionHeader {
    pub(super) name: String,
    pub(super) ret: String,
    pub(super) formals: Vec<String>,
    pub(super) span: Span,
    pub(super) end: Span,
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Debug)]
pub(super) enum FunctionChunk {
    Region { span: Span, stmts: Vec<Stmt> },
    Call(CallSite),
}
#[cfg(feature = "runtime-foundation-experimental")]
#[derive(Clone, Debug)]
pub(super) struct FunctionAst {
    pub(super) defs: BTreeMap<String, (FunctionHeader, Vec<FunctionChunk>)>,
    pub(super) top: Vec<FunctionChunk>,
}
#[cfg(feature = "runtime-foundation-experimental")]
fn control_name(p: &mut Parser) -> R<(String, Span)> {
    let t = p.next()?;
    match t.kind {
        Tok::Name(n) => Ok((n, t.span)),
        _ => Err(err("R_A03D_SYNTAX", t.span)),
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
fn has_nested_call(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Apply(name, args) => {
            name == "call"
                || args
                    .iter()
                    .any(|a| matches!(a,Arg::Expr(x) if has_nested_call(x)))
        }
        _ => false,
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
fn call_name(arg: Arg, s: Span) -> R<String> {
    match arg {
        Arg::Expr(Expr {
            kind: ExprKind::Name(n),
            ..
        }) => Ok(n),
        Arg::End(_) => Ok("end".into()),
        _ => Err(err("R_A03D_CALL", s)),
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
fn flush_function_region(items: &mut Vec<FunctionChunk>, pending: &mut Vec<Stmt>, span: Span) {
    if !pending.is_empty() {
        items.push(FunctionChunk::Region {
            span,
            stmts: std::mem::take(pending),
        });
    }
}
#[cfg(feature = "runtime-foundation-experimental")]
fn function_items(p: &mut Parser, stop_end: bool, count: &mut usize) -> R<Vec<FunctionChunk>> {
    let mut items = vec![];
    let mut pending = vec![];
    let mut region_span = ROOT;
    skip(p);
    while p.peek().is_some() && !(stop_end && keyword(p, "end")) {
        let (name, lhs) = control_name(p)?;
        if matches!(
            name.as_str(),
            "if" | "else"
                | "end"
                | "for"
                | "while"
                | "function"
                | "return"
                | "break"
                | "continue"
                | "repeat"
        ) {
            return Err(err("R_A03D_SYNTAX", lhs));
        }
        p.expect(&Tok::Eq)?;
        let expr = p.expr(0)?;
        let full = Span {
            start: lhs.start,
            end: expr.span.end,
        };
        if p.peek().is_some() {
            separator(p, expr.span)?;
        }
        if *count >= 512 {
            return Err(err("R_STATEMENT_LIMIT", expr.span));
        }
        *count += 1;
        if matches!(&expr.kind,ExprKind::Apply(n,_) if n=="call") {
            let ExprKind::Apply(_, args) = expr.kind else {
                unreachable!()
            };
            if args.len() < 2 || args.len() > 129 {
                return Err(err("R_A03D_CALL", full));
            }
            let mut args = args.into_iter();
            let callee = call_name(args.next().ok_or(err("R_A03D_CALL", full))?, full)?;
            let args = args.map(|x| call_name(x, full)).collect::<R<Vec<_>>>()?;
            flush_function_region(&mut items, &mut pending, region_span);
            items.push(FunctionChunk::Call(CallSite {
                target: name,
                callee,
                args,
                span: full,
            }));
        } else {
            if has_nested_call(&expr) {
                return Err(err("R_A03D_CALL", expr.span));
            }
            if pending.is_empty() {
                region_span.start = lhs.start;
            }
            region_span.end = expr.span.end;
            pending.push(Stmt { name, expr });
        }
    }
    flush_function_region(&mut items, &mut pending, region_span);
    if items.is_empty() || (stop_end && p.peek().is_none()) {
        return Err(err("R_A03D_SYNTAX", ROOT));
    }
    Ok(items)
}
#[cfg(feature = "runtime-foundation-experimental")]
#[rustfmt::skip] pub(super) fn parse_functions(source: &str) -> R<FunctionAst> {
    let mut p = Parser {
        tokens: lex(source)?,
        at: 0, native_infix:false, #[cfg(feature="runtime-mixed-array-experimental")] array_args:false,
    };
    let mut defs = BTreeMap::new();
    let mut count = 0;
    skip(&mut p);
    while keyword(&p, "function") {
        if defs.len() >= 2 {
            return Err(err("R_A03D_CAPABILITY", p.peek().map_or(ROOT, |t| t.span)));
        }
        let start = p.next()?.span.start;
        let (ret, s) = control_name(&mut p)?;
        p.expect(&Tok::Eq)?;
        let (name, _) = control_name(&mut p)?;
        p.expect(&Tok::LP)?;
        let mut formals = vec![];
        loop {
            let (n, span) = control_name(&mut p)?;
            if n == ret || formals.contains(&n) || formals.len() >= 128 {
                return Err(err("R_A03D_SIGNATURE", span));
            }
            formals.push(n);
            if p.eat(&Tok::Comma).is_none() {
                break;
            }
        }
        let span = Span {
            start,
            end: p.expect(&Tok::RP)?.span.end,
        };
        separator(&mut p, span)?;
        let body = function_items(&mut p, true, &mut count)?;
        let end = p.next()?.span;
        separator(&mut p, end)?;
        if !body.iter().any(|item| match item {
            FunctionChunk::Region { stmts, .. } => stmts.iter().any(|stmt| stmt.name == ret),
            FunctionChunk::Call(c) => c.target == ret,
        }) {
            return Err(err("R_A03D_RETURN", s));
        }
        let h = FunctionHeader {
            name: name.clone(),
            ret,
            formals,
            span,
            end,
        };
        if defs.insert(name, (h, body)).is_some() {
            return Err(err("R_A03D_SIGNATURE", span));
        }
    }
    if defs.is_empty() {
        return Err(err("R_A03D_SYNTAX", ROOT));
    }
    let top = function_items(&mut p, false, &mut count)?;
    let ast = FunctionAst { defs, top };
    function_graph(&ast)?;
    Ok(ast)
}
#[cfg(feature = "runtime-foundation-experimental")]
fn graph_walk(
    a: &FunctionAst,
    items: &[FunctionChunk],
    depth: usize,
    stack: &mut Vec<String>,
    seen: &mut std::collections::BTreeSet<String>,
    count: &mut usize,
    peak: &mut usize,
) -> R<()> {
    for item in items {
        if let FunctionChunk::Call(c) = item {
            let (h, body) = a.defs.get(&c.callee).ok_or(err("R_A03D_CALL", c.span))?;
            if c.args.len() != h.formals.len() {
                return Err(err("R_A03D_SIGNATURE", c.span));
            }
            if stack.contains(&c.callee) || depth >= 2 {
                return Err(err("R_A03D_DEPTH", c.span));
            }
            *count = count
                .checked_add(1)
                .ok_or(err("R_A03D_CAPABILITY", c.span))?;
            if *count > 64 {
                return Err(err("R_A03D_CAPABILITY", c.span));
            }
            *peak = (*peak).max(depth + 1);
            seen.insert(c.callee.clone());
            stack.push(c.callee.clone());
            graph_walk(a, body, depth + 1, stack, seen, count, peak)?;
            stack.pop();
        }
    }
    Ok(())
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn function_graph(a: &FunctionAst) -> R<(usize, usize)> {
    let mut seen = std::collections::BTreeSet::new();
    let (mut count, mut peak) = (0, 0);
    graph_walk(a, &a.top, 0, &mut vec![], &mut seen, &mut count, &mut peak)?;
    if seen.len() != a.defs.len() {
        return Err(err("R_A03D_CALL", ROOT));
    }
    Ok((count, peak))
}
#[cfg(feature = "runtime-foundation-experimental")]
pub(super) fn compile_function_region(
    source: &Arc<str>,
    source_digest: [u8; 32],
    sig: &Sig,
    stmts: Vec<Stmt>,
    l: Limits,
) -> R<Plan> {
    let (p, _) = region(source, source_digest, sig, stmts, None, l, 7)?;
    verify_signature_version(&p, &vector(sig), l, 7)?;
    Ok(p)
}
#[cfg(test)]
mod source_ownership_control_tests {
    use super::*;
    use crate::runtime_foundation::source_ownership_tests::{hex, padded, unit};
    const PUBLIC_BODY: &str =
        " \tA=[1,2;3,4];\nN=1;\nif lt(N,2);\nC=A(:,2);\nelse;\nC=A(:,1);\nend;\nY=C;\n";
    fn regions(p: &BranchPlan) -> [&Plan; 4] {
        [&p.pre, &p.yes, &p.no, &p.post]
    }
    #[test]
    fn runtime_a03e0b1_branch_source_owners_frozen_lf_and_raw_crlf() {
        let l = Limits::default();
        let mut seals = Vec::new();
        for (eol, digest) in [
            (
                "\n",
                "89c3002892e527a6a50c28a7452d64b969b56dae192c3d9544c7f448cce1a7e6",
            ),
            (
                "\r\n",
                "fb763fb91e3a58b46d9c6393281abb853ca917ab2ef70f2fc79575bb78bef617",
            ),
        ] {
            let raw = padded(PUBLIC_BODY, eol);
            let mut caller = raw.clone();
            take_source_ownership_count();
            let p = compile_branch_regions(&caller, Sig::new(), l, 7).unwrap();
            assert_eq!(take_source_ownership_count(), 1);
            caller.clear();
            caller.push_str("caller overwritten");
            drop(caller);
            unit(&p.source, &regions(&p), &raw);
            assert_eq!(hex(p.source_digest), digest);
            assert_eq!(&p.source[p.span.start..p.span.end], "lt(N,2)");
            assert_eq!((p.left, p.right), (1, 2));
            for part in regions(&p) {
                verify_signature_version(part, &part.inputs, l, 7).unwrap();
            }
            if eol == "\n" {
                assert_eq!(
                    hex(p.seal),
                    "c8313aced3120a98abf8d8b708eb84bc80d102eb36cc6c6098ac9f2023190bf6"
                );
                let old = [
                    "c86858d06e09e7e706a41aa6477705072076626dc5d81912308cc354eab9f28b",
                    "151b479e03c8dfa26d3bdff0376117609661f9dbb0c4080c14a7a9010ccd941b",
                    "d70754eee42c681384d5816d39830d50a75f3c23329edf7d471d03da7a0b4d24",
                    "41e01b7edb136ce2a5d950ee551c04a028215b74af99a6f1bce59111867beb4e",
                ];
                for (r, s) in regions(&p).into_iter().zip(old) {
                    assert_eq!(hex(r.seal), s);
                }
                assert_eq!(
                    p.span,
                    Span {
                        start: 131027,
                        end: 131034
                    }
                );
                assert_eq!(
                    p.pre
                        .inst
                        .iter()
                        .map(|i| (i.span.start, i.span.end))
                        .collect::<Vec<_>>(),
                    [(131008, 131017), (131021, 131022), (131032, 131033)]
                );
                assert_eq!(
                    p.yes
                        .inst
                        .iter()
                        .map(|i| (i.span.start, i.span.end))
                        .collect::<Vec<_>>(),
                    [(0, 0), (0, 0), (131038, 131044)]
                );
                assert_eq!(
                    p.no.inst
                        .iter()
                        .map(|i| (i.span.start, i.span.end))
                        .collect::<Vec<_>>(),
                    [(0, 0), (0, 0), (131054, 131060)]
                );
                assert!(p.post.inst.iter().all(|i| i.span == ROOT));
                assert_eq!(p.post.inst.len(), 3);
            }
            seals.push(p.seal);
            let q = compile_branch_regions(&raw, Sig::new(), l, 7).unwrap();
            assert_eq!(take_source_ownership_count(), 1);
            assert!(!Arc::ptr_eq(&p.source, &q.source));
            assert_ne!(p.source.as_ptr(), q.source.as_ptr());
            assert_eq!((p.seal, p.source_digest), (q.seal, q.source_digest));
            unit(&q.source, &regions(&q), &raw);
            let weak = Arc::downgrade(&p.source);
            let child = p.yes.clone();
            let parent = p.clone();
            drop(p);
            drop(parent);
            assert!(weak.upgrade().is_some());
            drop(child);
            assert!(weak.upgrade().is_none());
            assert_eq!(take_source_ownership_count(), 0);
        }
        assert_ne!(seals[0], seals[1]);
        for bad in [
            format!("{}q", padded(PUBLIC_BODY, "\n")),
            "if lt(0,1);Y=2;else;Y=4;end; % 非 ASCII".to_owned(),
        ] {
            take_source_ownership_count();
            assert_eq!(
                compile_branch_regions(&bad, Sig::new(), l, 7).unwrap_err(),
                err("R_SOURCE", ROOT)
            );
            assert_eq!(take_source_ownership_count(), 0);
        }
    }
    #[test]
    fn runtime_a03e0b1_v2_content_equality_and_real_replay() {
        let l = Limits::default();
        let mk = |x: f64| Session {
            bindings: BTreeMap::from([(
                "N".into(),
                Arc::new(
                    Value::from_owned_dense_f64(
                        Shape::new(&[1, 1], l.value).unwrap(),
                        vec![x],
                        l.value,
                    )
                    .unwrap(),
                ),
            )]),
        };
        let raw = padded(
            "A=[1,2;3,4];\nif lt(N,2);\nC=A(:,2);\nelse;\nC=A(:,1);\nend;\nY=C;\n",
            "\r\n",
        );
        take_source_ownership_count();
        let p = compile_branch(&raw, &mk(1.), l).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        assert_eq!(p.version, 2);
        unit(&p.source, &regions(&p), &raw);
        let q = compile_branch(&raw, &mk(2.), l).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        assert_eq!(p.seal, q.seal);
        assert!(!Arc::ptr_eq(&p.source, &q.source));
        let mut split = p.clone();
        split.yes.source = Arc::clone(&q.source); // same bytes, separately owned, no admission tightening
        assert!(!Arc::ptr_eq(&split.source, &split.yes.source));
        for (n, expected) in [(1., [2., 4.]), (2., [1., 3.])] {
            let mut base = mk(n);
            let r = execute_branch(&split, &mut base, l, &AtomicBool::new(false)).unwrap();
            assert_eq!(r.taken_then, n < 2.);
            assert_eq!(
                base.bindings["Y"].dense_canonical_f64(l.value, 16).unwrap(),
                expected
            );
            assert_eq!(take_source_ownership_count(), 0);
        }
        let weak = Arc::downgrade(&p.source);
        drop(p);
        assert!(weak.upgrade().is_some());
        drop(split);
        assert!(weak.upgrade().is_none());
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    #[test]
    fn runtime_a03e0b1_repeat_source_owners_and_real_zero_nonzero_replay() {
        use crate::runtime_foundation::host::{
            Handle, InputSpec, JobLimits, RepeatPlan, execute_repeat,
        };
        let l = Limits::default();
        let d = Desc {
            kind: Kind::DenseF64,
            shape: Shape::new(&[1, 1], l.value).unwrap(),
            nnz: 0,
        };
        let sig = Sig::from([("M".into(), d), ("N".into(), d), ("X".into(), d)]);
        let raw = padded(
            "Saved=X;\nrepeat(N,4)\nX=gemm_f64(M,X);\nend\nY=X;\n",
            "\r\n",
        );
        let mut caller = raw.clone();
        take_source_ownership_count();
        let p = compile_repeat_regions(&caller, &sig, l).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        caller.clear();
        caller.push_str("changed caller");
        drop(caller);
        unit(&p.source, &[&p.pre, &p.body, &p.post], &raw);
        assert_eq!(
            &p.source[p.meta.count_span.start..p.meta.count_span.end],
            "N"
        );
        assert_eq!(&p.source[p.meta.max_span.start..p.meta.max_span.end], "4");
        let q = compile_repeat_regions(&raw, &sig, l).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        assert!(!Arc::ptr_eq(&p.source, &q.source));
        assert_ne!(p.source.as_ptr(), q.source.as_ptr());
        assert_eq!(
            (p.source_digest, p.pre.seal, p.body.seal, p.post.seal),
            (q.source_digest, q.pre.seal, q.body.seal, q.post.seal)
        );
        let mut split = p.clone();
        split.body.source = Arc::clone(&q.source);
        verify_repeat_source(&split, &sig).unwrap();
        let weak = Arc::downgrade(&p.source);
        let child = p.body.clone();
        drop(p);
        drop(split);
        assert!(weak.upgrade().is_some());
        drop(child);
        assert!(weak.upgrade().is_none());
        let specs = [
            InputSpec::dense("M", [1, 1], 8, false),
            InputSpec::dense("N", [1, 1], 8, false),
            InputSpec::dense("X", [1, 1], 8, false),
        ];
        let hp = RepeatPlan::compile(&raw, &specs).unwrap();
        assert_eq!(take_source_ownership_count(), 1);
        let frozen = hp.identity();
        assert_eq!(hp.source_sha256(), q.source_digest);
        for (n, expected) in [(0., 3.), (3., 24.)] {
            let input = vec![
                ("M".into(), Handle::dense([1, 1], vec![2.]).unwrap()),
                ("N".into(), Handle::dense([1, 1], vec![n]).unwrap()),
                ("X".into(), Handle::dense([1, 1], vec![3.]).unwrap()),
            ];
            let r = execute_repeat(
                &hp,
                &input,
                &[],
                JobLimits::default(),
                &AtomicBool::new(false),
            )
            .unwrap();
            assert_eq!(r.get("Y").unwrap().as_f64().unwrap(), [expected]);
            assert_eq!(r.receipt.total_kernels, n as usize);
            assert_eq!(hp.identity(), frozen);
            assert_eq!(take_source_ownership_count(), 0);
        }
        for bad in [
            format!("{raw}q"),
            "repeat(N,1);X=M;end; % 非 ASCII".to_owned(),
        ] {
            assert_eq!(
                compile_repeat_regions(&bad, &sig, l).unwrap_err(),
                err("R_SOURCE", ROOT)
            );
            assert_eq!(take_source_ownership_count(), 0);
        }
    }
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub(super) fn compile_csc_mixed_region(
    source: &Arc<str>,
    source_digest: [u8; 32],
    sig: &Sig,
    stmts: Vec<Stmt>,
    l: Limits,
) -> R<Plan> {
    let (p, _) = region(source, source_digest, sig, stmts, None, l, 8)?;
    verify_signature_version(&p, &vector(sig), l, 8)?;
    Ok(p)
}

#[cfg(feature = "runtime-mixed-array-experimental")]
pub(super) fn compile_array_mixed_region(
    source: &Arc<str>,
    source_digest: [u8; 32],
    sig: &Sig,
    stmts: Vec<Stmt>,
    l: Limits,
) -> R<Plan> {
    let (p, _) = region(source, source_digest, sig, stmts, None, l, 9)?;
    verify_signature_version(&p, &vector(sig), l, 9)?;
    Ok(p)
}
