//! Genuine same-job dense Cholesky uses the shared A04 Cholesky arithmetic on ledger-owned buffers.
#![allow(clippy::result_large_err)]
use super::*;
use crate::matrix::chol_v1 as core;
use crate::matrix::factor_native::NativeAffine as Affine;
use core::{CholPhaseV1, CholStageV1, CholWideCountsV1, CholWideErrorV1, Coords, PackedMeta};
type Context = core::Context<u64>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDenseCholRoleV1 {
    Packed,
    Output,
}
impl NativeDenseCholRoleV1 {
    fn index(self) -> usize {
        match self {
            Self::Packed | Self::Output => 0,
        }
    }
    fn op(self) -> RoleOp {
        RoleOp::dense_chol(self, self.index())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDenseCholSourceCodeV1 {
    ForeignContext,
    WrongJob,
    WrongSource,
    Shape,
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // Fixed, preadmitted wide failure snapshot; cancellation must not allocate an untracked box.
pub enum NativeDenseCholCauseV1 {
    Source {
        code: NativeDenseCholSourceCodeV1,
        need: Option<u128>,
        cap: Option<u128>,
    },
    Ledger {
        role: Option<NativeDenseCholRoleV1>,
        phase: Option<GroupPhaseV1>,
        error: ResourceLedgerErrorV1,
    },
    Lower(CholWideErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseCholErrorV1 {
    pub cause: NativeDenseCholCauseV1,
    pub reserved_work: u64,
    pub requested_bytes: [u64; 1],
    pub actual_capacity_bytes: [Option<u64>; 1],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseCholDescriptorV1 {
    pub n: u64,
    pub source_owner_id: ResourceOwnerIdV1,
    pub source_capacity_bytes: u64,
    pub source_digest: [u8; 32],
    pub factor_digest: [u8; 32],
    pub scale_bits: u64,
    pub threshold_bits: u64,
    pub factor_owner_ids: [ResourceOwnerIdV1; 1],
    pub factor_capacity_bytes: [u64; 1],
}
pub struct NativeDenseCholFactorV1<'j> {
    packed: PinnedF64V1<'j>,
    meta: PackedMeta,
    desc: NativeDenseCholDescriptorV1,
}
impl NativeDenseCholFactorV1<'_> {
    pub fn descriptor(&self) -> NativeDenseCholDescriptorV1 {
        self.desc
    }
    pub fn words(&self) -> &[f64] {
        self.packed.as_slice()
    }
    pub fn share(&self) -> TrackedNativeDenseCholFactorV1 {
        TrackedNativeDenseCholFactorV1 {
            job: self.packed.job.key,
            packed: self.packed.share(),
            meta: self.meta,
            desc: self.desc,
        }
    }
}
#[derive(Clone)]
pub struct TrackedNativeDenseCholFactorV1 {
    job: Key,
    packed: TrackedF64V1,
    meta: PackedMeta,
    desc: NativeDenseCholDescriptorV1,
}
impl std::fmt::Debug for TrackedNativeDenseCholFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedNativeDenseCholFactorV1")
            .field("descriptor", &self.desc)
            .finish()
    }
}
impl PartialEq for TrackedNativeDenseCholFactorV1 {
    fn eq(&self, o: &Self) -> bool {
        self.same_owner(o)
    }
}
impl Eq for TrackedNativeDenseCholFactorV1 {}
impl TrackedNativeDenseCholFactorV1 {
    pub fn descriptor(&self) -> NativeDenseCholDescriptorV1 {
        self.desc
    }
    pub fn same_owner(&self, o: &Self) -> bool {
        self.job == o.job && self.desc == o.desc && self.packed.same_owner(&o.packed)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseCholFactorReceiptV1 {
    pub descriptor: NativeDenseCholDescriptorV1,
    pub reserved_work: u64,
    pub counts: CholWideCountsV1,
    pub requested_bytes: [u64; 1],
    pub actual_capacity_bytes: [u64; 1],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseCholSolveReceiptV1 {
    pub factor: NativeDenseCholDescriptorV1,
    pub rhs_shape: [u64; 2],
    pub rhs_owner_id: ResourceOwnerIdV1,
    pub rhs_capacity_bytes: u64,
    pub output_owner_id: ResourceOwnerIdV1,
    pub output_capacity_bytes: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub distinct_input_bytes: u128,
    pub reserved_work: u64,
    pub counts: CholWideCountsV1,
    pub requested_bytes: [u64; 1],
    pub actual_capacity_bytes: [u64; 1],
}
use NativeDenseCholCauseV1 as Cause;
use NativeDenseCholErrorV1 as Error;
use NativeDenseCholRoleV1 as Role;
use NativeDenseCholSourceCodeV1 as Code;
type A<T> = Result<T, Error>;
#[derive(Clone, Copy, Default)]
struct Report {
    paid: u64,
    requested: [u64; 1],
    actual: [Option<u64>; 1],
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
    fn lower(self, e: CholWideErrorV1) -> Error {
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
fn factor_consistent(f: &NativeDenseCholFactorV1<'_>, words: &[f64]) -> bool {
    let d = f.desc;
    std::ptr::eq(words, f.words())
        && d.factor_owner_ids == [f.packed.owner_id()]
        && d.factor_capacity_bytes == [f.packed.capacity_bytes()]
        && !d.factor_owner_ids.contains(&d.source_owner_id)
        && d.n == f.meta.n() as u64
        && d.scale_bits == f.meta.scale().to_bits()
        && d.threshold_bits == f.meta.threshold().to_bits()
        && d.source_digest == f.meta.source_digest()
        && d.factor_digest == f.meta.factor_digest()
        && f.meta.borrow(words).is_some()
}
impl JobBudgetV1 {
    pub fn pin_native_dense_chol_factor<'j>(
        &'j self,
        value: &TrackedNativeDenseCholFactorV1,
        cancel: &AtomicBool,
    ) -> A<NativeDenseCholFactorV1<'j>> {
        let r = Report::default();
        {
            let g = self.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
            g.job(self.key).map_err(|e| r.ledger(e))?;
            if !Arc::ptr_eq(&self.ctx, &value.packed.inner.ctx) {
                return Err(r.source(Code::ForeignContext));
            }
            if self.key != value.job {
                return Err(r.source(Code::WrongJob));
            }
        }
        let f = NativeDenseCholFactorV1 {
            packed: self
                .pin_f64(&value.packed, cancel)
                .map_err(|e| r.ledger(e))?,
            meta: value.meta,
            desc: value.desc,
        };
        {
            let mut g = self.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
            let w = self
                .bind_source(&mut g, f.packed.job, f.packed.key, &f.packed.owner.inner)
                .map_err(|e| r.binding(e))?;
            if !factor_consistent(&f, w) {
                g.health = H::InvariantUnavailable;
                return Err(r.source(Code::Invariant));
            }
        }
        check_cancel(cancel).map_err(|e| r.ledger(e))?;
        Ok(f)
    }
}
const FACTOR_TABLE: [RoleSpec; 1] = [RoleSpec::new(NativePrimitive::F64, true)];
const SOLVE_TABLE: [RoleSpec; 1] = [RoleSpec::new(NativePrimitive::F64, true)];
struct FactorDraft<'j> {
    res: PhaseReservation<'j, 1>,
    packed: Option<NativeBuffer<f64>>,
    pp: Option<Arc<OwnerInner<f64>>>,
}
impl<'j> FactorDraft<'j> {
    fn new(j: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(j, &FACTOR_TABLE),
            packed: None,
            pp: None,
        }
    }
}
impl Drop for FactorDraft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        drop_shared(Role::Packed.op(), &mut self.packed, &mut self.pp);
        let _ = self.res.release_roles(self.res.active);
    }
}
struct SolveDraft<'j> {
    res: PhaseReservation<'j, 1>,
    out: Option<NativeBuffer<f64>>,
    pending: Option<Arc<OwnerInner<f64>>>,
}
impl<'j> SolveDraft<'j> {
    fn new(j: &'j JobBudgetV1) -> Self {
        Self {
            res: PhaseReservation::new(j, &SOLVE_TABLE),
            out: None,
            pending: None,
        }
    }
}
impl Drop for SolveDraft<'_> {
    fn drop(&mut self) {
        if self.res.active != 0 {
            drop_shared(Role::Output.op(), &mut self.out, &mut self.pending);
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
fn factor_commit<'j>(
    j: &'j JobBudgetV1,
    mut d: FactorDraft<'j>,
    mut c: Context,
    source: (PackedMeta, &PinnedF64V1<'_>),
    expected_poll: u64,
    r: Report,
    cancel: &AtomicBool,
) -> A<(NativeDenseCholFactorV1<'j>, NativeDenseCholFactorReceiptV1)> {
    let (meta, a) = source;
    prepare_shared(
        &d.res,
        Role::Packed.op(),
        &mut d.packed,
        &mut d.pp,
        r.actual[0],
        cancel,
    )
    .map_err(|e| r.role(Role::Packed, e))?;
    c.poll(CholPhaseV1::Commit, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))?;
    let counts = c.counts;
    if counts.polls != expected_poll
        || counts.pivots_completed != meta.n() as u64
        || counts.factor_cells_completed != r.requested[0] / 8
        || counts.packed_capacity_bytes != r.actual[0].unwrap_or(0)
    {
        return Err(r.lower(c.error(
            "R_A04_CHOL_FACTOR_IDENTITY",
            CholPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        )));
    }
    let pp = Arc::get_mut(d.pp.as_mut().expect("prepared packed")).expect("unique packed");
    let desc = NativeDenseCholDescriptorV1 {
        n: meta.n() as u64,
        source_owner_id: a.owner_id(),
        source_capacity_bytes: a.capacity_bytes(),
        source_digest: meta.source_digest(),
        factor_digest: meta.factor_digest(),
        scale_bits: meta.scale().to_bits(),
        threshold_bits: meta.threshold().to_bits(),
        factor_owner_ids: [pp.id],
        factor_capacity_bytes: [pp.capacity],
    };
    #[cfg(test)]
    checkpoint(TestPoint::NativeDenseCholBeforeCommit {
        stage: CholStageV1::Factor,
        counts: c.counts,
        reserved_work: r.paid,
        actual_capacity_bytes: r.actual,
    });
    let [kp] = d
        .res
        .commit_set([PendingCommitMember::from_unique(0, pp)], cancel)
        .map_err(|e| {
            r.fail(Cause::Ledger {
                role: None,
                phase: Some(GroupPhaseV1::Commit),
                error: e,
            })
        })?;
    Ok((
        NativeDenseCholFactorV1 {
            packed: PinnedF64V1 {
                job: j,
                key: kp,
                owner: TrackedF64V1 {
                    inner: d.pp.take().expect("actual packed"),
                },
            },
            meta,
            desc,
        },
        NativeDenseCholFactorReceiptV1 {
            descriptor: desc,
            reserved_work: r.paid,
            counts,
            requested_bytes: r.requested,
            actual_capacity_bytes: desc.factor_capacity_bytes,
        },
    ))
}
impl JobBudgetV1 {
    pub fn factor_native_dense_chol_v1<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        n: u64,
        cancel: &AtomicBool,
    ) -> A<(NativeDenseCholFactorV1<'j>, NativeDenseCholFactorReceiptV1)> {
        let mut r = Report::default();
        let mut c = Context::new(CholStageV1::Factor);
        let mut poll = |_, _| cancel.load(Ordering::Acquire);
        c.poll(CholPhaseV1::Entry, Coords::default(), &mut poll)
            .map_err(|e| r.lower(e))?;
        let words = bind_dense(self, a, cancel, r)?;
        let rows = shape(r, n, n, words.len() as u64)?;
        let aview = affine(words, rows, n, r)?;
        let q = core::factor_price(&c, n, words.len() as u64).map_err(|e| r.lower(e))?;
        r.requested = [q.packed_bytes];
        let mut d = FactorDraft::new(self);
        d.res
            .admit_stage::<1, 1>([0], [q.packed_bytes / 8], u128::from(q.work), cancel)
            .map_err(|e| r.stage(e, &[Role::Packed]))?;
        self.debit_work(u128::from(q.work), cancel)
            .map_err(|e| r.ledger(e))?;
        r.paid = q.work;
        c.poll(CholPhaseV1::Admitted, Coords::default(), &mut poll)
            .map_err(|e| r.lower(e))?;
        let seed = core::factor_scan(&aview, &mut c, &mut poll).map_err(|e| r.lower(e))?;
        r.actual[0] = Some(
            allocate_shared(&d.res, Role::Packed.op(), &mut d.packed, cancel)
                .map_err(|e| r.role(Role::Packed, e))?
                .1,
        );
        c.counts.packed_capacity_bytes = r.actual[0].expect("actual packed capacity");
        let meta = core::factor_into(
            &aview,
            &q,
            &mut c,
            &mut poll,
            seed,
            d.packed.as_mut().expect("admitted packed").get_mut(),
        )
        .map_err(|e| r.lower(e))?;
        factor_commit(self, d, c, (meta, a), q.poll, r, cancel)
    }
}
struct SolveInput<'a> {
    rhs: Affine<'a>,
    factor: core::PackedRef<'a>,
    desc: NativeDenseCholDescriptorV1,
    shared: bool,
    distinct: u128,
}
fn solve_bind<'a>(
    j: &'a JobBudgetV1,
    a: &'a PinnedF64V1<'_>,
    f: &'a NativeDenseCholFactorV1<'_>,
    b: &'a PinnedF64V1<'_>,
    p: u64,
    cancel: &AtomicBool,
    r: Report,
) -> A<SolveInput<'a>> {
    let mut g = j.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
    let av = j
        .bind_source(&mut g, a.job, a.key, &a.owner.inner)
        .map_err(|e| r.binding(e))?;
    let w = j
        .bind_source(&mut g, f.packed.job, f.packed.key, &f.packed.owner.inner)
        .map_err(|e| r.binding(e))?;
    let bv = j
        .bind_source(&mut g, b.job, b.key, &b.owner.inner)
        .map_err(|e| r.binding(e))?;
    let desc = f.desc;
    if desc.source_owner_id != a.owner_id() || desc.source_capacity_bytes != a.capacity_bytes() {
        return Err(r.source(Code::WrongSource));
    }
    if !factor_consistent(f, w)
        || !std::ptr::eq(av, a.as_slice())
        || !std::ptr::eq(bv, b.as_slice())
    {
        g.health = H::InvariantUnavailable;
        return Err(r.source(Code::Invariant));
    }
    shape(r, desc.n, desc.n, av.len() as u64)?;
    let rows = shape(r, desc.n, p, bv.len() as u64)?;
    let rhs = affine(bv, rows, p, r)?;
    let packed = f.meta.borrow(w).ok_or_else(|| r.source(Code::Invariant))?;
    let shared = a.owner.same_owner(&b.owner);
    let ids = [
        (a.owner_id(), a.capacity_bytes()),
        (f.packed.owner_id(), f.packed.capacity_bytes()),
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
#[inline(never)]
fn solve_commit<'j>(
    j: &'j JobBudgetV1,
    mut d: SolveDraft<'j>,
    mut c: Context,
    operands: (&SolveInput<'_>, &PinnedF64V1<'_>, u64),
    expected_poll: u64,
    r: Report,
    cancel: &AtomicBool,
) -> A<(PinnedF64V1<'j>, NativeDenseCholSolveReceiptV1)> {
    let (i, b, p) = operands;
    c.poll(CholPhaseV1::BeforeAdoptX, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))?;
    for chunk in d.out.as_mut().expect("actual output").get_mut().chunks(256) {
        #[cfg(test)]
        checkpoint(TestPoint::NativeDenseCholBeforeAdoptChunk {
            offset: c.counts.output_adopt_scan_words,
            elements: chunk.len() as u64,
            counts: c.counts,
        });
        if cancel.load(Ordering::Acquire) {
            let completed = c.counts.output_adopt_scan_words;
            return Err(r.lower(c.error(
                "R_CANCELLED",
                CholPhaseV1::BeforeAdoptX,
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
                    "R_A04_CHOL_RESULT_ADOPT",
                    CholPhaseV1::BeforeAdoptX,
                    Coords::default(),
                    Some("adopt"),
                    Some(v.to_bits()),
                )));
            }
            c.counts.output_adopt_scan_words += 1;
        }
    }
    prepare_shared(
        &d.res,
        Role::Output.op(),
        &mut d.out,
        &mut d.pending,
        r.actual[0],
        cancel,
    )
    .map_err(|e| r.role(Role::Output, e))?;
    c.counts.output_adoptions += 1;
    c.poll(CholPhaseV1::AfterAdoptX, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))?;
    c.poll(CholPhaseV1::Commit, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| r.lower(e))?;
    let counts = c.counts;
    if counts.polls != expected_poll
        || counts.output_adopt_scan_words != r.requested[0] / 8
        || counts.output_adoptions != 1
        || counts.staged_columns != p
        || counts.x_capacity_bytes != r.actual[0].unwrap_or(0)
    {
        return Err(r.lower(c.error(
            "R_A04_CHOL_RESULT_ADOPT",
            CholPhaseV1::Commit,
            Coords::default(),
            None,
            None,
        )));
    }
    let out = Arc::get_mut(d.pending.as_mut().expect("prepared output")).expect("unique output");
    let receipt = NativeDenseCholSolveReceiptV1 {
        factor: i.desc,
        rhs_shape: [i.desc.n, p],
        rhs_owner_id: b.owner_id(),
        rhs_capacity_bytes: b.capacity_bytes(),
        output_owner_id: out.id,
        output_capacity_bytes: out.capacity,
        rhs_owner_shared_with_retained_a: i.shared,
        distinct_input_bytes: i.distinct,
        reserved_work: r.paid,
        counts,
        requested_bytes: [r.requested[0]],
        actual_capacity_bytes: [out.capacity],
    };
    #[cfg(test)]
    checkpoint(TestPoint::NativeDenseCholBeforeCommit {
        stage: CholStageV1::Solve,
        counts: c.counts,
        reserved_work: r.paid,
        actual_capacity_bytes: r.actual,
    });
    let [key] = d
        .res
        .commit_set([PendingCommitMember::from_unique(0, out)], cancel)
        .map_err(|e| {
            r.fail(Cause::Ledger {
                role: None,
                phase: Some(GroupPhaseV1::Commit),
                error: e,
            })
        })?;
    Ok((
        PinnedF64V1 {
            job: j,
            key,
            owner: TrackedF64V1 {
                inner: d.pending.take().expect("actual output"),
            },
        },
        receipt,
    ))
}
impl JobBudgetV1 {
    pub fn solve_native_dense_chol_v1<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseCholFactorV1<'_>,
        b: &PinnedF64V1<'_>,
        p: u64,
        cancel: &AtomicBool,
    ) -> A<(PinnedF64V1<'j>, NativeDenseCholSolveReceiptV1)> {
        let mut r = Report::default();
        let mut c = Context::new(CholStageV1::Solve);
        let mut poll = |_, _| cancel.load(Ordering::Acquire);
        c.poll(CholPhaseV1::Entry, Coords::default(), &mut poll)
            .map_err(|e| r.lower(e))?;
        let i = solve_bind(self, a, f, b, p, cancel, r)?;
        let q = core::solve_price(&c, i.desc.n, p, a.len(), b.len(), i.shared)
            .map_err(|e| r.lower(e))?;
        r.requested[0] = q.output_bytes;
        let mut d = SolveDraft::new(self);
        d.res
            .admit_stage::<1, 1>([0], [q.output_bytes / 8], u128::from(q.work), cancel)
            .map_err(|e| r.stage(e, &[Role::Output]))?;
        self.debit_work(u128::from(q.work), cancel)
            .map_err(|e| r.ledger(e))?;
        r.paid = q.work;
        c.poll(CholPhaseV1::Admitted, Coords::default(), &mut poll)
            .map_err(|e| r.lower(e))?;
        core::solve_scan(&i.rhs, &mut c, &mut poll).map_err(|e| r.lower(e))?;
        r.actual[0] = Some(
            allocate_shared(&d.res, Role::Output.op(), &mut d.out, cancel)
                .map_err(|e| r.role(Role::Output, e))?
                .1,
        );
        c.counts.x_capacity_bytes = r.actual[0].expect("actual output capacity");
        core::solve_into(
            &i.factor,
            &i.rhs,
            &q,
            &mut c,
            &mut poll,
            d.out.as_mut().expect("admitted output").get_mut(),
        )
        .map_err(|e| r.lower(e))?;
        solve_commit(self, d, c, (&i, b, p), q.poll, r, cancel)
    }
}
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
        size_of::<CholWideErrorV1>(),
        max_role(
            size_of::<StageFailure>(),
            max_role(size_of::<RoleFailure>(), size_of::<SourceBindingError>()),
        ),
    );
const FACTOR_BASE: usize = size_of::<&JobBudgetV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&AtomicBool>()
    + size_of::<u64>()
    + size_of::<Report>()
    + size_of::<Context>()
    + size_of::<Affine>()
    + size_of::<core::CholFactorQuoteV1>()
    + size_of::<FactorDraft>()
    + size_of::<Error>()
    + ERROR_MAP;
const SOLVE_BASE: usize = size_of::<&JobBudgetV1>()
    + 2 * size_of::<&PinnedF64V1>()
    + size_of::<&NativeDenseCholFactorV1>()
    + size_of::<&AtomicBool>()
    + size_of::<u64>()
    + size_of::<Report>()
    + size_of::<Context>()
    + size_of::<SolveInput>()
    + size_of::<core::CholSolveQuoteV1>()
    + size_of::<SolveDraft>()
    + size_of::<Error>()
    + ERROR_MAP;
type FReturn<'j> = A<(NativeDenseCholFactorV1<'j>, NativeDenseCholFactorReceiptV1)>;
type SReturn<'j> = A<(PinnedF64V1<'j>, NativeDenseCholSolveReceiptV1)>;
const FACTOR_ENTRY_LOCAL: usize = size_of::<&[f64]>()
    + size_of::<usize>()
    + size_of::<&AtomicBool>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<A<usize>>()
    + max_role(
        size_of::<A<&[f64]>>(),
        max_role(
            size_of::<A<Affine>>(),
            size_of::<core::R<core::CholFactorQuoteV1, u64>>() + core::CHOL_QUOTE_STATS_ROLE,
        ),
    );
const FACTOR_ADMIT_LOCAL: usize = size_of::<RoleRecord>()
    + size_of::<ReservationEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<[u64; 1]>()
    + size_of::<[Key; 1]>()
    + size_of::<Result<(u64, u64), RoleFailure>>();
const FACTOR_TRAVERSE_LOCAL: usize = size_of::<core::PackedSeed>()
    + size_of::<PackedMeta>()
    + 2 * size_of::<Coords>()
    + size_of::<[u8; 32]>()
    + max_role(
        10 * size_of::<usize>() + 8 * size_of::<f64>() + size_of::<core::R<f64, u64>>(),
        size_of::<crate::content_digest::StreamSha>()
            + size_of::<[u8; 32]>()
            + 4 * size_of::<usize>()
            + 2 * size_of::<f64>()
            + size_of::<&[f64]>()
            + size_of::<std::iter::Enumerate<std::slice::Chunks<'static, f64>>>()
            + size_of::<&[u8]>()
            + size_of::<[u8; 8]>(),
    )
    + size_of::<CholWideCountsV1>()
    + size_of::<&Affine>()
    + size_of::<&core::CholFactorQuoteV1>()
    + size_of::<&mut Context>()
    + size_of::<&mut &AtomicBool>()
    + size_of::<&mut Vec<f64>>()
    + max_role(
        size_of::<core::R<core::PackedSeed, u64>>(),
        size_of::<core::R<PackedMeta, u64>>(),
    );
const FACTOR_COMMIT_LOCAL: usize = size_of::<NativeDenseCholDescriptorV1>()
    + size_of::<NativeDenseCholFactorReceiptV1>()
    + size_of::<u64>()
    + size_of::<[PendingCommitMember; 1]>()
    + size_of::<[CommitKeyRecord; 1]>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<FReturn>()
    + size_of::<[Key; 1]>()
    + size_of::<CholWideCountsV1>()
    + size_of::<(PackedMeta, &PinnedF64V1)>()
    + size_of::<&mut OwnerInner<f64>>()
    + size_of::<R<[Key; 1]>>();
// The draft destructors drop materialized numeric holders first, then
// release all still-active reservation roles using the cleanup lock. The
// release pass uses a compact final-key roster; it is not a new allocation.
const fn cleanup_local<const N: usize>() -> usize {
    size_of::<u16>()
        + max_role(
            size_of::<RoleOp>()
                + max_role(
                    size_of::<NativeBuffer<f64>>(),
                    size_of::<Arc<OwnerInner<f64>>>(),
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
pub const NATIVE_DENSE_CHOL_FACTOR_METADATA_ROLES_V1: [usize; 4] = [
    FACTOR_BASE + PAY + size_of::<OwnerEntry>() + size_of::<PinEntry>() + FACTOR_ENTRY_LOCAL,
    FACTOR_BASE + PAY + FACTOR_ADMIT_LOCAL,
    FACTOR_BASE + FACTOR_TRAVERSE_LOCAL,
    FACTOR_BASE + PAY + max_role(FACTOR_COMMIT_LOCAL, cleanup_local::<1>()),
];
const SOLVE_ENTRY_LOCAL: usize = 3 * size_of::<&[f64]>()
    + size_of::<Option<core::PackedRef>>()
    + size_of::<[(ResourceOwnerIdV1, u64); 3]>()
    + size_of::<&AtomicBool>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<A<usize>>()
    + max_role(
        size_of::<A<SolveInput>>(),
        max_role(
            size_of::<A<Affine>>(),
            size_of::<core::R<core::CholSolveQuoteV1, u64>>() + core::CHOL_QUOTE_STATS_ROLE,
        ),
    );
const SOLVE_ADMIT_LOCAL: usize = size_of::<RoleRecord>()
    + size_of::<ReservationEntry>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<[u64; 1]>()
    + size_of::<[Key; 1]>()
    + size_of::<Result<(u64, u64), RoleFailure>>();
const SOLVE_TRAVERSE_LOCAL: usize = 2 * size_of::<Coords>()
    + 10 * size_of::<usize>()
    + 5 * size_of::<f64>()
    + size_of::<&mut [f64]>()
    + size_of::<core::R<f64, u64>>()
    + size_of::<&mut Vec<f64>>()
    + size_of::<&core::PackedRef>()
    + size_of::<&Affine>()
    + size_of::<&core::CholSolveQuoteV1>()
    + size_of::<&mut Context>()
    + size_of::<&mut &AtomicBool>()
    + size_of::<core::R<(), u64>>()
    + size_of::<CholWideCountsV1>();
const SOLVE_COMMIT_LOCAL: usize = size_of::<NativeDenseCholSolveReceiptV1>()
    + size_of::<u64>()
    + size_of::<PendingCommitMember>()
    + size_of::<CommitKeyRecord>()
    + size_of::<OwnerInner<f64>>()
    + size_of::<SReturn>()
    + size_of::<[Key; 1]>()
    + size_of::<CholWideCountsV1>()
    + size_of::<std::slice::Chunks<'static, f64>>()
    + size_of::<&[f64]>()
    + size_of::<&f64>()
    + size_of::<u64>()
    + size_of::<(&SolveInput, &PinnedF64V1, u64)>()
    + size_of::<&mut OwnerInner<f64>>()
    + size_of::<R<[Key; 1]>>();
pub const NATIVE_DENSE_CHOL_SOLVE_METADATA_ROLES_V1: [usize; 4] = [
    SOLVE_BASE + PAY + 3 * size_of::<OwnerEntry>() + 3 * size_of::<PinEntry>() + SOLVE_ENTRY_LOCAL,
    SOLVE_BASE + PAY + SOLVE_ADMIT_LOCAL,
    SOLVE_BASE + SOLVE_TRAVERSE_LOCAL,
    SOLVE_BASE + PAY + max_role(SOLVE_COMMIT_LOCAL, cleanup_local::<1>()),
];
pub const NATIVE_DENSE_CHOL_REPIN_ROLE_V1: usize = PAY
    + size_of::<&JobBudgetV1>()
    + size_of::<&TrackedNativeDenseCholFactorV1>()
    + size_of::<&AtomicBool>()
    + 2 * size_of::<Report>()
    + size_of::<Cause>()
    + size_of::<NativeDenseCholFactorV1>()
    + size_of::<A<NativeDenseCholFactorV1>>()
    + size_of::<R<PinnedF64V1>>()
    + size_of::<OwnerEntry>()
    + size_of::<PinEntry>()
    + size_of::<NativeDenseCholDescriptorV1>()
    + size_of::<SourceBindingError>()
    + size_of::<&[f64]>()
    + size_of::<Option<core::PackedRef>>()
    + size_of::<Result<&[f64], SourceBindingError>>();
const _: () = {
    let mut i = 0;
    while i < 4 {
        assert!(NATIVE_DENSE_CHOL_FACTOR_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        assert!(NATIVE_DENSE_CHOL_SOLVE_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
    assert!(NATIVE_DENSE_CHOL_REPIN_ROLE_V1 <= SHELL_BYTES as usize);
};

#[cfg(test)]
#[path = "n7c1_dense_chol_exact_lower_roles_r.rs"]
mod n7c1_dense_chol_exact_lower_roles_r;
