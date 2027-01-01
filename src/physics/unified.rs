//! Version-2 circuit kernel: topology-driven modified nodal analysis.
//!
//! The netlist alone determines the equations. First `n` unknowns are
//! non-reference node potentials. Further unknowns are oriented branch
//! currents for voltage-defining devices. Every device contributes its
//! physical constitutive equation to the same residual and Jacobian.
//!
//! At t=0 prescribed capacitor voltages and inductor currents replace the
//! corresponding dynamic equations. Each later point uses backward Euler,
//! or variable-step BDF2 after two transient intervals whose ratio lies in
//! [0.5, 1.5]. We never hide shunt conductances or silently replace a
//! storage initial condition.
use super::{
    AUDIT_BYTES, AUDIT_ROWS, Element, Physics, PhysicsRun, Result, SOURCE_LIMIT,
    ac::Sinusoid,
    controlled::{Law, rank_witness},
    finite, grid, mul, quote,
};
use crate::portable_float::PortableFloat;
mod historical_exp;
#[cfg(feature = "runtime-scalable-value-experimental")]
mod native_dc;
use crate::{Matrix, Trace, Waveforms};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use native_dc::*;
use std::{collections::BTreeMap, fmt::Write as _};

const MAX_STEPS: usize = 100_000;
const MAX_WORK: usize = 100_000_000;
const MAX_EVALUATIONS: usize = 2_000_000;
const TRIALS: usize = 32;
const DEFAULT_ITERATIONS: usize = 64;

const AUDIT_HEADER: &str = "time_s,kind,label,a,b,c,voltage_V,voltage_b_V,current_a_A,current_b_A,current_c_A,power_absorbed_W\n";

#[derive(Clone, Copy, Debug)]
enum Device {
    Resistor(f64),
    #[cfg_attr(not(feature = "runtime-scalable-value-experimental"), allow(dead_code))]
    Conductance(f64),
    Voltage(f64),
    Current(f64),
    Sine(Sinusoid),
    CurrentSine(Sinusoid),
    Capacitor {
        value: f64,
        initial: f64,
    },
    Inductor {
        value: f64,
        initial: f64,
    },
    Vcvs {
        sense: [usize; 2],
        gain: f64,
    },
    Vccs {
        sense: [usize; 2],
        gain: f64,
    },
    Ccvs {
        meter: usize,
        gain: f64,
    },
    Cccs {
        meter: usize,
        gain: f64,
    },
    CurrentSensor,
    VoltageSensor,
    Open,
    Closed,
    /// A switch with an authored schedule. Unlike fixed Open/Closed its
    /// branch current column is always reserved because it may later conduct.
    ScheduledSwitch(usize),
    Diode(usize),
    Npn(usize),
}

impl Device {
    fn kind(self) -> &'static str {
        match self {
            Self::Resistor(_) => "resistor",
            Self::Conductance(_) => "conductance",
            Self::Voltage(_) => "dc_voltage_source",
            Self::Current(_) => "dc_current_source",
            Self::Sine(_) => "sine_voltage_source",
            Self::CurrentSine(_) => "sine_current_source",
            Self::Capacitor { .. } => "capacitor",
            Self::Inductor { .. } => "inductor",
            Self::Vcvs { .. } => "vcvs",
            Self::Vccs { .. } => "vccs",
            Self::Ccvs { .. } => "ccvs",
            Self::Cccs { .. } => "cccs",
            Self::CurrentSensor => "current_sensor",
            Self::VoltageSensor => "voltage_sensor",
            Self::Open => "open_switch",
            Self::Closed => "closed_switch",
            Self::ScheduledSwitch(_) => "scheduled_switch",
            Self::Diode(_) => "shockley_diode",
            Self::Npn(_) => "ebers_moll_npn",
        }
    }

    fn has_current_unknown(self) -> bool {
        matches!(
            self,
            Self::Voltage(_)
                | Self::Sine(_)
                | Self::Capacitor { .. }
                | Self::Inductor { .. }
                | Self::Vcvs { .. }
                | Self::Ccvs { .. }
                | Self::CurrentSensor
                | Self::Closed
                | Self::ScheduledSwitch(_)
        )
    }
}

#[derive(Clone, Copy, Debug)]
struct Slot<'a> {
    label: &'a str,
    /// Two terminals for a branch; collector, base, emitter for an NPN.
    ports: [usize; 3],
    device: Device,
    /// Column (and constitutive-equation row) of an oriented branch current.
    col: Option<usize>,
}

struct Circuit<'a> {
    model: &'a Physics,
    /// All non-reference nodes in deterministic model order, then the ground.
    names: Vec<&'a str>,
    slots: Vec<Slot<'a>>,
    scheduled: Vec<&'a super::switch::Switch>,
    events: Vec<f64>,
    dim: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct Reading {
    v: f64,
    i: f64,
    p: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ResidualMethod {
    Static,
    Initial,
    /// Algebraic state-continuity solve at a switch event. Storage voltages
    /// and inductor currents are held at the left-limit solution.
    Event,
    Implicit(ImplicitDiscretization),
}

/// The only represented implicit derivative coefficient object.
/// A ratio is present exactly for BDF2; absence means backward Euler.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ImplicitDiscretization {
    pub(crate) inv_h: f64,
    pub(crate) a0: f64,
    pub(crate) ratio: Option<f64>,
    pub(crate) an: f64,
    pub(crate) ap: f64,
}
impl ImplicitDiscretization {
    pub(crate) fn new(inv_h: f64, ratio: Option<f64>) -> Result<Self> {
        if !inv_h.is_finite() || inv_h <= 0. {
            return Err("P_SOLVE_MODE invalid implicit reciprocal".into());
        }
        let (a0, an, ap) = if let Some(r) = ratio {
            if !r.is_finite() || !(0.5..=1.5).contains(&r) {
                return Err("P_SOLVE_MODE invalid BDF2 step ratio".into());
            }
            let denom = finite(1. + r, "BDF2 step ratio denominator")?;
            let an = finite((1. + 2. * r) / denom, "BDF2 leading coefficient")?;
            let ap = finite(-(r * r / denom), "BDF2 previous coefficient")?;
            let a0 = mul(inv_h, an, "BDF2 leading coefficient")?;
            if a0 <= 0. || an <= 0. || ap >= 0. {
                return Err("P_NUMERIC BDF2 required coefficient erasure".into());
            }
            (a0, an, ap)
        } else {
            (inv_h, 1., 0.)
        };
        Ok(Self {
            inv_h,
            a0,
            ratio,
            an,
            ap,
        })
    }
    pub(crate) fn is_bdf2(self) -> bool {
        self.ratio.is_some()
    }
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy)]
pub(crate) enum NativeImplicitCoefficientFault {
    Ratio(u64),
    Reciprocal(u64),
    Overflow(u64),
    Erasure(u64),
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_implicit_coefficients(
    h: f64,
    previous_h_bits: Option<u64>,
) -> std::result::Result<ImplicitDiscretization, NativeImplicitCoefficientFault> {
    use NativeImplicitCoefficientFault as E;
    let ratio = if let Some(prior) = previous_h_bits {
        let r = if prior == h.to_bits() {
            1.
        } else {
            h / f64::from_bits(prior)
        };
        if !r.is_finite() || !(0.5..=1.5).contains(&r) {
            return Err(E::Ratio(r.to_bits()));
        }
        Some(r)
    } else {
        None
    };
    let inv_h = h.recip();
    if !inv_h.is_finite() || inv_h <= 0. {
        return Err(E::Reciprocal(h.to_bits()));
    }
    ImplicitDiscretization::new(inv_h, ratio).map_err(|_| {
        let a0 = ratio.map_or(inv_h, |r| inv_h * ((1. + 2. * r) / (1. + r)));
        if a0.is_finite() {
            E::Erasure(a0.to_bits())
        } else {
            E::Overflow(a0.to_bits())
        }
    })
}
#[derive(Clone, Copy)]
pub(crate) struct ResidualEvaluation<'a> {
    pub(crate) time: f64,
    pub(crate) method: ResidualMethod,
    pub(crate) old: Option<&'a [f64]>,
    pub(crate) older: Option<&'a [f64]>,
    /// True only for the pre-event left limit; false for every right-continuous solve.
    pub(crate) left_limit: bool,
}

#[cfg(feature = "runtime-scalable-value-experimental")]
impl<'a> ResidualEvaluation<'a> {
    pub(crate) fn native_static() -> Self {
        Self {
            time: 0.,
            method: ResidualMethod::Static,
            old: None,
            older: None,
            left_limit: false,
        }
    }
    pub(crate) fn native_initial() -> Self {
        Self {
            method: ResidualMethod::Initial,
            ..Self::native_static()
        }
    }
    pub(crate) fn native_event(old: &'a [f64]) -> Self {
        Self {
            method: ResidualMethod::Event,
            old: Some(old),
            ..Self::native_static()
        }
    }
    pub(crate) fn native_implicit(
        c: ImplicitDiscretization,
        old: &'a [f64],
        older: Option<&'a [f64]>,
    ) -> Self {
        Self {
            method: ResidualMethod::Implicit(c),
            old: Some(old),
            older,
            ..Self::native_static()
        }
    }
    pub(crate) fn is_implicit(self) -> bool {
        matches!(self.method, ResidualMethod::Implicit(_))
    }
}

struct Assembled<J> {
    jacobian: J,
    residual: Vec<f64>,
    scale: Vec<f64>,
}
type System = Assembled<Vec<f64>>;

// The default entry chooses Dense. The explicitly selected experimental sparse
// backend uses the identical nonlinear/event loop, not a
// duplicate solver. A backend refusal never causes a different backend call.
trait NewtonBackend {
    type Matrix;
    fn receipt(&self, _: &Counts) -> Option<String> {
        None
    }
    fn evaluate(
        &self,
        c: &Circuit<'_>,
        ctx: &ResidualEvaluation<'_>,
        x: &[f64],
        counts: &mut Counts,
    ) -> Result<Assembled<Self::Matrix>>;
    fn correction(
        &self,
        c: &Circuit<'_>,
        system: &Assembled<Self::Matrix>,
        counts: &mut Counts,
    ) -> Result<Vec<f64>>;
    fn linear_diagnostic(
        &self,
        c: &Circuit<'_>,
        system: &Assembled<Self::Matrix>,
        reason: &str,
    ) -> Result<String>;
}

struct DenseBackend;
impl NewtonBackend for DenseBackend {
    type Matrix = Vec<f64>;
    fn evaluate(
        &self,
        c: &Circuit<'_>,
        ctx: &ResidualEvaluation<'_>,
        x: &[f64],
        counts: &mut Counts,
    ) -> Result<System> {
        c.evaluate(ctx, x, counts)
    }
    fn correction(
        &self,
        c: &Circuit<'_>,
        system: &System,
        counts: &mut Counts,
    ) -> Result<Vec<f64>> {
        c.correction(system, counts)
    }
    fn linear_diagnostic(&self, c: &Circuit<'_>, system: &System, reason: &str) -> Result<String> {
        c.linear_diagnostic(system, reason)
    }
}

#[path = "experimental_sparse/linear.rs"]
mod sparse_linear_trial;
#[derive(Default)]
struct OrderReceipt {
    ineligible: std::cell::Cell<usize>,
    asymmetric: std::cell::Cell<usize>,
    unchanged: std::cell::Cell<usize>,
    applied: std::cell::Cell<usize>,
    work: std::cell::Cell<usize>,
    applied_before: std::cell::Cell<usize>,
    applied_after: std::cell::Cell<usize>,
    before: std::cell::Cell<usize>,
    after: std::cell::Cell<usize>,
}
impl OrderReceipt {
    fn record(&self, r: &sparse_linear_trial::Ordering) {
        use sparse_linear_trial::Stage;
        let counter = match r.stage {
            Stage::Ineligible => &self.ineligible,
            Stage::Asymmetric => &self.asymmetric,
            Stage::NoGain => &self.unchanged,
            Stage::Applied => &self.applied,
            Stage::NotReached | Stage::Checking => return,
        };
        if r.stage == Stage::Applied {
            self.applied_before
                .set(self.applied_before.get().max(r.bandwidth_in));
            self.applied_after
                .set(self.applied_after.get().max(r.bandwidth_used));
        }
        counter.set(counter.get() + 1);
        self.work.set(self.work.get() + r.work);
        self.before.set(self.before.get().max(r.bandwidth_in));
        self.after.set(self.after.get().max(r.bandwidth_used));
    }
    fn fragment(&self) -> String {
        format!(
            r#","ordering":{{"policy":"symmetric-rcm-strict-semibandwidth","ineligible":{},"considered":{},"asymmetric":{},"no_gain":{},"applied":{},"work":{},"max_input_semibandwidth":{},"max_used_semibandwidth":{},"max_applied_input_semibandwidth":{},"max_applied_used_semibandwidth":{}}}"#,
            self.ineligible.get(),
            self.asymmetric.get() + self.unchanged.get() + self.applied.get(),
            self.asymmetric.get(),
            self.unchanged.get(),
            self.applied.get(),
            self.work.get(),
            self.before.get(),
            self.after.get(),
            self.applied_before.get(),
            self.applied_after.get()
        )
    }
}
#[path = "experimental_sparse/original.rs"]
mod original_audit;
const STAMP_LIMIT: usize = 2048;

#[derive(Default)]
struct SparseBackend {
    original_trial: bool,
    certify_only: bool,
    exact_small: bool,
    exact_small_work: std::cell::Cell<usize>,
    exact_small_proofs: std::cell::Cell<usize>,
    certificate_slots: std::cell::Cell<usize>,
    certified_components: std::cell::Cell<usize>,
    certified_corrections: std::cell::Cell<usize>,
    corrections_applied: std::cell::Cell<usize>,
    original_work: std::cell::Cell<usize>,
    hyper_md: Option<std::cell::RefCell<sparse_linear_trial::hyper::Receipt>>,
    free_md: Option<std::cell::RefCell<sparse_linear_trial::free::Receipt>>,
    rcm: Option<OrderReceipt>,
    order_constraints: bool,
    touched: std::cell::Cell<usize>,
    nnz: std::cell::Cell<usize>,
    calls: std::cell::Cell<usize>,
    peak_slots: std::cell::Cell<usize>,
    factor_work: std::cell::Cell<usize>,
    max_eta: std::cell::Cell<f64>,
    max_condition_proxy: std::cell::Cell<f64>,
    pivot_swaps: std::cell::Cell<usize>,
}
impl SparseBackend {
    fn with_hyper_md() -> Self {
        Self {
            hyper_md: Some(std::cell::RefCell::default()),
            ..Self::ordered()
        }
    }
    fn with_free_md() -> Self {
        Self {
            free_md: Some(std::cell::RefCell::default()),
            ..Self::ordered()
        }
    }
    fn with_rcm() -> Self {
        Self {
            rcm: Some(OrderReceipt::default()),
            ..Self::ordered()
        }
    }
    fn ordered() -> Self {
        Self {
            order_constraints: true,
            ..Self::default()
        }
    }
}

// An independently auditable ordering policy for homogeneous two-term rows.
// Only exact zero RHS, unique preferred coordinate, and >=2:1 coefficient
// dominance qualify. It changes row/column order, never coefficients or b.
// Competing preferred columns are left to the pivoted solver.
fn dominant_zero_row_order(
    n: usize,
    entries: &[(usize, usize, f64)],
    b: &[f64],
) -> (Vec<usize>, Vec<usize>) {
    let mut rows = vec![Vec::new(); n];
    for &(i, j, v) in entries {
        rows[i].push((j, v));
    }
    let mut candidates = vec![];
    let mut counts = vec![0; n];
    for (i, r) in rows.iter().enumerate() {
        if b[i] != 0. || r.len() != 2 {
            continue;
        }
        let a = r[0];
        let z = r[1];
        let (large, small) = if a.1.abs() > z.1.abs() {
            (a, z)
        } else {
            (z, a)
        };
        if large.1.abs() * 0.5 >= small.1.abs() {
            candidates.push((i, large.0));
            counts[large.0] += 1;
        }
    }
    candidates.retain(|&(_, j)| counts[j] == 1);
    let mut row_used = vec![false; n];
    let mut col_used = vec![false; n];
    let mut row_order = vec![];
    let mut col_order = vec![];
    for (i, j) in candidates {
        row_order.push(i);
        col_order.push(j);
        row_used[i] = true;
        col_used[j] = true;
    }
    row_order.extend((0..n).filter(|&i| !row_used[i]));
    col_order.extend((0..n).filter(|&j| !col_used[j]));
    (row_order, col_order)
}

impl NewtonBackend for SparseBackend {
    type Matrix = BTreeMap<(usize, usize), f64>;
    fn evaluate(
        &self,
        c: &Circuit<'_>,
        ctx: &ResidualEvaluation<'_>,
        x: &[f64],
        counts: &mut Counts,
    ) -> Result<Assembled<Self::Matrix>> {
        let sys = c.evaluate_with(ctx, x, counts, || {
            Ok(SparseStamps {
                touched: Some(&self.touched),
                ..SparseStamps::new(c.dim, STAMP_LIMIT)
            })
        })?;
        self.nnz.set(self.nnz.get().max(sys.jacobian.len()));
        Ok(sys)
    }
    fn correction(
        &self,
        c: &Circuit<'_>,
        system: &Assembled<Self::Matrix>,
        counts: &mut Counts,
    ) -> Result<Vec<f64>> {
        // Charge normalization separately and pass the remaining budget to the
        // sparse trial's exact discrete work cap. A failed attempt terminates
        // the entire solve; never rerun dense. Assembly/evaluation cap remains.
        let rhs: Vec<_> = system.residual.iter().map(|&v| -v).collect();
        let prep = if self.order_constraints {
            6 * system.jacobian.len() + 12 * c.dim
        } else {
            2 * system.jacobian.len() + 2 * c.dim
        };
        counts.work = counts
            .work
            .checked_add(prep)
            .ok_or("P_LIMIT sparse Newton work overflow")?;
        let remaining = MAX_WORK
            .checked_sub(counts.work)
            .ok_or("P_LIMIT sparse Newton work budget")?;
        let normalized =
            c.normalized_sparse_matrix(&system.jacobian, &rhs, "sparse Newton Jacobian")?;
        self.calls.set(self.calls.get() + 1);
        let (row_order, col_order) = if self.order_constraints {
            dominant_zero_row_order(c.dim, &normalized.entries, &normalized.b)
        } else {
            ((0..c.dim).collect(), (0..c.dim).collect())
        };
        let mut inv_r = vec![0; c.dim];
        let mut inv_c = vec![0; c.dim];
        for (new, &old) in row_order.iter().enumerate() {
            inv_r[old] = new;
        }
        for (new, &old) in col_order.iter().enumerate() {
            inv_c[old] = new;
        }
        let entries: Vec<_> = normalized
            .entries
            .iter()
            .map(|&(i, j, v)| (inv_r[i], inv_c[j], v))
            .collect();
        let reordered_rhs: Vec<_> = row_order.iter().map(|&i| normalized.b[i]).collect();
        let budget = sparse_linear_trial::Budget {
            slots: sparse_linear_trial::Budget::default().slots
                - if self.certify_only { 2 * c.dim } else { 0 },
            work: remaining,
        };
        let mut order = sparse_linear_trial::Ordering::default();
        if self.original_trial && c.dim > 5 {
            return Err("P_ORIGINAL Scope dimension above five".into());
        }
        let mut saved = sparse_linear_trial::Retained::default();
        let mut free = sparse_linear_trial::free::Report::default();
        let mut hyper = sparse_linear_trial::hyper::Report::default();
        let result = if let Some(receipt) = &self.hyper_md {
            sparse_linear_trial::solve_hyper(c.dim, &entries, &reordered_rhs, budget, &mut hyper)
                .map(|v| {
                    receipt.borrow_mut().record(&hyper, v.required);
                    v.numeric
                })
        } else if let Some(receipt) = &self.free_md {
            sparse_linear_trial::solve_free(c.dim, &entries, &reordered_rhs, budget, &mut free).map(
                |v| {
                    receipt.borrow_mut().record(&free, v.required);
                    v.numeric
                },
            )
        } else if self.original_trial || self.certify_only {
            sparse_linear_trial::retained(c.dim, &entries, &reordered_rhs, budget, &mut saved)
        } else if self.rcm.is_some() {
            sparse_linear_trial::solve_ordered(c.dim, &entries, &reordered_rhs, budget, &mut order)
        } else {
            sparse_linear_trial::solve(c.dim, &entries, &reordered_rhs, budget)
        };
        let out = result.map_err(|e| {
            let info=if self.hyper_md.is_some(){format!("P_SOLVE_SPARSE_HYPER {e:?} at correction {} fixed={} free={} symbolic_work={} peak_symbolic_budget_units={}",self.calls.get(),hyper.fixed,hyper.free,hyper.work,hyper.graph_peak)} else if self.free_md.is_some() {
                format!("P_SOLVE_SPARSE_FREE {e:?} at correction {} ordering={} fixed={} free={} symbolic_work={} peak_symbolic_memberships={}",self.calls.get(),free.stage(),free.fixed,free.free,free.work,free.graph_peak)
            } else if self.rcm.is_some() {
                format!(
                    "P_SOLVE_SPARSE_ORDERED {e:?} at correction {} ordering={} ordering_work={}",
                    self.calls.get(),
                    order.stage.name(),
                    order.work
                )
            } else {
                format!(
                    "P_SOLVE_SPARSE_TRIAL {e:?} at correction {}",
                    self.calls.get()
                )
            };
            if e == sparse_linear_trial::Refusal::RankOrScale {
                format!("P_SOLVE_SINGULAR {info}: rank or numerical scale unresolved")
            } else {
                info
            }
        })?;
        if let Some(rcm) = &self.rcm {
            rcm.record(&order);
        }
        if out.x.len() != c.dim
            || out.x.iter().any(|v| !v.is_finite())
            || !out.eta.is_finite()
            || !out.condition_proxy.is_finite()
            || out.pivots > c.dim
        {
            return Err("P_NUMERIC sparse trial returned invalid diagnostics".into());
        }
        self.max_eta.set(self.max_eta.get().max(out.eta));
        self.max_condition_proxy
            .set(self.max_condition_proxy.get().max(out.condition_proxy));
        self.pivot_swaps.set(self.pivot_swaps.get() + out.pivots);
        counts.work = counts
            .work
            .checked_add(out.work)
            .ok_or("P_LIMIT sparse Newton work overflow")?;
        if counts.work > MAX_WORK {
            return Err("P_LIMIT sparse Newton work budget".into());
        }
        self.factor_work.set(self.factor_work.get() + out.work);
        self.peak_slots
            .set(self.peak_slots.get().max(out.peak_slots));
        let mut x = vec![0.; c.dim];
        for (new, &old) in col_order.iter().enumerate() {
            x[old] = out.x[new];
        }
        if self.certify_only {
            // Only original equations and this very factor survive into the
            // certificate. Do not rerun, clone a factor, or adjust the answer.
            drop(entries);
            drop(normalized);
            drop(reordered_rhs);
            drop(inv_r);
            drop(out.x);
            let n = c.dim;
            let slots = sparse_linear_trial::Budget::default().slots;
            let factor_peak = out.peak_slots + 2 * n;
            let setup = 2 * system.jacobian.len() + 4 * n;
            let cap = remaining.min(sparse_linear_trial::Budget::default().work);
            if out.work + setup > cap {
                return Err(format!(
                    "P_CERTIFICATE UNPROVEN Work at correction {}",
                    self.calls.get()
                ));
            }
            // Reserve the extra physical-entry copy plus maps before building
            // them; the checker then charges its actual retained and live sizes.
            let setup_slots = 2 * system.jacobian.len() + 12 * n + factor_peak;
            if setup_slots > slots {
                return Err(format!(
                    "P_CERTIFICATE UNPROVEN Slots at correction {}",
                    self.calls.get()
                ));
            }
            for i in &mut saved.row_old {
                *i = row_order[*i];
            }
            saved.col_new = inv_c.iter().map(|&j| saved.col_new[j]).collect();
            drop(inv_c);
            drop(row_order);
            drop(col_order);
            let mut scales = vec![0.0_f64; n];
            let physical: Vec<_> = system
                .jacobian
                .iter()
                .map(|(&(i, j), &v)| {
                    scales[i] = scales[i].max(v.abs());
                    (i, j, v)
                })
                .collect();
            let report = original_audit::certificate::check(
                n,
                &physical,
                &rhs,
                &x,
                &scales,
                &saved,
                out.work + setup,
                setup_slots,
                cap,
                slots,
            );
            let report = if self.exact_small {
                let before = report.work;
                let r = original_audit::certificate::adjudicate(
                    report,
                    &physical,
                    &rhs,
                    &x,
                    setup_slots,
                    cap,
                    slots,
                );
                let extra = r.work - before;
                if extra != 0 {
                    self.exact_small_work
                        .set(self.exact_small_work.get() + extra);
                    self.exact_small_proofs
                        .set(self.exact_small_proofs.get() + 1);
                }
                r
            } else {
                report
            };
            if report.status != "PROVED" {
                return Err(format!(
                    "P_CERTIFICATE {} {} at correction {} (work {} slots {})",
                    report.status,
                    report.why,
                    self.calls.get(),
                    report.work,
                    report.peak
                ));
            }
            let extra = report.work - out.work;
            counts.work += extra;
            self.original_work.set(self.original_work.get() + extra);
            self.certificate_slots
                .set(self.certificate_slots.get().max(report.peak));
            self.certified_corrections
                .set(self.certified_corrections.get() + 1);
            self.certified_components
                .set(self.certified_components.get() + n);
            return Ok(x);
        }
        if self.original_trial {
            let entries = system
                .jacobian
                .iter()
                .map(|(&(i, j), &v)| (i, j, v))
                .collect::<Vec<_>>();
            let allowance = (8_000_000usize - out.work).min(MAX_WORK - counts.work);
            let (v, work, changed) = original_audit::audit(
                &entries, &rhs, &x, &saved, &row_order, &col_order, allowance,
            )
            .map_err(|(m, w)| {
                format!(
                    "P_ORIGINAL {m} at correction {} after {w} audit work",
                    self.calls.get()
                )
            })?;
            counts.work += work;
            self.original_work.set(self.original_work.get() + work);
            self.corrections_applied
                .set(self.corrections_applied.get() + usize::from(changed));
            return Ok(v);
        }
        Ok(x)
    }
    fn receipt(&self, counts: &Counts) -> Option<String> {
        let budget = sparse_linear_trial::Budget::default();
        let (name, mut order) = if self.certify_only {
            (
                if self.exact_small {
                    "sparse-certified-small-exact-trial"
                } else {
                    "sparse-certified-experimental"
                },
                format!(
                    r#","certificate":{{"scope":"submitted-physical-linear-corrections","proved_corrections":{},"proved_components":{},"certificate_work":{},"joint_slots_peak":{},"refined_corrections":0}}"#,
                    self.certified_corrections.get(),
                    self.certified_components.get(),
                    self.original_work.get(),
                    self.certificate_slots.get()
                ),
            )
        } else if self.original_trial {
            (
                "sparse-original-trial",
                format!(
                    ",\"verified_original_rows_work\":{},\"refined_corrections\":{},\"max_dimension\":5",
                    self.original_work.get(),
                    self.corrections_applied.get()
                ),
            )
        } else if let Some(receipt) = &self.free_md {
            ("sparse-free-experimental", receipt.borrow().fragment())
        } else if let Some(receipt) = &self.hyper_md {
            ("sparse-hyper-experimental", receipt.borrow().fragment())
        } else if let Some(receipt) = &self.rcm {
            ("sparse-ordered-experimental", receipt.fragment())
        } else {
            ("sparse-experimental", String::new())
        };
        if self.exact_small {
            let _ = write!(
                order,
                r#","small_exact":{{"max_dimension":5,"adjudicated":{},"additional_work":{}}}"#,
                self.exact_small_proofs.get(),
                self.exact_small_work.get()
            );
        }
        Some(format!(
            concat!(
                r#"{{"name":"{}","fallback":false,"corrections":{},"#,
                r#""stamp_slots_peak":{},"jacobian_nnz_peak":{},"factor_slots_peak":{},"#,
                r#""linear_work":{},"charged_work":{},"row_swaps":{},"#,
                r#""max_normalized_original_row_backward_error":{:.17e},"max_condition_proxy":{:.17e},"#,
                r#""stamp_slot_limit":{},"factor_slot_limit":{},"per_correction_work_limit":{},"run_work_limit":{}{}}}"#
            ),
            name,
            self.calls.get(),
            self.touched.get(),
            self.nnz.get(),
            self.peak_slots.get(),
            self.factor_work.get(),
            counts.work,
            self.pivot_swaps.get(),
            self.max_eta.get(),
            self.max_condition_proxy.get(),
            STAMP_LIMIT,
            budget.slots,
            budget.work,
            MAX_WORK,
            order
        ))
    }
    fn linear_diagnostic(
        &self,
        c: &Circuit<'_>,
        system: &Assembled<Self::Matrix>,
        reason: &str,
    ) -> Result<String> {
        // Affine only: a zero row or repeated/opposite row in the original
        // assembled equations is a constructive witness. Compare unscaled
        // coefficients by bits, never infer exact rank from a small pivot.
        let mut seen = BTreeMap::new();
        let mut dependence = None;
        for i in 0..c.dim {
            let row = system.jacobian.range((i, 0)..=(i, usize::MAX));
            let Some((_, &first)) = row.clone().next() else {
                if system.residual[i] != 0.0 {
                    return Ok(format!(
                        "P_SOLVE_RANK inconsistent affine zero row {} ({reason})",
                        i + 1
                    ));
                }
                dependence = Some(format!("dependent affine zero row {}", i + 1));
                continue;
            };
            let orient = |v: f64| if first.is_sign_negative() { -v } else { v };
            let key: Vec<_> = row.map(|(&(_, j), &v)| (j, orient(v).to_bits())).collect();
            let rhs = orient(-system.residual[i]);
            if let Some(&(prior, other_rhs)) = seen.get(&key) {
                if rhs != other_rhs {
                    return Ok(format!(
                        "P_SOLVE_RANK inconsistent affine rows {} and {} ({reason})",
                        prior + 1,
                        i + 1
                    ));
                }
                dependence = Some(format!("dependent affine rows {} and {}", prior + 1, i + 1));
            } else {
                seen.insert(key, (i, rhs));
            }
        }
        Ok(match dependence {
            Some(w) => format!("P_SOLVE_RANK {w}; overall consistency not established ({reason})"),
            None => reason.to_owned(),
        })
    }
}

#[derive(Default)]
struct Counts {
    iterations: usize,
    backtracks: usize,
    evaluations: usize,
    work: usize,
}

#[derive(Default)]
struct Methods {
    bdf2: usize,
    backward_euler: usize,
    algebraic: usize,
    switch_events: usize,
    switch_transitions: usize,
}

#[derive(Clone, Copy)]
struct SolveStats<'a> {
    counts: &'a Counts,
    methods: &'a Methods,
}

struct Point {
    x: Vec<f64>,
    readings: Vec<Reading>,
    bjt_pins: Vec<[f64; 3]>,
    source_delivered: f64,
    resistor_power: f64,
    diode_power: f64,
    bjt_power: f64,
    controlled_power: f64,
    ideal_power: f64,
    capacitor_power: f64,
    inductor_power: f64,
    capacitor_stored: f64,
    inductor_stored: f64,
    balance: f64,
    max_kcl: f64,
}

#[derive(Default)]
struct Ledger {
    source: f64,
    resistor: f64,
    diode: f64,
    bjt: f64,
    controlled: f64,
    ideal: f64,
    capacitor_absorbed: f64,
    inductor_absorbed: f64,
}

#[derive(Default)]
struct Extrema {
    kcl: f64,
    power: f64,
    energy_defect: f64,
}

impl Extrema {
    fn observe(&mut self, point: &Point, energy_defect: f64) {
        self.kcl = self.kcl.max(point.max_kcl.abs());
        self.power = self.power.max(point.balance.abs());
        self.energy_defect = self.energy_defect.max(energy_defect.abs());
    }
}

impl Ledger {
    fn accumulate(&mut self, previous: &Point, current: &Point, dt: f64) -> Result<()> {
        let interval = |a: f64, b: f64, what: &str| -> Result<f64> {
            let mean = finite(0.5 * a + 0.5 * b, what)?;
            finite(mean * dt, what)
        };
        let source = interval(
            previous.source_delivered,
            current.source_delivered,
            "integrated source energy",
        )?;
        let resistor = interval(
            previous.resistor_power,
            current.resistor_power,
            "integrated resistor energy",
        )?;
        let diode = interval(
            previous.diode_power,
            current.diode_power,
            "integrated diode energy",
        )?;
        let bjt = interval(
            previous.bjt_power,
            current.bjt_power,
            "integrated BJT energy",
        )?;
        let controlled = interval(
            previous.controlled_power,
            current.controlled_power,
            "integrated controlled-source energy",
        )?;
        let ideal = interval(
            previous.ideal_power,
            current.ideal_power,
            "integrated ideal-branch energy",
        )?;
        let capacitor = interval(
            previous.capacitor_power,
            current.capacitor_power,
            "integrated capacitor energy",
        )?;
        let inductor = interval(
            previous.inductor_power,
            current.inductor_power,
            "integrated inductor energy",
        )?;
        add(&mut self.source, source, "cumulative source energy")?;
        add(&mut self.resistor, resistor, "cumulative resistor energy")?;
        add(&mut self.diode, diode, "cumulative diode energy")?;
        add(&mut self.bjt, bjt, "cumulative BJT energy")?;
        add(
            &mut self.controlled,
            controlled,
            "cumulative controlled-source energy",
        )?;
        add(&mut self.ideal, ideal, "cumulative ideal-branch energy")?;
        add(
            &mut self.capacitor_absorbed,
            capacitor,
            "cumulative capacitor energy",
        )?;
        add(
            &mut self.inductor_absorbed,
            inductor,
            "cumulative inductor energy",
        )?;
        Ok(())
    }

    /// Residual of the independent-source supplied work against signed
    /// absorbed branch work and the change in exactly evaluated stored energy.
    fn balance(&self, initial_storage: f64, final_storage: f64) -> Result<f64> {
        let storage_change = finite(
            final_storage - initial_storage,
            "unified storage energy change",
        )?;
        let delivered_or_absorbed = finite(
            finite(
                self.resistor + self.diode,
                "unified accumulated passive loss",
            )? + self.bjt,
            "unified accumulated passive loss",
        )?;
        let controlled_and_ideal = finite(
            self.controlled + self.ideal,
            "unified accumulated ideal energy",
        )?;
        let absorbed = finite(
            finite(
                delivered_or_absorbed + controlled_and_ideal,
                "unified accumulated absorbed energy",
            )? + storage_change,
            "unified accumulated absorbed energy",
        )?;
        finite(self.source - absorbed, "unified energy ledger defect")
    }
}

pub(crate) fn add(a: &mut f64, b: f64, what: &str) -> Result<()> {
    *a = finite(*a + b, what)?;
    Ok(())
}

// Accumulate an upper bound on the error of summing already-rounded stamps.
// FastTwoSum, ordered by magnitude, recovers each binary64 addition error.
// Rounding the nonnegative bound upward avoids certifying a lost tiny term.
// This does not bound rounding *inside* an individual device formula.
#[derive(Clone, Copy, Default)]
pub(crate) struct Stamp {
    compensated_kcl: bool,
    // Distinct category-total mode; existing KCL/equation semantics stay
    // unchanged. This flag fits the existing scalar stamp padding.
    certified_total: bool,
    signed_tail: f64,
    pub(crate) value: f64,
    pub(crate) error: f64,
}

impl Stamp {
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn native_residual(compensated_kcl: bool) -> Self {
        Self {
            compensated_kcl,
            ..Self::default()
        }
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn physical_category_total() -> Self {
        Self {
            certified_total: true,
            ..Self::default()
        }
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn finalize_physical_category_total(&mut self) -> Result<()> {
        debug_assert!(self.certified_total && !self.compensated_kcl);
        let (sum, rem) =
            stamp_fast_two_sum(self.value, self.signed_tail, "physical category total")?;
        let loss = rem.abs();
        if loss != 0. {
            self.error = finite(
                (self.error + loss).next_up(),
                "physical category uncertainty",
            )?;
        }
        self.value = sum;
        self.signed_tail = 0.;
        self.certified_total = false;
        Ok(())
    }
    pub(crate) fn finalize_residual(&mut self) -> Result<()> {
        if self.compensated_kcl {
            self.value = finite(self.value + self.signed_tail, "compensated KCL")?;
        }
        Ok(())
    }
}

// Two-limb arithmetic local to the bounded Shockley residual experiment.
#[derive(Clone, Copy)]
struct Two(f64, f64);
impl Two {
    fn sum(a: f64, b: f64) -> Self {
        let z = a + b;
        let v = z - a;
        Self(z, (a - (z - v)) + (b - v))
    }
    fn plus(self, b: Self) -> Self {
        let h = Self::sum(self.0, b.0);
        Self::sum(h.0, (self.1 + b.1) + h.1)
    }
    fn times(self, b: Self) -> Self {
        let h = self.0 * b.0;
        Self::sum(h, self.0.fused_add(b.0, -h) + (self.0 * b.1 + self.1 * b.0))
    }
    fn div_int(self, d: f64) -> Self {
        let h = self.0 / d;
        Self::sum(h, ((-h).fused_add(d, self.0) + self.1) / d)
    }
}
const EXPM1_COEFF: [Two; 32] = [
    Two(1.0, 0.0),
    Two(0.5, 0.0),
    Two(0.16666666666666666, 9.25185853854297e-18),
    Two(0.041666666666666664, 2.3129646346357427e-18),
    Two(0.008333333333333333, 1.1564823173178714e-19),
    Two(0.001388888888888889, -5.300543954373577e-20),
    Two(0.0001984126984126984, 1.7209558293420705e-22),
    Two(2.48015873015873e-05, 2.1511947866775882e-23),
    Two(2.7557319223985893e-06, -1.858393274046472e-22),
    Two(2.755731922398589e-07, 2.3767714622250297e-23),
    Two(2.505210838544172e-08, -1.448814070935912e-24),
    Two(2.08767569878681e-09, -1.20734505911326e-25),
    Two(1.6059043836821613e-10, 1.2585294588752098e-26),
    Two(1.1470745597729725e-11, 2.0655512752830745e-28),
    Two(7.647163731819816e-13, 7.03872877733453e-30),
    Two(4.779477332387385e-14, 4.399205485834081e-31),
    Two(2.8114572543455206e-15, 1.6508842730861433e-31),
    Two(1.5619206968586225e-16, 1.1910679660273754e-32),
    Two(8.22063524662433e-18, 2.2141894119604265e-34),
    Two(4.110317623312165e-19, 1.4412973378659527e-36),
    Two(1.9572941063391263e-20, -1.3643503830087908e-36),
    Two(8.896791392450574e-22, -7.911402614872376e-38),
    Two(3.868170170630684e-23, -8.843177655482344e-40),
    Two(1.6117375710961184e-24, -3.6846573564509766e-41),
    Two(6.446950284384474e-26, -1.9330404233703465e-42),
    Two(2.4795962632247976e-27, -1.2953730964765229e-43),
    Two(9.183689863795546e-29, 1.4303150396787322e-45),
    Two(3.279889237069838e-30, 1.5117542744029879e-46),
    Two(1.1309962886447716e-31, 1.0498015412959506e-47),
    Two(3.7699876288159054e-33, 2.5870347832750324e-49),
    Two(1.216125041553518e-34, 5.586290567888806e-51),
    Two(3.8003907548547434e-36, 1.7457158024652518e-52),
];

fn expm1_two(mut x: Two) -> Two {
    let (halves, degree) = if x.0.abs() <= 0.001 {
        (0, 10)
    } else if x.0.abs() <= 0.125 {
        (0, 22)
    } else {
        (10, 24)
    };
    if halves != 0 {
        x = Two(x.0 / 1024., x.1 / 1024.);
    }
    let mut p = EXPM1_COEFF[degree - 1];
    for k in (0..degree - 1).rev() {
        p = p.times(x).plus(EXPM1_COEFF[k]);
    }
    let mut y = p.times(x);
    for _ in 0..halves {
        y = y.times(y.plus(Two(2., 0.)));
    }
    y
}

// Error-free subtraction of the *stored* terminal voltages using magnitude-ordered
// FastTwoSum. No claim to recover information already lost while solving for a node.
fn terminal_drop(vp: f64, vq: f64) -> Two {
    let high = vp - vq;
    let low = if vp.abs() >= vq.abs() {
        -vq - (high - vp)
    } else {
        vp - (high + vq)
    };
    Two(high, low)
}

fn diode_bias_in_envelope(dv: Two, scale: f64) -> bool {
    let [lo, hi] = [-200. * scale, 40. * scale];
    dv.0.is_finite()
        && dv.1.is_finite()
        && (dv.0 > lo || (dv.0 == lo && dv.1 >= 0.))
        && (dv.0 < hi || (dv.0 == hi && dv.1 <= 0.))
}

// Accept a nonzero tiny value only if the exact current lies strictly inside
// its binary64 rounding cell. Existing underflow/domain refusals remain.
// For |I| <= 2*MIN_POSITIVE the candidate magnitude is k * 2^-1074
// (k <= 2^53); using the narrower cell at the upper endpoint is conservative.
fn certified_tiny_current(dv: Two, sat: f64, vt: f64, c: Two) -> bool {
    if dv.0.abs() > 2f64.powi(-900) {
        // Supported saturation/thermal-scale bounds preclude true tiny
        // responses at these biases. Reject any contradictory tiny proposal.
        return c.0.abs() > 2. * f64::MIN_POSITIVE;
    }
    if dv.0 == 0. && dv.1 == 0. {
        return c.0 == 0. && c.1 == 0.;
    }
    let reported = c.0 + c.1;
    if !reported.is_finite()
        || reported == 0.
        || reported.is_sign_negative() != dv.0.is_sign_negative()
    {
        return false;
    }
    // Explicit domain of the nonlinear remainder proof and effective grid.
    if !(1e-18..=1e-3).contains(&sat) || !(0.005..=0.15).contains(&vt) || dv.1.abs() > dv.0.abs() {
        return false;
    }
    let sign = if reported < 0. { -1. } else { 1. };
    let a = (sign * dv.0) * 2f64.powi(900);
    let b = (sign * dv.1) * 2f64.powi(900);
    let bits = reported.abs().to_bits();
    let exp = (bits >> 52) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if exp > 256 {
        return false;
    } // impossible with supported tiny-bias parameters
    let s = sat * 2f64.powi(174 - (exp - 1).max(0));
    let k = if exp == 0 { frac } else { (1u64 << 52) | frac } as f64;
    let rem = 2f64.powi(-700);
    // Return outward bounds on (a+b)*s - m*vt. The product m*vt
    // has a representable (normal or exactly zero) FMA remainder here.
    let compare = |m: f64| {
        let center = m * vt;
        let tail = m.fused_add(vt, -center);
        let ah = a.fused_add(s, -center);
        let bl = b * s;
        let l = ((ah.next_down() - tail).next_down() + bl.next_down()).next_down();
        let h = ((ah.next_up() - tail).next_up() + bl.next_up()).next_up();
        // |expm1(x)-x| <= x² for |x|<1/2. With |x|<2^-891 and
        // |(a+b)*s|<2^166, the nonlinear remainder here is <2^-725.
        ((l - rem).next_down(), (h + rem).next_up())
    };
    if k < 2f64.powi(52) {
        // Center comparison at the exact dyadic cell boundary, not the
        // lattice point, so FMA retains very small distances to the midpoint.
        compare(k - 0.5).0 > 0. && compare(k + 0.5).1 < 0.
    } else {
        let (l, h) = compare(k);
        // At a normal power of two (other than MIN_POSITIVE), spacing
        // below the candidate is half the spacing above it.
        let lower = if exp > 1 && frac == 0 {
            -vt * 0.25
        } else {
            -vt * 0.5
        };
        l > lower && h < vt * 0.5
    }
}

fn split_shockley(d: &super::diode::Device, tag: &str, dv: Two) -> Result<(f64, f64, f64)> {
    // Preserve original domain and representability checks.
    d.current(tag, dv.0)?;
    if !diode_bias_in_envelope(dv, d.scale) {
        return Err(format!(
            "P_DIODE_DOMAIN {tag}: bias outside the supported Shockley envelope"
        ));
    }
    let q = dv.div_int(d.scale);
    let current = expm1_two(q).times(Two(d.saturation, 0.));
    // The old representability check applies to the high limb. Apply the
    // same no-silent-underflow rule to the corrected current as well.
    if (dv.0 != 0. || dv.1 != 0.) && current.0 == 0. && current.1 == 0. {
        return Err("P_NUMERIC unified corrected diode current underflows".into());
    }
    if !certified_tiny_current(dv, d.saturation, d.scale, current) {
        return Err("P_NUMERIC unified tiny diode rounding cell is uncertain".into());
    }
    let g0 = mul(
        d.saturation / d.scale,
        q.0.exp(),
        "unified diode conductance",
    )?;
    let g = finite(g0.fused_add(q.1.exp_m1(), g0), "unified diode conductance")?;
    Ok((
        finite(current.0, "unified diode current")?,
        finite(current.1, "unified diode correction")?,
        g,
    ))
}

// FastTwoSum: magnitude order makes the recovered residual exact for
// finite binary64 addition (including gradual underflow).
fn stamp_fast_two_sum(a: f64, b: f64, what: &str) -> Result<(f64, f64)> {
    let (hi, lo) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
    let sum = finite(hi + lo, what)?;
    let rem = lo - (sum - hi);
    Ok((sum, rem))
}

pub(crate) fn stamp_sum(a: &mut Stamp, b: f64, what: &str) -> Result<()> {
    let (sum, rem) = stamp_fast_two_sum(a.value, b, what)?;
    let loss = if a.certified_total {
        debug_assert!(!a.compensated_kcl);
        // Exact invariant: represented exact total = main + tail + unknown
        // signed error bounded by error. The first residual is retained;
        // only the second residual contributes an outward uncertainty.
        let (tail, tail_rem) = stamp_fast_two_sum(a.signed_tail, rem, what)?;
        a.signed_tail = tail;
        tail_rem.abs()
    } else {
        if a.compensated_kcl {
            a.signed_tail = finite(a.signed_tail + rem, what)?;
        }
        rem.abs()
    };
    if loss != 0. {
        a.error = finite((a.error + loss).next_up(), "unified assembly uncertainty")?;
    }
    a.value = sum;
    Ok(())
}

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[test]
fn certified_physical_category_totals_bound_exact_represented_terms() {
    use crate::dyadic::ExactSum;
    assert_eq!(std::mem::size_of::<Stamp>(), 32);
    for terms in [
        vec![0.1; 100_000],
        [1e20, 1., -1e20, f64::from_bits(1)].repeat(10_000),
        [1., f64::from_bits(1), -1., f64::from_bits(2)].repeat(10_000),
    ] {
        let mut exact = ExactSum::default();
        let mut stamp = Stamp::physical_category_total();
        for v in terms {
            exact.push(v);
            stamp_sum(&mut stamp, v, "category test").unwrap();
        }
        // Once rounded, the exact independently accumulated reference
        // differs from the approximation by no more than its stated
        // uncertainty plus reference rounding.
        let rn = match exact.total() {
            Ok(v) => v,
            Err(_) => panic!("finite exact test sum refused"),
        };
        stamp.finalize_physical_category_total().unwrap();
        assert!(stamp.error.is_finite() && stamp.error >= 0.);
        let rounding = if rn == 0. {
            f64::from_bits(1)
        } else {
            (rn.abs().next_up() - rn.abs()).abs()
        };
        assert!((stamp.value - rn).abs() <= (stamp.error + rounding).next_up());
    }
    let mut q = Stamp::physical_category_total();
    stamp_sum(&mut q, f64::MAX, "category overflow").unwrap();
    assert!(stamp_sum(&mut q, f64::MAX, "category overflow").is_err());
}

// One typed assembly path for device equations; the default still compiles
// into the existing dense solver. A private sparse sink below is exercised
// against the same device stamps, not built by converting a dense matrix.
pub(crate) trait JacobianEntries {
    fn dimension(&self) -> usize;
    fn entry(&mut self, row: usize, col: usize) -> Result<&mut Stamp>;
}
trait JacobianStamps: JacobianEntries {
    type Values;
    fn finish(self, tol: f64) -> Result<Self::Values>;
    fn row_scale(values: &Self::Values, row: usize, x: &[f64]) -> Result<f64>;
}

pub(crate) fn check_jacobian_stamp(entry: &Stamp, tol: f64) -> Result<()> {
    if entry.error > tol * entry.value.abs() {
        return Err("P_NUMERIC unresolved cancellation assembling unified Jacobian".into());
    }
    Ok(())
}

pub(crate) fn normalized_value(value: f64, scale: f64, rhs: bool) -> Result<f64> {
    let out = finite(
        value / scale,
        if rhs {
            "unified MNA RHS scaling"
        } else {
            "unified MNA scaling"
        },
    )?;
    if out == 0. && value != 0. {
        return Err(if rhs {
            "P_NUMERIC unified MNA RHS scaling underflows"
        } else {
            "P_NUMERIC unified MNA coefficient scaling underflows"
        }
        .into());
    }
    Ok(out)
}

#[derive(Debug)]
struct NormalizedSparse {
    entries: Vec<(usize, usize, f64)>,
    b: Vec<f64>,
}

pub(crate) fn stamp_scale(magnitude: &mut f64, value: f64, state: f64) -> Result<()> {
    if value != 0. && state != 0. {
        add(
            magnitude,
            finite(value * state, "unified residual scale")?.abs(),
            "unified residual scale",
        )?;
    }
    Ok(())
}

struct DenseStamps {
    dim: usize,
    entries: Vec<Stamp>,
}
impl DenseStamps {
    fn new(dim: usize) -> Result<Self> {
        let len = dim
            .checked_mul(dim)
            .ok_or("P_LIMIT Jacobian dimension overflow")?;
        Ok(Self {
            dim,
            entries: vec![Stamp::default(); len],
        })
    }
}

impl JacobianEntries for DenseStamps {
    fn dimension(&self) -> usize {
        self.dim
    }
    fn entry(&mut self, row: usize, col: usize) -> Result<&mut Stamp> {
        if row >= self.dim || col >= self.dim {
            return Err("P_NUMERIC Jacobian stamp address out of bounds".into());
        }
        Ok(&mut self.entries[row * self.dim + col])
    }
}
impl JacobianStamps for DenseStamps {
    type Values = Vec<f64>;
    fn finish(self, tol: f64) -> Result<Self::Values> {
        for entry in &self.entries {
            check_jacobian_stamp(entry, tol)?;
        }
        Ok(self.entries.into_iter().map(|v| v.value).collect())
    }
    fn row_scale(values: &Self::Values, row: usize, x: &[f64]) -> Result<f64> {
        let mut magnitude = 0.;
        let n = x.len();
        for col in 0..n {
            stamp_scale(&mut magnitude, values[row * n + col], x[col])?;
        }
        Ok(magnitude)
    }
}

struct SparseStamps<'a> {
    touched: Option<&'a std::cell::Cell<usize>>,
    dim: usize,
    slots: usize,
    entries: BTreeMap<(usize, usize), Stamp>,
}
impl SparseStamps<'_> {
    fn new(dim: usize, slots: usize) -> Self {
        Self {
            dim,
            slots,
            touched: None,
            entries: BTreeMap::new(),
        }
    }
}

impl JacobianEntries for SparseStamps<'_> {
    fn dimension(&self) -> usize {
        self.dim
    }
    fn entry(&mut self, row: usize, col: usize) -> Result<&mut Stamp> {
        if row >= self.dim || col >= self.dim {
            return Err("P_NUMERIC Jacobian stamp address out of bounds".into());
        }
        // Count touched coordinates, including rounded zero and cancellations.
        let len = self.entries.len();
        match self.entries.entry((row, col)) {
            std::collections::btree_map::Entry::Occupied(e) => Ok(e.into_mut()),
            std::collections::btree_map::Entry::Vacant(e) if len < self.slots => {
                if let Some(t) = self.touched {
                    t.set(t.get().max(len + 1));
                }
                Ok(e.insert(Stamp::default()))
            }
            std::collections::btree_map::Entry::Vacant(_) => {
                Err("P_LIMIT sparse Jacobian stamp slot budget exceeded".into())
            }
        }
    }
}
impl JacobianStamps for SparseStamps<'_> {
    type Values = BTreeMap<(usize, usize), f64>;
    fn finish(self, tol: f64) -> Result<Self::Values> {
        for entry in self.entries.values() {
            check_jacobian_stamp(entry, tol)?;
        }
        Ok(self
            .entries
            .into_iter()
            .filter_map(|(k, v)| (v.value != 0.).then_some((k, v.value)))
            .collect())
    }
    fn row_scale(values: &Self::Values, row: usize, x: &[f64]) -> Result<f64> {
        let mut magnitude = 0.;
        // Increasing column order, identical to the dense accumulation.
        for (&(_, col), &value) in values.range((row, 0)..=(row, usize::MAX)) {
            stamp_scale(&mut magnitude, value, x[col])?;
        }
        Ok(magnitude)
    }
}

fn branch_current_column(slot: &Slot<'_>) -> Result<usize> {
    slot.col
        .ok_or_else(|| format!("P_MNA {}: missing branch current column", slot.label))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LinearStampFaultKind {
    Stamp,
    CoefficientOverflow,
    CoefficientErasure,
    Derivative,
}
#[cfg_attr(not(feature = "runtime-scalable-value-experimental"), allow(dead_code))]
pub(crate) struct LinearStampFault {
    pub(crate) kind: LinearStampFaultKind,
    pub(crate) message: String,
}
impl From<String> for LinearStampFault {
    fn from(message: String) -> Self {
        Self {
            kind: LinearStampFaultKind::Stamp,
            message,
        }
    }
}
impl From<&str> for LinearStampFault {
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}
fn derivative_fault(message: String) -> LinearStampFault {
    LinearStampFault {
        kind: LinearStampFaultKind::Derivative,
        message,
    }
}
fn coefficient(value: f64, a0: f64, label: &str) -> std::result::Result<f64, LinearStampFault> {
    // Preserve the common checked mul operation. On refusal only, classify
    // the exact primitive failure using its represented operands.
    mul(value, a0, label).map_err(|message| LinearStampFault {
        kind: if (value * a0).is_finite() {
            LinearStampFaultKind::CoefficientErasure
        } else {
            LinearStampFaultKind::CoefficientOverflow
        },
        message,
    })
}
// One actual linear-device stamp body for parsed, typed dynamic, and transient
// circuits. The caller owns topology and scratch, not the formulas.
fn linear_stamp(
    slot: &Slot<'_>,
    ctx: &ResidualEvaluation,
    x: &[f64],
    residual: &mut [Stamp],
    jac: &mut impl JacobianEntries,
    n: usize,
    ground: usize,
) -> std::result::Result<(), LinearStampFault> {
    let [p, q, _] = slot.ports;
    let drop = || voltage_difference(x, p, q, ground, "unified branch voltage");
    match slot.device {
        Device::Resistor(parameter) | Device::Conductance(parameter) => {
            // The exact open law contributes no current or derivative. Do not
            // evaluate an irrelevant terminal voltage difference.
            if matches!(slot.device, Device::Conductance(_)) && parameter == 0. {
                return Ok(());
            }
            // Both are one passive two-terminal stamp. The direct conductance
            // never constructs an inverse resistance; retain the historical
            // reciprocal and low-limb arithmetic verbatim for resistance.
            let g = if matches!(slot.device, Device::Resistor(_)) {
                let g = finite(parameter.recip(), "unified resistor conductance").map_err(
                    |message| LinearStampFault {
                        kind: LinearStampFaultKind::CoefficientOverflow,
                        message,
                    },
                )?;
                if g == 0. {
                    return Err(LinearStampFault {
                        kind: LinearStampFaultKind::CoefficientErasure,
                        message: "P_NUMERIC resistor conductance underflows".into(),
                    });
                }
                g
            } else {
                parameter
            };
            let dv = drop()?;
            let current = mul(
                dv,
                g,
                if matches!(slot.device, Device::Resistor(_)) {
                    "unified resistor current"
                } else {
                    "unified conductance current"
                },
            )?;
            if p != ground {
                stamp_sum(
                    &mut residual[p],
                    current,
                    if matches!(slot.device, Device::Resistor(_)) {
                        "unified resistor KCL"
                    } else {
                        "unified conductance KCL"
                    },
                )?;
            }
            if q != ground {
                stamp_sum(
                    &mut residual[q],
                    -current,
                    if matches!(slot.device, Device::Resistor(_)) {
                        "unified resistor KCL"
                    } else {
                        "unified conductance KCL"
                    },
                )?;
            }
            if matches!(ctx.method, ResidualMethod::Implicit(_)) {
                // Correct rounded voltage subtraction and the product, using
                // the actual represented parameter of the passive device.
                let a = voltage_at(x, p, ground);
                let b = -voltage_at(x, q, ground);
                let (hi, lo) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
                let rem = lo - (dv - hi);
                let tail = if matches!(slot.device, Device::Resistor(_)) {
                    finite(
                        ((-current).fused_add(parameter, dv) + rem) / parameter,
                        "BE resistor low",
                    )?
                } else {
                    finite(dv.fused_add(g, -current) + rem * g, "BE conductance low")?
                };
                for (node, sign) in [(p, 1.), (q, -1.)] {
                    if node != ground {
                        residual[node].signed_tail =
                            finite(residual[node].signed_tail + sign * tail, "BE KCL low")?;
                    }
                }
            }
            stamp_conductance(
                jac,
                n,
                ground,
                p,
                q,
                g,
                if matches!(slot.device, Device::Resistor(_)) {
                    "unified resistor Jacobian"
                } else {
                    "unified conductance Jacobian"
                },
            )?;
        }
        Device::Voltage(value) => {
            let col = slot
                .col
                .ok_or_else(|| format!("P_MNA {}: missing branch current column", slot.label))?;
            stamp_current(
                residual,
                jac,
                n,
                ground,
                [p, q, col],
                x[col],
                "unified voltage-source KCL",
            )?;
            let dv = drop()?;
            stamp_sum(
                &mut residual[col],
                finite(dv - value, "unified voltage-source residual")?,
                "unified voltage-source residual",
            )?;
            terminal_contacts([p, q], ground, |terminal, sign| {
                stamp_sum(
                    jac.entry(col, terminal)?,
                    sign,
                    "unified voltage-source law",
                )
            })?;
        }
        Device::Current(value) => {
            // A fixed current is an affine KCL contribution. It has no
            // branch-current unknown and therefore cannot manufacture
            // a voltage-reference path or amend another branch's law.
            if p != ground {
                stamp_sum(&mut residual[p], value, "unified current-source KCL")?;
            }
            if q != ground {
                stamp_sum(&mut residual[q], -value, "unified current-source KCL")?;
            }
        }
        Device::Vccs {
            sense: [sp, sq],
            gain,
        } => {
            let sensed = voltage_difference(x, sp, sq, ground, "unified VCCS sensed voltage")?;
            let current = mul(gain, sensed, "unified VCCS current")?;
            if matches!(ctx.method, ResidualMethod::Implicit(_)) {
                let a = voltage_at(x, sp, ground);
                let b = -voltage_at(x, sq, ground);
                let (hi, lo) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
                let rem = lo - (sensed - hi);
                let tail = finite(gain.fused_add(sensed, -current) + gain * rem, "BE VCCS low")?;
                for (node, sign) in [(p, 1.), (q, -1.)] {
                    if node != ground {
                        residual[node].signed_tail =
                            finite(residual[node].signed_tail + sign * tail, "BE KCL low")?;
                    }
                }
            }
            terminal_contacts([p, q], ground, |row, s| {
                stamp_sum(
                    &mut residual[row],
                    if s > 0. { current } else { -current },
                    "unified VCCS KCL",
                )?;
                terminal_contacts([sp, sq], ground, |node, t| {
                    stamp_sum(jac.entry(row, node)?, s * t * gain, "unified VCCS law")
                })
            })?;
        }
        Device::Vcvs {
            sense: [sp, sq],
            gain,
        } => {
            let col = branch_current_column(slot)?;
            stamp_current(
                residual,
                jac,
                n,
                ground,
                [p, q, col],
                x[col],
                "unified VCVS KCL",
            )?;
            let dv = drop()?;
            let sensed = voltage_difference(x, sp, sq, ground, "unified VCVS sensed voltage")?;
            stamp_sum(
                &mut residual[col],
                finite(
                    dv - mul(gain, sensed, "unified VCVS gain")?,
                    "unified VCVS residual",
                )?,
                "unified VCVS residual",
            )?;
            if p != ground {
                stamp_sum(jac.entry(col, p)?, 1., "unified VCVS law")?;
            }
            if q != ground {
                stamp_sum(jac.entry(col, q)?, -1., "unified VCVS law")?;
            }
            for (node, sign) in [(sp, 1.), (sq, -1.)] {
                if node != ground {
                    stamp_sum(jac.entry(col, node)?, -sign * gain, "unified VCVS law")?;
                }
            }
        }
        Device::Capacitor { value, initial } => {
            let col = branch_current_column(slot)?;
            let current = x[col];
            stamp_current(
                residual,
                jac,
                n,
                ground,
                [p, q, col],
                current,
                "unified capacitor KCL",
            )?;
            let dv = drop()?;
            match ctx.method {
                ResidualMethod::Initial => {
                    stamp_sum(
                        &mut residual[col],
                        finite(dv - initial, "unified capacitor initial residual")?,
                        "unified capacitor initial residual",
                    )?;
                    if p != ground {
                        stamp_sum(
                            jac.entry(col, p)?,
                            1.,
                            "unified capacitor initial constraint",
                        )?;
                    }
                    if q != ground {
                        stamp_sum(
                            jac.entry(col, q)?,
                            -1.,
                            "unified capacitor initial constraint",
                        )?;
                    }
                }
                ResidualMethod::Implicit(c) => {
                    // Both implicit methods use the same constitutive and Jacobian body.
                    stamp_sum(jac.entry(col, col)?, 1., "unified capacitor current term")?;
                    let (old, older) = if !c.is_bdf2() {
                        (
                            ctx.old.ok_or("P_SOLVE_MODE missing backward-Euler state")?,
                            None,
                        )
                    } else {
                        (
                            ctx.old.ok_or("P_SOLVE_MODE missing BDF2 state")?,
                            Some(ctx.older.ok_or("P_SOLVE_MODE missing second BDF2 state")?),
                        )
                    };
                    let old_drop = voltage_difference(
                        old,
                        p,
                        q,
                        ground,
                        "unified capacitor previous voltage",
                    )?;
                    let older_drop = older
                        .map(|older| {
                            voltage_difference(
                                older,
                                p,
                                q,
                                ground,
                                "unified capacitor older voltage",
                            )
                        })
                        .transpose()?;
                    let (a0, rate) = storage_rate(
                        ctx.method,
                        dv,
                        Some(old_drop),
                        older_drop,
                        "unified capacitor voltage rate",
                    )
                    .map_err(derivative_fault)?;
                    let cap_rate =
                        mul(value, rate, "unified capacitor current").map_err(derivative_fault)?;
                    stamp_sum(
                        &mut residual[col],
                        finite(current - cap_rate, "unified capacitor residual")?,
                        "unified capacitor residual",
                    )?;
                    let coefficient = coefficient(value, a0, "unified capacitor Jacobian")?;
                    if p != ground {
                        stamp_sum(
                            jac.entry(col, p)?,
                            -coefficient,
                            "unified capacitor Jacobian",
                        )?;
                    }
                    if q != ground {
                        stamp_sum(
                            jac.entry(col, q)?,
                            coefficient,
                            "unified capacitor Jacobian",
                        )?;
                    }
                }
                ResidualMethod::Event => {
                    // At a discontinuity, the capacitor voltage is
                    // continuous. Its new branch current is an
                    // algebraic unknown, not a differentiated state.
                    let old = ctx.old.ok_or("P_SOLVE_MODE missing switch-event state")?;
                    let old_drop =
                        voltage_difference(old, p, q, ground, "unified capacitor event voltage")?;
                    stamp_sum(
                        &mut residual[col],
                        finite(dv - old_drop, "unified capacitor event continuity")?,
                        "unified capacitor event continuity",
                    )?;
                    if p != ground {
                        stamp_sum(jac.entry(col, p)?, 1., "unified capacitor event law")?;
                    }
                    if q != ground {
                        stamp_sum(jac.entry(col, q)?, -1., "unified capacitor event law")?;
                    }
                }
                ResidualMethod::Static => {
                    return Err(
                        "P_SOLVE_MODE capacitor requires initial or transient equations".into(),
                    );
                }
            }
        }
        Device::Inductor { value, initial } => {
            let col = branch_current_column(slot)?;
            let current = x[col];
            stamp_current(
                residual,
                jac,
                n,
                ground,
                [p, q, col],
                current,
                "unified inductor KCL",
            )?;
            match ctx.method {
                ResidualMethod::Initial => {
                    stamp_sum(
                        &mut residual[col],
                        finite(current - initial, "unified inductor initial residual")?,
                        "unified inductor initial residual",
                    )?;
                    stamp_sum(
                        jac.entry(col, col)?,
                        1.,
                        "unified inductor initial constraint",
                    )?;
                }
                ResidualMethod::Implicit(_) => {
                    let old = ctx.old.ok_or("P_SOLVE_MODE missing transient state")?;
                    let older = ctx.older;
                    let (a0, rate) = storage_rate(
                        ctx.method,
                        current,
                        Some(old[col]),
                        older.map(|s| s[col]),
                        "unified inductor current rate",
                    )
                    .map_err(derivative_fault)?;
                    let dv = drop()?;
                    let back_emf =
                        mul(value, rate, "unified inductor voltage").map_err(derivative_fault)?;
                    stamp_sum(
                        &mut residual[col],
                        finite(dv - back_emf, "unified inductor residual")?,
                        "unified inductor residual",
                    )?;
                    if p != ground {
                        stamp_sum(jac.entry(col, p)?, 1., "unified inductor law")?;
                    }
                    if q != ground {
                        stamp_sum(jac.entry(col, q)?, -1., "unified inductor law")?;
                    }
                    stamp_sum(
                        jac.entry(col, col)?,
                        -coefficient(value, a0, "unified inductor Jacobian")?,
                        "unified inductor current term",
                    )?;
                }
                ResidualMethod::Event => {
                    // Inductor current is continuous at the event;
                    // its new voltage is an algebraic unknown.
                    let old = ctx.old.ok_or("P_SOLVE_MODE missing switch-event state")?;
                    stamp_sum(
                        &mut residual[col],
                        finite(current - old[col], "unified inductor event continuity")?,
                        "unified inductor event continuity",
                    )?;
                    stamp_sum(jac.entry(col, col)?, 1., "unified inductor event law")?;
                }
                ResidualMethod::Static => {
                    return Err(
                        "P_SOLVE_MODE inductor requires initial or transient equations".into(),
                    );
                }
            }
        }
        _ => return Err("P_MNA unsupported linear stamp".into()),
    }
    Ok(())
}
// Both frontends resolve the authentic current-bearing branch to a real
// dense column before invoking this one current-controlled stamp. No
// source-record lookup or nodal-current injection is performed here.
#[allow(clippy::too_many_arguments)]
fn current_controlled_stamp(
    [p, q]: [usize; 2],
    measured: usize,
    gain: f64,
    column: Option<usize>,
    x: &[f64],
    residual: &mut [Stamp],
    jac: &mut impl JacobianEntries,
    n: usize,
    ground: usize,
) -> Result<()> {
    if let Some(col) = column {
        stamp_current(
            residual,
            jac,
            n,
            ground,
            [p, q, col],
            x[col],
            "unified CCVS KCL",
        )?;
        let dv = voltage_difference(x, p, q, ground, "unified branch voltage")?;
        let control = mul(gain, x[measured], "unified CCVS gain")?;
        stamp_sum(
            &mut residual[col],
            finite(dv - control, "unified CCVS residual")?,
            "unified CCVS residual",
        )?;
        if p != ground {
            stamp_sum(jac.entry(col, p)?, 1., "unified CCVS law")?;
        }
        if q != ground {
            stamp_sum(jac.entry(col, q)?, -1., "unified CCVS law")?;
        }
        stamp_sum(jac.entry(col, measured)?, -gain, "unified CCVS law")?;
    } else {
        let current = mul(gain, x[measured], "unified CCCS current")?;
        if p != ground {
            stamp_sum(&mut residual[p], current, "unified CCCS KCL")?;
            stamp_sum(jac.entry(p, measured)?, gain, "unified CCCS law")?;
        }
        if q != ground {
            stamp_sum(&mut residual[q], -current, "unified CCCS KCL")?;
            stamp_sum(jac.entry(q, measured)?, -gain, "unified CCCS law")?;
        }
    }
    Ok(())
}
fn terminal_contacts<E>(
    terminals: [usize; 2],
    ground: usize,
    mut visit: impl FnMut(usize, f64) -> std::result::Result<(), E>,
) -> std::result::Result<(), E> {
    for (terminal, sign) in [(terminals[0], 1.), (terminals[1], -1.)] {
        if terminal != ground {
            visit(terminal, sign)?;
        }
    }
    Ok(())
}
fn cross_contacts<E>(
    rows: [usize; 2],
    cols: [usize; 2],
    ground: usize,
    mut visit: impl FnMut(usize, usize, f64) -> std::result::Result<(), E>,
) -> std::result::Result<(), E> {
    terminal_contacts(rows, ground, |row, s| {
        terminal_contacts(cols, ground, |col, t| visit(row, col, s * t))
    })
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeMnaDeviceKind {
    Resistor,
    Voltage,
    Current,
    Vccs,
    Capacitor,
    Inductor,
    Diode,
    Vcvs,
    Cccs,
    Ccvs,
    Conductance,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeMnaDeviceKind {
    pub(crate) fn from_tag(tag: u64) -> Option<Self> {
        Some(match tag {
            0 => Self::Resistor,
            1 => Self::Voltage,
            2 => Self::Current,
            3 => Self::Vccs,
            4 => Self::Capacitor,
            5 => Self::Inductor,
            6 => Self::Diode,
            7 => Self::Vcvs,
            8 => Self::Cccs,
            9 => Self::Ccvs,
            10 => Self::Conductance,
            _ => return None,
        })
    }
    pub(crate) fn parameter_arity(self) -> usize {
        if self == Self::Diode || self.is_storage() {
            2
        } else {
            1
        }
    }
    pub(crate) fn has_voltage_branch(self) -> bool {
        matches!(self, Self::Voltage | Self::Vcvs | Self::Ccvs)
    }
    pub(crate) fn has_branch(self) -> bool {
        self.has_voltage_branch() || self.is_storage()
    }
    pub(crate) fn is_storage(self) -> bool {
        matches!(self, Self::Capacitor | Self::Inductor)
    }
    pub(crate) fn has_sense(self) -> bool {
        matches!(self, Self::Vccs | Self::Vcvs)
    }
    pub(crate) fn has_branch_sense(self) -> bool {
        matches!(self, Self::Cccs | Self::Ccvs)
    }
    pub(crate) fn contacts<E>(
        self,
        terminals: [usize; 2],
        sense: [usize; 2],
        measured: usize,
        branch: usize,
        ground: usize,
        mut visit: impl FnMut(usize, usize) -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        match self {
            Self::Resistor | Self::Diode | Self::Conductance => {
                cross_contacts(terminals, terminals, ground, |row, col, _| visit(row, col))
            }
            Self::Current => Ok(()),
            Self::Voltage | Self::Capacitor | Self::Inductor | Self::Vcvs | Self::Ccvs => {
                terminal_contacts(terminals, ground, |terminal, _| visit(terminal, branch))?;
                terminal_contacts(terminals, ground, |terminal, _| visit(branch, terminal))?;
                if self.is_storage() {
                    visit(branch, branch)?;
                }
                if self == Self::Vcvs {
                    terminal_contacts(sense, ground, |terminal, _| visit(branch, terminal))?;
                }
                if self == Self::Ccvs {
                    visit(branch, measured)?;
                }
                Ok(())
            }
            Self::Cccs => terminal_contacts(terminals, ground, |row, _| visit(row, measured)),
            Self::Vccs => cross_contacts(terminals, sense, ground, |row, col, _| visit(row, col)),
        }
    }
}

/// Author-order branch ordinal goes directly into the actual current-bearing
/// suffix. Ground is a terminal sentinel and is *not* a branch ordinal.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_measured_branch_column(
    nodes: usize,
    unknowns: usize,
    ordinal: u64,
) -> Option<usize> {
    nodes
        .checked_add(usize::try_from(ordinal).ok()?)
        .filter(|&col| col < unknowns)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy)]
struct ScaledF64 {
    mantissa: f64,
    exponent: i32,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl ScaledF64 {
    fn from_positive(x: f64) -> Option<Self> {
        if !x.is_finite() || x <= 0. {
            return None;
        }
        let bits = x.to_bits();
        let exponent = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1u64 << 52) - 1);
        if exponent == 0 {
            let high = 63 - fraction.leading_zeros();
            let significand = fraction << (52 - high);
            Some(Self {
                mantissa: f64::from_bits((1023u64 << 52) | (significand & ((1u64 << 52) - 1))),
                exponent: high as i32 - 1074,
            })
        } else {
            Some(Self {
                mantissa: f64::from_bits((1023u64 << 52) | fraction),
                exponent: exponent - 1023,
            })
        }
    }
    fn multiply(self, other: Self) -> Option<Self> {
        let mut m = self.mantissa * other.mantissa;
        let mut e = self.exponent.checked_add(other.exponent)?;
        if m >= 2. {
            m *= 0.5;
            e = e.checked_add(1)?;
        }
        Some(Self {
            mantissa: m,
            exponent: e,
        })
    }
    fn divide(self, other: Self) -> Option<Self> {
        let mut m = self.mantissa / other.mantissa;
        let mut e = self.exponent.checked_sub(other.exponent)?;
        if m < 1. {
            m *= 2.;
            e = e.checked_sub(1)?;
        } else if m >= 2. {
            m *= 0.5;
            e = e.checked_add(1)?;
        }
        Some(Self {
            mantissa: m,
            exponent: e,
        })
    }
    fn to_f64(self) -> Option<f64> {
        if !(1.0..2.0).contains(&self.mantissa) || self.exponent > 1023 {
            return None;
        }
        let frac = self.mantissa.to_bits() & ((1u64 << 52) - 1);
        if self.exponent >= -1022 {
            return Some(f64::from_bits(((self.exponent + 1023) as u64) << 52 | frac));
        }
        if self.exponent < -1075 {
            return Some(0.);
        }
        let shift = (-1022 - self.exponent) as u32;
        let sig = (1u64 << 52) | frac;
        let q = sig >> shift;
        let remainder = sig & ((1u64 << shift) - 1);
        let half = 1u64 << (shift - 1);
        let rounded = q + u64::from(remainder > half || (remainder == half && q & 1 != 0));
        Some(f64::from_bits(rounded))
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeDiodeLawError {
    VoltageDifferenceOverflow,
    BiasQuotientArithmetic,
    BiasQuotientErasure,
    ExponentialScaleArithmetic,
    CurrentArithmetic,
    CurrentErasure,
    DerivativeArithmetic,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
fn scaled_exponential(hi: f64, lo: f64) -> Option<ScaledF64> {
    let direct = (-500.0..=500.0).contains(&hi);
    let a = (if direct { hi } else { hi / 8. }).exp();
    let b = lo.exp();
    if !a.is_normal() || a <= 0. || !b.is_normal() || b <= 0. {
        return None;
    }
    let mut z = ScaledF64::from_positive(a)?;
    if !direct {
        for _ in 0..3 {
            z = z.multiply(z)?;
        }
    }
    z.multiply(ScaledF64::from_positive(b)?)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_diode_law(
    vp: f64,
    vq: f64,
    is: f64,
    nvt: f64,
) -> std::result::Result<(f64, f64), NativeDiodeLawError> {
    use NativeDiodeLawError as E;
    let dv = terminal_drop(vp, vq);
    if !dv.0.is_finite() || !dv.1.is_finite() {
        return Err(E::VoltageDifferenceOverflow);
    }
    let sat = ScaledF64::from_positive(is).ok_or(E::CurrentArithmetic)?;
    let vt = ScaledF64::from_positive(nvt).ok_or(E::DerivativeArithmetic)?;
    let zero = dv.0 == 0. && dv.1 == 0.;
    let (hi, lo) = if zero {
        (0., 0.)
    } else {
        let h = dv.0 / nvt;
        if !h.is_finite() {
            return Err(E::BiasQuotientArithmetic);
        }
        let l = ((-h).fused_add(nvt, dv.0) + dv.1) / nvt;
        if !l.is_finite() {
            return Err(E::BiasQuotientArithmetic);
        }
        if h == 0. && l == 0. {
            return Err(E::BiasQuotientErasure);
        }
        let q = if h != 0. { h } else { l };
        let v = if dv.0 != 0. { dv.0 } else { dv.1 };
        if q.is_sign_negative() != v.is_sign_negative() {
            return Err(E::BiasQuotientArithmetic);
        }
        (h, l)
    };
    let exp = if zero {
        ScaledF64 {
            mantissa: 1.,
            exponent: 0,
        }
    } else {
        scaled_exponential(hi, lo).ok_or(E::ExponentialScaleArithmetic)?
    };
    let current = if zero {
        0.
    } else if hi < 1. {
        let a = hi.exp_m1();
        let b = hi.exp();
        let c = lo.exp_m1();
        let e = b.fused_add(c, a);
        if !a.is_finite() || !b.is_finite() || !c.is_finite() || !e.is_finite() {
            return Err(E::CurrentArithmetic);
        }
        let y = ScaledF64::from_positive(e.abs()).ok_or(E::CurrentErasure)?;
        let mag = sat
            .multiply(y)
            .and_then(ScaledF64::to_f64)
            .ok_or(E::CurrentArithmetic)?;
        mag.copysign(e)
    } else {
        let a = (-hi).exp_m1();
        let b = (-hi).exp();
        let c = (-lo).exp_m1();
        let e = -b.fused_add(c, a);
        if !a.is_finite() || !b.is_finite() || !c.is_finite() || !(0. < e && e <= 1.) {
            return Err(E::CurrentArithmetic);
        }
        sat.multiply(exp)
            .and_then(|v| v.multiply(ScaledF64::from_positive(e)?))
            .and_then(ScaledF64::to_f64)
            .ok_or(E::CurrentArithmetic)?
    };
    if !zero && (current == 0. || current.is_sign_negative() != dv.0.is_sign_negative()) {
        return Err(E::CurrentErasure);
    }
    let g = sat
        .divide(vt)
        .and_then(|v| v.multiply(exp))
        .and_then(ScaledF64::to_f64)
        .filter(|v| *v > 0.)
        .ok_or(E::DerivativeArithmetic)?;
    Ok((current, g))
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_diode_voltage(x: &[f64], node: usize, ground: usize) -> f64 {
    voltage_at(x, node, ground)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_diode_stamp(
    terminals: [usize; 2],
    ground: usize,
    current: f64,
    conductance: f64,
    residual: &mut [Stamp],
    jac: &mut impl JacobianEntries,
) -> Result<()> {
    terminal_contacts(terminals, ground, |node, sign| {
        stamp_sum(&mut residual[node], sign * current, "unified diode KCL")
    })?;
    stamp_conductance(
        jac,
        residual.len(),
        ground,
        terminals[0],
        terminals[1],
        conductance,
        "unified diode Jacobian",
    )
}
// Actual scalar role includes caller readings/current, compensated bias,
// both factors/exp, exponentiation and final significand conversion.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) const NATIVE_DIODE_ROLE_BYTES: usize = std::mem::size_of::<[f64; 16]>()
    + std::mem::size_of::<[ScaledF64; 6]>()
    + std::mem::size_of::<[u64; 8]>()
    + std::mem::size_of::<NativeDiodeLawError>()
    + std::mem::size_of::<[usize; 8]>();
// G10 adds only a scalar payload; the widest pre-existing Device payload
// is Sinusoid's five binary64 fields, with a small enum discriminant.
// Use actual Rust layout/alignment rather than a target-specific byte count.
#[cfg(feature = "runtime-scalable-value-experimental")]
const _: () = {
    use std::mem::size_of;
    assert!(size_of::<Device>() == size_of::<(Sinusoid, u8)>());
    assert!(size_of::<Slot<'static>>() == size_of::<(&str, [usize; 3], Device, Option<usize>)>());

    // Common passive stamp owns one actual Slot at the native call boundary;
    // the rest of its arguments are borrowed values and two scalar indices.
    // The supplied Jacobian implementation is Sized, hence its reference
    // is thin. The voltage-drop closure captures four borrows and is dead
    // before the implicit-tail arithmetic. These are disjoint maxima.
    let base = size_of::<Slot<'static>>()
        + size_of::<&Slot<'static>>()
        + size_of::<&ResidualEvaluation<'static>>()
        + size_of::<&[f64]>()
        + size_of::<&mut [Stamp]>()
        + size_of::<&mut ()>()
        + size_of::<[usize; 4]>(); // n, ground, actual p/q
    let drop = base
        + size_of::<[&usize; 3]>()
        + size_of::<&&[f64]>()
        + size_of::<[f64; 3]>() // parameter, coefficient, difference
        + size_of::<&str>()
        + size_of::<Result<f64>>();
    let tail = base
        + size_of::<[f64; 12]>() // parameter,g,dv,current,a,b,hi,lo,rem,tail,two products
        + size_of::<&str>()
        + size_of::<std::result::Result<(), LinearStampFault>>();
    let tail_write = base
        + size_of::<[f64; 6]>() // coefficient,current,tail,sign and sum intermediates
        + size_of::<std::array::IntoIter<(usize, f64), 2>>()
        + size_of::<&str>()
        + size_of::<std::result::Result<(), LinearStampFault>>();
    assert!(drop <= NATIVE_DIODE_ROLE_BYTES);
    assert!(tail <= NATIVE_DIODE_ROLE_BYTES);
    assert!(tail_write <= NATIVE_DIODE_ROLE_BYTES);
};
#[cfg(feature = "runtime-scalable-value-experimental")]
fn native_linear_slot(
    kind: u64,
    from: usize,
    to: usize,
    sense: [usize; 2],
    parameter: f64,
    initial: Option<f64>,
    column: Option<usize>,
) -> Result<Slot<'static>> {
    let device = match (NativeMnaDeviceKind::from_tag(kind), kind, initial) {
        (Some(NativeMnaDeviceKind::Resistor), _, None) => Device::Resistor(parameter),
        (Some(NativeMnaDeviceKind::Conductance), _, None) => Device::Conductance(parameter),
        (Some(NativeMnaDeviceKind::Voltage), _, None) => Device::Voltage(parameter),
        (Some(NativeMnaDeviceKind::Current), _, None) => Device::Current(parameter),
        (Some(NativeMnaDeviceKind::Vccs), _, None) => Device::Vccs {
            sense,
            gain: parameter,
        },
        (Some(NativeMnaDeviceKind::Vcvs), _, None) => Device::Vcvs {
            sense,
            gain: parameter,
        },
        (Some(NativeMnaDeviceKind::Capacitor), _, Some(initial)) => Device::Capacitor {
            value: parameter,
            initial,
        },
        (Some(NativeMnaDeviceKind::Inductor), _, Some(initial)) => Device::Inductor {
            value: parameter,
            initial,
        },
        _ => return Err("P_MNA unsupported native linear kind".into()),
    };
    let slot = Slot {
        label: "native-record",
        ports: [from, to, 0],
        device,
        col: column,
    };
    Ok(slot)
}
/// One typed native record at the shared residual/Jacobian boundary.
/// The actual parameter may later be an authenticated endpoint source value.
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy)]
pub(crate) struct NativeMnaDevice {
    pub(crate) kind: u64,
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) sense: [usize; 2],
    pub(crate) measured: Option<usize>,
    pub(crate) parameter: f64,
    pub(crate) initial: Option<f64>,
    pub(crate) column: Option<usize>,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_mna_stamp(
    device: NativeMnaDevice,
    evaluation: &ResidualEvaluation<'_>,
    x: &[f64],
    residual: &mut [Stamp],
    jac: &mut impl JacobianEntries,
    ground: usize,
) -> std::result::Result<(), LinearStampFault> {
    if matches!(device.kind, 8 | 9) {
        let measured = device
            .measured
            .filter(|&col| col >= ground && col < x.len())
            .ok_or_else(|| "P_MNA invalid native current-control column".to_string())?;
        let column = match (device.kind, device.column) {
            (8, None) => None,
            (9, Some(c)) if c >= ground && c < x.len() => Some(c),
            _ => {
                return Err("P_MNA invalid native controlled output column"
                    .to_string()
                    .into());
            }
        };
        return current_controlled_stamp(
            [device.from, device.to],
            measured,
            device.parameter,
            column,
            x,
            residual,
            jac,
            x.len(),
            ground,
        )
        .map_err(Into::into);
    }
    let slot = native_linear_slot(
        device.kind,
        device.from,
        device.to,
        device.sense,
        device.parameter,
        device.initial,
        device.column,
    )?;
    linear_stamp(&slot, evaluation, x, residual, jac, x.len(), ground)
}
#[derive(Clone, Copy)]
pub(crate) enum LinearPowerClass {
    Resistor,
    Independent,
    Controlled,
}
fn linear_reading(
    slot: &Slot<'_>,
    x: &[f64],
    ground: usize,
    dv: f64,
) -> Result<(f64, f64, LinearPowerClass)> {
    let (current, power, class) = match slot.device {
        Device::Resistor(r) => {
            let i = finite(dv / r, "unified measured resistor current")?;
            let p = mul(dv, i, "unified measured resistor power")?;
            (i, p, LinearPowerClass::Resistor)
        }
        Device::Conductance(g) => {
            let i = mul(dv, g, "unified measured conductance current")?;
            let p = mul(dv, i, "unified measured conductance power")?;
            (i, p, LinearPowerClass::Resistor)
        }
        Device::Voltage(_) | Device::Sine(_) => {
            let col = slot
                .col
                .ok_or_else(|| format!("P_MNA {}: missing branch current column", slot.label))?;
            let i = x[col];
            let p = mul(dv, i, "unified measured source power")?;
            (i, p, LinearPowerClass::Independent)
        }
        Device::Current(i) => {
            let p = mul(dv, i, "unified measured current-source power")?;
            (i, p, LinearPowerClass::Independent)
        }
        Device::Vccs {
            sense: [sp, sq],
            gain,
        } => {
            let sensed = voltage_difference(x, sp, sq, ground, "unified measured VCCS control")?;
            let i = mul(gain, sensed, "unified measured VCCS current")?;
            let p = mul(dv, i, "unified controlled source power")?;
            (i, p, LinearPowerClass::Controlled)
        }
        Device::Vcvs { .. } => {
            let current = x[branch_current_column(slot)?];
            let power = mul(dv, current, "unified controlled source power")?;
            (current, power, LinearPowerClass::Controlled)
        }
        _ => return Err("P_MNA unsupported linear reading".into()),
    };
    Ok((current, power, class))
}
#[derive(Clone, Copy)]
enum StorageClass {
    Capacitor,
    Inductor,
}

impl StorageClass {
    fn power_label(self) -> &'static str {
        match self {
            Self::Capacitor => "unified capacitor power",
            Self::Inductor => "unified inductor power",
        }
    }

    fn energy_label(self) -> &'static str {
        match self {
            Self::Capacitor => "unified capacitor stored energy",
            Self::Inductor => "unified inductor stored energy",
        }
    }
}

struct StorageReading {
    class: StorageClass,
    current: f64,
    power: f64,
    state: f64,
    value: f64,
}

impl StorageReading {
    fn stored_energy(&self) -> Result<f64> {
        self.stored_energy_with_half(|| 0.5 * self.value)
    }
    fn stored_energy_with_half(&self, half: impl FnOnce() -> f64) -> Result<f64> {
        let label = self.class.energy_label();
        let squared = mul(self.state, self.state, label)?;
        mul(half(), squared, label)
    }
}

// One shared actual storage reading: capacitor voltage or inductor current
// is the stored state; the branch current and instantaneous power are separate.
fn storage_reading(slot: &Slot<'_>, x: &[f64], dv: f64) -> Result<StorageReading> {
    let col = branch_current_column(slot)?;
    let current = x[col];
    let (class, value, state, power_label) = match slot.device {
        Device::Capacitor { value, .. } => (
            StorageClass::Capacitor,
            value,
            dv,
            "unified capacitor instantaneous power",
        ),
        Device::Inductor { value, .. } => (
            StorageClass::Inductor,
            value,
            current,
            "unified inductor instantaneous power",
        ),
        _ => return Err("P_MNA unsupported storage reading".into()),
    };
    let power = mul(dv, current, power_label)?;
    Ok(StorageReading {
        class,
        current,
        power,
        state,
        value,
    })
}

#[cfg(feature = "runtime-scalable-value-experimental")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn native_linear_reading(
    kind: u64,
    from: usize,
    to: usize,
    sense: [usize; 2],
    parameter: f64,
    column: Option<usize>,
    x: &[f64],
    ground: usize,
) -> Result<(f64, f64, LinearPowerClass)> {
    let slot = native_linear_slot(kind, from, to, sense, parameter, None, column)?;
    let dv = voltage_difference(x, from, to, ground, "unified measured branch voltage")?;
    linear_reading(&slot, x, ground, dv)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) struct NativeRlcReading {
    pub(crate) voltage: f64,
    pub(crate) current: f64,
    pub(crate) power: f64,
    pub(crate) stored: Option<f64>,
}
// Packed physical acceptance uses the same ideal unloaded-sense law as
// the native linear diagnostic. The signed power is measured at the output.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_controlled_reading(
    from: usize,
    to: usize,
    sense: [usize; 2],
    parameter: f64,
    x: &[f64],
    ground: usize,
) -> Result<NativeRlcReading> {
    let slot = native_linear_slot(3, from, to, sense, parameter, None, None)?;
    let voltage = voltage_difference(x, from, to, ground, "unified measured branch voltage")?;
    let (current, power, _) = linear_reading(&slot, x, ground, voltage)?;
    Ok(NativeRlcReading {
        voltage,
        current,
        power,
        stored: None,
    })
}

fn current_controlled_power(
    voltage: f64,
    x: &[f64],
    measured: usize,
    gain: f64,
    column: Option<usize>,
) -> Result<(f64, f64)> {
    let current = if let Some(col) = column {
        x[col]
    } else {
        mul(gain, x[measured], "unified measured CCCS current")?
    };
    let power = mul(voltage, current, "unified controlled source power")?;
    Ok((current, power))
}

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn native_current_controlled_reading(
    from: usize,
    to: usize,
    measured: usize,
    gain: f64,
    column: Option<usize>,
    x: &[f64],
    ground: usize,
) -> Result<NativeRlcReading> {
    let voltage = voltage_difference(x, from, to, ground, "unified measured branch voltage")?;
    let (current, power) = current_controlled_power(voltage, x, measured, gain, column)?;
    Ok(NativeRlcReading {
        voltage,
        current,
        power,
        stored: None,
    })
}

/// VCVS measures its genuine branch current, not gain times sense voltage.
#[cfg(feature = "runtime-scalable-value-experimental")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn native_vcvs_reading(
    from: usize,
    to: usize,
    sense: [usize; 2],
    gain: f64,
    column: Option<usize>,
    x: &[f64],
    ground: usize,
) -> Result<NativeRlcReading> {
    let slot = native_linear_slot(7, from, to, sense, gain, None, column)?;
    let voltage = voltage_difference(x, from, to, ground, "unified measured branch voltage")?;
    let (current, power, _) = linear_reading(&slot, x, ground, voltage)?;
    Ok(NativeRlcReading {
        voltage,
        current,
        power,
        stored: None,
    })
}

// Actual controlled-only reading call: helper arguments plus the largest
// disjoint slot construction, voltage/sense arithmetic, or result phase.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) const NATIVE_CONTROLLED_READING_ROLE_BYTES: usize = {
    use std::mem::size_of;
    let args =
        3 * size_of::<usize>() + size_of::<[usize; 2]>() + size_of::<f64>() + size_of::<&[f64]>();
    let construct = size_of::<u64>()
        + 2 * size_of::<usize>()
        + size_of::<[usize; 2]>()
        + size_of::<f64>()
        + size_of::<Option<f64>>()
        + size_of::<Option<usize>>()
        + size_of::<Result<Slot<'static>>>()
        + size_of::<Device>();
    let voltage = size_of::<&[f64]>()
        + 3 * size_of::<usize>()
        + size_of::<&str>()
        + size_of::<Result<f64>>()
        + 2 * size_of::<f64>();
    let arithmetic = size_of::<Slot<'static>>() + size_of::<f64>() // slot and output voltage
        + size_of::<&Slot<'static>>() + size_of::<&[f64]>() + size_of::<usize>()
        + size_of::<f64>() // linear_reading's dv
        + 2 * size_of::<usize>() + size_of::<f64>() // actual sense ports and gain
        + 2 * size_of::<f64>() // live sensed difference and current
        + voltage + size_of::<Result<(f64,f64,LinearPowerClass)>>();
    let output = size_of::<Slot<'static>>()
        + size_of::<f64>()
        + size_of::<(f64, f64, LinearPowerClass)>()
        + size_of::<Result<NativeRlcReading>>();
    let measured = if arithmetic > output {
        arithmetic
    } else {
        output
    };
    args + if construct > measured {
        construct
    } else {
        measured
    }
};

// VCVS call adds an actual Option<usize> branch-column argument. Its
// shared branch-power reading avoids the VCCS sense arithmetic and uses
// the same slot/construction/output maxima.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) const NATIVE_VCVS_READING_ROLE_BYTES: usize =
    NATIVE_CONTROLLED_READING_ROLE_BYTES + std::mem::size_of::<Option<usize>>();
// Direct passive reading is one existing native_rlc_reading call followed
// by the shared physical-device KCL/power/energy path. Its argument and
// construction/reading/output phases fit the previously charged VCVS
// reading maximum; no additional scope, field, or tariff is needed.
#[cfg(feature = "runtime-scalable-value-experimental")]
const _: () = {
    use std::mem::size_of;
    let args = size_of::<u64>()
        + 3 * size_of::<usize>()
        + 2 * size_of::<f64>()
        + size_of::<Option<usize>>()
        + size_of::<&[f64]>();
    let construct = size_of::<u64>()
        + 2 * size_of::<usize>()
        + size_of::<[usize; 2]>()
        + size_of::<f64>()
        + size_of::<Option<f64>>()
        + size_of::<Option<usize>>()
        + size_of::<Result<Slot<'static>>>()
        + size_of::<Device>();
    let drop = size_of::<Slot<'static>>()
        + size_of::<&[f64]>()
        + 3 * size_of::<usize>()
        + size_of::<&str>()
        + size_of::<Result<f64>>()
        + 2 * size_of::<f64>();
    let arithmetic = size_of::<Slot<'static>>()
        + size_of::<f64>() // outer voltage
        + size_of::<&Slot<'static>>()
        + size_of::<&[f64]>()
        + size_of::<usize>()
        + size_of::<[f64; 4]>() // dv,g,i,p in linear_reading
        + size_of::<&str>()
        + size_of::<Result<f64>>()
        + size_of::<Result<(f64, f64, LinearPowerClass)>>();
    let output = size_of::<Slot<'static>>()
        + size_of::<f64>()
        + size_of::<(f64, f64, LinearPowerClass)>()
        + size_of::<Result<NativeRlcReading>>();
    assert!(args + construct <= NATIVE_VCVS_READING_ROLE_BYTES);
    assert!(args + drop <= NATIVE_VCVS_READING_ROLE_BYTES);
    assert!(args + arithmetic <= NATIVE_VCVS_READING_ROLE_BYTES);
    assert!(args + output <= NATIVE_VCVS_READING_ROLE_BYTES);
};
// Actual current-controlled reading: call carries one measured-column
// usize instead of the voltage-sense pair; no intermediate Slot or
// voltage-sense difference is constructed, so the existing VCVS role
// bounds the real argument/arithmetic/result phases.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) const NATIVE_CURRENT_CONTROLLED_READING_ROLE_BYTES: usize =
    NATIVE_VCVS_READING_ROLE_BYTES;

#[cfg(feature = "runtime-scalable-value-experimental")]
#[allow(clippy::too_many_arguments)]
pub(crate) fn native_rlc_reading(
    kind: u64,
    from: usize,
    to: usize,
    parameter: f64,
    initial: f64,
    column: Option<usize>,
    x: &[f64],
    ground: usize,
) -> Result<NativeRlcReading> {
    let slot = native_linear_slot(
        kind,
        from,
        to,
        [ground, ground],
        parameter,
        if matches!(kind, 4 | 5) {
            Some(initial)
        } else {
            None
        },
        column,
    )?;
    let voltage = voltage_difference(x, from, to, ground, "unified measured branch voltage")?;
    if matches!(kind, 4 | 5) {
        let r = storage_reading(&slot, x, voltage)?;
        // Native strict mode also guards the half coefficient before the
        // original shared stored-energy operation.
        let half = mul(0.5, parameter, "native storage half coefficient")?;
        let stored = r.stored_energy_with_half(|| half)?;
        return Ok(NativeRlcReading {
            voltage,
            current: r.current,
            power: r.power,
            stored: Some(stored),
        });
    }
    let (current, power, _) = linear_reading(&slot, x, ground, voltage)?;
    if kind == 0 && voltage != 0. && current == 0. {
        return Err("P_NUMERIC unified measured resistor current underflows".into());
    }
    Ok(NativeRlcReading {
        voltage,
        current,
        power,
        stored: None,
    })
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn upper_stamp_sum(a: f64, b: f64) -> f64 {
    let Two(sum, rem) = Two::sum(a, b);
    if rem > 0. { sum.next_up() } else { sum }
}
fn stamp_current(
    residual: &mut [Stamp],
    jacobian: &mut impl JacobianEntries,
    dim: usize,
    ground: usize,
    [from, to, col]: [usize; 3],
    current: f64,
    what: &str,
) -> Result<()> {
    debug_assert_eq!(dim, jacobian.dimension());
    terminal_contacts([from, to], ground, |row, sign| {
        stamp_sum(
            &mut residual[row],
            if sign > 0. { current } else { -current },
            what,
        )?;
        stamp_sum(jacobian.entry(row, col)?, sign, what)
    })
}

fn stamp_conductance(
    jacobian: &mut impl JacobianEntries,
    dim: usize,
    ground: usize,
    from: usize,
    to: usize,
    g: f64,
    what: &str,
) -> Result<()> {
    debug_assert_eq!(dim, jacobian.dimension());
    cross_contacts([from, to], [from, to], ground, |row, col, sign| {
        stamp_sum(jacobian.entry(row, col)?, sign * g, what)
    })
}

fn voltage_at(state: &[f64], node: usize, ground: usize) -> f64 {
    if node == ground { 0. } else { state[node] }
}

fn voltage_difference(
    state: &[f64],
    from: usize,
    to: usize,
    ground: usize,
    what: &str,
) -> Result<f64> {
    finite(
        voltage_at(state, from, ground) - voltage_at(state, to, ground),
        what,
    )
}

/// Derivative of a scalar storage state and the coefficient of its new value.
/// `y` is a capacitor voltage or inductor current. The history is the actual
/// physical state, not an unrelated MNA branch-current unknown.
fn storage_rate(
    method: ResidualMethod,
    y: f64,
    previous: Option<f64>,
    older: Option<f64>,
    what: &str,
) -> Result<(f64, f64)> {
    match method {
        ResidualMethod::Implicit(c) if !c.is_bdf2() => {
            let old = previous.ok_or("P_SOLVE_MODE missing backward-Euler history")?;
            let delta = finite(y - old, what)?;
            Ok((c.a0, mul(c.inv_h, delta, what)?))
        }
        ResidualMethod::Implicit(c) => {
            let ImplicitDiscretization {
                inv_h, a0, an, ap, ..
            } = c;
            let old = previous.ok_or("P_SOLVE_MODE missing BDF2 history")?;
            let old2 = older.ok_or("P_SOLVE_MODE missing second BDF2 history")?;
            // Coefficients were constructed once in the canonical implicit object.
            // Equivalent variable-step weights applied to first differences;
            // large common state offsets no longer enter the three products.
            // Carry rounding remainders for the differences, products and
            // their sum; no change to the Jacobian or stopping inequalities.
            let two_sum = |a: f64, b: f64| -> Result<(f64, f64)> {
                let sum = finite(a + b, what)?;
                let v = finite(sum - a, what)?;
                Ok((sum, finite((a - (sum - v)) + (b - v), what)?))
            };
            let (dn, en) = two_sum(y, -old)?;
            let (dp, ep) = two_sum(old, -old2)?;
            let pn = mul(an, dn, what)?;
            let pp = mul(ap, dp, what)?;
            let (sum, tail) = two_sum(pn, pp)?;
            let en = finite(an.fused_add(dn, -pn) + an * en, what)?;
            let ep = finite(ap.fused_add(dp, -pp) + ap * ep, what)?;
            let tail = finite(tail + finite(en + ep, what)?, what)?;
            let scaled_head = mul(inv_h, sum, what)?;
            let scaled_tail = finite(inv_h.fused_add(sum, -scaled_head) + inv_h * tail, what)?;
            let rate = finite(scaled_head + scaled_tail, what)?;
            Ok((a0, rate))
        }
        ResidualMethod::Static | ResidualMethod::Initial | ResidualMethod::Event => {
            Err(format!("P_SOLVE_MODE {what} needs a transient method"))
        }
    }
}

fn terminals(model: &Physics) -> Result<BTreeMap<&str, usize>> {
    let ground = model
        .ground
        .as_deref()
        .ok_or("P_GROUND missing electrical reference")?;
    if model.timing.is_none() {
        return Err("P_TIME missing time declaration".into());
    }
    if model.nodes.is_empty() {
        return Err("P_LIMIT need at least one non-reference node".into());
    }
    if model.nodes.contains(ground) {
        return Err(format!("P_ID ground {ground} is also declared as a node"));
    }
    let mut map = model
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), i))
        .collect::<BTreeMap<_, _>>();
    let n = map.len();
    map.insert(ground, n);
    Ok(map)
}

/// Validate declared addresses, independent-source and MNA budgets.
pub(super) fn validate(model: &Physics) -> Result<()> {
    if !model.unified {
        return Err("P_VERSION unified validation is only defined for ruat-physics 2".into());
    }
    if model.sparse.is_some() || model.dae_be {
        return Err("P_SYNTAX version 2 has no legacy analysis selector".into());
    }
    let map = terminals(model)?;
    let (step, end) = model.timing.ok_or("P_TIME missing time declaration")?;
    let mut total = model.branches.len();
    let mut independent = 0;
    let mut current_unknowns = 0;
    let mut transitions_total = 0usize;
    let port = |label: &str, names: &[&str], distinct: bool| -> Result<()> {
        for n in names {
            if !map.contains_key(n) {
                return Err(format!("P_PORT {label}: unknown electrical terminal {n}"));
            }
        }
        if distinct
            && names
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != names.len()
        {
            return Err(format!("P_PORT {label}: identical electrical terminals"));
        }
        Ok(())
    };
    for (label, b) in &model.branches {
        port(label, &[b.from.as_str(), b.to.as_str()], true)?;
        match b.device {
            Element::V(_) | Element::Sine(_) => {
                independent += 1;
                current_unknowns += 1;
            }
            Element::I(_) | Element::CurrentSine(_) => {
                independent += 1;
            }
            Element::C { .. } | Element::L { .. } => current_unknowns += 1,
            Element::R(_) => (),
        }
    }
    if independent > SOURCE_LIMIT {
        return Err(format!(
            "P_LIMIT at most {SOURCE_LIMIT} independent sources"
        ));
    }
    for (label, probe) in &model.sensors {
        port(
            label,
            &[probe.ends[0].as_str(), probe.ends[1].as_str()],
            true,
        )?;
        if probe.is_current() {
            current_unknowns += 1;
        }
    }
    total += model.sensors.len();
    for (label, control) in &model.controls {
        // Each terminal pair must be distinct on its own. Sharing a node
        // between the output and the sensing port (ground is the usual
        // case) is a normal controlled-source connection.
        port(
            label,
            &[control.out[0].as_str(), control.out[1].as_str()],
            true,
        )?;
        match &control.law {
            Law::Vcvs(sense) => {
                port(label, &[sense[0].as_str(), sense[1].as_str()], true)?;
                current_unknowns += 1;
            }
            Law::Vccs(sense) => {
                port(label, &[sense[0].as_str(), sense[1].as_str()], true)?;
            }
            Law::Ccvs(meter) => {
                if !model
                    .sensors
                    .get(meter)
                    .is_some_and(super::sensor::Probe::is_current)
                {
                    return Err(format!(
                        "P_CURRENT_CONTROL_REFERENCE {label}: {meter} is not a declared current-sensor"
                    ));
                }
                current_unknowns += 1;
            }
            Law::Cccs(meter) => {
                if !model
                    .sensors
                    .get(meter)
                    .is_some_and(super::sensor::Probe::is_current)
                {
                    return Err(format!(
                        "P_CURRENT_CONTROL_REFERENCE {label}: {meter} is not a declared current-sensor"
                    ));
                }
            }
        }
    }
    total += model.controls.len();
    let mut event_times = Vec::new();
    for (label, state) in &model.switches {
        port(
            label,
            &[state.ends[0].as_str(), state.ends[1].as_str()],
            true,
        )?;
        if state.is_scheduled() {
            current_unknowns += 1;
            for change in state.transitions() {
                transitions_total = transitions_total
                    .checked_add(1)
                    .ok_or("P_LIMIT scheduled switch transition budget overflow")?;
                if change.at > end {
                    return Err(format!(
                        "P_SWITCH_SCHEDULE {label}: transition at {:.17e} s lies after simulation end {end:.17e} s",
                        change.at
                    ));
                }
                event_times.push(change.at);
            }
        } else if state.is_closed() {
            current_unknowns += 1;
        }
    }
    if transitions_total > super::switch::EVENTS_LIMIT {
        return Err(format!(
            "P_LIMIT at most {} scheduled switch transitions",
            super::switch::EVENTS_LIMIT
        ));
    }
    event_times.sort_by(f64::total_cmp);
    event_times.dedup();
    total += model.switches.len();
    for (label, d) in &model.diodes {
        port(label, &[d.ends[0].as_str(), d.ends[1].as_str()], true)?;
        total += 1;
    }
    for (label, d) in &model.bjts {
        port(
            label,
            &[d.ends[0].as_str(), d.ends[1].as_str(), d.ends[2].as_str()],
            true,
        )?;
        total += 1;
    }
    if total > super::BRANCH_LIMIT {
        return Err(format!("P_LIMIT at most {} branches", super::BRANCH_LIMIT));
    }
    let dim = model
        .nodes
        .len()
        .checked_add(current_unknowns)
        .ok_or("P_LIMIT unified MNA dimension overflow")?;
    if dim > 128 {
        return Err("P_LIMIT unified MNA dimension exceeds 128".into());
    }
    // Retain the explicit source sampling guard of version 1: aliasing a
    // sinusoid is refused rather than hidden behind a particular integrator.
    for (label, branch) in &model.branches {
        if let Element::Sine(wave) | Element::CurrentSine(wave) = branch.device {
            let omega = wave.harmonics()[1].0;
            let phase_step = finite(step * omega, "unified sinusoidal output phase step")?;
            if phase_step > 0.05 {
                return Err(format!(
                    "P_AC_STEP {label}: actual output step exceeds 0.05 radians of source phase"
                ));
            }
        }
    }
    // A node's potential is defined by a path of voltage-constraining
    // elements to the chosen reference. Open switches and voltage sensors do
    // not conduct; nor does the output of an ideal current source. Reject an
    // underdetermined common mode before Newton can mistake an unconstrained
    // node for an arbitrary initial guess of zero volts.
    let ground = model
        .ground
        .as_deref()
        .ok_or("P_GROUND missing electrical reference")?;
    // Inspect the initial topology and the right-continuous topology after
    // every event. An open scheduled switch may not conceal a floating node
    // during any interval; closing may not create an invalid final topology.
    let mut checkpoints = vec![0.0];
    checkpoints.extend(event_times);
    for &checkpoint in &checkpoints {
        let mut adjacent = vec![Vec::new(); map.len()];
        let mut connect = |left: &str, right: &str| -> Result<()> {
            let (Some(&a), Some(&b)) = (map.get(left), map.get(right)) else {
                return Err(format!(
                    "P_PORT unknown electrical terminal {left} / {right}"
                ));
            };
            adjacent[a].push(b);
            adjacent[b].push(a);
            Ok(())
        };
        for b in model.branches.values() {
            if !matches!(b.device, Element::I(_) | Element::CurrentSine(_)) {
                connect(&b.from, &b.to)?;
            }
        }
        for probe in model.sensors.values() {
            if probe.is_current() {
                connect(&probe.ends[0], &probe.ends[1])?;
            }
        }
        for control in model.controls.values() {
            if matches!(control.law, Law::Vcvs(_) | Law::Ccvs(_)) {
                connect(&control.out[0], &control.out[1])?;
            }
            // A voltage-dependent law can observe the common-mode shift of an
            // otherwise isolated group via its control voltage difference.
            // Sensor ports do not carry current. This necessary observability
            // test is *not* proof of solvability; actual stamps must have rank.
            if control.gain != 0.
                && let Law::Vccs(input) | Law::Vcvs(input) = &control.law
            {
                connect(&input[0], &input[1])?;
            }
        }
        for state in model.switches.values() {
            let closed = if state.is_scheduled() {
                state.closed_at(checkpoint, false)
            } else {
                state.is_closed()
            };
            if closed {
                connect(&state.ends[0], &state.ends[1])?;
            }
        }
        for (_, device) in &model.diodes {
            connect(&device.ends[0], &device.ends[1])?;
        }
        for (_, device) in &model.bjts {
            connect(&device.ends[0], &device.ends[1])?;
            connect(&device.ends[1], &device.ends[2])?;
        }
        let mut reached = vec![false; map.len()];
        let mut stack = vec![map[ground]];
        reached[map[ground]] = true;
        while let Some(node) = stack.pop() {
            for &next in &adjacent[node] {
                if !reached[next] {
                    reached[next] = true;
                    stack.push(next);
                }
            }
        }
        let floating = model
            .nodes
            .iter()
            .filter(|name| !reached[map[name.as_str()]])
            .map(String::as_str)
            .collect::<Vec<_>>();
        if !floating.is_empty() {
            return if checkpoint == 0. {
                Err(format!(
                    "P_FLOATING no voltage-reference path to {ground}: {}",
                    floating.join(", ")
                ))
            } else {
                Err(format!(
                    "P_FLOATING no voltage-reference path to {ground} at scheduled time {checkpoint:.17e} s: {}",
                    floating.join(", ")
                ))
            };
        }
    }
    if total == 0 {
        return Err("P_LIMIT need at least one electrical element".into());
    }
    Ok(())
}

impl<'a> Circuit<'a> {
    fn new(model: &'a Physics) -> Result<Self> {
        validate(model)?;
        let map = terminals(model)?;
        let n = model.nodes.len();
        let names = model
            .nodes
            .iter()
            .map(String::as_str)
            .chain(
                std::iter::once(
                    map.get_key_value(
                        model
                            .ground
                            .as_deref()
                            .ok_or("P_GROUND missing electrical reference")?,
                    )
                    .ok_or("P_GROUND missing electrical reference")?
                    .0,
                )
                .copied(),
            )
            .collect::<Vec<_>>();
        let at = |name: &str| {
            map.get(name)
                .copied()
                .ok_or_else(|| format!("P_PORT missing node {name}"))
        };
        let mut slots = Vec::with_capacity(super::BRANCH_LIMIT);
        let mut scheduled = Vec::new();
        let mut meters = BTreeMap::new();
        for (label, b) in &model.branches {
            let ports = [at(&b.from)?, at(&b.to)?, 0];
            let device = match b.device {
                Element::R(r) => Device::Resistor(r),
                Element::V(v) => Device::Voltage(v),
                Element::I(i) => Device::Current(i),
                Element::Sine(s) => Device::Sine(s),
                Element::CurrentSine(s) => Device::CurrentSine(s),
                Element::C { value, initial } => Device::Capacitor { value, initial },
                Element::L { value, initial } => Device::Inductor { value, initial },
            };
            slots.push(Slot {
                label,
                ports,
                device,
                col: None,
            });
        }
        for (label, probe) in &model.sensors {
            let device = if probe.is_current() {
                meters.insert(label.as_str(), slots.len());
                Device::CurrentSensor
            } else {
                Device::VoltageSensor
            };
            slots.push(Slot {
                label: label.as_str(),
                ports: [at(&probe.ends[0])?, at(&probe.ends[1])?, 0],
                device,
                col: None,
            });
        }
        for (label, c) in &model.controls {
            let device = match &c.law {
                Law::Vcvs(s) => Device::Vcvs {
                    sense: [at(&s[0])?, at(&s[1])?],
                    gain: c.gain,
                },
                Law::Vccs(s) => Device::Vccs {
                    sense: [at(&s[0])?, at(&s[1])?],
                    gain: c.gain,
                },
                Law::Ccvs(m) => Device::Ccvs {
                    meter: *meters
                        .get(m.as_str())
                        .ok_or("P_CURRENT_CONTROL_REFERENCE missing meter")?,
                    gain: c.gain,
                },
                Law::Cccs(m) => Device::Cccs {
                    meter: *meters
                        .get(m.as_str())
                        .ok_or("P_CURRENT_CONTROL_REFERENCE missing meter")?,
                    gain: c.gain,
                },
            };
            slots.push(Slot {
                label,
                ports: [at(&c.out[0])?, at(&c.out[1])?, 0],
                device,
                col: None,
            });
        }
        for (label, state) in &model.switches {
            let device = if state.is_scheduled() {
                let index = scheduled.len();
                scheduled.push(state);
                Device::ScheduledSwitch(index)
            } else if state.is_closed() {
                Device::Closed
            } else {
                Device::Open
            };
            slots.push(Slot {
                label,
                ports: [at(&state.ends[0])?, at(&state.ends[1])?, 0],
                device,
                col: None,
            });
        }
        for (index, (label, d)) in model.diodes.iter().enumerate() {
            slots.push(Slot {
                label,
                ports: [at(&d.ends[0])?, at(&d.ends[1])?, 0],
                device: Device::Diode(index),
                col: None,
            });
        }
        for (index, (label, d)) in model.bjts.iter().enumerate() {
            slots.push(Slot {
                label,
                ports: [at(&d.ends[0])?, at(&d.ends[1])?, at(&d.ends[2])?],
                device: Device::Npn(index),
                col: None,
            });
        }
        let mut next = n;
        for slot in &mut slots {
            if slot.device.has_current_unknown() {
                slot.col = Some(next);
                next += 1;
            }
        }
        if next > 128 {
            return Err("P_LIMIT unified MNA dimension exceeds 128".into());
        }
        Ok(Self {
            model,
            names,
            slots,
            events: {
                let mut events = scheduled
                    .iter()
                    .flat_map(|state| state.transitions().iter().map(|change| change.at))
                    .collect::<Vec<_>>();
                events.sort_by(f64::total_cmp);
                events.dedup();
                events
            },
            scheduled,
            dim: next,
        })
    }

    fn node_voltage(&self, x: &[f64], node: usize) -> f64 {
        voltage_at(x, node, self.names.len() - 1)
    }

    fn current_column(&self, slot: &Slot) -> Result<usize> {
        branch_current_column(slot)
    }

    fn meter_column(&self, slot_index: usize) -> Result<usize> {
        let slot = self
            .slots
            .get(slot_index)
            .ok_or("P_CURRENT_CONTROL_REFERENCE invalid meter")?;
        self.current_column(slot)
    }

    fn has_storage(&self) -> bool {
        self.slots
            .iter()
            .any(|s| matches!(s.device, Device::Capacitor { .. } | Device::Inductor { .. }))
    }

    fn nonlinear_present(&self) -> bool {
        self.slots
            .iter()
            .any(|s| matches!(s.device, Device::Diode(_) | Device::Npn(_)))
    }

    fn iteration_budget(&self) -> usize {
        self.model
            .diodes
            .iter()
            .map(|(_, d)| d.iterations)
            .chain(self.model.bjts.iter().map(|(_, d)| d.budget))
            .min()
            .unwrap_or(DEFAULT_ITERATIONS)
    }

    fn check_envelope(&self, x: &[f64]) -> Result<()> {
        if x.iter().any(|v| !v.is_finite()) {
            return Err("P_NUMERIC non-finite Newton trial".into());
        }
        for slot in &self.slots {
            match slot.device {
                Device::Diode(index) => {
                    let d = &self.model.diodes[index].1;
                    let v = terminal_drop(
                        self.node_voltage(x, slot.ports[0]),
                        self.node_voltage(x, slot.ports[1]),
                    );
                    if !diode_bias_in_envelope(v, d.scale) {
                        return Err("P_DIODE_DOMAIN trial bias lies outside the certified Shockley envelope".into());
                    }
                }
                Device::Npn(index) => {
                    let d = &self.model.bjts[index].1;
                    let [lo, hi] = [-200. * d.scale, 40. * d.scale];
                    let [c, b, e] = slot.ports.map(|i| self.node_voltage(x, i));
                    let [be, bc] = [b - e, b - c];
                    if !be.is_finite()
                        || !bc.is_finite()
                        || ![be, bc].iter().all(|v| (lo..=hi).contains(v))
                    {
                        return Err("P_BJT_DOMAIN trial bias lies outside the certified junction-voltage envelope".into());
                    }
                }
                _ => (),
            }
        }
        Ok(())
    }

    /// Reciprocal Ebers-Moll pin currents and derivatives with respect to
    /// (vbe, vbc). Pin order is collector, base, emitter.
    fn npn_currents(&self, index: usize, vbe: f64, vbc: f64) -> Result<([f64; 3], [[f64; 2]; 3])> {
        let d = &self.model.bjts[index].1;
        let x = finite(vbe / d.scale, "unified NPN forward exponent")?;
        let y = finite(vbc / d.scale, "unified NPN reverse exponent")?;
        let exp_x = finite(x.exp(), "unified NPN forward exponential")?;
        let exp_y = finite(y.exp(), "unified NPN reverse exponential")?;
        let (f, r) = if self.model.canonical_source_identity().is_some() {
            let f = mul(
                d.saturation,
                historical_exp::legacy_expm1(x)?,
                "unified NPN forward current",
            )?;
            let r = mul(
                d.saturation,
                historical_exp::legacy_expm1(y)?,
                "unified NPN reverse current",
            )?;
            (f, r)
        } else {
            let f = mul(d.saturation, x.exp_m1(), "unified NPN forward current")?;
            let r = mul(d.saturation, y.exp_m1(), "unified NPN reverse current")?;
            (f, r)
        };
        let gf = mul(
            d.saturation / d.scale,
            exp_x,
            "unified NPN forward conductance",
        )?;
        let gr = mul(
            d.saturation / d.scale,
            exp_y,
            "unified NPN reverse conductance",
        )?;
        let (af, ar) = (d.alpha[0], d.alpha[1]);
        let [invf, invr] = [af.recip(), ar.recip()];
        let bf = mul(invf - 1., f, "unified NPN forward base component")?;
        let br = mul(invr - 1., r, "unified NPN reverse base component")?;
        let ic = finite(
            f - mul(invr, r, "unified NPN reverse collector term")?,
            "unified NPN collector current",
        )?;
        let ib = finite(bf + br, "unified NPN base current")?;
        let ie = finite(
            r - mul(invf, f, "unified NPN forward emitter term")?,
            "unified NPN emitter current",
        )?;
        Ok((
            [ic, ib, ie],
            [
                [
                    gf,
                    mul(-invr, gr, "unified NPN collector reverse derivative")?,
                ],
                [
                    mul(invf - 1., gf, "unified NPN base forward derivative")?,
                    mul(invr - 1., gr, "unified NPN base reverse derivative")?,
                ],
                [
                    mul(-invf, gf, "unified NPN emitter forward derivative")?,
                    gr,
                ],
            ],
        ))
    }

    /// Evaluate the original circuit residual F(x)=0 and its Jacobian.
    fn evaluate(&self, ctx: &ResidualEvaluation, x: &[f64], counts: &mut Counts) -> Result<System> {
        self.evaluate_with(ctx, x, counts, || DenseStamps::new(self.dim))
    }

    fn evaluate_with<J: JacobianStamps>(
        &self,
        ctx: &ResidualEvaluation,
        x: &[f64],
        counts: &mut Counts,
        make_jac: impl FnOnce() -> Result<J>,
    ) -> Result<Assembled<J::Values>> {
        counts.evaluations = counts
            .evaluations
            .checked_add(1)
            .ok_or("P_LIMIT unified nonlinear evaluation budget exceeded")?;
        if counts.evaluations > MAX_EVALUATIONS {
            return Err("P_LIMIT unified nonlinear evaluation budget exceeded".into());
        }
        if x.len() != self.dim {
            return Err("P_NUMERIC unified state dimension mismatch".into());
        }
        self.check_envelope(x)?;
        let mut jac = make_jac()?;
        if jac.dimension() != self.dim {
            return Err("P_NUMERIC Jacobian stamp dimension mismatch".into());
        }
        let n = self.dim;
        let ground = self.names.len() - 1;
        let mut residual = vec![Stamp::default(); n];
        if matches!(ctx.method, ResidualMethod::Implicit(_)) {
            for row in &mut residual[..ground] {
                row.compensated_kcl = true;
            }
        }
        // On a diode terminal keep both the stamp additions' remainders
        // and the low limb of its current until the full signed KCL is assembled.
        for slot in self
            .slots
            .iter()
            .filter(|slot| matches!(slot.device, Device::Diode(_)))
        {
            for node in [slot.ports[0], slot.ports[1]] {
                if node != ground {
                    residual[node].compensated_kcl = true;
                }
            }
        }
        for slot in &self.slots {
            let [p, q, _] = slot.ports;
            let drop = || voltage_difference(x, p, q, ground, "unified branch voltage");
            match slot.device {
                Device::Resistor(_)
                | Device::Conductance(_)
                | Device::Voltage(_)
                | Device::Current(_)
                | Device::Vccs { .. }
                | Device::Vcvs { .. }
                | Device::Capacitor { .. }
                | Device::Inductor { .. } => {
                    linear_stamp(slot, ctx, x, &mut residual, &mut jac, n, ground)
                        .map_err(|e| e.message)?;
                }

                Device::CurrentSine(wave) => {
                    // Like a fixed current source this is an affine,
                    // time-varying KCL term: no extra branch-current unknown
                    // and no voltage-reference path are created.
                    let value = wave.at(ctx.time)?;
                    if p != ground {
                        stamp_sum(
                            &mut residual[p],
                            value,
                            "unified sinusoidal current-source KCL",
                        )?;
                    }
                    if q != ground {
                        stamp_sum(
                            &mut residual[q],
                            -value,
                            "unified sinusoidal current-source KCL",
                        )?;
                    }
                }
                Device::Sine(wave) => {
                    let col = self.current_column(slot)?;
                    stamp_current(
                        &mut residual,
                        &mut jac,
                        n,
                        ground,
                        [p, q, col],
                        x[col],
                        "unified sine-source KCL",
                    )?;
                    let dv = drop()?;
                    let value = wave.at(ctx.time)?;
                    stamp_sum(
                        &mut residual[col],
                        finite(dv - value, "unified sine-source residual")?,
                        "unified sine-source residual",
                    )?;
                    if p != ground {
                        stamp_sum(jac.entry(col, p)?, 1., "unified sine-source law")?;
                    }
                    if q != ground {
                        stamp_sum(jac.entry(col, q)?, -1., "unified sine-source law")?;
                    }
                }

                Device::Ccvs { meter, gain } => {
                    let col = self.current_column(slot)?;
                    let measured = self.meter_column(meter)?;
                    current_controlled_stamp(
                        [p, q],
                        measured,
                        gain,
                        Some(col),
                        x,
                        &mut residual,
                        &mut jac,
                        n,
                        ground,
                    )?;
                }
                Device::Cccs { meter, gain } => {
                    let measured = self.meter_column(meter)?;
                    current_controlled_stamp(
                        [p, q],
                        measured,
                        gain,
                        None,
                        x,
                        &mut residual,
                        &mut jac,
                        n,
                        ground,
                    )?;
                }
                Device::CurrentSensor | Device::Closed => {
                    let col = self.current_column(slot)?;
                    stamp_current(
                        &mut residual,
                        &mut jac,
                        n,
                        ground,
                        [p, q, col],
                        x[col],
                        "unified ideal branch KCL",
                    )?;
                    let dv = drop()?;
                    stamp_sum(&mut residual[col], dv, "unified ideal zero-volt branch law")?;
                    if p != ground {
                        stamp_sum(jac.entry(col, p)?, 1., "unified ideal zero-volt branch law")?;
                    }
                    if q != ground {
                        stamp_sum(
                            jac.entry(col, q)?,
                            -1.,
                            "unified ideal zero-volt branch law",
                        )?;
                    }
                }
                Device::Open | Device::VoltageSensor => (),
                Device::ScheduledSwitch(index) => {
                    let closed = self.scheduled[index].closed_at(ctx.time, ctx.left_limit);
                    let col = self.current_column(slot)?;
                    if closed {
                        stamp_current(
                            &mut residual,
                            &mut jac,
                            n,
                            ground,
                            [p, q, col],
                            x[col],
                            "unified scheduled-switch KCL",
                        )?;
                        let dv = drop()?;
                        stamp_sum(
                            &mut residual[col],
                            dv,
                            "unified scheduled-switch zero-volt law",
                        )?;
                        if p != ground {
                            stamp_sum(jac.entry(col, p)?, 1., "unified scheduled-switch law")?;
                        }
                        if q != ground {
                            stamp_sum(jac.entry(col, q)?, -1., "unified scheduled-switch law")?;
                        }
                    } else {
                        // Reserve the same branch-current column even while open.
                        stamp_sum(
                            &mut residual[col],
                            x[col],
                            "unified open scheduled-switch current constraint",
                        )?;
                        stamp_sum(
                            jac.entry(col, col)?,
                            1.,
                            "unified open scheduled-switch current constraint",
                        )?;
                    }
                }
                Device::Diode(index) => {
                    let (tag, d) = &self.model.diodes[index];
                    let bias = terminal_drop(self.node_voltage(x, p), self.node_voltage(x, q));
                    let (current, tail, g) = split_shockley(d, tag, bias)?;
                    for (node, sign) in [(p, 1.), (q, -1.)] {
                        if node != ground {
                            stamp_sum(&mut residual[node], sign * current, "unified diode KCL")?;
                            residual[node].signed_tail = finite(
                                residual[node].signed_tail + sign * tail,
                                "unified diode KCL tail",
                            )?;
                        }
                    }
                    stamp_conductance(&mut jac, n, ground, p, q, g, "unified diode Jacobian")?;
                }
                Device::Npn(index) => {
                    let [c, b, e] = slot.ports;
                    let [vc, vb, ve] = slot.ports.map(|i| self.node_voltage(x, i));
                    let (pins, derivatives) = self.npn_currents(index, vb - ve, vb - vc)?;
                    for (k, (terminal, current)) in [c, b, e].into_iter().zip(pins).enumerate() {
                        if terminal != ground {
                            stamp_sum(&mut residual[terminal], current, "unified NPN KCL")?;
                            // vbe = vb - ve and vbc = vb - vc. Differentiate
                            // each junction law with respect to both of its
                            // terminal voltage differences for every pin row.
                            for (derivative, positive, negative) in
                                [(derivatives[k][0], b, e), (derivatives[k][1], b, c)]
                            {
                                if positive != ground {
                                    stamp_sum(
                                        jac.entry(terminal, positive)?,
                                        derivative,
                                        "unified NPN Jacobian",
                                    )?;
                                }
                                if negative != ground {
                                    stamp_sum(
                                        jac.entry(terminal, negative)?,
                                        -derivative,
                                        "unified NPN Jacobian",
                                    )?;
                                }
                            }
                        }
                    }
                    let _ = (vc, ve);
                }
            }
        }
        // A physical zero and a vanished load are not interchangeable. Refuse
        // an assembly whose accumulated rounding error is material at its
        // represented row/entry scale, including when its rounded value is zero.
        let tol = 64. * (n as f64) * f64::EPSILON;
        let jac = jac.finish(tol)?;
        for row in &mut residual {
            row.finalize_residual()?;
        }
        let errors: Vec<_> = residual.iter().map(|v| v.error).collect();
        let residual: Vec<_> = residual.into_iter().map(|v| v.value).collect();
        let mut scale = vec![0.; n];
        for row in 0..n {
            let mut magnitude = J::row_scale(&jac, row, x)?;
            add(
                &mut magnitude,
                residual[row].abs(),
                "unified residual scale",
            )?;
            if errors[row] > tol * magnitude {
                return Err(format!(
                    "P_NUMERIC unresolved cancellation assembling unified equation {}",
                    row + 1
                ));
            }
            scale[row] = magnitude;
        }
        Ok(Assembled {
            jacobian: jac,
            residual,
            scale,
        })
    }

    fn assessment<J>(system: &Assembled<J>) -> (bool, f64, f64) {
        let mut converged = true;
        let mut merit = 0_f64;
        let mut diagnostic = 0_f64;
        for (residual, scale) in system.residual.iter().zip(&system.scale) {
            let error = residual.abs();
            let tolerance = 64. * system.residual.len() as f64 * f64::EPSILON * scale;
            if error > tolerance {
                converged = false;
            }
            merit = merit.max(error / (1. + scale));
            if error != 0. {
                diagnostic = diagnostic.max(if tolerance == 0. {
                    f64::INFINITY
                } else {
                    error / tolerance
                });
            }
        }
        (converged, merit, diagnostic)
    }

    fn normalized_sparse_matrix(
        &self,
        matrix: &BTreeMap<(usize, usize), f64>,
        rhs: &[f64],
        what: &str,
    ) -> Result<NormalizedSparse> {
        let n = self.dim;
        if rhs.len() != n || matrix.keys().any(|&(i, j)| i >= n || j >= n) {
            return Err("P_NUMERIC sparse Newton matrix dimension mismatch".into());
        }
        let mut entries = Vec::with_capacity(matrix.len());
        let mut b = Vec::with_capacity(n);
        for (row, &rhs) in rhs.iter().enumerate() {
            let iter = matrix.range((row, 0)..=(row, usize::MAX));
            let scale = iter.clone().fold(0_f64, |v, (_, &a)| v.max(a.abs()));
            if scale == 0. {
                return Err(format!(
                    "P_SOLVE_SINGULAR {what}: row {} has no circuit equation",
                    row + 1
                ));
            }
            for (&(i, j), &a) in iter {
                entries.push((i, j, normalized_value(a, scale, false)?));
            }
            b.push(normalized_value(rhs, scale, true)?);
        }
        Ok(NormalizedSparse { entries, b })
    }

    fn normalized_matrix(
        &self,
        matrix: &[f64],
        rhs: &[f64],
        what: &str,
    ) -> Result<(Vec<f64>, Vec<f64>)> {
        let n = self.dim;
        let mut aa = matrix.to_vec();
        let mut bb = rhs.to_vec();
        for row in 0..n {
            let mut scale = 0_f64;
            for col in 0..n {
                scale = scale.max(matrix[row * n + col].abs());
            }
            if scale == 0. {
                return Err(format!(
                    "P_SOLVE_SINGULAR {what}: row {} has no circuit equation",
                    row + 1
                ));
            }
            for col in 0..n {
                let k = row * n + col;
                aa[k] = normalized_value(matrix[k], scale, false)?;
            }
            bb[row] = normalized_value(rhs[row], scale, true)?;
        }
        Ok((aa, bb))
    }

    fn solve_linear(&self, matrix: &[f64], rhs: &[f64]) -> Result<Vec<f64>> {
        let (aa, bb) = self.normalized_matrix(matrix, rhs, "Newton Jacobian")?;
        Matrix::new(self.dim, self.dim, aa)?
            .solve(&Matrix::new(self.dim, 1, bb)?)
            .map(|m| m.values().to_vec())
            .map_err(|e| format!("P_SOLVE_SINGULAR {e}"))
    }

    /// For an affine singular system, inspect the augmented matrix so a
    /// parallel voltage-source conflict is distinguished from a floating
    /// node or an underdetermined ideal loop.
    fn linear_diagnostic(&self, system: &System, reason: &str) -> Result<String> {
        let n = self.dim;
        // At the origin residual = -b. Verify equal or opposite equations
        // using their original, unscaled coefficients: a representable
        // unequal RHS is inconsistent even when a large common DC bias would
        // obscure its difference in a tolerance-only augmented rank test.
        let rhs: Vec<_> = system.residual.iter().map(|v| -*v).collect();
        for (i, row) in system.jacobian.chunks_exact(n).enumerate() {
            if row.iter().all(|&v| v == 0.) && rhs[i] != 0. {
                return Ok(format!("P_SOLVE_RANK inconsistent constraints ({reason})"));
            }
            for (j, other) in system.jacobian.chunks_exact(n).take(i).enumerate() {
                if (row == other && rhs[i] != rhs[j])
                    || (row.iter().zip(other).all(|(&a, &b)| a == -b) && rhs[i] != -rhs[j])
                {
                    return Ok(format!("P_SOLVE_RANK inconsistent constraints ({reason})"));
                }
            }
        }
        let Ok((a, b)) = self.normalized_matrix(&system.jacobian, &rhs, "rank witness") else {
            return Ok(reason.to_owned());
        };
        match rank_witness(&a, &b, n)? {
            Some(cause) => Ok(format!("P_SOLVE_RANK {cause} ({reason})")),
            None => Ok(reason.to_owned()),
        }
    }

    fn correction(&self, system: &System, counts: &mut Counts) -> Result<Vec<f64>> {
        let absolute_rhs = system
            .residual
            .iter()
            .map(|value| -value)
            .collect::<Vec<_>>();
        let solve_work = self
            .dim
            .checked_mul(self.dim)
            .and_then(|value| value.checked_mul(self.dim))
            .ok_or("P_LIMIT unified implicit solve work budget exceeded")?;
        counts.work = counts
            .work
            .checked_add(solve_work)
            .ok_or("P_LIMIT unified implicit solve work budget exceeded")?;
        // Each Newton iteration solves a dense MNA system, so account
        // for the cubic factorization work before accepting it.
        if counts.work > MAX_WORK {
            return Err("P_LIMIT unified implicit solve work budget exceeded".into());
        }
        self.solve_linear(&system.jacobian, &absolute_rhs)
    }

    /// For affine F(x)=A x-b, F(0) supplies -b without subtracting
    /// nearly equal large iterates. Factor A even for b=0. Check original
    /// constitutive/KCL equations at the solution, relative to the scale of
    /// each equation; a previous-state guess is never an affine certificate.
    fn affine_state<B: NewtonBackend>(
        &self,
        ctx: &ResidualEvaluation,
        previous: &[f64],
        counts: &mut Counts,
        backend: &B,
    ) -> Result<Vec<f64>> {
        let zero = vec![0.; self.dim];
        let origin = backend.evaluate(self, ctx, &zero, counts)?;
        let x = match backend.correction(self, &origin, counts) {
            Ok(x) => x,
            Err(reason) if reason.starts_with("P_SOLVE_SINGULAR") => {
                return Err(backend.linear_diagnostic(self, &origin, &reason)?);
            }
            Err(reason) => return Err(reason),
        };
        let candidate = backend.evaluate(self, ctx, &x, counts)?;
        self.check_affine_residual(&origin, &candidate)?;
        counts.iterations += usize::from(x != previous);
        Ok(x)
    }

    fn check_affine_residual<J>(
        &self,
        origin: &Assembled<J>,
        candidate: &Assembled<J>,
    ) -> Result<()> {
        let threshold = 64. * (self.dim as f64) * f64::EPSILON;
        for (row, &r) in candidate.residual.iter().enumerate() {
            // max instead of sum avoids overflow. The two terms measure
            // |b| and a bound containing |A||x| at the accepted time/stamp.
            let scale = origin.residual[row].abs().max(candidate.scale[row]);
            if r.abs() > threshold * scale {
                return Err(format!(
                    "P_SOLVE_RESIDUAL affine row {} failed componentwise backward-error check",
                    row + 1
                ));
            }
        }
        Ok(())
    }

    fn newton<B: NewtonBackend>(
        &self,
        ctx: &ResidualEvaluation,
        start: Vec<f64>,
        budget: usize,
        counts: &mut Counts,
        backend: &B,
    ) -> Result<Vec<f64>> {
        if !self.nonlinear_present() {
            return self.affine_state(ctx, &start, counts, backend);
        }
        let mut x = start;
        let mut envelope: Vec<f64> = x.iter().map(|v| v.abs()).collect();
        let mut system = backend.evaluate(self, ctx, &x, counts)?;
        let mut used = 0;
        loop {
            let (converged, merit, diagnostic) = Self::assessment(&system);
            let delta = backend.correction(self, &system, counts)?;
            // Testing only a current residual can accept an arbitrarily wrong
            // voltage across a high impedance. Always factor the actual
            // Jacobian (even for an exactly zero RHS), then check the remaining
            // undamped correction in each unknown's own units.
            if converged
                && x.iter()
                    .zip(&delta)
                    .zip(&envelope)
                    .all(|((&value, &step), &seen)| {
                        step.abs() <= (64. * self.dim as f64 * f64::EPSILON) * value.abs().max(seen)
                    })
            {
                return Ok(x);
            }
            if used >= budget {
                let reason = format!(
                    "P_SOLVE_CONVERGENCE nonlinear iteration budget {budget} exhausted; scaled residual {diagnostic:.3e}"
                );
                return Err(reason);
            }
            let mut accepted = None;
            let mut damping = self.junction_step_limit(&x, &delta)?;
            for _ in 0..TRIALS {
                let y = x
                    .iter()
                    .zip(&delta)
                    .map(|(left, right)| left + damping * right)
                    .collect::<Vec<_>>();
                if let Ok(candidate) = backend.evaluate(self, ctx, &y, counts) {
                    let (done, next_merit, _) = Self::assessment(&candidate);
                    if done || next_merit <= merit * (1. - 1e-4 * damping) {
                        accepted = Some((y, candidate));
                        break;
                    }
                }
                counts.backtracks += 1;
                damping *= 0.5;
            }
            let (y, next) = accepted.ok_or_else(|| {
                format!("P_SOLVE_CONVERGENCE no residual-decreasing Newton step; scaled residual {diagnostic:.3e}")
            })?;
            for (seen, &v) in envelope.iter_mut().zip(&y) {
                *seen = seen.max(v.abs());
            }
            x = y;
            system = next;
            used += 1;
            counts.iterations += 1;
        }
    }

    /// Bound the first Newton trial so an exponential junction cannot jump
    /// from weak conduction to an arbitrarily large forward current. This is
    /// only a damping of the original Newton step: the residual, Jacobian and
    /// convergence certificate remain those of the unmodified circuit laws.
    fn junction_step_limit(&self, x: &[f64], delta: &[f64]) -> Result<f64> {
        let mut limit = 1.0_f64;
        let shift = |node: usize| if node == self.dim { 0. } else { delta[node] };
        let node_delta = |node: usize| -> f64 {
            if node >= self.names.len() - 1 {
                0.
            } else {
                shift(node)
            }
        };
        let restrict = |old: f64, step: f64, scale: f64, saturation: f64| -> f64 {
            if step <= 0. || !step.is_finite() {
                return 1.;
            }
            // SPICE's critical voltage: the forward bias where the junction's
            // incremental conductance overtakes its saturation-current scale.
            let critical = scale * (scale / (std::f64::consts::SQRT_2 * saturation)).ln();
            let ceiling = if old >= critical {
                old + 2. * scale
            } else {
                critical
            };
            if step <= (ceiling - old).max(0.) {
                1.
            } else {
                ((ceiling - old) / step).clamp(f64::MIN_POSITIVE, 1.)
            }
        };
        for slot in &self.slots {
            match slot.device {
                Device::Diode(index) => {
                    let d = &self.model.diodes[index].1;
                    let old =
                        self.node_voltage(x, slot.ports[0]) - self.node_voltage(x, slot.ports[1]);
                    let step = node_delta(slot.ports[0]) - node_delta(slot.ports[1]);
                    let allowed = restrict(old, step, d.scale, d.saturation);
                    limit = limit.min(allowed);
                }
                Device::Npn(index) => {
                    let d = &self.model.bjts[index].1;
                    let [c, b, e] = slot.ports;
                    let [vb, vc, ve] = [b, c, e].map(|i| self.node_voltage(x, i));
                    let [db, dc, de] = [b, c, e].map(node_delta);
                    let forward = restrict(vb - ve, db - de, d.scale, d.saturation);
                    let reverse = restrict(vb - vc, db - dc, d.scale, d.saturation);
                    limit = limit.min(forward).min(reverse);
                }
                _ => {}
            }
        }
        if !limit.is_finite() || limit <= 0. {
            return Err("P_NUMERIC invalid junction damping".into());
        }
        Ok(limit)
    }

    #[cfg(test)]
    fn initial_state(&self, time: f64, counts: &mut Counts) -> Result<Vec<f64>> {
        self.initial_state_with(time, counts, &DenseBackend)
    }

    fn initial_state_with<B: NewtonBackend>(
        &self,
        time: f64,
        counts: &mut Counts,
        backend: &B,
    ) -> Result<Vec<f64>> {
        let method = if self.has_storage() {
            ResidualMethod::Initial
        } else {
            ResidualMethod::Static
        };
        let ctx = ResidualEvaluation {
            time,
            method,
            old: None,
            older: None,
            left_limit: false,
        };
        self.newton(
            &ctx,
            self.initial_guess()?,
            self.iteration_budget(),
            counts,
            backend,
        )
    }

    /// Starting potentials for the nonlinear operating-point solve. The
    /// equations and convergence test are unchanged: only Newton's initial
    /// iterate moves from a zero-bias singularity to the forward junction
    /// knee. This is the standard diode initial guess and is also used for
    /// the base-emitter junction of a reciprocal NPN (collector and base at
    /// the same potential, emitter at reference).
    fn initial_guess(&self) -> Result<Vec<f64>> {
        let mut x = vec![0.; self.dim];
        if !self.nonlinear_present() {
            return Ok(x);
        }
        let ground = self.names.len() - 1;
        let critical = |scale: f64, saturation: f64| -> Result<f64> {
            finite(
                scale * (scale / (std::f64::consts::SQRT_2 * saturation)).ln(),
                "unified junction initial bias",
            )
        };
        for slot in &self.slots {
            match slot.device {
                Device::Diode(index) => {
                    let d = &self.model.diodes[index].1;
                    let bias = critical(d.scale, d.saturation)?;
                    if slot.ports[0] != ground {
                        x[slot.ports[0]] = bias;
                    }
                    if slot.ports[1] != ground {
                        x[slot.ports[1]] = 0.;
                    }
                }
                Device::Npn(index) => {
                    let d = &self.model.bjts[index].1;
                    let bias = critical(d.scale, d.saturation)?;
                    let [collector, base, emitter] = slot.ports;
                    if base != ground {
                        x[base] = bias;
                    }
                    if collector != ground {
                        x[collector] = bias;
                    }
                    if emitter != ground {
                        x[emitter] = 0.;
                    }
                }
                _ => {}
            }
        }
        Ok(x)
    }

    fn check_work(&self, steps: usize) -> Result<()> {
        let cube = self
            .dim
            .checked_mul(self.dim)
            .and_then(|v| v.checked_mul(self.dim))
            .ok_or("P_LIMIT unified implicit solve work budget exceeded")?;
        if steps > MAX_STEPS || steps.checked_mul(cube).is_none_or(|work| work > MAX_WORK) {
            return Err("P_LIMIT unified implicit solve work budget exceeded".into());
        }
        Ok(())
    }

    /// Physical readings and conservation audit at one accepted state.
    fn measure(&self, x: &[f64], time: f64, left_limit: bool) -> Result<Point> {
        let n = self.names.len() - 1;
        let mut point = Point {
            x: x.to_vec(),
            readings: vec![Reading::default(); self.slots.len()],
            bjt_pins: vec![[0.; 3]; self.model.bjts.len()],
            source_delivered: 0.,
            resistor_power: 0.,
            diode_power: 0.,
            bjt_power: 0.,
            controlled_power: 0.,
            ideal_power: 0.,
            capacitor_power: 0.,
            inductor_power: 0.,
            capacitor_stored: 0.,
            inductor_stored: 0.,
            balance: 0.,
            max_kcl: 0.,
        };
        let mut balances = vec![0.; n + 1];
        let mut total_power = 0.;
        let mut power_scale = 0.;
        let mut current_scale = 0.;
        for (index, slot) in self.slots.iter().enumerate() {
            let [p, q, _] = slot.ports;
            if let Device::Npn(bjt_index) = slot.device {
                let [c, b, e] = slot.ports;
                let [vc, vb, ve] = slot.ports.map(|i| self.node_voltage(x, i));
                let (pins, _) = self.npn_currents(bjt_index, vb - ve, vb - vc)?;
                let pc = mul(vc, pins[0], "unified NPN collector power")?;
                let pb = mul(vb, pins[1], "unified NPN base power")?;
                let pe = mul(ve, pins[2], "unified NPN emitter power")?;
                let total = finite(
                    finite(pc + pb, "unified NPN power")? + pe,
                    "unified NPN power",
                )?;
                self.validate_power_total(total, &mut point)?;
                add(&mut point.bjt_power, total, "unified BJT dissipation")?;
                for (node, current) in [(c, pins[0]), (b, pins[1]), (e, pins[2])] {
                    if node != n {
                        add(&mut balances[node], current, "unified NPN terminal KCL")?;
                        add(&mut current_scale, current.abs(), "unified current scale")?;
                    }
                }
                add(&mut total_power, total, "unified total absorbed power")?;
                add(&mut power_scale, total.abs(), "unified power scale")?;
                point.bjt_pins[bjt_index] = pins;
                let reading = Reading {
                    v: finite(vc - ve, "unified NPN vce")?,
                    i: pins[0],
                    p: total,
                };
                point.readings[index] = reading;
                continue;
            }
            let dv = voltage_difference(x, p, q, n, "unified measured branch voltage")?;
            let (current, power, ideal) = match slot.device {
                Device::Resistor(_)
                | Device::Conductance(_)
                | Device::Voltage(_)
                | Device::Sine(_)
                | Device::Current(_)
                | Device::Vccs { .. } => {
                    let (current, power, class) = linear_reading(slot, x, n, dv)?;
                    match class {
                        LinearPowerClass::Resistor => add(
                            &mut point.resistor_power,
                            power,
                            "unified resistor dissipation",
                        )?,
                        LinearPowerClass::Independent => add(
                            &mut point.source_delivered,
                            -power,
                            if matches!(slot.device, Device::Current(_)) {
                                "unified current-source delivered power"
                            } else {
                                "unified source delivered power"
                            },
                        )?,
                        LinearPowerClass::Controlled => add(
                            &mut point.controlled_power,
                            power,
                            "unified controlled source dissipation",
                        )?,
                    }
                    (current, power, false)
                }
                Device::CurrentSine(wave) => {
                    let current = wave.at(time)?;
                    let power = mul(
                        dv,
                        current,
                        "unified measured sinusoidal current-source power",
                    )?;
                    add(
                        &mut point.source_delivered,
                        -power,
                        "unified sinusoidal current-source delivered power",
                    )?;
                    (current, power, false)
                }
                Device::Capacitor { .. } | Device::Inductor { .. } => {
                    let measured = storage_reading(slot, x, dv)?;
                    let (power, stored) = match measured.class {
                        StorageClass::Capacitor => {
                            (&mut point.capacitor_power, &mut point.capacitor_stored)
                        }
                        StorageClass::Inductor => {
                            (&mut point.inductor_power, &mut point.inductor_stored)
                        }
                    };
                    add(power, measured.power, measured.class.power_label())?;
                    add(
                        stored,
                        measured.stored_energy()?,
                        measured.class.energy_label(),
                    )?;
                    (measured.current, measured.power, false)
                }
                Device::Vcvs { .. } | Device::Ccvs { .. } => {
                    let col = self.current_column(slot)?;
                    let current = x[col];
                    let power = mul(dv, current, "unified controlled source power")?;
                    add(
                        &mut point.controlled_power,
                        power,
                        "unified controlled source dissipation",
                    )?;
                    (current, power, false)
                }
                Device::Cccs { meter, gain } => {
                    let measured = self.meter_column(meter)?;
                    let (current, power) = current_controlled_power(dv, x, measured, gain, None)?;
                    add(
                        &mut point.controlled_power,
                        power,
                        "unified controlled source dissipation",
                    )?;
                    (current, power, false)
                }
                Device::CurrentSensor | Device::Closed => {
                    let col = self.current_column(slot)?;
                    let current = x[col];
                    let power = mul(dv, current, "unified ideal branch power")?;
                    add(&mut point.ideal_power, power, "unified ideal branch power")?;
                    (current, power, true)
                }
                Device::Open | Device::VoltageSensor => (0., 0., true),
                Device::ScheduledSwitch(index) => {
                    if self.scheduled[index].closed_at(time, left_limit) {
                        let col = self.current_column(slot)?;
                        let current = x[col];
                        let power = mul(dv, current, "unified scheduled-switch power")?;
                        add(
                            &mut point.ideal_power,
                            power,
                            "unified scheduled-switch ideal power",
                        )?;
                        (current, power, true)
                    } else {
                        (0., 0., true)
                    }
                }
                Device::Diode(index) => {
                    let (tag, d) = &self.model.diodes[index];
                    let bias = terminal_drop(self.node_voltage(x, p), self.node_voltage(x, q));
                    let (hi, lo, _) = split_shockley(d, tag, bias)?;
                    let current = finite(hi + lo, "unified diode current")?;
                    let power = mul(dv, current, "unified diode dissipation")?;
                    add(&mut point.diode_power, power, "unified diode dissipation")?;
                    (current, power, false)
                }
                Device::Npn(_) => unreachable!("NPN handled above"),
            };
            let _ = ideal;
            let reading = Reading {
                v: dv,
                i: current,
                p: power,
            };
            point.readings[index] = reading;
            if p != n {
                add(&mut balances[p], current, "unified terminal KCL")?;
            }
            if q != n {
                add(&mut balances[q], -current, "unified terminal KCL")?;
            }
            add(&mut total_power, power, "unified total absorbed power")?;
            add(&mut power_scale, power.abs(), "unified power scale")?;
            add(&mut current_scale, current.abs(), "unified current scale")?;
        }
        point.balance = total_power;
        point.max_kcl = balances
            .iter()
            .map(|value| value.abs())
            .fold(0_f64, f64::max);
        if point.max_kcl > 1e-10 + 1e-8 * current_scale {
            return Err(format!(
                "P_AUDIT KCL residual {:.3e} A exceeds the scaled bound",
                point.max_kcl
            ));
        }
        if point.balance.abs() > 1e-10 + 1e-8 * power_scale {
            return Err(format!(
                "P_AUDIT power balance residual {:.3e} W exceeds the scaled bound",
                point.balance
            ));
        }
        Ok(point)
    }

    /// Check a BJT's total absorbed power independently of the grounded-node
    /// convention. For a nonlinear reciprocal device the pin powers must be
    /// nonnegative up to roundoff; an upper bound is checked by the caller's
    /// total power tolerance.
    fn validate_power_total(&self, total: f64, _point: &mut Point) -> Result<()> {
        if !total.is_finite() {
            return Err("P_NUMERIC non-finite unified BJT power".into());
        }
        if total < 0. {
            return Err("P_BJT_RESIDUAL unified NPN dissipates negative power".into());
        }
        Ok(())
    }

    fn append_audit(&self, out: &mut String, time: f64, point: &Point) -> Result<()> {
        let n = self.names.len() - 1;
        for (node, label) in self.names.iter().enumerate().take(n) {
            let v = point.x[node];
            let _ = writeln!(out, "{time:.17e},node,{label},,,,{v:.17e},,,,,");
        }
        if out.len() > AUDIT_BYTES {
            return Err("P_LIMIT electrical audit byte budget exceeded".into());
        }
        for (slot, reading) in self.slots.iter().zip(&point.readings) {
            if out.len() > AUDIT_BYTES {
                return Err("P_LIMIT electrical audit byte budget exceeded".into());
            }
            let [p, qn, en] = slot.ports;
            let (a, b, terminal_e) = match slot.device {
                Device::Npn(_) => (self.names[p], self.names[qn], self.names[en]),
                _ => (self.names[p], self.names[qn], ""),
            };
            let (v_ce, vb, ia, ib, ic) = match slot.device {
                Device::Npn(index) => {
                    let pins = point.bjt_pins[index];
                    let vc = self.node_voltage(&point.x, p);
                    let ve = self.node_voltage(&point.x, en);
                    let vb = self.node_voltage(&point.x, qn);
                    (vc - ve, vb - ve, pins[0], pins[1], pins[2])
                }
                _ => (reading.v, 0., reading.i, 0., 0.),
            };
            writeln!(
                out,
                "{time:.17e},branch,{},{},{},{},{v_ce:.17e},{vb:.17e},{ia:.17e},{ib:.17e},{ic:.17e},{:.17e}",
                slot.label, a, b, terminal_e, reading.p
            )
            .map_err(|_| "P_LIMIT electrical audit string capacity exceeded")?;
        }
        Ok(())
    }

    fn final_json(
        &self,
        point: &Point,
        ledger: &Ledger,
        extrema: &Extrema,
        initial_storage: f64,
        samples: usize,
        stats: SolveStats<'_>,
    ) -> Result<String> {
        let n = self.names.len() - 1;
        let mut nodes = String::new();
        for (i, label) in self.names.iter().enumerate().take(n) {
            if !nodes.is_empty() {
                nodes.push(',');
            }
            write!(&mut nodes, "{}:{:.17e}", quote(label), point.x[i])
                .map_err(|_| "P_LIMIT electrical result string capacity exceeded")?;
        }
        let mut branches = String::new();
        for (slot, r) in self.slots.iter().zip(&point.readings) {
            if !branches.is_empty() {
                branches.push(',');
            }
            let (b_term, c_term) = match slot.device {
                Device::Npn(_) => (
                    quote(self.names[slot.ports[1]]),
                    quote(self.names[slot.ports[2]]),
                ),
                _ => (quote(self.names[slot.ports[1]]), "null".to_owned()),
            };
            let (voltage_key, current_key) = match slot.device {
                Device::Npn(_) => ("collector_emitter_voltage_v", "collector_current_a"),
                _ => ("voltage_v", "current_a"),
            };
            write!(
                &mut branches,
                r#"{}:{{"kind":{},"a":{},"b":{},"c":{},"{voltage_key}":{:.17e},"{current_key}":{:.17e},"power_w":{:.17e}}}"#,
                quote(slot.label), quote(slot.device.kind()),
                quote(self.names[slot.ports[0]]), b_term, c_term, r.v, r.i, r.p
            )
            .map_err(|_| "P_LIMIT electrical result string capacity exceeded")?;
        }
        let mut out = String::new();
        write!(
            &mut out,
            r#"{{"schema":1,"format":"ruat-physics 2","status":"unchecked","samples":{samples},"initial_stored_energy_j":{initial_storage:.17e},"final_stored_energy_j":{:.17e},"#
            , finite(point.capacitor_stored + point.inductor_stored, "unified final stored energy")?
        ).map_err(|_| "P_LIMIT electrical result string capacity exceeded")?;
        write!(
            &mut out,
            r#""energy_ledger_j":{{"source_delivered":{:.17e},"resistor_absorbed":{:.17e},"diode_absorbed":{:.17e},"bjt_absorbed":{:.17e},"controlled_absorbed":{:.17e},"ideal_absorbed":{:.17e},"capacitor_absorbed":{:.17e},"inductor_absorbed":{:.17e}}},"#,
            ledger.source, ledger.resistor, ledger.diode, ledger.bjt,
            ledger.controlled, ledger.ideal, ledger.capacitor_absorbed, ledger.inductor_absorbed
        ).map_err(|_| "P_LIMIT electrical result string capacity exceeded")?;
        let storage = finite(
            point.capacitor_stored + point.inductor_stored,
            "unified ledger final storage",
        )?;
        write!(
            &mut out,
            r#""energy_balance_defect_j":{:.17e},"max_kcl_a":{:.17e},"max_abs_power_balance_w":{:.17e},"max_abs_energy_defect_j":{:.17e},"final_voltages_v":{{{nodes}}},"final_branches":{{{branches}}},"#,
            ledger.balance(initial_storage, storage)?, extrema.kcl, extrema.power, extrema.energy_defect
        ).map_err(|_| "P_LIMIT electrical result string capacity exceeded")?;
        write!(
            &mut out,
            r#""solver":{{"method":"unified_mna","iterations":{},"backtracks":{},"evaluations":{},"backward_euler_steps":{},"bdf2_steps":{},"algebraic_samples":{},"switch_events":{},"switch_transitions":{}}}}}"#,
            stats.counts.iterations, stats.counts.backtracks, stats.counts.evaluations,
            stats.methods.backward_euler, stats.methods.bdf2, stats.methods.algebraic,
            stats.methods.switch_events, stats.methods.switch_transitions
        ).map_err(|_| "P_LIMIT electrical result string capacity exceeded")?;
        Ok(out)
    }
}

pub(super) fn run(model: &Physics) -> Result<PhysicsRun> {
    run_with(model, &DenseBackend)
}

pub(super) fn run_certified_small(model: &Physics) -> Result<PhysicsRun> {
    run_with(
        model,
        &SparseBackend {
            certify_only: true,
            exact_small: true,
            ..SparseBackend::ordered()
        },
    )
}
pub(super) fn run_certified(model: &Physics) -> Result<PhysicsRun> {
    run_with(
        model,
        &SparseBackend {
            certify_only: true,
            ..SparseBackend::ordered()
        },
    )
}
pub(super) fn run_original_trial(model: &Physics) -> Result<PhysicsRun> {
    run_with(
        model,
        &SparseBackend {
            original_trial: true,
            ..SparseBackend::ordered()
        },
    )
}
pub(super) fn run_sparse_experimental(model: &Physics) -> Result<PhysicsRun> {
    run_with(model, &SparseBackend::ordered())
}

pub(super) fn run_sparse_hyper_experimental(model: &Physics) -> Result<PhysicsRun> {
    run_with(model, &SparseBackend::with_hyper_md())
}

pub(super) fn run_sparse_free_experimental(model: &Physics) -> Result<PhysicsRun> {
    run_with(model, &SparseBackend::with_free_md())
}

pub(super) fn run_sparse_ordered_experimental(model: &Physics) -> Result<PhysicsRun> {
    run_with(model, &SparseBackend::with_rcm())
}

fn run_with<B: NewtonBackend>(model: &Physics, backend: &B) -> Result<PhysicsRun> {
    let circuit = Circuit::new(model)?;
    let (step, end) = model.timing.ok_or("P_TIME missing time declaration")?;
    let mut times = grid(step, end)?;
    // Publish each authored discontinuity as an explicit output boundary.
    // Event rows are right-continuous and leave source phases on the regular
    // declared grid. The solver can then both measure the left limit and make
    // the new topology visible without guessing at a bracketing interval.
    times.extend_from_slice(&circuit.events);
    times.sort_by(f64::total_cmp);
    times.dedup();
    if times.len() > crate::limits::SAMPLES {
        return Err("P_LIMIT electrical sample budget exceeded".into());
    }
    for pair in times.windows(2) {
        if pair[1] <= pair[0] {
            return Err("P_TIME output times are not strictly increasing".into());
        }
    }
    circuit.check_work(times.len().saturating_sub(1))?;
    if times
        .len()
        .saturating_mul(circuit.names.len() + circuit.slots.len())
        > AUDIT_ROWS
    {
        return Err("P_LIMIT electrical audit row budget exceeded".into());
    }
    for pair in times.windows(2) {
        if pair[1] <= pair[0] {
            return Err("P_TIME output times are not strictly increasing".into());
        }
    }
    let mut counts = Counts::default();
    let mut methods = Methods::default();
    let x0 = circuit.initial_state_with(times[0], &mut counts, backend)?;
    let mut previous = x0.clone();
    let mut older: Option<Vec<f64>> = None;
    let mut previous_h: Option<f64> = None;
    let mut ledger = Ledger::default();
    let mut extrema = Extrema::default();
    let mut samples = 0usize;
    let mut audit = String::from(AUDIT_HEADER);
    audit.reserve(
        times
            .len()
            .saturating_mul(circuit.names.len() + circuit.slots.len())
            .min(1024),
    );
    let mut previous_point = circuit.measure(&x0, times[0], false)?;
    let initial_storage = finite(
        previous_point.capacitor_stored + previous_point.inductor_stored,
        "unified initial stored energy",
    )?;
    let channel = |name: &str, unit: &str| Trace {
        name: name.into(),
        unit: unit.into(),
        values: Vec::with_capacity(times.len()),
    };
    let mut traces = vec![
        channel("P_source", "W"),
        channel("P_resistor", "W"),
        channel("P_diode", "W"),
        channel("P_bjt", "W"),
        channel("P_controlled", "W"),
        channel("P_storage", "W"),
        channel("E_source", "J"),
        channel("E_resistor", "J"),
        channel("E_diode", "J"),
        channel("E_bjt", "J"),
        channel("E_storage", "J"),
        channel("E_balance", "J"),
    ];
    let mut record = |time: f64,
                      point: &Point,
                      storage_change: f64,
                      defect: f64,
                      ledger: &Ledger|
     -> Result<()> {
        let storage_power = finite(
            point.capacitor_power + point.inductor_power,
            "unified storage power",
        )?;
        let values = [
            point.source_delivered,
            point.resistor_power,
            point.diode_power,
            point.bjt_power,
            point.controlled_power,
            storage_power,
            ledger.source,
            ledger.resistor,
            ledger.diode,
            ledger.bjt,
            storage_change,
            defect,
        ];
        for (trace, value) in traces.iter_mut().zip(values) {
            trace.values.push(finite(value, "unified waveform value")?);
        }
        circuit.append_audit(&mut audit, time, point)?;
        samples += 1;
        Ok(())
    };
    extrema.observe(&previous_point, 0.);
    record(times[0], &previous_point, 0., 0., &ledger)?;
    for (ordinal, &time) in times.iter().enumerate().skip(1) {
        let h = finite(time - times[ordinal - 1], "unified time step")?;
        if h <= 0. {
            return Err("P_TIME output times are not strictly increasing".into());
        }
        let inv_h = finite(h.recip(), "unified reciprocal time step")?;
        let is_event = circuit
            .events
            .binary_search_by(|&at| at.total_cmp(&time))
            .is_ok();
        let is_output = times.binary_search_by(|&at| at.total_cmp(&time)).is_ok();
        let (method, older_state) = if !circuit.has_storage() {
            (ResidualMethod::Static, None)
        } else if let (Some(last_h), Some(older_state)) = (previous_h, older.as_deref()) {
            // Variable-step BDF2 is used only for modest step ratios. A
            // sharp shortened sample/event interval and the first transient
            // step use backward Euler without altering accepted history.
            let r = finite(h / last_h, "unified transient step ratio")?;
            if (0.5..=1.5).contains(&r) {
                (
                    ResidualMethod::Implicit(ImplicitDiscretization::new(inv_h, Some(r))?),
                    Some(older_state),
                )
            } else {
                (
                    ResidualMethod::Implicit(ImplicitDiscretization::new(inv_h, None)?),
                    None,
                )
            }
        } else {
            (
                ResidualMethod::Implicit(ImplicitDiscretization::new(inv_h, None)?),
                None,
            )
        };
        match method {
            ResidualMethod::Implicit(c) if c.is_bdf2() => methods.bdf2 += 1,
            ResidualMethod::Implicit(_) => methods.backward_euler += 1,
            ResidualMethod::Static => methods.algebraic += 1,
            ResidualMethod::Initial | ResidualMethod::Event => {
                return Err("P_SOLVE_MODE invalid scheduled step method".into());
            }
        }
        // At an event arrival the old topology is integrated to the exact
        // event time first. Its readings supply the interval's left-limit
        // power and its storage state is the initial condition for switching.
        let ctx = ResidualEvaluation {
            time,
            method,
            old: Some(&previous),
            older: older_state,
            left_limit: is_event,
        };
        let step_state = circuit.newton(
            &ctx,
            previous.clone(),
            circuit.iteration_budget(),
            &mut counts,
            backend,
        )?;
        let step_point = circuit.measure(&step_state, time, is_event)?;
        ledger.accumulate(&previous_point, &step_point, h)?;
        let step_storage = finite(
            step_point.capacitor_stored + step_point.inductor_stored,
            "unified step stored energy",
        )?;
        let step_defect = ledger.balance(initial_storage, step_storage)?;
        extrema.observe(&step_point, step_defect);
        if is_event {
            // Right-continuous post-event algebraic state: V_C and I_L carry
            // over from the left limit; new switch currents are solved with
            // zero elapsed time and hence add no energy to the ledger.
            let switch_ctx = ResidualEvaluation {
                time,
                method: ResidualMethod::Event,
                old: Some(&step_state),
                older: None,
                left_limit: false,
            };
            let x = circuit.newton(
                &switch_ctx,
                step_state.clone(),
                circuit.iteration_budget(),
                &mut counts,
                backend,
            )?;
            let point = circuit.measure(&x, time, false)?;
            methods.switch_events += 1;
            let changes = circuit
                .scheduled
                .iter()
                .flat_map(|switch| switch.transitions())
                .filter(|change| change.at == time)
                .count();
            methods.switch_transitions = methods
                .switch_transitions
                .checked_add(changes)
                .ok_or("P_LIMIT scheduled switch transition count overflow")?;
            let final_storage = finite(
                point.capacitor_stored + point.inductor_stored,
                "unified event stored energy",
            )?;
            let defect = ledger.balance(initial_storage, final_storage)?;
            extrema.observe(&point, defect);
            if is_output {
                let storage_change = finite(
                    final_storage - initial_storage,
                    "unified storage energy change",
                )?;
                record(time, &point, storage_change, defect, &ledger)?;
            }
            previous = x;
            previous_point = point;
            // Switching invalidates the multistep history. The next step uses
            // backward Euler, then BDF2 resumes only when its history applies.
            previous_h = None;
            older = None;
        } else {
            if is_output {
                let storage_change = finite(
                    step_storage - initial_storage,
                    "unified storage energy change",
                )?;
                record(time, &step_point, storage_change, step_defect, &ledger)?;
            }
            older = Some(std::mem::replace(&mut previous, step_state));
            previous_point = step_point;
            previous_h = Some(h);
        }
    }
    if samples != times.len() {
        return Err("P_SOLVE_MODE missing scheduled output sample".into());
    }
    let point = previous_point;
    let mut json = circuit.final_json(
        &point,
        &ledger,
        &extrema,
        initial_storage,
        samples,
        SolveStats {
            counts: &counts,
            methods: &methods,
        },
    )?;
    if let Some(receipt) = backend.receipt(&counts) {
        // final_json emits one closed object. Dense output remains byte-for-byte unchanged.
        if json.pop() != Some('}') {
            return Err("P_OUTPUT invalid base result".into());
        }
        write!(json, r#","linear_backend":{receipt}}}"#)
            .map_err(|_| "P_LIMIT result capacity exceeded")?;
    }
    let waves = Waveforms::new(times, traces)?;
    Ok(PhysicsRun {
        waves,
        audit,
        json,
        canonical: false,
    })
}

#[cfg(test)]
mod shockley_quotient_trial {
    use super::*;
    #[test]
    fn signed_near_zero_domain_and_matched_slope() {
        let d = super::super::diode::Device::parse(
            "D",
            ["A", "G"],
            ["1e-12", "A"],
            ["0.026", "V"],
            None,
        )
        .unwrap();
        let (hi, lo, g) = split_shockley(&d, "D", terminal_drop(0., 0.)).unwrap();
        assert_eq!((hi, lo, g), (0., 0., d.saturation / d.scale));
        for v in [-200. * d.scale, 40. * d.scale] {
            assert!(split_shockley(&d, "D", terminal_drop(v, 0.)).is_ok());
        }
        for v in [
            (-200. * d.scale).next_down(),
            (40. * d.scale).next_up(),
            f64::NAN,
        ] {
            assert!(
                split_shockley(&d, "D", terminal_drop(v, 0.))
                    .unwrap_err()
                    .contains("P_DIODE_DOMAIN")
            );
        }
        assert!(
            split_shockley(&d, "D", terminal_drop(f64::from_bits(1), 0.))
                .unwrap_err()
                .contains("underflow")
        );
        for v in [-1e-20, 1e-20, -0.09, 0.18, 0.5728550473272007] {
            let (high, low, deriv) = split_shockley(&d, "D", terminal_drop(v, 0.)).unwrap();
            assert_eq!((high + low).is_sign_negative(), v.is_sign_negative());
            let h = 1e-7 * d.scale;
            let physical = |z| {
                let (a, b, _) = split_shockley(&d, "D", terminal_drop(z, 0.)).unwrap();
                a + b
            };
            let secant = (physical(v + h) - physical(v - h)) / (2. * h);
            assert!((deriv - secant).abs() <= 5e-8 * deriv);
        }
    }
}

#[cfg(test)]
mod two_limb_exp_reference {
    use super::*;
    #[test]
    fn two_limb_expm1_agrees_with_offline_high_precision_samples() {
        // Nearest two-limb mpmath (160-digit) values of expm1 at binary64 inputs.
        let cases: &[(f64, f64, f64)] = &[
            (-200.0, -1.0, 1.3838965267367376e-87),
            (-37.5, -1.0, 5.175555005801869e-17),
            (-1.0, -0.6321205588285577, -1.2428753672788363e-17),
            (
                -0.5000000000000001,
                -0.39346934028736663,
                -1.2486596965696457e-17,
            ),
            (-0.5, -0.3934693402873666, -6.593178415491414e-19),
            (-1e-24, -1e-24, 4.999999999999999e-49),
            (1e-24, 1e-24, 4.999999999999999e-49),
            (0.5, 0.6487212707001282, -4.731568479435833e-17),
            (
                0.5000000000000001,
                0.6487212707001283,
                2.4706844335178797e-17,
            ),
            (1.0, 1.7182818284590453, -7.747991575210629e-17),
            (20.0, 485165194.4097903, 4.880277289790406e-10),
            (21.93213786, 3349704130.741806, -2.0256178847419224e-07),
            (22.66793711, 6991333236.618384, -5.4335505469967306e-08),
            (40.0, 2.3538526683702e+17, -15.592100089250966),
        ];
        for &(x, h, l) in cases {
            let y = expm1_two(Two(x, 0.));
            let diff = y.plus(Two(-h, -l));
            assert!((diff.0 + diff.1).abs() <= h.abs() * 4e-29, "x={x}");
        }
    }
}

#[cfg(test)]
mod floating_terminal_precision {
    use super::*;
    #[test]
    fn exact_endpoint_difference_and_closed_rounded_voltage_bound() {
        let d = super::super::diode::Device::parse(
            "D",
            ["P", "N"],
            ["3e-12", "A"],
            ["0.125", "V"],
            None,
        )
        .unwrap();
        let e = 2.0_f64.powi(-52);
        for (vp, vq, sign) in [(32., e, -1.), (32., -e, 1.), (e, 32., 1.)] {
            let t = terminal_drop(vp, vq);
            assert_eq!(t.1, sign * e);
            let rev = terminal_drop(vq, vp);
            assert_eq!((rev.0, rev.1), (-t.0, -t.1));
        }
        for (v, small, ok) in [
            (5., e, true),
            (5., -e, false),
            (-25., e, false),
            (-25., -e, true),
        ] {
            assert_eq!(split_shockley(&d, "D", terminal_drop(v, small)).is_ok(), ok);
        }
        // Independently evaluated at 120 decimal digits from exact f64 inputs.
        let (h, l, g) = split_shockley(&d, "D", terminal_drop(4.875, 0.5 * e)).unwrap();
        assert_eq!(h, 259780.20127198103);
        assert!((l - -1.0612099624891199e-11).abs() < 1e-23);
        assert!((g - 2078241.6101758482).abs() <= 5e-10);
        assert!(split_shockley(&d, "D", terminal_drop(f64::MAX, -f64::MAX)).is_err());
    }
}

#[cfg(test)]
mod tiny_cell_certificate {
    use super::*;
    #[test]
    fn rejects_known_false_minimum_and_its_negation() {
        let d = super::super::diode::Device::parse(
            "D",
            ["P", "N"],
            ["3e-14", "A"],
            ["0.15", "V"],
            None,
        )
        .unwrap();
        let (p, q) = (1.235164114597e-311, -6e-323);
        for sign in [-1., 1.] {
            let dv = terminal_drop(p * sign, q * sign);
            let r = split_shockley(&d, "D", dv);
            assert!(r.is_err(), "midpoint guard did not refuse");
        }
        for zero in [-0., 0.] {
            let (a, b, g) = split_shockley(&d, "D", terminal_drop(zero, 0.)).unwrap();
            assert_eq!(a + b, 0.);
            assert_eq!(g, d.saturation / d.scale);
        }
        for v in [-1e-20, 1e-20, -0.05, 0.05] {
            let (a, b, _) = split_shockley(&d, "D", terminal_drop(v, 0.)).unwrap();
            assert_eq!((a + b).is_sign_negative(), v.is_sign_negative());
        }
    }
}

#[cfg(test)]
mod jacobian_stamping_contract {
    use super::*;

    fn compare(c: &Circuit, ctx: &ResidualEvaluation, x: &[f64]) -> usize {
        let mut dense_counts = Counts::default();
        let mut sparse_counts = Counts::default();
        let dense = c.evaluate(ctx, x, &mut dense_counts).unwrap();
        let sparse = c
            .evaluate_with(ctx, x, &mut sparse_counts, || {
                Ok(SparseStamps::new(c.dim, 2048))
            })
            .unwrap();
        assert_eq!(dense_counts.evaluations, 1);
        assert_eq!(sparse_counts.evaluations, 1);
        assert_eq!(
            dense
                .residual
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            sparse
                .residual
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            dense.scale.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            sparse.scale.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        );
        let mut nonzero = 0;
        for (k, &v) in dense.jacobian.iter().enumerate() {
            if v == 0. {
                assert!(!sparse.jacobian.contains_key(&(k / c.dim, k % c.dim)));
            } else {
                nonzero += 1;
                assert_eq!(
                    sparse.jacobian[&(k / c.dim, k % c.dim)].to_bits(),
                    v.to_bits()
                );
            }
        }
        assert_eq!(sparse.jacobian.len(), nonzero);
        let rhs: Vec<_> = dense.residual.iter().map(|&v| -v).collect();
        match (
            c.normalized_matrix(&dense.jacobian, &rhs, "test"),
            c.normalized_sparse_matrix(&sparse.jacobian, &rhs, "test"),
        ) {
            (Ok((a, b)), Ok(s)) => {
                let expected: Vec<_> = a
                    .into_iter()
                    .enumerate()
                    .filter_map(|(k, v)| (v != 0.).then_some((k / c.dim, k % c.dim, v.to_bits())))
                    .collect();
                let got: Vec<_> = s
                    .entries
                    .iter()
                    .map(|&(i, j, v)| (i, j, v.to_bits()))
                    .collect();
                assert_eq!(expected, got);
                assert_eq!(
                    b.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                    s.b.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                );
            }
            (Err(a), Err(b)) => assert_eq!(a, b),
            pair => panic!("dense/sparse normalization disagrees: {pair:?}"),
        }
        nonzero
    }

    #[test]
    fn same_device_stamps_for_initial_be_bdf_and_event() {
        let models = [
            include_str!("../../validation/fixtures/g2_mixed_m1/case.physics"),
            "ruat-physics 2\ntime 0.0003 s 0.006 s\nground G\nnode C\nnode A\ncapacitor C C G 1e-6 F 2 V\nresistor R C A 1000 ohm\nswitch Load A G schedule closed 1 ms open\n",
        ];
        for model in models {
            let p = Physics::parse(model).unwrap();
            let c = Circuit::new(&p).unwrap();
            let mut counts = Counts::default();
            let x = c.initial_state(0., &mut counts).unwrap();
            for (time, method, left_limit) in [
                (0., ResidualMethod::Initial, false),
                (
                    0.0001,
                    ResidualMethod::Implicit(ImplicitDiscretization::new(1e4, None).unwrap()),
                    false,
                ),
                (
                    0.0002,
                    ResidualMethod::Implicit(ImplicitDiscretization::new(1e4, Some(1.)).unwrap()),
                    false,
                ),
                (
                    0.001,
                    ResidualMethod::Implicit(ImplicitDiscretization::new(1e4, None).unwrap()),
                    true,
                ),
                (0.001, ResidualMethod::Event, false),
            ] {
                let ctx = ResidualEvaluation {
                    time,
                    method,
                    old: Some(&x),
                    older: Some(&x),
                    left_limit,
                };
                assert!(compare(&c, &ctx, &x) > 0);
            }
        }
    }

    #[test]
    fn same_device_stamps_for_static_bjt_and_current_control() {
        let models = [
            "ruat-physics 2\ntime 0.1 s 0.5 s\nground G\nnode S\nnode A\nnode X\ncurrent Feed G S 1 A\nresistor Up S A 4 ohm\nresistor Down A X 2 ohm\ncurrent-sensor Meter X G\ncurrent-controlled-current F G A Meter 0.5 1\n",
            "ruat-physics 2\ntime 0.1 s 0.3 s\nground G\nnode C\nnode B\nnode CC\nvoltage Collector CC G 5 V\nresistor RC CC C 100 ohm\ncurrent BIAS G B 10 uA\nbjt-npn Q C B G 1 pA 26 mV 0.99 1 0.5 1\n",
            "ruat-physics 2\ntime 0.0001 s 0.001 s\nground G\nnode S\nnode Y\nnode X\nnode O\nnode J\nvoltage-sine Drive S G 0.25 V 1 V 50 Hz -60 deg\nresistor Feed Y X 2 ohm\ncurrent-sensor Meter X G\ncurrent-controlled-voltage H S Y Meter -1 ohm\nvoltage-controlled-voltage E O G S G 0.5 1\nresistor R O G 3 ohm\nvoltage-sensor Obs O G\ncurrent-sine Pump G J 1 mA 2 mA 50 Hz 30 deg\nresistor Rj J G 100 ohm\n",
            "ruat-physics 2\ntime 0.1 s 0.3 s\nground G\nnode S\nnode A\nnode X\nnode B\nnode O\nvoltage Drive S G 10 V\nresistor R S A 1000 ohm\nswitch SW A X closed\ncurrent-sensor Meter X B\nresistor RL B G 1000 ohm\nvoltage-sensor VP A G\nswitch Open O G open\nvoltage-controlled-current F G O S G 2 mS\nresistor RO O G 500 ohm\n",
        ];
        for model in models {
            let p = Physics::parse(model).unwrap();
            let c = Circuit::new(&p).unwrap();
            let x = c.initial_state(0., &mut Counts::default()).unwrap();
            let ctx = ResidualEvaluation {
                time: 0.0001,
                method: ResidualMethod::Static,
                old: None,
                older: None,
                left_limit: false,
            };
            assert!(compare(&c, &ctx, &x) > 0);
        }
    }

    #[test]
    fn touched_zero_budget_and_cancellation_do_not_disappear() {
        let mut sparse = SparseStamps::new(100_000, 2);
        stamp_sum(sparse.entry(99999, 99999).unwrap(), 1., "test").unwrap();
        stamp_sum(sparse.entry(99999, 99999).unwrap(), -1., "test").unwrap();
        stamp_sum(sparse.entry(0, 1).unwrap(), 2., "test").unwrap();
        assert_eq!(sparse.entries.len(), 2);
        assert!(sparse.entry(2, 3).is_err());
        assert!(sparse.entry(100000, 0).is_err());
        let out = sparse.finish(1e-12).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[&(0, 1)], 2.);
        let mut dense = DenseStamps::new(2).unwrap();
        let mut sparse = SparseStamps::new(2, 1);
        for value in [1e16, 1., -1e16] {
            stamp_sum(dense.entry(0, 0).unwrap(), value, "test").unwrap();
            stamp_sum(sparse.entry(0, 0).unwrap(), value, "test").unwrap();
        }
        assert_eq!(
            dense.finish(1e-12).unwrap_err(),
            sparse.finish(1e-12).unwrap_err()
        );
    }

    #[test]
    fn physical_ladder_stamps_scale_with_touched_entries_not_dense_storage() {
        let n = 32;
        let mut deck = String::from("ruat-physics 2\ntime 0.1 s 0.1 s\nground G\n");
        for k in 0..n {
            writeln!(deck, "node N{k}").unwrap();
        }
        for k in 0..n {
            writeln!(deck, "resistor G{k} N{k} G 1 ohm").unwrap();
            if k > 0 {
                writeln!(deck, "resistor R{k} N{} N{k} 2 ohm", k - 1).unwrap();
            }
        }
        let p = Physics::parse(&deck).unwrap();
        let c = Circuit::new(&p).unwrap();
        let ctx = ResidualEvaluation {
            time: 0.,
            method: ResidualMethod::Static,
            old: None,
            older: None,
            left_limit: false,
        };
        let x = vec![1.; c.dim];
        let nnz = compare(&c, &ctx, &x);
        assert_eq!(nnz, 3 * n - 2);
        assert!(nnz < c.dim * c.dim / 10);
        let err = c
            .evaluate_with(&ctx, &x, &mut Counts::default(), || {
                Ok(SparseStamps::new(c.dim, nnz - 1))
            })
            .err()
            .unwrap();
        assert!(err.contains("slot budget"));
    }
}

#[cfg(test)]
mod native_sparse_backend_trial {
    use super::*;
    fn error_pair(dense: &PhysicsRun, sparse: &PhysicsRun) -> (f64, f64) {
        let da = dense.audit_csv();
        let sa = sparse.audit_csv();
        let mut d = da.lines();
        let mut s = sa.lines();
        assert_eq!(d.next(), s.next());
        let mut volts = 0_f64;
        let mut amps = 0_f64;
        loop {
            match (d.next(), s.next()) {
                (None, None) => break,
                (Some(d), Some(s)) => {
                    let d: Vec<_> = d.split(',').collect();
                    let s: Vec<_> = s.split(',').collect();
                    assert_eq!(&d[..6], &s[..6]);
                    for j in [6, 7, 8, 9, 10] {
                        if d[j].is_empty() {
                            assert_eq!(d[j], s[j]);
                            continue;
                        }
                        let e = (d[j].parse::<f64>().unwrap() - s[j].parse::<f64>().unwrap()).abs();
                        if j <= 7 {
                            volts = volts.max(e);
                        } else {
                            amps = amps.max(e);
                        }
                    }
                }
                _ => panic!("audit length mismatch"),
            }
        }
        assert_eq!(dense.waves.time(), sparse.waves.time());
        for name in ["E_storage", "E_balance"] {
            let u = dense.waves.signal(name).unwrap().values();
            let v = sparse.waves.signal(name).unwrap().values();
            assert_eq!(u.len(), v.len());
            for (&a, &b) in u.iter().zip(v) {
                assert!(a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-12);
            }
        }
        (volts, amps)
    }
    #[test]
    fn sparse_backend_runs_same_affine_and_event_path_without_fallback() {
        let cases = [
            "ruat-physics 2\ntime 0.1 s 0.2 s\nground G\nnode N\ncurrent I G N 1 mA\nresistor R N G 1 kohm\n",
            "ruat-physics 2\ntime 0.0003 s 0.006 s\nground G\nnode C\nnode A\ncapacitor C C G 1e-6 F 2 V\nresistor R C A 1000 ohm\nswitch Load A G schedule closed 1 ms open\n",
            "ruat-physics 2\ntime 0.1 s 0.3 s\nground G\nnode S\nnode A\nnode X\ncurrent Feed G S 1 A\nresistor Up S A 4 ohm\nresistor Down A X 2 ohm\ncurrent-sensor Meter X G\ncurrent-controlled-current F G A Meter 0.5 1\n",
        ];
        for (i, deck) in cases.iter().enumerate() {
            let p = Physics::parse(deck).unwrap();
            let dense = run(&p).unwrap();
            let back = SparseBackend::default();
            let sparse = run_with(&p, &back).unwrap_or_else(|e| panic!("case {i}: {e}"));
            let (v, a) = error_pair(&dense, &sparse);
            assert!(v <= 1e-10 && a <= 1e-10, "case {i}: {v} V {a} A");
            assert!(
                back.calls.get() > 0 && back.peak_slots.get() > 0 && back.factor_work.get() > 0
            );
            println!(
                "affine case {i}: calls={} peak={} work={} max V={v:e} A={a:e}",
                back.calls.get(),
                back.peak_slots.get(),
                back.factor_work.get()
            );
        }
    }
    #[test]
    fn sparse_trial_singular_without_dense_fallback() {
        let deck = "ruat-physics 2\ntime 0.1 s 0.1 s\nground G\nnode N\nvoltage V1 N G 0 V\nvoltage V2 N G 0 V\n";
        let p = Physics::parse(deck).unwrap();
        let back = SparseBackend::ordered();
        let e = match run_with(&p, &back) {
            Err(e) => e,
            Ok(_) => panic!("singular system returned result"),
        };
        assert!(e.contains("P_SOLVE_SPARSE_TRIAL"));
        assert!(back.calls.get() > 0);
    }
    #[test]
    fn native_sparse_bjt_operating_point_retains_original_device_law() {
        let deck = "ruat-physics 2\ntime 0.1 s 0.3 s\nground G\nnode C\nnode B\nnode CC\nvoltage Collector CC G 5 V\nresistor RC CC C 100 ohm\ncurrent BIAS G B 10 uA\nbjt-npn Q C B G 1 pA 26 mV 0.99 1 0.5 1\n";
        let p = Physics::parse(deck).unwrap();
        let dense = run(&p).unwrap();
        let back = SparseBackend::ordered();
        let sparse = run_with(&p, &back).unwrap();
        let (v, a) = error_pair(&dense, &sparse);
        assert!(v <= 1e-10 && a <= 1e-10);
        assert_eq!(sparse.waves.time().len(), 4);
        let csv = sparse.audit_csv();
        let mut q = 0;
        for line in csv.lines().skip(1) {
            let cells: Vec<_> = line.split(',').collect();
            if cells[1] != "branch" || cells[2] != "Q" {
                continue;
            }
            let val = |i: usize| cells[i].parse::<f64>().unwrap();
            let vc = val(6);
            let vb = val(7);
            assert!(vb > 0. && vb < 0.8 && vc > 1. && vc < 5.);
            let f = 1e-12 * (vb / 0.026).exp_m1();
            let r = 1e-12 * ((vb - vc) / 0.026).exp_m1();
            let ic = f - r / 0.5;
            let ib = (1. / 0.99 - 1.) * f + (1. / 0.5 - 1.) * r;
            let ie = r - f / 0.99;
            assert!((ib - 10e-6).abs() <= 5e-16);
            assert!((ib + ic + ie).abs() <= 1e-15);
            assert!(((5. - vc) / 100. - ic).abs() <= 1e-15);
            for (j, expected) in [(8, ic), (9, ib), (10, ie), (11, vc * ic + vb * ib)] {
                assert!((val(j) - expected).abs() <= 1e-15, "BJT col {j}");
            }
            q += 1;
        }
        assert_eq!(q, 4);
        assert!(back.calls.get() > 0);
        println!(
            "BJT_OUTCOME computed V={v:e} A={a:e}, calls={}, eta={:e} cond={:e}",
            back.calls.get(),
            back.max_eta.get(),
            back.max_condition_proxy.get()
        );
    }
    #[test]
    fn native_sparse_m1_all_six_grids_and_orders() {
        let fine = include_str!("../../validation/fixtures/g2_mixed_m1/case.physics");
        for (n, dt) in [(500, "2e-6"), (1000, "1e-6"), (2000, "5e-7")] {
            for reverse in [false, true] {
                let mut lines = fine.lines();
                let mut header: Vec<_> = lines.by_ref().take(5).map(str::to_owned).collect();
                header[1] = format!("time {dt} s 0.001 s");
                let mut elements: Vec<_> = lines.map(str::to_owned).collect();
                if reverse {
                    elements.reverse();
                }
                header.extend(elements);
                let p = Physics::parse(&header.join("\n")).unwrap();
                let dense = run(&p).unwrap();
                let back = SparseBackend::ordered();
                let sparse =
                    run_with(&p, &back).unwrap_or_else(|e| panic!("M1 {n}/{reverse}: {e}"));
                assert_eq!(sparse.waves.time().len(), n + 1);
                let (v, a) = error_pair(&dense, &sparse);
                assert!(v <= 1e-10 && a <= 1e-10, "M1 {n}/{reverse}: {v} V {a} A");
                assert!(back.calls.get() > n);
                println!(
                    "M1 {n}/{reverse}: max V={v:e}, A={a:e}, calls={}, peak={}, work={}, eta={:e}",
                    back.calls.get(),
                    back.peak_slots.get(),
                    back.factor_work.get(),
                    back.max_eta.get()
                );
            }
        }
    }

    #[test]
    fn native_sparse_m2_all_six_and_conflict() {
        let cases = [
            include_str!("../../validation/fixtures/g2_mixed_m2/g0.physics"),
            include_str!("../../validation/fixtures/g2_mixed_m2/g1.physics"),
            include_str!("../../validation/fixtures/g2_mixed_m2/g2.physics"),
            include_str!("../../validation/fixtures/g2_mixed_m2/left1.physics"),
            include_str!("../../validation/fixtures/g2_mixed_m2/left2.physics"),
            include_str!("../../validation/fixtures/g2_mixed_m2/perm.physics"),
        ];
        for (i, deck) in cases.iter().enumerate() {
            let p = Physics::parse(deck).unwrap();
            let dense = run(&p).unwrap();
            let back = SparseBackend::ordered();
            let sparse = run_with(&p, &back).unwrap_or_else(|e| panic!("M2 {i}: {e}"));
            let (v, a) = error_pair(&dense, &sparse);
            assert!(v <= 1e-10 && a <= 1e-10, "M2 {i}: {v} V {a} A");
            assert!(back.calls.get() > 0);
            println!(
                "M2 {i}: max V={v:e}, A={a:e}, calls={}, peak={}, work={}, eta={:e}",
                back.calls.get(),
                back.peak_slots.get(),
                back.factor_work.get(),
                back.max_eta.get()
            );
        }
        let deck = include_str!("../../validation/fixtures/g2_mixed_m2/invalid.physics");
        assert!(Physics::parse(deck).is_err());
    }
    #[test]
    fn dominant_homogeneous_order_never_changes_shape_or_preorders_competing_or_near_zero_rows() {
        let a = [
            (0, 0, 1.),
            (0, 1, 0.125),
            (1, 0, 1.),
            (1, 2, 0.25),
            (2, 2, 1.),
            (2, 3, 0.25),
            (3, 3, 1.),
            (3, 1, 0.125),
        ];
        let b = [0., 0., f64::from_bits(1), 0.];
        let (r, c) = dominant_zero_row_order(4, &a, &b);
        assert_eq!(r, vec![3, 0, 1, 2]);
        assert_eq!(c, vec![3, 0, 1, 2]);
    }
    #[test]
    fn native_sparse_deep_reverse_bjt_holdout() {
        let deck = include_str!("../../validation/fixtures/g2_bjt_deep/case.physics");
        let p = Physics::parse(deck).unwrap();
        let dense = run(&p).unwrap();
        let back = SparseBackend::ordered();
        let sparse = run_with(&p, &back).unwrap();
        let (v, a) = error_pair(&dense, &sparse);
        assert!(v <= 1e-10 && a <= 1e-10);
        let expected = [
            0.7181452402845774,
            5.6009999999899,
            9.900000001009991e-7,
            1e-8,
            -1.000_000_000_100_999e-6,
            5.552171452958543e-6,
        ];
        let audit = sparse.audit_csv();
        let mut count = 0;
        let mut maxima = [0_f64; 6];
        for line in audit.lines().skip(1) {
            let r: Vec<_> = line.split(',').collect();
            if r[1] != "branch" || r[2] != "Q" {
                continue;
            }
            let vals = [7, 6, 8, 9, 10, 11].map(|j| r[j].parse::<f64>().unwrap());
            for (j, (&a, &b)) in vals.iter().zip(&expected).enumerate() {
                let e = (a - b).abs();
                maxima[j] = maxima[j].max(e);
                assert!(e <= if j < 2 { 1e-9 } else { 1e-15 + 1e-8 * b.abs() });
            }
            assert!(
                ((vals[0] - vals[1]) / 0.026) >= -200. && ((vals[0] - vals[1]) / 0.026) <= -180.
            );
            assert!((vals[2] + vals[3] + vals[4]).abs() <= 1e-12 && vals[5] >= 0.);
            count += 1;
        }
        assert_eq!(count, 4);
        assert!(back.calls.get() > 0);
        assert!(
            sparse
                .waves
                .signal("E_balance")
                .unwrap()
                .values()
                .iter()
                .all(|v| v.abs() <= 1e-12)
        );
        println!(
            "BJT_DEEP max errors {maxima:?}; calls={} eta={:e}",
            back.calls.get(),
            back.max_eta.get()
        );
        println!("BJT_DEEP_RESULT {}", sparse.json());
    }
}

mod feedback;
pub(crate) use feedback::{
    BranchRead, FeedbackMode, FeedbackPlant, FeedbackProfile, FeedbackSensor,
};
// Append to physics/unified.rs as a separate public-source-only unit module.
// Not an independent V/R fixture; this invokes the actual shared private seam.
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod native_residual_evaluation_public {
    use super::*;

    fn check<const N: usize>(
        device: NativeMnaDevice,
        evaluation: ResidualEvaluation<'_>,
        x: [f64; N],
        expected_residual: &[f64],
        expected_jacobian: &[f64],
    ) {
        let ground = N - usize::from(device.column.is_some());
        let mut r = vec![Stamp::default(); N];
        for s in &mut r[..ground] {
            *s = Stamp::native_residual(evaluation.is_implicit());
        }
        let mut jac = DenseStamps::new(N).unwrap();
        native_mna_stamp(device, &evaluation, &x, &mut r, &mut jac, ground)
            .unwrap_or_else(|e| panic!("{}", e.message));
        for v in &mut r {
            v.finalize_residual().unwrap();
        }
        let j = jac.finish(64. * f64::EPSILON).unwrap();
        let near = |a: f64, b: f64| {
            assert!(
                a.is_finite() && (a - b).abs() <= 16. * f64::EPSILON * b.abs().max(1.),
                "{a:.17e} vs independent analytical value {b:.17e}"
            )
        };
        assert_eq!(r.len(), expected_residual.len());
        assert_eq!(j.len(), expected_jacobian.len());
        for (a, &b) in r.iter().zip(expected_residual) {
            near(a.value, b);
        }
        for (&a, &b) in j.iter().zip(expected_jacobian) {
            near(a, b);
        }
    }

    fn device(
        kind: u64,
        parameter: f64,
        initial: Option<f64>,
        column: Option<usize>,
    ) -> NativeMnaDevice {
        NativeMnaDevice {
            kind,
            from: 0,
            to: 1,
            sense: [0, 1],
            measured: None,
            parameter,
            initial,
            column,
        }
    }

    #[test]
    fn actual_one_record_source_value_changes_residual_not_jacobian() {
        let e = ResidualEvaluation::native_static();
        check(device(0, 2., None, None), e, [4.], &[2.], &[0.5]);
        check(device(2, 2., None, None), e, [4.], &[2.], &[0.]);
        check(device(2, -3., None, None), e, [4.], &[-3.], &[0.]);
        check(device(3, 2., None, None), e, [4.], &[8.], &[2.]);
        check(
            device(1, 2., None, Some(1)),
            e,
            [4., 5.],
            &[5., 2.],
            &[0., 1., 1., 0.],
        );
        check(
            device(1, -3., None, Some(1)),
            e,
            [4., 5.],
            &[5., 7.],
            &[0., 1., 1., 0.],
        );
    }

    #[test]
    fn actual_one_storage_residual_initial_be_bdf2_and_event() {
        let c = device(4, 3., Some(1.), Some(1));
        check(
            c,
            ResidualEvaluation::native_initial(),
            [4., 5.],
            &[5., 3.],
            &[0., 1., 1., 0.],
        );
        let old = [1., 123.];
        check(
            c,
            ResidualEvaluation::native_implicit(
                ImplicitDiscretization::new(2., None).unwrap(),
                &old,
                None,
            ),
            [4., 5.],
            &[5., -13.],
            &[0., 1., -6., 1.],
        );
        for (ratio, older, residual, coefficient) in
            [(1., [-1., 456.], -16., -9.), (0.5, [-5., 456.], -13., -8.)]
        {
            let e = ResidualEvaluation {
                time: 2.,
                method: ResidualMethod::Implicit(
                    ImplicitDiscretization::new(2., Some(ratio)).unwrap(),
                ),
                old: Some(&old),
                older: Some(&older),
                left_limit: false,
            };
            check(c, e, [4., 5.], &[5., residual], &[0., 1., coefficient, 1.]);
        }
        let e = ResidualEvaluation {
            time: 2.,
            method: ResidualMethod::Event,
            old: Some(&old),
            older: None,
            left_limit: false,
        };
        check(c, e, [4., 5.], &[5., 3.], &[0., 1., 1., 0.]);
        let l = device(5, 2., Some(2.), Some(1));
        check(
            l,
            ResidualEvaluation::native_initial(),
            [4., 5.],
            &[5., 3.],
            &[0., 1., 0., 1.],
        );
        let old = [123., 3.];
        check(
            l,
            ResidualEvaluation::native_implicit(
                ImplicitDiscretization::new(2., None).unwrap(),
                &old,
                None,
            ),
            [4., 5.],
            &[5., -4.],
            &[0., 1., 1., -4.],
        );
        for (ratio, older, residual, coefficient) in [
            (1., [456., 1.], -4., -6.),
            (0.5, [456., -3.], -8. / 3., -16. / 3.),
        ] {
            let e = ResidualEvaluation {
                time: 2.,
                method: ResidualMethod::Implicit(
                    ImplicitDiscretization::new(2., Some(ratio)).unwrap(),
                ),
                old: Some(&old),
                older: Some(&older),
                left_limit: false,
            };
            check(l, e, [4., 5.], &[5., residual], &[0., 1., 1., coefficient]);
        }
        let e = ResidualEvaluation {
            time: 2.,
            method: ResidualMethod::Event,
            old: Some(&old),
            older: None,
            left_limit: false,
        };
        check(l, e, [4., 5.], &[5., 2.], &[0., 1., 0., 1.]);
    }
}
