//! Private first vertical slice: immutable typed Value, separate lexer/AST,
//! verified register IR and transactional CPU execution. Not MATLAB syntax
//! compatibility; the feature-gated facade is separate from Workspace::eval.
use crate::value_foundation::{
    Csc, DType, Dense, Policy, Quote, Shape, Value, csc_quote, dense_quote,
};
#[cfg(test)]
use crate::value_foundation::{Endian, FloatPolicy};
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
    Plus,
    Minus,
    DotStar,
    DotSlash,
    Star,
}
#[derive(Clone, Debug)]
struct Token {
    kind: Tok,
    span: Span,
}
fn lex(src: &str) -> R<Vec<Token>> {
    lex_mode(src, false)
}
fn lex_mode(src: &str, native_infix: bool) -> R<Vec<Token>> {
    if src.len() > 128 * 1024 || !src.is_ascii() {
        return Err(err("R_SOURCE", ROOT));
    }
    let b = src.as_bytes();
    let mut i = 0;
    let mut out: Vec<Token> = Vec::new();
    let mut matrix = false;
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
        let follows_primary = out
            .last()
            .is_some_and(|t| matches!(t.kind, Tok::Name(_) | Tok::Num(_) | Tok::RP | Tok::RB));
        let kind = match b[i] {
            b'+' | b'-'
                if native_infix
                    && !matrix
                    && (follows_primary
                        || !b
                            .get(i + 1)
                            .is_some_and(|c| c.is_ascii_digit() || *c == b'.')) =>
            {
                let t = if b[i] == b'+' { Tok::Plus } else { Tok::Minus };
                i += 1;
                t
            }
            b'*' if native_infix && !matrix => {
                i += 1;
                Tok::Star
            }
            b'.' if native_infix && !matrix && b.get(i + 1) == Some(&b'*') => {
                i += 2;
                Tok::DotStar
            }
            b'.' if native_infix && !matrix && b.get(i + 1) == Some(&b'/') => {
                i += 2;
                Tok::DotSlash
            }
            b'=' => {
                i += 1;
                Tok::Eq
            }
            b'[' => {
                matrix = true;
                i += 1;
                Tok::LB
            }
            b']' => {
                matrix = false;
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
    #[cfg_attr(not(feature = "runtime-scalable-value-experimental"), allow(dead_code))]
    Infix(Box<Expr>, Vec<(InfixOp, Span, Expr)>),
    #[cfg_attr(not(feature = "runtime-scalable-value-experimental"), allow(dead_code))]
    Group(Box<Expr>),
    #[cfg_attr(not(feature = "runtime-scalable-value-experimental"), allow(dead_code))]
    IndexedAssign {
        target: String,
        target_span: Span,
        lhs: Span,
        args: Vec<Arg>,
        rhs: Box<Expr>,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InfixOp {
    Add,
    Sub,
    Mul,
    Div,
    Gemm,
}

#[derive(Clone, Debug)]
enum Arg {
    All(Span),
    End(Span),
    Expr(Expr),
    Range(Box<IndexRangeAst>),
}
#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "runtime-scalable-value-experimental"), allow(dead_code))]
struct IndexRangeAst {
    first: Arg,
    step: Option<Arg>,
    last: Arg,
    span: Span,
}
impl Arg {
    fn span(&self) -> Span {
        match self {
            Self::All(s) | Self::End(s) => *s,
            Self::Expr(e) => e.span,
            Self::Range(q) => q.span,
        }
    }
}
#[derive(Clone, Debug)]
struct Stmt {
    name: String,
    expr: Expr,
}
#[rustfmt::skip] struct Parser {
    tokens: Vec<Token>,
    at: usize, native_infix:bool, #[cfg(feature="runtime-mixed-array-experimental")] array_args:bool,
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
    fn arguments(&mut self, depth: usize, at: Span) -> R<(Vec<Arg>, usize)> {
        let mut args = Vec::new();
        loop {
            #[cfg(feature = "runtime-mixed-array-experimental")]
            let limit = if self.array_args { 9 } else { 4 };
            #[cfg(not(feature = "runtime-mixed-array-experimental"))]
            let limit = 4;
            if args.len() >= limit {
                return Err(err("R_ARG_LIMIT", at));
            }
            args.push(self.argument(depth)?);
            if self.eat(&Tok::Comma).is_none() {
                break;
            }
        }
        let end = self.expect(&Tok::RP)?.span.end;
        Ok((args, end))
    }
    fn assignment(&mut self) -> R<(Stmt, Span)> {
        let id = self.next()?;
        let Tok::Name(name) = id.kind else {
            return Err(err("R_EXPECT_ASSIGNMENT", id.span));
        };
        if self.native_infix && self.eat(&Tok::LP).is_some() {
            let (args, end) = self.arguments(0, id.span)?;
            let lhs = Span {
                start: id.span.start,
                end,
            };
            self.expect(&Tok::Eq)?;
            let rhs = self.expr(0)?;
            let span = Span {
                start: id.span.start,
                end: rhs.span.end,
            };
            let expr = Expr {
                kind: ExprKind::IndexedAssign {
                    target: name.clone(),
                    target_span: id.span,
                    lhs,
                    args,
                    rhs: Box::new(rhs),
                },
                span,
            };
            return Ok((Stmt { name, expr }, id.span));
        }
        self.expect(&Tok::Eq)?;
        let expr = self.expr(0)?;
        Ok((Stmt { name, expr }, id.span))
    }
    fn parse(mut self) -> R<Vec<Stmt>> {
        let mut out = Vec::new();
        while self.peek().is_some() {
            if self.eat(&Tok::Semi).is_some() || self.eat(&Tok::Nl).is_some() {
                continue;
            }
            let (stmt, _) = self.assignment()?;
            if self
                .peek()
                .is_some_and(|t| !matches!(t.kind, Tok::Semi | Tok::Nl))
            {
                return Err(err("R_STATEMENT_END", self.peek().unwrap().span));
            }
            if out.len() >= 512 {
                return Err(err("R_STATEMENT_LIMIT", stmt.expr.span));
            }
            out.push(stmt);
        }
        Ok(out)
    }
    fn expr(&mut self, depth: usize) -> R<Expr> {
        if self.native_infix {
            self.infix_tier(depth, false)
        } else {
            self.primary(depth)
        }
    }
    fn infix_tier(&mut self, depth: usize, product: bool) -> R<Expr> {
        let first = if product {
            self.primary(depth)?
        } else {
            self.infix_tier(depth, true)?
        };
        let mut tail = Vec::new();
        while let Some(t) = self.peek() {
            let op = match (&t.kind, product) {
                (Tok::Plus, false) => InfixOp::Add,
                (Tok::Minus, false) => InfixOp::Sub,
                (Tok::DotStar, true) => InfixOp::Mul,
                (Tok::DotSlash, true) => InfixOp::Div,
                (Tok::Star, true) => InfixOp::Gemm,
                _ => break,
            };
            let span = self.next()?.span;
            let at = self.peek().map_or(span, |t| t.span);
            if !self
                .peek()
                .is_some_and(|t| matches!(t.kind, Tok::Num(_) | Tok::Name(_) | Tok::LB | Tok::LP))
            {
                return Err(err("R_BINARY_OPERAND", at));
            }
            let rhs = if product {
                self.primary(depth)?
            } else {
                self.infix_tier(depth, true)?
            };
            tail.try_reserve(1)
                .map_err(|_| err("R_NATIVE_METADATA_LIMIT", span))?;
            tail.push((op, span, rhs));
        }
        if tail.is_empty() {
            return Ok(first);
        }
        let span = Span {
            start: first.span.start,
            end: tail.last().expect("nonempty").2.span.end,
        };
        Ok(Expr {
            kind: ExprKind::Infix(Box::new(first), tail),
            span,
        })
    }
    fn selector_part(&mut self, depth: usize) -> R<Arg> {
        if let Some(col) = self.eat(&Tok::Colon) {
            Ok(Arg::All(col.span))
        } else if self
            .peek()
            .is_some_and(|v| matches!(&v.kind,Tok::Name(n) if n=="end"))
        {
            Ok(Arg::End(self.next()?.span))
        } else {
            Ok(Arg::Expr(self.expr(depth + 1)?))
        }
    }
    fn argument(&mut self, depth: usize) -> R<Arg> {
        let first = self.selector_part(depth)?;
        if !self.native_infix || matches!(first, Arg::All(_)) || self.eat(&Tok::Colon).is_none() {
            return Ok(first);
        }
        let second = self.selector_part(depth)?;
        let (step, last) = if self.eat(&Tok::Colon).is_some() {
            (Some(second), self.selector_part(depth)?)
        } else {
            (None, second)
        };
        let span = Span {
            start: first.span().start,
            end: last.span().end,
        };
        Ok(Arg::Range(Box::new(IndexRangeAst {
            first,
            step,
            last,
            span,
        })))
    }
    #[rustfmt::skip]    fn primary(&mut self, depth: usize) -> R<Expr> {
        if depth > 8 {
            return Err(err("R_DEPTH", self.peek().map_or(ROOT, |t| t.span)));
        }
        let t = self.next()?;
        match t.kind {
            Tok::LP if self.native_infix => {
                let e=self.expr(depth+1)?;
                let end=self.expect(&Tok::RP)?.span.end;
                Ok(Expr{kind:ExprKind::Group(Box::new(e)),span:Span{start:t.span.start,end}})
            }
            Tok::Plus|Tok::Minus if self.native_infix=>Err(err("R_BINARY_OPERAND",t.span)),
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
                let (args,end)=self.arguments(depth,t.span)?;
                Ok(Expr {
                    kind: ExprKind::Apply(name, args),
                    span: Span {
                        start: t.span.start,
                        end,
                    },
                })
            }
            Tok::LB => {
                let n = self.tokens[self.at..]
                    .iter()
                    .take_while(|t| !matches!(&t.kind, Tok::RB))
                    .filter(|t| matches!(&t.kind, Tok::Num(_)))
                    .count();
                let mut values = literal_reserve(n, t.span)?;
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
    CooF64,
    CscLuFactor,
    DenseLuFactor,
    DenseCholFactor,
    DenseQrFactor,
    DenseQrResult,
    DenseQrCodFactor,
    DenseC64,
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
        Value::SparseCoo(v) => Ok(Desc {
            kind: Kind::CooF64,
            shape,
            nnz: v.triples.len() as u64,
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
            Kind::CooF64 => crate::value_foundation::coo_quote(self.shape, self.nnz, p),
            Kind::CscLuFactor
            | Kind::DenseLuFactor
            | Kind::DenseCholFactor
            | Kind::DenseQrFactor
            | Kind::DenseQrResult
            | Kind::DenseQrCodFactor
            | Kind::DenseC64 => {
                return Err(err("R_PLAN_PROFILE", s));
            }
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
#[cfg(not(feature = "runtime-scalable-value-experimental"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GemmProfile {
    OrdinaryF64V1,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
type GemmProfile = crate::resource_context_v1::ledger_v1::GemmExecutionProfileV2;

#[cfg(feature = "runtime-scalable-value-experimental")]
fn gemm_profile_tag(profile: GemmProfile) -> u8 {
    use crate::resource_context_v1::ledger_v1::FastGemmBackendV1;
    match profile {
        GemmProfile::OrdinaryF64V1 => 1,
        GemmProfile::OrdinaryFastFmaV1 {
            backend: FastGemmBackendV1::ScalarFma,
        } => 2,
        GemmProfile::OrdinaryFastFmaV1 {
            backend: FastGemmBackendV1::X86V3Fma,
        } => 3,
    }
}

const MAX_LITERAL_WORDS: u64 = 8192;
#[derive(Clone)]
struct Literal {
    shape: Shape,
    value: Arc<Value>,
    raw_le_sha: [u8; 32],
}
impl std::fmt::Debug for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Literal")
            .field("shape", &self.shape)
            .field("raw_le_sha", &self.raw_le_sha)
            .finish()
    }
}
impl Literal {
    fn from_owned(shape: Shape, values: Vec<f64>, p: Policy, s: Span) -> R<Self> {
        let value = Arc::new(
            Value::from_owned_dense_f64(shape, values, p).map_err(|_| err("R_LITERAL", s))?,
        );
        let cap = checked_mul(shape.logical(), 8, s)?;
        let v = value
            .dense_canonical_f64(p, cap)
            .map_err(|_| err("R_IR_LITERAL", s))?;
        let raw_le_sha = crate::content_digest::sha256_f64_le(v).ok_or(err("R_IR_LITERAL", s))?;
        Ok(Self {
            shape,
            value,
            raw_le_sha,
        })
    }
    fn lanes(&self, p: Policy, s: Span) -> R<&[f64]> {
        let shape = self.shape;
        if shape.axes().len() != 2
            || shape.logical() == 0
            || self.value.shape() != shape
            || !matches!(self.value.as_ref(),Value::Dense(d) if d.dtype()==DType::F64&&d.finite_policy())
        {
            return Err(err("R_IR_LITERAL", s));
        }
        dense_quote(shape, DType::F64, p).map_err(|_| err("R_VALUE_RESOURCE", s))?;
        let cap = checked_mul(shape.logical(), 8, s)?;
        let b = self
            .value
            .dense_backing_info(p)
            .map_err(|_| err("R_IR_LITERAL", s))?;
        if b.capacity != cap || b.shape != shape || b.backing_shape != shape || b.offset != 0 {
            return Err(err("R_IR_LITERAL", s));
        }
        self.value
            .dense_canonical_f64(p, cap)
            .map_err(|_| err("R_IR_LITERAL", s))
    }
    fn validate(&self, p: Policy, s: Span) -> R<()> {
        let v = self.lanes(p, s)?;
        if crate::content_digest::sha256_f64_le(v) != Some(self.raw_le_sha) {
            return Err(err("R_IR_LITERAL", s));
        }
        Ok(())
    }
}
fn literal_words(plan: &Plan) -> R<u64> {
    let mut words = 0;
    for ins in &plan.inst {
        let n = match &ins.op {
            Op::Literal(lit) => lit.shape.logical(),
            Op::CowSet(_, _) => 3, // two inline indices and one binary64 word
            _ => 0,
        };
        words = checked_add(words, n, ins.span)?;
        if words > MAX_LITERAL_WORDS {
            return Err(err("R_IR_LITERAL", ins.span));
        }
    }
    Ok(words)
}
fn literal_reserve(n: usize, s: Span) -> R<Vec<f64>> {
    if n as u64 > MAX_LITERAL_WORDS {
        return Err(err("R_IR_LITERAL", s));
    }
    let mut values = Vec::new();
    values
        .try_reserve_exact(n)
        .map_err(|_| err("R_LITERAL", s))?;
    if values.capacity() != n {
        return Err(err("R_VALUE_RESOURCE", s));
    }
    Ok(values)
}
#[derive(Clone, Copy, Debug)]
struct CowEdit {
    row: u64,
    col: u64,
    bits: u64,
}
impl CowEdit {
    fn offset(self, d: Desc, s: Span) -> R<usize> {
        let [r, c] = d.shape.axes() else {
            return Err(err("R_A01_TYPE", s));
        };
        if d.kind != Kind::DenseF64 || d.nnz != 0 || !f64::from_bits(self.bits).is_finite() {
            return Err(err("R_A01_TYPE", s));
        }
        if self.row >= *r || self.col >= *c {
            return Err(err("R_INDEX", s));
        }
        let k = checked_add(checked_mul(self.col, *r, s)?, self.row, s)?;
        usize::try_from(k).map_err(|_| err("R_INDEX", s))
    }
}
#[derive(Clone, Debug)]
#[rustfmt::skip] enum Op { #[cfg(feature="runtime-mixed-array-experimental")] ArrayTransform{source:usize,transform:array_static::ArrayTransform},
    #[cfg(feature="runtime-scalable-value-experimental")]
    ScaleF64(usize, u64),
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeLiteral{shape: Shape, words: Vec<u64>},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeFill{shape: Shape, bits:u64},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeBinary{left:usize,right:usize,kind:crate::value_foundation::views::NativeBinaryF64},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeIndex{source:usize,plan:Box<crate::value_foundation::views::NativeIndexPlan>,view:bool},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeIndexAssign{source:usize,rhs:usize,plan:Box<crate::value_foundation::views::NativeAssignmentPlan>},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDynamicIndex{source:usize,plan:Box<native_layout::NativeDynamicIndexPlan>},
    CowSet(usize, CowEdit),
    NativeCoo(usize),
    NativeSpmv(usize, usize),
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeCscLu { matrix:usize, policy:crate::resource_context_v1::ledger_v1::NativeCscLuPolicyV1 },
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeCscSolve { matrix:usize, factor:usize, rhs:usize, policy:crate::resource_context_v1::ledger_v1::NativeCscLuSolvePolicyV1 },
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDenseLu(usize),
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDenseSolve{matrix:usize,factor:usize,rhs:usize},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDenseChol(usize),
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDenseCholSolve{matrix:usize,factor:usize,rhs:usize},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDenseQr(usize),
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDenseQrRanked(usize),
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeQrCodFactor{matrix:usize,factor:usize,capacity:u64},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeQrCodSolve{matrix:usize,factor:usize,cod:usize,rhs:usize},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeComplex{real:usize,imag:usize},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeComplexProject{source:usize,imag:bool},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeFft{source:usize,inverse:bool},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeDenseQrSolve{matrix:usize,factor:usize,rhs:usize},
    #[cfg(feature="runtime-scalable-value-experimental")]
    NativeQrProject{pair:usize,residual:bool},
    Input(usize),
    Literal(Literal),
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
    #[cfg(feature = "runtime-scalable-value-experimental")]
    native_layout: Option<native_layout::NativeLayout>,
}
#[derive(Clone, Debug)]
struct Plan {
    version: u32,
    source: Arc<str>,
    source_digest: [u8; 32],
    seal: [u8; 32],
    compiler_witness: Option<[u8; 32]>,
    inputs: Vec<(String, Desc)>,
    inst: Vec<Inst>,
    binds: Vec<(String, usize)>,
    #[cfg(feature = "runtime-scalable-value-experimental")]
    native_signature: Option<native_layout::NativeSignature>,
}
// Compare only after the enclosing job's existing structural and resource
// preflight has validated the current legacy seal. This is the original
// compiler-issued numeric witness, not external source authentication.
fn verify_compiler_witness(plan: &Plan) -> R<()> {
    if plan.compiler_witness == Some(plan.seal) {
        Ok(())
    } else {
        Err(err("R_IR_COMPILER_WITNESS", ROOT))
    }
}
// Original enclosing compiler seal. This is a fixed in-process witness,
// checked only after the entire old preflight and its numeric witnesses.
// It does not authenticate source or externally provided artifacts.
fn issue_control_witness(original: &mut Option<[u8; 32]>, seal: [u8; 32]) {
    assert!(original.is_none(), "compiler outer witness issued twice");
    *original = Some(seal);
    #[cfg(test)]
    CONTROL_ISSUES.with(|n| n.set(n.get() + 1));
}
fn verify_control_witness(original: Option<[u8; 32]>, seal: [u8; 32]) -> R<()> {
    if original == Some(seal) {
        Ok(())
    } else {
        Err(err("R_IR_CONTROL_WITNESS", ROOT))
    }
}
type EnclosingWitness = (Option<[u8; 32]>, [u8; 32]);
fn verify_enclosing_witness(parent: Option<EnclosingWitness>) -> R<()> {
    if let Some((original, seal)) = parent {
        verify_control_witness(original, seal)?;
    }
    Ok(())
}
#[cfg(test)]
thread_local! {
    static CONTROL_ISSUES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
fn take_control_issues() -> usize {
    CONTROL_ISSUES.with(|n| n.take())
}
#[cfg(test)]
thread_local! {
    static COMPILER_ISSUES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static COMPILER_LOWERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static COMPILER_EVAL_ENTRIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
fn take_compiler_observations() -> (usize, usize, usize) {
    (
        COMPILER_ISSUES.with(|n| n.take()),
        COMPILER_LOWERS.with(|n| n.take()),
        COMPILER_EVAL_ENTRIES.with(|n| n.take()),
    )
}
#[cfg(test)]
fn assert_compiler_issued(issues: usize) {
    let (actual, lowers, evals) = take_compiler_observations();
    assert_eq!((actual, evals), (issues, 0));
    assert!(lowers > 0);
    assert_eq!(take_source_ownership_count(), 1);
}
#[cfg(test)]
fn assert_compiler_replay(evals: usize) {
    assert_eq!(take_compiler_observations(), (0, 0, evals));
    assert_eq!(take_source_ownership_count(), 0);
}
// Immutable raw source payload. Each independent compile root owns one copy;
// static child Plans clone this Arc, but all verifiers still check raw bytes.
fn own_source(source: &str) -> (Arc<str>, [u8; 32]) {
    #[cfg(test)]
    SOURCE_OWNERSHIP_COUNT.with(|n| n.set(n.get() + 1));
    (
        Arc::<str>::from(source),
        crate::content_digest::sha256_direct(source.as_bytes()),
    )
}
#[cfg(test)]
thread_local! {
    static SOURCE_OWNERSHIP_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
fn take_source_ownership_count() -> usize {
    SOURCE_OWNERSHIP_COUNT.with(|n| n.take())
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
            Length => "R4_GEMM_LAYOUT",
            #[cfg(test)]
            Layout => "R4_GEMM_LAYOUT",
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
#[rustfmt::skip] fn infer(
    op: &Op,
    prior: &[Inst],
    inputs: &[(String, Desc)],
    p: Policy,
    s: Span,
) -> R<(Desc, Cost)> {
    let (d, scratch, work, output) = match op { #[cfg(feature="runtime-mixed-array-experimental")] Op::ArrayTransform{source,transform}=>return array_static::infer_array(*source,transform,prior,p,s),
        #[cfg(feature="runtime-scalable-value-experimental")]
        Op::NativeLiteral{..}|Op::NativeFill{..}|Op::NativeBinary{..}|Op::NativeIndex{..}|Op::NativeIndexAssign{..}|Op::NativeDynamicIndex{..}|Op::NativeCscLu{..}|Op::NativeCscSolve{..}|Op::NativeDenseLu(..)|Op::NativeDenseSolve{..}|Op::NativeDenseChol(..)|Op::NativeDenseCholSolve{..}|Op::NativeDenseQr(..)|Op::NativeDenseQrRanked(..)|Op::NativeQrCodFactor{..}|Op::NativeQrCodSolve{..}|Op::NativeComplex{..}|Op::NativeComplexProject{..}|Op::NativeFft{..}|Op::NativeDenseQrSolve{..}|Op::NativeQrProject{..}=>return Err(err("R_PLAN_PROFILE",s)),
        #[cfg(feature="runtime-scalable-value-experimental")]
        Op::ScaleF64(source,bits) => {
            let d=reg(prior,*source,s)?.desc;
            if d.kind!=Kind::DenseF64 || !f64::from_bits(*bits).is_finite(){return Err(err("R_PLAN_PROFILE",s));}
            let bytes=checked_mul(d.shape.logical(),8,s)?;
            (d,0,checked_mul(d.shape.logical(),4,s)?,bytes)
        }
        Op::Input(i) => {
            let d = inputs.get(*i).ok_or(err("R_IR_INPUT", s))?.1;
            (d, 0, 0, 0)
        }
        Op::Literal(lit) => {
            lit.validate(p, s)?;
            let d = Desc {
                kind: Kind::DenseF64,
                shape: lit.shape,
                nnz: 0,
            };
            let q = d.quote(p, s)?;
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
        Op::NativeCoo(i) => {
            let t = reg(prior, *i, s)?.desc;
            if t.kind != Kind::CooF64 || t.shape.axes().len() != 2 {
                return Err(err("R_A02_INPUT_TYPE", s));
            }
            let d = Desc {
                kind: Kind::CscF64,
                shape: t.shape,
                nnz: t.nnz.min(t.shape.logical()),
            };
            let q = d.quote(p, s)?;
            (d, 0, q.validation_words, q.payload_bytes)
        }
        Op::NativeSpmv(a, b) => {
            let a = reg(prior, *a, s)?.desc;
            let b = reg(prior, *b, s)?.desc;
            if a.kind != Kind::CscF64
                || b.kind != Kind::DenseF64
                || a.shape.axes().len() != 2
                || b.shape.axes() != [a.dims().1, 1]
            {
                return Err(err("R_A02_SPMV_SHAPE", s));
            }
            let d = dense_desc(a.dims().0, 1, p, s)?;
            let q = d.quote(p, s)?;
            (
                d,
                0,
                checked_add(a.nnz, q.validation_words, s)?,
                q.payload_bytes,
            )
        }
        Op::CowSet(source, edit) => {
            let d = reg(prior, *source, s)?.desc;
            edit.offset(d, s)?;
            let q = d.quote(p, s)?;
            let work = checked_add(checked_add(d.shape.logical(), q.validation_words, s)?, 4, s)?;
            (d, 0, work, q.payload_bytes)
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
        #[cfg(feature="runtime-scalable-value-experimental")]
        Op::GemmF64{profile:GemmProfile::OrdinaryFastFmaV1{..},..}=>return Err(err("R_PLAN_PROFILE",s)),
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

// Stream the exact canonical field bytes into the existing SHA-256 core.
// Records are structural metadata; the longest normalized index records
// exceed the former 256-byte scratch array, but require no heap buffer.
struct SealRecord {
    hash: Option<crate::content_digest::StreamSha>,
    len: usize,
}
// Former stack role was [u8;256] plus usize. The streaming record itself
// does not increase it, and shares the same compression core as sha256_direct.
const _: () = assert!(
    std::mem::size_of::<SealRecord>()
        <= std::mem::size_of::<[u8; 256]>() + std::mem::size_of::<usize>()
);
impl SealRecord {
    fn new() -> Self {
        Self {
            hash: Some(crate::content_digest::StreamSha::new()),
            len: 0,
        }
    }
    // Existing C7 quote constructs only a record's exact field length, not a
    // digest: preserve that phase's work and all existing charge formulas.
    #[cfg(feature = "runtime-mixed-array-experimental")]
    fn measure() -> Self {
        Self { hash: None, len: 0 }
    }
    #[cfg(feature = "runtime-mixed-array-experimental")]
    fn len(&self) -> usize {
        self.len
    }
    fn push(&mut self, v: &[u8]) {
        self.len = self
            .len
            .checked_add(v.len())
            .expect("bounded structural seal length");
        if let Some(h) = self.hash.as_mut() {
            h.update(v).expect("bounded structural seal bytes");
        }
    }
    fn tag(&mut self, v: u8) {
        self.push(&[v]);
    }
    fn uint(&mut self, v: u64) {
        self.push(&v.to_le_bytes());
    }
    fn shape(&mut self, s: Shape) {
        self.tag(s.axes().len() as u8);
        self.uint(s.logical());
        for &a in s.axes() {
            self.uint(a);
        }
    }
    fn desc(&mut self, d: Desc) {
        self.tag(match d.kind {
            Kind::DenseF64 => 1,
            Kind::CscF64 => 2,
            Kind::CooF64 => 3,
            Kind::CscLuFactor => 4,
            Kind::DenseLuFactor => 5,
            Kind::DenseCholFactor => 6,
            Kind::DenseQrFactor => 7,
            Kind::DenseQrResult => 8,
            Kind::DenseQrCodFactor => 9,
            Kind::DenseC64 => 10,
        });
        self.shape(d.shape);
        self.uint(d.nnz);
    }
    fn name(&mut self, s: &str) {
        self.uint(s.len() as u64);
        self.push(&crate::content_digest::sha256_direct(s.as_bytes()));
    }
    fn digest(self) -> [u8; 32] {
        self.hash.expect("real seal record").finish()
    }
}
#[cfg(test)]
#[test]
fn seal_record_stream_keeps_exact_bytes() {
    let raw: [u8; 302] = std::array::from_fn(|i| (i % 251) as u8);
    // 262 and 302 are actual normalized rank-three and rank-eight index
    // record sizes. Exercise before/after SHA block and old buffer boundaries.
    for n in [0, 1, 55, 56, 64, 255, 256, 262, 302] {
        let mut r = SealRecord::new();
        #[cfg(feature = "runtime-mixed-array-experimental")]
        let mut m = SealRecord::measure();
        for part in raw[..n].chunks(7) {
            r.push(part);
            #[cfg(feature = "runtime-mixed-array-experimental")]
            m.push(part);
        }
        assert_eq!(r.digest(), crate::content_digest::sha256_direct(&raw[..n]));
        #[cfg(feature = "runtime-mixed-array-experimental")]
        assert_eq!(m.len(), n);
    }
}
fn seal_step(state: &mut [u8; 32], tag: u8, index: u64, r: SealRecord) {
    let mut block = [0u8; 73];
    block[..32].copy_from_slice(state);
    block[32] = tag;
    block[33..41].copy_from_slice(&index.to_le_bytes());
    block[41..].copy_from_slice(&r.digest());
    *state = crate::content_digest::sha256_direct(&block);
}
#[rustfmt::skip] fn fingerprint(p: &Plan) -> [u8; 32] { #[cfg(feature="runtime-mixed-array-experimental")] if (p.version==9 && array_static::shallow_plan(p,Policy::default()).is_err()) || (!matches!(p.version,9|10) && p.inst.iter().any(|i| matches!(i.op,Op::ArrayTransform{..}))) {return [0;32];}
    let mut state =
        crate::content_digest::sha256_direct(b"NUMVERIS-PLAN-INTEGRITY\0typed-literal-v1\0");
    let mut head = SealRecord::new();
    head.uint(u64::from(p.version));
    head.push(&p.source_digest);
    head.uint(p.inputs.len() as u64);
    head.uint(p.inst.len() as u64);
    head.uint(p.binds.len() as u64);
    #[cfg(feature="runtime-scalable-value-experimental")] if let Some(sig)=&p.native_signature{head.tag(match sig.binding{native_layout::NativeBindingPolicy::FreshInputsFrozen=>1,native_layout::NativeBindingPolicy::SessionMutable=>2});head.uint(sig.specs.len() as u64);if sig.gemm_profile!=GemmProfile::OrdinaryF64V1{head.tag(gemm_profile_tag(sig.gemm_profile));}}
    seal_step(&mut state, 0, 0, head);
    for (i, (name, d)) in p.inputs.iter().enumerate() {
        let mut r = SealRecord::new();
        r.name(name);
        r.desc(*d);
        seal_step(&mut state, 1, i as u64, r);
    }
    for (i, ins) in p.inst.iter().enumerate() {
        let mut r = SealRecord::new();
        r.desc(ins.desc);
        r.uint(ins.span.start as u64);
        r.uint(ins.span.end as u64);
        match &ins.op { #[cfg(feature="runtime-mixed-array-experimental")] Op::ArrayTransform{source,transform}=>array_static::seal_transform(&mut r,*source,transform),
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::ScaleF64(i,bits) => {r.tag(42);r.uint(*i as u64);r.uint(*bits);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeLiteral{shape,words}=>{r.tag(43);r.shape(*shape);r.uint(words.len() as u64);let mut h=crate::content_digest::StreamSha::new();for word in words{h.update(&word.to_le_bytes()).expect("bounded source literal");}r.push(&h.finish());}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeFill{shape,bits}=>{r.tag(44);r.shape(*shape);r.uint(*bits);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeBinary{left,right,kind}=>{r.tag(45);r.uint(*left as u64);r.uint(*right as u64);r.tag(*kind as u8);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeIndex{source,plan,view}=>{r.tag(46);r.uint(*source as u64);r.tag(u8::from(*view));native_layout::seal_index(&mut r,plan);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeIndexAssign{source,rhs,plan}=>{r.tag(47);r.uint(*source as u64);r.uint(*rhs as u64);native_layout::seal_index(&mut r,&plan.selector);r.tag(plan.mapping as u8);r.tag(u8::from(plan.empty));}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDynamicIndex{source,plan}=>{r.tag(48);r.uint(*source as u64);native_layout::seal_dynamic_index(&mut r,plan);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeCscLu{matrix,policy}=>{r.tag(49);r.uint(*matrix as u64);r.uint(policy.fill_slots);r.tag(policy.backend as u8);r.tag(policy.profile as u8);r.tag(policy.scaling as u8);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeCscSolve{matrix,factor,rhs,policy}=>{r.tag(50);r.uint(*matrix as u64);r.uint(*factor as u64);r.uint(*rhs as u64);r.tag(policy.audit as u8);r.uint(policy.relative_tolerance_bits);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDenseLu(matrix)=>{r.tag(51);r.uint(*matrix as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDenseSolve{matrix,factor,rhs}=>{r.tag(52);r.uint(*matrix as u64);r.uint(*factor as u64);r.uint(*rhs as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDenseChol(matrix)=>{r.tag(53);r.uint(*matrix as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDenseCholSolve{matrix,factor,rhs}=>{r.tag(54);r.uint(*matrix as u64);r.uint(*factor as u64);r.uint(*rhs as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDenseQr(matrix)=>{r.tag(55);r.uint(*matrix as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDenseQrRanked(matrix)=>{r.tag(58);r.uint(*matrix as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeQrCodFactor{matrix,factor,capacity}=>{r.tag(59);r.uint(*matrix as u64);r.uint(*factor as u64);r.uint(*capacity);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeQrCodSolve{matrix,factor,cod,rhs}=>{r.tag(60);r.uint(*matrix as u64);r.uint(*factor as u64);r.uint(*cod as u64);r.uint(*rhs as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeComplex{real,imag}=>{r.tag(61);r.uint(*real as u64);r.uint(*imag as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeComplexProject{source,imag}=>{r.tag(62);r.uint(*source as u64);r.uint(*imag as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeFft{source,inverse}=>{r.tag(63);r.uint(*source as u64);r.uint(*inverse as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeDenseQrSolve{matrix,factor,rhs}=>{r.tag(56);r.uint(*matrix as u64);r.uint(*factor as u64);r.uint(*rhs as u64);}
            #[cfg(feature="runtime-scalable-value-experimental")]
            Op::NativeQrProject{pair,residual}=>{r.tag(57);r.uint(*pair as u64);r.uint(*residual as u64);}
            Op::NativeCoo(i) => {
                r.tag(10);
                r.uint(*i as u64);
            }
            Op::NativeSpmv(a, b) => {
                r.tag(11);
                r.uint(*a as u64);
                r.uint(*b as u64);
            }
            Op::CowSet(i, e) => {
                r.tag(9);
                r.uint(*i as u64);
                r.uint(e.row);
                r.uint(e.col);
                r.uint(e.bits);
            }
            Op::Input(i) => {
                r.tag(1);
                r.uint(*i as u64);
            }
            Op::Literal(l) => {
                r.tag(2);
                r.shape(l.shape);
                r.push(&l.raw_le_sha);
            }
            Op::Flatten(i) => {
                r.tag(3);
                r.uint(*i as u64);
            }
            Op::Column(i, c) => {
                r.tag(4);
                r.uint(*i as u64);
                r.uint(*c);
            }
            Op::Scalar(i, a, b) => {
                r.tag(5);
                r.uint(*i as u64);
                r.uint(*a);
                r.uint(*b);
            }
            Op::MakeCsc { source, rows, cols } => {
                r.tag(6);
                r.uint(*source as u64);
                r.uint(*rows);
                r.uint(*cols);
            }
            Op::Spmv { matrix, rhs } => {
                r.tag(7);
                r.uint(*matrix as u64);
                r.uint(*rhs as u64);
            }
            Op::GemmF64 {
                left,
                right,
                profile,
            } => {
                r.tag(8);
                r.uint(*left as u64);
                r.uint(*right as u64);
                #[cfg(feature="runtime-scalable-value-experimental")]
                r.tag(gemm_profile_tag(*profile));
                #[cfg(not(feature="runtime-scalable-value-experimental"))]
                r.tag(match profile { GemmProfile::OrdinaryF64V1=>1 });
            }
        }
        seal_step(&mut state, 2, i as u64, r);
        #[cfg(feature="runtime-scalable-value-experimental")] if let Some(l)=ins.native_layout{let mut q=SealRecord::new();native_layout::seal(&mut q,l);seal_step(&mut state,4,i as u64,q);}
    }
    for (i, (name, reg)) in p.binds.iter().enumerate() {
        let mut r = SealRecord::new();
        r.name(name);
        r.uint(*reg as u64);
        seal_step(&mut state, 3, i as u64, r);
    }
    state
}
#[derive(Default)]
struct Session {
    bindings: BTreeMap<String, Arc<Value>>,
}
struct Compiler {
    p: Policy,
    plan: Plan,
    env: BTreeMap<String, usize>,
    // Only controls early diagnostic placement in the real source compiler.
    // Verified plan authorization is based on actual sealed instructions.
    #[cfg(feature = "runtime-scalable-value-experimental")]
    allow_wide_cod: bool,
}
impl Compiler {
    fn finish(mut self) -> Plan {
        let seal = fingerprint(&self.plan);
        self.plan.seal = seal;
        self.plan.compiler_witness = Some(seal);
        #[cfg(test)]
        COMPILER_ISSUES.with(|n| n.set(n.get() + 1));
        self.plan
    }
    #[rustfmt::skip]    fn emit(&mut self, op: Op, s: Span) -> R<usize> {
        if self.plan.inst.len() >= 4096 {
            return Err(err("R_REGISTER_LIMIT", s));
        }
        #[cfg(feature = "runtime-mixed-csc-experimental")] if self.plan.version == 8 { csc_static_op(&op, &self.plan.inst, &self.plan.inputs, s)?; } #[cfg(feature="runtime-mixed-array-experimental")] if self.plan.version==9{array_static::check_op(&op,&self.plan.inst,&self.plan.inputs,self.p,s)?;} #[cfg(feature="runtime-scalable-value-experimental")]
        if let Some(sig)=&self.plan.native_signature{
            let op=match op{Op::GemmF64{left,right,..}=>Op::GemmF64{left,right,profile:sig.gemm_profile},other=>other};
            let (desc,layout)=native_layout::infer(&op,&self.plan.inst,sig,s)?;
            let i=self.plan.inst.len();
            self.plan.inst.push(Inst{op,desc,span:s,native_layout:layout});
            return Ok(i);
        }
        let (desc, _) = infer(&op, &self.plan.inst, &self.plan.inputs, self.p, s)?;
        let i = self.plan.inst.len();
        self.plan.inst.push(Inst { op, desc, span: s, #[cfg(feature="runtime-scalable-value-experimental")] native_layout:None });
        Ok(i)
    }
    #[rustfmt::skip]    fn lower(&mut self, e: Expr) -> R<usize> {
        #[cfg(test)]
        COMPILER_LOWERS.with(|n| n.set(n.get() + 1));
        #[cfg(feature="runtime-mixed-array-experimental")] if self.plan.version==9{return array_static::lower(self,e);} let s = e.span;
        #[cfg(feature="runtime-scalable-value-experimental")]
        if self.plan.version==10 {
            match e.kind {
                ExprKind::Name(name) => return self.env.get(&name).copied().ok_or(err("R_UNKNOWN_NAME",s)),
                ExprKind::Number(v)=>return native_layout::literal(self,1,1,&[v],s),
                ExprKind::Literal{rows,cols,row_major}=>return native_layout::literal(self,rows,cols,&row_major,s),
                ExprKind::Apply(name,args) if self.env.contains_key(&name)=>return native_layout::index(self,&name,args,s),
                ExprKind::Apply(name,args) if name=="scale_f64" && args.len()==2 => {
                    let mut args=args.into_iter();
                    let Arg::Expr(source)=args.next().unwrap() else{return Err(err("R_PLAN_PROFILE",s));};
                    let Arg::Expr(Expr{kind:ExprKind::Number(alpha),..})=args.next().unwrap() else{return Err(err("R_PLAN_PROFILE",s));};
                    let source=self.lower(source)?;
                    return self.emit(Op::ScaleF64(source,alpha.to_bits()),s);
                }
                ExprKind::Apply(name,args) if name=="gemm_f64"&&args.len()==2=>{let mut args=args.into_iter();let Arg::Expr(left)=args.next().unwrap()else{return Err(err("R_PLAN_PROFILE",s));};let Arg::Expr(right)=args.next().unwrap()else{return Err(err("R_PLAN_PROFILE",s));};let left=self.lower(left)?;let right=self.lower(right)?;return self.emit(Op::GemmF64{left,right,profile:GemmProfile::OrdinaryF64V1},s);}
                ExprKind::Apply(name,args)=>return native_layout::lower(self,&name,args,s),
                ExprKind::IndexedAssign{target,target_span,lhs,args,rhs}=>return native_layout::index_assign(self,&target,target_span,lhs,args,*rhs),
                ExprKind::Group(e)=>return self.lower(*e),
                ExprKind::Infix(first,tail)=>{
                    let mut left=self.lower(*first)?;
                    for (op,span,right) in tail {let right=self.lower(right)?;left=native_layout::infix(self,left,right,op,span)?;}
                    return Ok(left);
                }
            }
        }
        if self.plan.version == 6
            && matches!(e.kind, ExprKind::Number(_) | ExprKind::Literal { .. })
        {
            return Err(err("R_A02_SCOPE", s));
        }
        match e.kind {
            ExprKind::Infix(..)|ExprKind::Group(..)|ExprKind::IndexedAssign{..}=>Err(err("R_PLAN_PROFILE",s)),
            ExprKind::Name(name) => self.env.get(&name).copied().ok_or(err("R_UNKNOWN_NAME", s)),
            ExprKind::Number(v) => {
                let shape = Shape::new(&[1, 1], self.p).map_err(|_| err("R_SHAPE", s))?;
                dense_quote(shape, DType::F64, self.p).map_err(|_| err("R_VALUE_RESOURCE", s))?;
                let mut values = literal_reserve(1, s)?;
                values.push(v);
                self.emit(
                    Op::Literal(Literal::from_owned(shape, values, self.p, s)?),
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
                if rows == 0
                    || cols == 0
                    || rows.checked_mul(cols) != Some(row_major.len())
                    || row_major.len() as u64 > MAX_LITERAL_WORDS
                {
                    return Err(err("R_IR_LITERAL", s));
                }
                let values = if (rows == 1 || cols == 1) && row_major.capacity() == row_major.len()
                {
                    row_major
                } else {
                    let mut values = literal_reserve(row_major.len(), s)?;
                    for col in 0..cols {
                        for row in 0..rows {
                            values.push(row_major[row * cols + col]);
                        }
                    }
                    values
                };
                self.emit(
                    Op::Literal(Literal::from_owned(shape, values, self.p, s)?),
                    s,
                )
            }
            ExprKind::Apply(name, args) => {
                if self.plan.version == 6
                    && !matches!(
                        (name.as_str(), args.len()),
                        ("sparse_coo_f64", 1) | ("spmv", 2)
                    )
                {
                    return Err(err("R_A02_SCOPE", s));
                }
                if let Some(&i) = self.env.get(&name) {
                    if self.plan.version == 6 {
                        return Err(err("R_A02_SCOPE", s));
                    }

                    let d = self.plan.inst[i].desc;
                    let (r, c) = d.dims();
                    if d.kind != Kind::DenseF64 {
                        #[cfg(feature = "runtime-mixed-csc-experimental")] if self.plan.version == 8 { return Err(err("C7_PROFILE", s)); } return Err(err("R_INDEX_TYPE", s));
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
                            Arg::Range(q)=>Err(err("R_INDEX",q.span)),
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
                        Arg::All(sp) | Arg::End(sp) => Err(err("R_FUNCTION_ARG", sp)), Arg::Range(q)=>Err(err("R_FUNCTION_ARG",q.span)),
                    };
                    let dim = |a: Arg| -> R<u64> {
                        match a {
                            Arg::Expr(Expr {
                                kind: ExprKind::Number(v),
                                span: _,
                            }) if v >= 1. && v.fract() == 0. && v <= 100000. => Ok(v as u64),
                            Arg::Expr(e) => Err(err("R_DIM_LITERAL", e.span)),
                            Arg::All(sp) | Arg::End(sp) => Err(err("R_DIM_LITERAL", sp)), Arg::Range(q)=>Err(err("R_DIM_LITERAL",q.span)),
                        }
                    };
                    let mut args = args.into_iter();
                    match (name.as_str(), args.len()) {
                        ("sparse_coo_f64", 1) if self.plan.version == 6 => {
                            let src = self.lower(ex(args.next().unwrap())?)?;
                            self.emit(Op::NativeCoo(src), s)
                        }
                        ("spmv", 2) if self.plan.version == 6 || cfg!(feature = "runtime-mixed-csc-experimental") && self.plan.version == 8 => {
                            let a = self.lower(ex(args.next().unwrap())?)?;
                            let b = self.lower(ex(args.next().unwrap())?)?;
                            self.emit(Op::NativeSpmv(a, b), s)
                        }
                        ("cow_set_f64", 4) if matches!(self.plan.version, 5 | 7) || cfg!(feature = "runtime-mixed-csc-experimental") && self.plan.version == 8 => {
                            let src = self.lower(ex(args.next().unwrap())?)?;
                            let (rows, cols) = self.plan.inst[src].desc.dims();
                            let number = |a: Arg| match a {
                                Arg::Expr(Expr {
                                    kind: ExprKind::Number(v),
                                    span,
                                }) => Ok((v, span)),
                                Arg::Expr(e) => Err(err("R_A01_OPERAND", e.span)),
                                Arg::All(sp) | Arg::End(sp) => Err(err("R_A01_OPERAND", sp)), Arg::Range(q)=>Err(err("R_A01_OPERAND",q.span)),
                            };
                            let index = |(v, sp): (f64, Span), extent: u64| {
                                if v >= 1. && v.fract() == 0. && v <= extent as f64 {
                                    Ok(v as u64 - 1)
                                } else {
                                    Err(err("R_INDEX", sp))
                                }
                            };
                            let row = index(number(args.next().unwrap())?, rows)?;
                            let col = index(number(args.next().unwrap())?, cols)?;
                            let (v, _) = number(args.next().unwrap())?;
                            self.emit(
                                Op::CowSet(
                                    src,
                                    CowEdit {
                                        row,
                                        col,
                                        bits: v.to_bits(),
                                    },
                                ),
                                s,
                            )
                        }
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
                        ("gemm_f64", 2) if matches!(self.plan.version, 4 | 5 | 7) || cfg!(feature = "runtime-mixed-csc-experimental") && self.plan.version == 8 => {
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
                        #[cfg(feature = "runtime-mixed-csc-experimental")] _ if self.plan.version == 8 => Err(err("C7_PROFILE", s)), _ => Err(err("R_UNSUPPORTED_CALL", s)),
                    }
                }
            }
        }
    }
}
#[cfg(test)]
#[rustfmt::skip] fn compile(source: &str, base: &Session, l: Limits) -> R<Plan> {
    let ast = Parser {
        tokens: lex(source)?,
        at: 0, native_infix:false, #[cfg(feature="runtime-mixed-array-experimental")] array_args:false,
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
#[rustfmt::skip] fn parse_plan_source(source:&str,version:u32)->R<Vec<Stmt>>{
    #[cfg(not(feature="runtime-mixed-array-experimental"))] let _=version;
    let ast=Parser{tokens:lex_mode(source,version==10)?,at:0,native_infix:version==10,#[cfg(feature="runtime-mixed-array-experimental")] array_args:matches!(version,9|10)}.parse()?;
    if ast.is_empty(){return Err(err("R_EMPTY_SOURCE",ROOT));}
    Ok(ast)
}
#[rustfmt::skip] fn compile_signature_version(
    source: &str,
    inputs: Vec<(String, Desc)>,
    l: Limits,
    version: u32,
) -> R<Plan> {
    let ast=parse_plan_source(source,version)?;
    if inputs.len()>128{return Err(err("R_BINDINGS",ROOT));}
    #[cfg(feature="runtime-scalable-value-experimental")]
    if version==10{
        let specs=inputs.iter().map(|(_,d)|Ok(native_layout::NativeInputSpec{desc:*d,layout:Some(native_layout::from_shape(d.shape,ROOT)?)})).collect::<R<Vec<_>>>()?;
        return compile_ast_signature(source,ast,inputs,l,version,Some(native_layout::NativeSignature{specs,binding:native_layout::NativeBindingPolicy::FreshInputsFrozen,gemm_profile:GemmProfile::OrdinaryF64V1}));
    }
    compile_ast_version(source, ast, inputs, l, version)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[allow(clippy::too_many_arguments)] // The source-only hint is not retained in Plan.
fn compile_native_region(
    source: Arc<str>,
    digest: [u8; 32],
    ast: Vec<Stmt>,
    inputs: Vec<(String, native_layout::NativeInputSpec)>,
    l: Limits,
    binding: native_layout::NativeBindingPolicy,
    gemm_profile: GemmProfile,
    allow_wide_cod: bool,
) -> R<Plan> {
    if inputs.len() > 128 {
        return Err(err("R_BINDINGS", ROOT));
    }
    let (names, specs): (Vec<_>, Vec<_>) = inputs
        .into_iter()
        .map(|(name, spec)| ((name, spec.desc), spec))
        .unzip();
    compile_owned_ast_signature(
        source,
        digest,
        ast,
        names,
        l,
        10,
        Some(native_layout::NativeSignature {
            specs,
            binding,
            gemm_profile,
        }),
        allow_wide_cod,
    )
}
#[cfg(feature = "runtime-scalable-value-experimental")]
fn verify_native_input_specs(plan: &Plan, base: &Session) -> R<()> {
    if base.bindings.len() != plan.inputs.len() {
        return Err(err("R_INPUT_SIGNATURE", ROOT));
    }
    let sig = plan
        .native_signature
        .as_ref()
        .ok_or(err("R_PLAN_PROFILE", ROOT))?;
    for (i, (name, _)) in plan.inputs.iter().enumerate() {
        let value = base
            .bindings
            .get(name)
            .ok_or(err("R_INPUT_SIGNATURE", ROOT))?;
        let spec = native_layout::actual(value, ROOT)?;
        if sig.specs.get(i) != Some(&spec) {
            return Err(err("R_INPUT_SIGNATURE", ROOT));
        }
    }
    Ok(())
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
    compile_ast_signature(
        source,
        ast,
        inputs,
        l,
        version,
        #[cfg(feature = "runtime-scalable-value-experimental")]
        None,
    )
}
fn compile_ast_signature(
    source: &str,
    ast: Vec<Stmt>,
    inputs: Vec<(String, Desc)>,
    l: Limits,
    version: u32,
    #[cfg(feature = "runtime-scalable-value-experimental")] native_signature: Option<
        native_layout::NativeSignature,
    >,
) -> R<Plan> {
    let (source, source_digest) = own_source(source);
    compile_owned_ast_signature(
        source,
        source_digest,
        ast,
        inputs,
        l,
        version,
        #[cfg(feature = "runtime-scalable-value-experimental")]
        native_signature,
        #[cfg(feature = "runtime-scalable-value-experimental")]
        false,
    )
}
#[allow(clippy::too_many_arguments)] // Explicit source-only scope, not part of the sealed signature.
fn compile_owned_ast_signature(
    source: Arc<str>,
    source_digest: [u8; 32],
    ast: Vec<Stmt>,
    inputs: Vec<(String, Desc)>,
    l: Limits,
    version: u32,
    #[cfg(feature = "runtime-scalable-value-experimental")] native_signature: Option<
        native_layout::NativeSignature,
    >,
    #[cfg(feature = "runtime-scalable-value-experimental")] allow_wide_cod: bool,
) -> R<Plan> {
    let plan = Plan {
        version,
        source,
        source_digest,
        seal: [0; 32],
        compiler_witness: None,
        inputs,
        inst: vec![],
        binds: vec![],
        #[cfg(feature = "runtime-scalable-value-experimental")]
        native_signature,
    };
    let mut c = Compiler {
        p: l.value,
        plan,
        env: BTreeMap::new(),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        allow_wide_cod,
    };
    for i in 0..c.plan.inputs.len() {
        let name = c.plan.inputs[i].0.clone();
        let r = c.emit(Op::Input(i), ROOT)?;
        c.env.insert(name, r);
    }
    for stmt in ast {
        #[cfg(feature = "runtime-scalable-value-experimental")]
        if version == 10
            && c.plan.native_signature.as_ref().is_some_and(|sig| {
                sig.binding == native_layout::NativeBindingPolicy::FreshInputsFrozen
            })
            && c.plan.inputs.iter().any(|(name, _)| name == &stmt.name)
        {
            let at = match &stmt.expr.kind {
                ExprKind::IndexedAssign { target_span, .. } => *target_span,
                _ => stmt.expr.span,
            };
            return Err(err("R_PLAN_PROFILE", at));
        }
        if version == 6
            && (matches!(stmt.name.as_str(), "T" | "X") || c.env.contains_key(&stmt.name))
        {
            return Err(err("R_A02_SCOPE", stmt.expr.span));
        }
        let r = c.lower(stmt.expr)?;
        c.env.insert(stmt.name.clone(), r);
        c.plan.binds.push((stmt.name, r));
        if c.env.len() > 128 {
            return Err(err("R_BINDINGS", ROOT));
        }
    }
    let plan = c.finish();
    verify_signature_version(&plan, &plan.inputs, l, version)?;
    Ok(plan)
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
#[rustfmt::skip] fn verify_signature_version(
    plan: &Plan,
    actual: &[(String, Desc)],
    l: Limits,
    version: u32,
 ) -> R<Estimate> { #[cfg(feature="runtime-mixed-array-experimental")] if version==9{array_static::shallow_plan(plan,l.value)?;for (_,d)in actual{array_static::array_desc(*d,l.value,ROOT)?;}}else if version!=10 && plan.inst.iter().any(|i|matches!(i.op,Op::ArrayTransform{..})){return Err(err("R_PLAN_PROFILE",ROOT));}
    if !(matches!(version, 1 | 4 | 5 | 6 | 7) || cfg!(feature = "runtime-mixed-csc-experimental") && version == 8 || cfg!(feature="runtime-mixed-array-experimental") && version==9 || cfg!(feature="runtime-scalable-value-experimental") && version==10)
        || plan.version != version
        || plan.source.len() > 128 * 1024
        || !plan.source.is_ascii()
        || plan.source_digest != crate::content_digest::sha256_direct(plan.source.as_bytes())
    {
        return Err(err("R_PLAN_IDENTITY", ROOT));
    }
    if plan.inputs.len() > 128
        || plan.inst.len() > 4096
        || plan.binds.len() > 512
        || plan.inputs.iter().any(|(n, _)| !crate::identifier(n))
        || plan.binds.iter().any(|(n, _)| !crate::identifier(n))
    {
        return Err(err("R_PLAN_SHAPE", ROOT));
    }
    if plan.seal != fingerprint(plan) {
        return Err(err("R_PLAN_IDENTITY", ROOT));
    }
    #[cfg(feature="runtime-scalable-value-experimental")]
    if version==10{
        let sig=plan.native_signature.as_ref().ok_or(err("R_PLAN_PROFILE",ROOT))?;
        if plan.binds.is_empty() || sig.specs.len()!=plan.inputs.len() || plan.inst.len()<plan.inputs.len() || plan.inputs.iter().any(|(_,d)|!matches!(d.kind,Kind::DenseF64|Kind::CscF64|Kind::DenseC64)) || plan.inputs.windows(2).any(|w|w[0].0>=w[1].0) || sig.binding==native_layout::NativeBindingPolicy::FreshInputsFrozen && plan.binds.iter().any(|(n,_)|plan.inputs.iter().any(|(i,_)|i==n)) || plan.inst.iter().enumerate().any(|(i,r)|if i<plan.inputs.len(){!matches!(r.op,Op::Input(x) if x==i)}else{!matches!(r.op,Op::ScaleF64(..)|Op::GemmF64{..}|Op::ArrayTransform{..}|Op::NativeLiteral{..}|Op::NativeFill{..}|Op::NativeBinary{..}|Op::NativeIndex{..}|Op::NativeIndexAssign{..}|Op::NativeDynamicIndex{..}|Op::NativeSpmv(..)|Op::NativeCscLu{..}|Op::NativeCscSolve{..}|Op::NativeDenseLu(..)|Op::NativeDenseSolve{..}|Op::NativeDenseChol(..)|Op::NativeDenseCholSolve{..}|Op::NativeDenseQr(..)|Op::NativeDenseQrRanked(..)|Op::NativeQrCodFactor{..}|Op::NativeQrCodSolve{..}|Op::NativeComplex{..}|Op::NativeComplexProject{..}|Op::NativeFft{..}|Op::NativeDenseQrSolve{..}|Op::NativeQrProject{..})}) {return Err(err("R_PLAN_PROFILE",ROOT));}
        if actual!=plan.inputs || sig.specs.iter().zip(&plan.inputs).any(|(a,(_,b))|a.desc!=*b){return Err(err("R_INPUT_SIGNATURE",ROOT));}
        for (i,ins) in plan.inst.iter().enumerate(){
            let (d,layout)=native_layout::infer(&ins.op,&plan.inst[..i],sig,ins.span)?;
            if d!=ins.desc || ins.native_layout!=layout{return Err(err("R_IR_TYPE",ins.span));}
        }
        if (sig.specs.iter().any(|s|s.desc.kind==Kind::DenseC64) || plan.inst.iter().any(|i|matches!(i.op,Op::NativeComplex{..}|Op::NativeComplexProject{..}|Op::NativeFft{..}))) &&
            (sig.binding!=native_layout::NativeBindingPolicy::FreshInputsFrozen || sig.gemm_profile!=GemmProfile::OrdinaryF64V1 || sig.specs.iter().any(|s|s.desc.kind==Kind::CscF64) || plan.inst.iter().any(|i|matches!(i.op,Op::NativeDenseQr(..)|Op::NativeDenseQrRanked(..)|Op::NativeDenseQrSolve{..}|Op::NativeQrCodFactor{..}|Op::NativeQrCodSolve{..}|Op::NativeDenseLu(..)|Op::NativeDenseSolve{..}|Op::NativeDenseChol(..)|Op::NativeDenseCholSolve{..}|Op::NativeCscLu{..}|Op::NativeCscSolve{..}|Op::NativeSpmv(..)))) {
            return Err(err("R_NATIVE_COMPLEX_SCOPE",ROOT));
        }
        // A resealed plan may not obtain rectangular factor authorization
        // from source spelling or an early compiler hint. Infer has verified
        // every descriptor; inspect the actual same-plan COD instructions.
        if let Some(wide)=plan.inst.iter().find(|i|matches!(i.op,Op::NativeDenseQrRanked(..)) && matches!(i.desc.shape.axes(),[m,n] if m<n)){
            if !plan.inst.iter().any(|i|matches!(i.op,Op::NativeQrCodFactor{..}|Op::NativeQrCodSolve{..})){
                return Err(err("R_NATIVE_DENSE_QR_SHAPE",wide.span));
            }
            if sig.binding!=native_layout::NativeBindingPolicy::FreshInputsFrozen || sig.gemm_profile!=GemmProfile::OrdinaryF64V1 || plan.inst.iter().any(|i|matches!(i.op,Op::NativeDenseQr(..)|Op::NativeDenseQrSolve{..}|Op::NativeDenseLu(..)|Op::NativeDenseSolve{..}|Op::NativeDenseChol(..)|Op::NativeDenseCholSolve{..}|Op::NativeCscLu{..}|Op::NativeCscSolve{..}|Op::NativeSpmv(..))) {
                return Err(err("R_NATIVE_DENSE_QR_COD_SCOPE",wide.span));
            }
        }
        if plan.binds.iter().any(|(_,r)|*r>=plan.inst.len()) || plan.inputs.iter().map(|(n,_)|n).chain(plan.binds.iter().map(|(n,_)|n)).collect::<std::collections::BTreeSet<_>>().len()>128{return Err(err("R_PLAN_SHAPE",ROOT));}
        return Ok(Estimate{work:0,payload:0});
    }
    #[cfg(feature="runtime-scalable-value-experimental")]
    if plan.native_signature.is_some() || plan.inst.iter().any(|i|i.native_layout.is_some()){return Err(err("R_PLAN_PROFILE",ROOT));}
    if !(cfg!(feature = "runtime-mixed-csc-experimental") && version == 8 || cfg!(feature="runtime-mixed-array-experimental")&&version==9) && plan.inst.iter().any(|i| match &i.op {
        #[cfg(feature="runtime-scalable-value-experimental")] Op::ScaleF64(..)|Op::NativeLiteral{..}|Op::NativeFill{..}|Op::NativeBinary{..}|Op::NativeIndex{..}|Op::NativeIndexAssign{..}|Op::NativeDynamicIndex{..}|Op::NativeCscLu{..}|Op::NativeCscSolve{..}|Op::NativeDenseLu(..)|Op::NativeDenseSolve{..}|Op::NativeDenseChol(..)|Op::NativeDenseCholSolve{..}|Op::NativeDenseQr(..)|Op::NativeDenseQrRanked(..)|Op::NativeQrCodFactor{..}|Op::NativeQrCodSolve{..}|Op::NativeComplex{..}|Op::NativeComplexProject{..}|Op::NativeFft{..}|Op::NativeDenseQrSolve{..}|Op::NativeQrProject{..}=>version!=10,
        Op::NativeCoo(..) | Op::NativeSpmv(..) => version != 6,
        Op::CowSet(..) => !matches!(version, 5 | 7),
        Op::GemmF64 { .. } => !matches!(version, 4 | 5 | 7 | 10),
        Op::Input(_) => false,
        Op::Literal(_) | Op::Column(..) => version == 6,
        Op::Flatten(_) | Op::Scalar(..) => matches!(version, 6 | 7),
        _ => matches!(version, 5..=7) || version==10,
    }) {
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
    literal_words(plan)?;
    if version == 6 {
        return verify_sparse_signature(plan, actual, l);
    }
    if actual.iter().any(|(_, d)| d.kind == Kind::CooF64) {
        return Err(err("R_PLAN_PROFILE", ROOT));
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
        let q=d.quote(l.value, ROOT)?; if version!=10{payload = checked_add(payload, q.payload_bytes, ROOT)?;}
    }
    for (i, ins) in plan.inst.iter().enumerate() { #[cfg(feature = "runtime-mixed-csc-experimental")] if version == 8 { csc_static_op(&ins.op, &plan.inst[..i], &plan.inputs, ins.span)?; } #[cfg(feature="runtime-mixed-array-experimental")] if version==9 {array_static::check_op(&ins.op,&plan.inst[..i],&plan.inputs,l.value,ins.span)?;}
        let (d, c) = infer(&ins.op, &plan.inst[..i], &plan.inputs, l.value, ins.span)?;
        if d != ins.desc {
            return Err(err("R_IR_TYPE", ins.span));
        }
        if version!=10 {payload = checked_add(payload, c.output, ins.span)?;work = checked_add(work, c.work, ins.span)?;scratch = scratch.max(c.scratch);}
    }
    // Conservative: charge even staged references as if copies, and keep
    // all register payloads until commit; no whole-workspace value clone.
    for (_, r) in &plan.binds {
        let d = reg(&plan.inst, *r, ROOT)?.desc;
        if version!=10 {payload = checked_add(payload, d.quote(l.value, ROOT)?.payload_bytes, ROOT)?;}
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
// Version 6 counts unique registers, not alias binding payloads. The pair
// bound is also checked before body reads and again by the shared view verifier.
fn verify_sparse_signature(plan: &Plan, actual: &[(String, Desc)], l: Limits) -> R<Estimate> {
    if actual.len() != 2
        || actual[0].0 != "T"
        || actual[1].0 != "X"
        || actual[0].1.kind != Kind::CooF64
        || actual[1].1.kind != Kind::DenseF64
        || plan.inputs != actual
    {
        return Err(err("R_A02_REBIND_SIGNATURE", ROOT));
    }
    let t = actual[0].1;
    let x = actual[1].1;
    if t.shape.axes().len() != 2 || x.shape.axes() != [t.dims().1, 1] || x.nnz != 0 {
        return Err(err("R_A02_INPUT_TYPE", ROOT));
    }
    t.quote(l.value, ROOT)?;
    x.quote(l.value, ROOT)?;
    let mut ctor = None;
    let mut apply = None;
    for (i, ins) in plan.inst.iter().enumerate() {
        let (d, _) = infer(&ins.op, &plan.inst[..i], &plan.inputs, l.value, ins.span)?;
        if d != ins.desc {
            return Err(err("R_IR_TYPE", ins.span));
        }
        match ins.op {
            Op::Input(n) if i == n && n < 2 => (),
            Op::NativeCoo(src) if src == 0 && ctor.is_none() => ctor = Some(i),
            Op::NativeSpmv(a, b) if Some(a) == ctor && b == 1 && apply.is_none() => apply = Some(i),
            _ => return Err(err("R_A02_SCOPE", ins.span)),
        }
    }
    if ctor.is_none() || apply.is_none() || plan.inst.len() != 4 {
        return Err(err("R_A02_SCOPE", ROOT));
    }
    let mut names = std::collections::BTreeSet::new();
    let mut has_ctor_binding = false;
    let mut has_apply_binding = false;
    for (n, r) in &plan.binds {
        reg(&plan.inst, *r, ROOT)?;
        if matches!(n.as_str(), "T" | "X") || *r < 2 || !names.insert(n) {
            return Err(err("R_A02_SCOPE", ROOT));
        }
        has_ctor_binding |= Some(*r) == ctor;
        has_apply_binding |= Some(*r) == apply;
    }
    if !has_ctor_binding || !has_apply_binding {
        return Err(err("R_A02_SCOPE", ROOT));
    }
    views_runtime::sparse_runtime::pair_estimate(t, plan.source.len(), l)
}
#[cfg(test)]
fn verify(plan: &Plan, base: &Session, l: Limits) -> R<Estimate> {
    if plan.version != 1
        || plan.source.len() > 128 * 1024
        || !plan.source.is_ascii()
        || plan.source_digest != crate::content_digest::sha256_direct(plan.source.as_bytes())
    {
        return Err(err("R_PLAN_IDENTITY", ROOT));
    }
    if plan.inputs.len() > 128
        || plan.inst.len() > 4096
        || plan.binds.len() > 512
        || plan.inputs.iter().any(|(n, _)| !crate::identifier(n))
        || plan.binds.iter().any(|(n, _)| !crate::identifier(n))
    {
        return Err(err("R_PLAN_SHAPE", ROOT));
    }
    if plan.seal != fingerprint(plan) {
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
#[rustfmt::skip] fn eval_verified(
    plan: &Plan,
    base: &Session,
    l: Limits,
    estimate: Estimate,
    cancel: &mut impl FnMut(Span, usize) -> R<()>,
) -> R<(Vec<Arc<Value>>, Receipt)> {
    eval_verified_mode(plan, base, l, estimate, cancel, None, #[cfg(feature = "runtime-mixed-csc-experimental")] None, #[cfg(feature = "runtime-mixed-array-experimental")] None, #[cfg(feature="runtime-scalable-value-experimental")] None)
}
#[allow(clippy::too_many_arguments)] #[cfg_attr(any(all(test, feature = "runtime-mixed-csc-experimental"),feature="runtime-mixed-array-experimental"),rustfmt::skip)] fn eval_verified_mode(
    plan: &Plan,
    base: &Session,
    l: Limits,
    estimate: Estimate,
    cancel: &mut impl FnMut(Span, usize) -> R<()>,
    mut view: Option<&mut views_runtime::EvalState>, #[cfg(feature = "runtime-mixed-csc-experimental")] csc:Option<&views_runtime::csc_proof::CscExecution<'_>>, #[cfg(feature = "runtime-mixed-array-experimental")] array:Option<&views_runtime::array_proof::ArrayExecution>, #[cfg(feature="runtime-scalable-value-experimental")] mut native:Option<&mut views_runtime::native_calc::NativeExecution<'_>>,
 ) -> R<(Vec<Arc<Value>>, Receipt)> { #[cfg(feature="runtime-scalable-value-experimental")] if (plan.version==10)!=native.is_some() || native.is_some()&&view.is_some(){return Err(err("R_PLAN_PROFILE",ROOT));} #[cfg(feature="runtime-mixed-array-experimental")] if (plan.version==9)!=array.is_some() || array.is_some()&&view.is_none(){return Err(err("R_PLAN_PROFILE",ROOT));} #[cfg(feature = "runtime-mixed-csc-experimental")] if (plan.version == 8) != csc.is_some() || csc.is_some() && view.is_none() { return Err(err("R_PLAN_PROFILE", ROOT)); }
    #[cfg(test)]
    COMPILER_EVAL_ENTRIES.with(|n| n.set(n.get() + 1));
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
            Op::Literal(lit) => {
                receipt.kernels += 1;
                Arc::clone(&lit.value)
            }
            op => {
                receipt.kernels += 1;
                let value = match op { #[cfg(feature="runtime-scalable-value-experimental")] Op::ArrayTransform{source,transform} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.transform(&regs[*source],*transform,s,receipt.kernels)?,
                    #[cfg(feature="runtime-mixed-array-experimental")] Op::ArrayTransform{source,transform}=>view.as_deref_mut().ok_or(Failure{kind:"R_PLAN_PROFILE",span:s,kernels_started:receipt.kernels})?.array_transform((at,*source),*transform,&regs[*source],plan.inst[*source].desc,array.ok_or(Failure{kind:"R_PLAN_PROFILE",span:s,kernels_started:receipt.kernels})?,(s,l)).map_err(|mut f|{f.kernels_started=receipt.kernels;f})?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::ScaleF64(src,bits)=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.scale(&regs[*src],f64::from_bits(*bits),s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeLiteral{shape,words}=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.literal(*shape,words,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeFill{shape,bits}=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.fill(*shape,*bits,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeBinary{left,right,kind}=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.binary(&regs[*left],&regs[*right],*kind,ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeIndex{source,plan,view}=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.index(&regs[*source],plan,*view,ins.native_layout.expect("verified"),s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeIndexAssign{source,rhs,plan}=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.index_assign(&regs[*source],&regs[*rhs],plan,ins.native_layout.expect("verified"),s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDynamicIndex{source,plan}=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dynamic_index(&regs,*source,plan,ins.native_layout.expect("verified"),s,receipt.kernels)?,
                    Op::Literal(_) => unreachable!(),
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
                            Value::dense(d.copy_with_shape(ins.desc.shape, l.value).map_err(
                                |_| Failure {
                                    kind: "R_FLATTEN",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                },
                            )?)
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
                        if view.is_none() {
                            dense(*i)?;
                        }
                        let x = *regs[*i].dense_f64_at(&[*r, *c]).map_err(|_| Failure {
                            kind: "R_INDEX",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?;
                        let mut lanes = Vec::new();
                        lanes.try_reserve_exact(1).map_err(|_| Failure {
                            kind: "R_INDEX",
                            span: s,
                            kernels_started: receipt.kernels,
                        })?;
                        lanes.push(x);
                        Value::dense(
                            Dense::from_owned_f64(ins.desc.shape, lanes, l.value, #[cfg(feature="runtime-mixed-array-experimental")] false).map_err(
                                |_| Failure {
                                    kind: "R_INDEX",
                                    span: s,
                                    kernels_started: receipt.kernels,
                                },
                            )?,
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
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::GemmF64{left,right,profile} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.gemm_profiled(*profile,&regs[*left],&regs[*right],s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::GemmF64{profile:GemmProfile::OrdinaryFastFmaV1{..},..}=>return Err(err("R_PLAN_PROFILE",s)),
                    Op::GemmF64 {
                        left,
                        right,
                        profile: GemmProfile::OrdinaryF64V1,
                    } => {
                        if !(matches!(plan.version, 4 | 5 | 7) || cfg!(feature = "runtime-mixed-csc-experimental") && plan.version == 8 || cfg!(feature = "runtime-mixed-array-experimental") && plan.version==9) {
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
                            (s, receipt.kernels), #[cfg(feature = "runtime-mixed-array-experimental")] array,
                        )?
                    }
                    Op::NativeCoo(src) => {
                        let v = view
                            .as_deref_mut()
                            .filter(|_| plan.version == 6)
                            .ok_or(err("R_PLAN_PROFILE", s))?;
                        v.native_coo(&regs[*src], l, s).map_err(|mut f| {
                            f.kernels_started = receipt.kernels;
                            f
                        })?
                     }
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeCscLu{matrix,policy} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.csc_lu(&regs[*matrix],*policy,ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeCscSolve{matrix,factor,rhs,policy} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.csc_solve((&regs[*matrix],&regs[*factor],&regs[*rhs]),*policy,ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDenseLu(matrix) if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dense_lu(&regs[*matrix],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDenseSolve{matrix,factor,rhs} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dense_solve(&regs[*matrix],&regs[*factor],&regs[*rhs],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDenseChol(matrix) if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dense_chol(&regs[*matrix],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDenseCholSolve{matrix,factor,rhs} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dense_chol_solve(&regs[*matrix],&regs[*factor],&regs[*rhs],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDenseQr(matrix) if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dense_qr(&regs[*matrix],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDenseQrRanked(matrix) if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dense_qr_ranked(&regs[*matrix],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeComplex{real,imag} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.complex(&regs[*real],&regs[*imag],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeComplexProject{source,imag} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.complex_project(&regs[*source],*imag,ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeFft{source,inverse} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.fft(&regs[*source],*inverse,ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeQrCodFactor{matrix,factor,capacity} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.qr_cod_factor(&regs[*matrix],&regs[*factor],*capacity,ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeQrCodSolve{matrix,factor,cod,rhs} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.qr_cod_solve(&regs[*matrix],&regs[*factor],&regs[*cod],&regs[*rhs],match plan.inst[*cod].op {Op::NativeQrCodFactor{capacity,..}=>capacity,_=>return Err(err("R_PLAN_PROFILE",s))},ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeDenseQrSolve{matrix,factor,rhs} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.dense_qr_solve(&regs[*matrix],&regs[*factor],&regs[*rhs],ins.desc.shape,s,receipt.kernels)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeQrProject{pair,residual} if plan.version==10=>native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.qr_project(&regs[*pair],*residual,ins.desc.shape,s)?,
                    #[cfg(feature="runtime-scalable-value-experimental")]
                    Op::NativeCscLu{..}|Op::NativeCscSolve{..}|Op::NativeDenseLu(..)|Op::NativeDenseSolve{..}|Op::NativeDenseChol(..)|Op::NativeDenseCholSolve{..}|Op::NativeDenseQr(..)|Op::NativeDenseQrRanked(..)|Op::NativeQrCodFactor{..}|Op::NativeQrCodSolve{..}|Op::NativeComplex{..}|Op::NativeComplexProject{..}|Op::NativeFft{..}|Op::NativeDenseQrSolve{..}|Op::NativeQrProject{..}=>return Err(err("R_PLAN_PROFILE",s)),
                    #[cfg(feature="runtime-scalable-value-experimental")] Op::NativeSpmv(a,b) if plan.version==10 => native.as_deref_mut().ok_or(err("R_PLAN_PROFILE",s))?.spmv(&regs[*a],&regs[*b],ins.desc.shape,s,receipt.kernels)?, #[cfg(feature = "runtime-mixed-csc-experimental")] Op::NativeSpmv(a,b) if plan.version==8 => { let v=view.as_deref_mut().ok_or(Failure {kind:"R_PLAN_PROFILE",span:s,kernels_started:receipt.kernels})?; let proof=csc.ok_or(Failure {kind:"R_PLAN_PROFILE",span:s,kernels_started:receipt.kernels})?; v.proven_spmv((at,*a,*b),(&regs[*a],&regs[*b]),plan.inst[*a].desc,proof,l,s).map_err(|mut f| { f.kernels_started=receipt.kernels;f })? }
                    Op::NativeSpmv(a, b) => {
                        let v = view
                            .as_deref_mut()
                            .filter(|_| plan.version == 6)
                            .ok_or(err("R_PLAN_PROFILE", s))?;
                        v.native_spmv(&regs[*a], &regs[*b], l, s, #[cfg(feature = "runtime-mixed-csc-experimental")] None).map_err(|mut f| {
                            f.kernels_started = receipt.kernels;
                            f
                        })?
                    }
                    Op::CowSet(source, edit) => {
                        let v = view
                            .as_deref_mut()
                            .filter(|_| matches!(plan.version, 5 | 7) || cfg!(feature = "runtime-mixed-csc-experimental") && plan.version==8)
                            .ok_or(err("R_PLAN_PROFILE", s))?;
                        v.cow_set((at, *source), &regs[*source], *edit, l, s)
                            .map_err(|mut f| {
                                f.kernels_started = receipt.kernels;
                                f
                            })?
                    }
                    Op::Input(_) => unreachable!(),
                };
                Arc::new(value)
            }
        };
        #[cfg(feature="runtime-scalable-value-experimental")]
        if plan.version==10{
            let actual=native_layout::actual(&value,s)?;
            if ins.native_layout!=actual.layout||ins.desc!=actual.desc{return Err(Failure{kind:"R_IR_TYPE",span:s,kernels_started:receipt.kernels});}
            regs.push(value);
            cancel(s,receipt.kernels)?;
            continue;
        }
        let actual = if let Some(v) = view.as_deref_mut() {
            v.observe(at, ins, &regs, &value, l, receipt.kernels, #[cfg(feature = "runtime-mixed-csc-experimental")] csc, #[cfg(feature = "runtime-mixed-array-experimental")] array)?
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
    verify_compiler_witness(plan)?;
    let (regs, receipt) = eval_verified(plan, base, l, estimate, &mut |_, _| Ok(()))?;
    // Only success reaches any mutation. Existing input values stay borrowed
    // behind Arc; aliases bind the same immutable object.
    for (name, r) in &plan.binds {
        base.bindings.insert(name.clone(), regs[*r].clone());
    }
    Ok(receipt)
}
mod control;
#[cfg(test)]
mod trusted_compare;
mod views_runtime;
#[cfg(feature = "runtime-foundation-experimental")]
pub use views_runtime::host;
#[cfg(feature = "runtime-foundation-experimental")]
pub(crate) use views_runtime::sparse_runtime::run_sparse;
#[cfg(feature = "runtime-foundation-experimental")]
pub(crate) use views_runtime::{
    run_branch_result, run_cow_result, run_ordinary_result, run_primary_calc,
};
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
    fn runtime_a03e0b2a_v1_original_witness_rebind_and_unissued() {
        let l = Limits::default();
        let mut base = Session::default();
        base.bindings.insert("A".into(), input(1, 1, vec![1.], l));
        base.bindings.insert("B".into(), input(1, 1, vec![2.], l));
        let original = base.bindings.clone();
        take_compiler_observations();
        take_source_ownership_count();
        let p = compile("C=A;", &base, l).unwrap();
        assert_compiler_issued(1);
        let mut bad = p.clone();
        bad.binds[0].1 = 1;
        bad.seal = fingerprint(&bad);
        assert_eq!(bad.compiler_witness, p.compiler_witness);
        assert_ne!(bad.seal, p.seal);
        verify(&bad, &base, l).unwrap();
        assert_eq!(
            execute(&bad, &mut base, l).unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        let mut unissued = p.clone();
        unissued.compiler_witness = None;
        verify(&unissued, &base, l).unwrap();
        assert_eq!(
            execute(&unissued, &mut base, l).unwrap_err(),
            err("R_IR_COMPILER_WITNESS", ROOT)
        );
        assert_compiler_replay(0);
        let mut wrong = bad;
        wrong.seal[0] ^= 1;
        assert_eq!(
            execute(&wrong, &mut base, l).unwrap_err().kind,
            "R_PLAN_IDENTITY"
        );
        assert_compiler_replay(0);
        assert!(base.bindings.keys().eq(original.keys()));
        assert!(
            original
                .iter()
                .all(|(n, v)| Arc::ptr_eq(v, &base.bindings[n]))
        );
        let q = compile("C=B;", &base, l).unwrap();
        assert_compiler_issued(1);
        assert_ne!(p.source_digest, q.source_digest);
        let mut a = Session {
            bindings: original.clone(),
        };
        execute(&p, &mut a, l).unwrap();
        assert_compiler_replay(1);
        execute(&q, &mut base, l).unwrap();
        assert_compiler_replay(1);
        assert!(Arc::ptr_eq(&a.bindings["C"], &original["A"]));
        assert!(Arc::ptr_eq(&base.bindings["C"], &original["B"]));
        let empty = compile_ast_version("", vec![], vec![], l, 7).unwrap();
        assert_eq!(take_compiler_observations(), (1, 0, 0));
        assert_eq!(take_source_ownership_count(), 1);
        assert_eq!(empty.compiler_witness, Some(empty.seal));
        verify_compiler_witness(&empty).unwrap();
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
#[cfg(test)]
mod source_ownership_tests {
    use super::*;
    use std::fmt::Write;
    pub(super) const CAP_BYTES: usize = 128 * 1024;
    pub(super) fn padded(body: &str, eol: &str) -> String {
        let prefix = "% public synthetic comment ";
        let body = body.replace('\n', eol);
        let n = CAP_BYTES - prefix.len() - eol.len() - body.len();
        let mut src = String::with_capacity(CAP_BYTES);
        src.push_str(prefix);
        src.extend(std::iter::repeat_n('q', n));
        src.push_str(eol);
        src.push_str(&body);
        assert_eq!(src.len(), CAP_BYTES);
        src
    }
    pub(super) fn hex(bytes: [u8; 32]) -> String {
        let mut s = String::with_capacity(64);
        for b in bytes {
            write!(&mut s, "{b:02x}").unwrap();
        }
        s
    }
    pub(super) fn unit(root: &Arc<str>, plans: &[&Plan], expected: &str) {
        assert_eq!(root.as_ref(), expected);
        let digest = crate::content_digest::sha256_direct(expected.as_bytes());
        // Count actual distinct live text pointers, not Arc reference count or RSS.
        let mut pointers = BTreeMap::from([(root.as_ptr(), root.len())]);
        for p in plans {
            assert!(Arc::ptr_eq(root, &p.source));
            assert_eq!(p.source.as_ptr(), root.as_ptr());
            assert_eq!(p.source.as_ref(), expected);
            assert_eq!(p.source_digest, digest);
            for i in &p.inst {
                assert_eq!(
                    &p.source[i.span.start..i.span.end],
                    &expected[i.span.start..i.span.end]
                );
            }
            pointers.insert(p.source.as_ptr(), p.source.len());
        }
        assert_eq!(pointers.len(), 1);
        assert_eq!(pointers.values().sum::<usize>(), expected.len());
    }
    #[test]
    fn runtime_a03e0b1_linear_source_owner_clone_and_independent_compiles() {
        let l = Limits::default();
        let sparse_inputs = vec![
            (
                "T".into(),
                Desc {
                    kind: Kind::CooF64,
                    shape: Shape::new(&[3, 3], l.value).unwrap(),
                    nnz: 2,
                },
            ),
            (
                "X".into(),
                Desc {
                    kind: Kind::DenseF64,
                    shape: Shape::new(&[3, 1], l.value).unwrap(),
                    nnz: 0,
                },
            ),
        ];
        for (version, body, inputs) in [
            (1, "A=[1,2;3,4];B=A;\n", vec![]),
            (4, "A=[1,2;3,4];B=gemm_f64(A,[2;3]);\n", vec![]),
            (5, "A=[1,2;3,4];B=cow_set_f64(A,1,2,-0);\n", vec![]),
            (
                6,
                "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n",
                sparse_inputs,
            ),
            (7, "A=[1,2;3,4];B=gemm_f64(A,[2;3]);\n", vec![]),
        ] {
            let raw = padded(body, "\n");
            let mut caller = raw.clone();
            take_source_ownership_count();
            let p = compile_signature_version(&caller, inputs.clone(), l, version).unwrap();
            assert_eq!(take_source_ownership_count(), 1);
            caller.clear();
            caller.push_str("replaced caller");
            drop(caller);
            unit(&p.source, &[&p], &raw);
            let q = compile_signature_version(&raw, inputs.clone(), l, version).unwrap();
            assert_eq!(take_source_ownership_count(), 1);
            assert!(!Arc::ptr_eq(&p.source, &q.source));
            assert_ne!(p.source.as_ptr(), q.source.as_ptr());
            assert_eq!((p.source_digest, p.seal), (q.source_digest, q.seal));
            unit(&q.source, &[&q], &raw);
            let mut alternate = p.clone();
            alternate.source = Arc::clone(&q.source); // legitimate independent same-byte payload
            verify_signature_version(&alternate, &inputs, l, version).unwrap();
            assert_eq!(take_source_ownership_count(), 0);
            let mut stale = p.clone();
            let mut changed = raw.clone();
            changed.replace_range(0..1, " ");
            stale.source = Arc::<str>::from(changed.as_str());
            assert_eq!(
                verify_signature_version(&stale, &inputs, l, version)
                    .unwrap_err()
                    .kind,
                "R_PLAN_IDENTITY"
            );
            let weak = Arc::downgrade(&p.source);
            let cloned = p.clone();
            drop(p);
            assert!(weak.upgrade().is_some());
            drop(cloned);
            assert!(weak.upgrade().is_none());
            assert_eq!(q.source.as_ref(), raw);
            if version == 1 {
                let mut base = Session::default();
                execute(&q, &mut base, l).unwrap();
                assert_eq!(
                    base.bindings["B"].dense_f64_at(&[1, 1]).unwrap().to_bits(),
                    4f64.to_bits()
                );
                assert_eq!(take_source_ownership_count(), 0);
            }
        }
        let p = compile_ast_version("", vec![], vec![], l, 7).unwrap();
        let q = compile_ast_version("", vec![], vec![], l, 7).unwrap();
        assert_eq!(take_source_ownership_count(), 2);
        unit(&p.source, &[&p], "");
        assert!(!Arc::ptr_eq(&p.source, &q.source));
        assert_eq!((p.source_digest, p.seal), (q.source_digest, q.seal));
        let weak = Arc::downgrade(&p.source);
        drop(p);
        assert!(weak.upgrade().is_none());
    }
    #[test]
    fn runtime_a03e0b1_linear_invalid_lex_never_owns_source() {
        let l = Limits::default();
        let large = format!("{}q", padded("A=1;\n", "\n"));
        for bad in [large.as_str(), "A=1;% 非 ASCII\n"] {
            take_source_ownership_count();
            assert_eq!(
                compile_signature_version(bad, vec![], l, 4).unwrap_err(),
                err("R_SOURCE", ROOT)
            );
            assert_eq!(take_source_ownership_count(), 0);
        }
    }
}

#[cfg(feature = "runtime-mixed-csc-experimental")]
fn csc_static_op(op: &Op, prior: &[Inst], inputs: &[(String, Desc)], s: Span) -> R<()> {
    let dense = |i| Ok::<bool, Failure>(reg(prior, i, s)?.desc.kind == Kind::DenseF64);
    let ok = match op {
        Op::Input(i) => inputs
            .get(*i)
            .is_some_and(|(_, d)| matches!(d.kind, Kind::DenseF64 | Kind::CscF64)),
        Op::NativeSpmv(..) => true, // The original typed infer checks the exact operand shapes.
        Op::Column(i, ..) | Op::CowSet(i, ..) => dense(*i)?,
        Op::GemmF64 { left, right, .. } => dense(*left)? && dense(*right)?,
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(err("C7_PROFILE", s))
    }
}

#[cfg(feature = "runtime-mixed-array-experimental")]
mod array_static;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use views_runtime::native_calc::run as run_native_calc;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use views_runtime::native_calc::run_named_profiled as run_native_named_profiled_calc;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use views_runtime::native_calc::run_file as run_native_file_calc;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use views_runtime::native_calc::{
    run_named as run_native_named_calc, run_named_presented as run_native_named_presented_calc,
};

#[cfg(feature = "runtime-foundation-experimental")]
pub use views_runtime::{TypedReplReply, TypedReplSession};

#[cfg(feature = "runtime-scalable-value-experimental")]
mod native_layout;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use views_runtime::native_calc::NativeReplSession;
