//! Profile3 typed array metadata only. This module never executes/gathers.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ArrayTransform {
    Slice {
        axis: u8,
        start: u64,
        len: u64,
        step: i64,
    },
    Permute {
        rank: u8,
        order: [u8; 8],
    },
    Reshape {
        shape: Shape,
    },
    #[cfg(feature = "runtime-scalable-value-experimental")]
    Broadcast {
        shape: Shape,
    },
    Materialize,
}
pub(super) fn array_desc(d: Desc, p: Policy, s: Span) -> R<()> {
    if d.kind != Kind::DenseF64 || d.nnz != 0 {
        return Err(err("C7_PROFILE", s));
    }
    d.shape.checked_array(p).map_err(|_| err("R_ND_SHAPE", s))?;
    Ok(())
}
fn safe_transform(t: &ArrayTransform, p: Policy, s: Span) -> R<()> {
    match t {
        ArrayTransform::Slice {
            axis,
            start,
            len,
            step,
        } => {
            if *axis >= 8
                || *start >= p.max_axis
                || *len == 0
                || *len > p.max_axis
                || *step == 0
                || step.unsigned_abs() > p.max_axis
            {
                return Err(err("R_ND_INDEX", s));
            }
        }
        ArrayTransform::Permute { rank, order } => {
            let n = usize::from(*rank);
            if !(1..=8).contains(&n) || order[n..].iter().any(|&x| x != 0) {
                return Err(err("R_ND_PERMUTE", s));
            }
            let mut seen = [false; 8];
            for &a in &order[..n] {
                let i = usize::from(a);
                if i >= n || seen[i] {
                    return Err(err("R_ND_PERMUTE", s));
                }
                seen[i] = true;
            }
        }
        ArrayTransform::Reshape { shape } => shape
            .checked_array(p)
            .map_err(|_| err("R_ND_RESHAPE_SHAPE", s))?,
        #[cfg(feature = "runtime-scalable-value-experimental")]
        ArrayTransform::Broadcast { .. } => return Err(err("C7_PROFILE", s)),
        ArrayTransform::Materialize => {}
    }
    Ok(())
}
/// Before any shape axes()/digest/infer use on untrusted v9 fields. No lowering,
/// no numerical data scans, no current seal recomputation in this precheck.
pub(super) fn shallow_plan(p: &Plan, policy: Policy) -> R<()> {
    if p.version != 9 || p.inputs.len() > 128 || p.inst.len() > 4096 || p.binds.len() > 512 {
        return Err(err("R_PLAN_PROFILE", ROOT));
    }
    for (_, d) in &p.inputs {
        array_desc(*d, policy, ROOT)?;
    }
    for (i, ins) in p.inst.iter().enumerate() {
        array_desc(ins.desc, policy, ins.span)?;
        check_op(&ins.op, &p.inst[..i], &p.inputs, policy, ins.span)?;
    }
    for (_, i) in &p.binds {
        reg(&p.inst, *i, ROOT)?;
    }
    Ok(())
}
pub(super) fn check_op(
    op: &Op,
    prior: &[Inst],
    inputs: &[(String, Desc)],
    p: Policy,
    s: Span,
) -> R<()> {
    match op {
        Op::Input(i) => array_desc(inputs.get(*i).ok_or(err("R_IR_INPUT", s))?.1, p, s),
        Op::ArrayTransform { source, transform } => {
            array_desc(reg(prior, *source, s)?.desc, p, s)?;
            safe_transform(transform, p, s)
        }
        Op::GemmF64 { left, right, .. } => {
            for i in [left, right] {
                let d = reg(prior, *i, s)?.desc;
                array_desc(d, p, s)?;
                if d.shape.axes().len() != 2 {
                    return Err(err("R4_GEMM_SHAPE", s));
                }
            }
            Ok(())
        }
        _ => Err(err("C7_PROFILE", s)),
    }
}
pub(super) fn transform_work(t: &ArrayTransform, source: Shape, out: Shape, s: Span) -> R<u64> {
    let r = out.axes().len() as u64;
    match t {
        ArrayTransform::Materialize => checked_add(
            checked_add(256, checked_mul(64, r, s)?, s)?,
            checked_mul(
                checked_add(64, checked_mul(16, r, s)?, s)?,
                out.logical(),
                s,
            )?,
            s,
        ),
        _ => checked_add(
            256,
            checked_mul(64, r.max(source.axes().len() as u64), s)?,
            s,
        ),
    }
}
pub(super) fn infer_array(
    source: usize,
    t: &ArrayTransform,
    prior: &[Inst],
    p: Policy,
    s: Span,
) -> R<(Desc, Cost)> {
    let d = reg(prior, source, s)?.desc;
    array_desc(d, p, s)?;
    safe_transform(t, p, s)?;
    let a = d.shape.axes();
    let r = a.len();
    let mut axes = [0; 8];
    axes[..r].copy_from_slice(a);
    let shape = match t {
        ArrayTransform::Slice {
            axis,
            start,
            len,
            step,
        } => {
            let k = usize::from(*axis);
            let dim = *a.get(k).ok_or(err("R_ND_INDEX", s))?;
            let last = i128::from(*start)
                .checked_add(
                    i128::from(len - 1)
                        .checked_mul(i128::from(*step))
                        .ok_or(err("R_ND_INDEX", s))?,
                )
                .ok_or(err("R_ND_INDEX", s))?;
            if *start >= dim || last < 0 || last >= i128::from(dim) {
                return Err(err("R_ND_INDEX", s));
            }
            axes[k] = *len;
            Shape::new(&axes[..r], p).map_err(|_| err("R_ND_INDEX", s))?
        }
        ArrayTransform::Permute { rank, order } => {
            if usize::from(*rank) != r {
                return Err(err("R_ND_PERMUTE", s));
            }
            for (i, &j) in order[..r].iter().enumerate() {
                axes[i] = a[usize::from(j)];
            }
            Shape::new(&axes[..r], p).map_err(|_| err("R_ND_PERMUTE", s))?
        }
        ArrayTransform::Reshape { shape } => {
            if shape.logical() != d.shape.logical() {
                return Err(err("R_ND_RESHAPE_SHAPE", s));
            }
            *shape
        }
        #[cfg(feature = "runtime-scalable-value-experimental")]
        ArrayTransform::Broadcast { .. } => return Err(err("C7_PROFILE", s)),
        ArrayTransform::Materialize => d.shape,
    };
    let out = Desc { shape, ..d };
    let q = out.quote(p, s)?;
    Ok((
        out,
        Cost {
            output: q.payload_bytes,
            scratch: 0,
            work: transform_work(t, d.shape, shape, s)?,
        },
    ))
}
fn expr_arg(a: Arg, code: &'static str) -> R<Expr> {
    match a {
        Arg::Expr(e) => Ok(e),
        Arg::All(s) | Arg::End(s) => Err(err(code, s)),
        Arg::Range(q) => Err(err(code, q.span)),
    }
}
fn number(a: Arg, code: &'static str) -> R<(f64, Span)> {
    let e = expr_arg(a, code)?;
    match e.kind {
        ExprKind::Number(v) if v.is_finite() && v.fract() == 0. => Ok((v, e.span)),
        _ => Err(err(code, e.span)),
    }
}
fn positive(a: Arg, max: u64, code: &'static str) -> R<u64> {
    let (v, s) = number(a, code)?;
    if v < 1. || v > max as f64 {
        return Err(err(code, s));
    }
    Ok(v as u64)
}
pub(super) fn lower(c: &mut Compiler, e: Expr) -> R<usize> {
    let s = e.span;
    match e.kind {
        ExprKind::Name(name) => c.env.get(&name).copied().ok_or(err("R_UNKNOWN_NAME", s)),
        ExprKind::Apply(name, args) if !c.env.contains_key(&name) => {
            let len = args.len();
            let mut a = args.into_iter();
            let p = c.p;
            if name == "gemm_f64" {
                if len != 2 {
                    return Err(err("C7_PROFILE", s));
                }
                let left = c.lower(expr_arg(
                    a.next().ok_or(err("C7_PROFILE", s))?,
                    "C7_PROFILE",
                )?)?;
                let right = c.lower(expr_arg(
                    a.next().ok_or(err("C7_PROFILE", s))?,
                    "C7_PROFILE",
                )?)?;
                return c.emit(
                    Op::GemmF64 {
                        left,
                        right,
                        profile: GemmProfile::OrdinaryF64V1,
                    },
                    s,
                );
            }
            let (code, min, max) = match name.as_str() {
                "nd_slice" => ("R_ND_INDEX", 5, 5),
                "nd_permute" => ("R_ND_PERMUTE", 2, 9),
                "nd_reshape" => ("R_ND_RESHAPE_SHAPE", 2, 9),
                "nd_materialize" => ("C7_PROFILE", 1, 1),
                _ => return Err(err("C7_PROFILE", s)),
            };
            if len < min || len > max {
                return Err(err(code, s));
            }
            let source = c.lower(expr_arg(a.next().ok_or(err(code, s))?, code)?)?;
            let transform = match name.as_str() {
                "nd_slice" => {
                    let axis = (positive(a.next().ok_or(err(code, s))?, 8, code)? - 1) as u8;
                    let start = positive(a.next().ok_or(err(code, s))?, p.max_axis, code)? - 1;
                    let len = positive(a.next().ok_or(err(code, s))?, p.max_axis, code)?;
                    let (v, sp) = number(a.next().ok_or(err(code, s))?, code)?;
                    if v == 0. || v.abs() > p.max_axis as f64 {
                        return Err(err(code, sp));
                    }
                    ArrayTransform::Slice {
                        axis,
                        start,
                        len,
                        step: v as i64,
                    }
                }
                "nd_permute" => {
                    let mut order = [0u8; 8];
                    let rank = len - 1;
                    for (i, v) in a.enumerate() {
                        order[i] = (positive(v, 8, code)? - 1) as u8;
                    }
                    ArrayTransform::Permute {
                        rank: rank as u8,
                        order,
                    }
                }
                "nd_reshape" => {
                    let rank = len - 1;
                    let mut axes = [0u64; 8];
                    for (i, v) in a.enumerate() {
                        axes[i] = positive(v, p.max_axis, code)?;
                    }
                    let shape = Shape::new(&axes[..rank], p).map_err(|_| err(code, s))?;
                    shape.checked_array(p).map_err(|_| err(code, s))?;
                    ArrayTransform::Reshape { shape }
                }
                "nd_materialize" => ArrayTransform::Materialize,
                _ => return Err(err("C7_PROFILE", s)),
            };
            c.emit(Op::ArrayTransform { source, transform }, s)
        }
        _ => Err(err("C7_PROFILE", s)),
    }
}
pub(super) fn seal_transform(r: &mut SealRecord, source: usize, t: &ArrayTransform) {
    r.tag(12);
    r.uint(source as u64);
    match t {
        ArrayTransform::Slice {
            axis,
            start,
            len,
            step,
        } => {
            r.tag(1);
            r.tag(*axis);
            r.uint(*start);
            r.uint(*len);
            r.push(&step.to_le_bytes());
        }
        ArrayTransform::Permute { rank, order } => {
            r.tag(2);
            r.tag(*rank);
            if let Some(a) = order.get(..usize::from(*rank)) {
                r.push(a);
            }
        }
        ArrayTransform::Reshape { shape } => {
            r.tag(3);
            r.shape(*shape);
        }
        ArrayTransform::Materialize => r.tag(4),
        #[cfg(feature = "runtime-scalable-value-experimental")]
        ArrayTransform::Broadcast { shape } => {
            r.tag(5);
            r.shape(*shape);
        }
    }
}
/// Count records before issuance, only source argument expressions can emit.
/// Metadata literals are consumed by the ordinary compiler, not this census.
pub(super) fn expr_records(e: &Expr, names: &std::collections::BTreeSet<String>) -> R<usize> {
    let s = e.span;
    let arg = |a: &Arg| match a {
        Arg::Expr(x) => expr_records(x, names),
        _ => Err(err("C7_PROFILE", s)),
    };
    let add = |a: usize, b: usize| a.checked_add(b).ok_or(err("C6_CONTROL_LIMIT", s));
    match &e.kind {
        ExprKind::Name(_) => Ok(0),
        ExprKind::Apply(n, args) if !names.contains(n) => {
            if n == "gemm_f64" {
                match args.as_slice() {
                    [a, b] => add(add(arg(a)?, arg(b)?)?, 1),
                    _ => Err(err("C7_PROFILE", s)),
                }
            } else if matches!(
                n.as_str(),
                "nd_slice" | "nd_permute" | "nd_reshape" | "nd_materialize"
            ) {
                // Preserve malformed arity diagnostics at actual normal lower;
                // count a would-be transform only, never parse metadata again.
                if let Some(a) = args.first() {
                    add(arg(a)?, 1)
                } else {
                    Ok(1)
                }
            } else {
                Err(err("C7_PROFILE", s))
            }
        }
        _ => Err(err("C7_PROFILE", s)),
    }
}
