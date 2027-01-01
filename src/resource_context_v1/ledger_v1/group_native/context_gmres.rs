//! Restarted, twice-MGS GMRES for real finite canonical CSC. Explicit actual
//! residual is the only success test. One private output and one charged
//! scratch owner; no domain shortcut, fallback, or condition guarantee.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)] // pay before indexed numerical reads
use super::super::spmv_native::{SpmvStrategy, matrix_consistent, multiply_paid};
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::context_csc_defect::{BoundCsc, bind_csc};
use super::*;
#[path = "context_gmres_defect.rs"]
mod exact_defect;
pub use exact_defect::*;
pub(super) const GMRES_EXACT_DEFECT_EXTRA_BYTES_V1: usize = exact_defect::DEFECT_EXTRA_BYTES_V1;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresExactProjectionAlgorithmV1 {
    ExactOriginalSingletonV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GmresExactProjectionReceiptV1 {
    pub algorithm: GmresExactProjectionAlgorithmV1,
    pub sweeps: u64,
    pub proved_columns: u64,
    pub changed_columns: u64,
    pub authorized_delta: u128,
    pub actions_delta: u128,
    pub final_normalized_residual_bits: u64,
    pub rechecked: bool,
}
pub type NativeRlcProjectionAlgorithmV1 = GmresExactProjectionAlgorithmV1;
pub type NativeRlcProjectionReceiptV1 = GmresExactProjectionReceiptV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRlcPriorAlgorithmV1 {
    ExactOriginalPriorV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeRlcPriorReceiptV1 {
    pub algorithm: NativeRlcPriorAlgorithmV1,
    pub prior_owner_id: ResourceOwnerIdV1,
    pub original_exact: bool,
    pub reused: bool,
    pub normalized_residual_bits: Option<u64>,
    pub authorized_delta: u128,
    pub actions_delta: u128,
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
pub(super) fn policy(n: u64, p: GmresPolicyV1) -> A<()> {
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
const TABLE: [RoleSpec; 3] = [
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::U64, false),
];
struct Draft<'j> {
    res: PhaseReservation<'j, 3>,
    plan: Option<NativeBuffer<u64>>,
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
        if self.res.active & bit(2) != 0 {
            drop_shared(RoleOp::iterative(2), &mut self.plan, &mut None);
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

fn residual_tolerance(c: &mut Meter<'_, '_>, b: &[f64], p: GmresPolicyV1) -> A<f64> {
    let bn = norm(c, b, "rhs_norm")?;
    c.progress.rhs_norm_bits = Some(bn.to_bits());
    c.pay("tolerance", None, 1)?;
    let tol = p
        .absolute_tolerance
        .max(c.finite(p.relative_tolerance * bn, "tolerance", None)?);
    c.progress.tolerance_bits = Some(tol.to_bits());
    Ok(tol)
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
    let tol = residual_tolerance(c, b, p)?;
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

// Compare nonnegative exact dyadic ratio endpoints by cross products.
pub(super) fn compare_nonnegative_ratio(
    (an, ae, ad, ade): (u64, i32, u64, i32),
    (bn, be, bd, bde): (u64, i32, u64, i32),
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (an == 0, bn == 0) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    let lhs = u128::from(an) * u128::from(bd);
    let rhs = u128::from(bn) * u128::from(ad);
    let lh = 127 - lhs.leading_zeros();
    let rh = 127 - rhs.leading_zeros();
    let le = i64::from(ae) + i64::from(bde) + i64::from(lh);
    let re = i64::from(be) + i64::from(ade) + i64::from(rh);
    le.cmp(&re).then_with(|| {
        if lh < rh {
            (lhs << (rh - lh)).cmp(&rhs)
        } else {
            lhs.cmp(&(rhs << (lh - rh)))
        }
    })
}
// Exact represented multiplication equality, including subnormals.
// parts() uses mantissa * 2^(shift-1074). Strip powers of two, compare the
// odd significands and their exponents with no rounded-underflow loophole.
pub(super) fn exact_product_equal(a: f64, b: f64, c: f64) -> bool {
    if !a.is_finite() || !b.is_finite() || !c.is_finite() {
        return false;
    }
    if a == 0. || b == 0. {
        return c == 0.;
    }
    if c == 0. {
        return false;
    }
    let (sa, ma, ea) = crate::dyadic::parts(a);
    let (sb, mb, eb) = crate::dyadic::parts(b);
    let (sc, mc, ec) = crate::dyadic::parts(c);
    if (sa ^ sb) != sc {
        return false;
    }
    let product = u128::from(ma) * u128::from(mb);
    let tp = product.trailing_zeros();
    let tc = mc.trailing_zeros();
    (product >> tp) == u128::from(mc >> tc)
        && ea as i32 + eb as i32 - 2148 + tp as i32 == ec as i32 - 1074 + tc as i32
}
pub(super) fn finite_sum_with_roundoff(a: f64, b: f64) -> Option<(f64, f64)> {
    // FastTwoSum in magnitude order. Finite binary64 addition errors cannot
    // be nonzero smaller than minsub (gradual underflow).
    let (hi, lo) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
    let sum = hi + lo;
    if !sum.is_finite() {
        return None;
    }
    let rem = lo - (sum - hi);
    Some((sum, rem))
}
pub(super) fn exact_subtract(a: f64, b: f64) -> Option<f64> {
    let (sum, rem) = finite_sum_with_roundoff(a, -b)?;
    (rem == 0.).then_some(sum)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ExactProjection {
    sweeps: u64,
    proved_columns: u64,
    changed_columns: u64,
    authorized_delta: u128,
    actions_delta: u128,
}
#[derive(Clone, Copy)]
struct ExactPriorInput<'a> {
    owner: ResourceOwnerIdV1,
    values: &'a [f64],
}
#[derive(Clone, Copy)]
struct ExactOriginalInputs<'a> {
    matrix: Matrix<'a>,
    rhs: &'a [f64],
    prior: Option<ExactPriorInput<'a>>,
    distinct: u128,
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GmresPriorObservationPhaseV1 {
    Before,
    After,
}
#[cfg(test)]
pub(crate) struct GmresPriorObservationV1<'a> {
    pub phase: GmresPriorObservationPhaseV1,
    pub prior: &'a [f64],
    pub candidate: &'a [f64],
    pub scratch_prefix: &'a [f64],
}
#[cfg(test)]
type GmresPriorProbe = Option<Box<dyn for<'a> FnMut(GmresPriorObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_GMRES_PRIOR_PROBE:std::cell::RefCell<GmresPriorProbe>=const{std::cell::RefCell::new(None)};
}
#[cfg(test)]
fn observe_prior(
    phase: GmresPriorObservationPhaseV1,
    prior: &[f64],
    candidate: &[f64],
    prefix: &[f64],
) {
    TEST_GMRES_PRIOR_PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            f(GmresPriorObservationV1 {
                phase,
                prior,
                candidate,
                scratch_prefix: prefix,
            });
        }
    });
}
// Conservative exact real proof over represented original CSC words. The
// scratch prefix is borrowed from real private GMRES scratch; blocked rows
// cannot become a proof despite later cancellation of rounded terms.
fn exact_prior_original(
    c: &mut Meter<'_, '_>,
    a: Matrix<'_>,
    b: &[f64],
    prior: &[f64],
    prefix: &mut [f64],
) -> A<bool> {
    let n = prior.len();
    let need = n
        .checked_mul(2)
        .ok_or_else(|| c.failure(Num::Invariant, "exact_prior_layout", None, None))?;
    if prefix.len() != need || b.len() != n {
        return Err(c.failure(Num::Invariant, "exact_prior_layout", None, None));
    }
    let (blocked, remaining) = prefix.split_at_mut(n);
    for offset in (0..n).step_by(256) {
        let count = (n - offset).min(256);
        c.pay("prior_row_init", ix(offset), 2 * count as u64)?;
        blocked[offset..offset + count].fill(0.);
        remaining[offset..offset + count].copy_from_slice(&b[offset..offset + count]);
    }
    for col in 0..n {
        c.pay("prior_exact_column", ix(col), 1)?;
        let value = prior[col];
        for slot in a.ptr[col] as usize..a.ptr[col + 1] as usize {
            c.pay("prior_exact_slot", ix(slot), 8)?;
            let row = a.rows[slot] as usize;
            if blocked[row] != 0. {
                continue;
            }
            let coeff = a.values[slot];
            let product = coeff * value;
            if exact_product_equal(coeff, value, product)
                && let Some(rest) = exact_subtract(remaining[row], product)
            {
                remaining[row] = rest;
            } else {
                blocked[row] = 1.;
            }
        }
    }
    let mut exact = true;
    for row in 0..n {
        c.pay("prior_row_check", ix(row), 1)?;
        let flag = blocked[row];
        let value = remaining[row];
        exact &= flag == 0. && value == 0.;
    }
    Ok(exact)
}
#[allow(clippy::too_many_arguments)] // Borrowed original/normalized equation owners, one actual solver meter.
fn exact_prior_gate(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    original: Matrix<'_>,
    original_b: &[f64],
    prior: ExactPriorInput<'_>,
    normalized: Matrix<'_>,
    normal_b: &[f64],
    candidate: &mut [f64],
    scratch: &mut [f64],
    p: GmresPolicyV1,
) -> A<NativeRlcPriorReceiptV1> {
    let n = candidate.len();
    let prefix_len = n
        .checked_mul(2)
        .ok_or_else(|| c.failure(Num::Invariant, "exact_prior_layout", None, None))?;
    if prefix_len > scratch.len() || prior.values.len() != n {
        return Err(c.failure(Num::Invariant, "exact_prior_layout", None, None));
    }
    let workspace_elements = scratch.len() as u64;
    let before = c.work.receipt();
    #[cfg(test)]
    {
        checkpoint(TestPoint::GmresBeforeExactPrior {
            prior_owner_id: prior.owner,
            prior_ptr: prior.values.as_ptr() as usize,
            candidate_ptr: candidate.as_ptr() as usize,
            scratch_ptr: scratch.as_ptr() as usize,
            len: n as u64,
            scratch_prefix_elements: prefix_len as u64,
            workspace_elements,
            scratch_capacity_bytes: c.actual_capacity_bytes[1],
        });
        observe_prior(
            GmresPriorObservationPhaseV1::Before,
            prior.values,
            candidate,
            &scratch[..prefix_len],
        );
    }
    let _ = workspace_elements;
    let original_exact = exact_prior_original(
        c,
        original,
        original_b,
        prior.values,
        &mut scratch[..prefix_len],
    )?;
    let mut reused = false;
    let mut normalized_residual_bits = None;
    if original_exact {
        let tolerance = residual_tolerance(c, normal_b, p)?;
        let offset = (p.restart as usize + 1) * n;
        let beta = residual(
            c,
            job,
            normalized,
            normal_b,
            prior.values,
            &mut scratch[offset..offset + n],
        )?;
        normalized_residual_bits = Some(beta.to_bits());
        c.pay("prior_normalized_decision", None, 1)?;
        if beta <= tolerance {
            for offset in (0..n).step_by(256) {
                let count = (n - offset).min(256);
                c.pay("prior_copy", ix(offset), count as u64)?;
                candidate[offset..offset + count]
                    .copy_from_slice(&prior.values[offset..offset + count]);
            }
            reused = true;
        }
    }
    let after = c.work.receipt();
    #[cfg(test)]
    {
        checkpoint(TestPoint::GmresAfterExactPrior {
            prior_owner_id: prior.owner,
            prior_ptr: prior.values.as_ptr() as usize,
            candidate_ptr: candidate.as_ptr() as usize,
            scratch_ptr: scratch.as_ptr() as usize,
            len: n as u64,
            scratch_prefix_elements: prefix_len as u64,
            workspace_elements,
            scratch_capacity_bytes: c.actual_capacity_bytes[1],
            original_exact,
            reused,
            normalized_residual_bits,
        });
        observe_prior(
            GmresPriorObservationPhaseV1::After,
            prior.values,
            candidate,
            &scratch[..prefix_len],
        );
    }
    Ok(NativeRlcPriorReceiptV1 {
        algorithm: NativeRlcPriorAlgorithmV1::ExactOriginalPriorV1,
        prior_owner_id: prior.owner,
        original_exact,
        reused,
        normalized_residual_bits,
        authorized_delta: after.authorized - before.authorized,
        actions_delta: after.actions - before.actions,
    })
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GmresProjectionObservationPhaseV1 {
    Before,
    After,
}
#[cfg(test)]
pub(crate) struct GmresProjectionObservationV1<'a> {
    pub phase: GmresProjectionObservationPhaseV1,
    pub candidate: &'a [f64],
    pub scratch_prefix: &'a [f64],
}
#[cfg(test)]
type GmresProjectionProbe = Option<Box<dyn for<'a> FnMut(GmresProjectionObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_GMRES_PROJECTION_PROBE:std::cell::RefCell<GmresProjectionProbe>=const{std::cell::RefCell::new(None)};
}
#[cfg(test)]
fn observe_projection(phase: GmresProjectionObservationPhaseV1, x: &[f64], prefix: &[f64]) {
    TEST_GMRES_PROJECTION_PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            f(GmresProjectionObservationV1 {
                phase,
                candidate: x,
                scratch_prefix: prefix,
            });
        }
    });
}
// This exact operation is partial constraint propagation, NOT a general
// equation solver. Only a row's mathematically forced, exactly representable
// variable is written; a known column is never overwritten. Candidate values
// from ordinary GMRES do not count as proved values.
fn exact_singleton_projection(
    c: &mut Meter<'_, '_>,
    a: Matrix<'_>,
    b: &[f64],
    x: &mut [f64],
    scratch_prefix: &mut [f64],
    max_sweeps: u64,
) -> A<ExactProjection> {
    let before = c.work.receipt();
    let mut out = ExactProjection::default();
    exact_singleton_projection_into(c, a, b, x, scratch_prefix, max_sweeps, &mut out)?;
    let after = c.work.receipt();
    out.authorized_delta = after.authorized - before.authorized;
    out.actions_delta = after.actions - before.actions;
    Ok(out)
}
#[allow(clippy::too_many_arguments)] // One actual mutable scratch proof and progressive evidence.
fn exact_singleton_projection_into(
    c: &mut Meter<'_, '_>,
    a: Matrix<'_>,
    b: &[f64],
    x: &mut [f64],
    scratch_prefix: &mut [f64],
    max_sweeps: u64,
    out: &mut ExactProjection,
) -> A<()> {
    let n = x.len();
    let need = n
        .checked_mul(3)
        .ok_or_else(|| c.failure(Num::Invariant, "exact_projection_layout", None, None))?;
    if scratch_prefix.len() != need || b.len() != n || max_sweeps == 0 {
        return Err(c.failure(Num::Invariant, "exact_projection_layout", None, None));
    }
    let (known, rest) = scratch_prefix.split_at_mut(n);
    let (states, remaining) = rest.split_at_mut(n);
    for (k, chunk) in known.chunks_mut(256).enumerate() {
        c.pay("exact_known_init", ix(k * 256), chunk.len() as u64)?;
        chunk.fill(0.);
    }
    while out.sweeps < max_sweeps {
        for offset in (0..n).step_by(256) {
            let count = (n - offset).min(256);
            c.pay("exact_row_init", ix(offset), 2 * count as u64)?;
            states[offset..offset + count].fill(0.);
            remaining[offset..offset + count].copy_from_slice(&b[offset..offset + count]);
        }
        for col in 0..n {
            c.pay("exact_count_column", ix(col), 1)?;
            let is_known = known[col] == 1.;
            for slot in a.ptr[col] as usize..a.ptr[col + 1] as usize {
                c.pay("exact_count_slot", ix(slot), 8)?;
                let row = a.rows[slot] as usize;
                if states[row] == 3. {
                    continue;
                }
                if !is_known {
                    states[row] = (states[row] + 1_f64).min(2.);
                } else {
                    let coeff = a.values[slot];
                    let term = coeff * x[col];
                    if exact_product_equal(coeff, x[col], term)
                        && let Some(sum) = exact_subtract(remaining[row], term)
                    {
                        remaining[row] = sum;
                    } else {
                        states[row] = 3.;
                    }
                }
            }
        }
        let mut newly = 0_u64;
        for col in 0..n {
            c.pay("exact_propose_column", ix(col), 1)?;
            if known[col] == 1. {
                continue;
            }
            let mut proposal: Option<f64> = None;
            for slot in a.ptr[col] as usize..a.ptr[col + 1] as usize {
                c.pay("exact_propose_slot", ix(slot), 8)?;
                let row = a.rows[slot] as usize;
                if states[row] != 1. {
                    continue;
                }
                let coeff = a.values[slot];
                let q = remaining[row] / coeff;
                if !exact_product_equal(coeff, q, remaining[row]) {
                    continue;
                }
                if let Some(prior) = proposal {
                    if prior != q {
                        return Err(c.failure(
                            Num::Invariant,
                            "exact_proposal_conflict",
                            ix(col),
                            Some(q.to_bits()),
                        ));
                    }
                } else {
                    proposal = Some(q);
                }
            }
            if let Some(q) = proposal {
                c.pay("exact_prove_write", ix(col), 1)?;
                out.changed_columns += u64::from(x[col].to_bits() != q.to_bits());
                x[col] = q;
                known[col] = 1.;
                newly += 1;
                out.proved_columns += 1;
            }
        }
        c.pay("exact_sweep_finish", None, 1)?;
        out.sweeps += 1;
        if newly == 0 || out.proved_columns == n as u64 {
            break;
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)] // Borrowed actual original and normalized inputs plus one live meter.
fn polish_candidate(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    original: ExactOriginalInputs<'_>,
    normalized: Matrix<'_>,
    normal_b: &[f64],
    x: &mut [f64],
    scratch: &mut [f64],
    p: GmresPolicyV1,
) -> A<NativeRlcProjectionReceiptV1> {
    let n = x.len();
    let prefix_len = n
        .checked_mul(3)
        .ok_or_else(|| c.failure(Num::Invariant, "exact_projection_layout", None, None))?;
    if prefix_len > scratch.len() {
        return Err(c.failure(Num::Invariant, "exact_projection_layout", None, None));
    }
    let workspace_elements = scratch.len() as u64;
    #[cfg(test)]
    {
        checkpoint(TestPoint::GmresBeforeExactProjection {
            candidate_ptr: x.as_ptr() as usize,
            scratch_ptr: scratch.as_ptr() as usize,
            len: n as u64,
            scratch_prefix_elements: prefix_len as u64,
            workspace_elements,
            scratch_capacity_bytes: c.actual_capacity_bytes[1],
        });
        observe_projection(
            GmresProjectionObservationPhaseV1::Before,
            x,
            &scratch[..prefix_len],
        );
    }
    let _ = workspace_elements;
    let proof = exact_singleton_projection(
        c,
        original.matrix,
        original.rhs,
        x,
        &mut scratch[..prefix_len],
        (n as u64).min(p.max_iterations),
    )?;
    #[cfg(test)]
    {
        checkpoint(TestPoint::GmresAfterExactProjection {
            candidate_ptr: x.as_ptr() as usize,
            scratch_ptr: scratch.as_ptr() as usize,
            len: n as u64,
            scratch_prefix_elements: prefix_len as u64,
            workspace_elements,
            scratch_capacity_bytes: c.actual_capacity_bytes[1],
            sweeps: proof.sweeps,
            proved_columns: proof.proved_columns,
            changed_columns: proof.changed_columns,
        });
        observe_projection(
            GmresProjectionObservationPhaseV1::After,
            x,
            &scratch[..prefix_len],
        );
    }
    let rechecked = proof.changed_columns != 0;
    if rechecked {
        let offset = (p.restart as usize + 1) * n;
        let beta = residual(
            c,
            job,
            normalized,
            normal_b,
            x,
            &mut scratch[offset..offset + n],
        )?;
        let tolerance =
            f64::from_bits(c.progress.tolerance_bits.ok_or_else(|| {
                c.failure(Num::Invariant, "exact_candidate_residual", None, None)
            })?);
        if beta > tolerance {
            return Err(c.failure(
                Num::NoConvergence,
                "exact_candidate_residual",
                None,
                Some(beta.to_bits()),
            ));
        }
    }
    let final_normalized_residual_bits = c
        .progress
        .residual_norm_bits
        .ok_or_else(|| c.failure(Num::Invariant, "exact_candidate_residual", None, None))?;
    Ok(NativeRlcProjectionReceiptV1 {
        algorithm: NativeRlcProjectionAlgorithmV1::ExactOriginalSingletonV1,
        sweeps: proof.sweeps,
        proved_columns: proof.proved_columns,
        changed_columns: proof.changed_columns,
        authorized_delta: proof.authorized_delta,
        actions_delta: proof.actions_delta,
        final_normalized_residual_bits,
        rechecked,
    })
}

pub(super) struct EquationWitnessMut<'a> {
    pub centers: &'a mut [f64],
    pub lower: &'a mut [f64],
    pub upper: &'a mut [f64],
    pub scale: &'a mut [f64],
}
type EquationProbeCallback<'a, X> =
    &'a mut dyn for<'b> FnMut(
        NativeRlcEquationProbeKindV1,
        &'b [f64],
        EquationWitnessMut<'b>,
        &'b mut [f64],
    ) -> Result<NativeRlcEquationProbeReceiptV1, X>;
pub(super) struct RowSelectionMut<'a> {
    pub centers: &'a [f64],
    pub lower: &'a [f64],
    pub upper: &'a [f64],
    pub scale: &'a [f64],
    pub score: &'a mut [f64],
    pub target: &'a mut [f64],
    pub proposal: &'a mut [f64],
}
type RowSelectionCallback<'a, X> =
    &'a mut dyn for<'b> FnMut(
        u8,
        &'b [f64],
        RowSelectionMut<'b>,
    ) -> Result<NativeRlcRowSelectionReceiptV1, X>;
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GmresRowProjectionObservationPhaseV1 {
    BeforeSweep,
    Proposal,
    Decision,
    Completed,
}
#[cfg(test)]
pub(crate) struct GmresRowProjectionObservationV1<'a> {
    pub phase: GmresRowProjectionObservationPhaseV1,
    pub sweep: u8,
    pub candidate: &'a [f64],
    pub proposal: Option<&'a [f64]>,
    pub witness_before: Option<&'a NativeRlcEquationProbeReceiptV1>,
    pub selection: Option<&'a NativeRlcRowSelectionReceiptV1>,
    pub proposed: Option<&'a NativeRlcEquationProbeReceiptV1>,
    pub normalized_residual_bits: Option<u64>,
    pub adopted: Option<bool>,
    pub original_tolerance_bits: u64,
    pub final_receipt: Option<&'a NativeRlcRowProjectionReceiptV1>,
}
#[cfg(test)]
type RowProjectionObserver = Option<Box<dyn for<'a> FnMut(GmresRowProjectionObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_GMRES_ROW_PROJECTION_PROBE:std::cell::RefCell<RowProjectionObserver>=const{std::cell::RefCell::new(None)};}
#[cfg(test)]
fn observe_row_projection(v: GmresRowProjectionObservationV1<'_>) {
    TEST_GMRES_ROW_PROJECTION_PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            f(v);
        }
    });
}
#[allow(clippy::too_many_arguments)]
fn row_project<X>(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    a: Matrix<'_>,
    b: &[f64],
    x: &mut [f64],
    scratch: &mut [f64],
    working: usize,
    profile: &mut EquationProfile<'_, '_, X>,
    authored: &NativeRlcEquationCorrectionReceiptV1,
) -> Result<NativeRlcRowProjectionReceiptV1, GmresCheckedFailure<X>> {
    use NativeRlcRowProjectionStatusV1 as RS;
    let n = x.len();
    let (prefix, tail) = scratch.split_at_mut(working);
    let (rhs, delta) = tail.split_at_mut(n);
    if delta.len() != n || prefix.len() < 6 * n {
        return Err(c
            .failure(Num::Invariant, "row_projection_layout", None, None)
            .into());
    }
    // Only these two cumulative counters survive across callbacks.
    let [gmres_before_authorized, gmres_before_actions] = {
        let w = c.work.receipt();
        [w.authorized, w.actions]
    };
    let tolerance_bits = c
        .progress
        .tolerance_bits
        .ok_or_else(|| c.failure(Num::Invariant, "row_projection_tolerance", None, None))?;
    let tolerance = f64::from_bits(tolerance_bits);
    let initial = if authored.adopted {
        authored.proposed.as_ref().expect("adopted witness")
    } else {
        authored.retained.as_ref().unwrap_or(&authored.current)
    };
    let mut accepted_probe = None;
    let mut out = NativeRlcRowProjectionReceiptV1 {
        algorithm: NativeRlcRowProjectionAlgorithmV1::DeterministicCertifiedRowProposalV1,
        status: RS::AlreadyEquationAdmissible,
        max_sweeps: 4,
        sweeps: 0,
        accepted_sweeps: 0,
        proposal_probes: 0,
        normalized_rechecks: 0,
        selected_rows: 0,
        conflict_columns: 0,
        changed_columns: 0,
        adopted_columns: 0,
        unrepresentable_slots: 0,
        unchanged_slots: 0,
        peak_selection_capacity_bytes: 0,
        peak_probe_capacity_bytes: 0,
        auxiliary_prepaid: 0,
        selection_authorized: 0,
        selection_actions: 0,
        probe_authorized: 0,
        probe_actions: 0,
        gmres_authorized_delta: 0,
        gmres_actions_delta: 0,
        final_normalized_residual_bits: 0,
    };
    macro_rules! add {
        ($field:ident,$value:expr) => {
            out.$field = out
                .$field
                .checked_add($value)
                .ok_or_else(|| c.failure(Num::Invariant, "row_projection_receipt", None, None))?;
        };
    }
    for sweep in 1..=4_u8 {
        let current = accepted_probe.as_ref().unwrap_or(initial);
        if current.original_violations == 0 && current.local_violations == 0 {
            out.status = if sweep == 1 {
                RS::AlreadyEquationAdmissible
            } else {
                RS::EquationAdmissible
            };
            break;
        }
        #[cfg(test)]
        observe_row_projection(GmresRowProjectionObservationV1 {
            phase: GmresRowProjectionObservationPhaseV1::BeforeSweep,
            sweep,
            candidate: x,
            proposal: None,
            witness_before: Some(current),
            selection: None,
            proposed: None,
            normalized_residual_bits: None,
            adopted: None,
            original_tolerance_bits: tolerance_bits,
            final_receipt: None,
        });
        let selection = {
            let (centers, rest) = prefix.split_at_mut(n);
            let (lower, rest) = rest.split_at_mut(n);
            let (upper, rest) = rest.split_at_mut(n);
            let (scale, rest) = rest.split_at_mut(n);
            let (score, rest) = rest.split_at_mut(n);
            let (target, _) = rest.split_at_mut(n);
            (profile.select)(
                sweep,
                x,
                RowSelectionMut {
                    centers,
                    lower,
                    upper,
                    scale,
                    score,
                    target,
                    proposal: delta,
                },
            )
            .map_err(GmresCheckedFailure::Check)?
        };
        out.sweeps = sweep;
        add!(selected_rows, selection.selected_rows);
        add!(conflict_columns, selection.conflict_columns);
        add!(changed_columns, selection.changed_columns);
        add!(unrepresentable_slots, selection.unrepresentable_slots);
        add!(unchanged_slots, selection.unchanged_slots);
        add!(auxiliary_prepaid, selection.work.prepaid);
        add!(selection_authorized, selection.work.authorized);
        add!(selection_actions, selection.work.actions);
        out.peak_selection_capacity_bytes = out.peak_selection_capacity_bytes.max(
            selection
                .actual_capacity_bytes
                .into_iter()
                .map(u128::from)
                .sum::<u128>(),
        );
        #[cfg(test)]
        observe_row_projection(GmresRowProjectionObservationV1 {
            phase: GmresRowProjectionObservationPhaseV1::Proposal,
            sweep,
            candidate: x,
            proposal: Some(delta),
            witness_before: Some(current),
            selection: Some(&selection),
            proposed: None,
            normalized_residual_bits: None,
            adopted: None,
            original_tolerance_bits: tolerance_bits,
            final_receipt: None,
        });
        let mut proposed = None;
        let mut normalized_residual_bits = None;
        let mut adopted = false;
        if selection.changed_columns == 0 {
            out.status = RS::NoRepresentableChange;
        } else {
            let probe = probe_candidate(
                profile,
                NativeRlcEquationProbeKindV1::RowProposal(sweep),
                delta,
                prefix,
                rhs,
            )
            .map_err(GmresCheckedFailure::Check)?;
            out.proposal_probes += 1;
            add!(auxiliary_prepaid, probe.work.prepaid);
            add!(probe_authorized, probe.work.authorized);
            add!(probe_actions, probe.work.actions);
            out.peak_probe_capacity_bytes = out.peak_probe_capacity_bytes.max(
                probe
                    .actual_capacity_bytes
                    .into_iter()
                    .map(u128::from)
                    .sum::<u128>(),
            );
            if f64::from_bits(probe.merit_upper_bits) >= f64::from_bits(current.merit_lower_bits) {
                out.status = RS::NotAdoptedNoProvenImprovement;
            } else {
                let previous_residual = c.progress.residual_norm_bits;
                let beta = residual(c, job, a, b, delta, rhs)?;
                normalized_residual_bits = Some(beta.to_bits());
                out.normalized_rechecks += 1;
                if beta > tolerance {
                    c.progress.residual_norm_bits = previous_residual;
                    out.status = RS::NotAdoptedNormalizedResidual;
                } else {
                    for j in 0..n {
                        c.pay("row_projection_adopt", ix(j), 1)?;
                        x[j] = delta[j];
                    }
                    add!(adopted_columns, selection.changed_columns);
                    out.accepted_sweeps += 1;
                    adopted = true;
                    out.status = if probe.original_violations == 0 && probe.local_violations == 0 {
                        RS::EquationAdmissible
                    } else {
                        RS::SweepLimit
                    };
                }
            }
            proposed = Some(probe);
        }
        #[cfg(test)]
        observe_row_projection(GmresRowProjectionObservationV1 {
            phase: GmresRowProjectionObservationPhaseV1::Decision,
            sweep,
            candidate: x,
            proposal: Some(delta),
            witness_before: Some(current),
            selection: Some(&selection),
            proposed: proposed.as_ref(),
            normalized_residual_bits,
            adopted: Some(adopted),
            original_tolerance_bits: tolerance_bits,
            final_receipt: None,
        });
        #[cfg(not(test))]
        let _ = normalized_residual_bits;
        if !adopted || out.status == RS::EquationAdmissible {
            break;
        }
        accepted_probe = proposed;
    }
    let after = c.work.receipt();
    out.gmres_authorized_delta = after.authorized - gmres_before_authorized;
    out.gmres_actions_delta = after.actions - gmres_before_actions;
    out.final_normalized_residual_bits = c
        .progress
        .residual_norm_bits
        .ok_or_else(|| c.failure(Num::Invariant, "row_projection_final_residual", None, None))?;
    #[cfg(test)]
    observe_row_projection(GmresRowProjectionObservationV1 {
        phase: GmresRowProjectionObservationPhaseV1::Completed,
        sweep: out.sweeps,
        candidate: x,
        proposal: None,
        witness_before: None,
        selection: None,
        proposed: None,
        normalized_residual_bits: None,
        adopted: None,
        original_tolerance_bits: tolerance_bits,
        final_receipt: Some(&out),
    });
    Ok(out)
}

struct EquationProfile<'a, 'j, X> {
    scale: &'a PinnedF64V1<'j>,
    layout: &'a NativeRlcEquationProbeLayoutV1,
    probe: EquationProbeCallback<'a, X>,
    select: RowSelectionCallback<'a, X>,
}
fn probe_candidate<X>(
    profile: &mut EquationProfile<'_, '_, X>,
    kind: NativeRlcEquationProbeKindV1,
    x: &[f64],
    prefix: &mut [f64],
    rhs: &mut [f64],
) -> Result<NativeRlcEquationProbeReceiptV1, X> {
    let n = x.len();
    let (centers, rest) = prefix.split_at_mut(n);
    let (lower, rest) = rest.split_at_mut(n);
    let (upper, rest) = rest.split_at_mut(n);
    let (scale, _) = rest.split_at_mut(n);
    (profile.probe)(
        kind,
        x,
        EquationWitnessMut {
            centers,
            lower,
            upper,
            scale,
        },
        rhs,
    )
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GmresEquationCorrectionObservationPhaseV1 {
    BeforeCorrection,
    AfterCorrection,
    Proposal,
    Decision,
}
#[cfg(test)]
pub(crate) struct GmresEquationCorrectionObservationV1<'a> {
    pub phase: GmresEquationCorrectionObservationPhaseV1,
    pub candidate: &'a [f64],
    pub correction_rhs: Option<&'a [f64]>,
    pub correction_or_proposal: Option<&'a [f64]>,
    pub scale: &'a [f64],
    pub original_progress: &'a GmresProgressV1,
    pub receipt: Option<&'a NativeRlcEquationCorrectionReceiptV1>,
}
#[cfg(test)]
type EquationCorrectionObserver =
    Option<Box<dyn for<'a> FnMut(GmresEquationCorrectionObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {pub(crate) static TEST_GMRES_EQUATION_CORRECTION_PROBE:std::cell::RefCell<EquationCorrectionObserver>=const{std::cell::RefCell::new(None)};}
#[cfg(test)]
fn observe_equation(v: GmresEquationCorrectionObservationV1<'_>) {
    TEST_GMRES_EQUATION_CORRECTION_PROBE.with(|p| {
        if let Some(f) = p.borrow_mut().as_mut() {
            f(v);
        }
    });
}
#[allow(clippy::too_many_arguments)]
fn equation_correct<X>(
    c: &mut Meter<'_, '_>,
    job: &JobBudgetV1,
    a: Matrix<'_>,
    b: &[f64],
    x: &mut [f64],
    scratch: &mut [f64],
    base: usize,
    working: usize,
    p: GmresPolicyV1,
    profile: &mut EquationProfile<'_, '_, X>,
    scale_words: &[f64],
) -> Result<NativeRlcEquationCorrectionReceiptV1, GmresCheckedFailure<X>> {
    let n = x.len();
    let workspace = scratch.len();
    let (prefix, tail) = scratch.split_at_mut(working);
    let (rhs, delta) = tail.split_at_mut(n);
    if delta.len() != n || prefix.len() < 6 * n || base > working {
        return Err(c
            .failure(Num::Invariant, "equation_correction_layout", None, None)
            .into());
    }
    let before = c.work.receipt();
    let original = c.progress;
    let current = probe_candidate(
        profile,
        NativeRlcEquationProbeKindV1::Current,
        x,
        prefix,
        rhs,
    )
    .map_err(GmresCheckedFailure::Check)?;
    let mut status = NativeRlcEquationCorrectionStatusV1::AlreadyEquationAdmissible;
    let mut correction_progress = None;
    let mut changed_columns = 0_u64;
    let mut adopted = false;
    let mut proposed_normalized_residual_bits = None;
    let mut proposed = None;
    let mut ran = false;
    if current.original_violations != 0 || current.local_violations != 0 {
        if c.progress.iterations >= p.max_iterations {
            status = NativeRlcEquationCorrectionStatusV1::NoRemainingIterations;
        } else if current.rhs_status != NativeRlcCorrectionRhsStatusV1::Available {
            status = NativeRlcEquationCorrectionStatusV1::UnavailableCorrectionRhs;
        } else {
            #[cfg(test)]
            {
                checkpoint(TestPoint::GmresBeforeEquationCorrection {
                    candidate_ptr: x.as_ptr() as usize,
                    rhs_ptr: rhs.as_ptr() as usize,
                    delta_ptr: delta.as_ptr() as usize,
                    scale_ptr: scale_words.as_ptr() as usize,
                    scale_owner_id: profile.scale.owner_id(),
                    len: n as u64,
                    base_workspace_elements: base as u64,
                    working_workspace_elements: working as u64,
                    workspace_elements: workspace as u64,
                    scratch_capacity_bytes: c.actual_capacity_bytes[1],
                });
                observe_equation(GmresEquationCorrectionObservationV1 {
                    phase: GmresEquationCorrectionObservationPhaseV1::BeforeCorrection,
                    candidate: x,
                    correction_rhs: Some(rhs),
                    correction_or_proposal: None,
                    scale: scale_words,
                    original_progress: &original,
                    receipt: None,
                });
            }
            zero(c, delta, "equation_delta_zero")?;
            run(
                c,
                job,
                a,
                rhs,
                delta,
                &mut prefix[..base],
                GmresPolicyV1 {
                    absolute_tolerance: 0.,
                    ..p
                },
            )?;
            ran = true;
            correction_progress = Some(c.progress);
            #[cfg(test)]
            {
                checkpoint(TestPoint::GmresAfterEquationCorrection {
                    candidate_ptr: x.as_ptr() as usize,
                    rhs_ptr: rhs.as_ptr() as usize,
                    delta_ptr: delta.as_ptr() as usize,
                    scale_ptr: scale_words.as_ptr() as usize,
                    scale_owner_id: profile.scale.owner_id(),
                    len: n as u64,
                    correction_rhs_norm_bits: c.progress.rhs_norm_bits,
                    correction_tolerance_bits: c.progress.tolerance_bits,
                    correction_residual_norm_bits: c.progress.residual_norm_bits,
                });
                observe_equation(GmresEquationCorrectionObservationV1 {
                    phase: GmresEquationCorrectionObservationPhaseV1::AfterCorrection,
                    candidate: x,
                    correction_rhs: Some(rhs),
                    correction_or_proposal: Some(delta),
                    scale: scale_words,
                    original_progress: &original,
                    receipt: None,
                });
            }
            c.progress.rhs_norm_bits = original.rhs_norm_bits;
            c.progress.tolerance_bits = original.tolerance_bits;
            c.progress.residual_norm_bits = original.residual_norm_bits;
            for i in 0..n {
                c.pay("equation_propose", ix(i), 1)?;
                delta[i] = c.finite(x[i] + delta[i], "equation_propose", ix(i))?;
                changed_columns += u64::from(delta[i].to_bits() != x[i].to_bits());
            }
            #[cfg(test)]
            {
                checkpoint(TestPoint::GmresEquationProposal {
                    candidate_ptr: x.as_ptr() as usize,
                    proposal_ptr: delta.as_ptr() as usize,
                    len: n as u64,
                    changed_columns,
                });
                observe_equation(GmresEquationCorrectionObservationV1 {
                    phase: GmresEquationCorrectionObservationPhaseV1::Proposal,
                    candidate: x,
                    correction_rhs: Some(rhs),
                    correction_or_proposal: Some(delta),
                    scale: scale_words,
                    original_progress: &original,
                    receipt: None,
                });
            }
            if changed_columns == 0 {
                status = NativeRlcEquationCorrectionStatusV1::NoRepresentableChange;
            } else {
                let proposal = probe_candidate(
                    profile,
                    NativeRlcEquationProbeKindV1::Proposed,
                    delta,
                    prefix,
                    rhs,
                )
                .map_err(GmresCheckedFailure::Check)?;
                proposed = Some(proposal);
                if f64::from_bits(proposal.merit_upper_bits)
                    >= f64::from_bits(current.merit_lower_bits)
                {
                    status = NativeRlcEquationCorrectionStatusV1::NotAdoptedNoProvenImprovement;
                } else {
                    let beta = residual(c, job, a, b, delta, rhs)?;
                    proposed_normalized_residual_bits = Some(beta.to_bits());
                    let tolerance = f64::from_bits(original.tolerance_bits.ok_or_else(|| {
                        c.failure(Num::Invariant, "equation_original_tolerance", None, None)
                    })?);
                    if beta > tolerance {
                        c.progress.residual_norm_bits = original.residual_norm_bits;
                        status = NativeRlcEquationCorrectionStatusV1::NotAdoptedNormalizedResidual;
                    } else {
                        for i in 0..n {
                            c.pay("equation_adopt", ix(i), 1)?;
                            x[i] = delta[i];
                        }
                        status = NativeRlcEquationCorrectionStatusV1::Adopted;
                        adopted = true;
                    }
                }
            }
        }
    }
    let retained = if ran && !adopted {
        Some(
            probe_candidate(
                profile,
                NativeRlcEquationProbeKindV1::Retained,
                x,
                prefix,
                rhs,
            )
            .map_err(GmresCheckedFailure::Check)?,
        )
    } else {
        None
    };
    let after = c.work.receipt();
    let cp = correction_progress;
    let result = NativeRlcEquationCorrectionReceiptV1 {
        algorithm: NativeRlcEquationRefinementAlgorithmV1::AuthoredResidualCorrectionV1,
        status,
        scale_owner_id: profile.scale.owner_id(),
        base_workspace_elements: base as u64,
        working_workspace_elements: working as u64,
        workspace_elements: workspace as u64,
        probe_layout: *profile.layout,
        current,
        proposed,
        retained,
        correction_rhs_norm_bits: cp.and_then(|v| v.rhs_norm_bits),
        correction_tolerance_bits: cp.and_then(|v| v.tolerance_bits),
        correction_residual_norm_bits: cp.and_then(|v| v.residual_norm_bits),
        correction_iterations: cp.map_or(0, |v| v.iterations - original.iterations),
        correction_cycles: cp.map_or(0, |v| v.cycles - original.cycles),
        correction_matvecs: cp.map_or(0, |v| v.matvecs - original.matvecs),
        correction_explicit_residuals: cp
            .map_or(0, |v| v.explicit_residuals - original.explicit_residuals),
        changed_columns,
        adopted,
        proposed_normalized_residual_bits,
        final_normalized_residual_bits: c
            .progress
            .residual_norm_bits
            .ok_or_else(|| c.failure(Num::Invariant, "equation_final_residual", None, None))?,
        authorized_delta: after.authorized - before.authorized,
        actions_delta: after.actions - before.actions,
    };
    #[cfg(test)]
    {
        checkpoint(TestPoint::GmresEquationDecision {
            candidate_ptr: x.as_ptr() as usize,
            proposal_ptr: delta.as_ptr() as usize,
            len: n as u64,
            status,
            adopted,
        });
        observe_equation(GmresEquationCorrectionObservationV1 {
            phase: GmresEquationCorrectionObservationPhaseV1::Decision,
            candidate: x,
            correction_rhs: None,
            correction_or_proposal: if ran { Some(delta) } else { None },
            scale: scale_words,
            original_progress: &original,
            receipt: Some(&result),
        });
    }
    #[cfg(not(test))]
    let _ = (scale_words, ran);
    Ok(result)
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmresTrialCheckBoundaryV1 {
    Before,
    After,
}
#[derive(Debug, PartialEq, Eq)]
pub struct GmresPrivatePrefixV1 {
    pub n: u64,
    pub nnz: u64,
    pub restart: u64,
    pub progress: GmresProgressV1,
    pub work: WorkPrepayReceiptV1,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [u64; 2],
    pub distinct_input_bytes: u128,
    pub projection: Option<NativeRlcProjectionReceiptV1>,
    pub defect_refinement: Option<GmresExactDefectReceiptV1>,
    pub prior: Option<NativeRlcPriorReceiptV1>,
    pub refinement: Option<NativeRlcEquationCorrectionReceiptV1>,
    pub row_projection: Option<NativeRlcRowProjectionReceiptV1>,
}
// Legacy calls never create a defect receipt or defect failure. The
// internal prefix carries unit in that monomorphization; conversion to
// the public exact prefix occurs only after private solver rollback.
pub(super) struct TrialPrefix<E> {
    pub n: u64,
    pub nnz: u64,
    pub restart: u64,
    pub progress: GmresProgressV1,
    pub work: WorkPrepayReceiptV1,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [u64; 2],
    pub distinct_input_bytes: u128,
    pub projection: Option<NativeRlcProjectionReceiptV1>,
    pub defect_refinement: E,
    pub prior: Option<NativeRlcPriorReceiptV1>,
    pub refinement: Option<NativeRlcEquationCorrectionReceiptV1>,
    pub row_projection: Option<NativeRlcRowProjectionReceiptV1>,
}
impl<E> TrialPrefix<E> {
    fn map_evidence<F>(self, f: impl FnOnce(E) -> F) -> TrialPrefix<F> {
        TrialPrefix {
            n: self.n,
            nnz: self.nnz,
            restart: self.restart,
            progress: self.progress,
            work: self.work,
            lengths: self.lengths,
            requested_bytes: self.requested_bytes,
            actual_capacity_bytes: self.actual_capacity_bytes,
            distinct_input_bytes: self.distinct_input_bytes,
            projection: self.projection,
            defect_refinement: f(self.defect_refinement),
            prior: self.prior,
            refinement: self.refinement,
            row_projection: self.row_projection,
        }
    }
}
impl TrialPrefix<()> {
    pub(super) fn into_public(self) -> GmresPrivatePrefixV1 {
        GmresPrivatePrefixV1 {
            n: self.n,
            nnz: self.nnz,
            restart: self.restart,
            progress: self.progress,
            work: self.work,
            lengths: self.lengths,
            requested_bytes: self.requested_bytes,
            actual_capacity_bytes: self.actual_capacity_bytes,
            distinct_input_bytes: self.distinct_input_bytes,
            projection: self.projection,
            defect_refinement: None,
            prior: self.prior,
            refinement: self.refinement,
            row_projection: self.row_projection,
        }
    }
}
trait DefectCarrier {
    type Receipt: Copy;
    type Failure;
    type Layout: Copy;
    const SELECTED: bool;
    const PROJECTED: bool = false;
    type Projection: Copy;
    fn projection_absent() -> Self::Projection;
    fn projection_completed(receipt: GmresExactProjectionReceiptV1) -> Self::Projection;
    fn projection_public(p: Self::Projection) -> Option<GmresExactProjectionReceiptV1>;
    fn absent_layout() -> Self::Layout;
    fn selected_layout(layout: DefectLayout) -> Self::Layout;
    fn layout(layout: &Self::Layout) -> Option<&DefectLayout>;
    fn absent() -> Self::Receipt;
    fn completed(receipt: GmresExactDefectReceiptV1) -> Self::Receipt;
    fn failure(error: GmresExactDefectErrorV1) -> Self::Failure;
    fn evidence(receipt: &Self::Receipt) -> Option<&GmresExactDefectReceiptV1>;
}
struct Legacy;
struct Selected;
struct SelectedProjected;
impl DefectCarrier for Legacy {
    type Projection = ();
    fn projection_absent() {}
    fn projection_completed(_: GmresExactProjectionReceiptV1) {
        unreachable!("nonprojected defect proof")
    }
    fn projection_public(_: ()) -> Option<GmresExactProjectionReceiptV1> {
        None
    }
    type Receipt = ();
    type Failure = std::convert::Infallible;
    type Layout = ();
    const SELECTED: bool = false;
    fn absent_layout() {}
    fn selected_layout(_: DefectLayout) {
        unreachable!("legacy cannot select a defect layout")
    }
    fn layout(_: &()) -> Option<&DefectLayout> {
        None
    }
    fn absent() {}
    fn completed(_: GmresExactDefectReceiptV1) {
        unreachable!("legacy cannot execute defect policy")
    }
    fn failure(_: GmresExactDefectErrorV1) -> Self::Failure {
        unreachable!("legacy cannot execute defect policy")
    }
    fn evidence(_: &()) -> Option<&GmresExactDefectReceiptV1> {
        None
    }
}
impl DefectCarrier for Selected {
    type Projection = ();
    fn projection_absent() {}
    fn projection_completed(_: GmresExactProjectionReceiptV1) {
        unreachable!("nonprojected defect proof")
    }
    fn projection_public(_: ()) -> Option<GmresExactProjectionReceiptV1> {
        None
    }
    type Receipt = Option<GmresExactDefectReceiptV1>;
    type Failure = GmresExactDefectErrorV1;
    type Layout = Option<DefectLayout>;
    const SELECTED: bool = true;
    fn absent_layout() -> Self::Layout {
        None
    }
    fn selected_layout(layout: DefectLayout) -> Self::Layout {
        Some(layout)
    }
    fn layout(layout: &Self::Layout) -> Option<&DefectLayout> {
        layout.as_ref()
    }
    fn absent() -> Self::Receipt {
        None
    }
    fn completed(receipt: GmresExactDefectReceiptV1) -> Self::Receipt {
        Some(receipt)
    }
    fn failure(error: GmresExactDefectErrorV1) -> Self::Failure {
        error
    }
    fn evidence(receipt: &Self::Receipt) -> Option<&GmresExactDefectReceiptV1> {
        receipt.as_ref()
    }
}
impl DefectCarrier for SelectedProjected {
    type Projection = Option<GmresExactProjectionReceiptV1>;
    const PROJECTED: bool = true;
    fn projection_absent() -> Self::Projection {
        None
    }
    fn projection_completed(receipt: GmresExactProjectionReceiptV1) -> Self::Projection {
        Some(receipt)
    }
    fn projection_public(p: Self::Projection) -> Option<GmresExactProjectionReceiptV1> {
        p
    }
    type Receipt = Option<GmresExactDefectReceiptV1>;
    type Failure = GmresExactDefectErrorV1;
    type Layout = Option<DefectLayout>;
    const SELECTED: bool = true;
    fn absent_layout() -> Self::Layout {
        None
    }
    fn selected_layout(layout: DefectLayout) -> Self::Layout {
        Some(layout)
    }
    fn layout(layout: &Self::Layout) -> Option<&DefectLayout> {
        layout.as_ref()
    }
    fn absent() -> Self::Receipt {
        None
    }
    fn completed(receipt: GmresExactDefectReceiptV1) -> Self::Receipt {
        Some(receipt)
    }
    fn failure(error: GmresExactDefectErrorV1) -> Self::Failure {
        error
    }
    fn evidence(receipt: &Self::Receipt) -> Option<&GmresExactDefectReceiptV1> {
        receipt.as_ref()
    }
}
#[allow(clippy::large_enum_variant)] // No allocated rejection envelope or duplicate numeric owner.
pub(super) enum GmresTrialFailure<
    X,
    R,
    T,
    D,
    Ev = Option<GmresExactDefectReceiptV1>,
    F = GmresExactDefectErrorV1,
> {
    Failed(GmresCheckedFailure<X>),
    DefectFailed(F),
    CheckRejected {
        reason: R,
        audited: T,
        prefix: TrialPrefix<Ev>,
    },
    TrialCheckLedger {
        when: GmresTrialCheckBoundaryV1,
        error: E,
        audited: T,
        prefix: TrialPrefix<Ev>,
        decision: Option<Result<D, R>>,
    },
}
type GmresGenericTrialResult<'j, R, D> = Result<
    (
        PinnedF64V1<'j>,
        GmresReceiptV1,
        Option<GmresExactProjectionReceiptV1>,
        Option<GmresExactDefectReceiptV1>,
        D,
    ),
    GmresTrialFailure<std::convert::Infallible, R, (), D>,
>;
// The optional original profile uses the shared full return, then moves its
// selected fields into the narrow generic wrapper result. Account either
// returned envelope at its real boundary, not both as concurrent copies.
pub(super) const fn gmres_generic_trial_return_role_v1<R, D>() -> usize {
    let full = size_of::<
        Result<
            (
                PinnedF64V1<'static>,
                GmresReceiptV1,
                Option<GmresExactProjectionReceiptV1>,
                Option<GmresExactDefectReceiptV1>,
                Option<NativeRlcPriorReceiptV1>,
                Option<NativeRlcEquationCorrectionReceiptV1>,
                Option<NativeRlcRowProjectionReceiptV1>,
                (),
                Option<D>,
            ),
            GmresTrialFailure<std::convert::Infallible, R, (), D>,
        >,
    >();
    let narrow = size_of::<GmresGenericTrialResult<'static, R, D>>();
    size_of::<&JobBudgetV1>()
        + size_of::<&CanonicalCscViewV1>()
        + size_of::<&PinnedF64V1>()
        + size_of::<Option<(&CanonicalCscViewV1, &PinnedF64V1)>>()
        + size_of::<GmresPolicyV1>()
        + size_of::<bool>()
        + size_of::<&AtomicBool>()
        + trial_max_role(full, narrow)
}
impl<X, R, T, D, Ev, F> From<GmresCheckedFailure<X>> for GmresTrialFailure<X, R, T, D, Ev, F> {
    fn from(e: GmresCheckedFailure<X>) -> Self {
        Self::Failed(e)
    }
}
impl<X, R, T, D, Ev, F> From<GmresErrorV1> for GmresTrialFailure<X, R, T, D, Ev, F> {
    fn from(e: GmresErrorV1) -> Self {
        Self::Failed(GmresCheckedFailure::Solve(e))
    }
}
impl<X, T, D> GmresTrialFailure<X, std::convert::Infallible, T, D, (), std::convert::Infallible> {
    fn into_checked(self) -> GmresCheckedFailure<X> {
        match self {
            Self::Failed(e) => e,
            Self::DefectFailed(never) => match never {},
            Self::CheckRejected { reason, .. } => match reason {},
            Self::TrialCheckLedger {
                when,
                error,
                prefix,
                ..
            } => GmresCheckedFailure::Solve(ErrV::Ledger {
                error,
                operation: match when {
                    GmresTrialCheckBoundaryV1::Before => "trial_check_before",
                    GmresTrialCheckBoundaryV1::After => "trial_check_after",
                },
                index: None,
                progress: prefix.progress,
                actual_capacity_bytes: prefix.actual_capacity_bytes,
                work: prefix.work,
            }),
        }
    }
}

impl<X, R, T, D> GmresTrialFailure<X, R, T, D, (), std::convert::Infallible> {
    fn into_selected(self) -> GmresTrialFailure<X, R, T, D> {
        match self {
            Self::Failed(e) => GmresTrialFailure::Failed(e),
            Self::DefectFailed(never) => match never {},
            Self::CheckRejected {
                reason,
                audited,
                prefix,
            } => GmresTrialFailure::CheckRejected {
                reason,
                audited,
                prefix: prefix.map_evidence(|()| None),
            },
            Self::TrialCheckLedger {
                when,
                error,
                audited,
                prefix,
                decision,
            } => GmresTrialFailure::TrialCheckLedger {
                when,
                error,
                audited,
                prefix: prefix.map_evidence(|()| None),
                decision,
            },
        }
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
        let (x, receipt, _, _, _, _, _, checked, _) = self
            .gmres_csc_checked_policy(
                matrix,
                rhs,
                None,
                None,
                Legacy,
                p,
                cancel,
                check,
                None::<fn(&[f64], &T) -> Result<(), std::convert::Infallible>>,
            )
            .map_err(GmresTrialFailure::into_checked)?;
        Ok((x, receipt, checked))
    }
    #[allow(clippy::too_many_arguments)] // Explicit original equation owners, no second validator.
    #[allow(clippy::type_complexity)] // Explicit projection and prior receipts from the one private solver.
    pub(crate) fn gmres_csc_checked_exact_original<'j, T, X>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        rhs: &PinnedF64V1<'_>,
        original: &CanonicalCscViewV1<'_>,
        original_rhs: &PinnedF64V1<'_>,
        prior: Option<&PinnedF64V1<'_>>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        check: impl FnOnce(&[f64]) -> Result<T, X>,
    ) -> Result<
        (
            PinnedF64V1<'j>,
            GmresReceiptV1,
            NativeRlcProjectionReceiptV1,
            Option<NativeRlcPriorReceiptV1>,
            T,
        ),
        GmresCheckedFailure<X>,
    > {
        let (x, receipt, projection, _, prior_receipt, _, _, checked, _) = self
            .gmres_csc_checked_policy(
                matrix,
                rhs,
                Some((original, original_rhs, prior)),
                None,
                Legacy,
                p,
                cancel,
                check,
                None::<fn(&[f64], &T) -> Result<(), std::convert::Infallible>>,
            )
            .map_err(GmresTrialFailure::into_checked)?;
        Ok((
            x,
            receipt,
            projection.expect("explicit exact original candidate policy"),
            prior_receipt,
            checked,
        ))
    }
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    pub(super) fn gmres_csc_checked_equation<
        'j,
        T,
        X,
        D,
        R,
        Choose: FnOnce(&[f64], &T) -> Result<D, R>,
    >(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        rhs: &PinnedF64V1<'_>,
        original: &CanonicalCscViewV1<'_>,
        original_rhs: &PinnedF64V1<'_>,
        prior: Option<&PinnedF64V1<'_>>,
        scale: &PinnedF64V1<'_>,
        probe_layout: &NativeRlcEquationProbeLayoutV1,
        probe: EquationProbeCallback<'_, X>,
        select: RowSelectionCallback<'_, X>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        check: impl FnOnce(&[f64]) -> Result<T, X>,
        decide: Choose,
    ) -> Result<
        (
            PinnedF64V1<'j>,
            GmresReceiptV1,
            NativeRlcProjectionReceiptV1,
            Option<NativeRlcPriorReceiptV1>,
            NativeRlcEquationCorrectionReceiptV1,
            NativeRlcRowProjectionReceiptV1,
            T,
            D,
        ),
        GmresTrialFailure<X, R, T, D, (), std::convert::Infallible>,
    > {
        let (x, r, projection, _, prior, equation, row_projection, checked, decision) = self
            .gmres_csc_checked_policy(
                matrix,
                rhs,
                Some((original, original_rhs, prior)),
                Some(EquationProfile {
                    scale,
                    layout: probe_layout,
                    probe,
                    select,
                }),
                Legacy,
                p,
                cancel,
                check,
                Some(decide),
            )?;
        Ok((
            x,
            r,
            projection.expect("explicit projection"),
            prior,
            equation.expect("explicit equation correction"),
            row_projection.expect("explicit row projection"),
            checked,
            decision.expect("explicit trial decision"),
        ))
    }
    /// One generic private correction trial, with an explicitly selected
    /// original-coordinate proof and no prior or authored equation profile. Existing real pre/post decision barriers and
    /// terminal solver prefix are preserved.
    // Keep the authenticated matrix/RHS, explicit profile, policy and cancellation
    // arguments separate; bundling them here would obscure the shared trial boundary.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gmres_csc_checked_trial<'j, R, D>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        rhs: &PinnedF64V1<'_>,
        original: Option<(&CanonicalCscViewV1<'_>, &PinnedF64V1<'_>)>,
        defect: bool,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        decide: impl FnOnce(&[f64], &()) -> Result<D, R>,
    ) -> GmresGenericTrialResult<'j, R, D> {
        let (x, receipt, projection, defect_refinement, decision) = if defect {
            let (x, r, projection, defect_refinement, _, _, _, (), decision) = self
                .gmres_csc_checked_policy(
                    matrix,
                    rhs,
                    original.map(|(a, b)| (a, b, None)),
                    None,
                    Selected,
                    p,
                    cancel,
                    |_| Ok::<_, std::convert::Infallible>(()),
                    Some(decide),
                )?;
            (x, r, projection, defect_refinement, decision)
        } else {
            let (x, r, projection, (), _, _, _, (), decision) = self
                .gmres_csc_checked_policy(
                    matrix,
                    rhs,
                    original.map(|(a, b)| (a, b, None)),
                    None,
                    Legacy,
                    p,
                    cancel,
                    |_| Ok::<_, std::convert::Infallible>(()),
                    Some(decide),
                )
                .map_err(GmresTrialFailure::into_selected)?;
            (x, r, projection, None, decision)
        };
        Ok((
            x,
            receipt,
            projection,
            defect_refinement,
            decision.expect("explicit generic trial decision"),
        ))
    }
    /// The explicitly selected combined proof on the same private checked trial.
    pub(super) fn gmres_csc_checked_projected_trial<'j, R, D>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        rhs: &PinnedF64V1<'_>,
        original: Option<(&CanonicalCscViewV1<'_>, &PinnedF64V1<'_>)>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        decide: impl FnOnce(&[f64], &()) -> Result<D, R>,
    ) -> GmresGenericTrialResult<'j, R, D> {
        let (x, r, projection, defect_refinement, _, _, _, (), decision) = self
            .gmres_csc_checked_policy(
                matrix,
                rhs,
                original.map(|(a, b)| (a, b, None)),
                None,
                SelectedProjected,
                p,
                cancel,
                |_| Ok::<_, std::convert::Infallible>(()),
                Some(decide),
            )?;
        Ok((
            x,
            r,
            projection,
            defect_refinement,
            decision.expect("explicit projected trial decision"),
        ))
    }
    #[allow(clippy::type_complexity, clippy::too_many_arguments)] // One checked solver, optional original-equation profile.
    fn gmres_csc_checked_policy<
        'j,
        T,
        X,
        D,
        R,
        Choose: FnOnce(&[f64], &T) -> Result<D, R>,
        P: DefectCarrier,
    >(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        rhs: &PinnedF64V1<'_>,
        original: Option<(
            &CanonicalCscViewV1<'_>,
            &PinnedF64V1<'_>,
            Option<&PinnedF64V1<'_>>,
        )>,
        mut equation: Option<EquationProfile<'_, '_, X>>,
        _profile: P,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
        check: impl FnOnce(&[f64]) -> Result<T, X>,
        decide: Option<Choose>,
    ) -> Result<
        (
            PinnedF64V1<'j>,
            GmresReceiptV1,
            Option<NativeRlcProjectionReceiptV1>,
            P::Receipt,
            Option<NativeRlcPriorReceiptV1>,
            Option<NativeRlcEquationCorrectionReceiptV1>,
            Option<NativeRlcRowProjectionReceiptV1>,
            T,
            Option<D>,
        ),
        GmresTrialFailure<X, R, T, D, P::Receipt, P::Failure>,
    > {
        const {
            assert!(size_of::<Option<Choose>>() <= GMRES_TRIAL_DECIDER_BYTES_V1);
        }
        let defect = P::SELECTED;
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
        let mut scale_words = None;
        let mut defect_bound = None::<BoundCsc<'_>>;
        let mut defect_rhs_owner = None;
        let original = if let Some((o, ob, prior)) = original {
            let (optr, orows, oval) = if defect {
                let bound = bind_csc(self, &mut s, o).map_err(|cause| match cause {
                    NativeCscDefectCauseV1::Input {
                        code: NativeCscDefectInputCodeV1::ForeignContext,
                        ..
                    } => bad(Op::Matrix, IC::ForeignContext),
                    NativeCscDefectCauseV1::Input {
                        code: NativeCscDefectInputCodeV1::WrongJob,
                        ..
                    } => bad(Op::Matrix, IC::WrongJob),
                    NativeCscDefectCauseV1::Ledger { error, .. } => {
                        bad(Op::Matrix, IC::Ledger(error))
                    }
                    _ => bad(Op::Matrix, IC::Invariant),
                })?;
                let words = (bound.ptr(), bound.rows(), bound.values());
                defect_bound = Some(bound);
                defect_rhs_owner = Some(ob.owner_id());
                words
            } else {
                let optr = self
                    .bind_source(&mut s, o.ptr_pin.job, o.ptr_pin.key, &o.ptr_pin.owner.inner)
                    .map_err(|e| binding(Op::Matrix, e))?;
                let orows = self
                    .bind_source(&mut s, o.row_pin.job, o.row_pin.key, &o.row_pin.owner.inner)
                    .map_err(|e| binding(Op::Matrix, e))?;
                let oval = self
                    .bind_source(
                        &mut s,
                        o.value_pin.job,
                        o.value_pin.key,
                        &o.value_pin.owner.inner,
                    )
                    .map_err(|e| binding(Op::Matrix, e))?;
                (optr, orows, oval)
            };
            let ob_words = self
                .bind_source(&mut s, ob.job, ob.key, &ob.owner.inner)
                .map_err(|e| binding(Op::Rhs, e))?;
            if (!defect
                && (!matrix_consistent(&s, o)
                    || !std::ptr::eq(optr, o.ptr)
                    || !std::ptr::eq(orows, o.rows)
                    || !std::ptr::eq(oval, o.values)))
                || !std::ptr::eq(optr, ptr)
                || !std::ptr::eq(orows, rows)
                || o.descriptor.shape != d.shape
                || o.descriptor.nnz != d.nnz
                || o.descriptor.ptr_owner != d.ptr_owner
                || o.descriptor.row_owner != d.row_owner
            {
                s.health = H::InvariantUnavailable;
                return Err(bad(Op::Matrix, IC::Invariant).into());
            }
            if ob_words.len() as u128 != u128::from(d.shape.rows) {
                return Err(input(
                    Op::Rhs,
                    IC::Length,
                    Some(d.shape.rows as u128),
                    Some(ob_words.len() as u128),
                )
                .into());
            }
            let prior_input = if let Some(prior) = prior {
                let values = self
                    .bind_source(&mut s, prior.job, prior.key, &prior.owner.inner)
                    .map_err(|e| binding(Op::Rhs, e))?;
                if values.len() as u128 != u128::from(d.shape.rows) {
                    return Err(input(
                        Op::Rhs,
                        IC::Length,
                        Some(d.shape.rows as u128),
                        Some(values.len() as u128),
                    )
                    .into());
                }
                Some(ExactPriorInput {
                    owner: prior.owner_id(),
                    values,
                })
            } else {
                None
            };
            // Fixed six-role metadata dedup, plus actual previous-state
            // owner if this is a BE Step. Shared pointer/row roles once.
            let roles = [
                (d.ptr_owner, d.ptr_capacity_bytes),
                (d.row_owner, d.row_capacity_bytes),
                (d.value_owner, d.value_capacity_bytes),
                (rhs.owner_id(), rhs.capacity_bytes()),
                (o.descriptor.value_owner, o.descriptor.value_capacity_bytes),
                (ob.owner_id(), ob.capacity_bytes()),
            ];
            let mut distinct = 0_u128;
            for (i, (id, cap)) in roles.iter().enumerate() {
                if !roles[..i].iter().any(|(prior, _)| prior == id) {
                    distinct += u128::from(*cap);
                }
            }
            if let Some(prior) = prior
                && !roles.iter().any(|(id, _)| *id == prior.owner_id())
            {
                distinct += u128::from(prior.capacity_bytes());
            }
            if let Some(profile) = equation.as_ref() {
                let scale = profile.scale;
                let words = self
                    .bind_source(&mut s, scale.job, scale.key, &scale.owner.inner)
                    .map_err(|e| binding(Op::Matrix, e))?;
                if words.len() as u128 != u128::from(d.shape.rows) {
                    return Err(input(
                        Op::Matrix,
                        IC::Length,
                        Some(u128::from(d.shape.rows)),
                        Some(words.len() as u128),
                    )
                    .into());
                }
                if !roles.iter().any(|(id, _)| *id == scale.owner_id())
                    && !prior.is_some_and(|v| v.owner_id() == scale.owner_id())
                {
                    distinct += u128::from(scale.capacity_bytes());
                }
                scale_words = Some(words);
            }
            Some(ExactOriginalInputs {
                matrix: Matrix {
                    ptr: optr,
                    rows: orows,
                    values: oval,
                },
                rhs: ob_words,
                prior: prior_input,
                distinct,
            })
        } else {
            None
        };
        drop(s);
        if defect
            && (original.is_none()
                || equation.is_some()
                || original.is_some_and(|o| o.prior.is_some()))
        {
            return Err(bad(Op::Workspace, IC::Invariant).into());
        }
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
        let (mut lengths, mut requested, mut floor) = layout(n, p.restart, d.nnz)?;
        let base = lengths[1];
        let mut working = base;
        if equation.is_some() {
            let w = u128::from(base).max(6 * u128::from(n));
            let all = w + 2 * u128::from(n);
            let bytes = all * 8;
            let cap = (isize::MAX as u128)
                .min(usize::MAX as u128)
                .min(u64::MAX as u128);
            if bytes > cap {
                return Err(
                    input(Op::Workspace, IC::Representation, Some(bytes), Some(cap)).into(),
                );
            }
            working = w as u64;
            lengths[1] = all as u64;
            requested[1] = bytes;
            floor += all - u128::from(base);
        }
        let defect_layout = if defect {
            let nwide = u128::from(n);
            let plan_length = 2 * nwide + 1 + 2 * u128::from(d.nnz);
            let plan_bytes = 8 * plan_length;
            let all = u128::from(base) + 2 * nwide;
            let bytes = 8 * all;
            let cap = (isize::MAX as u128)
                .min(usize::MAX as u128)
                .min(u64::MAX as u128);
            for need in [plan_bytes, bytes] {
                if need > cap {
                    return Err(
                        input(Op::Workspace, IC::Representation, Some(need), Some(cap)).into(),
                    );
                }
            }
            let total = plan_bytes + bytes + requested[0];
            if total > u64::MAX as u128 {
                return Err(input(
                    Op::Workspace,
                    IC::Representation,
                    Some(total),
                    Some(u64::MAX as u128),
                )
                .into());
            }
            lengths[1] = all as u64;
            requested[1] = bytes;
            floor += 2 * nwide;
            P::selected_layout(DefectLayout {
                n,
                nnz: d.nnz,
                restart: p.restart,
                lengths,
                requested,
                distinct: original.expect("authenticated selected original").distinct,
                plan_length: plan_length as u64,
                plan_requested: plan_bytes,
            })
        } else {
            P::absent_layout()
        };
        let mut draft = Draft {
            res: PhaseReservation::new(self, &TABLE),
            plan: None,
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
        let prior_receipt = if let Some(original) = original
            && let Some(prior) = original.prior
        {
            Some(exact_prior_gate(
                &mut c,
                self,
                original.matrix,
                original.rhs,
                prior,
                Matrix { ptr, rows, values },
                b,
                x,
                scratch,
                p,
            )?)
        } else {
            None
        };
        if !prior_receipt.is_some_and(|r| r.reused) {
            // Exact proof declined or actual normalized check did not meet
            // the unchanged tolerance: output is still its initial +0 words.
            run(
                &mut c,
                self,
                Matrix { ptr, rows, values },
                b,
                x,
                &mut scratch[..base as usize],
                p,
            )
            .map_err(|e| {
                if let Some(l) = P::layout(&defect_layout) {
                    GmresTrialFailure::DefectFailed(P::failure(l.initial_error(e)))
                } else {
                    GmresTrialFailure::from(e)
                }
            })?;
        }
        let (defect_refinement, defect_projection) = if let Some(l) = P::layout(&defect_layout) {
            let (receipt, projected) = execute_defect_profile::<P>(
                &mut c,
                self,
                cancel,
                &mut draft.res,
                &mut draft.plan,
                defect_bound
                    .as_ref()
                    .expect("authenticated selected matrix"),
                original.as_ref().expect("authenticated original"),
                defect_rhs_owner.expect("actual original RHS owner"),
                Matrix { ptr, rows, values },
                b,
                x,
                scratch,
                base as usize,
                l,
                p,
            )
            .map_err(|e| GmresTrialFailure::DefectFailed(P::failure(e)))?;
            (P::completed(receipt), projected)
        } else {
            (P::absent(), P::projection_absent())
        };
        let refinement = if let Some(profile) = equation.as_mut() {
            Some(equation_correct(
                &mut c,
                self,
                Matrix { ptr, rows, values },
                b,
                x,
                scratch,
                base as usize,
                working as usize,
                p,
                profile,
                scale_words.expect("actual equation scale binding"),
            )?)
        } else {
            None
        };
        let row_projection =
            if let (Some(profile), Some(authored)) = (equation.as_mut(), refinement.as_ref()) {
                Some(row_project(
                    &mut c,
                    self,
                    Matrix { ptr, rows, values },
                    b,
                    x,
                    scratch,
                    working as usize,
                    profile,
                    authored,
                )?)
            } else {
                None
            };
        let (projection, distinct) = if defect {
            (
                P::projection_public(defect_projection),
                P::layout(&defect_layout).map(|l| l.distinct),
            )
        } else if let Some(original) = original {
            let distinct = original.distinct;
            (
                Some(polish_candidate(
                    &mut c,
                    self,
                    original,
                    Matrix { ptr, rows, values },
                    b,
                    x,
                    scratch,
                    p,
                )?),
                Some(distinct),
            )
        } else {
            (None, None)
        };
        // A domain may independently validate the private candidate. No
        // physical output owner exists until this check succeeds and the
        // regular final health/cancellation barrier and commit pass.
        let distinct = distinct.unwrap_or_else(|| {
            u128::from(d.distinct_backing_bytes)
                + if [d.ptr_owner, d.row_owner, d.value_owner].contains(&rhs.owner_id()) {
                    0
                } else {
                    u128::from(rhs.capacity_bytes())
                }
        });
        let checked = check(x).map_err(GmresCheckedFailure::Check)?;
        // Actual audit already succeeded. Only an explicit internal trial
        // uses these two genuine no-debit health/cancellation boundaries.
        // Construct a private accrued prefix only on a terminal outcome,
        // never while the domain audit or its allocations are active.
        macro_rules! prefix {
            () => {
                TrialPrefix {
                    n,
                    nnz: d.nnz,
                    restart: p.restart,
                    progress: c.progress,
                    work: c.work.receipt(),
                    lengths,
                    requested_bytes: requested,
                    actual_capacity_bytes: c.actual_capacity_bytes,
                    distinct_input_bytes: distinct,
                    projection,
                    defect_refinement,
                    prior: prior_receipt,
                    refinement,
                    row_projection,
                }
            };
        }
        let decision = if let Some(decide) = decide {
            if let Err(error) = c.work.barrier(0) {
                return Err(GmresTrialFailure::TrialCheckLedger {
                    when: GmresTrialCheckBoundaryV1::Before,
                    error,
                    audited: checked,
                    prefix: prefix!(),
                    decision: None,
                });
            }
            let result = decide(x, &checked);
            if let Err(error) = c.work.barrier(0) {
                return Err(GmresTrialFailure::TrialCheckLedger {
                    when: GmresTrialCheckBoundaryV1::After,
                    error,
                    audited: checked,
                    prefix: prefix!(),
                    decision: Some(result),
                });
            }
            match result {
                Ok(payload) => Some(payload),
                Err(reason) => {
                    return Err(GmresTrialFailure::CheckRejected {
                        reason,
                        audited: checked,
                        prefix: prefix!(),
                    });
                }
            }
        } else {
            None
        };
        let late = |stage, e| match (P::layout(&defect_layout), P::evidence(&defect_refinement)) {
            (Some(l), Some(r)) => GmresTrialFailure::DefectFailed(P::failure(l.late_error(
                stage,
                e,
                *r,
                if P::PROJECTED {
                    projection.as_ref()
                } else {
                    None
                },
            ))),
            _ => GmresTrialFailure::from(e),
        };
        let progress = c.progress;
        let receipt_before = c.work.receipt();
        let actual_capacity_bytes = c.actual_capacity_bytes;
        let work = c.work.seal().map_err(|error| {
            late(
                GmresExactDefectStageV1::Seal,
                ErrV::Ledger {
                    error,
                    operation: "seal",
                    index: None,
                    progress,
                    actual_capacity_bytes,
                    work: receipt_before,
                },
            )
        })?;
        let actual = draft.actual.map(|v| v.expect("accepted native role"));
        release_scratch_shared(
            &mut draft.res,
            RoleOp::iterative(1),
            &mut draft.scratch,
            draft.actual[1],
            cancel,
        )
        .map_err(|e| {
            late(
                GmresExactDefectStageV1::Finalize,
                native(&draft, e.phase, Some(1), e.error, e.actual, Some(work)),
            )
        })?;
        prepare_shared(
            &draft.res,
            RoleOp::iterative(0),
            &mut draft.output,
            &mut draft.pending,
            draft.actual[0],
            cancel,
        )
        .map_err(|e| {
            late(
                GmresExactDefectStageV1::Finalize,
                native(&draft, e.phase, Some(0), e.error, e.actual, Some(work)),
            )
        })?;
        let pending = Arc::get_mut(draft.pending.as_mut().expect("prepared output"))
            .expect("unique pending owner");
        let owner = pending.id;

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
            .map_err(|e| {
                late(
                    GmresExactDefectStageV1::Finalize,
                    native(&draft, Phase::Commit, None, e, None, Some(work)),
                )
            })?;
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
            projection,
            defect_refinement,
            prior_receipt,
            refinement,
            row_projection,
            checked,
            decision,
        ))
    }
}

// The arithmetic traversal has returned before a domain check runs.
// This bound covers the retained private output/scratch control frame;
// callback storage is accounted by the domain's own role proof.
pub(super) const GMRES_TRIAL_DECIDER_BYTES_V1: usize = 128;
pub(super) const GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2: usize = size_of::<Draft<'static>>()
    + size_of::<Meter<'static, 'static>>()
    + size_of::<GmresPolicyV1>()
    + size_of::<GmresErrorV1>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<Option<NativeRlcProjectionReceiptV1>>()
    + size_of::<Option<NativeRlcPriorReceiptV1>>()
    + size_of::<Option<u128>>()
    + size_of::<[usize; 24]>();
// Legacy carrier has unit evidence; no inactive selected receipt is
// retained while entering its DC/RLC audit. The selected callback really
// does retain plan result and final layout until seal and owner commit.
pub(super) const GMRES_DEFECT_FINAL_LAYOUT_BYTES_V1: usize = size_of::<Option<DefectLayout>>()
    + size_of::<&Option<DefectLayout>>()
    + size_of::<&Option<GmresExactDefectReceiptV1>>()
    + size_of::<&Option<GmresExactProjectionReceiptV1>>();
// The captured receipts stay borrowed, and late_error receives actual
// copied layout/defect receipt and stage; its shared error is moved from
// the terminal Meter/wrapper rather than retained twice. Its nested
// proof-partial construction is sequential with the completed error.
pub(super) const GMRES_DEFECT_LATE_ERROR_BYTES_V1: usize = size_of::<DefectLayout>()
    + size_of::<GmresExactDefectReceiptV1>()
    + size_of::<GmresExactDefectStageV1>()
    + size_of::<Option<&GmresExactProjectionReceiptV1>>()
    + trial_max_role(
        size_of::<GmresExactDefectFailureCauseV1>()
            + size_of::<GmresExactDefectPartialV1>()
            + size_of::<Option<GmresProjectedProofPartialV1>>(),
        size_of::<GmresExactDefectErrorV1>(),
    );
pub(super) const GMRES_DEFECT_CALLBACK_RETAINED_ROLE_BYTES_V1: usize =
    GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2
        + size_of::<Option<DefectLayout>>()
        + size_of::<Option<GmresExactDefectReceiptV1>>();
// During the selected profile the actual private draft, meter, descriptor,
// policy and prior receipt slot remain. No completed defect receipt or
// full GmresError exists beside exact row/GMRES arithmetic.
pub(super) const GMRES_DEFECT_EXECUTION_RETAINED_BYTES_V1: usize = size_of::<Draft<'static>>()
    + size_of::<Meter<'static, 'static>>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<GmresPolicyV1>()
    + size_of::<Option<NativeRlcPriorReceiptV1>>()
    + size_of::<[usize; 16]>();
// The terminal trial outcome is formed after a health barrier has returned
// (no ledger admission frame live), but BEFORE the actual GMRES Draft
// rolls back. Projection/prior/refinement/row receipts are now carried
// in the single moved error envelope, not separately retained controls.
const fn trial_max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const GMRES_TRIAL_TERMINAL_BASE_V1: usize = size_of::<Draft<'static>>()
    + size_of::<GmresPolicyV1>()
    + size_of::<GmresErrorV1>()
    + size_of::<NativeCscDescriptorV1>()
    + size_of::<[usize; 24]>();
pub(super) const GMRES_TRIAL_TERMINAL_RETAINED_BYTES_V1: usize =
    GMRES_TRIAL_TERMINAL_BASE_V1 + size_of::<Meter<'static, 'static>>();
// Draft::drop first drops raw buffers outside the ledger lock, then
// release_roles validates both real reservations before mutation. Its
// record-inspection and job/scalar passes are sequential, not additive.
const GMRES_RAW_DROP_BYTES_V1: usize = size_of::<RoleOp>()
    + size_of::<NativeBuffer<f64>>()
    + size_of::<Option<Arc<OwnerInner<f64>>>>()
    + 2 * size_of::<&mut usize>();
const GMRES_RELEASE_ROLES_BYTES_V1: usize =
    size_of::<std::sync::MutexGuard<'static, LedgerState>>()
        + size_of::<[Option<(Key, Key)>; 3]>()
        + trial_max_role(
            size_of::<RoleRecord>()
                + size_of::<ReservationEntry>()
                + size_of::<RoleSpec>()
                + size_of::<&OwnerEntry>()
                + size_of::<&PinEntry>()
                + size_of::<[usize; 8]>(),
            trial_max_role(
                size_of::<JobEntry>()
                    + size_of::<&mut JobEntry>()
                    + size_of::<[u64; 6]>()
                    + size_of::<[usize; 4]>(),
                size_of::<E>(),
            ),
        );
pub(super) const GMRES_TRIAL_TERMINAL_DROP_BYTES_V1: usize =
    // The Meter local is declared after Draft and ends before its Drop.
    GMRES_TRIAL_TERMINAL_BASE_V1
        + trial_max_role(GMRES_RAW_DROP_BYTES_V1, GMRES_RELEASE_ROLES_BYTES_V1);
// Accepted trial finalization retains the audited result and completed
// equation receipts at the domain caller. Meter is live through seal;
// after seal, the same scalar result fields are bounded by GmresReceipt.
pub(super) const GMRES_TRIAL_ACCEPT_SEAL_BYTES_V1: usize = GMRES_TRIAL_TERMINAL_BASE_V1
    + size_of::<Meter<'static, 'static>>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>();
// Before receipt assembly retain only the actual scalar components.
const GMRES_TRIAL_ACCEPT_PRERECEIPT_BYTES_V1: usize = GMRES_TRIAL_TERMINAL_BASE_V1
    + size_of::<GmresProgressV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + 3 * size_of::<[u64; 2]>()
    + size_of::<[u128; 2]>()
    + size_of::<u128>();
const GMRES_TRIAL_ACCEPT_RELEASE_BYTES_V1: usize = GMRES_TRIAL_ACCEPT_PRERECEIPT_BYTES_V1
    + trial_max_role(GMRES_RAW_DROP_BYTES_V1, GMRES_RELEASE_ROLES_BYTES_V1)
    + size_of::<RoleFailure>();
const GMRES_TRIAL_ACCEPT_PREPARE_BYTES_V1: usize = GMRES_TRIAL_ACCEPT_PRERECEIPT_BYTES_V1
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ReservationEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<NativeBuffer<f64>>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<RoleFailure>()
    + size_of::<[usize; 16]>();
// Once assembled the receipt includes those moved scalar components;
// retain the separate work copy actually used by commit error mapping.
const GMRES_TRIAL_ACCEPT_COMMIT_BYTES_V1: usize = GMRES_TRIAL_TERMINAL_BASE_V1
    + size_of::<GmresReceiptV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<PendingCommitMember<'static>>()
    + size_of::<CommitKeyRecord>()
    + size_of::<RoleRecord>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ReservationEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<[usize; 16]>()
    + size_of::<E>();
pub(super) const GMRES_TRIAL_ACCEPT_FINAL_BYTES_V1: usize = trial_max_role(
    GMRES_TRIAL_ACCEPT_RELEASE_BYTES_V1,
    trial_max_role(
        GMRES_TRIAL_ACCEPT_PREPARE_BYTES_V1,
        GMRES_TRIAL_ACCEPT_COMMIT_BYTES_V1,
    ),
);
// The correction callback retains the common layout once and at most two
// completed compact receipts while a third probe is active. Correction
// arithmetic and the provider allocation are sequential, not additive.
pub(super) const GMRES_EQUATION_RETAINED_BYTES_V1: usize =
    size_of::<NativeRlcEquationProbeLayoutV1>()
        + size_of::<NativeRlcEquationProbeReceiptV1>()
        + size_of::<Option<NativeRlcEquationProbeReceiptV1>>()
        + size_of::<GmresProgressV1>()
        + size_of::<EquationProfile<'static, 'static, ()>>()
        + size_of::<EquationWitnessMut<'static>>()
        + 3 * size_of::<&mut [f64]>()
        + size_of::<Matrix>()
        + size_of::<WorkPrepayReceiptV1>();
// Row selection and the whole proposed equation probe are sequential
// callbacks. RowSelectionMut (seven slice borrows) is moved into the
// selector and is no longer live when EquationWitnessMut (four slice
// borrows) is formed by probe_candidate. Only two start-work counters
// are retained, rather than a complete WorkPrepayReceiptV1.
const GMRES_ROW_PROJECTION_COMMON_BYTES_V1: usize =
    size_of::<NativeRlcEquationCorrectionReceiptV1>()
        + size_of::<NativeRlcRowProjectionReceiptV1>()
        + size_of::<Option<NativeRlcEquationProbeReceiptV1>>()
        + size_of::<EquationProfile<'static, 'static, ()>>()
        + size_of::<Matrix>()
        + size_of::<[u128; 2]>()
        + 3 * size_of::<&mut [f64]>()
        + size_of::<[u64; 4]>();
pub(super) const GMRES_ROW_SELECT_RETAINED_BYTES_V1: usize =
    GMRES_ROW_PROJECTION_COMMON_BYTES_V1 + size_of::<RowSelectionMut<'static>>();
pub(super) const GMRES_ROW_PROBE_RETAINED_BYTES_V1: usize = GMRES_ROW_PROJECTION_COMMON_BYTES_V1 + size_of::<EquationWitnessMut<'static>>()
    // Keep the actual completed selection receipt even for the test HRTB
    // observer: no cfg(test) exclusion or omitted simultaneous record.
    + size_of::<NativeRlcRowSelectionReceiptV1>();
pub(super) const GMRES_EQUATION_DECISION_BYTES_V1: usize = size_of::<
    NativeRlcEquationCorrectionReceiptV1,
>() + size_of::<GmresProgressV1>()
    + size_of::<EquationProfile<'static, 'static, ()>>()
    + size_of::<Matrix>()
    + 3 * size_of::<&mut [f64]>()
    + size_of::<WorkPrepayReceiptV1>();
const SHARED_PROOF_FORWARD_BYTES: usize = size_of::<&mut Meter>()
    + size_of::<Matrix>()
    + size_of::<&[f64]>()
    + 2 * size_of::<&mut [f64]>()
    + size_of::<u64>()
    + size_of::<&mut ExactProjection>();
pub(super) const GMRES_EXACT_PROJECTION_EXTRA_BYTES_V1: usize = SHARED_PROOF_FORWARD_BYTES
    + size_of::<ExactOriginalInputs>()
    + size_of::<Matrix>()
    + size_of::<ExactProjection>()
    + size_of::<Option<f64>>()
    + size_of::<NativeRlcProjectionReceiptV1>()
    + 3 * size_of::<&mut [f64]>()
    + 2 * size_of::<u128>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 32]>();
// Normalized residual recheck starts only after the singleton proof
// returned. No known/state/remaining scan or pay-refill frame survives;
// retain its completed proof and polish_candidate's actual borrowed inputs
// and scalar controls alongside the existing shared residual active role.
pub(super) const GMRES_EXACT_RECHECK_EXTRA_BYTES_V1: usize = size_of::<ExactOriginalInputs>()
    + size_of::<Matrix>()
    + size_of::<ExactProjection>()
    + size_of::<&[f64]>()
    + 2 * size_of::<&mut [f64]>()
    + size_of::<[usize; 4]>();
pub(super) const GMRES_EXACT_PRIOR_EXTRA_BYTES_V1: usize = size_of::<ExactOriginalInputs>()
    + size_of::<ExactPriorInput>()
    + 2 * size_of::<Matrix>()
    + size_of::<NativeRlcPriorReceiptV1>()
    + 2 * size_of::<&mut [f64]>()
    + size_of::<Option<u64>>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + size_of::<SpmvStrategy>()
    + size_of::<SpmvErrorV1>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 32]>();
pub const GMRES_METADATA_ROLES_V2: [usize; 3] = {
    let outer = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<CanonicalCscViewV1<'static>>()
        + size_of::<PinnedF64V1<'static>>()
        + size_of::<GmresPolicyV1>()
        + size_of::<GmresErrorV1>()
        + size_of::<Option<ExactOriginalInputs>>()
        + size_of::<Option<BoundCsc>>()
        + size_of::<Option<ResourceOwnerIdV1>>()
        + size_of::<Option<DefectLayout>>()
        + size_of::<bool>()
        + GMRES_TRIAL_DECIDER_BYTES_V1
        + size_of::<Option<NativeRlcProjectionReceiptV1>>()
        + size_of::<Option<NativeRlcPriorReceiptV1>>()
        + size_of::<Option<u128>>()
        + size_of::<[usize; 32]>();
    let ingress = outer
        + size_of::<NativeCscDescriptorV1>()
        + 2 * size_of::<JobEntry>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<[u128; 12]>()
        + size_of::<NativeCscDescriptorV1>()
        + size_of::<[(ResourceOwnerIdV1, u64); 6]>()
        + size_of::<PinEntry>()
        + size_of::<OwnerEntry>();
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
        + size_of::<Option<GmresExactDefectReceiptV1>>()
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
