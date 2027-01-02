//! Genuine same-job dense QR uses the shared A04 QR arithmetic on ledger-owned buffers.
#![allow(clippy::result_large_err)]
use super::*;
use crate::matrix::factor_native::NativeAffine as Affine;
use crate::matrix::qr_v1 as core;
use core::{
    Coords, PackedMeta, QrPhaseV1, QrRankDecisionV2, QrRankProgressV2, QrStageV1, QrWideCountsV1,
    QrWideErrorV1, RankPolicy, RankedPolicy, StrictRank,
};
type Context = core::Context<u64>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDenseQrRoleV1 {
    Packed,
    Tau,
    Permutation,
    Scratch,
    Output,
    Residual,
}
impl NativeDenseQrRoleV1 {
    fn index(self) -> usize {
        match self {
            Self::Packed | Self::Scratch => 0,
            Self::Tau | Self::Output => 1,
            Self::Permutation | Self::Residual => 2,
        }
    }
    fn op(self) -> RoleOp {
        RoleOp::dense_qr(self, self.index())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDenseQrSourceCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    Shape,
    Invariant,
    RankCapacity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // Fixed, preadmitted wide failure snapshot; cancellation must not allocate an untracked box.
pub enum NativeDenseQrCauseV1 {
    Source {
        code: NativeDenseQrSourceCodeV1,
        need: Option<u128>,
        cap: Option<u128>,
    },
    Ledger {
        role: Option<NativeDenseQrRoleV1>,
        phase: Option<GroupPhaseV1>,
        error: ResourceLedgerErrorV1,
    },
    Lower(QrWideErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrErrorV1 {
    pub cause: NativeDenseQrCauseV1,
    pub reserved_work: u64,
    pub requested_bytes: [u64; 3],
    pub actual_capacity_bytes: [Option<u64>; 3],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrDescriptorV1 {
    pub m: u64,
    pub n: u64,
    pub source_owner_id: ResourceOwnerIdV1,
    pub source_capacity_bytes: u64,
    pub source_digest: [u8; 32],
    pub factor_digest: [u8; 32],
    pub scale_bits: u64,
    pub rank_threshold_bits: u64,
    pub initial_max_norm_bits: u64,
    pub factor_owner_ids: [ResourceOwnerIdV1; 3],
    pub factor_capacity_bytes: [u64; 3],
}
pub struct NativeDenseQrFactorV1<'j> {
    packed: PinnedF64V1<'j>,
    tau: PinnedF64V1<'j>,
    perm: PinnedU64V1<'j>,
    meta: PackedMeta,
    desc: NativeDenseQrDescriptorV1,
}
impl NativeDenseQrFactorV1<'_> {
    pub fn descriptor(&self) -> NativeDenseQrDescriptorV1 {
        self.desc
    }
    pub fn words(&self) -> &[f64] {
        self.packed.as_slice()
    }
    pub fn tau(&self) -> &[f64] {
        self.tau.as_slice()
    }
    pub fn permutation(&self) -> &[u64] {
        self.perm.as_slice()
    }
    pub fn share(&self) -> TrackedNativeDenseQrFactorV1 {
        TrackedNativeDenseQrFactorV1 {
            job: self.packed.job.key,
            packed: self.packed.share(),
            tau: self.tau.share(),
            perm: self.perm.share(),
            meta: self.meta,
            desc: self.desc,
        }
    }
}
#[derive(Clone)]
pub struct TrackedNativeDenseQrFactorV1 {
    job: Key,
    packed: TrackedF64V1,
    tau: TrackedF64V1,
    perm: TrackedU64V1,
    meta: PackedMeta,
    desc: NativeDenseQrDescriptorV1,
}
impl std::fmt::Debug for TrackedNativeDenseQrFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedNativeDenseQrFactorV1")
            .field("descriptor", &self.desc)
            .finish()
    }
}
impl PartialEq for TrackedNativeDenseQrFactorV1 {
    fn eq(&self, o: &Self) -> bool {
        self.same_owner(o)
    }
}
impl Eq for TrackedNativeDenseQrFactorV1 {}
impl TrackedNativeDenseQrFactorV1 {
    pub fn descriptor(&self) -> NativeDenseQrDescriptorV1 {
        self.desc
    }
    pub fn same_owner(&self, o: &Self) -> bool {
        self.job == o.job
            && self.desc == o.desc
            && self.packed.same_owner(&o.packed)
            && self.tau.same_owner(&o.tau)
            && self.perm.same_owner(&o.perm)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrFactorReceiptV1 {
    pub descriptor: NativeDenseQrDescriptorV1,
    pub reserved_work: u64,
    pub counts: QrWideCountsV1,
    pub requested_bytes: [u64; 3],
    pub actual_capacity_bytes: [u64; 3],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrSolveReceiptV1 {
    pub factor: NativeDenseQrDescriptorV1,
    pub rhs_shape: [u64; 2],
    pub rhs_owner_id: ResourceOwnerIdV1,
    pub rhs_capacity_bytes: u64,
    pub output_shape: [u64; 2],
    pub residual_shape: [u64; 2],
    pub output_owner_id: ResourceOwnerIdV1,
    pub residual_owner_id: ResourceOwnerIdV1,
    pub residual_capacity_bytes: u64,
    pub scratch_capacity_bytes: u64,
    pub output_capacity_bytes: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub distinct_input_bytes: u128,
    pub reserved_work: u64,
    pub counts: QrWideCountsV1,
    pub requested_bytes: [u64; 3],
    pub actual_capacity_bytes: [u64; 3],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrResultDescriptorV1 {
    pub output_shape: [u64; 2],
    pub residual_shape: [u64; 2],
    pub output_owner_id: ResourceOwnerIdV1,
    pub output_capacity_bytes: u64,
    pub residual_owner_id: ResourceOwnerIdV1,
    pub residual_capacity_bytes: u64,
}
pub struct NativeDenseQrResultV1<'j> {
    solution: PinnedF64V1<'j>,
    residual: PinnedF64V1<'j>,
    desc: NativeDenseQrResultDescriptorV1,
}
impl NativeDenseQrResultV1<'_> {
    pub fn descriptor(&self) -> NativeDenseQrResultDescriptorV1 {
        self.desc
    }
    pub fn solution(&self) -> &PinnedF64V1<'_> {
        &self.solution
    }
    pub fn residual(&self) -> &PinnedF64V1<'_> {
        &self.residual
    }
    pub fn share(&self) -> TrackedNativeDenseQrResultV1 {
        TrackedNativeDenseQrResultV1 {
            job: self.solution.job.key,
            solution: self.solution.share(),
            residual: self.residual.share(),
            desc: self.desc,
        }
    }
}
#[derive(Clone)]
pub struct TrackedNativeDenseQrResultV1 {
    job: Key,
    solution: TrackedF64V1,
    residual: TrackedF64V1,
    desc: NativeDenseQrResultDescriptorV1,
}
impl std::fmt::Debug for TrackedNativeDenseQrResultV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedNativeDenseQrResultV1")
            .field("descriptor", &self.desc)
            .finish()
    }
}
impl PartialEq for TrackedNativeDenseQrResultV1 {
    fn eq(&self, o: &Self) -> bool {
        self.same_owner(o)
    }
}
impl Eq for TrackedNativeDenseQrResultV1 {}
impl TrackedNativeDenseQrResultV1 {
    pub fn descriptor(&self) -> NativeDenseQrResultDescriptorV1 {
        self.desc
    }
    pub fn solution(&self) -> &TrackedF64V1 {
        &self.solution
    }
    pub fn residual(&self) -> &TrackedF64V1 {
        &self.residual
    }
    pub fn same_owner(&self, o: &Self) -> bool {
        self.job == o.job
            && self.desc == o.desc
            && self.solution.same_owner(&o.solution)
            && self.residual.same_owner(&o.residual)
    }
}
/// Rank-aware wrappers retain the exact common authority. No way to extract
/// the inner strict handle, or to supply a caller-selected numerical rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrRankedDescriptorV2 {
    pub common: NativeDenseQrDescriptorV1,
    pub rank: QrRankDecisionV2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RankStamp {
    rank: QrRankDecisionV2,
    factor_digest: [u8; 32],
    source_owner_id: ResourceOwnerIdV1,
    factor_owner_ids: [ResourceOwnerIdV1; 3],
}
impl RankStamp {
    fn new(rank: QrRankDecisionV2, common: &NativeDenseQrDescriptorV1) -> Self {
        Self {
            rank,
            factor_digest: common.factor_digest,
            source_owner_id: common.source_owner_id,
            factor_owner_ids: common.factor_owner_ids,
        }
    }
    fn matches(&self, rank: &QrRankDecisionV2, common: &NativeDenseQrDescriptorV1) -> bool {
        &self.rank == rank
            && self.factor_digest == common.factor_digest
            && self.source_owner_id == common.source_owner_id
            && self.factor_owner_ids == common.factor_owner_ids
    }
}
pub struct NativeDenseQrRankedFactorV2<'j> {
    common: NativeDenseQrFactorV1<'j>,
    rank: QrRankDecisionV2,
    stamp: RankStamp,
}
impl NativeDenseQrRankedFactorV2<'_> {
    pub fn descriptor(&self) -> NativeDenseQrRankedDescriptorV2 {
        NativeDenseQrRankedDescriptorV2 {
            common: self.common.descriptor(),
            rank: self.rank,
        }
    }
    pub fn words(&self) -> &[f64] {
        self.common.words()
    }
    pub fn tau(&self) -> &[f64] {
        self.common.tau()
    }
    pub fn permutation(&self) -> &[u64] {
        self.common.permutation()
    }
    pub fn share(&self) -> TrackedNativeDenseQrRankedFactorV2 {
        TrackedNativeDenseQrRankedFactorV2 {
            common: self.common.share(),
            rank: self.rank,
            stamp: self.stamp,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackedNativeDenseQrRankedFactorV2 {
    common: TrackedNativeDenseQrFactorV1,
    rank: QrRankDecisionV2,
    stamp: RankStamp,
}
impl TrackedNativeDenseQrRankedFactorV2 {
    pub fn descriptor(&self) -> NativeDenseQrRankedDescriptorV2 {
        NativeDenseQrRankedDescriptorV2 {
            common: self.common.descriptor(),
            rank: self.rank,
        }
    }
    pub fn same_owner(&self, o: &Self) -> bool {
        self.rank == o.rank && self.stamp == o.stamp && self.common.same_owner(&o.common)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrRankedFactorReceiptV2 {
    pub common: NativeDenseQrFactorReceiptV1,
    pub rank: QrRankDecisionV2,
    pub rank_tail_words: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrRankedSolveReceiptV2 {
    pub common: NativeDenseQrSolveReceiptV1,
    pub rank: QrRankDecisionV2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrRankedErrorV2 {
    pub common: NativeDenseQrErrorV1,
    pub rank_progress: Option<QrRankProgressV2>,
}
impl NativeDenseQrRankedErrorV2 {
    fn from_common(common: NativeDenseQrErrorV1) -> Self {
        Self {
            common,
            rank_progress: None,
        }
    }
}
use NativeDenseQrCauseV1 as Cause;
use NativeDenseQrErrorV1 as Error;
use NativeDenseQrRoleV1 as Role;
use NativeDenseQrSourceCodeV1 as Code;
type A<T> = Result<T, Error>;
#[derive(Clone, Copy, Default)]
struct Report {
    paid: u64,
    requested: [u64; 3],
    actual: [Option<u64>; 3],
}
impl Report {
    fn fail(self, cause: Cause) -> Error {
        Error {
            cause,
            reserved_work: self.paid,
            requested_bytes: self.requested,
            actual_capacity_bytes: self.actual,
        }
    }
    fn lower(self, e: QrWideErrorV1) -> Error {
        self.fail(Cause::Lower(e))
    }
    fn ledger(self, e: E) -> Error {
        self.fail(Cause::Ledger {
            role: None,
            phase: None,
            error: e,
        })
    }
    fn stage(self, e: StageFailure, roles: &[Role]) -> Error {
        self.fail(Cause::Ledger {
            role: e.role.and_then(|r| roles.get(r).copied()),
            phase: Some(e.phase),
            error: e.error,
        })
    }
    fn role(mut self, role: Role, e: RoleFailure) -> Error {
        if e.actual.is_some() {
            self.actual[role.index()] = e.actual;
        }
        self.fail(Cause::Ledger {
            role: Some(role),
            phase: Some(e.phase),
            error: e.error,
        })
    }
    fn source(self, code: Code) -> Error {
        self.fail(Cause::Source {
            code,
            need: None,
            cap: None,
        })
    }
    fn binding(self, e: SourceBindingError) -> Error {
        match e {
            SourceBindingError::ForeignContext => self.source(Code::ForeignContext),
            SourceBindingError::WrongJob => self.source(Code::WrongJob),
            SourceBindingError::Ledger(e) => self.ledger(e),
        }
    }
}
fn shape(r: Report, rows: u64, cols: u64, actual: u64) -> A<usize> {
    let n = u128::from(rows) * u128::from(cols);
    if rows == 0 || cols == 0 || n != u128::from(actual) || n > isize::MAX as u128 / 8 {
        return Err(r.fail(Cause::Source {
            code: Code::Shape,
            need: Some(n),
            cap: Some(u128::from(actual)),
        }));
    }
    usize::try_from(rows).map_err(|_| r.source(Code::Shape))
}
fn affine(words: &[f64], rows: usize, cols: u64, r: Report) -> A<Affine<'_>> {
    Ok(Affine {
        owner: words,
        rows,
        cols: usize::try_from(cols).map_err(|_| r.source(Code::Shape))?,
        offset: 0,
        strides: [1, i64::try_from(rows).map_err(|_| r.source(Code::Shape))?],
    })
}
fn factor_consistent(
    f: &NativeDenseQrFactorV1<'_>,
    words: &[f64],
    tau: &[f64],
    perm: &[u64],
    rank: Option<&QrRankDecisionV2>,
) -> bool {
    let d = f.desc;
    std::ptr::eq(words, f.words())
        && std::ptr::eq(tau, f.tau())
        && std::ptr::eq(perm, f.permutation())
        && d.factor_owner_ids == [f.packed.owner_id(), f.tau.owner_id(), f.perm.owner_id()]
        && d.factor_capacity_bytes
            == [
                f.packed.capacity_bytes(),
                f.tau.capacity_bytes(),
                f.perm.capacity_bytes(),
            ]
        && !d.factor_owner_ids.contains(&d.source_owner_id)
        && d.factor_owner_ids[0] != d.factor_owner_ids[1]
        && d.factor_owner_ids[0] != d.factor_owner_ids[2]
        && d.factor_owner_ids[1] != d.factor_owner_ids[2]
        && d.m == f.meta.m() as u64
        && d.n == f.meta.n() as u64
        && d.scale_bits == f.meta.scale().to_bits()
        && d.rank_threshold_bits == f.meta.threshold().to_bits()
        && d.initial_max_norm_bits == f.meta.initial().to_bits()
        && d.source_digest == f.meta.source_digest()
        && d.factor_digest == f.meta.factor_digest()
        && match rank {
            None => f.meta.borrow(words, tau, perm),
            Some(rank) => f.meta.borrow_ranked(words, tau, perm, Some(rank)),
        }
        .is_some()
}
impl JobBudgetV1 {
    pub fn pin_native_dense_qr_factor<'j>(
        &'j self,
        value: &TrackedNativeDenseQrFactorV1,
        cancel: &AtomicBool,
    ) -> A<NativeDenseQrFactorV1<'j>> {
        self.pin_dense_qr_factor_inner(value, cancel, None)
    }
    pub fn pin_native_dense_qr_ranked_factor_v2<'j>(
        &'j self,
        value: &TrackedNativeDenseQrRankedFactorV2,
        cancel: &AtomicBool,
    ) -> Result<NativeDenseQrRankedFactorV2<'j>, NativeDenseQrRankedErrorV2> {
        if !value.stamp.matches(&value.rank, &value.common.desc) {
            return Err(NativeDenseQrRankedErrorV2::from_common(
                Report::default().source(Code::Invariant),
            ));
        }
        let common = self
            .pin_dense_qr_factor_inner(&value.common, cancel, Some(&value.rank))
            .map_err(NativeDenseQrRankedErrorV2::from_common)?;
        Ok(NativeDenseQrRankedFactorV2 {
            common,
            rank: value.rank,
            stamp: value.stamp,
        })
    }
    fn pin_dense_qr_factor_inner<'j>(
        &'j self,
        value: &TrackedNativeDenseQrFactorV1,
        cancel: &AtomicBool,
        rank: Option<&QrRankDecisionV2>,
    ) -> A<NativeDenseQrFactorV1<'j>> {
        let r = Report::default();
        {
            let g = self.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
            g.job(self.key).map_err(|e| r.ledger(e))?;
            if !Arc::ptr_eq(&self.ctx, &value.packed.inner.ctx)
                || !Arc::ptr_eq(&self.ctx, &value.tau.inner.ctx)
                || !Arc::ptr_eq(&self.ctx, &value.perm.inner.ctx)
            {
                return Err(r.source(Code::ForeignContext));
            }
            if self.key != value.job {
                return Err(r.source(Code::WrongJob));
            }
        }
        let f = NativeDenseQrFactorV1 {
            packed: self
                .pin_f64(&value.packed, cancel)
                .map_err(|e| r.ledger(e))?,
            tau: self.pin_f64(&value.tau, cancel).map_err(|e| r.ledger(e))?,
            perm: self.pin_u64(&value.perm, cancel).map_err(|e| r.ledger(e))?,
            meta: value.meta,
            desc: value.desc,
        };
        {
            let mut g = self.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
            let w = self
                .bind_source(&mut g, f.packed.job, f.packed.key, &f.packed.owner.inner)
                .map_err(|e| r.binding(e))?;
            let t = self
                .bind_source(&mut g, f.tau.job, f.tau.key, &f.tau.owner.inner)
                .map_err(|e| r.binding(e))?;
            let p = self
                .bind_source(&mut g, f.perm.job, f.perm.key, &f.perm.owner.inner)
                .map_err(|e| r.binding(e))?;
            if !factor_consistent(&f, w, t, p, rank) {
                g.health = H::InvariantUnavailable;
                return Err(r.source(Code::Invariant));
            }
        }
        check_cancel(cancel).map_err(|e| r.ledger(e))?;
        Ok(f)
    }
    pub fn pin_native_dense_qr_result<'j>(
        &'j self,
        value: &TrackedNativeDenseQrResultV1,
        cancel: &AtomicBool,
    ) -> A<NativeDenseQrResultV1<'j>> {
        let r = Report::default();
        {
            let g = self.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
            g.job(self.key).map_err(|e| r.ledger(e))?;
            if !Arc::ptr_eq(&self.ctx, &value.solution.inner.ctx)
                || !Arc::ptr_eq(&self.ctx, &value.residual.inner.ctx)
            {
                return Err(r.source(Code::ForeignContext));
            }
            if self.key != value.job {
                return Err(r.source(Code::WrongJob));
            }
        }
        let v = NativeDenseQrResultV1 {
            solution: self
                .pin_f64(&value.solution, cancel)
                .map_err(|e| r.ledger(e))?,
            residual: self
                .pin_f64(&value.residual, cancel)
                .map_err(|e| r.ledger(e))?,
            desc: value.desc,
        };
        {
            let mut g = self.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
            let x = self
                .bind_source(
                    &mut g,
                    v.solution.job,
                    v.solution.key,
                    &v.solution.owner.inner,
                )
                .map_err(|e| r.binding(e))?;
            let p = self
                .bind_source(
                    &mut g,
                    v.residual.job,
                    v.residual.key,
                    &v.residual.owner.inner,
                )
                .map_err(|e| r.binding(e))?;
            let d = v.desc;
            if d.output_owner_id != v.solution.owner_id()
                || d.residual_owner_id != v.residual.owner_id()
                || d.output_owner_id == d.residual_owner_id
                || d.output_capacity_bytes != v.solution.capacity_bytes()
                || d.residual_capacity_bytes != v.residual.capacity_bytes()
                || d.residual_shape != [1, d.output_shape[1]]
                || shape(r, d.output_shape[0], d.output_shape[1], x.len() as u64).is_err()
                || shape(r, 1, d.output_shape[1], p.len() as u64).is_err()
            {
                g.health = H::InvariantUnavailable;
                return Err(r.source(Code::Invariant));
            }
        }
        check_cancel(cancel).map_err(|e| r.ledger(e))?;
        Ok(v)
    }
}
const FACTOR_TABLE: [RoleSpec; 3] = [
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::U64, true),
];
const SOLVE_TABLE: [RoleSpec; 3] = [
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, true),
];
struct FactorDraft<'j> {
    res: PhaseReservation<'j, 3>,
    packed: Option<NativeBuffer<f64>>,
    tau: Option<NativeBuffer<f64>>,
    perm: Option<NativeBuffer<u64>>,
    pp: Option<Arc<OwnerInner<f64>>>,
    pt: Option<Arc<OwnerInner<f64>>>,
    pm: Option<Arc<OwnerInner<u64>>>,
}
impl<'j> FactorDraft<'j> {
    fn new(j: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(j, &FACTOR_TABLE),
            packed: None,
            tau: None,
            perm: None,
            pp: None,
            pt: None,
            pm: None,
        }
    }
}
impl Drop for FactorDraft<'_> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            drop_shared(Role::Packed.op(), &mut self.packed, &mut self.pp);
            drop_shared(Role::Tau.op(), &mut self.tau, &mut self.pt);
            drop_shared(Role::Permutation.op(), &mut self.perm, &mut self.pm);
            let _ = self.res.release_roles(self.res.active);
        }
    }
}
struct SolveDraft<'j> {
    res: PhaseReservation<'j, 3>,
    scratch: Option<NativeBuffer<f64>>,
    out: Option<NativeBuffer<f64>>,
    residual: Option<NativeBuffer<f64>>,
    pending: Option<Arc<OwnerInner<f64>>>,
    pr: Option<Arc<OwnerInner<f64>>>,
}
impl<'j> SolveDraft<'j> {
    fn new(j: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(j, &SOLVE_TABLE),
            scratch: None,
            out: None,
            residual: None,
            pending: None,
            pr: None,
        }
    }
}
impl Drop for SolveDraft<'_> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            drop_shared(Role::Scratch.op(), &mut self.scratch, &mut None);
            drop_shared(Role::Output.op(), &mut self.out, &mut self.pending);
            drop_shared(Role::Residual.op(), &mut self.residual, &mut self.pr);
            let _ = self.res.release_roles(self.res.active);
        }
    }
}
fn bind_dense<'a>(
    job: &'a JobBudgetV1,
    a: &'a PinnedF64V1<'_>,
    cancel: &AtomicBool,
    r: Report,
) -> A<&'a [f64]> {
    let mut g = job.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
    let x = job
        .bind_source(&mut g, a.job, a.key, &a.owner.inner)
        .map_err(|e| r.binding(e))?;
    if !std::ptr::eq(x, a.as_slice()) {
        g.health = H::InvariantUnavailable;
        return Err(r.source(Code::Invariant));
    }
    Ok(x)
}
#[inline(never)]
#[allow(clippy::too_many_arguments)] // Explicit preadmitted role and rank authority; no unpriced aggregate.
fn factor_commit<'j, P: RankPolicy>(
    j: &'j JobBudgetV1,
    mut d: FactorDraft<'j>,
    mut c: Context,
    source: (PackedMeta, &PinnedF64V1<'_>),
    expected_poll: u64,
    r: Report,
    cancel: &AtomicBool,
    policy: &mut P,
) -> A<(NativeDenseQrFactorV1<'j>, NativeDenseQrFactorReceiptV1)> {
    let (meta, a) = source;
    if let Some(progress) = policy.progress() {
        let valid = progress.decision.as_ref().is_some_and(|rank| {
            meta.borrow_ranked(
                d.packed.as_mut().expect("actual packed").get_mut(),
                d.tau.as_mut().expect("actual tau").get_mut(),
                d.perm.as_mut().expect("actual permutation").get_mut(),
                Some(rank),
            )
            .is_some()
        });
        if !valid {
            return Err(r.lower(c.error(
                "R_A04_QR_FACTOR_IDENTITY",
                QrPhaseV1::Commit,
                Coords::default(),
                None,
                None,
            )));
        }
    }
    prepare_shared(
        &d.res,
        Role::Packed.op(),
        &mut d.packed,
        &mut d.pp,
        r.actual[0],
        cancel,
    )
    .map_err(|e| r.role(Role::Packed, e))?;
    prepare_shared(
        &d.res,
        Role::Tau.op(),
        &mut d.tau,
        &mut d.pt,
        r.actual[1],
        cancel,
    )
    .map_err(|e| r.role(Role::Tau, e))?;
    prepare_shared(
        &d.res,
        Role::Permutation.op(),
        &mut d.perm,
        &mut d.pm,
        r.actual[2],
        cancel,
    )
    .map_err(|e| r.role(Role::Permutation, e))?;
    c.poll(QrPhaseV1::Commit, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))?;
    let counts = c.counts;
    let mut rank = meta.n() as u64;
    let mut rank_valid = true;
    if let Some(p) = policy.progress() {
        rank = p.completed_rank;
        rank_valid = rank <= meta.m().min(meta.n()) as u64
            && p.decision.is_some_and(|d| d.numerical_rank == rank)
            && p.padded_words == (meta.n() as u64).saturating_sub(rank);
    }
    if !rank_valid
        || counts.polls > expected_poll
        || counts.pivots_completed != rank
        || counts
            .identity_reflectors
            .checked_add(counts.nontrivial_reflectors)
            != Some(rank)
        || counts.normalized_words != r.requested[0] / 8
        || counts.tau_capacity_bytes != r.actual[1].unwrap_or(0)
        || counts.perm_capacity_bytes != r.actual[2].unwrap_or(0)
        || counts.packed_capacity_bytes != r.actual[0].unwrap_or(0)
    {
        return Err(r.lower(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            QrPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        )));
    }
    let pp = Arc::get_mut(d.pp.as_mut().expect("prepared packed")).expect("unique packed");
    let pt = Arc::get_mut(d.pt.as_mut().expect("prepared tau")).expect("unique tau");
    let pm = Arc::get_mut(d.pm.as_mut().expect("prepared perm")).expect("unique perm");
    let desc = NativeDenseQrDescriptorV1 {
        m: meta.m() as u64,
        n: meta.n() as u64,
        source_owner_id: a.owner_id(),
        source_capacity_bytes: a.capacity_bytes(),
        source_digest: meta.source_digest(),
        factor_digest: meta.factor_digest(),
        scale_bits: meta.scale().to_bits(),
        rank_threshold_bits: meta.threshold().to_bits(),
        initial_max_norm_bits: meta.initial().to_bits(),
        factor_owner_ids: [pp.id, pt.id, pm.id],
        factor_capacity_bytes: [pp.capacity, pt.capacity, pm.capacity],
    };
    #[cfg(test)]
    checkpoint(TestPoint::NativeDenseQrBeforeCommit {
        stage: QrStageV1::Factor,
        counts: c.counts,
        reserved_work: r.paid,
        actual_capacity_bytes: r.actual,
    });
    let [kp, kt, km] = d
        .res
        .commit_set(
            [
                PendingCommitMember::from_unique(0, pp),
                PendingCommitMember::from_unique(1, pt),
                PendingCommitMember::from_unique(2, pm),
            ],
            cancel,
        )
        .map_err(|e| {
            r.fail(Cause::Ledger {
                role: None,
                phase: Some(GroupPhaseV1::Commit),
                error: e,
            })
        })?;
    Ok((
        NativeDenseQrFactorV1 {
            packed: PinnedF64V1 {
                job: j,
                key: kp,
                owner: TrackedF64V1 {
                    inner: d.pp.take().expect("actual packed"),
                },
            },
            tau: PinnedF64V1 {
                job: j,
                key: kt,
                owner: TrackedF64V1 {
                    inner: d.pt.take().expect("actual tau"),
                },
            },
            perm: PinnedU64V1 {
                job: j,
                key: km,
                owner: TrackedU64V1 {
                    inner: d.pm.take().expect("actual permutation"),
                },
            },
            meta,
            desc,
        },
        NativeDenseQrFactorReceiptV1 {
            descriptor: desc,
            reserved_work: r.paid,
            counts,
            requested_bytes: r.requested,
            actual_capacity_bytes: desc.factor_capacity_bytes,
        },
    ))
}
impl JobBudgetV1 {
    pub fn factor_native_dense_qr_v1<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        m: u64,
        n: u64,
        cancel: &AtomicBool,
    ) -> A<(NativeDenseQrFactorV1<'j>, NativeDenseQrFactorReceiptV1)> {
        self.factor_dense_qr_inner(a, m, n, cancel, &mut StrictRank)
    }
    pub fn factor_native_dense_qr_ranked_v2<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        m: u64,
        n: u64,
        cancel: &AtomicBool,
    ) -> Result<
        (
            NativeDenseQrRankedFactorV2<'j>,
            NativeDenseQrRankedFactorReceiptV2,
        ),
        NativeDenseQrRankedErrorV2,
    > {
        let mut policy = RankedPolicy::default();
        let (common, receipt) = self
            .factor_dense_qr_inner(a, m, n, cancel, &mut policy)
            .map_err(|common| NativeDenseQrRankedErrorV2 {
                common,
                rank_progress: Some(policy.progress),
            })?;
        // The shared commit gate checks the actual decision and complete pad.
        let rank = policy
            .progress
            .decision
            .expect("ranked commit validated decision");
        let stamp = RankStamp::new(rank, &receipt.descriptor);
        Ok((
            NativeDenseQrRankedFactorV2 {
                common,
                rank,
                stamp,
            },
            NativeDenseQrRankedFactorReceiptV2 {
                common: receipt,
                rank,
                rank_tail_words: policy.progress.padded_words,
            },
        ))
    }
    fn factor_dense_qr_inner<'j, P: RankPolicy>(
        &'j self,
        a: &PinnedF64V1<'_>,
        m: u64,
        n: u64,
        cancel: &AtomicBool,
        policy: &mut P,
    ) -> A<(NativeDenseQrFactorV1<'j>, NativeDenseQrFactorReceiptV1)> {
        let r = Report::default();
        let mut c = Context::new(QrStageV1::Factor);
        let mut poll = |_, _| cancel.load(Ordering::Acquire);
        c.poll(QrPhaseV1::Entry, Coords::default(), &mut poll)
            .map_err(|e| r.lower(e))?;
        let words = bind_dense(self, a, cancel, r)?;
        if m < n && policy.progress().is_none() {
            return Err(r.source(Code::Shape));
        }
        let rows = shape(r, m, n, words.len() as u64)?;
        let aview = affine(words, rows, n, r)?;
        let q = if policy.progress().is_some() {
            core::factor_ranked_price(&c, m, n, words.len() as u64)
        } else {
            core::factor_price(&c, m, n, words.len() as u64)
        }
        .map_err(|e| r.lower(e))?;
        factor_bound_inner(self, a, &aview, q, c, r, cancel, policy)
    }
}
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn factor_bound_inner<'j, S: core::QrSource, P: RankPolicy>(
    j: &'j JobBudgetV1,
    a: &PinnedF64V1<'_>,
    aview: &S,
    q: core::QrFactorQuoteV1,
    mut c: Context,
    mut r: Report,
    cancel: &AtomicBool,
    policy: &mut P,
) -> A<(NativeDenseQrFactorV1<'j>, NativeDenseQrFactorReceiptV1)> {
    let mut poll = |_, _| cancel.load(Ordering::Acquire);
    r.requested = [q.packed_bytes, q.tau_bytes, q.permutation_bytes];
    let mut d = FactorDraft::new(j);
    d.res
        .admit_stage::<3, 3>(
            [0, 1, 2],
            [q.packed_bytes / 8, q.tau_bytes / 8, q.permutation_bytes / 8],
            u128::from(q.work),
            cancel,
        )
        .map_err(|e| r.stage(e, &[Role::Packed, Role::Tau, Role::Permutation]))?;
    j.debit_work(u128::from(q.work), cancel)
        .map_err(|e| r.ledger(e))?;
    r.paid = q.work;
    c.poll(QrPhaseV1::Admitted, Coords::default(), &mut poll)
        .map_err(|e| r.lower(e))?;
    let seed =
        core::factor_scan_policy(aview, &mut c, &mut poll, policy).map_err(|e| r.lower(e))?;
    r.actual[0] = Some(
        allocate_shared(&d.res, Role::Packed.op(), &mut d.packed, cancel)
            .map_err(|e| r.role(Role::Packed, e))?
            .1,
    );
    c.counts.packed_capacity_bytes = r.actual[0].expect("actual packed capacity");
    r.actual[1] = Some(
        allocate_shared(&d.res, Role::Tau.op(), &mut d.tau, cancel)
            .map_err(|e| r.role(Role::Tau, e))?
            .1,
    );
    c.counts.tau_capacity_bytes = r.actual[1].expect("actual tau");
    r.actual[2] = Some(
        allocate_shared(&d.res, Role::Permutation.op(), &mut d.perm, cancel)
            .map_err(|e| r.role(Role::Permutation, e))?
            .1,
    );
    c.counts.perm_capacity_bytes = r.actual[2].expect("actual permutation");
    let meta = core::factor_into_policy(
        aview,
        &q,
        &mut c,
        &mut poll,
        seed,
        d.packed.as_mut().expect("admitted packed").get_mut(),
        d.tau.as_mut().expect("admitted tau").get_mut(),
        d.perm.as_mut().expect("admitted perm").get_mut(),
        policy,
    )
    .map_err(|e| r.lower(e))?;
    if !aview.verified(&c.counts) {
        return Err(r.lower(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            QrPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        )));
    }
    factor_commit(j, d, c, (meta, a), q.poll, r, cancel, policy)
}
struct SolveInput<'a> {
    rhs: Affine<'a>,
    factor: core::PackedRef<'a>,
    desc: NativeDenseQrDescriptorV1,
    shared: bool,
    distinct: u128,
}
#[allow(clippy::too_many_arguments)] // Explicit preadmitted role and rank authority; no unpriced aggregate.
fn solve_bind<'a>(
    j: &'a JobBudgetV1,
    a: &'a PinnedF64V1<'_>,
    f: &'a NativeDenseQrFactorV1<'_>,
    b: &'a PinnedF64V1<'_>,
    p: u64,
    cancel: &AtomicBool,
    r: Report,
    rank: Option<&QrRankDecisionV2>,
) -> A<SolveInput<'a>> {
    let mut g = j.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
    let av = j
        .bind_source(&mut g, a.job, a.key, &a.owner.inner)
        .map_err(|e| r.binding(e))?;
    let w = j
        .bind_source(&mut g, f.packed.job, f.packed.key, &f.packed.owner.inner)
        .map_err(|e| r.binding(e))?;
    let t = j
        .bind_source(&mut g, f.tau.job, f.tau.key, &f.tau.owner.inner)
        .map_err(|e| r.binding(e))?;
    let pv = j
        .bind_source(&mut g, f.perm.job, f.perm.key, &f.perm.owner.inner)
        .map_err(|e| r.binding(e))?;
    let bv = j
        .bind_source(&mut g, b.job, b.key, &b.owner.inner)
        .map_err(|e| r.binding(e))?;
    let desc = f.desc;
    if desc.source_owner_id != a.owner_id() || desc.source_capacity_bytes != a.capacity_bytes() {
        return Err(r.source(Code::WrongSource));
    }
    if !factor_consistent(f, w, t, pv, rank)
        || !std::ptr::eq(av, a.as_slice())
        || !std::ptr::eq(bv, b.as_slice())
    {
        g.health = H::InvariantUnavailable;
        return Err(r.source(Code::Invariant));
    }
    shape(r, desc.m, desc.n, av.len() as u64)?;
    let rows = shape(r, desc.m, p, bv.len() as u64)?;
    let rhs = affine(bv, rows, p, r)?;
    let packed = match rank {
        None => f.meta.borrow(w, t, pv),
        Some(rank) => f.meta.borrow_ranked(w, t, pv, Some(rank)),
    }
    .ok_or_else(|| r.source(Code::Invariant))?;
    let shared = a.owner.same_owner(&b.owner);
    let ids = [
        (a.owner_id(), a.capacity_bytes()),
        (f.packed.owner_id(), f.packed.capacity_bytes()),
        (f.tau.owner_id(), f.tau.capacity_bytes()),
        (f.perm.owner_id(), f.perm.capacity_bytes()),
        (b.owner_id(), b.capacity_bytes()),
    ];
    let mut distinct = 0u128;
    for (i, (id, cap)) in ids.iter().enumerate() {
        if !ids[..i].iter().any(|(prior, _)| prior == id) {
            distinct += u128::from(*cap);
        }
    }
    drop(g);
    Ok(SolveInput {
        rhs,
        factor: packed,
        desc,
        shared,
        distinct,
    })
}
fn adopt_final(
    c: &mut Context,
    d: &PhaseReservation<'_, 3>,
    role: Role,
    raw: &mut Option<NativeBuffer<f64>>,
    pending: &mut Option<Arc<OwnerInner<f64>>>,
    r: Report,
    cancel: &AtomicBool,
) -> A<()> {
    let (before, after) = match role {
        Role::Output => (QrPhaseV1::BeforeAdoptX, QrPhaseV1::AfterAdoptX),
        Role::Residual => (
            QrPhaseV1::BeforeAdoptResidual,
            QrPhaseV1::AfterAdoptResidual,
        ),
        _ => return Err(r.source(Code::Invariant)),
    };
    c.poll(before, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))?;
    for chunk in raw.as_mut().expect("actual final").get_mut().chunks(256) {
        let completed = if role == Role::Output {
            c.counts.output_adopt_scan_words
        } else {
            c.counts.residual_adopt_scan_words
        };
        #[cfg(test)]
        checkpoint(TestPoint::NativeDenseQrBeforeAdoptChunk {
            role,
            offset: completed,
            elements: chunk.len() as u64,
            counts: c.counts,
        });
        if cancel.load(Ordering::Acquire) {
            return Err(r.lower(c.error(
                "R_CANCELLED",
                before,
                Coords {
                    physical_word: Some(completed),
                    ..Coords::default()
                },
                None,
                None,
            )));
        }
        for &v in chunk {
            if !v.is_finite() {
                return Err(r.lower(c.error(
                    "R_A04_QR_RESULT_ADOPT",
                    before,
                    Coords::default(),
                    Some("adopt"),
                    Some(v.to_bits()),
                )));
            }
            if role == Role::Output {
                c.counts.output_adopt_scan_words += 1;
            } else {
                c.counts.residual_adopt_scan_words += 1;
            }
        }
    }
    prepare_shared(d, role.op(), raw, pending, r.actual[role.index()], cancel)
        .map_err(|e| r.role(role, e))?;
    if role == Role::Output {
        c.counts.output_adoptions += 1;
    } else {
        c.counts.residual_adoptions += 1;
    }
    c.poll(after, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))
}
#[inline(never)]
#[allow(clippy::too_many_arguments)] // Explicit preadmitted role and rank authority; no unpriced aggregate.
fn solve_commit<'j>(
    j: &'j JobBudgetV1,
    mut d: SolveDraft<'j>,
    mut c: Context,
    operands: (&SolveInput<'_>, &PinnedF64V1<'_>, u64),
    rank: Option<u64>,
    expected_poll: u64,
    r: Report,
    cancel: &AtomicBool,
) -> A<(NativeDenseQrResultV1<'j>, NativeDenseQrSolveReceiptV1)> {
    let (i, b, p) = operands;
    release_scratch_shared(
        &mut d.res,
        Role::Scratch.op(),
        &mut d.scratch,
        r.actual[0],
        cancel,
    )
    .map_err(|e| r.role(Role::Scratch, e))?;
    adopt_final(
        &mut c,
        &d.res,
        Role::Output,
        &mut d.out,
        &mut d.pending,
        r,
        cancel,
    )?;
    adopt_final(
        &mut c,
        &d.res,
        Role::Residual,
        &mut d.residual,
        &mut d.pr,
        r,
        cancel,
    )?;
    c.poll(QrPhaseV1::Commit, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))?;
    let counts = c.counts;
    let applied = rank.unwrap_or(i.desc.n).checked_mul(p);
    if counts.polls > expected_poll
        || (rank.is_some()
            && (applied != Some(counts.back_rows_completed)
                || applied != Some(counts.scatter_words)
                || applied
                    != counts
                        .identity_applications_skipped
                        .checked_add(counts.reflector_applications)))
        || counts.staged_columns != p
        || counts.output_adopt_scan_words != r.requested[1] / 8
        || counts.residual_adopt_scan_words != r.requested[2] / 8
        || counts.output_adoptions != 1
        || counts.residual_adoptions != 1
        || counts.scratch_capacity_bytes != r.actual[0].unwrap_or(0)
        || counts.x_capacity_bytes != r.actual[1].unwrap_or(0)
        || counts.residual_capacity_bytes != r.actual[2].unwrap_or(0)
    {
        return Err(r.lower(c.error(
            "R_A04_QR_RESULT_ADOPT",
            QrPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        )));
    }
    let x = Arc::get_mut(d.pending.as_mut().expect("prepared X")).expect("unique X");
    let re = Arc::get_mut(d.pr.as_mut().expect("prepared R")).expect("unique R");
    let desc = NativeDenseQrResultDescriptorV1 {
        output_shape: [i.desc.n, p],
        residual_shape: [1, p],
        output_owner_id: x.id,
        output_capacity_bytes: x.capacity,
        residual_owner_id: re.id,
        residual_capacity_bytes: re.capacity,
    };
    let receipt = NativeDenseQrSolveReceiptV1 {
        factor: i.desc,
        rhs_shape: [i.desc.m, p],
        rhs_owner_id: b.owner_id(),
        rhs_capacity_bytes: b.capacity_bytes(),
        output_shape: desc.output_shape,
        residual_shape: desc.residual_shape,
        output_owner_id: desc.output_owner_id,
        output_capacity_bytes: desc.output_capacity_bytes,
        residual_owner_id: desc.residual_owner_id,
        residual_capacity_bytes: desc.residual_capacity_bytes,
        scratch_capacity_bytes: counts.scratch_capacity_bytes,
        rhs_owner_shared_with_retained_a: i.shared,
        distinct_input_bytes: i.distinct,
        reserved_work: r.paid,
        counts,
        requested_bytes: r.requested,
        actual_capacity_bytes: [counts.scratch_capacity_bytes, x.capacity, re.capacity],
    };
    #[cfg(test)]
    checkpoint(TestPoint::NativeDenseQrBeforeCommit {
        stage: QrStageV1::Solve,
        counts: c.counts,
        reserved_work: r.paid,
        actual_capacity_bytes: r.actual,
    });
    let [kx, kr] = d
        .res
        .commit_set(
            [
                PendingCommitMember::from_unique(1, x),
                PendingCommitMember::from_unique(2, re),
            ],
            cancel,
        )
        .map_err(|e| {
            r.fail(Cause::Ledger {
                role: None,
                phase: Some(GroupPhaseV1::Commit),
                error: e,
            })
        })?;
    Ok((
        NativeDenseQrResultV1 {
            solution: PinnedF64V1 {
                job: j,
                key: kx,
                owner: TrackedF64V1 {
                    inner: d.pending.take().expect("actual X"),
                },
            },
            residual: PinnedF64V1 {
                job: j,
                key: kr,
                owner: TrackedF64V1 {
                    inner: d.pr.take().expect("actual R"),
                },
            },
            desc,
        },
        receipt,
    ))
}
impl JobBudgetV1 {
    pub fn solve_native_dense_qr_v1<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrFactorV1<'_>,
        b: &PinnedF64V1<'_>,
        p: u64,
        cancel: &AtomicBool,
    ) -> A<(NativeDenseQrResultV1<'j>, NativeDenseQrSolveReceiptV1)> {
        self.solve_dense_qr_inner(a, f, b, p, cancel, None)
    }
    pub fn solve_native_dense_qr_ranked_v2<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrRankedFactorV2<'_>,
        b: &PinnedF64V1<'_>,
        p: u64,
        cancel: &AtomicBool,
    ) -> Result<
        (NativeDenseQrResultV1<'j>, NativeDenseQrRankedSolveReceiptV2),
        NativeDenseQrRankedErrorV2,
    > {
        if !f.stamp.matches(&f.rank, &f.common.desc) {
            return Err(NativeDenseQrRankedErrorV2::from_common(
                Report::default().source(Code::Invariant),
            ));
        }
        let (out, common) = self
            .solve_dense_qr_inner(a, &f.common, b, p, cancel, Some(&f.rank))
            .map_err(NativeDenseQrRankedErrorV2::from_common)?;
        Ok((
            out,
            NativeDenseQrRankedSolveReceiptV2 {
                common,
                rank: f.rank,
            },
        ))
    }
    fn solve_dense_qr_inner<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrFactorV1<'_>,
        b: &PinnedF64V1<'_>,
        p: u64,
        cancel: &AtomicBool,
        rank: Option<&QrRankDecisionV2>,
    ) -> A<(NativeDenseQrResultV1<'j>, NativeDenseQrSolveReceiptV1)> {
        let r = Report::default();
        let mut c = Context::new(QrStageV1::Solve);
        let mut poll = |_, _| cancel.load(Ordering::Acquire);
        c.poll(QrPhaseV1::Entry, Coords::default(), &mut poll)
            .map_err(|e| r.lower(e))?;
        let i = solve_bind(self, a, f, b, p, cancel, r, rank)?;
        if i.desc.m < i.desc.n {
            return Err(r.source(Code::Shape));
        }
        let q = if rank.is_some() {
            core::solve_ranked_price(&c, [i.desc.m, i.desc.n, p], [a.len(), b.len()], i.shared)
        } else {
            core::solve_price(&c, [i.desc.m, i.desc.n, p], [a.len(), b.len()], i.shared)
        }
        .map_err(|e| r.lower(e))?;
        solve_bound_inner(
            self,
            i,
            b,
            p,
            &q,
            c,
            r,
            rank.map(|x| x.numerical_rank),
            cancel,
            |q, i, c, d, cancel| {
                core::solve_into_rank(
                    &i.factor,
                    &i.rhs,
                    q,
                    c,
                    &mut |_, _| cancel.load(Ordering::Acquire),
                    d.scratch.as_mut().expect("admitted scratch").get_mut(),
                    d.out.as_mut().expect("admitted X").get_mut(),
                    d.residual.as_mut().expect("admitted R").get_mut(),
                    rank.map(|x| x.numerical_rank),
                )
            },
        )
    }
}
trait SolveQuote {
    fn work(&self) -> u64;
    fn poll(&self) -> u64;
    fn requested(&self) -> [u64; 3];
}
macro_rules! solve_quote {
    ($t:ty) => {
        impl SolveQuote for $t {
            fn work(&self) -> u64 {
                self.work
            }
            fn poll(&self) -> u64 {
                self.poll
            }
            fn requested(&self) -> [u64; 3] {
                [self.scratch_bytes, self.output_bytes, self.residual_bytes]
            }
        }
    };
}
solve_quote!(core::QrSolveQuoteV1);
solve_quote!(core::CodSolveQuoteV1);
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn solve_bound_inner<'j, Q: SolveQuote>(
    j: &'j JobBudgetV1,
    i: SolveInput<'_>,
    b: &PinnedF64V1<'_>,
    p: u64,
    q: &Q,
    mut c: Context,
    mut r: Report,
    rank: Option<u64>,
    cancel: &AtomicBool,
    lower: impl FnOnce(
        &Q,
        &SolveInput<'_>,
        &mut Context,
        &mut SolveDraft<'j>,
        &AtomicBool,
    ) -> core::R<(), u64>,
) -> A<(NativeDenseQrResultV1<'j>, NativeDenseQrSolveReceiptV1)> {
    let mut poll = |_, _| cancel.load(Ordering::Acquire);
    r.requested = q.requested();
    let mut d = SolveDraft::new(j);
    d.res
        .admit_stage::<3, 2>(
            [0, 1, 2],
            [r.requested[0] / 8, r.requested[1] / 8, r.requested[2] / 8],
            u128::from(q.work()),
            cancel,
        )
        .map_err(|e| r.stage(e, &[Role::Scratch, Role::Output, Role::Residual]))?;
    j.debit_work(u128::from(q.work()), cancel)
        .map_err(|e| r.ledger(e))?;
    r.paid = q.work();
    c.poll(QrPhaseV1::Admitted, Coords::default(), &mut poll)
        .map_err(|e| r.lower(e))?;
    core::solve_scan(&i.rhs, &mut c, &mut poll).map_err(|e| r.lower(e))?;
    r.actual[0] = Some(
        allocate_shared(&d.res, Role::Scratch.op(), &mut d.scratch, cancel)
            .map_err(|e| r.role(Role::Scratch, e))?
            .1,
    );
    c.counts.scratch_capacity_bytes = r.actual[0].expect("actual scratch");
    r.actual[1] = Some(
        allocate_shared(&d.res, Role::Output.op(), &mut d.out, cancel)
            .map_err(|e| r.role(Role::Output, e))?
            .1,
    );
    c.counts.x_capacity_bytes = r.actual[1].expect("actual output");
    r.actual[2] = Some(
        allocate_shared(&d.res, Role::Residual.op(), &mut d.residual, cancel)
            .map_err(|e| r.role(Role::Residual, e))?
            .1,
    );
    c.counts.residual_capacity_bytes = r.actual[2].expect("actual residual");
    lower(q, &i, &mut c, &mut d, cancel).map_err(|e| r.lower(e))?;
    solve_commit(j, d, c, (&i, b, p), rank, q.poll(), r, cancel)
}
mod cod;
pub use cod::*;
const fn max_role(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
const PAY: usize = size_of::<ContextInner>()
    + size_of::<MutexGuard<'static, LedgerState>>()
    + 2 * size_of::<JobEntry>()
    + size_of::<ResolvedResourcePolicyV1>()
    + size_of::<E>();
// Report is consumed by the concrete error mapping; count that copy and
// the largest genuinely live typed cause, rather than a hypothetical array.
const ERROR_MAP: usize = size_of::<Report>()
    + size_of::<Cause>()
    + max_role(
        size_of::<QrWideErrorV1>(),
        max_role(
            size_of::<StageFailure>(),
            max_role(size_of::<RoleFailure>(), size_of::<SourceBindingError>()),
        ),
    );
const FACTOR_BASE: usize = size_of::<&JobBudgetV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&AtomicBool>()
    + 2 * size_of::<u64>()
    + size_of::<Report>()
    + size_of::<Context>()
    + size_of::<Affine>()
    + size_of::<core::QrFactorQuoteV1>()
    + size_of::<FactorDraft>()
    + size_of::<Error>();
const SOLVE_BASE: usize = size_of::<&JobBudgetV1>()
    + 2 * size_of::<&PinnedF64V1>()
    + size_of::<&NativeDenseQrFactorV1>()
    + size_of::<&AtomicBool>()
    + size_of::<u64>()
    + size_of::<Report>()
    + size_of::<Context>()
    + size_of::<SolveInput>()
    + size_of::<core::QrSolveQuoteV1>()
    + size_of::<SolveDraft>()
    + size_of::<Error>();
type FReturn<'j> = A<(NativeDenseQrFactorV1<'j>, NativeDenseQrFactorReceiptV1)>;
type SReturn<'j> = A<(NativeDenseQrResultV1<'j>, NativeDenseQrSolveReceiptV1)>;
const FACTOR_ENTRY_LOCAL: usize = size_of::<&[f64]>()
    + size_of::<usize>()
    + size_of::<&AtomicBool>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<A<usize>>()
    + max_role(
        size_of::<A<&[f64]>>(),
        max_role(
            size_of::<A<Affine>>(),
            size_of::<core::R<core::QrFactorQuoteV1, u64>>() + core::QR_QUOTE_STATS_ROLE,
        ),
    );
const FACTOR_ADMIT_LOCAL: usize = 3 * size_of::<RoleRecord>()
    + 3 * size_of::<ReservationEntry>()
    + 3 * size_of::<OwnerEntry>()
    + 3 * size_of::<PinEntry>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<[u64; 3]>()
    + size_of::<[Key; 3]>()
    + size_of::<Result<(u64, u64), RoleFailure>>();
const FACTOR_TRAVERSE_LOCAL: usize = size_of::<core::PackedSeed>()
    + size_of::<PackedMeta>()
    + 2 * size_of::<Coords>()
    + size_of::<[u8; 32]>()
    + max_role(
        core::QR_TRAVERSE_NESTED_ROLE + 10 * size_of::<usize>() + 8 * size_of::<f64>(),
        size_of::<crate::content_digest::StreamSha>()
            + size_of::<[u8; 32]>()
            + 4 * size_of::<usize>()
            + 2 * size_of::<f64>()
            + size_of::<&[f64]>()
            + size_of::<std::iter::Enumerate<std::slice::Chunks<'static, f64>>>()
            + size_of::<&[u8]>()
            + size_of::<[u8; 8]>(),
    )
    + size_of::<QrWideCountsV1>()
    + size_of::<&Affine>()
    + size_of::<&core::QrFactorQuoteV1>()
    + size_of::<&mut Context>()
    + size_of::<&mut &AtomicBool>()
    + 2 * size_of::<&mut Vec<f64>>()
    + size_of::<&mut Vec<u64>>()
    + max_role(
        size_of::<core::R<core::PackedSeed, u64>>(),
        size_of::<core::R<PackedMeta, u64>>(),
    );
const FACTOR_COMMIT_LOCAL: usize = size_of::<NativeDenseQrDescriptorV1>()
    + size_of::<NativeDenseQrFactorReceiptV1>()
    + size_of::<u64>()
    + size_of::<[PendingCommitMember; 3]>()
    + size_of::<[CommitKeyRecord; 3]>()
    + 2 * size_of::<OwnerInner<f64>>()
    + size_of::<OwnerInner<u64>>()
    + size_of::<FReturn>()
    + size_of::<[Key; 3]>()
    + size_of::<QrWideCountsV1>()
    + size_of::<(PackedMeta, &PinnedF64V1)>()
    + size_of::<&mut OwnerInner<f64>>()
    + size_of::<&mut OwnerInner<u64>>()
    + size_of::<&mut OwnerInner<f64>>()
    + size_of::<R<[Key; 3]>>();
// The draft destructors drop materialized numeric holders first, then
// release all still-active reservation roles using the cleanup lock. The
// release pass uses a compact final-key roster; it is not a new allocation.
const fn cleanup_local<const N: usize>() -> usize {
    size_of::<u16>()
        + max_role(
            size_of::<RoleOp>()
                + max_role(
                    max_role(
                        size_of::<NativeBuffer<f64>>(),
                        size_of::<NativeBuffer<u64>>(),
                    ),
                    max_role(
                        size_of::<Arc<OwnerInner<f64>>>(),
                        size_of::<Arc<OwnerInner<u64>>>(),
                    ),
                ),
            max_role(
                size_of::<[Option<(Key, Key)>; N]>()
                    + size_of::<RoleRecord>()
                    + size_of::<ReservationEntry>()
                    + size_of::<RoleSpec>()
                    + size_of::<Option<RoleRecord>>()
                    + size_of::<&OwnerEntry>()
                    + size_of::<&PinEntry>()
                    + size_of::<&LedgerState>()
                    + size_of::<&PhaseReservation<N>>()
                    + size_of::<u64>()
                    + 2 * size_of::<usize>()
                    + 2 * size_of::<u64>()
                    + size_of::<u32>(),
                max_role(
                    size_of::<[Option<(Key, Key)>; N]>()
                        + 5 * size_of::<u64>()
                        + 2 * size_of::<u32>()
                        + size_of::<Option<()>>(),
                    size_of::<std::array::IntoIter<Option<(Key, Key)>, N>>()
                        + size_of::<usize>()
                        + size_of::<Option<(Key, Key)>>(),
                ),
            ),
        )
}
pub const NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1: [usize; 4] = [
    FACTOR_BASE
        + PAY
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + FACTOR_ENTRY_LOCAL
        + ERROR_MAP,
    FACTOR_BASE + PAY + FACTOR_ADMIT_LOCAL + ERROR_MAP,
    FACTOR_BASE + FACTOR_TRAVERSE_LOCAL + ERROR_MAP,
    FACTOR_BASE - size_of::<core::QrFactorQuoteV1>()
        + PAY
        + max_role(FACTOR_COMMIT_LOCAL, cleanup_local::<3>() + ERROR_MAP),
];
// Binding returns its actual SolveInput before pricing starts; neither
// quote nor reservation draft exists during binding. Pricing retains the
// successful bound input but no admission lock or per-owner bind locals.
const SOLVE_ENTRY_BASE: usize = size_of::<&JobBudgetV1>()
    + 2 * size_of::<&PinnedF64V1>()
    + size_of::<&NativeDenseQrFactorV1>()
    + size_of::<&AtomicBool>()
    + size_of::<u64>()
    + size_of::<Report>()
    + size_of::<Context>()
    + size_of::<Error>()
    + ERROR_MAP;
const SOLVE_BIND_LOCAL: usize = PAY
    + 5 * size_of::<OwnerEntry>()
    + 5 * size_of::<PinEntry>()
    + 4 * size_of::<&[f64]>()
    + size_of::<&[u64]>()
    + size_of::<NativeDenseQrDescriptorV1>()
    + size_of::<u128>()
    + size_of::<Option<core::PackedRef>>()
    + size_of::<[(ResourceOwnerIdV1, u64); 5]>()
    + size_of::<std::iter::Enumerate<std::slice::Iter<'static, (ResourceOwnerIdV1, u64)>>>()
    + size_of::<&AtomicBool>()
    + size_of::<Result<&[u64], SourceBindingError>>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<A<usize>>()
    + max_role(size_of::<A<SolveInput>>(), size_of::<A<Affine>>());
const SOLVE_PRICE_LOCAL: usize = size_of::<SolveInput>()
    + size_of::<[u64; 3]>()
    + size_of::<[u64; 2]>()
    + size_of::<bool>()
    + size_of::<core::R<core::QrSolveQuoteV1, u64>>()
    + core::QR_QUOTE_STATS_ROLE;
const SOLVE_ADMIT_LOCAL: usize = 3 * size_of::<RoleRecord>()
    + 3 * size_of::<ReservationEntry>()
    + 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<PinEntry>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<[u64; 3]>()
    + size_of::<[Key; 3]>()
    + size_of::<Result<(u64, u64), RoleFailure>>();
const SOLVE_TRAVERSE_LOCAL: usize = core::QR_TRAVERSE_NESTED_ROLE
    + 2 * size_of::<&mut Vec<f64>>()
    + 2 * size_of::<Coords>()
    + 10 * size_of::<usize>()
    + 5 * size_of::<f64>()
    + size_of::<&mut [f64]>()
    + size_of::<&mut Vec<f64>>()
    + size_of::<&core::PackedRef>()
    + size_of::<&Affine>()
    + size_of::<&core::QrSolveQuoteV1>()
    + size_of::<&mut Context>()
    + size_of::<&mut &AtomicBool>()
    + size_of::<core::R<(), u64>>()
    + size_of::<QrWideCountsV1>();
// Scratch release and each real adoption complete before the final
// pair descriptor/commit roster are constructed. Their local roles are
// alternatives, not one fictitious simultaneous aggregate.
const SOLVE_ADOPT_LOCAL: usize = size_of::<&mut Context>()
    + size_of::<&PhaseReservation<3>>()
    + size_of::<&mut Option<NativeBuffer<f64>>>()
    + size_of::<&mut Option<Arc<OwnerInner<f64>>>>()
    + size_of::<Role>()
    + size_of::<Report>()
    + size_of::<A<()>>()
    + 2 * size_of::<QrPhaseV1>()
    + size_of::<&AtomicBool>()
    + size_of::<std::slice::Chunks<'static, f64>>()
    + size_of::<&[f64]>()
    + size_of::<&f64>()
    + size_of::<u64>()
    + size_of::<Coords>();
const SOLVE_RELEASE_LOCAL: usize = size_of::<&mut PhaseReservation<3>>()
    + size_of::<RoleOp>()
    + size_of::<&mut Option<NativeBuffer<f64>>>()
    + size_of::<Option<u64>>()
    + size_of::<&AtomicBool>()
    + size_of::<Result<(), RoleFailure>>()
    + cleanup_local::<3>();
const SOLVE_COMMIT_LOCAL: usize = size_of::<NativeDenseQrResultDescriptorV1>()
    + size_of::<NativeDenseQrSolveReceiptV1>()
    + size_of::<u64>()
    + size_of::<[PendingCommitMember; 2]>()
    + size_of::<[CommitKeyRecord; 2]>()
    + 2 * size_of::<OwnerInner<f64>>()
    + size_of::<SReturn>()
    + size_of::<[Key; 2]>()
    + size_of::<QrWideCountsV1>()
    + size_of::<(&SolveInput, &PinnedF64V1, u64)>()
    + 2 * size_of::<&mut OwnerInner<f64>>()
    + size_of::<R<[Key; 2]>>();
pub const NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1: [usize; 4] = [
    SOLVE_ENTRY_BASE + max_role(SOLVE_BIND_LOCAL, SOLVE_PRICE_LOCAL),
    SOLVE_BASE + PAY + SOLVE_ADMIT_LOCAL + ERROR_MAP,
    SOLVE_BASE + SOLVE_TRAVERSE_LOCAL + ERROR_MAP,
    SOLVE_BASE - size_of::<core::QrSolveQuoteV1>()
        + PAY
        + max_role(
            SOLVE_COMMIT_LOCAL,
            max_role(
                SOLVE_ADOPT_LOCAL + ERROR_MAP,
                max_role(
                    SOLVE_RELEASE_LOCAL + ERROR_MAP,
                    cleanup_local::<3>() + ERROR_MAP,
                ),
            ),
        ),
];
const FACTOR_REPIN_ROLE: usize = PAY
    + size_of::<&JobBudgetV1>()
    + size_of::<&TrackedNativeDenseQrFactorV1>()
    + size_of::<&AtomicBool>()
    + 2 * size_of::<Report>()
    + size_of::<Cause>()
    + size_of::<NativeDenseQrFactorV1>()
    + size_of::<A<NativeDenseQrFactorV1>>()
    + 2 * size_of::<R<PinnedF64V1>>()
    + size_of::<R<PinnedU64V1>>()
    + 3 * size_of::<OwnerEntry>()
    + 3 * size_of::<PinEntry>()
    + size_of::<NativeDenseQrDescriptorV1>()
    + size_of::<SourceBindingError>()
    + 2 * size_of::<&[f64]>()
    + size_of::<&[u64]>()
    + size_of::<Option<core::PackedRef>>()
    + max_role(
        size_of::<Result<&[f64], SourceBindingError>>(),
        size_of::<Result<&[u64], SourceBindingError>>(),
    );
const RESULT_REPIN_ROLE: usize = PAY
    + size_of::<&JobBudgetV1>()
    + size_of::<&TrackedNativeDenseQrResultV1>()
    + size_of::<&AtomicBool>()
    + 2 * size_of::<Report>()
    + size_of::<Cause>()
    + size_of::<NativeDenseQrResultV1>()
    + size_of::<A<NativeDenseQrResultV1>>()
    + 2 * size_of::<R<PinnedF64V1>>()
    + 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<PinEntry>()
    + size_of::<NativeDenseQrResultDescriptorV1>()
    + size_of::<SourceBindingError>()
    + 2 * size_of::<&[f64]>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + 2 * size_of::<A<usize>>();
pub const NATIVE_DENSE_QR_REPIN_ROLE_V1: usize = max_role(FACTOR_REPIN_ROLE, RESULT_REPIN_ROLE);
// During the shared lower call the only ranked-specific caller state
// retained is the actual policy or the borrowed sealed factor. The fully
// constructed ranked receipt/diagnostic belongs to the later projection
// phase; it cannot coexist with live lower reservation drafts.
const RANKED_FACTOR_RETAIN: usize = size_of::<RankedPolicy>() + size_of::<&mut RankedPolicy>();
// The outer wrapper retains n across the shared price call; the later
// checked adjustment holds n, bytes, price, blocks and the actual sum array.
// These are alternative phases, not two simultaneously live quote traversals.
const RANKED_FACTOR_PRICE_LOCAL: usize = max_role(
    3 * size_of::<u64>() + size_of::<&Context>(),
    4 * size_of::<u64>() + size_of::<[u64; 5]>() + size_of::<&Context>(),
);

const RANKED_FACTOR_TRAVERSE_LOCAL: usize = size_of::<&mut RankedPolicy>()
    + size_of::<&mut QrRankProgressV2>()
    + max_role(
        size_of::<QrRankDecisionV2>() + size_of::<u64>(),
        max_role(
            size_of::<[u64; 5]>() + size_of::<QrRankDecisionV2>() + size_of::<u64>(),
            3 * size_of::<usize>() + size_of::<u64>(),
        ),
    );
const RANKED_FACTOR_COMMIT_LOCAL: usize = size_of::<&mut RankedPolicy>()
    + size_of::<&QrRankProgressV2>()
    + size_of::<Option<&QrRankDecisionV2>>()
    + size_of::<Option<core::PackedRef>>()
    + 2 * size_of::<&mut Vec<f64>>()
    + size_of::<&mut Vec<u64>>()
    + size_of::<u64>()
    + size_of::<bool>();
const RANKED_FACTOR_PROJECT_LOCAL: usize = size_of::<RankedPolicy>()
    + max_role(
        size_of::<FReturn>()
            + size_of::<NativeDenseQrFactorV1>()
            + size_of::<NativeDenseQrFactorReceiptV1>()
            + size_of::<RankStamp>()
            + 2 * size_of::<QrRankDecisionV2>()
            + size_of::<&NativeDenseQrDescriptorV1>()
            + size_of::<
                Result<
                    (
                        NativeDenseQrRankedFactorV2,
                        NativeDenseQrRankedFactorReceiptV2,
                    ),
                    NativeDenseQrRankedErrorV2,
                >,
            >(),
        size_of::<FReturn>() + size_of::<Error>() + size_of::<NativeDenseQrRankedErrorV2>(),
    );
const RANKED_SOLVE_RETAIN: usize =
    size_of::<&NativeDenseQrRankedFactorV2>() + size_of::<Option<&QrRankDecisionV2>>();
// shape is retained for the post-price n,p extraction; then the actual
// n,p,residual,poll locals and 3-word checked sum are the alternative phase.
const RANKED_SOLVE_PRICE_LOCAL: usize = max_role(
    size_of::<[u64; 3]>() + size_of::<&Context>(),
    4 * size_of::<u64>() + size_of::<[u64; 3]>() + size_of::<&Context>(),
);

const RANKED_SOLVE_TRAVERSE_LOCAL: usize = size_of::<Option<u64>>() + size_of::<usize>();
const RANKED_SOLVE_COMMIT_LOCAL: usize = size_of::<Option<u64>>() + size_of::<Option<u64>>();
const RANKED_SOLVE_PROJECT_LOCAL: usize = size_of::<&NativeDenseQrRankedFactorV2>()
    + max_role(
        size_of::<SReturn>()
            + size_of::<NativeDenseQrResultV1>()
            + size_of::<NativeDenseQrSolveReceiptV1>()
            + size_of::<
                Result<
                    (NativeDenseQrResultV1, NativeDenseQrRankedSolveReceiptV2),
                    NativeDenseQrRankedErrorV2,
                >,
            >(),
        size_of::<SReturn>() + size_of::<Error>() + size_of::<NativeDenseQrRankedErrorV2>(),
    );
const RANKED_REPIN_RETAIN: usize =
    size_of::<&TrackedNativeDenseQrRankedFactorV2>() + size_of::<Option<&QrRankDecisionV2>>();
const RANKED_REPIN_PROJECT_LOCAL: usize = size_of::<&TrackedNativeDenseQrRankedFactorV2>()
    + max_role(
        size_of::<A<NativeDenseQrFactorV1>>()
            + size_of::<NativeDenseQrFactorV1>()
            + size_of::<Result<NativeDenseQrRankedFactorV2, NativeDenseQrRankedErrorV2>>(),
        size_of::<A<NativeDenseQrFactorV1>>()
            + size_of::<Error>()
            + size_of::<NativeDenseQrRankedErrorV2>(),
    );
pub const NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2: [usize; 5] = [
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[0] + RANKED_FACTOR_RETAIN + RANKED_FACTOR_PRICE_LOCAL,
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[1] + RANKED_FACTOR_RETAIN,
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[2]
        + RANKED_FACTOR_RETAIN
        + RANKED_FACTOR_TRAVERSE_LOCAL,
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[3] + RANKED_FACTOR_RETAIN + RANKED_FACTOR_COMMIT_LOCAL,
    RANKED_FACTOR_PROJECT_LOCAL,
];
pub const NATIVE_DENSE_QR_RANKED_SOLVE_METADATA_ROLES_V2: [usize; 5] = [
    NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[0] + RANKED_SOLVE_RETAIN + RANKED_SOLVE_PRICE_LOCAL,
    NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[1] + RANKED_SOLVE_RETAIN,
    NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[2] + RANKED_SOLVE_RETAIN + RANKED_SOLVE_TRAVERSE_LOCAL,
    NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[3] + RANKED_SOLVE_RETAIN + RANKED_SOLVE_COMMIT_LOCAL,
    RANKED_SOLVE_PROJECT_LOCAL,
];
pub const NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2: usize = max_role(
    FACTOR_REPIN_ROLE + RANKED_REPIN_RETAIN,
    RANKED_REPIN_PROJECT_LOCAL,
);
const _: () = {
    let mut i = 0;
    while i < 4 {
        assert!(NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        assert!(NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
    assert!(NATIVE_DENSE_QR_REPIN_ROLE_V1 <= SHELL_BYTES as usize);
    let mut i = 0;
    while i < 5 {
        assert!(NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2[i] <= SHELL_BYTES as usize);
        assert!(NATIVE_DENSE_QR_RANKED_SOLVE_METADATA_ROLES_V2[i] <= SHELL_BYTES as usize);
        i += 1;
    }
    assert!(NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2 <= SHELL_BYTES as usize);
};

#[cfg(test)]
#[path = "n7d1_dense_qr_exact_lower_roles_r.rs"]
mod n7d1_dense_qr_exact_lower_roles_r;

#[cfg(test)]
#[path = "n7d2_rank_stamp_and_roles_r.rs"]
mod n7d2_rank_stamp_and_roles_r;

#[cfg(test)]
#[path = "n7d4a_rect_rank_stamp_r.rs"]
mod n7d4a_rect_rank_stamp_r;
