//! Reusable explicit general sparse row-pivoted LU on genuine canonical CSC.
#![allow(clippy::result_large_err)]
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::context_csc_defect::{
    BoundCsc, ExactRowMeter, OriginalRowPlan, bind_csc, build_original_row_plan,
    visit_exact_original_rows,
};
use super::context_gmres::{exact_product_equal, exact_subtract};
use super::*;
use crate::dyadic::parts;
use std::cmp::Ordering;

const NIL: u64 = u64::MAX;
macro_rules! rec {
    (struct $n:ident $b:tt) => {#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct $n $b};
    (enum $n:ident $b:tt) => {#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum $n $b};
}
rec!(
    enum NativeCscLuBackendV1 {
        NativeRowPivotV1,
    }
);
rec!(
    enum NativeCscLuProfileV1 {
        OrdinaryF64,
        CertifiedPivots,
    }
);
rec!(
    enum NativeCscLuScalingV1 {
        None,
        ExactPowerOfTwoRows,
    }
);
rec!(
    struct NativeCscLuPolicyV1 {
        pub backend: NativeCscLuBackendV1,
        pub profile: NativeCscLuProfileV1,
        pub scaling: NativeCscLuScalingV1,
        pub fill_slots: u64,
    }
);
rec!(
    enum NativeCscLuRankEvidenceV1 {
        NumericalOnly { pivots: u64 },
        ProvenNonSingular { pivots: u64 },
    }
);
rec!(
    struct NativeCscLuDescriptorV1 {
        pub source: NativeCscDescriptorV1,
        pub policy: NativeCscLuPolicyV1,
        pub placements: u64,
        pub fill_insertions: u64,
        pub pivots: u64,
        pub rank: NativeCscLuRankEvidenceV1,
        pub factor_owner_ids: [ResourceOwnerIdV1; 2],
        pub factor_capacity_bytes: [u64; 2],
    }
);
pub struct NativeCscLuFactorV1<'j> {
    index: PinnedU64V1<'j>,
    values: PinnedF64V1<'j>,
    desc: NativeCscLuDescriptorV1,
}
impl NativeCscLuFactorV1<'_> {
    pub fn descriptor(&self) -> NativeCscLuDescriptorV1 {
        self.desc
    }
    pub fn index_words(&self) -> &[u64] {
        self.index.as_slice()
    }
    pub fn factor_values(&self) -> &[f64] {
        self.values.as_slice()
    }

    /// Share the actual immutable factor owners, retaining origin job authority.
    pub fn share(&self) -> TrackedNativeCscLuFactorV1 {
        TrackedNativeCscLuFactorV1 {
            job: self.index.job.key,
            desc: self.desc,
            index: self.index.share(),
            values: self.values.share(),
        }
    }
}
/// Opaque immutable factor issued only by successful native factorization.
#[derive(Clone)]
pub struct TrackedNativeCscLuFactorV1 {
    job: Key,
    desc: NativeCscLuDescriptorV1,
    index: TrackedU64V1,
    values: TrackedF64V1,
}
impl std::fmt::Debug for TrackedNativeCscLuFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedNativeCscLuFactorV1")
            .field("descriptor", &self.desc)
            .finish()
    }
}
impl PartialEq for TrackedNativeCscLuFactorV1 {
    fn eq(&self, other: &Self) -> bool {
        self.same_owner(other)
    }
}
impl Eq for TrackedNativeCscLuFactorV1 {}
impl TrackedNativeCscLuFactorV1 {
    pub fn descriptor(&self) -> NativeCscLuDescriptorV1 {
        self.desc
    }
    pub fn same_owner(&self, other: &Self) -> bool {
        self.job == other.job
            && self.desc == other.desc
            && self.index.same_owner(&other.index)
            && self.values.same_owner(&other.values)
    }
}
impl JobBudgetV1 {
    /// Reacquire two genuine pins in the original live job; no factor scan.
    pub fn pin_native_csc_lu_factor<'j>(
        &'j self,
        source: &TrackedNativeCscLuFactorV1,
        cancel: &AtomicBool,
    ) -> A<NativeCscLuFactorV1<'j>> {
        let report = Report::new(Progress::Factor(FP::default()));
        let err = |cause| report.init(St::Bind, cause);
        {
            let g = self.ctx.admission(cancel).map_err(|e| err(ledger(e)))?;
            g.job(self.key).map_err(|e| err(ledger(e)))?;
            if !Arc::ptr_eq(&self.ctx, &source.index.inner.ctx)
                || !Arc::ptr_eq(&self.ctx, &source.values.inner.ctx)
            {
                return Err(err(input(Code::ForeignContext)));
            }
            if source.job != self.key {
                return Err(err(input(Code::WrongJob)));
            }
        }
        let factor = NativeCscLuFactorV1 {
            index: self
                .pin_u64(&source.index, cancel)
                .map_err(|e| err(ledger(e)))?,
            values: self
                .pin_f64(&source.values, cancel)
                .map_err(|e| err(ledger(e)))?,
            desc: source.desc,
        };
        {
            let mut g = self.ctx.admission(cancel).map_err(|e| err(ledger(e)))?;
            g.job(self.key).map_err(|e| err(ledger(e)))?;
            let idx = self
                .bind_source(
                    &mut g,
                    factor.index.job,
                    factor.index.key,
                    &factor.index.owner.inner,
                )
                .map_err(|e| err(map_source(e)))?;
            let val = self
                .bind_source(
                    &mut g,
                    factor.values.job,
                    factor.values.key,
                    &factor.values.owner.inner,
                )
                .map_err(|e| err(map_source(e)))?;
            if !factor_consistent(&factor, idx, val) {
                g.health = H::InvariantUnavailable;
                return Err(err(input(Code::Invariant)));
            }
        }
        check_cancel(cancel).map_err(|e| err(ledger(e)))?;
        Ok(factor)
    }
}
rec!(
    enum NativeCscLuAuditV1 {
        RoundedComponentwise,
        ExactComponentwise,
    }
);
rec!(
    struct NativeCscLuSolvePolicyV1 {
        pub audit: NativeCscLuAuditV1,
        pub relative_tolerance_bits: u64,
    }
);
rec!(
    struct NativeCscLuRatioV1 {
        pub row: u64,
        pub numerator_mantissa: u64,
        pub denominator_mantissa: u64,
        pub numerator_exponent: i32,
        pub denominator_exponent: i32,
    }
);
rec!(
    enum NativeCscLuAuditEvidenceV1 {
        Rounded {
            row: u64,
            ratio_bits: u64,
        },
        Exact {
            lower: NativeCscLuRatioV1,
            upper: NativeCscLuRatioV1,
        },
    }
);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeCscLuFactorProgressV1 {
    pub initialized: [u64; 4],
    pub scaling_columns: u64,
    pub scaling_entries: u64,
    pub scaled_rows: u64,
    pub ingest_columns: u64,
    pub ingested: u64,
    pub pivot_scans: u64,
    pub eliminate_scans: u64,
    pub multipliers: u64,
    pub map_visits: u64,
    pub update_visits: u64,
    pub updates: u64,
    pub fill_insertions: u64,
    pub pivots: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeCscLuSolveProgressV1 {
    pub forward_rows: u64,
    pub forward_visits: u64,
    pub forward_terms: u64,
    pub backward_rows: u64,
    pub backward_visits: u64,
    pub backward_terms: u64,
    pub plan_initialized: u64,
    pub plan_count_columns: u64,
    pub plan_count_entries: u64,
    pub plan_prefix_rows: u64,
    pub plan_emit_columns: u64,
    pub plan_emit_entries: u64,
    pub plan_verify_rows: u64,
    pub audited_rows: u64,
    pub audit_terms: u64,
}
rec!(
    enum NativeCscLuProgressV1 {
        Factor(NativeCscLuFactorProgressV1),
        Solve(NativeCscLuSolveProgressV1),
    }
);
rec!(
    struct NativeCscLuFactorReceiptV1 {
        pub descriptor: NativeCscLuDescriptorV1,
        pub progress: NativeCscLuFactorProgressV1,
        pub lengths: [u64; 4],
        pub requested_bytes: [u128; 4],
        pub actual_capacity_bytes: [Option<u64>; 4],
        pub work: WorkPrepayReceiptV1,
    }
);
rec!(
    struct NativeCscLuSolveReceiptV1 {
        pub factor: NativeCscLuDescriptorV1,
        pub rhs_owner_id: ResourceOwnerIdV1,
        pub output_owner_id: ResourceOwnerIdV1,
        pub output_capacity_bytes: u64,
        pub distinct_input_bytes: u128,
        pub policy: NativeCscLuSolvePolicyV1,
        pub audit: NativeCscLuAuditEvidenceV1,
        pub progress: NativeCscLuSolveProgressV1,
        pub lengths: [u64; 2],
        pub requested_bytes: [u128; 2],
        pub actual_capacity_bytes: [u64; 2],
        pub work: WorkPrepayReceiptV1,
    }
);
rec!(
    enum NativeCscLuStageV1 {
        Bind,
        Validate,
        Metadata,
        Admit,
        Allocate,
        Initialize,
        ScaleScan,
        ScaleRow,
        Ingest,
        PivotStart,
        PivotScan,
        PivotRecord,
        EliminateScan,
        Multiplier,
        MapRow,
        UpdateVisit,
        UpdateValue,
        InsertFill,
        Finalize,
        Forward,
        Backward,
        AuditPlan,
        AuditRows,
        ScratchRelease,
        Seal,
        Prepare,
        Commit,
    }
);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeCscLuSiteV1 {
    pub row: Option<u64>,
    pub column: Option<u64>,
    pub slot: Option<u64>,
    pub index: Option<u64>,
}
rec!(
    enum NativeCscLuFailureCodeV1 {
        ForeignContext,
        WrongJob,
        WrongSource,
        Shape,
        Capacity,
        Overflow,
        InvalidTolerance,
        NonFinite,
        NumericalPivotUnavailable,
        SingularZeroColumn,
        UnprovenPivot,
        NumericArithmetic,
        ScaleArithmetic,
        FillLimit,
        AuditArithmetic,
        ResidualRejected,
        Invariant,
    }
);
rec!(
    enum NativeCscLuRoleV1 {
        FactorIndex,
        FactorValue,
        EliminateIndex,
        IntervalValues,
        Output,
        RowPlan,
    }
);
rec!(
    enum NativeCscLuCauseV1 {
        Input {
            code: NativeCscLuFailureCodeV1,
            raw_word: Option<u64>,
            need: Option<u128>,
            cap: Option<u128>,
        },
        Numeric {
            code: NativeCscLuFailureCodeV1,
            raw_word: Option<u64>,
            bound_bits: Option<[u64; 2]>,
        },
        Ledger {
            role: Option<NativeCscLuRoleV1>,
            phase: Option<GroupPhaseV1>,
            error: ResourceLedgerErrorV1,
        },
        Defect {
            stage: NativeCscDefectStageV1,
            cause: NativeCscDefectCauseV1,
        },
        Residual {
            evidence: NativeCscLuAuditEvidenceV1,
            tolerance_bits: u64,
        },
    }
);
rec!(
    struct NativeCscLuErrorV1 {
        pub stage: NativeCscLuStageV1,
        pub site: NativeCscLuSiteV1,
        pub cause: NativeCscLuCauseV1,
        pub progress: NativeCscLuProgressV1,
        pub lengths: [u64; 4],
        pub requested_bytes: [u128; 4],
        pub actual_capacity_bytes: [Option<u64>; 4],
        pub work: WorkPrepayReceiptV1,
    }
);
use NativeCscLuAuditEvidenceV1 as Evidence;
use NativeCscLuAuditV1 as Audit;
use NativeCscLuCauseV1 as Cause;
use NativeCscLuErrorV1 as Error;
use NativeCscLuFactorProgressV1 as FP;
use NativeCscLuFailureCodeV1 as Code;
use NativeCscLuProfileV1 as Profile;
use NativeCscLuProgressV1 as Progress;
use NativeCscLuRatioV1 as Ratio;
use NativeCscLuRoleV1 as LuRole;
use NativeCscLuScalingV1 as Scale;
use NativeCscLuSiteV1 as Site;
use NativeCscLuSolveProgressV1 as XP;
use NativeCscLuStageV1 as St;
type A<T> = Result<T, Error>;
fn input(code: Code) -> Cause {
    Cause::Input {
        code,
        raw_word: None,
        need: None,
        cap: None,
    }
}
fn numeric(code: Code, word: Option<f64>, interval: Option<Interval>) -> Cause {
    Cause::Numeric {
        code,
        raw_word: word.map(f64::to_bits),
        bound_bits: interval.map(|q| [q.lo.to_bits(), q.hi.to_bits()]),
    }
}
fn ledger(error: E) -> Cause {
    Cause::Ledger {
        role: None,
        phase: None,
        error,
    }
}
fn at(row: usize, col: usize, slot: u64) -> Site {
    Site {
        row: Some(row as u64),
        column: Some(col as u64),
        slot: Some(slot),
        index: None,
    }
}
fn column(k: usize) -> Site {
    Site {
        column: Some(k as u64),
        ..Site::default()
    }
}
fn row(k: usize) -> Site {
    Site {
        row: Some(k as u64),
        ..Site::default()
    }
}
fn index(k: usize) -> Site {
    Site {
        index: Some(k as u64),
        ..Site::default()
    }
}
impl LuRole {
    fn ix(self) -> usize {
        match self {
            Self::FactorIndex | Self::Output => 0,
            Self::FactorValue | Self::RowPlan => 1,
            Self::EliminateIndex => 2,
            Self::IntervalValues => 3,
        }
    }
    fn op(self) -> RoleOp {
        RoleOp::csc_lu(self.ix())
    }
}
const FACTOR_ROLES: [LuRole; 4] = [
    LuRole::FactorIndex,
    LuRole::FactorValue,
    LuRole::EliminateIndex,
    LuRole::IntervalValues,
];
const SOLVE_ROLES: [LuRole; 2] = [LuRole::Output, LuRole::RowPlan];

#[derive(Clone, Copy)]
struct Report {
    progress: Progress,
    lengths: [u64; 4],
    requested: [u128; 4],
    actual: [Option<u64>; 4],
}
impl Report {
    fn new(progress: Progress) -> Self {
        Self {
            progress,
            lengths: [0; 4],
            requested: [0; 4],
            actual: [None; 4],
        }
    }
    fn lengths(&mut self, ls: [u64; 4]) {
        self.lengths = ls;
        self.requested = ls.map(|v| u128::from(v) * 8);
    }
    fn fail(self, stage: St, site: Site, cause: Cause, work: WorkPrepayReceiptV1) -> Error {
        Error {
            stage,
            site,
            cause,
            progress: self.progress,
            lengths: self.lengths,
            requested_bytes: self.requested,
            actual_capacity_bytes: self.actual,
            work,
        }
    }
    fn init(self, stage: St, cause: Cause) -> Error {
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
        role: Option<LuRole>,
        phase: Phase,
        error: E,
        actual: Option<u64>,
        work: WorkPrepayReceiptV1,
    ) -> Error {
        if let (Some(role), Some(cap)) = (role, actual) {
            self.actual[role.ix()] = Some(cap);
        }
        self.fail(
            stage,
            Site::default(),
            Cause::Ledger {
                role,
                phase: Some(phase),
                error,
            },
            work,
        )
    }
}
struct Meter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    job: &'j JobBudgetV1,
    cancel: &'c AtomicBool,
    report: Report,
}
impl Meter<'_, '_> {
    fn receipt(&self) -> WorkPrepayReceiptV1 {
        self.work.receipt()
    }
    fn fail(&self, stage: St, site: Site, cause: Cause) -> Error {
        self.report.fail(stage, site, cause, self.receipt())
    }
    fn inv(&self, stage: St, site: Site) -> Error {
        self.fail(stage, site, ledger(latch_invariant(self.job)))
    }
    fn pay(&mut self, stage: St, site: Site, cost: u64) -> A<()> {
        self.work
            .charge(cost)
            .map_err(|e| self.fail(stage, site, ledger(e)))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativeCscLuAfterAction {
            stage,
            site,
            cost,
            work: self.receipt(),
        });
        check_cancel(self.cancel).map_err(|e| self.fail(stage, site, ledger(e)))
    }
    fn fp(&mut self) -> &mut FP {
        match &mut self.report.progress {
            Progress::Factor(p) => p,
            _ => unreachable!(),
        }
    }
    fn xp(&mut self) -> &mut XP {
        match &mut self.report.progress {
            Progress::Solve(p) => p,
            _ => unreachable!(),
        }
    }
    fn factor_progress(&self) -> FP {
        match self.report.progress {
            Progress::Factor(p) => p,
            _ => unreachable!(),
        }
    }
    fn solve_progress(&self) -> XP {
        match self.report.progress {
            Progress::Solve(p) => p,
            _ => unreachable!(),
        }
    }
    fn stage_err(&self, roles: &[LuRole], e: StageFailure) -> Error {
        self.report.native(
            St::Admit,
            e.role.and_then(|i| roles.get(i).copied()),
            e.phase,
            e.error,
            None,
            self.receipt(),
        )
    }
    fn native(&self, stage: St, role: LuRole, e: RoleFailure) -> Error {
        self.report.native(
            stage,
            Some(role),
            e.phase,
            e.error,
            e.actual,
            self.receipt(),
        )
    }
    fn allocate<T: NativeElement, const N: usize>(
        &mut self,
        res: &PhaseReservation<'_, N>,
        role: LuRole,
        holder: &mut Option<NativeBuffer<T>>,
    ) -> A<()> {
        let (_, actual) = allocate_shared(res, role.op(), holder, self.cancel)
            .map_err(|e| self.native(St::Allocate, role, e))?;
        self.report.actual[role.ix()] = Some(actual);
        Ok(())
    }
}
fn binding(c: NativeCscDefectCauseV1) -> Cause {
    match c {
        NativeCscDefectCauseV1::Input { code, .. } => input(match code {
            NativeCscDefectInputCodeV1::ForeignContext => Code::ForeignContext,
            NativeCscDefectInputCodeV1::WrongJob => Code::WrongJob,
            _ => Code::WrongSource,
        }),
        NativeCscDefectCauseV1::Ledger { error, .. } => ledger(error),
        _ => input(Code::Invariant),
    }
}
fn map_source(e: SourceBindingError) -> Cause {
    match e {
        SourceBindingError::ForeignContext => input(Code::ForeignContext),
        SourceBindingError::WrongJob => input(Code::WrongJob),
        SourceBindingError::Ledger(e) => ledger(e),
    }
}
fn authenticate<'a>(
    job: &'a JobBudgetV1,
    matrix: &'a CanonicalCscViewV1<'_>,
    cancel: &AtomicBool,
    r: Report,
) -> A<BoundCsc<'a>> {
    let err = |c| r.init(St::Bind, c);
    let mut g = job.ctx.admission(cancel).map_err(|e| err(ledger(e)))?;
    g.job(job.key).map_err(|e| err(ledger(e)))?;
    if !Arc::ptr_eq(&job.ctx, &matrix._job.ctx) {
        return Err(err(input(Code::ForeignContext)));
    }
    if job.key != matrix._job.key {
        return Err(err(input(Code::WrongJob)));
    }
    let d = matrix.descriptor();
    if d.ptr_owner != matrix.ptr_pin.owner_id()
        || d.ptr_capacity_bytes != matrix.ptr_pin.capacity_bytes()
        || d.row_owner != matrix.row_pin.owner_id()
        || d.row_capacity_bytes != matrix.row_pin.capacity_bytes()
        || d.value_owner != matrix.value_pin.owner_id()
        || d.value_capacity_bytes != matrix.value_pin.capacity_bytes()
    {
        return Err(err(input(Code::WrongSource)));
    }
    let a = bind_csc(job, &mut g, matrix).map_err(|c| err(binding(c)))?;
    drop(g);
    Ok(a)
}
pub(crate) fn native_csc_lu_factor_lengths_v1(
    n: u64,
    z: u64,
    p: NativeCscLuPolicyV1,
) -> Result<[u64; 4], Cause> {
    if n == 0 {
        return Err(input(Code::Shape));
    }
    let c = p.fill_slots;
    if c < n.max(z) || u128::from(c) > u128::from(n) * u128::from(n) {
        return Err(Cause::Input {
            code: Code::Capacity,
            raw_word: None,
            need: Some(u128::from(n.max(z))),
            cap: Some(u128::from(c)),
        });
    }
    let err = || input(Code::Overflow);
    let l = [
        n.checked_add(c)
            .and_then(|x| x.checked_mul(4))
            .ok_or_else(err)?,
        c,
        n.checked_mul(if p.scaling == Scale::None { 4 } else { 6 })
            .ok_or_else(err)?,
        if p.profile == Profile::CertifiedPivots {
            c.checked_mul(2).ok_or_else(err)?
        } else {
            0
        },
    ];
    if l.iter().any(|&x| u128::from(x) * 8 > isize::MAX as u128)
        || l.iter().map(|&x| u128::from(x) * 8).sum::<u128>() > u64::MAX as u128
    {
        return Err(err());
    }
    Ok(l)
}
fn lengths(n: u64, z: u64, p: NativeCscLuPolicyV1, r: &mut Report) -> A<()> {
    let l =
        native_csc_lu_factor_lengths_v1(n, z, p).map_err(|cause| r.init(St::Validate, cause))?;
    r.lengths(l);
    Ok(())
}
pub(crate) fn native_csc_lu_solve_lengths_v1(n: u64, z: u64) -> Option<[u64; 2]> {
    let l = n.checked_add(z)?.checked_mul(2)?.checked_add(1)?;
    (u128::from(l) * 8 <= isize::MAX as u128).then_some([n, l])
}
const FACTOR_TABLE: [RoleSpec; 4] = [
    RoleSpec::new(NativePrimitive::U64, true),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::U64, false),
    RoleSpec::new(NativePrimitive::F64, false),
];
struct FactorDraft<'j> {
    res: PhaseReservation<'j, 4>,
    idx: Option<NativeBuffer<u64>>,
    val: Option<NativeBuffer<f64>>,
    scratch: Option<NativeBuffer<u64>>,
    interval: Option<NativeBuffer<f64>>,
    pi: Option<Arc<OwnerInner<u64>>>,
    pv: Option<Arc<OwnerInner<f64>>>,
}
impl<'j> FactorDraft<'j> {
    fn new(job: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(job, &FACTOR_TABLE),
            idx: None,
            val: None,
            scratch: None,
            interval: None,
            pi: None,
            pv: None,
        }
    }
}
impl Drop for FactorDraft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(LuRole::FactorIndex.op(), &mut self.idx, &mut self.pi);
        drop_shared(LuRole::FactorValue.op(), &mut self.val, &mut self.pv);
        drop_shared(LuRole::EliminateIndex.op(), &mut self.scratch, &mut None);
        drop_shared(LuRole::IntervalValues.op(), &mut self.interval, &mut None);
        let _ = self.res.release_roles(self.res.active);
    }
}
fn init<T: NativeElement + Copy>(
    m: &mut Meter<'_, '_>,
    role: LuRole,
    v: &mut Vec<T>,
    mut value: impl FnMut(usize) -> T,
) -> A<()> {
    let n = m.report.lengths[role.ix()] as usize;
    for start in (0..n).step_by(256) {
        let end = (start + 256).min(n);
        m.pay(St::Initialize, index(start), (end - start) as u64)?;
        for i in start..end {
            v.push(value(i));
        }
        m.fp().initialized[role.ix()] = end as u64;
    }
    Ok(())
}
#[derive(Clone, Copy)]
struct Interval {
    lo: f64,
    hi: f64,
}
impl Interval {
    fn point(x: f64) -> Self {
        Self { lo: x, hi: x }
    }
    fn exact(self) -> bool {
        self.lo == self.hi
    }
    fn zero(self) -> bool {
        self.lo == 0. && self.hi == 0.
    }
    fn nonzero(self) -> bool {
        self.lo > 0. || self.hi < 0.
    }
    fn contains(self, x: f64) -> bool {
        x >= self.lo && x <= self.hi
    }
    fn outward(lo: f64, hi: f64) -> Option<Self> {
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return None;
        }
        let (lo, hi) = (lo.next_down(), hi.next_up());
        (lo.is_finite() && hi.is_finite()).then_some(Self { lo, hi })
    }
    fn endpoints(self, b: Self, op: impl Fn(f64, f64) -> f64) -> Option<Self> {
        let words = [
            op(self.lo, b.lo),
            op(self.lo, b.hi),
            op(self.hi, b.lo),
            op(self.hi, b.hi),
        ];
        if words.iter().any(|v| !v.is_finite()) {
            return None;
        }
        Self::outward(
            words.into_iter().fold(f64::INFINITY, f64::min),
            words.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    }
    fn div(self, b: Self) -> Option<Self> {
        if !b.nonzero() {
            return None;
        }
        if self.zero() {
            return Some(Self::point(0.));
        }
        if self.exact() && b.exact() {
            let q = self.lo / b.lo;
            if exact_product_equal(q, b.lo, self.lo) {
                return Some(Self::point(q));
            }
        }
        self.endpoints(b, |a, b| a / b)
    }
    fn mul(self, b: Self) -> Option<Self> {
        if self.zero() || b.zero() {
            return Some(Self::point(0.));
        }
        if self.exact() && b.exact() {
            let q = self.lo * b.lo;
            if exact_product_equal(self.lo, b.lo, q) {
                return Some(Self::point(q));
            }
        }
        self.endpoints(b, |a, b| a * b)
    }
    fn sub(self, b: Self) -> Option<Self> {
        if b.zero() {
            return Some(self);
        }
        if self.zero() {
            return Some(Self {
                lo: -b.hi,
                hi: -b.lo,
            });
        }
        if self.exact()
            && b.exact()
            && let Some(q) = exact_subtract(self.lo, b.lo)
        {
            return Some(Self::point(q));
        }
        Self::outward(self.lo - b.hi, self.hi - b.lo)
    }
}
fn dyadic_exponents(x: f64) -> Option<(u64, i32, i32)> {
    if !x.is_finite() || x == 0. {
        return None;
    }
    let (_, m, e) = parts(x);
    let t = m.trailing_zeros();
    let odd = m >> t;
    let lo = e as i32 - 1074 + t as i32;
    Some((odd, lo, lo + odd.ilog2() as i32))
}
fn scale_exact(x: f64, k: i32) -> Option<f64> {
    if !x.is_finite() {
        return None;
    }
    if x == 0. || k == 0 {
        return Some(x);
    }
    let (odd, lo, hi) = dyadic_exponents(x)?;
    let lo = lo.checked_add(k)?;
    let hi = hi.checked_add(k)?;
    if lo < -1074 || hi > 1023 {
        return None;
    }
    let sign = x.to_bits() & (1 << 63);
    let word = if hi >= -1022 {
        let mant = odd.checked_shl(52 - odd.ilog2())?;
        (((hi + 1023) as u64) << 52) | (mant & ((1 << 52) - 1))
    } else {
        odd.checked_shl((lo + 1074) as u32)?
    };
    Some(f64::from_bits(sign | word))
}
fn signed(v: u64) -> i32 {
    v as i64 as i32
}
fn word(v: i32) -> u64 {
    v as i64 as u64
}
struct Arena<'a> {
    n: usize,
    cap: usize,
    count: usize,
    epoch: u64,
    idx: &'a mut [u64],
    val: &'a mut [f64],
    scratch: &'a mut [u64],
    intervals: Option<&'a mut [f64]>,
}
impl Arena<'_> {
    fn entry(&self, i: usize) -> [u64; 4] {
        let start = 4 * self.n + 4 * i;
        self.idx[start..start + 4]
            .try_into()
            .expect("checked arena record")
    }
    fn active(&self, row: usize) -> bool {
        self.scratch[self.n + row] == NIL
    }
    fn interval(&self, i: usize) -> Option<Interval> {
        self.intervals.as_ref().map(|p| Interval {
            lo: p[i],
            hi: p[self.cap + i],
        })
    }
    fn set(&mut self, i: usize, x: f64, q: Option<Interval>) {
        self.val[i] = x;
        if let (Some(bounds), Some(q)) = (self.intervals.as_deref_mut(), q) {
            bounds[i] = q.lo;
            bounds[self.cap + i] = q.hi;
        }
    }
    fn append(&mut self, row: usize, col: usize, x: f64, q: Option<Interval>) -> usize {
        let i = self.count;
        let start = 4 * self.n + 4 * i;
        let row_head = self.idx[row];
        let col_head = self.scratch[col];
        self.idx[start..start + 4].copy_from_slice(&[row as u64, col as u64, row_head, col_head]);
        self.idx[row] = i as u64;
        self.scratch[col] = i as u64;
        self.set(i, x, q);
        self.count += 1;
        i
    }
    fn shift(&self, row: usize) -> i32 {
        signed(self.idx[3 * self.n + row])
    }
    fn mark(&mut self, col: usize, slot: usize) {
        self.scratch[2 * self.n + col] = self.epoch;
        self.scratch[3 * self.n + col] = slot as u64;
    }
    fn find(&self, col: usize) -> Option<usize> {
        (self.scratch[2 * self.n + col] == self.epoch)
            .then_some(self.scratch[3 * self.n + col] as usize)
    }
}
macro_rules! bump {
    ($m:ident,$lane:ident,$field:ident,$st:expr,$site:expr) => {{
        let v = $m
            .$lane()
            .$field
            .checked_add(1)
            .ok_or_else(|| $m.fail($st, $site, input(Code::Overflow)))?;
        $m.$lane().$field = v;
    }};
}
fn scaling(a: &BoundCsc<'_>, w: &mut Arena<'_>, m: &mut Meter<'_, '_>) -> A<()> {
    let n = w.n;
    for c in 0..n {
        let site = column(c);
        m.pay(St::ScaleScan, site, 2)?;
        bump!(m, fp, scaling_columns, St::ScaleScan, site);
        for k in a.ptr()[c] as usize..a.ptr()[c + 1] as usize {
            let site = Site {
                slot: Some(k as u64),
                ..site
            };
            m.pay(St::ScaleScan, site, 8)?;
            let r = a.rows()[k] as usize;
            let x = a.values()[k];
            let (_, lo, hi) =
                dyadic_exponents(x).ok_or_else(|| m.inv(St::ScaleScan, at(r, c, k as u64)))?;
            w.scratch[4 * n + r] = word(signed(w.scratch[4 * n + r]).max(-1074 - lo));
            w.scratch[5 * n + r] = word(signed(w.scratch[5 * n + r]).min(1023 - hi));
            w.idx[3 * n + r] = word(signed(w.idx[3 * n + r]).max(hi));
            bump!(m, fp, scaling_entries, St::ScaleScan, site);
        }
    }
    for r in 0..n {
        let s = row(r);
        m.pay(St::ScaleRow, s, 4)?;
        let hi = signed(w.idx[3 * n + r]);
        let shift = if hi == i32::MIN {
            0
        } else {
            (-hi).clamp(signed(w.scratch[4 * n + r]), signed(w.scratch[5 * n + r]))
        };
        w.idx[3 * n + r] = word(shift);
        bump!(m, fp, scaled_rows, St::ScaleRow, s);
    }
    Ok(())
}
fn ingest(a: &BoundCsc<'_>, w: &mut Arena<'_>, m: &mut Meter<'_, '_>) -> A<()> {
    for c in 0..w.n {
        let s = column(c);
        m.pay(St::Ingest, s, 2)?;
        bump!(m, fp, ingest_columns, St::Ingest, s);
        for k in a.ptr()[c] as usize..a.ptr()[c + 1] as usize {
            let s = Site {
                slot: Some(k as u64),
                ..s
            };
            let cert = w.intervals.is_some();
            m.pay(St::Ingest, s, if cert { 24 } else { 16 })?;
            let r = a.rows()[k] as usize;
            let raw = a.values()[k];
            let x = scale_exact(raw, w.shift(r)).ok_or_else(|| {
                m.fail(
                    St::Ingest,
                    at(r, c, k as u64),
                    numeric(Code::ScaleArithmetic, Some(raw), None),
                )
            })?;
            if w.count >= w.cap {
                return Err(m.inv(St::Ingest, s));
            }
            w.append(r, c, x, cert.then(|| Interval::point(x)));
            bump!(m, fp, ingested, St::Ingest, s);
        }
    }
    Ok(())
}
fn finite(m: &Meter<'_, '_>, stage: St, s: Site, v: f64) -> A<f64> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(m.fail(stage, s, numeric(Code::NumericArithmetic, Some(v), None)))
    }
}
fn pivot(w: &mut Arena<'_>, k: usize, m: &mut Meter<'_, '_>) -> A<usize> {
    let s = column(k);
    m.pay(St::PivotStart, s, 8)?;
    let mut next = w.scratch[k];
    let mut best: Option<usize> = None;
    let mut ambiguous: Option<(f64, Interval, u64, u64)> = None;
    while next != NIL {
        let i = next as usize;
        let s = Site {
            slot: Some(next),
            ..s
        };
        m.pay(St::PivotScan, s, 8)?;
        let [r, _, _, link] = w.entry(i);
        let v = w.val[i];
        let q = w.interval(i);
        if w.active(r as usize) {
            if v != 0. && q.is_none_or(Interval::nonzero) {
                let preferred = best.is_none_or(|j| {
                    v.abs() > w.val[j].abs() || (v.abs() == w.val[j].abs() && r < w.entry(j)[0])
                });
                if preferred {
                    best = Some(i);
                }
            } else if let Some(q) = q
                && !q.zero()
                && ambiguous.is_none_or(|(v0, _, r0, _)| {
                    v.abs() > v0.abs() || (v.abs() == v0.abs() && r < r0)
                })
            {
                ambiguous = Some((v, q, r, i as u64));
            }
        }
        bump!(m, fp, pivot_scans, St::PivotScan, s);
        next = link;
    }
    let Some(i) = best else {
        let code = if w.intervals.is_none() {
            Code::NumericalPivotUnavailable
        } else if ambiguous.is_some() {
            Code::UnprovenPivot
        } else {
            Code::SingularZeroColumn
        };
        let site = ambiguous.map_or(s, |v| at(v.2 as usize, k, v.3));
        return Err(m.fail(
            St::PivotScan,
            site,
            numeric(code, ambiguous.map(|v| v.0), ambiguous.map(|v| v.1)),
        ));
    };
    let r = w.entry(i)[0] as usize;
    let s = at(r, k, i as u64);
    m.pay(St::PivotRecord, s, 8)?;
    w.idx[w.n + k] = r as u64;
    w.idx[2 * w.n + k] = i as u64;
    w.scratch[w.n + r] = k as u64;
    Ok(i)
}
fn certify_center(m: &Meter<'_, '_>, stage: St, s: Site, v: f64, q: Option<Interval>) -> A<()> {
    if q.is_some_and(|q| !q.contains(v)) {
        return Err(m.inv(stage, s));
    }
    Ok(())
}
fn update_row(
    w: &mut Arena<'_>,
    k: usize,
    pivot_row: usize,
    target: usize,
    slot: usize,
    m: &mut Meter<'_, '_>,
) -> A<()> {
    let cert = w.intervals.is_some();
    let s = at(target, k, slot as u64);
    m.pay(St::Multiplier, s, if cert { 64 } else { 16 })?;
    let pivot = w.idx[2 * w.n + k] as usize;
    let x = finite(m, St::Multiplier, s, w.val[slot] / w.val[pivot])?;
    let q = if let (Some(a), Some(b)) = (w.interval(slot), w.interval(pivot)) {
        Some(a.div(b).ok_or_else(|| {
            m.fail(
                St::Multiplier,
                s,
                numeric(Code::NumericArithmetic, Some(x), Some(b)),
            )
        })?)
    } else {
        None
    };
    certify_center(m, St::Multiplier, s, x, q)?;
    w.set(slot, x, q);
    w.epoch = w
        .epoch
        .checked_add(1)
        .filter(|v| *v != NIL)
        .ok_or_else(|| m.fail(St::Multiplier, s, input(Code::Overflow)))?;
    bump!(m, fp, multipliers, St::Multiplier, s);
    let mut next = w.idx[target];
    while next != NIL {
        let i = next as usize;
        let s = Site {
            row: Some(target as u64),
            slot: Some(next),
            ..Site::default()
        };
        m.pay(St::MapRow, s, 4)?;
        let [_, col, ln, _] = w.entry(i);
        w.mark(col as usize, i);
        next = ln;
        bump!(m, fp, map_visits, St::MapRow, s);
    }
    let mut next = w.idx[pivot_row];
    while next != NIL {
        let u = next as usize;
        let s = Site {
            row: Some(pivot_row as u64),
            slot: Some(next),
            ..Site::default()
        };
        m.pay(St::UpdateVisit, s, 4)?;
        let [_, col, ln, _] = w.entry(u);
        let j = col as usize;
        let v = w.val[u];
        let iq = w.interval(u);
        next = ln;
        bump!(m, fp, update_visits, St::UpdateVisit, s);
        if j <= k || iq.map_or(v == 0., Interval::zero) {
            continue;
        }
        let s = at(target, j, u as u64);
        m.pay(St::UpdateValue, s, if cert { 128 } else { 16 })?;
        let old = w.find(j);
        let oldval = old.map_or(0., |i| w.val[i]);
        let product = finite(m, St::UpdateValue, s, x * v)?;
        let new = finite(m, St::UpdateValue, s, oldval - product)?;
        let nq = if let (Some(q), Some(iq)) = (q, iq) {
            let a = old
                .and_then(|i| w.interval(i))
                .unwrap_or(Interval::point(0.));
            Some(q.mul(iq).and_then(|prod| a.sub(prod)).ok_or_else(|| {
                m.fail(
                    St::UpdateValue,
                    s,
                    numeric(Code::NumericArithmetic, Some(new), None),
                )
            })?)
        } else {
            None
        };
        certify_center(m, St::UpdateValue, s, new, nq)?;
        bump!(m, fp, updates, St::UpdateValue, s);
        if let Some(i) = old {
            w.set(i, new, nq);
        } else if !nq.map_or(new == 0., Interval::zero) {
            let s = at(target, j, w.count as u64);
            m.pay(St::InsertFill, s, if cert { 24 } else { 16 })?;
            if w.count == w.cap {
                return Err(m.fail(
                    St::InsertFill,
                    s,
                    Cause::Input {
                        code: Code::FillLimit,
                        raw_word: None,
                        need: Some(w.count as u128 + 1),
                        cap: Some(w.cap as u128),
                    },
                ));
            }
            let i = w.append(target, j, new, nq);
            w.mark(j, i);
            bump!(m, fp, fill_insertions, St::InsertFill, s);
        }
    }
    Ok(())
}
fn eliminate(w: &mut Arena<'_>, m: &mut Meter<'_, '_>) -> A<()> {
    for k in 0..w.n {
        let p = pivot(w, k, m)?;
        let pr = w.entry(p)[0] as usize;
        let mut next = w.scratch[k];
        while next != NIL {
            let i = next as usize;
            let s = Site {
                slot: Some(next),
                ..column(k)
            };
            m.pay(St::EliminateScan, s, 8)?;
            let [r, _, _, ln] = w.entry(i);
            next = ln;
            bump!(m, fp, eliminate_scans, St::EliminateScan, s);
            if w.active(r as usize) {
                update_row(w, k, pr, r as usize, i, m)?;
            }
        }
        bump!(m, fp, pivots, St::PivotRecord, column(k));
    }
    Ok(())
}
fn factor_run(
    a: &BoundCsc<'_>,
    p: NativeCscLuPolicyV1,
    d: &mut FactorDraft<'_>,
    m: &mut Meter<'_, '_>,
) -> A<u64> {
    let n = a.descriptor().shape.rows as usize;
    let cap = p.fill_slots as usize;
    let idx = d.idx.as_mut().expect("admitted index").get_mut();
    let val = d.val.as_mut().expect("admitted values").get_mut();
    let scratch = d.scratch.as_mut().expect("admitted workspace").get_mut();
    init(m, LuRole::FactorIndex, idx, |i| {
        if (3 * n..4 * n).contains(&i) {
            if p.scaling == Scale::None {
                0
            } else {
                word(i32::MIN)
            }
        } else {
            NIL
        }
    })?;
    init(m, LuRole::FactorValue, val, |_| 0.)?;
    init(m, LuRole::EliminateIndex, scratch, |i| {
        if i >= 5 * n {
            word(2097)
        } else if i >= 4 * n {
            word(-2097)
        } else {
            NIL
        }
    })?;
    let mut bounds = d.interval.as_mut().map(|b| b.get_mut());
    if let Some(values) = bounds.as_deref_mut() {
        init(m, LuRole::IntervalValues, values, |_| 0.)?;
    }
    let mut w = Arena {
        n,
        cap,
        count: 0,
        epoch: 0,
        idx,
        val,
        scratch,
        intervals: bounds.map(Vec::as_mut_slice),
    };
    if p.scaling == Scale::ExactPowerOfTwoRows {
        scaling(a, &mut w, m)?;
    }
    ingest(a, &mut w, m)?;
    eliminate(&mut w, m)?;
    m.pay(St::Finalize, Site::default(), 64)?;
    let pr = m.factor_progress();
    if pr.pivots != n as u64
        || pr.ingested != a.descriptor().nnz
        || pr.ingested.checked_add(pr.fill_insertions) != Some(w.count as u64)
    {
        return Err(m.inv(St::Finalize, Site::default()));
    }
    Ok(w.count as u64)
}
fn factor_allocate<'j>(
    d: &mut FactorDraft<'j>,
    m: &mut Meter<'j, '_>,
    p: NativeCscLuPolicyV1,
    source: NativeCscDescriptorV1,
) -> A<()> {
    let ls = m.report.lengths;
    let n = u128::from(source.shape.rows);
    let z = u128::from(source.nnz);
    let overflow = || m.fail(St::Admit, Site::default(), input(Code::Overflow));
    let init = ls
        .iter()
        .try_fold(0u128, |a, &v| a.checked_add(u128::from(v)))
        .ok_or_else(overflow)?;
    let ingress = n
        .checked_mul(2)
        .and_then(|a| {
            z.checked_mul(if p.profile == Profile::CertifiedPivots {
                24
            } else {
                16
            })
            .and_then(|b| a.checked_add(b))
        })
        .ok_or_else(overflow)?;
    let scaling = if p.scaling == Scale::ExactPowerOfTwoRows {
        n.checked_mul(6)
            .and_then(|a| z.checked_mul(8).and_then(|b| a.checked_add(b)))
            .ok_or_else(overflow)?
    } else {
        0
    };
    let floor = init
        .checked_add(ingress)
        .and_then(|a| a.checked_add(scaling))
        .ok_or_else(overflow)?;
    let needed = m.work.additional_needed(floor);
    if p.profile == Profile::CertifiedPivots {
        d.res
            .admit_stage::<4, 2>([0, 1, 2, 3], ls, needed, m.cancel)
            .map_err(|e| m.stage_err(&FACTOR_ROLES, e))?;
    } else {
        d.res
            .admit_stage::<3, 2>([0, 1, 2], [ls[0], ls[1], ls[2]], needed, m.cancel)
            .map_err(|e| m.stage_err(&FACTOR_ROLES, e))?;
    }
    m.allocate(&d.res, LuRole::FactorIndex, &mut d.idx)?;
    m.allocate(&d.res, LuRole::FactorValue, &mut d.val)?;
    m.allocate(&d.res, LuRole::EliminateIndex, &mut d.scratch)?;
    if p.profile == Profile::CertifiedPivots {
        m.allocate(&d.res, LuRole::IntervalValues, &mut d.interval)?;
    }
    Ok(())
}
#[inline(never)]
fn factor_commit<'j>(
    job: &'j JobBudgetV1,
    mut d: FactorDraft<'j>,
    m: Meter<'j, '_>,
    p: NativeCscLuPolicyV1,
    source: NativeCscDescriptorV1,
    placements: u64,
) -> A<(NativeCscLuFactorV1<'j>, NativeCscLuFactorReceiptV1)> {
    let actual = m.report.actual;
    release_scratch_shared(
        &mut d.res,
        LuRole::EliminateIndex.op(),
        &mut d.scratch,
        actual[2],
        m.cancel,
    )
    .map_err(|e| m.native(St::ScratchRelease, LuRole::EliminateIndex, e))?;
    if p.profile == Profile::CertifiedPivots {
        release_scratch_shared(
            &mut d.res,
            LuRole::IntervalValues.op(),
            &mut d.interval,
            actual[3],
            m.cancel,
        )
        .map_err(|e| m.native(St::ScratchRelease, LuRole::IntervalValues, e))?;
    }
    prepare_shared(
        &d.res,
        LuRole::FactorIndex.op(),
        &mut d.idx,
        &mut d.pi,
        actual[0],
        m.cancel,
    )
    .map_err(|e| m.native(St::Prepare, LuRole::FactorIndex, e))?;
    prepare_shared(
        &d.res,
        LuRole::FactorValue.op(),
        &mut d.val,
        &mut d.pv,
        actual[1],
        m.cancel,
    )
    .map_err(|e| m.native(St::Prepare, LuRole::FactorValue, e))?;
    let progress = m.factor_progress();
    let cancel = m.cancel;
    let report = m.report;
    let before = m.receipt();
    let work = m
        .work
        .seal()
        .map_err(|e| report.fail(St::Seal, Site::default(), ledger(e), before))?;
    let pi = Arc::get_mut(d.pi.as_mut().expect("prepared index")).expect("unique index owner");
    let pv = Arc::get_mut(d.pv.as_mut().expect("prepared values")).expect("unique values owner");
    let desc = NativeCscLuDescriptorV1 {
        source,
        policy: p,
        placements,
        fill_insertions: progress.fill_insertions,
        pivots: progress.pivots,
        rank: if p.profile == Profile::CertifiedPivots {
            NativeCscLuRankEvidenceV1::ProvenNonSingular {
                pivots: progress.pivots,
            }
        } else {
            NativeCscLuRankEvidenceV1::NumericalOnly {
                pivots: progress.pivots,
            }
        },
        factor_owner_ids: [pi.id, pv.id],
        factor_capacity_bytes: [pi.capacity, pv.capacity],
    };
    #[cfg(test)]
    checkpoint(TestPoint::NativeCscLuBeforeCommit { factor: true, work });
    let [ki, kv] = d
        .res
        .commit_set(
            [
                PendingCommitMember::from_unique(0, pi),
                PendingCommitMember::from_unique(1, pv),
            ],
            cancel,
        )
        .map_err(|e| report.native(St::Commit, None, Phase::Commit, e, None, work))?;
    Ok((
        NativeCscLuFactorV1 {
            index: PinnedU64V1 {
                job,
                key: ki,
                owner: TrackedU64V1 {
                    inner: d.pi.take().expect("actual committed index"),
                },
            },
            values: PinnedF64V1 {
                job,
                key: kv,
                owner: TrackedF64V1 {
                    inner: d.pv.take().expect("actual committed factor"),
                },
            },
            desc,
        },
        NativeCscLuFactorReceiptV1 {
            descriptor: desc,
            progress,
            lengths: report.lengths,
            requested_bytes: report.requested,
            actual_capacity_bytes: actual,
            work,
        },
    ))
}
impl JobBudgetV1 {
    pub fn factor_native_csc_lu_v1<'j>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        policy: NativeCscLuPolicyV1,
        cancel: &AtomicBool,
    ) -> A<(NativeCscLuFactorV1<'j>, NativeCscLuFactorReceiptV1)> {
        let mut report = Report::new(Progress::Factor(FP::default()));
        let a = authenticate(self, matrix, cancel, report)?;
        let source = a.descriptor();
        if source.shape.rows != source.shape.cols {
            return Err(report.init(St::Validate, input(Code::Shape)));
        }
        lengths(source.shape.rows, source.nnz, policy, &mut report)?;
        let mut m = Meter {
            work: WorkPrepayV1::new(self, cancel),
            job: self,
            cancel,
            report,
        };
        m.pay(St::Metadata, Site::default(), 64)?;
        let mut d = FactorDraft::new(self);
        factor_allocate(&mut d, &mut m, policy, source)?;
        let placements = factor_run(&a, policy, &mut d, &mut m)?;
        factor_commit(self, d, m, policy, source, placements)
    }
}
struct SolveInput<'a> {
    a: BoundCsc<'a>,
    rhs: &'a [f64],
    idx: &'a [u64],
    val: &'a [f64],
    desc: NativeCscLuDescriptorV1,
    rhs_owner: ResourceOwnerIdV1,
    distinct: u128,
}
fn factor_consistent(f: &NativeCscLuFactorV1<'_>, idx: &[u64], val: &[f64]) -> bool {
    let desc = f.desc;
    let n = desc.source.shape.rows;
    let original = [
        desc.source.ptr_owner,
        desc.source.row_owner,
        desc.source.value_owner,
    ];
    desc.factor_owner_ids[0] != desc.factor_owner_ids[1]
        && !desc.factor_owner_ids.iter().any(|id| original.contains(id))
        && std::ptr::eq(idx, f.index_words())
        && std::ptr::eq(val, f.factor_values())
        && desc.factor_owner_ids == [f.index.owner_id(), f.values.owner_id()]
        && desc.factor_capacity_bytes == [f.index.capacity_bytes(), f.values.capacity_bytes()]
        && n.checked_add(desc.policy.fill_slots)
            .and_then(|v| v.checked_mul(4))
            == Some(idx.len() as u64)
        && desc.policy.fill_slots == val.len() as u64
        && desc.pivots == n
        && desc.placements <= desc.policy.fill_slots
}
fn solve_bind<'a>(
    job: &'a JobBudgetV1,
    matrix: &'a CanonicalCscViewV1<'_>,
    f: &'a NativeCscLuFactorV1<'_>,
    b: &'a PinnedF64V1<'_>,
    policy: NativeCscLuSolvePolicyV1,
    cancel: &AtomicBool,
    r: Report,
) -> A<SolveInput<'a>> {
    let a = authenticate(job, matrix, cancel, r)?;
    let err = |c| r.init(St::Bind, c);
    let mut g = job.ctx.admission(cancel).map_err(|e| err(ledger(e)))?;
    g.job(job.key).map_err(|e| err(ledger(e)))?;
    let idx = job
        .bind_source(&mut g, f.index.job, f.index.key, &f.index.owner.inner)
        .map_err(|e| err(map_source(e)))?;
    let val = job
        .bind_source(&mut g, f.values.job, f.values.key, &f.values.owner.inner)
        .map_err(|e| err(map_source(e)))?;
    let rhs = job
        .bind_source(&mut g, b.job, b.key, &b.owner.inner)
        .map_err(|e| err(map_source(e)))?;
    let desc = f.desc;
    let n = desc.source.shape.rows;
    if a.descriptor() != desc.source {
        return Err(err(input(Code::WrongSource)));
    }
    if !factor_consistent(f, idx, val) || !std::ptr::eq(rhs, b.as_slice()) {
        g.health = H::InvariantUnavailable;
        return Err(err(input(Code::Invariant)));
    }
    if rhs.len() as u64 != n {
        return Err(r.init(St::Validate, input(Code::Shape)));
    }
    let tol = f64::from_bits(policy.relative_tolerance_bits);
    if !tol.is_finite() || !(0. ..=1.).contains(&tol) {
        return Err(r.init(St::Validate, input(Code::InvalidTolerance)));
    }
    let ids = [
        (desc.source.ptr_owner, desc.source.ptr_capacity_bytes),
        (desc.source.row_owner, desc.source.row_capacity_bytes),
        (desc.source.value_owner, desc.source.value_capacity_bytes),
        (desc.factor_owner_ids[0], desc.factor_capacity_bytes[0]),
        (desc.factor_owner_ids[1], desc.factor_capacity_bytes[1]),
        (b.owner_id(), b.capacity_bytes()),
    ];
    let mut distinct = 0u128;
    for (i, (id, cap)) in ids.iter().enumerate() {
        if !ids[..i].iter().any(|(a, _)| a == id) {
            distinct += u128::from(*cap);
        }
    }
    drop(g);
    Ok(SolveInput {
        a,
        rhs,
        idx,
        val,
        desc,
        rhs_owner: b.owner_id(),
        distinct,
    })
}
const SOLVE_TABLE: [RoleSpec; 2] = [
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::U64, false),
];
struct SolveDraft<'j> {
    res: PhaseReservation<'j, 2>,
    output: Option<NativeBuffer<f64>>,
    plan: Option<NativeBuffer<u64>>,
    pending: Option<Arc<OwnerInner<f64>>>,
}
impl<'j> SolveDraft<'j> {
    fn new(job: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(job, &SOLVE_TABLE),
            output: None,
            plan: None,
            pending: None,
        }
    }
}
impl Drop for SolveDraft<'_> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            drop_shared(LuRole::Output.op(), &mut self.output, &mut self.pending);
            drop_shared(LuRole::RowPlan.op(), &mut self.plan, &mut None);
            let _ = self.res.release_roles(self.res.active);
        }
    }
}
fn triangle(i: &SolveInput<'_>, x: &mut Vec<f64>, m: &mut Meter<'_, '_>) -> A<()> {
    let n = i.desc.source.shape.rows as usize;
    for k in 0..n {
        let s = Site {
            index: Some(k as u64),
            ..Site::default()
        };
        m.pay(St::Forward, s, 8)?;
        let r = i.idx[n + k] as usize;
        let raw = i.rhs[r];
        let mut y = scale_exact(raw, signed(i.idx[3 * n + r])).ok_or_else(|| {
            m.fail(
                St::Forward,
                row(r),
                numeric(Code::ScaleArithmetic, Some(raw), None),
            )
        })?;
        let mut next = i.idx[r];
        while next != NIL {
            let s = Site {
                row: Some(r as u64),
                slot: Some(next),
                ..Site::default()
            };
            m.pay(St::Forward, s, 4)?;
            let start = 4 * n + 4 * next as usize;
            let col = i.idx[start + 1] as usize;
            let a = i.val[next as usize];
            next = i.idx[start + 2];
            bump!(m, xp, forward_visits, St::Forward, s);
            if col < k {
                m.pay(St::Forward, s, 8)?;
                let term = finite(m, St::Forward, s, a * x[col])?;
                y = finite(m, St::Forward, s, y - term)?;
                bump!(m, xp, forward_terms, St::Forward, s);
            }
        }
        m.pay(St::Forward, row(r), 2)?;
        x.push(y);
        bump!(m, xp, forward_rows, St::Forward, s);
    }
    for k in (0..n).rev() {
        let s = Site {
            index: Some(k as u64),
            ..Site::default()
        };
        m.pay(St::Backward, s, 8)?;
        let r = i.idx[n + k] as usize;
        let mut y = x[k];
        let mut next = i.idx[r];
        while next != NIL {
            let s = Site {
                row: Some(r as u64),
                slot: Some(next),
                ..Site::default()
            };
            m.pay(St::Backward, s, 4)?;
            let start = 4 * n + 4 * next as usize;
            let col = i.idx[start + 1] as usize;
            let a = i.val[next as usize];
            next = i.idx[start + 2];
            bump!(m, xp, backward_visits, St::Backward, s);
            if col > k {
                m.pay(St::Backward, s, 8)?;
                let term = finite(m, St::Backward, s, a * x[col])?;
                y = finite(m, St::Backward, s, y - term)?;
                bump!(m, xp, backward_terms, St::Backward, s);
            }
        }
        m.pay(St::Backward, row(r), 8)?;
        x[k] = finite(
            m,
            St::Backward,
            row(r),
            y / i.val[i.idx[2 * n + k] as usize],
        )?;
        bump!(m, xp, backward_rows, St::Backward, s);
    }
    Ok(())
}
type DSt = NativeCscDefectStageV1;
fn defect_site(s: NativeCscDefectSiteV1) -> Site {
    Site {
        row: s.row,
        column: s.column,
        slot: s.slot,
        index: s.index,
    }
}
fn defect_stage(s: DSt) -> St {
    match s {
        DSt::PlanInit | DSt::PlanCount | DSt::PlanPrefix | DSt::PlanEmit | DSt::PlanVerify => {
            St::AuditPlan
        }
        _ => St::AuditRows,
    }
}
impl ExactRowMeter for Meter<'_, '_> {
    type Error = Error;
    fn pay(&mut self, s: DSt, site: NativeCscDefectSiteV1, cost: u64) -> A<()> {
        self.pay(defect_stage(s), defect_site(site), cost)
    }
    fn fail(&self, s: DSt, cause: NativeCscDefectCauseV1) -> Error {
        let site = match cause {
            NativeCscDefectCauseV1::Input { site, .. }
            | NativeCscDefectCauseV1::Ledger { site, .. }
            | NativeCscDefectCauseV1::Numeric { site, .. } => defect_site(site),
        };
        self.fail(defect_stage(s), site, Cause::Defect { stage: s, cause })
    }
    fn completed(&mut self, s: DSt, site: NativeCscDefectSiteV1, cost: u64) -> A<()> {
        let site = defect_site(site);
        let st = defect_stage(s);
        match s {
            DSt::PlanInit => {
                let next = self
                    .xp()
                    .plan_initialized
                    .checked_add(cost)
                    .ok_or_else(|| self.fail(st, site, input(Code::Overflow)))?;
                self.xp().plan_initialized = next;
            }
            DSt::PlanCount => {
                if cost == 2 {
                    bump!(self, xp, plan_count_columns, st, site);
                } else {
                    bump!(self, xp, plan_count_entries, st, site);
                }
            }
            DSt::PlanPrefix => bump!(self, xp, plan_prefix_rows, st, site),
            DSt::PlanEmit => {
                if cost == 2 {
                    bump!(self, xp, plan_emit_columns, st, site);
                } else {
                    bump!(self, xp, plan_emit_entries, st, site);
                }
            }
            DSt::PlanVerify => bump!(self, xp, plan_verify_rows, st, site),
            DSt::RowTerm => bump!(self, xp, audit_terms, st, site),
            _ => {}
        }
        Ok(())
    }
}
fn rounded_audit(
    i: &SolveInput<'_>,
    plan: &OriginalRowPlan<'_, '_>,
    x: &[f64],
    p: NativeCscLuSolvePolicyV1,
    m: &mut Meter<'_, '_>,
) -> A<Evidence> {
    let (offsets, _, pairs) = plan.segments();
    let mut worst = 0.;
    let mut worst_row = 0;
    for r in 0..x.len() {
        let s = row(r);
        m.pay(St::AuditRows, s, 8)?;
        let mut d = i.rhs[r];
        let mut denom = d.abs();
        for k in offsets[r] as usize..offsets[r + 1] as usize {
            let site = Site {
                index: Some(k as u64),
                ..s
            };
            m.pay(St::AuditRows, site, 16)?;
            let col = pairs[2 * k] as usize;
            let slot = pairs[2 * k + 1] as usize;
            let v = i.a.values()[slot];
            let term = v * x[col];
            if !term.is_finite() || (term == 0. && v != 0. && x[col] != 0.) {
                return Err(m.fail(
                    St::AuditRows,
                    at(r, col, slot as u64),
                    numeric(Code::AuditArithmetic, Some(term), None),
                ));
            }
            d -= term;
            denom += term.abs();
            if !d.is_finite() || !denom.is_finite() {
                return Err(m.fail(
                    St::AuditRows,
                    site,
                    numeric(Code::AuditArithmetic, None, None),
                ));
            }
            bump!(m, xp, audit_terms, St::AuditRows, site);
        }
        m.pay(St::AuditRows, s, 8)?;
        let ratio = if denom == 0. {
            if d == 0. { 0. } else { f64::INFINITY }
        } else {
            d.abs() / denom
        };
        if !ratio.is_finite() {
            return Err(m.fail(
                St::AuditRows,
                s,
                numeric(Code::AuditArithmetic, Some(ratio), None),
            ));
        }
        if ratio > f64::from_bits(p.relative_tolerance_bits) {
            return Err(m.fail(
                St::AuditRows,
                s,
                Cause::Residual {
                    evidence: Evidence::Rounded {
                        row: r as u64,
                        ratio_bits: ratio.to_bits(),
                    },
                    tolerance_bits: p.relative_tolerance_bits,
                },
            ));
        }
        if ratio > worst {
            worst = ratio;
            worst_row = r as u64;
        }
        bump!(m, xp, audited_rows, St::AuditRows, s);
    }
    Ok(Evidence::Rounded {
        row: worst_row,
        ratio_bits: worst.to_bits(),
    })
}
fn exact_witness(r: usize, n: &[u64], d: &[u64]) -> Option<Ratio> {
    let canonical = |m: u64, e: u64| {
        i32::try_from(e as i64)
            .ok()
            .filter(|_| (m == 0 && e == 0) || ((1u64 << 52)..(1u64 << 53)).contains(&m))
    };
    let ne = canonical(n[0], n[1])?;
    let de = canonical(d[0], d[1])?;
    if n[0] != 0 && d[0] == 0 {
        return None;
    }
    Some(Ratio {
        row: r as u64,
        numerator_mantissa: n[0],
        denominator_mantissa: d[0],
        numerator_exponent: ne,
        denominator_exponent: de,
    })
}
fn cmp(a: Ratio, b: Ratio) -> Ordering {
    super::context_gmres::compare_nonnegative_ratio(
        (
            a.numerator_mantissa,
            a.numerator_exponent,
            a.denominator_mantissa,
            a.denominator_exponent,
        ),
        (
            b.numerator_mantissa,
            b.numerator_exponent,
            b.denominator_mantissa,
            b.denominator_exponent,
        ),
    )
}
fn tolerance(bits: u64) -> Ratio {
    let t = f64::from_bits(bits);
    let (_, m, e) = parts(t);
    let shift = if m == 0 { 0 } else { 52 - m.ilog2() };
    Ratio {
        row: 0,
        numerator_mantissa: m << shift,
        denominator_mantissa: 1 << 52,
        numerator_exponent: if m == 0 {
            0
        } else {
            e as i32 - 1074 - shift as i32
        },
        denominator_exponent: -52,
    }
}
#[inline(never)]
fn exact_audit(
    i: &SolveInput<'_>,
    plan: &OriginalRowPlan<'_, '_>,
    x: &[f64],
    p: NativeCscLuSolvePolicyV1,
    m: &mut Meter<'_, '_>,
) -> A<Evidence> {
    let tol = tolerance(p.relative_tolerance_bits);
    let mut bounds: Option<(Ratio, Ratio)> = None;
    visit_exact_original_rows(plan, i.rhs, x, m, |r, _, q, m| {
        let s = row(r);
        m.pay(St::AuditRows, s, 64)?;
        let lower = exact_witness(r, &q.words[1..3], &q.words[7..9])
            .ok_or_else(|| m.inv(St::AuditRows, s))?;
        let upper = exact_witness(r, &q.words[3..5], &q.words[5..7])
            .ok_or_else(|| m.inv(St::AuditRows, s))?;
        if cmp(upper, tol).is_gt() {
            return Err(m.fail(
                St::AuditRows,
                s,
                Cause::Residual {
                    evidence: Evidence::Exact { lower, upper },
                    tolerance_bits: p.relative_tolerance_bits,
                },
            ));
        }
        if let Some((l, u)) = &mut bounds {
            if cmp(lower, *l).is_gt() {
                *l = lower;
            }
            if cmp(upper, *u).is_gt() {
                *u = upper;
            }
        } else {
            bounds = Some((lower, upper));
        }
        bump!(m, xp, audited_rows, St::AuditRows, s);
        Ok(())
    })?;
    let (lower, upper) = bounds.ok_or_else(|| m.inv(St::AuditRows, Site::default()))?;
    Ok(Evidence::Exact { lower, upper })
}
fn audit_run(
    i: &SolveInput<'_>,
    d: &mut SolveDraft<'_>,
    p: NativeCscLuSolvePolicyV1,
    m: &mut Meter<'_, '_>,
) -> A<Evidence> {
    let n = m.report.lengths[0];
    let l = m.report.lengths[1];
    d.res
        .admit_stage::<1, 0>([1], [l], m.work.additional_needed(u128::from(l)), m.cancel)
        .map_err(|e| m.stage_err(&SOLVE_ROLES, e))?;
    m.allocate(&d.res, LuRole::RowPlan, &mut d.plan)?;
    let result = {
        let plan =
            build_original_row_plan(&i.a, d.plan.as_mut().expect("actual row plan").get_mut(), m)?;
        let x = d.output.as_mut().expect("actual candidate").get_mut();
        match p.audit {
            Audit::RoundedComponentwise => rounded_audit(i, &plan, x, p, m),
            Audit::ExactComponentwise => exact_audit(i, &plan, x, p, m),
        }?
    };
    m.pay(St::Finalize, Site::default(), 64)?;
    if m.solve_progress().audited_rows != n {
        return Err(m.inv(St::Finalize, Site::default()));
    }
    Ok(result)
}
#[inline(never)]
fn solve_commit<'j>(
    job: &'j JobBudgetV1,
    mut d: SolveDraft<'j>,
    m: Meter<'j, '_>,
    i: &SolveInput<'_>,
    p: NativeCscLuSolvePolicyV1,
    audit: Evidence,
) -> A<(PinnedF64V1<'j>, NativeCscLuSolveReceiptV1)> {
    let actual = m.report.actual;
    release_scratch_shared(
        &mut d.res,
        LuRole::RowPlan.op(),
        &mut d.plan,
        actual[1],
        m.cancel,
    )
    .map_err(|e| m.native(St::ScratchRelease, LuRole::RowPlan, e))?;
    prepare_shared(
        &d.res,
        LuRole::Output.op(),
        &mut d.output,
        &mut d.pending,
        actual[0],
        m.cancel,
    )
    .map_err(|e| m.native(St::Prepare, LuRole::Output, e))?;
    let progress = m.solve_progress();
    let report = m.report;
    let cancel = m.cancel;
    let before = m.receipt();
    let work = m
        .work
        .seal()
        .map_err(|e| report.fail(St::Seal, Site::default(), ledger(e), before))?;
    let pnd = Arc::get_mut(d.pending.as_mut().expect("prepared result")).expect("unique output");
    let receipt = NativeCscLuSolveReceiptV1 {
        factor: i.desc,
        rhs_owner_id: i.rhs_owner,
        output_owner_id: pnd.id,
        output_capacity_bytes: pnd.capacity,
        distinct_input_bytes: i.distinct,
        policy: p,
        audit,
        progress,
        lengths: [report.lengths[0], report.lengths[1]],
        requested_bytes: [report.requested[0], report.requested[1]],
        actual_capacity_bytes: [
            actual[0].expect("actual output"),
            actual[1].expect("actual plan"),
        ],
        work,
    };
    #[cfg(test)]
    checkpoint(TestPoint::NativeCscLuBeforeCommit {
        factor: false,
        work,
    });
    let [key] = d
        .res
        .commit_set([PendingCommitMember::from_unique(0, pnd)], cancel)
        .map_err(|e| report.native(St::Commit, None, Phase::Commit, e, None, work))?;
    Ok((
        PinnedF64V1 {
            job,
            key,
            owner: TrackedF64V1 {
                inner: d.pending.take().expect("committed x"),
            },
        },
        receipt,
    ))
}
impl JobBudgetV1 {
    pub fn solve_native_csc_lu_v1<'j>(
        &'j self,
        matrix: &CanonicalCscViewV1<'_>,
        factor: &NativeCscLuFactorV1<'_>,
        rhs: &PinnedF64V1<'_>,
        policy: NativeCscLuSolvePolicyV1,
        cancel: &AtomicBool,
    ) -> A<(PinnedF64V1<'j>, NativeCscLuSolveReceiptV1)> {
        let mut r = Report::new(Progress::Solve(XP::default()));
        let i = solve_bind(self, matrix, factor, rhs, policy, cancel, r)?;
        let n = i.desc.source.shape.rows;
        let z = i.desc.source.nnz;
        let [_, l] = native_csc_lu_solve_lengths_v1(n, z)
            .ok_or_else(|| r.init(St::Validate, input(Code::Overflow)))?;
        r.lengths([n, l, 0, 0]);
        let mut m = Meter {
            work: WorkPrepayV1::new(self, cancel),
            job: self,
            cancel,
            report: r,
        };
        m.pay(St::Metadata, Site::default(), 64)?;
        let mut d = SolveDraft::new(self);
        d.res
            .admit_stage::<1, 1>([0], [n], m.work.additional_needed(0), cancel)
            .map_err(|e| m.stage_err(&SOLVE_ROLES, e))?;
        m.allocate(&d.res, LuRole::Output, &mut d.output)?;
        triangle(
            &i,
            d.output.as_mut().expect("actual candidate").get_mut(),
            &mut m,
        )?;
        let audit = audit_run(&i, &mut d, policy, &mut m)?;
        solve_commit(self, d, m, &i, policy, audit)
    }
}

// Logical fixed metadata roles; actual arrays are separately admitted. Phase
// boundaries keep factor preparation and row-local exact accumulators disjoint.
pub const NATIVE_CSC_LU_REPIN_ROLE_V1: usize = size_of::<&JobBudgetV1>()
    + size_of::<&TrackedNativeCscLuFactorV1>()
    + size_of::<&AtomicBool>()
    + 2 * size_of::<Report>()
    + size_of::<&Report>()
    + size_of::<NativeCscLuFactorV1>()
    + size_of::<A<NativeCscLuFactorV1>>()
    + size_of::<R<PinnedU64V1>>()
    + size_of::<R<PinnedF64V1>>()
    + size_of::<SourceBindingError>()
    + size_of::<Cause>()
    + PAY_ROLE
    + 2 * size_of::<PinEntry>()
    + 2 * size_of::<OwnerEntry>()
    + size_of::<NativeCscLuDescriptorV1>()
    + size_of::<[ResourceOwnerIdV1; 3]>()
    + size_of::<&[u64]>()
    + size_of::<&[f64]>();
const _: () = assert!(NATIVE_CSC_LU_REPIN_ROLE_V1 <= SHELL_BYTES as usize);
const PAY_ROLE: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<E>();
const FACTOR_BASE: usize = size_of::<&JobBudgetV1>()
    + size_of::<&CanonicalCscViewV1>()
    + size_of::<&AtomicBool>()
    + size_of::<BoundCsc>()
    + size_of::<FactorDraft>()
    + size_of::<Meter>()
    + size_of::<Report>()
    + size_of::<NativeCscLuPolicyV1>()
    + size_of::<Error>();
const FACTOR_ENTRY: usize = FACTOR_BASE
    + PAY_ROLE
    + 3 * size_of::<PinEntry>()
    + 3 * size_of::<OwnerEntry>()
    + size_of::<[usize; 8]>()
    + 2 * size_of::<NativeCscDescriptorV1>();
const FACTOR_ADMIT: usize = FACTOR_BASE
    + PAY_ROLE
    + size_of::<[RoleRecord; 4]>()
    + size_of::<[ReservationEntry; 4]>()
    + size_of::<[Key; 4]>()
    + size_of::<[u64; 4]>()
    + size_of::<[usize; 4]>()
    + size_of::<[OwnerEntry; 2]>()
    + size_of::<[PinEntry; 2]>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>();
const FACTOR_TRAVERSE: usize = FACTOR_BASE
    + PAY_ROLE
    + size_of::<Arena>()
    + size_of::<&mut Arena>()
    + size_of::<[usize; 18]>()
    + size_of::<[u64; 8]>()
    + size_of::<[f64; 6]>()
    + 3 * size_of::<Site>()
    + size_of::<FP>()
    + size_of::<[u64; 4]>();
const FACTOR_CLEANUP: usize = FACTOR_BASE
    + PAY_ROLE
    + size_of::<[Option<(Key, Key)>; 4]>()
    + size_of::<RoleRecord>()
    + size_of::<RoleFailure>()
    + size_of::<ReservationEntry>()
    + size_of::<Option<NativeBuffer<u64>>>()
    + size_of::<Option<NativeBuffer<f64>>>();
const FACTOR_SEAL: usize = FACTOR_CLEANUP
    + size_of::<NativeCscLuFactorReceiptV1>()
    + size_of::<[PendingCommitMember; 2]>()
    + size_of::<[CommitKeyRecord; 2]>()
    + size_of::<OwnerInner<u64>>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<NativeCscLuDescriptorV1>()
    + size_of::<WorkPrepayReceiptV1>();
pub const NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1: [usize; 6] = [
    FACTOR_ENTRY,
    FACTOR_ADMIT,
    FACTOR_TRAVERSE,
    FACTOR_TRAVERSE
        + 4 * size_of::<Interval>()
        + size_of::<[f64; 4]>()
        + size_of::<Option<(f64, Interval)>>(),
    FACTOR_CLEANUP,
    FACTOR_SEAL,
];
const SOLVE_BASE: usize = size_of::<&JobBudgetV1>()
    + size_of::<&CanonicalCscViewV1>()
    + size_of::<&NativeCscLuFactorV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&AtomicBool>()
    + size_of::<SolveInput>()
    + size_of::<SolveDraft>()
    + size_of::<Meter>()
    + size_of::<Report>()
    + size_of::<NativeCscLuSolvePolicyV1>()
    + size_of::<Error>();
const SOLVE_ENTRY: usize = SOLVE_BASE
    + PAY_ROLE
    + 6 * size_of::<PinEntry>()
    + 6 * size_of::<OwnerEntry>()
    + size_of::<[(ResourceOwnerIdV1, u64); 6]>()
    + size_of::<NativeCscLuDescriptorV1>();
const SOLVE_ADMIT: usize = SOLVE_BASE
    + PAY_ROLE
    + size_of::<[RoleRecord; 2]>()
    + size_of::<[ReservationEntry; 2]>()
    + size_of::<[Key; 2]>()
    + size_of::<[u64; 2]>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>();
const SOLVE_TRIANGULAR: usize = SOLVE_BASE
    + PAY_ROLE
    + size_of::<&mut Vec<f64>>()
    + size_of::<[usize; 12]>()
    + size_of::<[f64; 4]>()
    + 2 * size_of::<Site>();
const SOLVE_AUDIT: usize = SOLVE_BASE
    + PAY_ROLE
    + size_of::<OriginalRowPlan>()
    + size_of::<&OriginalRowPlan>()
    + size_of::<&mut Vec<u64>>()
    + size_of::<&[f64]>()
    + size_of::<[&[u64]; 3]>()
    + size_of::<[usize; 12]>()
    + size_of::<[f64; 5]>()
    + size_of::<Evidence>()
    + 3 * size_of::<Site>();
const SOLVE_EXACT: usize = SOLVE_AUDIT
    + size_of::<crate::dyadic::Bins<67>>()
    + 2 * size_of::<[u64; 67]>()
    + size_of::<[u64; 9]>()
    + size_of::<Option<(Ratio, Ratio)>>()
    + 3 * size_of::<Ratio>()
    + size_of::<NativeCscDefectCauseV1>();
const SOLVE_COMMIT: usize = SOLVE_ADMIT
    + size_of::<NativeCscLuSolveReceiptV1>()
    + size_of::<PendingCommitMember>()
    + size_of::<CommitKeyRecord>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<WorkPrepayReceiptV1>()
    + size_of::<RoleRecord>()
    + size_of::<ReservationEntry>();
pub const NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1: [usize; 6] = [
    SOLVE_ENTRY,
    SOLVE_ADMIT,
    SOLVE_TRIANGULAR,
    SOLVE_AUDIT,
    SOLVE_EXACT,
    SOLVE_COMMIT,
];
const _: () = {
    let mut i = 0;
    while i < 6 {
        assert!(NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        assert!(NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

#[cfg(test)]
mod invariant_latch_r {
    use super::*;

    #[test]
    fn n6a1_r_private_factor_invariant_latches_but_wrong_source_does_not() {
        let cancel = AtomicBool::new(false);
        let limits = ResourceLimitsV1 {
            resident_bytes: 1 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        for corruption in 0..3 {
            let ctx = create_resource_context_v1(
                ResourceRequestV1::ExplicitV1(limits),
                LedgerSlotsV1 {
                    jobs: 1,
                    owners: 12,
                    pins: 16,
                    reservations: 12,
                    metadata_bytes: 1_000_000,
                },
                &cancel,
            )
            .unwrap();
            let job = ctx.open_job(limits, &cancel).unwrap();
            let ptr = job.import_u64(&[0, 1], &cancel).unwrap().0;
            let rows = job.import_u64(&[0], &cancel).unwrap().0;
            let values = job.import_f64(&[2.], &cancel).unwrap().0;
            let source = job
                .validate_csc(
                    CscShapeV1 { rows: 1, cols: 1 },
                    &ptr,
                    &rows,
                    &values,
                    &cancel,
                )
                .unwrap();
            let rhs = job.import_f64(&[4.], &cancel).unwrap().0;
            let policy = NativeCscLuPolicyV1 {
                backend: NativeCscLuBackendV1::NativeRowPivotV1,
                profile: Profile::CertifiedPivots,
                scaling: Scale::None,
                fill_slots: 1,
            };
            let (mut factor, _) = job
                .factor_native_csc_lu_v1(&source, policy, &cancel)
                .unwrap();
            let solve = NativeCscLuSolvePolicyV1 {
                audit: Audit::ExactComponentwise,
                relative_tolerance_bits: 0,
            };
            // Actual private factor is genuine: verify the successful original solve
            // before exercising either impossible descriptor branch.
            let (x, _) = job
                .solve_native_csc_lu_v1(&source, &factor, &rhs, solve, &cancel)
                .unwrap();
            assert_eq!(x.as_slice(), &[2.]);
            drop(x);
            let ptr2 = job.import_u64(&[0, 1], &cancel).unwrap().0;
            let rows2 = job.import_u64(&[0], &cancel).unwrap().0;
            let values2 = job.import_f64(&[2.], &cancel).unwrap().0;
            let same_bytes_other_source = job
                .validate_csc(
                    CscShapeV1 { rows: 1, cols: 1 },
                    &ptr2,
                    &rows2,
                    &values2,
                    &cancel,
                )
                .unwrap();
            let before = ctx.snapshot().unwrap();
            let matrix = match corruption {
                0 => &same_bytes_other_source,
                1 => {
                    factor.desc.factor_owner_ids[0] = source.descriptor().ptr_owner;
                    &source
                }
                _ => {
                    factor.desc.factor_capacity_bytes[0] += 8;
                    &source
                }
            };
            let error = job
                .solve_native_csc_lu_v1(matrix, &factor, &rhs, solve, &cancel)
                .err()
                .expect("no output on source/descriptor refusal");
            // A latched invariant deliberately disables the public diagnostic API.
            // Inspect the actual ledger under its lock only in this private test.
            let after = if corruption == 0 {
                ctx.snapshot().unwrap()
            } else {
                assert_eq!(
                    ctx.snapshot().err().unwrap().code,
                    ResourceLedgerCodeV1::Unavailable
                );
                let guard = ctx.inner.state.lock().unwrap();
                ctx.snapshot_locked(&guard)
            };
            assert_eq!(error.stage, St::Bind);
            assert_eq!(error.work, WorkPrepayReceiptV1::default());
            assert_eq!(after.work_spent, before.work_spent);
            assert_eq!(after.committed_bytes, before.committed_bytes);
            assert_eq!(after.pending_bytes, before.pending_bytes);
            assert_eq!(after.live_owners, before.live_owners);
            assert_eq!(after.live_pin_slots, before.live_pin_slots);
            assert_eq!(after.live_reservations, before.live_reservations);
            assert_eq!(after.allocator_attempts, before.allocator_attempts);
            assert_eq!(source.values(), &[2.]);
            assert_eq!(rhs.as_slice(), &[4.]);
            if corruption == 0 {
                assert!(matches!(
                    error.cause,
                    Cause::Input {
                        code: Code::WrongSource,
                        ..
                    }
                ));
                assert_eq!(after.health, H::Ready);
            } else {
                assert!(matches!(
                    error.cause,
                    Cause::Input {
                        code: Code::Invariant,
                        ..
                    }
                ));
                assert_eq!(after.health, H::InvariantUnavailable);
            }
        }
    }
}

#[cfg(test)]
#[path = "n7a2_lu_repin_exact_role_r.rs"]
mod n7a2_lu_repin_exact_role_r;
