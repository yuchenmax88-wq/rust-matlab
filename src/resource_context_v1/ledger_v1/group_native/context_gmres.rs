//! Restarted, twice-MGS GMRES for real finite canonical CSC. Explicit actual
//! residual is the only success test. One private output and one charged
//! scratch owner; no domain shortcut, fallback, or condition guarantee.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)] // pay before indexed numerical reads
use super::super::spmv_native::{SpmvStrategy, matrix_consistent, multiply_paid};
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GmresPolicyV1 {
    pub restart: u64,
    pub max_iterations: u64,
    pub relative_tolerance: f64,
    pub absolute_tolerance: f64,
    pub orthogonality_tolerance: f64,
    pub breakdown_tolerance: f64,
    pub pivot_tolerance: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresPolicyFieldV1 {
    Restart,
    MaxIterations,
    RelativeTolerance,
    AbsoluteTolerance,
    OrthogonalityTolerance,
    BreakdownTolerance,
    PivotTolerance,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresOperandV1 {
    Matrix,
    Rhs,
    Workspace,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresInputCodeV1 {
    ForeignContext,
    WrongJob,
    Shape,
    Length,
    Representation,
    Invariant,
    Ledger(E),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GmresProgressV1 {
    pub iterations: u64,
    pub cycles: u64,
    pub matvecs: u128,
    pub explicit_residuals: u128,
    pub rhs_norm_bits: Option<u64>,
    pub tolerance_bits: Option<u64>,
    pub residual_norm_bits: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresNumericalCodeV1 {
    NonFinite,
    Orthogonality,
    Breakdown,
    Pivot,
    NoConvergence,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum GmresErrorV1 {
    Policy {
        field: GmresPolicyFieldV1,
        need: Option<u128>,
        cap: Option<u128>,
        raw_word: Option<u64>,
    },
    Input {
        operand: GmresOperandV1,
        code: GmresInputCodeV1,
        need: Option<u128>,
        cap: Option<u128>,
    },
    Native {
        phase: GroupPhaseV1,
        role: Option<usize>,
        requested_bytes: [u128; 2],
        actual_capacity_bytes: [Option<u64>; 2],
        ledger: E,
        work: Option<WorkPrepayReceiptV1>,
    },
    Ledger {
        error: E,
        operation: &'static str,
        index: Option<u64>,
        progress: GmresProgressV1,
        actual_capacity_bytes: [u64; 2],
        work: WorkPrepayReceiptV1,
    },
    Spmv {
        error: SpmvErrorV1,
        progress: GmresProgressV1,
        actual_capacity_bytes: [u64; 2],
        work: WorkPrepayReceiptV1,
    },
    Numerical {
        code: GmresNumericalCodeV1,
        operation: &'static str,
        index: Option<u64>,
        raw_word: Option<u64>,
        progress: GmresProgressV1,
        actual_capacity_bytes: [u64; 2],
        work: WorkPrepayReceiptV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GmresReceiptV1 {
    pub owner: ResourceOwnerIdV1,
    pub n: u64,
    pub nnz: u64,
    pub restart: u64,
    pub progress: GmresProgressV1,
    pub work: WorkPrepayReceiptV1,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [u64; 2],
    pub distinct_input_bytes: u128,
}
use GmresErrorV1 as ErrV;
use GmresInputCodeV1 as IC;
use GmresNumericalCodeV1 as Num;
use GmresOperandV1 as Op;
use GmresPolicyFieldV1 as PF;
type A<T> = Result<T, ErrV>;
fn input(op: Op, code: IC, need: Option<u128>, cap: Option<u128>) -> ErrV {
    ErrV::Input {
        operand: op,
        code,
        need,
        cap,
    }
}
fn bad(op: Op, code: IC) -> ErrV {
    input(op, code, None, None)
}
fn binding(op: Op, e: SourceBindingError) -> ErrV {
    bad(
        op,
        match e {
            SourceBindingError::ForeignContext => IC::ForeignContext,
            SourceBindingError::WrongJob => IC::WrongJob,
            SourceBindingError::Ledger(e) => IC::Ledger(e),
        },
    )
}
fn policy(n: u64, p: GmresPolicyV1) -> A<()> {
    if p.max_iterations == 0 {
        return Err(ErrV::Policy {
            field: PF::MaxIterations,
            need: Some(1),
            cap: Some(0),
            raw_word: None,
        });
    }
    let cap = n.min(p.max_iterations);
    if p.restart == 0 || p.restart > cap {
        return Err(ErrV::Policy {
            field: PF::Restart,
            need: Some(if p.restart == 0 { 1 } else { p.restart as u128 }),
            cap: Some(if p.restart == 0 { 0 } else { cap as u128 }),
            raw_word: None,
        });
    }
    for (field, v, valid) in [
        (
            PF::RelativeTolerance,
            p.relative_tolerance,
            (0.0..1.0).contains(&p.relative_tolerance),
        ),
        (
            PF::AbsoluteTolerance,
            p.absolute_tolerance,
            p.absolute_tolerance >= 0.0,
        ),
        (
            PF::OrthogonalityTolerance,
            p.orthogonality_tolerance,
            p.orthogonality_tolerance > 0.0 && p.orthogonality_tolerance < 1.0,
        ),
        (
            PF::BreakdownTolerance,
            p.breakdown_tolerance,
            (0.0..1.0).contains(&p.breakdown_tolerance),
        ),
        (
            PF::PivotTolerance,
            p.pivot_tolerance,
            (0.0..1.0).contains(&p.pivot_tolerance),
        ),
    ] {
        if !v.is_finite() || !valid {
            return Err(ErrV::Policy {
                field,
                need: None,
                cap: None,
                raw_word: Some(v.to_bits()),
            });
        }
    }
    Ok(())
}
fn layout(n: u64, m: u64, nnz: u64) -> A<([u64; 2], [u128; 2], u128)> {
    let n = u128::from(n);
    let m = u128::from(m);
    let repr = || bad(Op::Workspace, IC::Representation);
    let scratch = (m + 2)
        .checked_mul(n)
        .and_then(|x| m.checked_mul(m + 1).and_then(|h| x.checked_add(h)))
        .and_then(|x| x.checked_add(4 * m + 1))
        .ok_or_else(repr)?;
    let cap = (isize::MAX as u128)
        .min(usize::MAX as u128)
        .min(u64::MAX as u128);
    let mut requested = [0; 2];
    let mut lengths = [0; 2];
    for (i, v) in [n, scratch].into_iter().enumerate() {
        let b = v.checked_mul(8).ok_or_else(repr)?;
        if b > cap {
            return Err(input(Op::Workspace, IC::Representation, Some(b), Some(cap)));
        }
        requested[i] = b;
        lengths[i] = u64::try_from(v).map_err(|_| repr())?;
    }
    let floor = scratch
        .checked_add(7 * n)
        .and_then(|x| x.checked_add(8 * u128::from(nnz) + 3))
        .ok_or_else(repr)?;
    Ok((lengths, requested, floor))
}
const TABLE: [RoleSpec; 2] = [
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, false),
];
struct Draft<'j> {
    res: PhaseReservation<'j, 2>,
    output: Option<NativeBuffer<f64>>,
    scratch: Option<NativeBuffer<f64>>,
    pending: Option<Arc<OwnerInner<f64>>>,
    actual: [Option<u64>; 2],
    requested: [u128; 2],
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(RoleOp::iterative(1), &mut self.scratch, &mut None);
        drop_shared(RoleOp::iterative(0), &mut self.output, &mut self.pending);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::GmresAfterRollback);
        }
    }
}
fn native(
    d: &Draft<'_>,
    phase: Phase,
    role: Option<usize>,
    ledger: E,
    actual: Option<u64>,
    work: Option<WorkPrepayReceiptV1>,
) -> ErrV {
    let mut caps = d.actual;
    if let Some(r) = role
        && actual.is_some()
    {
        caps[r] = actual;
    }
    ErrV::Native {
        phase,
        role,
        requested_bytes: d.requested,
        actual_capacity_bytes: caps,
        ledger,
        work,
    }
}

struct Meter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    progress: GmresProgressV1,
    actual_capacity_bytes: [u64; 2],
}
impl Meter<'_, '_> {
    fn ledger(&self, error: E, operation: &'static str, index: Option<u64>) -> ErrV {
        ErrV::Ledger {
            error,
            operation,
            index,
            progress: self.progress,
            actual_capacity_bytes: self.actual_capacity_bytes,
            work: self.work.receipt(),
        }
    }
    fn failure(
        &self,
        code: Num,
        operation: &'static str,
        index: Option<u64>,
        raw_word: Option<u64>,
    ) -> ErrV {
        ErrV::Numerical {
            code,
            operation,
            index,
            raw_word,
            progress: self.progress,
            actual_capacity_bytes: self.actual_capacity_bytes,
            work: self.work.receipt(),
        }
    }
    fn pay(&mut self, operation: &'static str, index: Option<u64>, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::GmresBeforeAction {
            operation,
            index,
            cost,
        });
        self.work
            .charge(cost)
            .map_err(|e| self.ledger(e, operation, index))?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresAfterAction {
            operation,
            index,
            cost,
            authorized: self.work.receipt().authorized,
            prepaid: self.work.receipt().prepaid,
        });
        Ok(())
    }
    fn finite(&self, v: f64, op: &'static str, index: Option<u64>) -> A<f64> {
        if v.is_finite() {
            Ok(v)
        } else {
            Err(self.failure(Num::NonFinite, op, index, Some(v.to_bits())))
        }
    }
}
fn ix(i: usize) -> Option<u64> {
    Some(i as u64)
}
fn zero_vec(c: &mut Meter<'_, '_>, out: &mut Vec<f64>, n: usize) -> A<()> {
    let mut i = 0;
    while i < n {
        let k = (n - i).min(256);
        c.pay("initialize", ix(i), k as u64)?;
        if i + k > out.capacity() {
            return Err(c.failure(Num::Invariant, "initialize", ix(i), None));
        }
        out.resize(i + k, 0.0);
        i += k;
    }
    Ok(())
}
fn zero(c: &mut Meter<'_, '_>, out: &mut [f64], op: &'static str) -> A<()> {
    for (i, ch) in out.chunks_mut(256).enumerate() {
        c.pay(op, ix(i * 256), ch.len() as u64)?;
        ch.fill(0.0);
    }
    Ok(())
}
fn norm(c: &mut Meter<'_, '_>, a: &[f64], op: &'static str) -> A<f64> {
    let (mut scale, mut ssq) = (0.0_f64, 1.0_f64);
    for i in 0..a.len() {
        c.pay(op, ix(i), 1)?;
        let v = c.finite(a[i], op, ix(i))?.abs();
        if v != 0.0 {
            if scale < v {
                let r = scale / v;
                ssq = 1.0 + ssq * r * r;
                scale = v;
            } else {
                let r = v / scale;
                ssq += r * r;
            }
            c.finite(ssq, op, ix(i))?;
        }
    }
    c.pay(op, None, 1)?;
    c.finite(scale * ssq.sqrt(), op, None)
}
fn dot(c: &mut Meter<'_, '_>, a: &[f64], b: &[f64], op: &'static str) -> A<f64> {
    let (mut sum, mut correction) = (0.0_f64, 0.0_f64);
    for i in 0..a.len() {
        c.pay(op, ix(i), 1)?;
        let z = c.finite(a[i] * b[i], op, ix(i))?;
        let y = c.finite(z - correction, op, ix(i))?;
        let t = c.finite(sum + y, op, ix(i))?;
        correction = c.finite((t - sum) - y, op, ix(i))?;
        sum = t;
    }
    Ok(sum)
}
fn axpy(c: &mut Meter<'_, '_>, dst: &mut [f64], src: &[f64], coef: f64, op: &'static str) -> A<()> {
    for i in 0..dst.len() {
        c.pay(op, ix(i), 1)?;
        let z = c.finite(coef * src[i], op, ix(i))?;
        dst[i] = c.finite(dst[i] + z, op, ix(i))?;
    }
    Ok(())
}
fn normalize_to(c: &mut Meter<'_, '_>, dst: &mut [f64], src: &[f64], beta: f64) -> A<()> {
    for i in 0..dst.len() {
        c.pay("basis_normalize", ix(i), 1)?;
        dst[i] = c.finite(src[i] / beta, "basis_normalize", ix(i))?;
    }
    Ok(())
}
#[derive(Clone, Copy)]
struct Matrix<'a> {
    ptr: &'a [u64],
    rows: &'a [u64],
    values: &'a [f64],
}
fn matvec(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    a: Matrix<'_>,
    x: &[f64],
    w: &mut [f64],
) -> A<()> {
    zero(c, w, "spmv_zero")?;
    multiply_paid(
        job,
        w,
        SpmvStrategy {
            ptr: a.ptr,
            rows: a.rows,
            values: a.values,
            x,
        },
        w.len() as u64,
        c.actual_capacity_bytes[1],
        |cost| {
            c.work
                .charge(u64::try_from(cost).expect("bounded CSC group"))
        },
    )
    .map_err(|error| ErrV::Spmv {
        error,
        progress: c.progress,
        actual_capacity_bytes: c.actual_capacity_bytes,
        work: c.work.receipt(),
    })?;
    c.progress.matvecs += 1;
    Ok(())
}
fn residual(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    a: Matrix<'_>,
    b: &[f64],
    x: &[f64],
    w: &mut [f64],
) -> A<f64> {
    matvec(c, job, a, x, w)?;
    for i in 0..b.len() {
        c.pay("residual_subtract", ix(i), 1)?;
        w[i] = c.finite(b[i] - w[i], "residual_subtract", ix(i))?;
    }
    let r = norm(c, w, "residual_norm")?;
    c.progress.explicit_residuals += 1;
    c.progress.residual_norm_bits = Some(r.to_bits());
    Ok(r)
}

fn run(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    a: Matrix<'_>,
    b: &[f64],
    x: &mut [f64],
    scratch: &mut [f64],
    p: GmresPolicyV1,
) -> A<()> {
    let n = b.len();
    let m = p.restart as usize;
    let ld = m + 1;
    let (basis, rest) = scratch.split_at_mut(ld * n);
    let (w, rest) = rest.split_at_mut(n);
    let (h, rest) = rest.split_at_mut(ld * m);
    let (cs, rest) = rest.split_at_mut(m);
    let (sn, rest) = rest.split_at_mut(m);
    let (g, y) = rest.split_at_mut(ld);
    debug_assert_eq!(y.len(), m);
    let bn = norm(c, b, "rhs_norm")?;
    c.progress.rhs_norm_bits = Some(bn.to_bits());
    c.pay("tolerance", None, 1)?;
    let tol = p
        .absolute_tolerance
        .max(c.finite(p.relative_tolerance * bn, "tolerance", None)?);
    c.progress.tolerance_bits = Some(tol.to_bits());
    let mut beta = residual(c, job, a, b, x, w)?;
    // No estimated residual may authorize success, even for initial zero RHS.
    if beta <= tol {
        return Ok(());
    }
    while c.progress.iterations < p.max_iterations {
        c.progress.cycles += 1;
        zero(c, g, "restart_g")?;
        c.pay("restart_beta", None, 1)?;
        g[0] = beta;
        normalize_to(c, &mut basis[..n], w, beta)?;
        let first = norm(c, &basis[..n], "basis_norm")?;
        c.pay("orthogonality_check", Some(0), 1)?;
        if (first - 1.0).abs() > p.orthogonality_tolerance {
            return Err(c.failure(
                Num::Orthogonality,
                "basis_norm",
                Some(0),
                Some(first.to_bits()),
            ));
        }
        let steps = (p.restart.min(p.max_iterations - c.progress.iterations)) as usize;
        let mut k = 0;
        let mut breakdown = false;
        for j in 0..steps {
            let vj = &basis[j * n..(j + 1) * n];
            matvec(c, job, a, vj, w)?;
            let avnorm = norm(c, w, "arnoldi_input_norm")?;
            // Two explicit MGS passes; H stores their finite sum.
            for pass in 0..2 {
                for i in 0..=j {
                    let vi = &basis[i * n..(i + 1) * n];
                    let d = dot(c, vi, w, "arnoldi_dot")?;
                    c.pay("arnoldi_h", ix(j * ld + i), 1)?;
                    h[j * ld + i] = if pass == 0 {
                        d
                    } else {
                        c.finite(h[j * ld + i] + d, "arnoldi_h", ix(j * ld + i))?
                    };
                    axpy(c, w, vi, -d, "arnoldi_axpy")?;
                }
            }
            let next = norm(c, w, "arnoldi_norm")?;
            c.pay("arnoldi_breakdown", ix(j), 1)?;
            h[j * ld + j + 1] = next;
            breakdown = next <= p.breakdown_tolerance * avnorm;
            if !breakdown {
                let (prev, tail) = basis.split_at_mut((j + 1) * n);
                let vnext = &mut tail[..n];
                normalize_to(c, vnext, w, next)?;
                let vn = norm(c, vnext, "basis_norm")?;
                c.pay("orthogonality_check", ix(j + 1), 1)?;
                if (vn - 1.0).abs() > p.orthogonality_tolerance {
                    return Err(c.failure(
                        Num::Orthogonality,
                        "basis_norm",
                        ix(j + 1),
                        Some(vn.to_bits()),
                    ));
                }
                for i in 0..=j {
                    let d = dot(c, &prev[i * n..(i + 1) * n], vnext, "basis_dot")?;
                    c.pay("orthogonality_check", ix(i), 1)?;
                    if d.abs() > p.orthogonality_tolerance {
                        return Err(c.failure(
                            Num::Orthogonality,
                            "basis_dot",
                            ix(i),
                            Some(d.to_bits()),
                        ));
                    }
                }
            }
            for i in 0..j {
                c.pay("givens_apply", ix(i), 1)?;
                let a0 = h[j * ld + i];
                let a1 = h[j * ld + i + 1];
                let co = cs[i];
                let si = sn[i];
                h[j * ld + i] = c.finite(
                    c.finite(co * a0, "givens_apply", ix(i))?
                        + c.finite(si * a1, "givens_apply", ix(i))?,
                    "givens_apply",
                    ix(i),
                )?;
                h[j * ld + i + 1] = c.finite(
                    c.finite(-si * a0, "givens_apply", ix(i))?
                        + c.finite(co * a1, "givens_apply", ix(i))?,
                    "givens_apply",
                    ix(i),
                )?;
            }
            c.pay("givens_new", ix(j), 1)?;
            let a0 = h[j * ld + j];
            let a1 = h[j * ld + j + 1];
            let rho = c.finite(a0.hypot(a1), "givens_norm", ix(j))?;
            if rho == 0.0 {
                return Err(c.failure(Num::Breakdown, "givens_zero", ix(j), Some(rho.to_bits())));
            }
            let co = c.finite(a0 / rho, "givens_cos", ix(j))?;
            let si = c.finite(a1 / rho, "givens_sin", ix(j))?;
            cs[j] = co;
            sn[j] = si;
            h[j * ld + j] = rho;
            h[j * ld + j + 1] = 0.0;
            c.pay("givens_rhs", ix(j), 1)?;
            let gj = g[j];
            let gn = g[j + 1];
            g[j] = c.finite(
                c.finite(co * gj, "givens_rhs", ix(j))? + c.finite(si * gn, "givens_rhs", ix(j))?,
                "givens_rhs",
                ix(j),
            )?;
            g[j + 1] = c.finite(
                c.finite(-si * gj, "givens_rhs", ix(j))?
                    + c.finite(co * gn, "givens_rhs", ix(j))?,
                "givens_rhs",
                ix(j),
            )?;
            c.progress.iterations += 1;
            k = j + 1;
            // Candidate accepted only after explicit recomputation below.
            if breakdown || g[j + 1].abs() <= tol {
                break;
            }
        }
        for j in (0..k).rev() {
            let mut colmax = 0.0_f64;
            for i in 0..=j {
                c.pay("pivot_scale", ix(j * ld + i), 1)?;
                colmax = colmax.max(h[j * ld + i].abs());
            }
            c.pay("pivot_guard", ix(j), 1)?;
            let diag = h[j * ld + j];
            if diag.abs() <= p.pivot_tolerance * colmax {
                return Err(c.failure(Num::Pivot, "pivot_guard", ix(j), Some(diag.to_bits())));
            }
            let mut z = g[j];
            for i in j + 1..k {
                c.pay("backsolve_term", ix(i), 1)?;
                let product = c.finite(h[i * ld + j] * y[i], "backsolve_product", ix(i))?;
                z = c.finite(z - product, "backsolve_subtract", ix(i))?;
            }
            c.pay("backsolve_divide", ix(j), 1)?;
            y[j] = c.finite(z / diag, "backsolve_divide", ix(j))?;
        }
        for j in 0..k {
            c.pay("solution_coefficient", ix(j), 1)?;
            axpy(c, x, &basis[j * n..(j + 1) * n], y[j], "solution_update")?;
        }
        beta = residual(c, job, a, b, x, w)?;
        if beta <= tol {
            return Ok(());
        }
        if breakdown {
            return Err(c.failure(
                Num::Breakdown,
                "explicit_residual",
                None,
                Some(beta.to_bits()),
            ));
        }
    }
    Err(c.failure(
        Num::NoConvergence,
        "iteration_limit",
        None,
        Some(beta.to_bits()),
    ))
}

#[allow(clippy::large_enum_variant)] // retain native error by value
pub(crate) enum GmresCheckedFailure<X> {
    Solve(GmresErrorV1),
    Check(X),
}
impl<X> From<GmresErrorV1> for GmresCheckedFailure<X> {
    fn from(error: GmresErrorV1) -> Self {
        Self::Solve(error)
    }
}

impl JobBudgetV1 {
    pub fn gmres_csc<'j>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        rhs: &PinnedF64V1<'_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(PinnedF64V1<'j>, GmresReceiptV1)> {
        match self.gmres_csc_checked(matrix, rhs, p, cancel, |_| {
            Ok::<_, std::convert::Infallible>(())
        }) {
            Ok((x, receipt, ())) => Ok((x, receipt)),
            Err(GmresCheckedFailure::Solve(e)) => Err(e),
            Err(GmresCheckedFailure::Check(never)) => match never {},
        }
    }
    pub(crate) fn gmres_csc_checked<'j, T, X>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        rhs: &PinnedF64V1<'_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        check: impl FnOnce(&[f64]) -> Result<T, X>,
    ) -> Result<(PinnedF64V1<'j>, GmresReceiptV1, T), GmresCheckedFailure<X>> {
        let mut s = self
            .ctx
            .admission(cancel)
            .map_err(|e| bad(Op::Matrix, IC::Ledger(e)))?;
        s.job(self.key)
            .map_err(|e| bad(Op::Matrix, IC::Ledger(e)))?;
        let ptr = self
            .bind_source(
                &mut s,
                matrix.ptr_pin.job,
                matrix.ptr_pin.key,
                &matrix.ptr_pin.owner.inner,
            )
            .map_err(|e| binding(Op::Matrix, e))?;
        let rows = self
            .bind_source(
                &mut s,
                matrix.row_pin.job,
                matrix.row_pin.key,
                &matrix.row_pin.owner.inner,
            )
            .map_err(|e| binding(Op::Matrix, e))?;
        let values = self
            .bind_source(
                &mut s,
                matrix.value_pin.job,
                matrix.value_pin.key,
                &matrix.value_pin.owner.inner,
            )
            .map_err(|e| binding(Op::Matrix, e))?;
        if !matrix_consistent(&s, matrix)
            || !std::ptr::eq(ptr, matrix.ptr)
            || !std::ptr::eq(rows, matrix.rows)
            || !std::ptr::eq(values, matrix.values)
        {
            s.health = H::InvariantUnavailable;
            return Err(bad(Op::Matrix, IC::Invariant).into());
        }
        let b = self
            .bind_source(&mut s, rhs.job, rhs.key, &rhs.owner.inner)
            .map_err(|e| binding(Op::Rhs, e))?;
        let d = matrix.descriptor;
        drop(s);
        let n = d.shape.rows;
        if n == 0 {
            return Err(input(Op::Matrix, IC::Shape, Some(1), Some(0)).into());
        }
        if d.shape.cols != n {
            return Err(input(
                Op::Matrix,
                IC::Shape,
                Some(u128::from(n)),
                Some(u128::from(d.shape.cols)),
            )
            .into());
        }
        if b.len() as u128 != u128::from(n) {
            return Err(input(Op::Rhs, IC::Length, Some(n as u128), Some(b.len() as u128)).into());
        }
        policy(n, p)?;
        let (lengths, requested, floor) = layout(n, p.restart, d.nnz)?;
        let mut draft = Draft {
            res: PhaseReservation::new(self, &TABLE),
            output: None,
            scratch: None,
            pending: None,
            actual: [None; 2],
            requested,
        };
        draft
            .res
            .admit_stage::<2, 1>([0, 1], lengths, floor, cancel)
            .map_err(|e| native(&draft, e.phase, e.role, e.error, None, None))?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresAfterReservation);
        let (_, cap) = allocate_shared(&draft.res, RoleOp::iterative(0), &mut draft.output, cancel)
            .map_err(|e| native(&draft, e.phase, Some(0), e.error, e.actual, None))?;
        draft.actual[0] = Some(cap);
        let (_, cap) =
            allocate_shared(&draft.res, RoleOp::iterative(1), &mut draft.scratch, cancel)
                .map_err(|e| native(&draft, e.phase, Some(1), e.error, e.actual, None))?;
        draft.actual[1] = Some(cap);
        let mut c = Meter {
            work: WorkPrepayV1::new(self, cancel),
            progress: GmresProgressV1::default(),
            actual_capacity_bytes: draft.actual.map(|v| v.expect("accepted role")),
        };
        c.work
            .barrier(floor)
            .map_err(|e| c.ledger(e, "initial_floor", None))?;
        let x = draft.output.as_mut().expect("accepted output").get_mut();
        let scratch = draft.scratch.as_mut().expect("accepted scratch").get_mut();
        zero_vec(&mut c, x, lengths[0] as usize)?;
        zero_vec(&mut c, scratch, lengths[1] as usize)?;
        run(&mut c, self, Matrix { ptr, rows, values }, b, x, scratch, p)?;
        // A domain may independently validate the private candidate. No
        // physical output owner exists until this check succeeds and the
        // regular final health/cancellation barrier and commit pass.
        let checked = check(x).map_err(GmresCheckedFailure::Check)?;
        let progress = c.progress;
        let receipt_before = c.work.receipt();
        let actual_capacity_bytes = c.actual_capacity_bytes;
        let work = c.work.seal().map_err(|error| ErrV::Ledger {
            error,
            operation: "seal",
            index: None,
            progress,
            actual_capacity_bytes,
            work: receipt_before,
        })?;
        let actual = draft.actual.map(|v| v.expect("accepted native role"));
        release_scratch_shared(
            &mut draft.res,
            RoleOp::iterative(1),
            &mut draft.scratch,
            draft.actual[1],
            cancel,
        )
        .map_err(|e| native(&draft, e.phase, Some(1), e.error, e.actual, Some(work)))?;
        prepare_shared(
            &draft.res,
            RoleOp::iterative(0),
            &mut draft.output,
            &mut draft.pending,
            draft.actual[0],
            cancel,
        )
        .map_err(|e| native(&draft, e.phase, Some(0), e.error, e.actual, Some(work)))?;
        let pending = Arc::get_mut(draft.pending.as_mut().expect("prepared output"))
            .expect("unique pending owner");
        let owner = pending.id;
        let distinct = u128::from(d.distinct_backing_bytes)
            + if [d.ptr_owner, d.row_owner, d.value_owner].contains(&rhs.owner_id()) {
                0
            } else {
                u128::from(rhs.capacity_bytes())
            };
        let receipt = GmresReceiptV1 {
            owner,
            n,
            nnz: d.nnz,
            restart: p.restart,
            progress,
            work,
            lengths,
            requested_bytes: requested,
            actual_capacity_bytes: actual,
            distinct_input_bytes: distinct,
        };
        #[cfg(test)]
        checkpoint(TestPoint::GmresBeforeCommit);
        let [key] = draft
            .res
            .commit_set([PendingCommitMember::from_unique(0, pending)], cancel)
            .map_err(|e| native(&draft, Phase::Commit, None, e, None, Some(work)))?;
        #[cfg(test)]
        checkpoint(TestPoint::GmresAfterCommit);
        Ok((
            PinnedF64V1 {
                job: self,
                key,
                owner: TrackedF64V1 {
                    inner: draft.pending.take().expect("committed output"),
                },
            },
            receipt,
            checked,
        ))
    }
}

// The arithmetic traversal has returned before a domain check runs.
// This bound covers the retained private output/scratch control frame;
// callback storage is accounted by the domain's own role proof.
pub(super) const GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2: usize = size_of::<Draft<'static>>()
    + size_of::<Meter<'static, 'static>>()
    + size_of::<GmresPolicyV1>()
    + size_of::<GmresErrorV1>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<[usize; 24]>();
pub const GMRES_METADATA_ROLES_V2: [usize; 3] = {
    let outer = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<CanonicalCscViewV1<'static>>()
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<GmresPolicyV1>()
        + size_of::<GmresErrorV1>()
        + size_of::<[usize; 32]>();
    let ingress = outer
        + size_of::<NativeCscDescriptorV1>()
        + 2 * size_of::<JobEntry>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<[u128; 12]>();
    let active = outer
        + size_of::<Draft<'static>>()
        + size_of::<Meter<'static, 'static>>()
        + size_of::<Matrix<'static>>()
        + size_of::<GmresErrorV1>()
        + size_of::<SpmvStrategy<'static>>()
        + size_of::<SpmvErrorV1>()
        // Native stage and prepaid transaction control roles; actual vectors
        // remain separately charged by capacity, never included as shells.
        + 2 * size_of::<ResolvedResourcePolicyV1>()
        + 2 * size_of::<JobEntry>()
        + 2 * size_of::<ReservationEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<RoleFailure>()
        + size_of::<StageFailure>()
        + 3 * size_of::<[Key; 2]>()
        + size_of::<OwnerInner<f64>>()
        + size_of::<NativeBuffer<f64>>()
        + 3 * size_of::<E>()
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 64]>();
    let commit = outer
        + size_of::<Draft<'static>>()
        + size_of::<PendingCommitMember<'static>>()
        + size_of::<CommitKeyRecord>()
        + size_of::<GmresReceiptV1>()
        + size_of::<RoleRecord>() * 2
        + size_of::<ResolvedResourcePolicyV1>()
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<[usize; 32]>();
    [ingress, active, commit]
};
const _: () = {
    let r = GMRES_METADATA_ROLES_V2;
    let mut i = 0;
    while i < 3 {
        assert!(r[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_physics_audit_refuses_before_gmres_commit() {
        use crate::physics::{NativeDcErrorV1, Physics};
        let cancel = AtomicBool::new(false);
        let limits = ResourceLimitsV1 {
            resident_bytes: 1_000_000,
            work_credits: 1_000_000,
            payload_bytes: 1_000_000,
            disk_bytes: 0,
            workers: 1,
        };
        let ctx = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(limits),
            LedgerSlotsV1 {
                jobs: 2,
                owners: 12,
                reservations: 8,
                pins: 12,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let j = ctx.open_job(limits, &cancel).unwrap();
        let model=Physics::parse("ruat-physics 2\ntime 1 ms 2 ms\nground G\nnode A\nvoltage Va A G 1 V\ncurrent Feed G A 1 A\nresistor R A G 1 ohm\n").unwrap();
        let p = GmresPolicyV1 {
            restart: 1,
            max_iterations: 4,
            relative_tolerance: 0.9,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-8,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let hooks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let h = Arc::clone(&hooks);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| match e {
                TestPoint::GmresBeforeCommit => {
                    h.fetch_or(1, Ordering::Relaxed);
                }
                TestPoint::GmresAfterCommit => {
                    h.fetch_or(2, Ordering::Relaxed);
                }
                TestPoint::GmresAfterRollback => {
                    h.fetch_or(4, Ordering::Relaxed);
                }
                _ => {}
            }))
        });
        let before = ctx.snapshot().unwrap();
        let error = model
            .solve_native_linear_dc_v1(&j, p, &cancel)
            .err()
            .unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(matches!(error, NativeDcErrorV1::Audit(_)));
        assert_eq!(hooks.load(Ordering::Relaxed), 4);
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.accepted_allocations, before.accepted_allocations + 6);
        assert_eq!(j.snapshot().unwrap().distinct_pins, 0);
    }
    #[test]
    fn native_group_cancel_spare_cap_paid_core_and_postcommit_pointer() {
        let cancel = Arc::new(AtomicBool::new(false));
        let limits = ResourceLimitsV1 {
            resident_bytes: 1_000_000,
            work_credits: 1_000_000,
            payload_bytes: 1_000_000,
            disk_bytes: 0,
            workers: 4,
        };
        let ctx = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(limits),
            LedgerSlotsV1 {
                jobs: 4,
                owners: 16,
                reservations: 8,
                pins: 16,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let job = ctx
            .open_job(
                ResourceLimitsV1 {
                    workers: 1,
                    ..limits
                },
                &cancel,
            )
            .unwrap();
        let (p, _) = job.import_u64(&[0, 2, 4], &cancel).unwrap();
        let (r, _) = job.import_u64(&[0, 1, 0, 1], &cancel).unwrap();
        let (v, _) = job.import_f64(&[4., 1., 1., 3.], &cancel).unwrap();
        let (b, _) = job.import_f64(&[1., 2.], &cancel).unwrap();
        let a = job
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &cancel)
            .unwrap();
        let policy = GmresPolicyV1 {
            restart: 2,
            max_iterations: 4,
            relative_tolerance: 1e-12,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-8,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let before = ctx.snapshot().unwrap();
        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| {
                if matches!(e, TestPoint::GmresAfterMaterialization { role: 1 }) {
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let err = job
            .gmres_csc(&a, &b, policy, &cancel)
            .err()
            .expect("native cancel");
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        cancel.store(false, Ordering::Release);
        assert!(
            matches!(err,ErrV::Native{phase:Phase::Actual,role:Some(1),actual_capacity_bytes:[Some(16),Some(184)],ledger,work:None,..} if ledger.code==C::Cancelled)
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.accepted_allocations, before.accepted_allocations + 2);
        assert_eq!(after.work_spent, before.work_spent);
        let before = ctx.snapshot().unwrap();
        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| {
                if matches!(
                    e,
                    TestPoint::GmresAfterAction {
                        operation: "arnoldi_dot",
                        ..
                    }
                ) {
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let err = job
            .gmres_csc(&a, &b, policy, &cancel)
            .err()
            .expect("paid Arnoldi cancel");
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        cancel.store(false, Ordering::Release);
        assert!(
            matches!(err,ErrV::Ledger{error,operation:"arnoldi_dot",..} if error.code==C::Cancelled),
            "{err:?}"
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert!(after.work_spent > before.work_spent);
        let c = Arc::clone(&cancel);
        let pointer = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let pp = Arc::clone(&pointer);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| match e {
                TestPoint::GmresAfterNative { role: 0, ptr, .. } => {
                    pp.store(ptr, Ordering::Release)
                }
                TestPoint::GmresAfterCommit => c.store(true, Ordering::Release),
                _ => {}
            }))
        });
        let (out, receipt) = job.gmres_csc(&a, &b, policy, &cancel).unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(cancel.load(Ordering::Acquire));
        cancel.store(false, Ordering::Release);
        assert_eq!(
            out.as_slice().as_ptr() as usize,
            pointer.load(Ordering::Acquire)
        );
        assert!(receipt.progress.explicit_residuals >= 2);
        drop(out);
        let tight = ctx
            .open_job(
                ResourceLimitsV1 {
                    resident_bytes: 312,
                    workers: 1,
                    ..limits
                },
                &cancel,
            )
            .unwrap();
        let p = tight.pin_u64(&p.share(), &cancel).unwrap();
        let r = tight.pin_u64(&r.share(), &cancel).unwrap();
        let v = tight.pin_f64(&v.share(), &cancel).unwrap();
        let b = tight.pin_f64(&b.share(), &cancel).unwrap();
        let a = tight
            .validate_csc(CscShapeV1 { rows: 2, cols: 2 }, &p, &r, &v, &cancel)
            .unwrap();
        let before = ctx.snapshot().unwrap();
        TEST_RESERVE_EXTRA.with(|x| x.set(1));
        let err = tight
            .gmres_csc(&a, &b, policy, &cancel)
            .err()
            .expect("true scratch spare cap");
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
        assert!(
            matches!(err,ErrV::Native{phase:Phase::Actual,role:Some(1),actual_capacity_bytes:[Some(24),Some(192)],ledger,work:None,..} if ledger.code==C::ResidentLimit&&ledger.layer==Some(L::Job)&&ledger.need==Some(320)&&ledger.cap==Some(312)),
            "{err:?}"
        );
        let after = ctx.snapshot().unwrap();
        assert_eq!(after.committed_bytes, before.committed_bytes);
        assert_eq!(after.pending_bytes, 0);
        assert_eq!(after.allocator_attempts, before.allocator_attempts + 2);
        assert_eq!(after.accepted_allocations, before.accepted_allocations + 1);
        assert_eq!(after.work_spent, before.work_spent);
    }
}

#[cfg(test)]
#[path = "gmres_resource_r.rs"]
mod resource_r;
