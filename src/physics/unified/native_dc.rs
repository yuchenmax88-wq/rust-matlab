//! First native DC bridge. The authored model and its existing bounded
//! assembly remain host-side; the sparse solve's actual numeric backing
//! belongs to the common resource job. No separate parser/stamping/solver.
//! Unknown order is the shared circuit's sorted nonreference nodes, then
//! sorted voltage-source branch currents (from to to), in SI.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::ledger_v1::*;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcStageV1 {
    Entry,
    Compile,
    Origin,
    Rank,
    Normalize,
    Audit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcInputV1 {
    Pointer,
    RowIndex,
    Values,
    Rhs,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcRankCodeV1 {
    VoltageLoop,
    NodalDominance,
    Unanchored,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // retain native error by value; no new error-path heap
pub enum NativeDcErrorV1 {
    Model(String),
    Unsupported {
        device: &'static str,
        label: String,
    },
    Uniqueness {
        code: NativeDcRankCodeV1,
        index: Option<u64>,
    },
    Ledger {
        stage: NativeDcStageV1,
        error: ResourceLedgerErrorV1,
    },
    U64 {
        field: NativeDcInputV1,
        error: U64ErrorV1,
    },
    F64 {
        field: NativeDcInputV1,
        error: F64ErrorV1,
    },
    Csc(CscErrorV1),
    Solve(GmresErrorV1),
    Audit(String),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeDcReceiptV1 {
    pub node_count: u64,
    pub unknown_count: u64,
    pub nnz: u64,
    pub source_capacity_bytes: [u64; 4],
    pub solver: GmresReceiptV1,
    /// Conservative bounded host-stage work debits, separate from native
    /// ingress/validation/GMRES. Model/assembly heap is not native backing.
    pub assembly_work_credits: u128,
    pub max_kcl_a: f64,
    pub power_balance_w: f64,
    pub source_delivered_w: f64,
    pub resistor_power_w: f64,
    pub controlled_power_w: f64,
}
type D<T> = std::result::Result<T, NativeDcErrorV1>;
use NativeDcErrorV1 as E;
use NativeDcInputV1 as I;
use NativeDcRankCodeV1 as R;
use NativeDcStageV1 as S;
fn debit(job: &JobBudgetV1, cancel: &AtomicBool, stage: S, work: u128) -> D<()> {
    job.debit_work(work, cancel)
        .map_err(|error| E::Ledger { stage, error })
}
fn rank_error(code: R, index: usize) -> E {
    E::Uniqueness {
        code,
        index: Some(index as u64),
    }
}
fn find(parent: &mut [usize], mut a: usize) -> usize {
    while parent[a] != a {
        parent[a] = parent[parent[a]];
        a = parent[a];
    }
    a
}
fn join(parent: &mut [usize], a: usize, b: usize) -> bool {
    let a = find(parent, a);
    let b = find(parent, b);
    if a == b {
        false
    } else {
        parent[a.max(b)] = a.min(b);
        true
    }
}
/// Sufficient uniqueness proof on the represented nodal Jacobian. For
/// H symmetric with Hii=Gii and Hij=−max(|Gij|,|Gji|), x'Gx ≥ |x|'H|x|.
/// Weak row dominance makes H semidefinite. A null vector has constant
/// magnitude across every nonzero H edge. Full-rank voltage constraints
/// are a forest, force equal endpoint potentials, and pin any grounded
/// component. Every combined component needs an anchor (strict row or
/// reference constraint). This refuses when uniqueness is not proven.
fn unique(c: &Circuit<'_>, a: &BTreeMap<(usize, usize), f64>) -> D<()> {
    let ground = c.names.len() - 1;
    let mut parents = [0usize; super::super::NODE_LIMIT + 1];
    let parents = &mut parents[..=ground];
    for (i, p) in parents.iter_mut().enumerate() {
        *p = i;
    }
    for (ordinal, s) in c.slots.iter().enumerate() {
        if matches!(s.device, Device::Voltage(_)) && !join(parents, s.ports[0], s.ports[1]) {
            return Err(rank_error(R::VoltageLoop, ordinal));
        }
    }
    let mut upper = [0.0_f64; super::super::NODE_LIMIT];
    for (&(i, j), &v) in a {
        if i >= ground || j >= ground || i == j {
            continue;
        }
        let reverse = a.get(&(j, i)).copied();
        if i > j && reverse.is_some() {
            continue;
        }
        let w = v.abs().max(reverse.unwrap_or(0.).abs());
        if w == 0. {
            continue;
        }
        for k in [i, j] {
            upper[k] = upper_stamp_sum(upper[k], w);
            if !upper[k].is_finite() {
                return Err(rank_error(R::NodalDominance, k));
            }
        }
        join(parents, i, j);
    }
    let mut anchored = [false; super::super::NODE_LIMIT + 1];
    anchored[find(parents, ground)] = true;
    for (i, &sum) in upper[..ground].iter().enumerate() {
        let d = a.get(&(i, i)).copied().unwrap_or(0.);
        if d < sum {
            return Err(rank_error(R::NodalDominance, i));
        }
        if d > sum {
            anchored[find(parents, i)] = true;
        }
    }
    for i in 0..ground {
        if !anchored[find(parents, i)] {
            return Err(rank_error(R::Unanchored, i));
        }
    }
    Ok(())
}
fn stage_eval(
    c: &Circuit<'_>,
    ctx: &ResidualEvaluation<'_>,
    x: &[f64],
    counts: &mut Counts,
) -> Result<Assembled<BTreeMap<(usize, usize), f64>>> {
    c.evaluate_with(ctx, x, counts, || Ok(SparseStamps::new(c.dim, STAMP_LIMIT)))
}
impl Physics {
    /// Solve a single time-independent operating point, not a transient
    /// or a general DAE. Uses the parsed ordinary v2 model as authored.
    pub fn solve_native_linear_dc_v1<'j>(
        &self,
        job: &'j JobBudgetV1,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> D<(PinnedF64V1<'j>, NativeDcReceiptV1)> {
        debit(job, cancel, S::Entry, 0)?;
        if !self.unified
            || !matches!(
                self.arithmetic,
                super::super::PhysicalArithmetic::PlatformNative
            )
        {
            return Err(E::Model(
                "P_VERSION native linear DC requires ordinary ruat-physics 2".into(),
            ));
        }
        let model_elems = self.branches.len()
            + self.controls.len()
            + self.sensors.len()
            + self.switches.len()
            + self.diodes.len()
            + self.bjts.len();
        let compile = 256 + 64 * (self.nodes.len() + model_elems) as u128;
        debit(job, cancel, S::Compile, compile)?;
        let c = Circuit::new(self).map_err(E::Model)?;
        for s in &c.slots {
            if !matches!(
                s.device,
                Device::Resistor(_) | Device::Voltage(_) | Device::Current(_) | Device::Vccs { .. }
            ) {
                return Err(E::Unsupported {
                    device: s.device.kind(),
                    label: s.label.into(),
                });
            }
        }
        let n = c.dim;
        let eval = 1024 + 128 * n as u128 + 256 * c.slots.len() as u128;
        debit(job, cancel, S::Origin, eval)?;
        let ctx = ResidualEvaluation {
            time: 0.,
            method: ResidualMethod::Static,
            old: None,
            older: None,
            left_limit: false,
        };
        let mut counts = Counts::default();
        let mut origin = stage_eval(&c, &ctx, &vec![0.; n], &mut counts).map_err(E::Model)?;
        let rank = 64 * (n + c.slots.len() + origin.jacobian.len()) as u128;
        debit(job, cancel, S::Rank, rank)?;
        unique(&c, &origin.jacobian)?;
        let nnz = origin.jacobian.len();
        // Includes deterministic bounded ordering of unique coordinates.
        let normalize = 16 * n as u128 + 64 * nnz as u128;
        debit(job, cancel, S::Normalize, normalize)?;
        let rhs: Vec<_> = origin.residual.iter().map(|v| -v).collect();
        let mut norm = c
            .normalized_sparse_matrix(&origin.jacobian, &rhs, "native linear DC MNA")
            .map_err(E::Model)?;
        drop(rhs);
        // Only origin RHS magnitudes are needed for the shared affine check.
        origin.jacobian.clear();
        norm.entries
            .sort_unstable_by_key(|&(row, col, _)| (col, row));
        let mut ptr = Vec::with_capacity(n + 1);
        let mut rows = Vec::with_capacity(nnz);
        let mut values = Vec::with_capacity(nnz);
        let mut current = 0;
        ptr.push(0);
        for (row, col, v) in norm.entries {
            while col > current {
                ptr.push(rows.len() as u64);
                current += 1;
            }
            rows.push(row as u64);
            values.push(v);
        }
        while current < n {
            ptr.push(rows.len() as u64);
            current += 1;
        }
        let (pp, _) = job.import_u64(&ptr, cancel).map_err(|error| E::U64 {
            field: I::Pointer,
            error,
        })?;
        drop(ptr);
        let (rr, _) = job.import_u64(&rows, cancel).map_err(|error| E::U64 {
            field: I::RowIndex,
            error,
        })?;
        drop(rows);
        let (vv, _) = job.import_f64(&values, cancel).map_err(|error| E::F64 {
            field: I::Values,
            error,
        })?;
        drop(values);
        let (bb, _) = job.import_f64(&norm.b, cancel).map_err(|error| E::F64 {
            field: I::Rhs,
            error,
        })?;
        drop(norm.b);
        let shape = CscShapeV1 {
            rows: n as u64,
            cols: n as u64,
        };
        let a = job
            .validate_csc(shape, &pp, &rr, &vv, cancel)
            .map_err(E::Csc)?;
        let source_capacity_bytes = [
            pp.capacity_bytes(),
            rr.capacity_bytes(),
            vv.capacity_bytes(),
            bb.capacity_bytes(),
        ];
        let (x, solver, point) = job
            .gmres_csc_checked(&a, &bb, p, cancel, |x| {
                debit(job, cancel, S::Audit, eval)?;
                let candidate = stage_eval(&c, &ctx, x, &mut counts).map_err(E::Audit)?;
                c.check_affine_residual(&origin, &candidate)
                    .map_err(E::Audit)?;
                let point = c.measure(x, 0., false).map_err(E::Audit)?;
                // Only scalar audited quantities cross the private commit boundary.
                Ok::<_, E>([
                    point.max_kcl,
                    point.balance,
                    point.source_delivered,
                    point.resistor_power,
                    point.controlled_power,
                ])
            })
            .map_err(|e| match e {
                GmresCheckedFailure::Solve(e) => E::Solve(e),
                GmresCheckedFailure::Check(e) => e,
            })?;
        let receipt = NativeDcReceiptV1 {
            node_count: (c.names.len() - 1) as u64,
            unknown_count: n as u64,
            nnz: nnz as u64,
            source_capacity_bytes,
            solver,
            assembly_work_credits: compile + 2 * eval + rank + normalize,
            max_kcl_a: point[0],
            power_balance_w: point[1],
            source_delivered_w: point[2],
            resistor_power_w: point[3],
            controlled_power_w: point[4],
        };
        Ok((x, receipt))
    }
}
