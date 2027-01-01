//! Exact represented original-coordinate CSC row defect provider. One
//! authenticated stable row plan, one exact fixed-grid row at a time.
#![allow(clippy::result_large_err)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;
use crate::dyadic::{Bins, RoundingError, checked_add_product, parts};

pub const NATIVE_CSC_DEFECT_ROW_STRIDE_V1: usize = 9;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscDefectStageV1 {
    Bind,
    Validate,
    Layout,
    Admit,
    Allocate,
    PlanInit,
    PlanCount,
    PlanPrefix,
    PlanEmit,
    PlanVerify,
    RowInit,
    RowTerm,
    RowFinalize,
    RowEmit,
    Seal,
    ScratchRelease,
    OutputPrepare,
    Commit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscDefectOperandV1 {
    Pointer,
    RowIndex,
    Values,
    B,
    X,
    Plan,
    Output,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscDefectInputCodeV1 {
    ForeignContext,
    WrongJob,
    Shape,
    Representation,
    NonFinite,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscDefectNumericCodeV1 {
    DefectBelowRange,
    DefectAboveRange,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscDefectRoleV1 {
    RowPlan,
    PackedRows,
}
impl NativeCscDefectRoleV1 {
    const ALL: [Self; 2] = [Self::RowPlan, Self::PackedRows];
    const fn index(self) -> usize {
        match self {
            Self::RowPlan => 0,
            Self::PackedRows => 1,
        }
    }
    fn op(self) -> RoleOp {
        RoleOp::defect(self, self.index())
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeCscDefectSiteV1 {
    pub row: Option<u64>,
    pub column: Option<u64>,
    pub slot: Option<u64>,
    pub index: Option<u64>,
}
impl NativeCscDefectSiteV1 {
    fn row(i: usize) -> Self {
        Self {
            row: Some(i as u64),
            ..Self::default()
        }
    }
    fn column(j: usize) -> Self {
        Self {
            column: Some(j as u64),
            ..Self::default()
        }
    }
    fn slot(j: usize, k: usize) -> Self {
        Self {
            column: Some(j as u64),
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
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCscDefectCauseV1 {
    Input {
        operand: NativeCscDefectOperandV1,
        code: NativeCscDefectInputCodeV1,
        site: NativeCscDefectSiteV1,
        raw_word: Option<u64>,
        need: Option<u128>,
        cap: Option<u128>,
    },
    Ledger {
        role: Option<NativeCscDefectRoleV1>,
        phase: Option<GroupPhaseV1>,
        site: NativeCscDefectSiteV1,
        error: ResourceLedgerErrorV1,
    },
    Numeric {
        code: NativeCscDefectNumericCodeV1,
        site: NativeCscDefectSiteV1,
    },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCscDefectErrorV1 {
    pub stage: NativeCscDefectStageV1,
    pub cause: NativeCscDefectCauseV1,
    pub rows_written: u64,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [Option<u64>; 2],
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeCscDefectReceiptV1 {
    pub source: NativeCscDescriptorV1,
    pub b_owner_id: ResourceOwnerIdV1,
    pub x_owner_id: ResourceOwnerIdV1,
    pub output_owner_id: ResourceOwnerIdV1,
    pub distinct_input_bytes: u128,
    pub lengths: [u64; 2],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [u64; 2],
    pub rows_written: u64,
    pub work: WorkPrepayReceiptV1,
}
use NativeCscDefectCauseV1 as Cause;
use NativeCscDefectInputCodeV1 as Ic;
use NativeCscDefectNumericCodeV1 as Nc;
use NativeCscDefectOperandV1 as Op;
use NativeCscDefectRoleV1 as Role;
use NativeCscDefectSiteV1 as Site;
use NativeCscDefectStageV1 as St;
type A<T> = Result<T, NativeCscDefectErrorV1>;
fn input(
    operand: Op,
    code: Ic,
    site: Site,
    raw_word: Option<u64>,
    need: Option<u128>,
    cap: Option<u128>,
) -> Cause {
    Cause::Input {
        operand,
        code,
        site,
        raw_word,
        need,
        cap,
    }
}
fn ledger(error: E, site: Site) -> Cause {
    Cause::Ledger {
        role: None,
        phase: None,
        site,
        error,
    }
}
#[derive(Clone, Copy, Default)]
struct Progress {
    lengths: [u64; 2],
    requested_bytes: [u128; 2],
    actual: [Option<u64>; 2],
    rows_written: u64,
}
impl Progress {
    fn fail(self, stage: St, cause: Cause, work: WorkPrepayReceiptV1) -> NativeCscDefectErrorV1 {
        NativeCscDefectErrorV1 {
            stage,
            cause,
            rows_written: self.rows_written,
            lengths: self.lengths,
            requested_bytes: self.requested_bytes,
            actual_capacity_bytes: self.actual,
            work,
        }
    }
    fn initial(self, stage: St, cause: Cause) -> NativeCscDefectErrorV1 {
        self.fail(stage, cause, WorkPrepayReceiptV1::default())
    }
    fn native(
        mut self,
        stage: St,
        role: Option<Role>,
        phase: Phase,
        error: E,
        actual: Option<u64>,
        work: WorkPrepayReceiptV1,
    ) -> NativeCscDefectErrorV1 {
        if let (Some(role), Some(actual)) = (role, actual) {
            self.actual[role.index()] = Some(actual);
        }
        self.fail(
            stage,
            Cause::Ledger {
                role,
                phase: Some(phase),
                site: Site::default(),
                error,
            },
            work,
        )
    }
}
fn bind_error(operand: Op, error: SourceBindingError) -> Cause {
    match error {
        SourceBindingError::ForeignContext => input(
            operand,
            Ic::ForeignContext,
            Site::default(),
            None,
            None,
            None,
        ),
        SourceBindingError::WrongJob => {
            input(operand, Ic::WrongJob, Site::default(), None, None, None)
        }
        SourceBindingError::Ledger(e) => ledger(e, Site::default()),
    }
}
// Constructor only follows real bind_source authority. Holding borrowed
// source data and actual job prevents forged descriptor-only row plans.
pub(super) struct BoundCsc<'a> {
    job: &'a JobBudgetV1,
    descriptor: NativeCscDescriptorV1,
    ptr: &'a [u64],
    rows: &'a [u64],
    values: &'a [f64],
}
impl<'a> BoundCsc<'a> {
    pub(super) fn descriptor(&self) -> NativeCscDescriptorV1 {
        self.descriptor
    }
    pub(super) fn ptr(&self) -> &'a [u64] {
        self.ptr
    }
    pub(super) fn rows(&self) -> &'a [u64] {
        self.rows
    }
    pub(super) fn values(&self) -> &'a [f64] {
        self.values
    }
}
pub(super) fn bind_csc<'a>(
    job: &'a JobBudgetV1,
    state: &mut LedgerState,
    matrix: &'a CanonicalCscViewV1<'_>,
) -> Result<BoundCsc<'a>, NativeCscDefectCauseV1> {
    let ptr = job
        .bind_source(
            state,
            matrix.ptr_pin.job,
            matrix.ptr_pin.key,
            &matrix.ptr_pin.owner.inner,
        )
        .map_err(|e| bind_error(Op::Pointer, e))?;
    let rows = job
        .bind_source(
            state,
            matrix.row_pin.job,
            matrix.row_pin.key,
            &matrix.row_pin.owner.inner,
        )
        .map_err(|e| bind_error(Op::RowIndex, e))?;
    let values = job
        .bind_source(
            state,
            matrix.value_pin.job,
            matrix.value_pin.key,
            &matrix.value_pin.owner.inner,
        )
        .map_err(|e| bind_error(Op::Values, e))?;
    if !matrix_consistent(state, matrix)
        || !std::ptr::eq(ptr, matrix.ptr)
        || !std::ptr::eq(rows, matrix.rows)
        || !std::ptr::eq(values, matrix.values)
    {
        state.health = H::InvariantUnavailable;
        return Err(input(
            Op::Values,
            Ic::Invariant,
            Site::default(),
            None,
            None,
            None,
        ));
    }
    Ok(BoundCsc {
        job,
        descriptor: matrix.descriptor,
        ptr,
        rows,
        values,
    })
}
struct BoundInputs<'a> {
    matrix: BoundCsc<'a>,
    b: &'a [f64],
    x: &'a [f64],
    ids: [ResourceOwnerIdV1; 5],
    distinct: u128,
}
fn bind_inputs<'a>(
    job: &'a JobBudgetV1,
    matrix: &'a CanonicalCscViewV1<'_>,
    b: &'a PinnedF64V1<'_>,
    x: &'a PinnedF64V1<'_>,
    cancel: &AtomicBool,
) -> A<BoundInputs<'a>> {
    let p = Progress::default();
    let bad = |cause| p.initial(St::Bind, cause);
    let mut state = job
        .ctx
        .admission(cancel)
        .map_err(|e| bad(ledger(e, Site::default())))?;
    state
        .job(job.key)
        .map_err(|e| bad(ledger(e, Site::default())))?;
    let bound = bind_csc(job, &mut state, matrix).map_err(bad)?;
    let bw = job
        .bind_source(&mut state, b.job, b.key, &b.owner.inner)
        .map_err(|e| bad(bind_error(Op::B, e)))?;
    let xw = job
        .bind_source(&mut state, x.job, x.key, &x.owner.inner)
        .map_err(|e| bad(bind_error(Op::X, e)))?;
    drop(state);
    let d = matrix.descriptor;
    for (operand, len, need) in [
        (Op::B, bw.len(), d.shape.rows),
        (Op::X, xw.len(), d.shape.cols),
    ] {
        if len as u128 != u128::from(need) {
            return Err(p.initial(
                St::Validate,
                input(
                    operand,
                    Ic::Shape,
                    Site::default(),
                    None,
                    Some(u128::from(need)),
                    Some(len as u128),
                ),
            ));
        }
    }
    let actual = [
        (matrix.ptr_pin.owner_id(), matrix.ptr_pin.capacity_bytes()),
        (matrix.row_pin.owner_id(), matrix.row_pin.capacity_bytes()),
        (
            matrix.value_pin.owner_id(),
            matrix.value_pin.capacity_bytes(),
        ),
        (b.owner_id(), b.capacity_bytes()),
        (x.owner_id(), x.capacity_bytes()),
    ];
    let mut distinct = 0u128;
    for (i, (id, cap)) in actual.iter().enumerate() {
        if !actual[..i].iter().any(|(other, _)| other == id) {
            distinct += u128::from(*cap);
        }
    }
    Ok(BoundInputs {
        matrix: bound,
        b: bw,
        x: xw,
        ids: actual.map(|v| v.0),
        distinct,
    })
}
fn layout(d: NativeCscDescriptorV1) -> A<(Progress, u128)> {
    let p = Progress::default();
    let (r, c, z) = (
        u128::from(d.shape.rows),
        u128::from(d.shape.cols),
        u128::from(d.nnz),
    );
    // u64 inputs imply all these u128 expressions are representable.
    let lengths = [2 * r + 1 + 2 * z, 9 * r];
    let bytes = lengths.map(|v| 8 * v);
    let cap = (u64::MAX as u128)
        .min(usize::MAX as u128)
        .min(isize::MAX as u128);
    for (i, need) in bytes.into_iter().enumerate() {
        if need > cap {
            return Err(p.initial(
                St::Layout,
                input(
                    if i == 0 { Op::Plan } else { Op::Output },
                    Ic::Representation,
                    Site::default(),
                    None,
                    Some(need),
                    Some(cap),
                ),
            ));
        }
    }
    let p = Progress {
        lengths: lengths.map(|v| v as u64),
        requested_bytes: bytes,
        ..p
    };
    let total = bytes[0] + bytes[1];
    if total > u64::MAX as u128 {
        return Err(p.initial(
            St::Layout,
            input(
                Op::Plan,
                Ic::Representation,
                Site::default(),
                None,
                Some(total),
                Some(u64::MAX as u128),
            ),
        ));
    }
    Ok((p, lengths[0] + 4 * c + 265 * z + 2575 * r))
}
const TABLE: [RoleSpec; 2] = [
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::U64, true),
];
struct Draft<'j> {
    res: PhaseReservation<'j, 2>,
    scratch: Option<NativeBuffer<u64>>,
    output: Option<NativeBuffer<u64>>,
    pending: Option<Arc<OwnerInner<u64>>>,
}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(Role::RowPlan.op(), &mut self.scratch, &mut None);
        drop_shared(Role::PackedRows.op(), &mut self.output, &mut self.pending);
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::CscDefectAfterRollback);
        }
    }
}
// Reusable pay interface: the row builder/visitor cannot authorize work
// on its own. A later shared solver may borrow its existing meter.
pub(super) trait ExactRowMeter {
    type Error;
    fn pay(&mut self, stage: St, site: Site, cost: u64) -> Result<(), Self::Error>;
    fn fail(&self, stage: St, cause: Cause) -> Self::Error;
    fn completed(&mut self, _stage: St, _site: Site, _cost: u64) -> Result<(), Self::Error> {
        Ok(())
    }
}
struct Meter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    progress: Progress,
    cancel: &'c AtomicBool,
}
impl ExactRowMeter for Meter<'_, '_> {
    type Error = NativeCscDefectErrorV1;
    fn pay(&mut self, stage: St, site: Site, cost: u64) -> A<()> {
        #[cfg(test)]
        checkpoint(TestPoint::CscDefectBeforeAction { stage, site, cost });
        self.work
            .charge(cost)
            .map_err(|e| self.fail(stage, ledger(e, site)))?;
        #[cfg(test)]
        checkpoint(TestPoint::CscDefectAfterAction {
            stage,
            site,
            cost,
            work: self.work.receipt(),
        });
        check_cancel(self.cancel).map_err(|e| self.fail(stage, ledger(e, site)))?;
        #[cfg(test)]
        checkpoint(TestPoint::CscDefectBeforeData { stage, site, cost });
        Ok(())
    }
    fn fail(&self, stage: St, cause: Cause) -> Self::Error {
        self.progress.fail(stage, cause, self.work.receipt())
    }
}
fn structural<M: ExactRowMeter>(m: &M, job: &JobBudgetV1, stage: St, site: Site) -> M::Error {
    let _ = latch_invariant(job);
    m.fail(
        stage,
        input(Op::Plan, Ic::Invariant, site, None, None, None),
    )
}
pub(super) struct OriginalRowPlan<'p, 'a> {
    source: &'p BoundCsc<'a>,
    scratch: &'p [u64],
}
impl OriginalRowPlan<'_, '_> {
    pub(super) fn scratch(&self) -> &[u64] {
        self.scratch
    }
    pub(super) fn segments(&self) -> (&[u64], &[u64], &[u64]) {
        let r = self.source.descriptor.shape.rows as usize;
        let (offsets, rest) = self.scratch.split_at(r + 1);
        let (cursor, pairs) = rest.split_at(r);
        (offsets, cursor, pairs)
    }
}
#[allow(clippy::needless_range_loop)] // Every actual indexed read follows its paid action.
pub(super) fn build_original_row_plan<'p, 'a, M: ExactRowMeter>(
    source: &'p BoundCsc<'a>,
    scratch: &'p mut Vec<u64>,
    m: &mut M,
) -> Result<OriginalRowPlan<'p, 'a>, M::Error> {
    let d = source.descriptor;
    let (r, c, z) = (d.shape.rows as usize, d.shape.cols as usize, d.nnz as usize);
    let need = 2 * r + 1 + 2 * z; // checked public/native layout before this cast
    if !scratch.is_empty() || scratch.capacity() < need {
        return Err(structural(m, source.job, St::PlanInit, Site::default()));
    }
    for start in (0..need).step_by(256) {
        let count = (need - start).min(256);
        m.pay(St::PlanInit, Site::index(start), count as u64)?;
        scratch.resize(start + count, 0);
        m.completed(St::PlanInit, Site::index(start), count as u64)?;
    }
    let (offsets, rest) = scratch.split_at_mut(r + 1);
    let (cursor, pairs) = rest.split_at_mut(r);
    let mut start = 0;
    for col in 0..c {
        let site = Site::column(col);
        m.pay(St::PlanCount, site, 2)?;
        let end = source.ptr[col + 1] as usize;
        if end < start || end > z {
            return Err(structural(m, source.job, St::PlanCount, site));
        }
        m.completed(St::PlanCount, site, 2)?;
        for k in start..end {
            let site = Site::slot(col, k);
            m.pay(St::PlanCount, site, 3)?;
            let row = source.rows[k] as usize;
            if row >= r {
                return Err(structural(m, source.job, St::PlanCount, site));
            }
            offsets[row + 1] = offsets[row + 1]
                .checked_add(1)
                .ok_or_else(|| structural(m, source.job, St::PlanCount, site))?;
            m.completed(St::PlanCount, site, 3)?;
        }
        start = end;
    }
    if start != z {
        return Err(structural(m, source.job, St::PlanCount, Site::default()));
    }
    for row in 0..r {
        let site = Site::row(row);
        m.pay(St::PlanPrefix, site, 4)?;
        cursor[row] = offsets[row];
        offsets[row + 1] = offsets[row]
            .checked_add(offsets[row + 1])
            .filter(|&v| v <= d.nnz)
            .ok_or_else(|| structural(m, source.job, St::PlanPrefix, site))?;
        if row + 1 == r && offsets[row + 1] != d.nnz {
            return Err(structural(m, source.job, St::PlanPrefix, site));
        }
        m.completed(St::PlanPrefix, site, 4)?;
    }
    start = 0;
    for col in 0..c {
        let site = Site::column(col);
        m.pay(St::PlanEmit, site, 2)?;
        let end = source.ptr[col + 1] as usize;
        if end < start || end > z {
            return Err(structural(m, source.job, St::PlanEmit, site));
        }
        m.completed(St::PlanEmit, site, 2)?;
        for k in start..end {
            let site = Site::slot(col, k);
            m.pay(St::PlanEmit, site, 6)?;
            let row = source.rows[k] as usize;
            if row >= r {
                return Err(structural(m, source.job, St::PlanEmit, site));
            }
            let dst = cursor[row];
            if dst < offsets[row] || dst >= offsets[row + 1] {
                return Err(structural(m, source.job, St::PlanEmit, site));
            }
            let i = dst as usize * 2;
            pairs[i] = col as u64;
            pairs[i + 1] = k as u64;
            cursor[row] = dst + 1;
            m.completed(St::PlanEmit, site, 6)?;
        }
        start = end;
    }
    if start != z {
        return Err(structural(m, source.job, St::PlanEmit, Site::default()));
    }
    for row in 0..r {
        let site = Site::row(row);
        m.pay(St::PlanVerify, site, 2)?;
        if cursor[row] != offsets[row + 1] {
            return Err(structural(m, source.job, St::PlanVerify, site));
        }
        m.completed(St::PlanVerify, site, 2)?;
    }
    Ok(OriginalRowPlan { source, scratch })
}
// One fixed value type emitted by the shared visitor. The packed public
// sink borrows its actual words; future internal sinks can use the same
// exact witness without allocating a diagnostic owner.
pub(super) struct NativeCscDefectRowV1 {
    pub(super) words: [u64; NATIVE_CSC_DEFECT_ROW_STRIDE_V1],
}
fn finalize_row<M: ExactRowMeter>(
    bins: &Bins<67>,
    row: usize,
    m: &M,
) -> Result<NativeCscDefectRowV1, M::Error> {
    let site = Site::row(row);
    let numeric = |code| m.fail(St::RowFinalize, Cause::Numeric { code, site });
    let value = bins.finite_total(1074).map_err(|e| {
        numeric(match e {
            RoundingError::BelowRange => Nc::DefectBelowRange,
            RoundingError::AboveRange => Nc::DefectAboveRange,
        })
    })?;
    let defect = bins.defect_bounds().ok_or_else(|| numeric(Nc::Invariant))?;
    let denominator = bins
        .denominator_bounds()
        .ok_or_else(|| numeric(Nc::Invariant))?;
    Ok(NativeCscDefectRowV1 {
        words: [
            value.to_bits(),
            defect[0],
            defect[1],
            defect[2],
            defect[3],
            denominator[0],
            denominator[1],
            denominator[2],
            denominator[3],
        ],
    })
}
#[allow(clippy::needless_range_loop)] // Read b and plan pairs only after authorization.
pub(super) fn visit_exact_original_rows<M: ExactRowMeter>(
    plan: &OriginalRowPlan<'_, '_>,
    b: &[f64],
    x: &[f64],
    m: &mut M,
    mut sink: impl FnMut(usize, &[u64], &NativeCscDefectRowV1, &mut M) -> Result<(), M::Error>,
) -> Result<(), M::Error> {
    let a = plan.source;
    let (offsets, _, pairs) = plan.segments();
    let r = a.descriptor.shape.rows as usize;
    // Bound public inputs were authenticated, future solver must pass its
    // actual private candidate; never scan unused x entries.
    if b.len() != r || x.len() != a.descriptor.shape.cols as usize {
        return Err(structural(m, a.job, St::RowInit, Site::default()));
    }
    for row in 0..r {
        let (start, end, words) = {
            let site = Site::row(row);
            m.pay(St::RowInit, site, 512)?;
            let bv = b[row];
            if !bv.is_finite() {
                return Err(m.fail(
                    St::RowInit,
                    input(Op::B, Ic::NonFinite, site, Some(bv.to_bits()), None, None),
                ));
            }
            let mut bins = Bins::<67>::default();
            let (negative, mantissa, shift) = parts(bv);
            checked_add_product(bins.side(negative), shift + 1074, u128::from(mantissa))
                .ok_or_else(|| {
                    m.fail(
                        St::RowInit,
                        Cause::Numeric {
                            code: Nc::Invariant,
                            site,
                        },
                    )
                })?;
            let start = offsets[row] as usize;
            let end = offsets[row + 1] as usize;
            for k in start..end {
                let mut site = Site {
                    index: Some((2 * r + 1 + 2 * k) as u64),
                    ..Site::row(row)
                };
                m.pay(St::RowTerm, site, 256)?;
                let col = pairs[2 * k] as usize;
                let slot = pairs[2 * k + 1] as usize;
                site.column = Some(col as u64);
                site.slot = Some(slot as u64);
                let av = a.values[slot];
                let xv = x[col];
                if !av.is_finite() || !xv.is_finite() {
                    let (operand, word) = if !av.is_finite() {
                        (Op::Values, av)
                    } else {
                        (Op::X, xv)
                    };
                    return Err(m.fail(
                        St::RowTerm,
                        input(
                            operand,
                            Ic::NonFinite,
                            site,
                            Some(word.to_bits()),
                            None,
                            None,
                        ),
                    ));
                }
                let (na, ma, ea) = parts(av);
                let (nx, mx, ex) = parts(xv);
                checked_add_product(
                    bins.side(na == nx),
                    ea + ex,
                    u128::from(ma) * u128::from(mx),
                )
                .ok_or_else(|| {
                    m.fail(
                        St::RowTerm,
                        Cause::Numeric {
                            code: Nc::Invariant,
                            site,
                        },
                    )
                })?;
                m.completed(St::RowTerm, site, 256)?;
            }
            m.pay(St::RowFinalize, Site::row(row), 2048)?;
            let words = finalize_row(&bins, row, m)?;
            (start, end, words)
        };
        // Bins row-local state is no longer live; sink has a compact result.
        sink(row, &pairs[2 * start..2 * end], &words, m)?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) struct CscDefectPlanObservationV1<'a> {
    pub input_owner_ids: [ResourceOwnerIdV1; 5],
    pub ptr: &'a [u64],
    pub rows: &'a [u64],
    pub values: &'a [f64],
    pub b: &'a [f64],
    pub x: &'a [f64],
    pub scratch: &'a [u64],
    pub offsets: &'a [u64],
    pub cursor: &'a [u64],
    pub pairs: &'a [u64],
    pub requested_bytes: [u128; 2],
    pub actual_capacity_bytes: [u64; 2],
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CscDefectRowObservationPhaseV1 {
    BeforeEmit,
    AfterEmit,
}
#[cfg(test)]
pub(crate) struct CscDefectRowObservationV1<'a> {
    pub phase: CscDefectRowObservationPhaseV1,
    pub row: u64,
    pub pair_words: &'a [u64],
    pub row_words: &'a [u64; 9],
    pub packed: &'a [u64],
}
#[cfg(test)]
type PlanProbe = Option<Box<dyn for<'a> FnMut(CscDefectPlanObservationV1<'a>)>>;
#[cfg(test)]
type RowProbe = Option<Box<dyn for<'a> FnMut(CscDefectRowObservationV1<'a>)>>;
#[cfg(test)]
thread_local! {
    pub(crate) static TEST_CSC_DEFECT_PLAN_PROBE:std::cell::RefCell<PlanProbe>=const {std::cell::RefCell::new(None)};
    pub(crate) static TEST_CSC_DEFECT_ROW_PROBE:std::cell::RefCell<RowProbe>=const {std::cell::RefCell::new(None)};
}
#[cfg(test)]
fn observe_row(
    phase: CscDefectRowObservationPhaseV1,
    row: usize,
    pair_words: &[u64],
    row_words: &[u64; 9],
    packed: &[u64],
) {
    TEST_CSC_DEFECT_ROW_PROBE.with(|p| {
        if let Some(probe) = p.borrow_mut().as_mut() {
            probe(CscDefectRowObservationV1 {
                phase,
                row: row as u64,
                pair_words,
                row_words,
                packed,
            });
        }
    });
}
fn run_rows(
    inputs: &BoundInputs<'_>,
    scratch: &mut Vec<u64>,
    packed: &mut Vec<u64>,
    m: &mut Meter<'_, '_>,
) -> A<()> {
    let plan = build_original_row_plan(&inputs.matrix, scratch, m)?;
    #[cfg(test)]
    TEST_CSC_DEFECT_PLAN_PROBE.with(|p| {
        if let Some(probe) = p.borrow_mut().as_mut() {
            let (offsets, cursor, pairs) = plan.segments();
            probe(CscDefectPlanObservationV1 {
                input_owner_ids: inputs.ids,
                ptr: inputs.matrix.ptr,
                rows: inputs.matrix.rows,
                values: inputs.matrix.values,
                b: inputs.b,
                x: inputs.x,
                scratch: plan.scratch,
                offsets,
                cursor,
                pairs,
                requested_bytes: m.progress.requested_bytes,
                actual_capacity_bytes: m.progress.actual.map(|v| v.expect("accepted role")),
            });
        }
    });
    visit_exact_original_rows(&plan, inputs.b, inputs.x, m, |row, pairs, value, m| {
        #[cfg(test)]
        observe_row(
            CscDefectRowObservationPhaseV1::BeforeEmit,
            row,
            pairs,
            &value.words,
            packed,
        );
        #[cfg(not(test))]
        let _ = pairs;
        m.pay(
            St::RowEmit,
            Site::row(row),
            NATIVE_CSC_DEFECT_ROW_STRIDE_V1 as u64,
        )?;
        let unavailable = || {
            let _ = latch_invariant(inputs.matrix.job);
            m.fail(
                St::RowEmit,
                input(Op::Output, Ic::Invariant, Site::row(row), None, None, None),
            )
        };
        let Some(end) = packed
            .len()
            .checked_add(NATIVE_CSC_DEFECT_ROW_STRIDE_V1)
            .filter(|&v| v <= packed.capacity() && v as u64 <= m.progress.lengths[1])
        else {
            return Err(unavailable());
        };
        if packed.len() != NATIVE_CSC_DEFECT_ROW_STRIDE_V1 * row {
            return Err(unavailable());
        }
        packed.extend_from_slice(&value.words);
        debug_assert_eq!(packed.len(), end);
        m.progress.rows_written += 1;
        #[cfg(test)]
        observe_row(
            CscDefectRowObservationPhaseV1::AfterEmit,
            row,
            pairs,
            &value.words,
            packed,
        );
        Ok(())
    })
}
impl JobBudgetV1 {
    pub fn exact_csc_row_defect_v1<'j>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        b: &PinnedF64V1<'_>,
        x: &PinnedF64V1<'_>,
        cancel: &AtomicBool,
    ) -> A<(PinnedU64V1<'j>, NativeCscDefectReceiptV1)> {
        let inputs = bind_inputs(self, matrix, b, x, cancel)?;
        let (mut progress, total) = layout(inputs.matrix.descriptor)?;
        let mut draft = Draft {
            res: PhaseReservation::new(self, &TABLE),
            scratch: None,
            output: None,
            pending: None,
        };
        draft
            .res
            .admit_stage::<2, 1>([0, 1], progress.lengths, total, cancel)
            .map_err(|e| {
                progress.native(
                    St::Admit,
                    e.role.map(|v| Role::ALL[v]),
                    e.phase,
                    e.error,
                    None,
                    WorkPrepayReceiptV1::default(),
                )
            })?;
        #[cfg(test)]
        checkpoint(TestPoint::CscDefectAfterReservation);
        let (_, actual) =
            allocate_shared(&draft.res, Role::RowPlan.op(), &mut draft.scratch, cancel).map_err(
                |e| {
                    progress.native(
                        St::Allocate,
                        Some(Role::RowPlan),
                        e.phase,
                        e.error,
                        e.actual,
                        WorkPrepayReceiptV1::default(),
                    )
                },
            )?;
        progress.actual[0] = Some(actual);
        let (_, actual) =
            allocate_shared(&draft.res, Role::PackedRows.op(), &mut draft.output, cancel).map_err(
                |e| {
                    progress.native(
                        St::Allocate,
                        Some(Role::PackedRows),
                        e.phase,
                        e.error,
                        e.actual,
                        WorkPrepayReceiptV1::default(),
                    )
                },
            )?;
        progress.actual[1] = Some(actual);
        let (progress, work) = {
            let mut m = Meter {
                work: WorkPrepayV1::with_ceiling(self, cancel, total),
                progress,
                cancel,
            };
            m.work
                .barrier(total)
                .map_err(|e| m.fail(St::Admit, ledger(e, Site::default())))?;
            #[cfg(test)]
            checkpoint(TestPoint::CscDefectAfterInitialBarrier {
                work: m.work.receipt(),
            });
            run_rows(
                &inputs,
                draft.scratch.as_mut().expect("accepted plan").get_mut(),
                draft
                    .output
                    .as_mut()
                    .expect("accepted packed output")
                    .get_mut(),
                &mut m,
            )?;
            let progress = m.progress;
            let before = m.work.receipt();
            if progress.rows_written != inputs.matrix.descriptor.shape.rows
                || before.authorized != total
            {
                return Err(structural(&m, self, St::Seal, Site::default()));
            }
            let work = m
                .work
                .seal()
                .map_err(|e| progress.fail(St::Seal, ledger(e, Site::default()), before))?;
            (progress, work)
        };
        release_scratch_shared(
            &mut draft.res,
            Role::RowPlan.op(),
            &mut draft.scratch,
            progress.actual[0],
            cancel,
        )
        .map_err(|e| {
            progress.native(
                St::ScratchRelease,
                Some(Role::RowPlan),
                e.phase,
                e.error,
                e.actual,
                work,
            )
        })?;
        prepare_shared(
            &draft.res,
            Role::PackedRows.op(),
            &mut draft.output,
            &mut draft.pending,
            progress.actual[1],
            cancel,
        )
        .map_err(|e| {
            progress.native(
                St::OutputPrepare,
                Some(Role::PackedRows),
                e.phase,
                e.error,
                e.actual,
                work,
            )
        })?;
        let pending = Arc::get_mut(draft.pending.as_mut().expect("actual prepared rows"))
            .expect("unique pending owner");
        let receipt = NativeCscDefectReceiptV1 {
            source: inputs.matrix.descriptor,
            b_owner_id: inputs.ids[3],
            x_owner_id: inputs.ids[4],
            output_owner_id: pending.id,
            distinct_input_bytes: inputs.distinct,
            lengths: progress.lengths,
            requested_bytes: progress.requested_bytes,
            actual_capacity_bytes: progress.actual.map(|v| v.expect("accepted role")),
            rows_written: progress.rows_written,
            work,
        };
        #[cfg(test)]
        checkpoint(TestPoint::CscDefectBeforeCommit);
        let [key] = draft
            .res
            .commit_set([PendingCommitMember::from_unique(1, pending)], cancel)
            .map_err(|e| progress.native(St::Commit, None, Phase::Commit, e, None, work))?;
        #[cfg(test)]
        checkpoint(TestPoint::CscDefectAfterCommit);
        Ok((
            PinnedU64V1 {
                job: self,
                key,
                owner: TrackedU64V1 {
                    inner: draft.pending.take().expect("committed rows"),
                },
            },
            receipt,
        ))
    }
}

// Disjoint actual metadata frames. No numerical data arrays counted here
// except the real bounded row Bins/magnitude locals; scratch/output actual
// capacities are separately reserved. Keep common caller controls once.
const COMMON: usize = size_of::<&JobBudgetV1>()
    + size_of::<&CanonicalCscViewV1>()
    + 2 * size_of::<&PinnedF64V1>()
    + size_of::<&AtomicBool>()
    + size_of::<Progress>()
    + size_of::<[usize; 16]>();
const ENTRY: usize = COMMON
    + size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<PinEntry>()
    + 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<NativeCscDescriptorV1>()
    + size_of::<[(ResourceOwnerIdV1, u64); 5]>()
    + size_of::<BoundInputs>()
    + size_of::<SourceBindingError>()
    + size_of::<NativeCscDefectErrorV1>()
    + size_of::<[usize; 16]>();
const ACTIVE: usize = COMMON + size_of::<BoundInputs>() + size_of::<Draft>() + size_of::<u128>();
const ADMIT: usize = ACTIVE
    + size_of::<ContextInner>()
    + size_of::<ResolvedResourcePolicyV1>() * 2
    + size_of::<JobEntry>() * 2
    + size_of::<ReservationEntry>() * 2
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<RoleFailure>()
    + size_of::<StageFailure>()
    + size_of::<OwnerInner<u64>>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<NativeCscDefectErrorV1>()
    + size_of::<[usize; 32]>();
const PAY: usize = size_of::<ContextInner>()
    + size_of::<JobBudgetV1>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<WorkPrepayReceiptV1>()
    + 2 * size_of::<E>()
    + size_of::<[u128; 12]>()
    + size_of::<[usize; 16]>();
const ROW_COMMON: usize = ACTIVE
    + size_of::<Meter>()
    + size_of::<OriginalRowPlan>()
    + size_of::<[&[u64]; 3]>()
    + size_of::<[&[f64]; 2]>()
    + size_of::<&mut Vec<u64>>()
    + size_of::<Site>()
    + size_of::<[usize; 24]>();
const PLAN: usize = ACTIVE
    + size_of::<Meter>()
    + size_of::<[&mut [u64]; 3]>()
    + size_of::<Site>()
    + size_of::<[usize; 24]>()
    + PAY
    + size_of::<NativeCscDefectErrorV1>();
const ROW_ACCUMULATE: usize =
    ROW_COMMON + size_of::<Bins<67>>() + PAY + size_of::<NativeCscDefectErrorV1>();
// sign_magnitude existing helper copies two sign arrays and returns a
// difference. finite_total then owns magnitude and bound, then rounded
// magnitude; count a conservative four fixed arrays in this one bounded
// arithmetic phase, not simultaneous with pay or allocator lock.
const ROW_FINALIZE: usize = ROW_COMMON
    + size_of::<Bins<67>>()
    + 4 * size_of::<[u64; 67]>()
    + size_of::<NativeCscDefectRowV1>()
    + size_of::<[[u64; 4]; 2]>()
    + size_of::<NativeCscDefectErrorV1>()
    + size_of::<[usize; 24]>();
const EMIT: usize =
    ROW_COMMON + size_of::<NativeCscDefectRowV1>() + PAY + size_of::<NativeCscDefectErrorV1>();
// NativeBuffer moves during raw cleanup; preparing a committed owner moves
// its Vec instead. Price the larger real sequential temporary plus the
// actual role operation token, not a second simultaneous data allocation.
const TERMINAL_MOVED_CONTROL: usize = {
    let raw = size_of::<Option<NativeBuffer<u64>>>();
    let owner = size_of::<Option<Vec<u64>>>() + size_of::<&mut OwnerInner<u64>>();
    size_of::<RoleOp>() + if raw > owner { raw } else { owner }
};
const TERMINAL: usize = ACTIVE
    + TERMINAL_MOVED_CONTROL
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<NativeCscDefectReceiptV1>()
    + size_of::<ContextInner>()
    + 2 * size_of::<ResolvedResourcePolicyV1>()
    + 2 * size_of::<JobEntry>()
    + 2 * size_of::<ReservationEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<PendingCommitMember>()
    + size_of::<CommitKeyRecord>()
    + 2 * size_of::<RoleRecord>()
    + size_of::<OwnerInner<u64>>()
    + size_of::<RoleFailure>()
    + size_of::<NativeCscDefectErrorV1>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + size_of::<[usize; 32]>();
pub const NATIVE_CSC_DEFECT_METADATA_ROLES_V1: [usize; 7] = [
    ENTRY,
    ADMIT,
    PLAN,
    ROW_ACCUMULATE,
    ROW_FINALIZE,
    EMIT,
    TERMINAL,
];
const _: () = {
    let mut i = 0;
    while i < NATIVE_CSC_DEFECT_METADATA_ROLES_V1.len() {
        assert!(NATIVE_CSC_DEFECT_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};
