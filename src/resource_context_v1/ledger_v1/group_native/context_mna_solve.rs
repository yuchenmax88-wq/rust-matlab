//! Dynamic native DC solution on the real compiled equation owners.
//! Conservative uniqueness, normalization and original physical precommit audit.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;
use crate::physics::{
    JacobianEntries, LinearPowerClass, NativeDcRankCodeV1, NativeMnaDevice, ResidualEvaluation,
    Stamp, mna_add, native_linear_reading, native_mna_stamp, normalized_value, stamp_scale,
    upper_stamp_sum,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcSolveStageV2 {
    Entry,
    Validate,
    Rank,
    Normalize,
    Audit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcSolveRoleV2 {
    Parent,
    UnionRank,
    RowScale,
    Anchor,
    NormalizedValues,
    NormalizedRhs,
    AuditResidual,
    AuditScale,
    AuditKcl,
}
impl NativeDcSolveRoleV2 {
    const ALL: [Self; 9] = [
        Self::Parent,
        Self::UnionRank,
        Self::RowScale,
        Self::Anchor,
        Self::NormalizedValues,
        Self::NormalizedRhs,
        Self::AuditResidual,
        Self::AuditScale,
        Self::AuditKcl,
    ];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcSolveOperandV2 {
    Topology,
    Parameters,
    Pointer,
    Rows,
    Values,
    Rhs,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDcSolveInputCodeV2 {
    ForeignContext,
    WrongJob,
}
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum NativeDcSolveErrorV2 {
    Input {
        operand: NativeDcSolveOperandV2,
        code: NativeDcSolveInputCodeV2,
    },
    Csc {
        normalized: bool,
        error: CscErrorV1,
    },
    Ledger {
        stage: NativeDcSolveStageV2,
        index: Option<u64>,
        error: E,
        work: WorkPrepayReceiptV1,
    },
    Native {
        stage: NativeDcSolveStageV2,
        role: Option<NativeDcSolveRoleV2>,
        phase: Phase,
        error: E,
        requested_bytes: [u128; 9],
        actual_capacity_bytes: [Option<u64>; 9],
        work: WorkPrepayReceiptV1,
    },
    Rank {
        code: NativeDcRankCodeV1,
        index: u64,
        work: WorkPrepayReceiptV1,
    },
    Physics {
        stage: NativeDcSolveStageV2,
        index: Option<u64>,
        message: String,
        work: WorkPrepayReceiptV1,
    },
    Gmres(GmresErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeDcSolveReceiptV2 {
    pub nodes: u64,
    pub unknowns: u64,
    pub nnz: u64,
    pub source_owner_ids: [Key; 2],
    pub compiled_owner_ids: [Key; 4],
    pub normalized_owner_ids: [Key; 2],
    pub requested_bytes: [u128; 9],
    pub actual_capacity_bytes: [u64; 9],
    pub rank_normalize_work: WorkPrepayReceiptV1,
    pub audit_work: WorkPrepayReceiptV1,
    pub solver: GmresReceiptV1,
    pub max_kcl_a: f64,
    pub power_balance_w: f64,
    pub source_delivered_w: f64,
    pub resistor_power_w: f64,
    pub controlled_power_w: f64,
}
use NativeDcRankCodeV1 as RC;
use NativeDcSolveErrorV2 as ErrV;
use NativeDcSolveInputCodeV2 as IC;
use NativeDcSolveOperandV2 as Op;
use NativeDcSolveStageV2 as St;
type A<T> = Result<T, ErrV>;
struct Meter<'j, 'c> {
    work: Option<WorkPrepayV1<'j, 'c>>,
    sealed: Option<WorkPrepayReceiptV1>,
    stage: St,
}
impl Meter<'_, '_> {
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.sealed
            .unwrap_or_else(|| self.work.as_ref().unwrap().receipt())
    }
    fn ledger(&self, index: Option<u64>, error: E) -> ErrV {
        ErrV::Ledger {
            stage: self.stage,
            index,
            error,
            work: self.receipt(),
        }
    }
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::MnaSolveBeforeAction {
            stage: self.stage,
            index,
            cost,
        });
        self.work
            .as_mut()
            .unwrap()
            .charge(cost)
            .map_err(|e| self.ledger(index, e))?;
        #[cfg(test)]
        checkpoint(TestPoint::MnaSolveAfterAction {
            stage: self.stage,
            index,
            cost,
            authorized: self.receipt().authorized,
            prepaid: self.receipt().prepaid,
        });
        Ok(())
    }
    fn seal(&mut self) -> A<WorkPrepayReceiptV1> {
        let previous = self.receipt();
        let stage = self.stage;
        let out = self
            .work
            .take()
            .unwrap()
            .seal()
            .map_err(|error| ErrV::Ledger {
                stage,
                index: None,
                error,
                work: previous,
            })?;
        self.sealed = Some(out);
        Ok(out)
    }
    fn phys(&self, index: Option<u64>, message: String) -> ErrV {
        ErrV::Physics {
            stage: self.stage,
            index,
            message,
            work: self.receipt(),
        }
    }
    fn rank_error(&self, code: RC, index: u64) -> ErrV {
        ErrV::Rank {
            code,
            index,
            work: self.receipt(),
        }
    }
    fn bind(&self, operand: Op, e: SourceBindingError) -> ErrV {
        match e {
            SourceBindingError::ForeignContext => ErrV::Input {
                operand,
                code: IC::ForeignContext,
            },
            SourceBindingError::WrongJob => ErrV::Input {
                operand,
                code: IC::WrongJob,
            },
            SourceBindingError::Ledger(e) => self.ledger(None, e),
        }
    }
}
const TABLE: [RoleSpec; 9] = [
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::MnaStamp, false),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::F64, false),
];
#[derive(Clone, Copy)]
struct Caps {
    requested: [u128; 9],
    actual: [Option<u64>; 9],
}
struct Draft<'j> {
    res: PhaseReservation<'j, 9>,
    caps: Caps,
    parent: Option<NativeBuffer<u64>>,
    rank: Option<NativeBuffer<u8>>,
    upper: Option<NativeBuffer<f64>>,
    anchor: Option<NativeBuffer<u8>>,
    values: Option<NativeBuffer<f64>>,
    rhs: Option<NativeBuffer<f64>>,
    vv: Option<Arc<OwnerInner<f64>>>,
    bb: Option<Arc<OwnerInner<f64>>>,
    residual: Option<NativeBuffer<Stamp>>,
    scale: Option<NativeBuffer<f64>>,
    kcl: Option<NativeBuffer<f64>>,
}
impl Draft<'_> {
    fn new(job: &JobBudgetV1, caps: Caps) -> Draft<'_> {
        Draft {
            res: PhaseReservation::new(job, &TABLE),
            caps,
            parent: None,
            rank: None,
            upper: None,
            anchor: None,
            values: None,
            rhs: None,
            vv: None,
            bb: None,
            residual: None,
            scale: None,
            kcl: None,
        }
    }
    fn err(
        &self,
        m: &Meter<'_, '_>,
        role: Option<usize>,
        phase: Phase,
        error: E,
        capacity: Option<u64>,
    ) -> ErrV {
        let mut actual = self.caps.actual;
        if let Some(r) = role
            && capacity.is_some()
        {
            actual[r] = capacity;
        }
        ErrV::Native {
            stage: m.stage,
            role: role.map(|r| NativeDcSolveRoleV2::ALL[r]),
            phase,
            error,
            requested_bytes: self.caps.requested,
            actual_capacity_bytes: actual,
            work: m.receipt(),
        }
    }
    fn admit<const COUNT: usize, const F: usize>(
        &mut self,
        m: &Meter<'_, '_>,
        roles: [usize; COUNT],
        lengths: [u64; COUNT],
        floor: u128,
        cancel: &AtomicBool,
    ) -> A<()> {
        for (r, n) in roles.into_iter().zip(lengths) {
            self.caps.requested[r] = TABLE[r].bytes(n);
        }
        self.res
            .admit_stage::<COUNT, F>(
                roles,
                lengths,
                m.work.as_ref().unwrap().additional_needed(floor),
                cancel,
            )
            .map_err(|e| self.err(m, e.role, e.phase, e.error, None))
    }
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(RoleOp::mna_solve(0), &mut self.parent, &mut None);
        drop_shared(RoleOp::mna_solve(1), &mut self.rank, &mut None);
        drop_shared(RoleOp::mna_solve(2), &mut self.upper, &mut None);
        drop_shared(RoleOp::mna_solve(3), &mut self.anchor, &mut None);
        drop_shared(RoleOp::mna_solve(4), &mut self.values, &mut self.vv);
        drop_shared(RoleOp::mna_solve(5), &mut self.rhs, &mut self.bb);
        drop_shared(RoleOp::mna_solve(6), &mut self.residual, &mut None);
        drop_shared(RoleOp::mna_solve(7), &mut self.scale, &mut None);
        drop_shared(RoleOp::mna_solve(8), &mut self.kcl, &mut None);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::MnaSolveAfterRollback);
        }
    }
}
macro_rules! alloc {
    ($d:ident,$m:ident,$cancel:ident,$r:literal,$f:ident) => {{
        let (_, cap) = allocate_shared(&$d.res, RoleOp::mna_solve($r), &mut $d.$f, $cancel)
            .map_err(|e| $d.err(&$m, Some($r), e.phase, e.error, e.actual))?;
        $d.caps.actual[$r] = Some(cap);
    }};
}
macro_rules! release {
    ($d:ident,$m:ident,$cancel:ident,$r:literal,$f:ident) => {{
        release_scratch_shared(
            &mut $d.res,
            RoleOp::mna_solve($r),
            &mut $d.$f,
            $d.caps.actual[$r],
            $cancel,
        )
        .map_err(|e| $d.err(&$m, Some($r), e.phase, e.error, e.actual))?;
    }};
}
fn init<T: NativeElement>(
    m: &mut Meter<'_, '_>,
    v: &mut Vec<T>,
    n: usize,
    value: T,
    reset: bool,
) -> A<()> {
    let mut i = 0;
    while i < n {
        let k = (n - i).min(256);
        m.pay(Some(i as u64), k as u64)?;
        if reset {
            v[i..i + k].fill(value);
        } else {
            v.resize(i + k, value);
        }
        i += k;
    }
    Ok(())
}
pub(super) trait PaidRankMeter {
    type Error;
    fn pay(&mut self, index: Option<u64>, cost: u64) -> Result<(), Self::Error>;
}
impl PaidRankMeter for Meter<'_, '_> {
    type Error = ErrV;
    fn pay(&mut self, index: Option<u64>, cost: u64) -> A<()> {
        self.pay(index, cost)
    }
}
pub(super) fn find<M: PaidRankMeter>(
    m: &mut M,
    p: &mut [u64],
    mut i: usize,
) -> Result<usize, M::Error> {
    loop {
        m.pay(Some(i as u64), 1)?;
        let a = p[i] as usize;
        if a == i {
            return Ok(i);
        }
        let b = p[a];
        p[i] = b;
        i = b as usize;
    }
}
pub(super) fn union<M: PaidRankMeter>(
    m: &mut M,
    p: &mut [u64],
    rank: &mut [u8],
    a: usize,
    b: usize,
) -> Result<bool, M::Error> {
    let a = find(m, p, a)?;
    let b = find(m, p, b)?;
    m.pay(Some(a as u64), 1)?;
    if a == b {
        return Ok(false);
    }
    let (root, child) = if rank[a] > rank[b] || (rank[a] == rank[b] && a < b) {
        (a, b)
    } else {
        (b, a)
    };
    p[child] = root as u64;
    if rank[root] == rank[child] {
        rank[root] += 1;
    }
    Ok(true)
}
pub(super) fn lookup<M: PaidRankMeter>(
    m: &mut M,
    a: &CanonicalCscViewV1<'_>,
    row: u64,
    col: usize,
) -> Result<Option<f64>, M::Error> {
    m.pay(Some(col as u64), 1)?;
    let mut lo = a.col_ptr()[col] as usize;
    let mut hi = a.col_ptr()[col + 1] as usize;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        m.pay(Some(mid as u64), 1)?;
        match a.row_idx()[mid].cmp(&row) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Ok(Some(a.values()[mid])),
        }
    }
    Ok(None)
}
#[allow(clippy::too_many_arguments)]
fn uniqueness(
    m: &mut Meter<'_, '_>,
    a: &CanonicalCscViewV1<'_>,
    records: &[u64],
    nodes: usize,
    parent: &mut [u64],
    ranks: &mut [u8],
    upper: &mut [f64],
    anchored: &mut [u8],
) -> A<()> {
    for k in 0..nodes + 1 {
        m.pay(Some(k as u64), 1)?;
        parent[k] = k as u64;
    }
    for (k, r) in records.as_chunks::<5>().0.iter().enumerate() {
        m.pay(Some(k as u64), 16)?;
        if r[0] == 1 && !union(m, parent, ranks, r[1] as usize, r[2] as usize)? {
            return Err(m.rank_error(RC::VoltageLoop, k as u64));
        }
    }
    for col in 0..nodes {
        m.pay(Some(col as u64), 1)?;
        for slot in a.col_ptr()[col] as usize..a.col_ptr()[col + 1] as usize {
            m.pay(Some(slot as u64), 1)?;
            let row = a.row_idx()[slot] as usize;
            if row >= nodes || row == col {
                continue;
            }
            let reverse = lookup(m, a, col as u64, row)?;
            if row > col && reverse.is_some() {
                continue;
            }
            m.pay(Some(slot as u64), 1)?;
            let w = a.values()[slot].abs().max(reverse.unwrap_or(0.).abs());
            for k in [row, col] {
                upper[k] = upper_stamp_sum(upper[k], w);
                if !upper[k].is_finite() {
                    return Err(m.rank_error(RC::NodalDominance, k as u64));
                }
            }
            union(m, parent, ranks, row, col)?;
        }
    }
    let ground = find(m, parent, nodes)?;
    m.pay(Some(nodes as u64), 1)?;
    anchored[ground] = 1;
    for i in 0..nodes {
        let d = lookup(m, a, i as u64, i)?.unwrap_or(0.);
        m.pay(Some(i as u64), 1)?;
        if d < upper[i] {
            return Err(m.rank_error(RC::NodalDominance, i as u64));
        }
        if d > upper[i] {
            let root = find(m, parent, i)?;
            m.pay(Some(i as u64), 1)?;
            anchored[root] = 1;
        }
    }
    for i in 0..nodes {
        let root = find(m, parent, i)?;
        m.pay(Some(i as u64), 1)?;
        if anchored[root] == 0 {
            return Err(m.rank_error(RC::Unanchored, i as u64));
        }
    }
    Ok(())
}
struct NullSink {
    n: usize,
    one: Stamp,
}
impl JacobianEntries for NullSink {
    fn dimension(&self) -> usize {
        self.n
    }
    fn entry(&mut self, row: usize, col: usize) -> crate::Result<&mut Stamp> {
        if row >= self.n || col >= self.n {
            return Err("P_MNA audit stamp address".into());
        }
        self.one = Stamp::default();
        Ok(&mut self.one)
    }
}
struct Audit {
    caps: Caps,
    work: WorkPrepayReceiptV1,
    values: [f64; 5],
}
fn audit(
    job: &JobBudgetV1,
    cancel: &AtomicBool,
    x: &[f64],
    compiled: &NativeDcCompiledV2<'_>,
    a: &CanonicalCscViewV1<'_>,
    caps: Caps,
) -> A<Audit> {
    let mut m = Meter {
        work: Some(WorkPrepayV1::new(job, cancel)),
        sealed: None,
        stage: St::Audit,
    };
    let cr = compiled.receipt();
    let n = cr.unknowns as usize;
    let nodes = cr.nodes as usize;
    let mut d = Draft::new(job, caps);
    d.admit::<3, 0>(
        &m,
        [6, 7, 8],
        [cr.unknowns, cr.unknowns, cr.nodes],
        2 * cr.unknowns as u128 + cr.nodes as u128 + 128 * cr.devices as u128,
        cancel,
    )?;
    alloc!(d, m, cancel, 6, residual);
    alloc!(d, m, cancel, 7, scale);
    alloc!(d, m, cancel, 8, kcl);
    let r = d.residual.as_mut().unwrap().get_mut();
    let scale = d.scale.as_mut().unwrap().get_mut();
    let kcl = d.kcl.as_mut().unwrap().get_mut();
    init(&mut m, r, n, Stamp::default(), false)?;
    init(&mut m, scale, n, 0., false)?;
    init(&mut m, kcl, nodes, 0., false)?;
    let mut sink = NullSink {
        n,
        one: Stamp::default(),
    };
    let mut next = nodes;
    let records = compiled.source_records().as_slice();
    let parameters = compiled.source_parameters().as_slice();
    let evaluation = ResidualEvaluation::native_static();
    let (
        mut source,
        mut resistor,
        mut controlled,
        mut total_power,
        mut power_scale,
        mut current_scale,
    ) = (0., 0., 0., 0., 0., 0.);
    for k in 0..parameters.len() {
        m.pay(Some(k as u64), 128)?;
        let rec = &records[5 * k..5 * k + 5];
        let kind = rec[0];
        let (p, q) = (rec[1] as usize, rec[2] as usize);
        let col = if kind == 1 {
            let v = next;
            next += 1;
            Some(v)
        } else {
            None
        };
        let sense = if kind == 3 {
            [rec[3] as usize, rec[4] as usize]
        } else {
            [nodes, nodes]
        };
        native_mna_stamp(
            NativeMnaDevice {
                kind,
                from: p,
                to: q,
                sense,
                measured: None,
                parameter: parameters[k],
                initial: None,
                column: col,
            },
            &evaluation,
            x,
            r,
            &mut sink,
            nodes,
        )
        .map_err(|e| m.phys(Some(k as u64), e.message))?;
        let (i, power, class) =
            native_linear_reading(kind, p, q, sense, parameters[k], col, x, nodes)
                .map_err(|e| m.phys(Some(k as u64), e))?;
        match class {
            LinearPowerClass::Independent => mna_add(&mut source, -power, "native source power")
                .map_err(|e| m.phys(Some(k as u64), e))?,
            LinearPowerClass::Resistor => mna_add(&mut resistor, power, "native resistor power")
                .map_err(|e| m.phys(Some(k as u64), e))?,
            LinearPowerClass::Controlled => {
                mna_add(&mut controlled, power, "native controlled power")
                    .map_err(|e| m.phys(Some(k as u64), e))?
            }
        }
        for (node, sgn) in [(p, 1.), (q, -1.)] {
            if node != nodes {
                mna_add(&mut kcl[node], sgn * i, "native measured KCL")
                    .map_err(|e| m.phys(Some(k as u64), e))?;
                mna_add(&mut current_scale, i.abs(), "native current scale")
                    .map_err(|e| m.phys(Some(k as u64), e))?;
            }
        }
        mna_add(&mut total_power, power, "native total power")
            .map_err(|e| m.phys(Some(k as u64), e))?;
        mna_add(&mut power_scale, power.abs(), "native power scale")
            .map_err(|e| m.phys(Some(k as u64), e))?;
    }
    for col in 0..n {
        m.pay(Some(col as u64), 1)?;
        for slot in a.col_ptr()[col] as usize..a.col_ptr()[col + 1] as usize {
            m.pay(Some(slot as u64), 1)?;
            let row = a.row_idx()[slot] as usize;
            stamp_scale(&mut scale[row], a.values()[slot], x[col])
                .map_err(|e| m.phys(Some(row as u64), e))?;
        }
    }
    let tol = 64. * f64::EPSILON;
    for row in 0..n {
        m.pay(Some(row as u64), 1)?;
        r[row]
            .finalize_residual()
            .map_err(|e| m.phys(Some(row as u64), e))?;
        mna_add(
            &mut scale[row],
            r[row].value.abs(),
            "native original residual scale",
        )
        .map_err(|e| m.phys(Some(row as u64), e))?;
        if r[row].error > tol * scale[row] {
            return Err(m.phys(
                Some(row as u64),
                "P_NUMERIC unresolved cancellation assembling original equation".into(),
            ));
        }
        // Bound the represented residual together with its tracked addition
        // loss. Separate tolerances on each could admit twice the row bound.
        let residual_bound = upper_stamp_sum(r[row].value.abs(), r[row].error);
        if !residual_bound.is_finite()
            || residual_bound > tol * scale[row].max(compiled.rhs().as_slice()[row].abs())
        {
            return Err(m.phys(
                Some(row as u64),
                "P_SOLVE_RESIDUAL original affine row failed componentwise backward-error check"
                    .into(),
            ));
        }
    }
    let mut max_kcl = 0_f64;
    for i in 0..nodes {
        m.pay(Some(i as u64), 1)?;
        max_kcl = max_kcl.max(kcl[i].abs());
    }
    m.pay(None, 1)?;
    if max_kcl > 1e-10 + 1e-8 * current_scale {
        return Err(m.phys(None, "P_AUDIT KCL residual exceeds scaled bound".into()));
    }
    if total_power.abs() > 1e-10 + 1e-8 * power_scale {
        return Err(m.phys(
            None,
            "P_AUDIT power balance residual exceeds scaled bound".into(),
        ));
    }
    let work = m.seal()?;
    release!(d, m, cancel, 6, residual);
    release!(d, m, cancel, 7, scale);
    release!(d, m, cancel, 8, kcl);
    Ok(Audit {
        caps: d.caps,
        work,
        values: [max_kcl, total_power, source, resistor, controlled],
    })
}
/// Actual row-max normalization scan shared by authenticated DC and MNA
/// correction. A separate caller chooses how a genuine zero row is handled.
pub(super) fn accumulate_row_max<E>(
    a: &CanonicalCscViewV1<'_>,
    upper: &mut [f64],
    mut pay: impl FnMut(u64) -> Result<(), E>,
) -> Result<(), E> {
    accumulate_row_max_words(a.col_ptr(), a.row_idx(), a.values(), upper, |col, slot| {
        pay(slot.unwrap_or(col))
    })
}
pub(super) fn accumulate_row_max_words<E>(
    ptr: &[u64],
    rows: &[u64],
    values: &[f64],
    upper: &mut [f64],
    mut pay: impl FnMut(u64, Option<u64>) -> Result<(), E>,
) -> Result<(), E> {
    for col in 0..upper.len() {
        pay(col as u64, None)?;
        for slot in ptr[col] as usize..ptr[col + 1] as usize {
            pay(col as u64, Some(slot as u64))?;
            let row = rows[slot] as usize;
            upper[row] = upper[row].max(values[slot].abs());
        }
    }
    Ok(())
}

impl JobBudgetV1 {
    pub fn solve_native_dc_v2<'j>(
        &'j self,
        compiled: &NativeDcCompiledV2<'_>,
        p: GmresPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(PinnedF64V1<'j>, NativeDcSolveReceiptV2)> {
        // The complete rank/normalization transaction scope ends before the
        // checked solver can invoke its own private audit group. Only the
        // normalized pins and small receipts survive the block.
        let (cr, shape, a, values, rhs, normalized_owner_ids, rank_normalize_work, retained_caps) = {
            let mut m = Meter {
                work: Some(WorkPrepayV1::new(self, cancel)),
                sealed: None,
                stage: St::Entry,
            };
            let mut s = self.ctx.admission(cancel).map_err(|e| m.ledger(None, e))?;
            s.job(self.key).map_err(|e| m.ledger(None, e))?;
            macro_rules! bind {
                ($pin:expr,$op:expr) => {{
                    let pin = $pin;
                    self.bind_source(&mut s, pin.job, pin.key, &pin.owner.inner)
                        .map_err(|e| m.bind($op, e))?;
                }};
            }
            bind!(compiled.records, Op::Topology);
            bind!(compiled.parameters, Op::Parameters);
            bind!(&compiled.ptr, Op::Pointer);
            bind!(&compiled.rows, Op::Rows);
            bind!(&compiled.values, Op::Values);
            bind!(&compiled.rhs, Op::Rhs);
            drop(s);
            m.stage = St::Validate;
            let cr = compiled.receipt();
            let nodes = cr.nodes as usize;
            let n = cr.unknowns as usize;
            let shape = CscShapeV1 {
                rows: cr.unknowns,
                cols: cr.unknowns,
            };
            let a = self
                .validate_csc(
                    shape,
                    &compiled.ptr,
                    &compiled.rows,
                    &compiled.values,
                    cancel,
                )
                .map_err(|error| ErrV::Csc {
                    normalized: false,
                    error,
                })?;
            let mut d = Draft::new(
                self,
                Caps {
                    requested: [0; 9],
                    actual: [None; 9],
                },
            );
            m.stage = St::Rank;
            let np1 = cr.nodes + 1;
            d.admit::<4, 0>(
                &m,
                [0, 1, 2, 3],
                [np1, np1, cr.unknowns, np1],
                3 * np1 as u128 + cr.unknowns as u128 + np1 as u128 + 16 * cr.devices as u128,
                cancel,
            )?;
            alloc!(d, m, cancel, 0, parent);
            alloc!(d, m, cancel, 1, rank);
            alloc!(d, m, cancel, 2, upper);
            alloc!(d, m, cancel, 3, anchor);
            let parent = d.parent.as_mut().unwrap().get_mut();
            let ranks = d.rank.as_mut().unwrap().get_mut();
            let upper = d.upper.as_mut().unwrap().get_mut();
            let anchor = d.anchor.as_mut().unwrap().get_mut();
            init(&mut m, parent, nodes + 1, 0, false)?;
            init(&mut m, ranks, nodes + 1, 0, false)?;
            init(&mut m, upper, n, 0., false)?;
            init(&mut m, anchor, nodes + 1, 0, false)?;
            uniqueness(
                &mut m,
                &a,
                compiled.source_records().as_slice(),
                nodes,
                parent,
                ranks,
                upper,
                anchor,
            )?;
            release!(d, m, cancel, 0, parent);
            release!(d, m, cancel, 1, rank);
            release!(d, m, cancel, 3, anchor);
            m.stage = St::Normalize;
            let upper = d.upper.as_mut().unwrap().get_mut();
            init(&mut m, upper, n, 0., true)?;
            accumulate_row_max(&a, upper, |idx| m.pay(Some(idx), 1))?;
            // Every row of a proven unique represented matrix must have an equation.
            for row in 0..n {
                m.pay(Some(row as u64), 1)?;
                if upper[row] == 0. {
                    return Err(m.phys(
                        Some(row as u64),
                        "P_SOLVE_SINGULAR original row has no circuit equation".into(),
                    ));
                }
            }
            d.admit::<2, 2>(
                &m,
                [4, 5],
                [cr.nnz, cr.unknowns],
                cr.nnz as u128 + cr.unknowns as u128,
                cancel,
            )?;
            alloc!(d, m, cancel, 4, values);
            alloc!(d, m, cancel, 5, rhs);
            let upper = d.upper.as_mut().unwrap().get_mut();
            let val = d.values.as_mut().unwrap().get_mut();
            let rhs = d.rhs.as_mut().unwrap().get_mut();
            for slot in 0..cr.nnz as usize {
                m.pay(Some(slot as u64), 1)?;
                let row = a.row_idx()[slot] as usize;
                val.push(
                    normalized_value(a.values()[slot], upper[row], false)
                        .map_err(|e| m.phys(Some(row as u64), e))?,
                );
            }
            for row in 0..n {
                m.pay(Some(row as u64), 1)?;
                rhs.push(
                    normalized_value(compiled.rhs().as_slice()[row], upper[row], true)
                        .map_err(|e| m.phys(Some(row as u64), e))?,
                );
            }
            let rank_normalize_work = m.seal()?;
            release!(d, m, cancel, 2, upper);
            prepare_shared(
                &d.res,
                RoleOp::mna_solve(4),
                &mut d.values,
                &mut d.vv,
                d.caps.actual[4],
                cancel,
            )
            .map_err(|e| d.err(&m, Some(4), e.phase, e.error, e.actual))?;
            prepare_shared(
                &d.res,
                RoleOp::mna_solve(5),
                &mut d.rhs,
                &mut d.bb,
                d.caps.actual[5],
                cancel,
            )
            .map_err(|e| d.err(&m, Some(5), e.phase, e.error, e.actual))?;
            let vv = Arc::get_mut(d.vv.as_mut().unwrap()).unwrap();
            let bb = Arc::get_mut(d.bb.as_mut().unwrap()).unwrap();
            let normalized_owner_ids = [vv.id, bb.id];
            #[cfg(test)]
            checkpoint(TestPoint::MnaSolveBeforeCommit);
            let keys = d
                .res
                .commit_set(
                    [
                        PendingCommitMember::from_unique(4, vv),
                        PendingCommitMember::from_unique(5, bb),
                    ],
                    cancel,
                )
                .map_err(|e| d.err(&m, None, Phase::Commit, e, None))?;
            #[cfg(test)]
            checkpoint(TestPoint::MnaSolveAfterCommit);
            let values = PinnedF64V1 {
                job: self,
                key: keys[0],
                owner: TrackedF64V1 {
                    inner: d.vv.take().unwrap(),
                },
            };
            let rhs = PinnedF64V1 {
                job: self,
                key: keys[1],
                owner: TrackedF64V1 {
                    inner: d.bb.take().unwrap(),
                },
            };
            (
                cr,
                shape,
                a,
                values,
                rhs,
                normalized_owner_ids,
                rank_normalize_work,
                d.caps,
            )
        };
        let normal = self
            .validate_csc(shape, &compiled.ptr, &compiled.rows, &values, cancel)
            .map_err(|error| ErrV::Csc {
                normalized: true,
                error,
            })?;
        let (x, solver, audit) = self
            .gmres_csc_checked(&normal, &rhs, p, cancel, |x| {
                audit(self, cancel, x, compiled, &a, retained_caps)
            })
            .map_err(|e| match e {
                GmresCheckedFailure::Solve(e) => ErrV::Gmres(e),
                GmresCheckedFailure::Check(e) => e,
            })?;
        let receipt = NativeDcSolveReceiptV2 {
            nodes: cr.nodes,
            unknowns: cr.unknowns,
            nnz: cr.nnz,
            source_owner_ids: cr.source_owner_ids,
            compiled_owner_ids: cr.owner_ids,
            normalized_owner_ids,
            requested_bytes: audit.caps.requested,
            actual_capacity_bytes: audit.caps.actual.map(|x| x.unwrap()),
            rank_normalize_work,
            audit_work: audit.work,
            solver,
            max_kcl_a: audit.values[0],
            power_balance_w: audit.values[1],
            source_delivered_w: audit.values[2],
            resistor_power_w: audit.values[3],
            controlled_power_w: audit.values[4],
        };
        Ok((x, receipt))
    }
}
pub const MNA_SOLVE_METADATA_ROLES_V2: [usize; 3] = [
    size_of::<ContextInner>()
        + size_of::<Meter>()
        + size_of::<NativeDcCompiledV2>()
        + size_of::<NativeDcSolveErrorV2>()
        + size_of::<JobEntry>()
        + 6 * size_of::<PinEntry>()
        + 6 * size_of::<OwnerEntry>()
        + size_of::<[usize; 64]>(),
    size_of::<ContextInner>()
        + size_of::<Draft>()
        + size_of::<Meter>()
        + size_of::<NativeDcSolveErrorV2>()
        + size_of::<RoleFailure>()
        + size_of::<StageFailure>()
        + 2 * size_of::<ResolvedResourcePolicyV1>()
        + 2 * size_of::<JobEntry>()
        + 4 * size_of::<ReservationEntry>()
        + 4 * size_of::<OwnerEntry>()
        + 4 * size_of::<PinEntry>()
        + size_of::<[usize; 64]>(),
    size_of::<ContextInner>()
        + size_of::<Draft>()
        + size_of::<Meter>()
        + size_of::<NativeDcSolveReceiptV2>()
        + size_of::<NativeDcSolveErrorV2>()
        + size_of::<NativeMnaDevice>()
        + size_of::<ResidualEvaluation>()
        + size_of::<Audit>()
        + size_of::<Caps>()
        + 2 * size_of::<CanonicalCscViewV1>()
        + 2 * size_of::<PinnedF64V1>()
        + size_of::<RoleFailure>()
        + size_of::<StageFailure>()
        + 2 * size_of::<ResolvedResourcePolicyV1>()
        + 2 * size_of::<JobEntry>()
        + 3 * size_of::<ReservationEntry>()
        + size_of::<[usize; 48]>()
        + super::context_gmres::GMRES_CALLBACK_RETAINED_ROLE_BYTES_V2,
];
const _: () = {
    let r = MNA_SOLVE_METADATA_ROLES_V2;
    assert!(
        r[0] <= SHELL_BYTES as usize
            && r[1] <= SHELL_BYTES as usize
            && r[2] <= SHELL_BYTES as usize
    );
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dynamic_audit_commit_boundary_and_normalized_pair_cancel() {
        let cancel = Arc::new(AtomicBool::new(false));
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
                owners: 24,
                reservations: 16,
                pins: 24,
                metadata_bytes: 1_000_000,
            },
            &cancel,
        )
        .unwrap();
        let j = ctx.open_job(limits, &cancel).unwrap();
        let sentinel = u64::MAX;
        let (r, _) = j
            .import_u64(
                &[
                    1, 0, 1, sentinel, sentinel, 2, 1, 0, sentinel, sentinel, 0, 0, 1, sentinel,
                    sentinel,
                ],
                &cancel,
            )
            .unwrap();
        let (p, _) = j.import_f64(&[1., 1., 1.], &cancel).unwrap();
        let a = j.compile_linear_dc_v2(1, &r, &p, &cancel).unwrap();
        let before = ctx.snapshot().unwrap();
        let normal = GmresPolicyV1 {
            restart: 2,
            max_iterations: 8,
            relative_tolerance: 1e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-8,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        };
        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| {
                if matches!(e, TestPoint::MnaSolveAfterCommit) {
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let e = j.solve_native_dc_v2(&a, normal, &cancel).err().unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        cancel.store(false, Ordering::Release);
        assert!(
            matches!(e,ErrV::Csc{normalized:true,error:CscErrorV1::Ledger(e)} if e.code==C::Cancelled)
        );
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
        assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);

        let hooks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let h = Arc::clone(&hooks);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| match e {
                TestPoint::MnaSolveAfterCommit => {
                    h.fetch_or(1, Ordering::Relaxed);
                }
                TestPoint::GmresBeforeCommit => {
                    h.fetch_or(2, Ordering::Relaxed);
                }
                TestPoint::GmresAfterCommit => {
                    h.fetch_or(4, Ordering::Relaxed);
                }
                TestPoint::GmresAfterRollback => {
                    h.fetch_or(8, Ordering::Relaxed);
                }
                TestPoint::MnaSolveAfterRollback => {
                    h.fetch_or(16, Ordering::Relaxed);
                }
                _ => {}
            }))
        });
        let loose = GmresPolicyV1 {
            restart: 1,
            relative_tolerance: 0.9,
            ..normal
        };
        let pre = ctx.snapshot().unwrap();
        let e = j.solve_native_dc_v2(&a, loose, &cancel).err().unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(matches!(
            e,
            ErrV::Physics {
                stage: St::Audit,
                ..
            }
        ));
        assert_eq!(hooks.load(Ordering::Relaxed), 1 | 8 | 16);
        let post = ctx.snapshot().unwrap();
        assert_eq!(post.committed_bytes, pre.committed_bytes);
        assert_eq!(post.pending_bytes, 0);
        assert_eq!(post.accepted_allocations, pre.accepted_allocations + 11);

        let c = Arc::clone(&cancel);
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |e| {
                if matches!(e, TestPoint::GmresAfterCommit) {
                    c.store(true, Ordering::Release);
                }
            }))
        });
        let (x, _) = j.solve_native_dc_v2(&a, normal, &cancel).unwrap();
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        assert!(cancel.load(Ordering::Acquire));
        cancel.store(false, Ordering::Release);
        assert!((x.as_slice()[0] - 1.).abs() < 1e-12);
        assert!(x.as_slice()[1].abs() < 1e-12);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes + x.capacity_bytes()
        );
        drop(x);
        assert_eq!(
            ctx.snapshot().unwrap().committed_bytes,
            before.committed_bytes
        );
    }
}
