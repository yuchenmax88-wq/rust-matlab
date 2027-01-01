//! Sufficient nonsingularity certificate of an authenticated represented CSC.
//! Exact singleton determinant reductions and directed WCDD proof, no solve.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::context_csc_defect::{BoundCsc, bind_csc};
use super::*;
use crate::physics::upper_stamp_sum;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankStageV1 {
    Entry,
    Bind,
    Validate,
    Metadata,
    Admit,
    Allocate,
    Initialize,
    Count,
    Seed,
    Peel,
    ActiveSet,
    DominanceInit,
    DominanceScan,
    DominanceCheck,
    Reach,
    Verify,
    ScratchRelease,
    Seal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankRoleV1 {
    Degree,
    ColumnXor,
    Queue,
    RowState,
    ColumnState,
    Diagonal,
    OffDiagonalUpper,
}
impl NativeCscRankRoleV1 {
    const ALL: [Self; 7] = [
        Self::Degree,
        Self::ColumnXor,
        Self::Queue,
        Self::RowState,
        Self::ColumnState,
        Self::Diagonal,
        Self::OffDiagonalUpper,
    ];
    const fn index(self) -> usize {
        self as usize
    }
    fn op(self) -> RoleOp {
        RoleOp::csc_rank(self, self.index())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankOperandV1 {
    View,
    Pointer,
    RowIndex,
    Values,
    Shape,
    Workspace,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankInputCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    InvalidShape,
    Representation,
    Invariant,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeCscRankSiteV1 {
    pub row: Option<u64>,
    pub column: Option<u64>,
    pub slot: Option<u64>,
    pub index: Option<u64>,
}
impl NativeCscRankSiteV1 {
    fn row(i: usize) -> Self {
        Self {
            row: Some(i as u64),
            ..Self::default()
        }
    }
    fn col(i: usize) -> Self {
        Self {
            column: Some(i as u64),
            ..Self::default()
        }
    }
    fn slot(col: usize, k: usize) -> Self {
        Self {
            column: Some(col as u64),
            slot: Some(k as u64),
            ..Self::default()
        }
    }
    fn index(i: usize) -> Self {
        Self {
            index: Some(i as u64),
            ..Self::default()
        }
    }
    fn with_row(self, row: usize) -> Self {
        Self {
            row: Some(row as u64),
            ..self
        }
    }
    fn with_col(self, col: usize) -> Self {
        Self {
            column: Some(col as u64),
            ..self
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankSingularCodeV1 {
    EmptyColumn,
    EmptyRow,
    ReducedEmptyRow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankUnprovenCodeV1 {
    ActiveSetMismatch,
    MissingDiagonal,
    DominanceBoundOverflow,
    NotWeaklyDominant,
    UnreachableStrictRow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankProofV1 {
    Singleton,
    WeaklyChainedDominant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankOutcomeV1 {
    Proven {
        proof: NativeCscRankProofV1,
    },
    SingularWitness {
        code: NativeCscRankSingularCodeV1,
        site: NativeCscRankSiteV1,
    },
    Unproven {
        code: NativeCscRankUnprovenCodeV1,
        site: NativeCscRankSiteV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCscRankReceiptV1 {
    pub matrix: NativeCscDescriptorV1,
    pub outcome: NativeCscRankOutcomeV1,
    pub peeled: u64,
    pub remaining: u64,
    pub strict_rows: u64,
    pub reached_rows: u64,
    pub requested_bytes: [u128; 7],
    pub actual_capacity_bytes: [Option<u64>; 7],
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscRankCauseV1 {
    Input {
        operand: NativeCscRankOperandV1,
        code: NativeCscRankInputCodeV1,
    },
    Ledger {
        error: ResourceLedgerErrorV1,
    },
    Native {
        role: Option<NativeCscRankRoleV1>,
        phase: GroupPhaseV1,
        error: ResourceLedgerErrorV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCscRankErrorV1 {
    pub stage: NativeCscRankStageV1,
    pub site: NativeCscRankSiteV1,
    pub cause: NativeCscRankCauseV1,
    pub peeled: u64,
    pub strict_rows: u64,
    pub reached_rows: u64,
    pub requested_bytes: [u128; 7],
    pub actual_capacity_bytes: [Option<u64>; 7],
    pub work: WorkPrepayReceiptV1,
}
use NativeCscRankCauseV1 as Cause;
use NativeCscRankErrorV1 as Error;
use NativeCscRankInputCodeV1 as IC;
use NativeCscRankOperandV1 as Op;
use NativeCscRankOutcomeV1 as Outcome;
use NativeCscRankProofV1 as Proof;
use NativeCscRankReceiptV1 as Receipt;
use NativeCscRankRoleV1 as Role;
use NativeCscRankSingularCodeV1 as SC;
use NativeCscRankSiteV1 as Site;
use NativeCscRankStageV1 as St;
use NativeCscRankUnprovenCodeV1 as UC;
type A<T> = Result<T, Error>;
fn input(operand: Op, code: IC) -> Cause {
    Cause::Input { operand, code }
}
fn singular(code: SC, site: Site) -> Outcome {
    Outcome::SingularWitness { code, site }
}
fn unproven(code: UC, site: Site) -> Outcome {
    Outcome::Unproven { code, site }
}

#[derive(Clone, Copy, Default)]
struct Progress {
    peeled: u64,
    strict_rows: u64,
    reached_rows: u64,
    requested: [u128; 7],
    actual: [Option<u64>; 7],
}
impl Progress {
    fn fail(self, stage: St, site: Site, cause: Cause, work: WorkPrepayReceiptV1) -> Error {
        Error {
            stage,
            site,
            cause,
            peeled: self.peeled,
            strict_rows: self.strict_rows,
            reached_rows: self.reached_rows,
            requested_bytes: self.requested,
            actual_capacity_bytes: self.actual,
            work,
        }
    }
    fn initial(self, stage: St, cause: Cause) -> Error {
        self.fail(
            stage,
            Site::default(),
            cause,
            WorkPrepayReceiptV1::default(),
        )
    }
    fn native(
        mut self,
        stage: St,
        role: Option<Role>,
        phase: Phase,
        error: E,
        actual: Option<u64>,
        work: WorkPrepayReceiptV1,
    ) -> Error {
        if let (Some(r), Some(cap)) = (role, actual) {
            self.actual[r.index()] = Some(cap);
        }
        self.fail(
            stage,
            Site::default(),
            Cause::Native { role, phase, error },
            work,
        )
    }
}
struct Meter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    cancel: &'c AtomicBool,
    progress: Progress,
}
impl Meter<'_, '_> {
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.work.receipt()
    }
    fn fail(&self, stage: St, site: Site, cause: Cause) -> Error {
        self.progress.fail(stage, site, cause, self.receipt())
    }
    fn inv(&self, stage: St, site: Site) -> Error {
        self.fail(stage, site, input(Op::Workspace, IC::Invariant))
    }
    fn pay(&mut self, stage: St, site: Site, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::NativeCscRankBeforeAction { stage, site, cost });
        self.work
            .charge(cost)
            .map_err(|error| self.fail(stage, site, Cause::Ledger { error }))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativeCscRankAfterAction {
            stage,
            site,
            cost,
            work: self.receipt(),
        });
        check_cancel(self.cancel).map_err(|error| self.fail(stage, site, Cause::Ledger { error }))
    }
    fn barrier(&mut self, floor: u128) -> A<()> {
        self.work
            .barrier(floor)
            .map_err(|error| self.fail(St::Admit, Site::default(), Cause::Ledger { error }))
    }
    fn actual(&self, stage: St, site: Site) {
        #[cfg(test)]
        checkpoint(TestPoint::NativeCscRankActualAction { stage, site });
        #[cfg(not(test))]
        let _ = (stage, site);
    }
    fn native(
        &self,
        stage: St,
        role: Option<Role>,
        phase: Phase,
        error: E,
        actual: Option<u64>,
    ) -> Error {
        self.progress
            .native(stage, role, phase, error, actual, self.receipt())
    }
}
fn map_binding(c: NativeCscDefectCauseV1) -> Cause {
    use NativeCscDefectCauseV1 as D;
    use NativeCscDefectInputCodeV1 as DC;
    use NativeCscDefectOperandV1 as DO;
    match c {
        D::Input { operand, code, .. } => {
            let operand = match operand {
                DO::Pointer => Op::Pointer,
                DO::RowIndex => Op::RowIndex,
                DO::Values => Op::Values,
                _ => Op::View,
            };
            let code = match code {
                DC::ForeignContext => IC::ForeignContext,
                DC::WrongJob => IC::WrongJob,
                _ => IC::WrongSource,
            };
            input(operand, code)
        }
        D::Ledger { error, .. } => Cause::Ledger { error },
        D::Numeric { .. } => input(Op::View, IC::Invariant),
    }
}
fn authenticate<'a>(
    job: &'a JobBudgetV1,
    matrix: &'a CanonicalCscViewV1<'_>,
    cancel: &AtomicBool,
) -> A<BoundCsc<'a>> {
    let p = Progress::default();
    let mut guard = job
        .ctx
        .admission(cancel)
        .map_err(|error| p.initial(St::Entry, Cause::Ledger { error }))?;
    guard
        .job(job.key)
        .map_err(|error| p.initial(St::Entry, Cause::Ledger { error }))?;
    if !Arc::ptr_eq(&job.ctx, &matrix._job.ctx) {
        return Err(p.initial(St::Bind, input(Op::View, IC::ForeignContext)));
    }
    if job.key != matrix._job.key {
        return Err(p.initial(St::Bind, input(Op::View, IC::WrongJob)));
    }
    // Authenticate the descriptor against the exact borrowed pins, not merely
    // any live backing owners of equal capacities. A forged private view does
    // not invalidate otherwise genuine ledger state.
    let d = matrix.descriptor();
    for (operand, descriptor_id, descriptor_capacity, actual_id, actual_capacity) in [
        (
            Op::Pointer,
            d.ptr_owner,
            d.ptr_capacity_bytes,
            matrix.ptr_pin.owner_id(),
            matrix.ptr_pin.capacity_bytes(),
        ),
        (
            Op::RowIndex,
            d.row_owner,
            d.row_capacity_bytes,
            matrix.row_pin.owner_id(),
            matrix.row_pin.capacity_bytes(),
        ),
        (
            Op::Values,
            d.value_owner,
            d.value_capacity_bytes,
            matrix.value_pin.owner_id(),
            matrix.value_pin.capacity_bytes(),
        ),
    ] {
        if descriptor_id != actual_id || descriptor_capacity != actual_capacity {
            return Err(p.initial(St::Bind, input(operand, IC::WrongSource)));
        }
    }
    let bound = bind_csc(job, &mut guard, matrix)
        .map_err(|cause| p.initial(St::Bind, map_binding(cause)))?;
    drop(guard);
    Ok(bound)
}
const TABLE: [RoleSpec; 7] = [
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::U8, false),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::F64, false),
];
struct Draft<'j> {
    res: PhaseReservation<'j, 7>,
    degree: Option<NativeBuffer<u64>>,
    column_xor: Option<NativeBuffer<u64>>,
    queue: Option<NativeBuffer<u64>>,
    row_state: Option<NativeBuffer<u8>>,
    col_state: Option<NativeBuffer<u8>>,
    diagonal: Option<NativeBuffer<f64>>,
    upper: Option<NativeBuffer<f64>>,
}
impl<'j> Draft<'j> {
    fn new(job: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(job, &TABLE),
            degree: None,
            column_xor: None,
            queue: None,
            row_state: None,
            col_state: None,
            diagonal: None,
            upper: None,
        }
    }
    fn admit<const N: usize>(
        &mut self,
        m: &mut Meter<'_, '_>,
        roles: [usize; N],
        n: u64,
        floor: u128,
    ) -> A<()> {
        m.barrier(floor)?;
        for r in roles {
            m.progress.requested[r] = TABLE[r].bytes(n);
        }
        self.res
            .admit_stage::<N, 0>(roles, [n; N], m.work.additional_needed(floor), m.cancel)
            .map_err(|e| {
                m.native(
                    St::Admit,
                    e.role.map(|r| Role::ALL[r]),
                    e.phase,
                    e.error,
                    None,
                )
            })
    }
}
fn rollback_buffer<T: NativeElement>(holder: &mut Option<NativeBuffer<T>>, role: Role) {
    if let Some(buffer) = holder.take() {
        #[cfg(test)]
        role.op().before_scratch_drop();
        drop(buffer);
        #[cfg(test)]
        role.op().after_scratch_drop();
    }
    #[cfg(not(test))]
    let _ = role;
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        let active = self.res.active;
        if active == 0 {
            return;
        }
        rollback_buffer(&mut self.degree, Role::Degree);
        rollback_buffer(&mut self.column_xor, Role::ColumnXor);
        rollback_buffer(&mut self.queue, Role::Queue);
        rollback_buffer(&mut self.row_state, Role::RowState);
        rollback_buffer(&mut self.col_state, Role::ColumnState);
        rollback_buffer(&mut self.diagonal, Role::Diagonal);
        rollback_buffer(&mut self.upper, Role::OffDiagonalUpper);
        if self.res.release_roles(active).is_ok() {
            #[cfg(test)]
            {
                for r in Role::ALL {
                    if active & bit(r.index()) != 0 {
                        r.op().after_scratch_release();
                    }
                }
                checkpoint(TestPoint::NativeCscRankAfterRollback);
            }
        }
    }
}
macro_rules! alloc {
    ($d:ident,$m:ident,$r:ident,$f:ident) => {{
        let role = Role::$r;
        let (_, cap) = allocate_shared(&$d.res, role.op(), &mut $d.$f, $m.cancel)
            .map_err(|e| $m.native(St::Allocate, Some(role), e.phase, e.error, e.actual))?;
        $m.progress.actual[role.index()] = Some(cap);
    }};
}
macro_rules! release {
    ($d:ident,$m:ident,$r:ident,$f:ident) => {{
        let role = Role::$r;
        if $d.$f.is_some() {
            release_scratch_shared(
                &mut $d.res,
                role.op(),
                &mut $d.$f,
                $m.progress.actual[role.index()],
                $m.cancel,
            )
            .map_err(|e| $m.native(St::ScratchRelease, Some(role), e.phase, e.error, e.actual))?;
        }
    }};
}
fn queue_push(
    q: &mut Vec<u64>,
    n: usize,
    row: usize,
    m: &Meter<'_, '_>,
    stage: St,
    site: Site,
) -> A<()> {
    if q.len() >= n || q.len() >= q.capacity() {
        return Err(m.inv(stage, site));
    }
    q.push(row as u64);
    Ok(())
}
fn bounds(a: &BoundCsc<'_>, col: usize) -> std::ops::Range<usize> {
    a.ptr()[col] as usize..a.ptr()[col + 1] as usize
}
fn first_phase(
    a: &BoundCsc<'_>,
    d: &mut Draft<'_>,
    m: &mut Meter<'_, '_>,
    n: usize,
) -> A<Option<Outcome>> {
    let degree = d.degree.as_mut().expect("admitted degree").get_mut();
    let xor = d.column_xor.as_mut().expect("admitted xor").get_mut();
    let queue = d.queue.as_mut().expect("admitted queue").get_mut();
    let row_state = d.row_state.as_mut().expect("admitted rows").get_mut();
    let col_state = d.col_state.as_mut().expect("admitted cols").get_mut();
    for i in 0..n {
        let site = Site::row(i);
        m.pay(St::Initialize, site, 8)?;
        degree.push(0);
        xor.push(0);
        row_state.push(1);
        col_state.push(1);
        m.actual(St::Initialize, site);
    }
    for col in 0..n {
        let site = Site::col(col);
        m.pay(St::Count, site, 4)?;
        let range = bounds(a, col);
        let empty = range.is_empty();
        m.actual(St::Count, site);
        if empty {
            return Ok(Some(singular(SC::EmptyColumn, site)));
        }
        for k in range {
            let site = Site::slot(col, k);
            m.pay(St::Count, site, 4)?;
            let row = a.rows()[k] as usize;
            let site = site.with_row(row);
            degree[row] = degree[row]
                .checked_add(1)
                .ok_or_else(|| m.inv(St::Count, site))?;
            xor[row] ^= col as u64;
            m.actual(St::Count, site);
        }
    }
    for row in 0..n {
        let site = Site::row(row);
        m.pay(St::Seed, site, 4)?;
        let count = degree[row];
        if count == 1 {
            queue_push(queue, n, row, m, St::Seed, site)?;
        }
        m.actual(St::Seed, site);
        if count == 0 {
            return Ok(Some(singular(SC::EmptyRow, site)));
        }
    }
    let mut head = 0;
    while head < queue.len() {
        let site = Site::index(head);
        m.pay(St::Peel, site, 8)?;
        let row = queue[head] as usize;
        head += 1;
        let site = site.with_row(row);
        if row_state[row] != 1 || degree[row] != 1 {
            return Err(m.inv(St::Peel, site));
        }
        let col = usize::try_from(xor[row])
            .ok()
            .filter(|&c| c < n)
            .ok_or_else(|| m.inv(St::Peel, site))?;
        let site = site.with_col(col);
        if col_state[col] != 1 {
            return Err(m.inv(St::Peel, site));
        }
        row_state[row] = 0;
        col_state[col] = 0;
        m.actual(St::Peel, site);
        let site = Site::col(col);
        m.pay(St::Peel, site, 4)?;
        let range = bounds(a, col);
        m.actual(St::Peel, site);
        for k in range {
            let site = Site::slot(col, k);
            m.pay(St::Peel, site, 8)?;
            let r = a.rows()[k] as usize;
            let site = site.with_row(r);
            if row_state[r] == 0 {
                m.actual(St::Peel, site);
                continue;
            }
            let count = degree[r]
                .checked_sub(1)
                .ok_or_else(|| m.inv(St::Peel, site))?;
            degree[r] = count;
            xor[r] ^= col as u64;
            if count == 1 {
                queue_push(queue, n, r, m, St::Peel, site)?;
            }
            m.actual(St::Peel, site);
            if count == 0 {
                return Ok(Some(singular(SC::ReducedEmptyRow, site)));
            }
        }
        m.progress.peeled = m
            .progress
            .peeled
            .checked_add(1)
            .ok_or_else(|| m.inv(St::Peel, site))?;
    }
    if m.progress.peeled == n as u64 {
        return Ok(Some(Outcome::Proven {
            proof: Proof::Singleton,
        }));
    }
    for i in 0..n {
        let site = Site::row(i);
        m.pay(St::ActiveSet, site, 4)?;
        let same = row_state[i] == col_state[i];
        m.actual(St::ActiveSet, site);
        if !same {
            return Ok(Some(unproven(UC::ActiveSetMismatch, site)));
        }
    }
    queue.clear();
    Ok(None)
}
fn second_phase(
    a: &BoundCsc<'_>,
    d: &mut Draft<'_>,
    m: &mut Meter<'_, '_>,
    n: usize,
) -> A<Outcome> {
    let queue = d.queue.as_mut().expect("retained queue").get_mut();
    let row_state = d.row_state.as_mut().expect("retained rows").get_mut();
    let col_state = d.col_state.as_mut().expect("retained columns").get_mut();
    let diag = d.diagonal.as_mut().expect("admitted diagonal").get_mut();
    let upper = d.upper.as_mut().expect("admitted upper").get_mut();
    for i in 0..n {
        let site = Site::row(i);
        m.pay(St::DominanceInit, site, 2)?;
        diag.push(0.);
        upper.push(0.);
        m.actual(St::DominanceInit, site);
    }
    for col in 0..n {
        let site = Site::col(col);
        m.pay(St::DominanceScan, site, 4)?;
        if col_state[col] == 0 {
            m.actual(St::DominanceScan, site);
            continue;
        }
        let range = bounds(a, col);
        m.actual(St::DominanceScan, site);
        for k in range {
            let site = Site::slot(col, k);
            m.pay(St::DominanceScan, site, 8)?;
            let row = a.rows()[k] as usize;
            let site = site.with_row(row);
            if row_state[row] == 0 {
                m.actual(St::DominanceScan, site);
                continue;
            }
            let v = a.values()[k].abs();
            if row == col {
                diag[row] = v;
            } else {
                let sum = upper_stamp_sum(upper[row], v);
                if !sum.is_finite() {
                    m.actual(St::DominanceScan, site);
                    return Ok(unproven(UC::DominanceBoundOverflow, site));
                }
                upper[row] = sum;
            }
            m.actual(St::DominanceScan, site);
        }
    }
    for row in 0..n {
        let site = Site::row(row);
        m.pay(St::DominanceCheck, site, 4)?;
        if row_state[row] == 0 {
            m.actual(St::DominanceCheck, site);
            continue;
        }
        let a = diag[row];
        let b = upper[row];
        if a == 0. {
            m.actual(St::DominanceCheck, site);
            return Ok(unproven(UC::MissingDiagonal, site));
        }
        if a < b {
            m.actual(St::DominanceCheck, site);
            return Ok(unproven(UC::NotWeaklyDominant, site));
        }
        if a > b {
            queue_push(queue, n, row, m, St::DominanceCheck, site)?;
            row_state[row] = 2;
            m.progress.strict_rows = m
                .progress
                .strict_rows
                .checked_add(1)
                .ok_or_else(|| m.inv(St::DominanceCheck, site))?;
            m.progress.reached_rows = m
                .progress
                .reached_rows
                .checked_add(1)
                .ok_or_else(|| m.inv(St::DominanceCheck, site))?;
        }
        m.actual(St::DominanceCheck, site);
    }
    let mut head = 0;
    while head < queue.len() {
        let site = Site::index(head);
        m.pay(St::Reach, site, 4)?;
        let col = queue[head] as usize;
        head += 1;
        let site = site.with_col(col);
        let range = bounds(a, col);
        m.actual(St::Reach, site);
        for k in range {
            let site = Site::slot(col, k);
            m.pay(St::Reach, site, 4)?;
            let row = a.rows()[k] as usize;
            let site = site.with_row(row);
            if row_state[row] == 1 {
                queue_push(queue, n, row, m, St::Reach, site)?;
                row_state[row] = 2;
                m.progress.reached_rows = m
                    .progress
                    .reached_rows
                    .checked_add(1)
                    .ok_or_else(|| m.inv(St::Reach, site))?;
            }
            m.actual(St::Reach, site);
        }
    }
    for row in 0..n {
        let site = Site::row(row);
        m.pay(St::Verify, site, 4)?;
        let unreachable = row_state[row] == 1;
        m.actual(St::Verify, site);
        if unreachable {
            return Ok(unproven(UC::UnreachableStrictRow, site));
        }
    }
    Ok(Outcome::Proven {
        proof: Proof::WeaklyChainedDominant,
    })
}
fn layout(d: NativeCscDescriptorV1) -> A<(usize, u128)> {
    let p = Progress::default();
    if d.shape.rows == 0 || d.shape.rows != d.shape.cols {
        return Err(p.initial(St::Validate, input(Op::Shape, IC::InvalidShape)));
    }
    let n = u128::from(d.shape.rows);
    let cap = (u64::MAX as u128)
        .min(usize::MAX as u128)
        .min(isize::MAX as u128);
    if n * 8 > cap || n * 26 > u128::from(u64::MAX) {
        return Err(p.initial(St::Validate, input(Op::Workspace, IC::Representation)));
    }
    let n_usize = usize::try_from(n)
        .map_err(|_| p.initial(St::Validate, input(Op::Workspace, IC::Representation)))?;
    let ceiling = 64 + 50 * n + 24 * u128::from(d.nnz);
    Ok((n_usize, ceiling))
}
#[inline(never)]
fn certify(
    job: &JobBudgetV1,
    a: &BoundCsc<'_>,
    n: usize,
    ceiling: u128,
    cancel: &AtomicBool,
) -> A<Receipt> {
    let progress = Progress {
        requested: TABLE.map(|role| role.bytes(n as u64)),
        ..Progress::default()
    };
    let mut m = Meter {
        work: WorkPrepayV1::with_ceiling(job, cancel, ceiling),
        cancel,
        progress,
    };
    let site = Site::default();
    m.pay(St::Metadata, site, 64)?;
    m.actual(St::Metadata, site);
    let mut d = Draft::new(job);
    d.admit(&mut m, [0, 1, 2, 3, 4], n as u64, 8 * n as u128)?;
    alloc!(d, m, Degree, degree);
    alloc!(d, m, ColumnXor, column_xor);
    alloc!(d, m, Queue, queue);
    alloc!(d, m, RowState, row_state);
    alloc!(d, m, ColumnState, col_state);
    let outcome = match first_phase(a, &mut d, &mut m, n)? {
        Some(outcome) => outcome,
        None => {
            release!(d, m, Degree, degree);
            release!(d, m, ColumnXor, column_xor);
            d.admit(&mut m, [5, 6], n as u64, 2 * n as u128)?;
            alloc!(d, m, Diagonal, diagonal);
            alloc!(d, m, OffDiagonalUpper, upper);
            second_phase(a, &mut d, &mut m, n)?
        }
    };
    release!(d, m, Degree, degree);
    release!(d, m, ColumnXor, column_xor);
    release!(d, m, Queue, queue);
    release!(d, m, RowState, row_state);
    release!(d, m, ColumnState, col_state);
    release!(d, m, Diagonal, diagonal);
    release!(d, m, OffDiagonalUpper, upper);
    drop(d);
    let p = m.progress;
    let previous = m.receipt();
    #[cfg(test)]
    checkpoint(TestPoint::NativeCscRankBeforeSeal { work: previous });
    let work = m
        .work
        .seal()
        .map_err(|error| p.fail(St::Seal, site, Cause::Ledger { error }, previous))?;
    #[cfg(test)]
    checkpoint(TestPoint::NativeCscRankAfterSeal { work });
    check_cancel(cancel).map_err(|error| p.fail(St::Seal, site, Cause::Ledger { error }, work))?;
    Ok(Receipt {
        matrix: a.descriptor(),
        outcome,
        peeled: p.peeled,
        remaining: n as u64 - p.peeled,
        strict_rows: p.strict_rows,
        reached_rows: p.reached_rows,
        requested_bytes: p.requested,
        actual_capacity_bytes: p.actual,
        work,
    })
}
impl JobBudgetV1 {
    pub fn certify_native_csc_rank_v1(
        &self,
        matrix: &CanonicalCscViewV1<'_>,
        cancel: &AtomicBool,
    ) -> A<Receipt> {
        let a = authenticate(self, matrix, cancel)?;
        let (n, ceiling) = layout(a.descriptor())?;
        certify(self, &a, n, ceiling, cancel)
    }
}
// Fixed metadata roles; separately admitted numeric capacities are not
// counted as stack metadata. No output owner/pin allocation.
const ENTRY: usize = size_of::<&JobBudgetV1>()
    + size_of::<&CanonicalCscViewV1>()
    + size_of::<&AtomicBool>()
    + size_of::<BoundCsc>()
    + size_of::<Progress>()
    + size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + 3 * size_of::<PinEntry>()
    + 3 * size_of::<OwnerEntry>()
    + 2 * size_of::<NativeCscDescriptorV1>()
    + size_of::<NativeCscDefectCauseV1>()
    + size_of::<[(Op, ResourceOwnerIdV1, u64, ResourceOwnerIdV1, u64); 3]>()
    + size_of::<std::array::IntoIter<(Op, ResourceOwnerIdV1, u64, ResourceOwnerIdV1, u64), 3>>()
    + size_of::<(Op, ResourceOwnerIdV1, u64, ResourceOwnerIdV1, u64)>()
    + size_of::<Error>();
const ACTIVE: usize = size_of::<&JobBudgetV1>()
    + size_of::<&BoundCsc>()
    + size_of::<BoundCsc>()
    + size_of::<&AtomicBool>()
    + size_of::<Draft>()
    + size_of::<Meter>()
    + size_of::<Progress>()
    + size_of::<Outcome>()
    + size_of::<Site>()
    + size_of::<usize>()
    + size_of::<u128>();
const PAY: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<ResourceLedgerErrorV1>();
const ADMIT: usize = ACTIVE
    + PAY
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<[RoleRecord; 5]>()
    + size_of::<[Key; 5]>()
    + size_of::<[u64; 5]>()
    + size_of::<[usize; 5]>()
    + size_of::<[ReservationEntry; 5]>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + size_of::<Error>()
    + size_of::<Option<NativeBuffer<u64>>>();
const TRAVERSE: usize = ACTIVE
    + PAY
    + 5 * size_of::<&mut Vec<u64>>()
    + size_of::<&mut Meter>()
    + size_of::<std::ops::Range<usize>>()
    + size_of::<[usize; 8]>()
    + size_of::<[u64; 4]>()
    + size_of::<[f64; 4]>()
    + 3 * size_of::<Site>()
    + size_of::<Option<Outcome>>()
    + size_of::<Error>();
const CLEANUP: usize = ACTIVE
    + PAY
    + size_of::<[Option<(Key, Key)>; 7]>()
    + size_of::<RoleRecord>()
    + size_of::<RoleFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<Error>()
    + size_of::<Option<NativeBuffer<u64>>>();
const SEAL: usize =
    ACTIVE + PAY + size_of::<Receipt>() + size_of::<Error>() + 2 * size_of::<WorkPrepayReceiptV1>();
pub const NATIVE_CSC_RANK_METADATA_ROLES_V1: [usize; 5] = [ENTRY, ADMIT, TRAVERSE, CLEANUP, SEAL];
const _: () = {
    let mut i = 0;
    while i < NATIVE_CSC_RANK_METADATA_ROLES_V1.len() {
        assert!(NATIVE_CSC_RANK_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};
