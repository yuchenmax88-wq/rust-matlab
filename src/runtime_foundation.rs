//! Private first vertical slice: immutable typed Value, separate lexer/AST,
//! verified register IR and transactional CPU execution. Not MATLAB syntax
//! compatibility; the feature-gated facade is separate from Workspace::eval.
use crate::value_foundation::{
    Csc, DType, Dense, Endian, FloatPolicy, Policy, Quote, Shape, Value, csc_quote, dense_quote,
};
use crate::{CsrMatrix, Numeric};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    start: usize,
    end: usize,
}
#[derive(Debug, PartialEq, Eq)]
struct Failure {
    kind: &'static str,
    span: Span,
    kernels_started: usize,
}
type R<T> = Result<T, Failure>;
fn err(kind: &'static str, span: Span) -> Failure {
    Failure {
        kind,
        span,
        kernels_started: 0,
    }
}
fn checked_add(a: u64, b: u64, s: Span) -> R<u64> {
    a.checked_add(b).ok_or(err("R_RESOURCE_OVERFLOW", s))
}
fn checked_mul(a: u64, b: u64, s: Span) -> R<u64> {
    a.checked_mul(b).ok_or(err("R_RESOURCE_OVERFLOW", s))
}
const ROOT: Span = Span { start: 0, end: 0 };
#[derive(Clone, Copy, Debug)]
struct Limits {
    value: Policy,
    work: u64,
    payload: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            value: Policy::default(),
            work: 200_000_000,
            payload: 16 * 1024 * 1024,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Name(String),
    Num(f64),
    Eq,
    LB,
    RB,
    LP,
    RP,
    Comma,
    Semi,
    Nl,
    Colon,
}
#[derive(Clone, Debug)]
struct Token {
    kind: Tok,
    span: Span,
}
fn lex(src: &str) -> R<Vec<Token>> {
    if src.len() > 128 * 1024 || !src.is_ascii() {
        return Err(err("R_SOURCE", ROOT));
    }
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        if matches!(b[i], b' ' | b'\t' | b'\r') {
            i += 1;
            continue;
        }
        if b[i] == b'%' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let start = i;
        let kind = match b[i] {
            b'=' => {
                i += 1;
                Tok::Eq
            }
            b'[' => {
                i += 1;
                Tok::LB
            }
            b']' => {
                i += 1;
                Tok::RB
            }
            b'(' => {
                i += 1;
                Tok::LP
            }
            b')' => {
                i += 1;
                Tok::RP
            }
            b',' => {
                i += 1;
                Tok::Comma
            }
            b';' => {
                i += 1;
                Tok::Semi
            }
            b'\n' => {
                i += 1;
                Tok::Nl
            }
            b':' => {
                i += 1;
                Tok::Colon
            }
            c if c.is_ascii_alphabetic() => {
                i += 1;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                let name = &src[start..i];
                if !crate::identifier(name) {
                    return Err(err("R_LEX_NAME", Span { start, end: i }));
                }
                Tok::Name(name.to_owned())
            }
            c if c.is_ascii_digit() || matches!(c, b'+' | b'-' | b'.') => {
                if matches!(b[i], b'+' | b'-') {
                    i += 1;
                }
                let (num, _) = crate::number_prefix(&src[i..]);
                i += num.len();
                if i == start || num.is_empty() {
                    return Err(err(
                        "R_LEX_NUMBER",
                        Span {
                            start,
                            end: (i + 1).min(src.len()),
                        },
                    ));
                }
                let val = crate::validation::finite_decimal(&src[start..i])
                    .map_err(|_| err("R_LEX_NUMBER", Span { start, end: i }))?;
                Tok::Num(val)
            }
            _ => {
                return Err(err(
                    "R_LEX_UNSUPPORTED",
                    Span {
                        start,
                        end: start + 1,
                    },
                ));
            }
        };
        if out.len() >= 8192 {
            return Err(err("R_TOKEN_LIMIT", Span { start, end: i }));
        }
        out.push(Token {
            kind,
            span: Span { start, end: i },
        });
    }
    Ok(out)
}
#[derive(Clone, Debug)]
struct Expr {
    kind: ExprKind,
    span: Span,
}
#[derive(Clone, Debug)]
enum ExprKind {
    Number(f64),
    Literal {
        rows: usize,
        cols: usize,
        row_major: Vec<f64>,
    },
    Name(String),
    Apply(String, Vec<Arg>),
}
#[derive(Clone, Debug)]
enum Arg {
    All(Span),
    End(Span),
    Expr(Expr),
}
#[derive(Clone, Debug)]
struct Stmt {
    name: String,
    expr: Expr,
}
struct Parser {
    tokens: Vec<Token>,
    at: usize,
}
impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }
    fn next(&mut self) -> R<Token> {
        let v = self
            .tokens
            .get(self.at)
            .cloned()
            .ok_or(err("R_PARSE_EOF", self.peek().map_or(ROOT, |t| t.span)))?;
        self.at += 1;
        Ok(v)
    }
    fn eat(&mut self, k: &Tok) -> Option<Token> {
        if self.peek().is_some_and(|t| &t.kind == k) {
            let v = self.tokens[self.at].clone();
            self.at += 1;
            Some(v)
        } else {
            None
        }
    }
    fn expect(&mut self, k: &Tok) -> R<Token> {
        self.eat(k)
            .ok_or(err("R_PARSE", self.peek().map_or(ROOT, |t| t.span)))
    }
    fn parse(mut self) -> R<Vec<Stmt>> {
        let mut out = Vec::new();
        while self.peek().is_some() {
            if self.eat(&Tok::Semi).is_some() || self.eat(&Tok::Nl).is_some() {
                continue;
            }
            let id = self.next()?;
            let Tok::Name(name) = id.kind else {
                return Err(err("R_EXPECT_ASSIGNMENT", id.span));
            };
            self.expect(&Tok::Eq)?;
            let expr = self.expr(0)?;
            if self
                .peek()
                .is_some_and(|t| !matches!(t.kind, Tok::Semi | Tok::Nl))
            {
                return Err(err("R_STATEMENT_END", self.peek().unwrap().span));
            }
            if out.len() >= 512 {
                return Err(err("R_STATEMENT_LIMIT", expr.span));
            }
            out.push(Stmt { name, expr });
        }
        Ok(out)
    }
    fn expr(&mut self, depth: usize) -> R<Expr> {
        if depth > 8 {
            return Err(err("R_DEPTH", self.peek().map_or(ROOT, |t| t.span)));
        }
        let t = self.next()?;
        match t.kind {
            Tok::Num(v) => Ok(Expr {
                kind: ExprKind::Number(v),
                span: t.span,
            }),
            Tok::Name(name) => {
                if self.eat(&Tok::LP).is_none() {
                    return Ok(Expr {
                        kind: ExprKind::Name(name),
                        span: t.span,
                    });
                }
                let mut args = Vec::new();
                loop {
                    if args.len() >= 4 {
                        return Err(err("R_ARG_LIMIT", t.span));
                    }
                    if let Some(col) = self.eat(&Tok::Colon) {
                        args.push(Arg::All(col.span));
                    } else if self
                        .peek()
                        .is_some_and(|v| matches!(&v.kind,Tok::Name(n) if n=="end"))
                    {
                        args.push(Arg::End(self.next()?.span));
                    } else {
                        args.push(Arg::Expr(self.expr(depth + 1)?));
                    }
                    if self.eat(&Tok::Comma).is_none() {
                        break;
                    }
                }
                let end = self.expect(&Tok::RP)?.span.end;
                Ok(Expr {
                    kind: ExprKind::Apply(name, args),
                    span: Span {
                        start: t.span.start,
                        end,
                    },
                })
            }
            Tok::LB => {
                let mut values = Vec::new();
                let mut cols = 0;
                let mut ncol = 0;
                let mut rows = 0;
                let end;
                loop {
                    let num = self.next()?;
                    let Tok::Num(v) = num.kind else {
                        return Err(err("R_MATRIX_LITERAL", num.span));
                    };
                    values.push(v);
                    ncol += 1;
                    if self.eat(&Tok::Comma).is_some() {
                        continue;
                    }
                    if let Some(close) = self.eat(&Tok::RB) {
                        if cols != 0 && cols != ncol {
                            return Err(err("R_RECTANGULAR", close.span));
                        }
                        cols = ncol;
                        rows += 1;
                        end = close.span.end;
                        break;
                    }
                    if self.eat(&Tok::Semi).is_some() {
                        if cols == 0 {
                            cols = ncol;
                        } else if cols != ncol {
                            return Err(err("R_RECTANGULAR", num.span));
                        }
                        ncol = 0;
                        rows += 1;
                        continue;
                    }
                    if !self.peek().is_some_and(|next| {
                        matches!(next.kind, Tok::Num(_)) && next.span.start > num.span.end
                    }) {
                        return Err(err("R_MATRIX_SEPARATOR", num.span));
                    }
                }
                Ok(Expr {
                    kind: ExprKind::Literal {
                        rows,
                        cols,
                        row_major: values,
                    },
                    span: Span {
                        start: t.span.start,
                        end,
                    },
                })
            }
            _ => Err(err("R_EXPR", t.span)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    DenseF64,
    CscF64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Desc {
    kind: Kind,
    shape: Shape,
    nnz: u64,
}
fn desc(v: &Value, span: Span) -> R<Desc> {
    let shape = v.shape();
    if shape.axes().len() != 2 || shape.logical() == 0 {
        return Err(err("R_VALUE_SHAPE", span));
    }
    match v {
        Value::Dense(v) if v.dtype() == DType::F64 && v.finite_policy() => Ok(Desc {
            kind: Kind::DenseF64,
            shape,
            nnz: 0,
        }),
        Value::SparseCsc(v) if v.finite_policy() => Ok(Desc {
            kind: Kind::CscF64,
            shape,
            nnz: v.stored_entries() as u64,
        }),
        _ => Err(err("R_VALUE_TYPE", span)),
    }
}
impl Desc {
    fn dims(self) -> (u64, u64) {
        let [r, c] = self.shape.axes() else {
            unreachable!()
        };
        (*r, *c)
    }
    fn quote(self, p: Policy, s: Span) -> R<Quote> {
        match self.kind {
            Kind::DenseF64 => dense_quote(self.shape, DType::F64, p),
            Kind::CscF64 => csc_quote(self.shape, self.nnz, p),
        }
        .map_err(|_| err("R_VALUE_RESOURCE", s))
    }
    fn admits(self, actual: Self) -> bool {
        self.kind == actual.kind && self.shape == actual.shape && actual.nnz <= self.nnz
    }
}
fn dense_desc(r: u64, c: u64, p: Policy, s: Span) -> R<Desc> {
    if r == 0 || c == 0 {
        return Err(err("R_VALUE_SHAPE", s));
    }
    let shape = Shape::new(&[r, c], p).map_err(|_| err("R_VALUE_SHAPE", s))?;
    let d = Desc {
        kind: Kind::DenseF64,
        shape,
        nnz: 0,
    };
    d.quote(p, s)?;
    Ok(d)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GemmProfile {
    OrdinaryF64V1,
}
#[derive(Clone, Debug)]
enum Op {
    Input(usize),
    Literal {
        shape: Shape,
        bytes: Vec<u8>,
    },
    Flatten(usize),
    Column(usize, u64),
    Scalar(usize, u64, u64),
    MakeCsc {
        source: usize,
        rows: u64,
        cols: u64,
    },
    Spmv {
        matrix: usize,
        rhs: usize,
    },
    GemmF64 {
        left: usize,
        right: usize,
        profile: GemmProfile,
    },
}
#[derive(Clone, Debug)]
struct Inst {
    op: Op,
    desc: Desc,
    span: Span,
}
#[derive(Clone, Debug)]
struct Plan {
    version: u32,
    source: String,
    source_digest: [u8; 32],
    seal: [u8; 32],
    inputs: Vec<(String, Desc)>,
    inst: Vec<Inst>,
    binds: Vec<(String, usize)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cost {
    output: u64,
    scratch: u64,
    work: u64,
}
fn reg(prior: &[Inst], i: usize, s: Span) -> R<&Inst> {
    prior.get(i).ok_or(err("R_IR_REGISTER", s))
}
use crate::matrix::f3_ordinary as ordinary;
fn gemm_failure(e: ordinary::Reject, s: Span, k: usize) -> Failure {
    use ordinary::Reject::*;
    Failure {
        kind: match e {
            Shape => "R4_GEMM_SHAPE",
            Work => "R4_GEMM_WORK",
            Size | OutputCapacity | Allocation => "R4_GEMM_RESOURCE",
            Length | Layout => "R4_GEMM_LAYOUT",
            NonFiniteInput => "R4_GEMM_NONFINITE_INPUT",
            NonFiniteOutput => "R4_GEMM_NONFINITE_OUTPUT",
        },
        span: s,
        kernels_started: k,
    }
}
fn ordinary_dims(d: Desc, s: Span) -> R<(usize, usize)> {
    if d.kind != Kind::DenseF64 {
        return Err(err("R4_GEMM_TYPE", s));
    }
    let (r, c) = d.dims();
    Ok((
        usize::try_from(r).map_err(|_| err("R4_GEMM_SHAPE", s))?,
        usize::try_from(c).map_err(|_| err("R4_GEMM_SHAPE", s))?,
    ))
}
fn gemm_quote(a: Desc, b: Desc, p: Policy, s: Span) -> R<(Desc, ordinary::OrdinaryQuote)> {
    let a_dims = ordinary_dims(a, s)?;
    let b_dims = ordinary_dims(b, s)?;
    let q = ordinary::ordinary_f64_v1_quote(
        a_dims,
        b_dims,
        usize::MAX,
        usize::try_from(p.max_payload).unwrap_or(usize::MAX),
    )
    .map_err(|e| gemm_failure(e, s, 0))?;
    let d = dense_desc(q.shape[0] as u64, q.shape[1] as u64, p, s)?;
    Ok((d, q))
}
fn infer(
    op: &Op,
    prior: &[Inst],
    inputs: &[(String, Desc)],
    p: Policy,
    s: Span,
) -> R<(Desc, Cost)> {
    let (d, scratch, work, output) = match op {
        Op::Input(i) => {
            let d = inputs.get(*i).ok_or(err("R_IR_INPUT", s))?.1;
            (d, 0, 0, 0)
        }
        Op::Literal { shape, bytes } => {
            if shape.axes().len() != 2
                || shape.logical() == 0
                || !bytes.len().is_multiple_of(8)
                || bytes
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .any(|w| !f64::from_bits(u64::from_le_bytes(*w)).is_finite())
            {
                return Err(err("R_IR_LITERAL", s));
            }
            let d = Desc {
                kind: Kind::DenseF64,
                shape: *shape,
                nnz: 0,
            };
            let q = d.quote(p, s)?;
            if bytes.len() as u64 != checked_mul(shape.logical(), 8, s)? {
                return Err(err("R_IR_LITERAL", s));
            }
            (d, 0, q.validation_words, q.payload_bytes)
        }
        Op::Flatten(i) | Op::Column(i, _) | Op::Scalar(i, _, _) => {
            let d = reg(prior, *i, s)?.desc;
            let (r, c) = d.dims();
            if d.kind != Kind::DenseF64 {
                return Err(err("R_INDEX_TYPE", s));
            }
            let (rr, cc) = match op {
                Op::Flatten(_) => (d.shape.logical(), 1),
                Op::Column(_, j) => {
                    if *j >= c {
                        return Err(err("R_INDEX", s));
                    }
                    (r, 1)
                }
                Op::Scalar(_, i, j) => {
                    if *i >= r || *j >= c {
                        return Err(err("R_INDEX", s));
                    }
                    (1, 1)
                }
                _ => unreachable!(),
            };
            let o = dense_desc(rr, cc, p, s)?;
            let q = o.quote(p, s)?;
            (o, 0, q.validation_words, q.payload_bytes)
        }
        Op::MakeCsc { source, rows, cols } => {
            let t = reg(prior, *source, s)?.desc;
            let (nnz, width) = t.dims();
            if t.kind != Kind::DenseF64
                || width != 3
                || *rows == 0
                || *cols == 0
                || *rows > crate::limits::MATRIX_ELEMENTS as u64
                || *cols > crate::limits::MATRIX_ELEMENTS as u64
                || nnz > crate::limits::SPARSE_ENTRIES as u64
                || t.shape.logical() > crate::limits::MATRIX_ELEMENTS as u64
            {
                return Err(err("R_SPARSE_INPUT", s));
            }
            let shape = Shape::new(&[*rows, *cols], p).map_err(|_| err("R_SPARSE_SHAPE", s))?;
            let o = Desc {
                kind: Kind::CscF64,
                shape,
                nnz: nnz.min(shape.logical()),
            };
            let q = o.quote(p, s)?;
            // Conservative logical scratch: borrowed dense->old Numeric
            // copy, triplet vectors/old clone+sorting reserve, CSR offsets
            // and entries, CSC conversion scratch (final value separate).
            let scratch = checked_add(
                checked_add(t.quote(p, s)?.payload_bytes, checked_mul(nnz, 160, s)?, s)?,
                checked_add(
                    checked_mul(checked_add(*rows, 1, s)?, 8, s)?,
                    q.payload_bytes,
                    s,
                )?,
                s,
            )?;
            let work = checked_add(
                checked_mul(nnz, 64, s)?,
                checked_add(checked_add(*rows, *cols, s)?, q.validation_words, s)?,
                s,
            )?;
            (o, scratch, work, q.payload_bytes)
        }
        Op::Spmv { matrix, rhs } => {
            let a = reg(prior, *matrix, s)?.desc;
            let b = reg(prior, *rhs, s)?.desc;
            let (r, c) = a.dims();
            let (rb, cb) = b.dims();
            if a.kind != Kind::CscF64 || b.kind != Kind::DenseF64 || c != rb {
                return Err(err("R_SPMV_SHAPE", s));
            }
            if r > crate::limits::MATRIX_ELEMENTS as u64
                || c > crate::limits::MATRIX_ELEMENTS as u64
                || a.nnz > crate::limits::SPARSE_ENTRIES as u64
                || b.shape.logical() > crate::limits::MATRIX_ELEMENTS as u64
                || checked_mul(r, cb, s)? > crate::limits::MATRIX_ELEMENTS as u64
            {
                return Err(err("R_SPMV_LEGACY_LIMIT", s));
            }
            let adapter_bytes = checked_add(
                checked_mul(a.nnz, 64, s)?,
                checked_mul(checked_add(r, 1, s)?, 8, s)?,
                s,
            )?;
            let adapter_words = checked_add(
                checked_add(checked_mul(a.nnz, 8, s)?, checked_add(r, 1, s)?, s)?,
                checked_add(c, 1, s)?,
                s,
            )?;
            if adapter_bytes > p.max_payload || adapter_words > p.max_validation {
                return Err(err("R_CSR_ADAPTER_RESOURCE", s));
            }
            let work_mul = checked_mul(a.nnz, cb, s)?;
            if work_mul > crate::limits::LINEAR_WORK as u64 {
                return Err(err("R_SPMV_WORK", s));
            }
            let o = dense_desc(r, cb, p, s)?;
            let q = o.quote(p, s)?;
            let conversion = checked_add(
                checked_mul(a.nnz, 64, s)?,
                checked_mul(checked_add(r, 1, s)?, 8, s)?,
                s,
            )?;
            let scratch = checked_add(
                conversion,
                checked_add(b.quote(p, s)?.payload_bytes, q.payload_bytes, s)?,
                s,
            )?;
            let work = checked_add(
                checked_add(checked_mul(a.nnz, 64, s)?, checked_add(r, c, s)?, s)?,
                checked_add(work_mul, q.validation_words, s)?,
                s,
            )?;
            (o, scratch, work, q.payload_bytes)
        }
        Op::GemmF64 {
            left,
            right,
            profile: GemmProfile::OrdinaryF64V1,
        } => {
            let (d, q) = gemm_quote(
                reg(prior, *left, s)?.desc,
                reg(prior, *right, s)?.desc,
                p,
                s,
            )?;
            let v = d.quote(p, s)?;
            (
                d,
                0,
                checked_add(q.work as u64, v.validation_words, s)?,
                v.payload_bytes,
            )
        }
    };
    Ok((
        d,
        Cost {
            output,
            scratch,
            work,
        },
    ))
}
fn fingerprint(p: &Plan) -> [u8; 32] {
    // In-process private plan integrity, not a portable serialized ABI.
    let text = format!(
        "{:?}{:?}{:?}{:?}{:?}",
        p.version, p.source_digest, p.inputs, p.inst, p.binds
    );
    crate::content_digest::sha256(text.as_bytes())
}
#[derive(Default)]
struct Session {
    bindings: BTreeMap<String, Arc<Value>>,
}
struct Compiler {
    p: Policy,
    plan: Plan,
    env: BTreeMap<String, usize>,
}
impl Compiler {
    fn emit(&mut self, op: Op, s: Span) -> R<usize> {
        if self.plan.inst.len() >= 4096 {
            return Err(err("R_REGISTER_LIMIT", s));
        }
        let (desc, _) = infer(&op, &self.plan.inst, &self.plan.inputs, self.p, s)?;
        let i = self.plan.inst.len();
        self.plan.inst.push(Inst { op, desc, span: s });
        Ok(i)
    }
    fn lower(&mut self, e: Expr) -> R<usize> {
        let s = e.span;
        match e.kind {
            ExprKind::Name(name) => self.env.get(&name).copied().ok_or(err("R_UNKNOWN_NAME", s)),
            ExprKind::Number(v) => {
                let shape = Shape::new(&[1, 1], self.p).map_err(|_| err("R_SHAPE", s))?;
                self.emit(
                    Op::Literal {
                        shape,
                        bytes: v.to_bits().to_le_bytes().to_vec(),
                    },
                    s,
                )
            }
            ExprKind::Literal {
                rows,
                cols,
                row_major,
            } => {
                let shape = Shape::new(&[rows as u64, cols as u64], self.p)
                    .map_err(|_| err("R_SHAPE", s))?;
                dense_quote(shape, DType::F64, self.p).map_err(|_| err("R_VALUE_RESOURCE", s))?;
                let mut bytes = Vec::with_capacity(row_major.len() * 8);
                for col in 0..cols {
                    for row in 0..rows {
                        bytes.extend_from_slice(
                            &row_major[row * cols + col].to_bits().to_le_bytes(),
                        );
                    }
                }
                self.emit(Op::Literal { shape, bytes }, s)
            }
            ExprKind::Apply(name, args) => {
                if let Some(&i) = self.env.get(&name) {
                    let d = self.plan.inst[i].desc;
                    let (r, c) = d.dims();
                    if d.kind != Kind::DenseF64 {
                        return Err(err("R_INDEX_TYPE", s));
                    }
                    let index = |a: &Arg, axis: u64, shadow: bool| -> R<u64> {
                        match a {
                            Arg::End(_) if !shadow => Ok(axis - 1),
                            Arg::End(sp) => Err(err("R_END_SHADOW", *sp)),
                            Arg::Expr(Expr {
                                kind: ExprKind::Number(v),
                                span,
                            }) if *v >= 1. && v.fract() == 0. && *v <= axis as f64 => {
                                Ok(*v as u64 - 1)
                            }
                            Arg::Expr(e) => Err(err("R_INDEX", e.span)),
                            Arg::All(sp) => Err(err("R_INDEX", *sp)),
                        }
                    };
                    let shadow = self.env.contains_key("end");
                    match args.as_slice() {
                        [Arg::All(_)] => self.emit(Op::Flatten(i), s),
                        [Arg::All(_), j] => self.emit(Op::Column(i, index(j, c, shadow)?), s),
                        [ri, cj] => self.emit(
                            Op::Scalar(i, index(ri, r, shadow)?, index(cj, c, shadow)?),
                            s,
                        ),
                        [a] => {
                            let x = index(a, d.shape.logical(), shadow)?;
                            self.emit(Op::Scalar(i, x % r, x / r), s)
                        }
                        _ => Err(err("R_INDEX_ARITY", s)),
                    }
                } else {
                    let ex = |a: Arg| match a {
                        Arg::Expr(e) => Ok(e),
                        Arg::All(sp) | Arg::End(sp) => Err(err("R_FUNCTION_ARG", sp)),
                    };
                    let dim = |a: Arg| -> R<u64> {
                        match a {
                            Arg::Expr(Expr {
                                kind: ExprKind::Number(v),
                                span: _,
                            }) if v >= 1. && v.fract() == 0. && v <= 100000. => Ok(v as u64),
                            Arg::Expr(e) => Err(err("R_DIM_LITERAL", e.span)),
                            Arg::All(sp) | Arg::End(sp) => Err(err("R_DIM_LITERAL", sp)),
                        }
                    };
                    let mut args = args.into_iter();
                    match (name.as_str(), args.len()) {
                        ("sparse", 3) => {
                            let source = self.lower(ex(args.next().unwrap())?)?;
                            let rows = dim(args.next().unwrap())?;
                            let cols = dim(args.next().unwrap())?;
                            self.emit(Op::MakeCsc { source, rows, cols }, s)
                        }
                        ("spmv", 2) => {
                            let matrix = self.lower(ex(args.next().unwrap())?)?;
                            let rhs = self.lower(ex(args.next().unwrap())?)?;
                            self.emit(Op::Spmv { matrix, rhs }, s)
                        }
                        ("gemm_f64", 2) if self.plan.version == 4 => {
                            let left = self.lower(ex(args.next().unwrap())?)?;
                            let right = self.lower(ex(args.next().unwrap())?)?;
                            self.emit(
                                Op::GemmF64 {
                                    left,
                                    right,
                                    profile: GemmProfile::OrdinaryF64V1,
                                },
                                s,
                            )
                        }
                        _ => Err(err("R_UNSUPPORTED_CALL", s)),
                    }
                }
            }
        }
    }
}
#[cfg(test)]
fn compile(source: &str, base: &Session, l: Limits) -> R<Plan> {
    let ast = Parser {
        tokens: lex(source)?,
        at: 0,
    }
    .parse()?;
    if ast.is_empty() {
        return Err(err("R_EMPTY_SOURCE", ROOT));
    }
    if base.bindings.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    let inputs = base
        .bindings
        .iter()
        .map(|(n, v)| Ok((n.clone(), desc(v, ROOT)?)))
        .collect::<R<Vec<_>>>()?;
    let plan = compile_ast(source, ast, inputs, l)?;
    verify(&plan, base, l)?;
    Ok(plan)
}
fn compile_signature(source: &str, inputs: Vec<(String, Desc)>, l: Limits) -> R<Plan> {
    compile_signature_version(source, inputs, l, 1)
}
fn compile_signature_version(
    source: &str,
    inputs: Vec<(String, Desc)>,
    l: Limits,
    version: u32,
) -> R<Plan> {
    let ast = Parser {
        tokens: lex(source)?,
        at: 0,
    }
    .parse()?;
    if ast.is_empty() {
        return Err(err("R_EMPTY_SOURCE", ROOT));
    }
    if inputs.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    compile_ast_version(source, ast, inputs, l, version)
}
#[cfg(test)]
fn compile_ast(source: &str, ast: Vec<Stmt>, inputs: Vec<(String, Desc)>, l: Limits) -> R<Plan> {
    compile_ast_version(source, ast, inputs, l, 1)
}
fn compile_ast_version(
    source: &str,
    ast: Vec<Stmt>,
    inputs: Vec<(String, Desc)>,
    l: Limits,
    version: u32,
) -> R<Plan> {
    let plan = Plan {
        version,
        source: source.to_owned(),
        source_digest: crate::content_digest::sha256(source.as_bytes()),
        seal: [0; 32],
        inputs,
        inst: vec![],
        binds: vec![],
    };
    let mut c = Compiler {
        p: l.value,
        plan,
        env: BTreeMap::new(),
    };
    for i in 0..c.plan.inputs.len() {
        let name = c.plan.inputs[i].0.clone();
        let r = c.emit(Op::Input(i), ROOT)?;
        c.env.insert(name, r);
    }
    for stmt in ast {
        let r = c.lower(stmt.expr)?;
        c.env.insert(stmt.name.clone(), r);
        c.plan.binds.push((stmt.name, r));
        if c.env.len() > 128 {
            return Err(err("R_BINDINGS", ROOT));
        }
    }
    c.plan.seal = fingerprint(&c.plan);
    verify_signature_version(&c.plan, &c.plan.inputs, l, version)?;
    Ok(c.plan)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Estimate {
    work: u64,
    payload: u64,
}
#[cfg(test)]
fn verify_signature(plan: &Plan, actual: &[(String, Desc)], l: Limits) -> R<Estimate> {
    verify_signature_version(plan, actual, l, 1)
}
fn verify_signature_version(
    plan: &Plan,
    actual: &[(String, Desc)],
    l: Limits,
    version: u32,
) -> R<Estimate> {
    if !matches!(version, 1 | 4)
        || plan.version != version
        || plan.source_digest != crate::content_digest::sha256(plan.source.as_bytes())
        || plan.seal != fingerprint(plan)
    {
        return Err(err("R_PLAN_IDENTITY", ROOT));
    }
    if version == 1
        && plan
            .inst
            .iter()
            .any(|i| matches!(&i.op, Op::GemmF64 { .. }))
    {
        return Err(err("R_PLAN_PROFILE", ROOT));
    }
    if plan.inputs.len() != actual.len()
        || plan.inst.len() > 4096
        || plan.binds.len() > 512
        || !plan
            .inputs
            .iter()
            .map(|(name, _)| name)
            .eq(actual.iter().map(|(n, _)| n))
        || plan.inputs.iter().any(|(n, _)| !crate::identifier(n))
        || plan.binds.iter().any(|(n, _)| !crate::identifier(n))
        || plan
            .inputs
            .iter()
            .map(|(name, _)| name)
            .chain(plan.binds.iter().map(|(name, _)| name))
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            > 128
    {
        return Err(err("R_PLAN_SHAPE", ROOT));
    }
    let mut payload = 0;
    let mut work = 0;
    let mut scratch = 0;
    for (name, d) in &plan.inputs {
        let a = actual
            .iter()
            .find(|(n, _)| n == name)
            .ok_or(err("R_INPUT_SIGNATURE", ROOT))?
            .1;
        if !d.admits(a) {
            return Err(err("R_INPUT_SIGNATURE", ROOT));
        }
        payload = checked_add(payload, d.quote(l.value, ROOT)?.payload_bytes, ROOT)?;
    }
    for (i, ins) in plan.inst.iter().enumerate() {
        let (d, c) = infer(&ins.op, &plan.inst[..i], &plan.inputs, l.value, ins.span)?;
        if d != ins.desc {
            return Err(err("R_IR_TYPE", ins.span));
        }
        payload = checked_add(payload, c.output, ins.span)?;
        work = checked_add(work, c.work, ins.span)?;
        scratch = scratch.max(c.scratch);
    }
    // Conservative: charge even staged references as if copies, and keep
    // all register payloads until commit; no whole-workspace value clone.
    for (_, r) in &plan.binds {
        let d = reg(&plan.inst, *r, ROOT)?.desc;
        payload = checked_add(payload, d.quote(l.value, ROOT)?.payload_bytes, ROOT)?;
    }
    payload = checked_add(payload, scratch, ROOT)?;
    if work > l.work {
        return Err(err("R_WORK_LIMIT", ROOT));
    }
    if payload > l.payload {
        return Err(err("R_PAYLOAD_LIMIT", ROOT));
    }
    Ok(Estimate { work, payload })
}
#[cfg(test)]
fn verify(plan: &Plan, base: &Session, l: Limits) -> R<Estimate> {
    if plan.version != 1
        || plan.source_digest != crate::content_digest::sha256(plan.source.as_bytes())
        || plan.seal != fingerprint(plan)
    {
        return Err(err("R_PLAN_IDENTITY", ROOT));
    }
    let actual = base
        .bindings
        .iter()
        .map(|(n, v)| Ok((n.clone(), desc(v, ROOT)?)))
        .collect::<R<Vec<_>>>()?;
    verify_signature(plan, &actual, l)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Receipt {
    estimate: Estimate,
    kernels: usize,
    constructors: usize,       // first-class sparse value constructions
    csr_adapter_builds: usize, // explicit CSC -> existing CSR per product
    products: usize,
}
#[cfg(test)]
fn eval_verified(
    plan: &Plan,
    base: &Session,
    l: Limits,
    estimate: Estimate,
    cancel: &mut impl FnMut(Span, usize) -> R<()>,
) -> R<(Vec<Arc<Value>>, Receipt)> {
    eval_verified_mode(plan, base, l, estimate, cancel, None)
}
fn eval_verified_mode(
    plan: &Plan,
    base: &Session,
    l: Limits,
    estimate: Estimate,
    cancel: &mut impl FnMut(Span, usize) -> R<()>,
    mut view: Option<&mut views_runtime::EvalState>,
) -> R<(Vec<Arc<Value>>, Receipt)> {
    let mut receipt = Receipt {
        estimate,
        kernels: 0,
        constructors: 0,
        csr_adapter_builds: 0,
        products: 0,
    };
    let mut regs: Vec<Arc<Value>> = Vec::with_capacity(plan.inst.len());
    for (at, ins) in plan.inst.iter().enumerate() {
        let s = ins.span;
        cancel(s, receipt.kernels)?;
        let dense = |i: usize| match regs[i].as_ref() {
            Value::Dense(d) => Ok(d),
            _ => Err(err("R_EXEC_TYPE", s)),
        };
        let sparse = |i: usize| match regs[i].as_ref() {
            Value::SparseCsc(d) => Ok(d),
            _ => Err(err("R_EXEC_TYPE", s)),
        };
        let value: Arc<Value> = match &ins.op {
            Op::Input(i) => base.bindings[&plan.inputs[*i].0].clone(),
            op => {
                receipt.kernels += 1;
                let value = match op {
                    Op::Literal { shape, bytes } => Value::dense(
                        Dense::from_wire(
                            *shape,
                            DType::F64,
                            bytes,
                            Endian::Little,
                            FloatPolicy::Finite,
                            l.value,
                        )
                        .map_err(|_| Failure {
                            kind: "R_LITERAL",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?,
                    ),
                    Op::Flatten(i) => {
                        if let Some(v) = view.as_deref_mut() {
                            regs[*i]
                                .view_flatten(l.value, v.resident())
                                .map_err(|_| Failure {
                                    kind: "R3_VIEW_LAYOUT",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                })?
                        } else {
                            let d = dense(*i)?;
                            Value::dense(
                                Dense::from_wire(
                                    ins.desc.shape,
                                    DType::F64,
                                    d.raw(),
                                    Endian::Little,
                                    FloatPolicy::Finite,
                                    l.value,
                                )
                                .map_err(|_| Failure {
                                    kind: "R_FLATTEN",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                })?,
                            )
                        }
                    }
                    Op::Column(i, col) => {
                        if let Some(v) = view.as_deref_mut() {
                            regs[*i]
                                .view_column(*col, l.value, v.resident())
                                .map_err(|_| Failure {
                                    kind: "R3_VIEW_LAYOUT",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                })?
                        } else {
                            Value::dense(dense(*i)?.column(*col, l.value).map_err(|_| Failure {
                                kind: "R_COLUMN",
                                span: s,
                                kernels_started: receipt.kernels,
                            })?)
                        }
                    }
                    Op::Scalar(i, r, c) => {
                        let w = if view.is_some() {
                            regs[*i].dense_word(&[*r, *c], 0)
                        } else {
                            dense(*i)?.word(&[*r, *c], 0)
                        }
                        .map_err(|_| Failure {
                            kind: "R_INDEX",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?;
                        Value::dense(
                            Dense::from_wire(
                                ins.desc.shape,
                                DType::F64,
                                w,
                                Endian::Little,
                                FloatPolicy::Finite,
                                l.value,
                            )
                            .map_err(|_| Failure {
                                kind: "R_INDEX",
                                span: s,
                                kernels_started: receipt.kernels,
                            })?,
                        )
                    }
                    Op::MakeCsc { source, rows, cols } => {
                        receipt.constructors += 1;
                        let d = if let Some(v) = view.as_deref_mut() {
                            v.numeric(
                                *source,
                                &regs[*source],
                                l,
                                s,
                                receipt.kernels,
                                "R_SPARSE_INPUT",
                            )?
                        } else {
                            dense(*source)?
                                .to_legacy_numeric(l.value)
                                .map_err(|_| Failure {
                                    kind: "R_SPARSE_INPUT",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                })?
                        }
                        .into_real()
                        .map_err(|_| Failure {
                            kind: "R_SPARSE_INPUT",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?;
                        let mut t = Vec::with_capacity(d.dims().0);
                        for row in d.values().as_chunks::<3>().0 {
                            let (r, c) = (row[0], row[1]);
                            if !(1. ..=*rows as f64).contains(&r)
                                || !(1. ..=*cols as f64).contains(&c)
                                || r.fract() != 0.
                                || c.fract() != 0.
                            {
                                return Err(Failure {
                                    kind: "R_TRIPLET_INDEX",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                });
                            }
                            t.push((r as usize - 1, c as usize - 1, row[2]));
                        }
                        let csr = CsrMatrix::from_triplets(*rows as usize, *cols as usize, &t)
                            .map_err(|_| Failure {
                                kind: "R_TRIPLET_KERNEL",
                                span: s,
                                kernels_started: receipt.kernels,
                            })?;
                        Value::SparseCsc(Csc::from_legacy_csr(&csr, l.value).map_err(|_| {
                            Failure {
                                kind: "R_CSC_ADAPTER",
                                span: s,
                                kernels_started: receipt.kernels,
                            }
                        })?)
                    }
                    Op::Spmv { matrix, rhs } => {
                        receipt.products += 1;
                        receipt.csr_adapter_builds += 1;
                        let a = sparse(*matrix)?
                            .to_legacy_csr(l.value)
                            .map_err(|_| Failure {
                                kind: "R_CSR_ADAPTER",
                                span: s,
                                kernels_started: receipt.kernels,
                            })?;
                        let b = if let Some(v) = view.as_deref_mut() {
                            v.numeric(*rhs, &regs[*rhs], l, s, receipt.kernels, "R_DENSE_ADAPTER")?
                        } else {
                            dense(*rhs)?
                                .to_legacy_numeric(l.value)
                                .map_err(|_| Failure {
                                    kind: "R_DENSE_ADAPTER",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                })?
                        }
                        .into_real()
                        .map_err(|_| Failure {
                            kind: "R_DENSE_ADAPTER",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?;
                        let y = Numeric::from(a.product(&b).map_err(|_| Failure {
                            kind: "R_SPMV_KERNEL",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?);
                        Value::dense(Dense::from_legacy_numeric(&y, l.value).map_err(|_| {
                            Failure {
                                kind: "R_OUTPUT_ADAPTER",
                                span: s,
                                kernels_started: receipt.kernels,
                            }
                        })?)
                    }
                    Op::GemmF64 {
                        left,
                        right,
                        profile: GemmProfile::OrdinaryF64V1,
                    } => {
                        if plan.version != 4 {
                            return Err(Failure {
                                kind: "R_PLAN_PROFILE",
                                span: s,
                                kernels_started: receipt.kernels,
                            });
                        }
                        let v = view.as_deref_mut().ok_or(Failure {
                            kind: "R_PLAN_PROFILE",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?;
                        v.gemm(
                            (at, *left, *right),
                            (&regs[*left], &regs[*right]),
                            l,
                            (s, receipt.kernels),
                        )?
                    }
                    Op::Input(_) => unreachable!(),
                };
                Arc::new(value)
            }
        };
        let actual = if let Some(v) = view.as_deref_mut() {
            v.observe(at, ins, &regs, &value, l, receipt.kernels)?
        } else {
            desc(&value, s)?
        };
        if !ins.desc.admits(actual) {
            return Err(Failure {
                kind: "R_OUTPUT_TYPE",
                span: s,
                kernels_started: receipt.kernels,
            });
        }
        regs.push(value);
        cancel(s, receipt.kernels)?;
    }
    Ok((regs, receipt))
}
#[cfg(test)]
fn execute(plan: &Plan, base: &mut Session, l: Limits) -> R<Receipt> {
    let estimate = verify(plan, base, l)?;
    let (regs, receipt) = eval_verified(plan, base, l, estimate, &mut |_, _| Ok(()))?;
    // Only success reaches any mutation. Existing input values stay borrowed
    // behind Arc; aliases bind the same immutable object.
    for (name, r) in &plan.binds {
        base.bindings.insert(name.clone(), regs[*r].clone());
    }
    Ok(receipt)
}
#[cfg(test)]
mod control;
mod views_runtime;
#[cfg(feature = "runtime-foundation-experimental")]
pub(crate) use views_runtime::run_ordinary_result;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Matrix;
    fn numeric(x: &Session, name: &str, l: Limits) -> Numeric {
        x.bindings[name].to_numeric(l.value).unwrap()
    }
    fn input(rows: usize, cols: usize, v: Vec<f64>, l: Limits) -> Arc<Value> {
        Arc::new(Value::dense(
            Dense::from_legacy_numeric(
                &Numeric::from(Matrix::new(rows, cols, v).unwrap()),
                l.value,
            )
            .unwrap(),
        ))
    }
    #[test]
    fn runtime_r1_compiled_indexing_sparse_alias_and_transaction() {
        let l = Limits::default();
        let mut a = Session::default();
        let source = "A=[1 3;2 4]; B=A(:); C=A(:,end); D=B(4);";
        let p = compile(source, &a, l).unwrap();
        let receipt = execute(&p, &mut a, l).unwrap();
        assert_eq!(receipt.kernels, 4);
        assert_eq!(numeric(&a, "B", l).real().values(), &[1., 2., 3., 4.]);
        assert_eq!(numeric(&a, "B", l).dims(), (4, 1));
        assert_eq!(numeric(&a, "C", l).real().values(), &[3., 4.]);
        assert_eq!(numeric(&a, "C", l).dims(), (2, 1));
        assert_eq!(numeric(&a, "D", l).scalar().unwrap(), 4.);
        let mut z = Session::default();
        let zero_plan = compile("Z=-0e-400;", &z, l).unwrap();
        execute(&zero_plan, &mut z, l).unwrap();
        assert_eq!(
            numeric(&z, "Z", l).scalar().unwrap().to_bits(),
            (-0_f64).to_bits()
        );
        assert_eq!(
            compile("Z=1e-400;", &Session::default(), l)
                .unwrap_err()
                .kind,
            "R_LEX_NUMBER"
        );
        assert_eq!(
            compile("Z=-1e-400;", &Session::default(), l)
                .unwrap_err()
                .kind,
            "R_LEX_NUMBER"
        );
        let mut empty = Session::default();
        let bad = "A=[1 3;2 4]; B=A(0);";
        let e = compile(bad, &empty, l).unwrap_err();
        assert_eq!(e.kind, "R_INDEX");
        assert_eq!(&bad[e.span.start..e.span.end], "0");
        assert!(empty.bindings.is_empty());
        for bad in [
            "A=[1 3;2 4]; B=A(:,end+1);",
            "A=[1 3;2 4]; B=A(3,1);",
            "A=[1,2;3];",
            "for i=1;",
            "A=missing;",
        ] {
            assert!(compile(bad, &empty, l).is_err());
        }
        let mut corrupt = p.clone();
        corrupt.version = 2;
        assert_eq!(
            execute(&corrupt, &mut empty, l).unwrap_err().kind,
            "R_PLAN_IDENTITY"
        );
        let mut corrupt = p.clone();
        corrupt.inst[1].op = Op::Flatten(9999);
        assert_eq!(
            execute(&corrupt, &mut empty, l).unwrap_err().kind,
            "R_PLAN_IDENTITY"
        );
        let mut malformed = corrupt.clone();
        malformed.seal = fingerprint(&malformed);
        assert_eq!(
            execute(&malformed, &mut empty, l).unwrap_err().kind,
            "R_IR_REGISTER"
        );
        let tight = Limits {
            work: receipt.estimate.work - 1,
            ..l
        };
        assert_eq!(
            execute(&p, &mut empty, tight).unwrap_err().kind,
            "R_WORK_LIMIT"
        );
        let tight = Limits {
            payload: receipt.estimate.payload - 1,
            ..l
        };
        assert_eq!(
            execute(&p, &mut empty, tight).unwrap_err().kind,
            "R_PAYLOAD_LIMIT"
        );
        assert!(empty.bindings.is_empty());
        let s = "T=[1 1 2;1 3 -1;2 2 4;2 2 -1;2 3 0]; S=sparse(T,2,3); Alias=S; X=[1 3;2 5;4 7]; Y=spmv(S,X); Z=spmv(Alias,X);";
        let p = compile(s, &empty, l).unwrap();
        let r = execute(&p, &mut empty, l).unwrap();
        assert_eq!(
            (r.constructors, r.csr_adapter_builds, r.products),
            (1, 2, 2)
        );
        assert!(Arc::ptr_eq(&empty.bindings["S"], &empty.bindings["Alias"]));
        let Value::SparseCsc(sparse) = empty.bindings["S"].as_ref() else {
            panic!("not sparse")
        };
        assert_eq!(
            (sparse.shape().axes(), sparse.stored_entries()),
            (&[2, 3][..], 3)
        );
        assert_eq!(
            numeric(&empty, "Y", l).real().values(),
            &[-2., -1., 6., 15.]
        );
        assert_eq!(numeric(&empty, "Y", l), numeric(&empty, "Z", l));
        println!(
            "RUNTIME_R1 index flat/last/scalar exact; zero index compile refusal at original byte span; sparse alias pointer equality and real kernel receipt={r:?}"
        );
    }
    #[test]
    fn runtime_r1_replay_sparse_and_rollback() {
        let l = Limits::default();
        let mut a = Session::default();
        let mut b = Session::default();
        a.bindings
            .insert("X".into(), input(1000, 1, vec![1.; 1000], l));
        b.bindings
            .insert("X".into(), input(1000, 1, vec![2.; 1000], l));
        let source = "T=[1 1 2;500 2 -1;1000 1000 3]; S=sparse(T,1000,1000); Y=spmv(S,X);";
        let p = compile(source, &a, l).unwrap();
        let ra = execute(&p, &mut a, l).unwrap();
        let rb = execute(&p, &mut b, l).unwrap();
        assert_eq!(ra, rb);
        for (x, factor) in [(&a, 1.), (&b, 2.)] {
            let Value::SparseCsc(v) = x.bindings["S"].as_ref() else {
                panic!("not sparse")
            };
            assert_eq!((v.shape().logical(), v.stored_entries()), (1_000_000, 3));
            let y = numeric(x, "Y", l);
            for (i, &v) in y.real().values().iter().enumerate() {
                let expect = match i {
                    0 => 2.,
                    499 => -1.,
                    999 => 3.,
                    _ => 0.,
                };
                assert_eq!(v, expect * factor);
            }
        }
        let mut invalid = Session::default();
        let host = input(1, 3, vec![0., 1., 2.], l);
        invalid.bindings.insert("T".into(), host.clone());
        let p = compile("A=[1 2]; S=sparse(T,2,3);", &invalid, l).unwrap();
        let failure = execute(&p, &mut invalid, l).unwrap_err();
        assert_eq!(
            (failure.kind, failure.kernels_started),
            ("R_TRIPLET_INDEX", 2)
        );
        assert_eq!(invalid.bindings.len(), 1);
        assert!(Arc::ptr_eq(&invalid.bindings["T"], &host));
        assert!(!invalid.bindings.contains_key("A"));
        println!(
            "RUNTIME_R1 compiled once/replayed twice; sparse1000x1000 three entries, outputs1000, distinct exact values; late failure rolled back with base Arc identity; receipt={ra:?}"
        );
    }
    #[test]
    fn runtime_r1_preflight_adapter_and_resealed_input_guards() {
        let l = Limits::default();
        assert_eq!(
            compile("", &Session::default(), l).unwrap_err().kind,
            "R_EMPTY_SOURCE"
        );
        let mut base = Session::default();
        base.bindings.insert("A".into(), input(1, 1, vec![1.], l));
        base.bindings.insert("B".into(), input(1, 1, vec![2.], l));
        let p = compile("C=A;", &base, l).unwrap();
        let mut wrong = p.clone();
        wrong.inputs[1] = wrong.inputs[0].clone();
        wrong.seal = fingerprint(&wrong);
        assert_eq!(
            execute(&wrong, &mut base, l).unwrap_err().kind,
            "R_PLAN_SHAPE"
        );
        let mut wrong = p.clone();
        wrong.binds[0].0 = "not-valid".into();
        wrong.seal = fingerprint(&wrong);
        assert_eq!(
            execute(&wrong, &mut base, l).unwrap_err().kind,
            "R_PLAN_SHAPE"
        );
        assert!(!base.bindings.contains_key("C"));
        let mut wide = Session::default();
        let mut ptr = vec![0; 100001];
        ptr[100000] = 1;
        let s = Csc::from_wire(
            Shape::new(&[1, 100000], l.value).unwrap(),
            &ptr,
            &[0],
            &2_f64.to_le_bytes(),
            Endian::Little,
            FloatPolicy::Finite,
            l.value,
        )
        .unwrap();
        wide.bindings
            .insert("S".into(), Arc::new(Value::SparseCsc(s)));
        wide.bindings
            .insert("X".into(), input(100000, 1, vec![1.; 100000], l));
        let tight = Limits {
            value: Policy {
                max_validation: 100010,
                ..l.value
            },
            ..l
        };
        let e = compile("Y=spmv(S,X);", &wide, tight).unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_CSR_ADAPTER_RESOURCE", 0));
        let mut mono = Session::default();
        let p = compile(
            "T=[1 1 2;1 1 3]; S=sparse(T,1,1); X=4; Y=spmv(S,X);",
            &mono,
            l,
        )
        .unwrap();
        execute(&p, &mut mono, l).unwrap();
        assert_eq!(numeric(&mono, "Y", l).scalar().unwrap(), 20.);
        println!(
            "RUNTIME_R1 static adapter one-short refuses before kernels, resealed name errors and exact duplicate constructor"
        );
    }
}

#[test]
fn runtime_r21_legacy_nnz_cap_is_static_even_under_wider_value_policy() {
    let mut l = Limits::default();
    l.value.max_nnz = 300_001;
    l.value.max_payload = 32 * 1024 * 1024;
    l.value.max_validation = 4_000_000;
    l.payload = 128 * 1024 * 1024;
    let mut base = Session::default();
    let mut ptr = Vec::with_capacity(1001);
    let mut rows = Vec::with_capacity(300001);
    let mut raw = Vec::with_capacity(300001 * 8);
    ptr.push(0);
    for c in 0..1000 {
        for r in 0..(if c == 0 { 301 } else { 300 }) {
            rows.push(r);
            raw.extend_from_slice(&1f64.to_le_bytes());
        }
        ptr.push(rows.len() as u64);
    }
    assert_eq!(rows.len(), 300001);
    let s = Csc::from_wire(
        Shape::new(&[301, 1000], l.value).unwrap(),
        &ptr,
        &rows,
        &raw,
        Endian::Little,
        FloatPolicy::Finite,
        l.value,
    )
    .unwrap();
    let x = Dense::from_wire(
        Shape::new(&[1000, 1], l.value).unwrap(),
        DType::F64,
        &vec![0u8; 8000],
        Endian::Little,
        FloatPolicy::Finite,
        l.value,
    )
    .unwrap();
    base.bindings
        .insert("S".into(), Arc::new(Value::SparseCsc(s)));
    base.bindings.insert("X".into(), Arc::new(Value::dense(x)));
    let e = compile("Y=spmv(S,X);", &base, l).unwrap_err();
    assert_eq!((e.kind, e.kernels_started), ("R_SPMV_LEGACY_LIMIT", 0));
    assert_eq!(base.bindings.len(), 2);
    println!(
        "RUNTIME_R21 stores valid CSC nnz=300001 under explicit Value policy; legacy CSR request rejected during compilation, zero kernels"
    );
}
