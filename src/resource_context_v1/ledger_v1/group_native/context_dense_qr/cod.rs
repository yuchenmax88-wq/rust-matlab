//! Reusable complete orthogonal decomposition of the genuine accepted rank model.
#![allow(clippy::result_large_err)]
use self::core::{CodSolveCountsV1, CodViewCountsV1};
use super::*;
use std::cell::Cell;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrCodDescriptorV1 {
    pub primary: NativeDenseQrRankedDescriptorV2,
    pub secondary: Option<NativeDenseQrDescriptorV1>,
}
#[derive(Clone)]
struct CodStamp {
    ctx: Arc<ContextInner>,
    job: Key,
    // Independent immutable authority: the projected primary and actual
    // secondary handles must match this exact genuine committed descriptor.
    descriptor: NativeDenseQrCodDescriptorV1,
}
impl CodStamp {
    fn new(j: &JobBudgetV1, descriptor: NativeDenseQrCodDescriptorV1) -> Self {
        Self {
            ctx: Arc::clone(&j.ctx),
            job: j.key,
            descriptor,
        }
    }
    fn auth(&self, j: &JobBudgetV1, projected: &NativeDenseQrCodDescriptorV1, r: Report) -> A<()> {
        if !Arc::ptr_eq(&j.ctx, &self.ctx) {
            return Err(r.source(Code::ForeignContext));
        }
        if j.key != self.job {
            return Err(r.source(Code::WrongJob));
        }
        if &self.descriptor != projected {
            return Err(r.source(Code::Invariant));
        }
        Ok(())
    }
    fn same(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.ctx, &o.ctx) && self.job == o.job && self.descriptor == o.descriptor
    }
}
pub struct NativeDenseQrCodFactorV1<'j> {
    primary: NativeDenseQrRankedDescriptorV2,
    secondary: Option<NativeDenseQrFactorV1<'j>>,
    stamp: CodStamp,
    // Zero marker is tied to the genuine active borrowed job, not a fake pin.
    _job: &'j JobBudgetV1,
}
impl NativeDenseQrCodFactorV1<'_> {
    pub fn descriptor(&self) -> NativeDenseQrCodDescriptorV1 {
        NativeDenseQrCodDescriptorV1 {
            primary: self.primary,
            secondary: self
                .secondary
                .as_ref()
                .map(NativeDenseQrFactorV1::descriptor),
        }
    }
    pub fn words(&self) -> Option<&[f64]> {
        self.secondary.as_ref().map(NativeDenseQrFactorV1::words)
    }
    pub fn tau(&self) -> Option<&[f64]> {
        self.secondary.as_ref().map(NativeDenseQrFactorV1::tau)
    }
    pub fn permutation(&self) -> Option<&[u64]> {
        self.secondary
            .as_ref()
            .map(NativeDenseQrFactorV1::permutation)
    }
    pub fn share(&self) -> TrackedNativeDenseQrCodFactorV1 {
        TrackedNativeDenseQrCodFactorV1 {
            primary: self.primary,
            secondary: self.secondary.as_ref().map(NativeDenseQrFactorV1::share),
            stamp: self.stamp.clone(),
        }
    }
}
#[derive(Clone)]
pub struct TrackedNativeDenseQrCodFactorV1 {
    primary: NativeDenseQrRankedDescriptorV2,
    secondary: Option<TrackedNativeDenseQrFactorV1>,
    stamp: CodStamp,
}
impl std::fmt::Debug for TrackedNativeDenseQrCodFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TrackedNativeDenseQrCodFactorV1")
            .field("descriptor", &self.descriptor())
            .finish()
    }
}
impl PartialEq for TrackedNativeDenseQrCodFactorV1 {
    fn eq(&self, o: &Self) -> bool {
        self.same_owner(o)
    }
}
impl Eq for TrackedNativeDenseQrCodFactorV1 {}
impl TrackedNativeDenseQrCodFactorV1 {
    pub fn descriptor(&self) -> NativeDenseQrCodDescriptorV1 {
        NativeDenseQrCodDescriptorV1 {
            primary: self.primary,
            secondary: self
                .secondary
                .as_ref()
                .map(TrackedNativeDenseQrFactorV1::descriptor),
        }
    }
    pub fn same_owner(&self, o: &Self) -> bool {
        self.primary == o.primary
            && self.stamp.same(&o.stamp)
            && match (&self.secondary, &o.secondary) {
                (Some(a), Some(b)) => a.same_owner(b),
                (None, None) => true,
                _ => false,
            }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrCodFactorReceiptV1 {
    pub descriptor: NativeDenseQrCodDescriptorV1,
    pub reserved_work: u64,
    pub secondary: Option<NativeDenseQrFactorReceiptV1>,
    pub view_counts: CodViewCountsV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrCodSolveReceiptV1 {
    pub factor: NativeDenseQrCodDescriptorV1,
    pub common: NativeDenseQrSolveReceiptV1,
    pub cod_counts: CodSolveCountsV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeDenseQrCodStageV1 {
    Factor,
    Repin,
    Solve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeDenseQrCodErrorV1 {
    pub common: NativeDenseQrErrorV1,
    pub stage: NativeDenseQrCodStageV1,
    pub view_counts: Option<CodViewCountsV1>,
    pub cod_counts: Option<CodSolveCountsV1>,
}
type CResult<T> = Result<T, NativeDenseQrCodErrorV1>;
impl NativeDenseQrCodErrorV1 {
    fn factor(common: Error, view_counts: CodViewCountsV1) -> Self {
        Self {
            common,
            stage: NativeDenseQrCodStageV1::Factor,
            view_counts: Some(view_counts),
            cod_counts: None,
        }
    }
    fn repin(common: Error) -> Self {
        Self {
            common,
            stage: NativeDenseQrCodStageV1::Repin,
            view_counts: None,
            cod_counts: None,
        }
    }
    fn solve(common: Error, cod_counts: CodSolveCountsV1) -> Self {
        Self {
            common,
            stage: NativeDenseQrCodStageV1::Solve,
            view_counts: None,
            cod_counts: Some(cod_counts),
        }
    }
}
// Bind the actual original ranked factor and original source once, no numeric
// array traversal. Its separate rank stamp and all three owner seals apply.
#[inline(never)]
fn bind_primary(
    j: &JobBudgetV1,
    a: &PinnedF64V1<'_>,
    f: &NativeDenseQrRankedFactorV2<'_>,
    cancel: &AtomicBool,
    r: Report,
) -> A<()> {
    if !f.stamp.matches(&f.rank, &f.common.desc) {
        return Err(r.source(Code::Invariant));
    }
    let mut g = j.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
    let av = j
        .bind_source(&mut g, a.job, a.key, &a.owner.inner)
        .map_err(|e| r.binding(e))?;
    let w = j
        .bind_source(
            &mut g,
            f.common.packed.job,
            f.common.packed.key,
            &f.common.packed.owner.inner,
        )
        .map_err(|e| r.binding(e))?;
    let t = j
        .bind_source(
            &mut g,
            f.common.tau.job,
            f.common.tau.key,
            &f.common.tau.owner.inner,
        )
        .map_err(|e| r.binding(e))?;
    let pv = j
        .bind_source(
            &mut g,
            f.common.perm.job,
            f.common.perm.key,
            &f.common.perm.owner.inner,
        )
        .map_err(|e| r.binding(e))?;
    if f.common.desc.source_owner_id != a.owner_id()
        || f.common.desc.source_capacity_bytes != a.capacity_bytes()
    {
        return Err(r.source(Code::WrongSource));
    }
    if !std::ptr::eq(av, a.as_slice()) || !factor_consistent(&f.common, w, t, pv, Some(&f.rank)) {
        g.health = H::InvariantUnavailable;
        return Err(r.source(Code::Invariant));
    }
    shape(r, f.common.desc.m, f.common.desc.n, av.len() as u64)?;
    Ok(())
}
fn match_secondary(d: &NativeDenseQrCodDescriptorV1, r: Report) -> A<()> {
    let f = &d.primary;
    match d.secondary {
        None if f.rank.numerical_rank == 0 => Ok(()),
        Some(s)
            if f.rank.numerical_rank > 0
                && s.m == f.common.n
                && s.n == f.rank.numerical_rank
                && s.source_owner_id == f.common.factor_owner_ids[0]
                && s.source_capacity_bytes == f.common.factor_capacity_bytes[0]
                && s.factor_owner_ids.iter().all(|id| {
                    !f.common.factor_owner_ids.contains(id) && *id != f.common.source_owner_id
                }) =>
        {
            Ok(())
        }
        _ => Err(r.source(Code::Invariant)),
    }
}
trait CodRankCapacity {
    fn validate(self, n: u64, rank: u64, report: Report) -> A<()>;
}
impl CodRankCapacity for () {
    fn validate(self, _: u64, _: u64, _: Report) -> A<()> {
        Ok(())
    }
}
impl CodRankCapacity for u64 {
    fn validate(self, n: u64, rank: u64, report: Report) -> A<()> {
        let (need, cap) = if self > n { (self, n) } else { (rank, self) };
        if need > cap {
            return Err(report.fail(Cause::Source {
                code: Code::RankCapacity,
                need: Some(u128::from(need)),
                cap: Some(u128::from(cap)),
            }));
        }
        Ok(())
    }
}
impl JobBudgetV1 {
    pub fn factor_native_dense_qr_cod_v1<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrRankedFactorV2<'_>,
        cancel: &AtomicBool,
    ) -> CResult<(
        NativeDenseQrCodFactorV1<'j>,
        NativeDenseQrCodFactorReceiptV1,
    )> {
        self.factor_cod_with_policy(a, f, (), cancel)
    }
    pub fn factor_native_dense_qr_cod_with_rank_cap_v1<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrRankedFactorV2<'_>,
        rank_capacity: u64,
        cancel: &AtomicBool,
    ) -> CResult<(
        NativeDenseQrCodFactorV1<'j>,
        NativeDenseQrCodFactorReceiptV1,
    )> {
        self.factor_cod_with_policy(a, f, rank_capacity, cancel)
    }
    #[inline(always)]
    fn factor_cod_with_policy<'j, Capacity: CodRankCapacity>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrRankedFactorV2<'_>,
        capacity: Capacity,
        cancel: &AtomicBool,
    ) -> CResult<(
        NativeDenseQrCodFactorV1<'j>,
        NativeDenseQrCodFactorReceiptV1,
    )> {
        let counts = Cell::new(CodViewCountsV1::default());
        let (secondary, receipt) = factor_cod_inner(self, a, f, capacity, cancel, &counts)
            .map_err(|e| NativeDenseQrCodErrorV1::factor(e, counts.get()))?;
        let primary = f.descriptor();
        let descriptor = NativeDenseQrCodDescriptorV1 {
            primary,
            secondary: secondary.as_ref().map(NativeDenseQrFactorV1::descriptor),
        };
        // Validated by the common commit and source binding before publication.
        let reserved_work = receipt.as_ref().map_or(64, |r| r.reserved_work);
        let stamp = CodStamp::new(self, descriptor);
        Ok((
            NativeDenseQrCodFactorV1 {
                primary,
                secondary,
                stamp,
                _job: self,
            },
            NativeDenseQrCodFactorReceiptV1 {
                descriptor,
                reserved_work,
                secondary: receipt,
                view_counts: counts.get(),
            },
        ))
    }
    pub fn pin_native_dense_qr_cod_factor_v1<'j>(
        &'j self,
        v: &TrackedNativeDenseQrCodFactorV1,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrRankedFactorV2<'_>,
        cancel: &AtomicBool,
    ) -> CResult<NativeDenseQrCodFactorV1<'j>> {
        let r = Report::default();
        bind_primary(self, a, f, cancel, r).map_err(NativeDenseQrCodErrorV1::repin)?;
        let d = v.descriptor();
        v.stamp
            .auth(self, &d, r)
            .map_err(NativeDenseQrCodErrorV1::repin)?;
        if d.primary != f.descriptor() {
            return Err(NativeDenseQrCodErrorV1::repin(r.source(Code::WrongSource)));
        }
        match_secondary(&d, r).map_err(NativeDenseQrCodErrorV1::repin)?;
        let secondary = match &v.secondary {
            None => None,
            Some(s) => Some(
                self.pin_native_dense_qr_factor(s, cancel)
                    .map_err(NativeDenseQrCodErrorV1::repin)?,
            ),
        };
        check_cancel(cancel).map_err(|e| NativeDenseQrCodErrorV1::repin(r.ledger(e)))?;
        Ok(NativeDenseQrCodFactorV1 {
            primary: v.primary,
            secondary,
            stamp: v.stamp.clone(),
            _job: self,
        })
    }
    pub fn solve_native_dense_qr_cod_v1<'j>(
        &'j self,
        a: &PinnedF64V1<'_>,
        f: &NativeDenseQrRankedFactorV2<'_>,
        cod: &NativeDenseQrCodFactorV1<'_>,
        b: &PinnedF64V1<'_>,
        p: u64,
        cancel: &AtomicBool,
    ) -> CResult<(NativeDenseQrResultV1<'j>, NativeDenseQrCodSolveReceiptV1)> {
        let mut counts = CodSolveCountsV1::default();
        let (out, common) = solve_cod_inner(self, a, f, cod, b, p, cancel, &mut counts)
            .map_err(|e| NativeDenseQrCodErrorV1::solve(e, counts))?;
        Ok((
            out,
            NativeDenseQrCodSolveReceiptV1 {
                factor: cod.descriptor(),
                common,
                cod_counts: counts,
            },
        ))
    }
}
#[inline(never)]
fn factor_cod_inner<'j, Capacity: CodRankCapacity>(
    j: &'j JobBudgetV1,
    a: &PinnedF64V1<'_>,
    f: &NativeDenseQrRankedFactorV2<'_>,
    capacity: Capacity,
    cancel: &AtomicBool,
    counts: &Cell<CodViewCountsV1>,
) -> A<(
    Option<NativeDenseQrFactorV1<'j>>,
    Option<NativeDenseQrFactorReceiptV1>,
)> {
    let mut report = Report::default();
    bind_primary(j, a, f, cancel, report)?;
    let d = &f.common.desc;
    let accepted = f.rank.numerical_rank;
    capacity.validate(d.m.min(d.n), accepted, report)?;
    let mut c = Context::new(QrStageV1::Factor);
    let mut poll = |_, _| cancel.load(Ordering::Acquire);
    if accepted == 0 {
        j.debit_work(64, cancel).map_err(|e| report.ledger(e))?;
        report.paid = 64;
        c.poll(QrPhaseV1::CodZeroPublish, Coords::default(), &mut poll)
            .map_err(|e| report.lower(e))?;
        return Ok((None, None));
    }
    c.poll(QrPhaseV1::Entry, Coords::default(), &mut poll)
        .map_err(|e| report.lower(e))?;
    let m = usize::try_from(d.m).map_err(|_| report.source(Code::Shape))?;
    let n = usize::try_from(d.n).map_err(|_| report.source(Code::Shape))?;
    let rank = usize::try_from(accepted).map_err(|_| report.source(Code::Shape))?;
    let view = core::CodUpperTranspose {
        words: f.words(),
        m,
        n,
        r: rank,
        source_digest: &d.source_digest,
        factor_digest: &d.factor_digest,
        counts,
    };
    let q = core::factor_cod_price(&c, d.n, accepted, f.common.packed.len())
        .map_err(|e| report.lower(e))?;
    let (secondary, receipt) = factor_bound_inner(
        j,
        &f.common.packed,
        &view,
        q,
        c,
        report,
        cancel,
        &mut StrictRank,
    )?;
    Ok((Some(secondary), Some(receipt)))
}
// Actual secondary source is the primary packed owner, verified without
// fabricating a virtual dense owner. Both factors are pinned and immutable.
#[inline(never)]
fn bind_secondary<'a>(
    j: &JobBudgetV1,
    cod: &'a NativeDenseQrCodFactorV1<'_>,
    cancel: &AtomicBool,
    r: Report,
) -> A<Option<core::PackedRef<'a>>> {
    let Some(s) = &cod.secondary else {
        return Ok(None);
    };
    let mut g = j.ctx.admission(cancel).map_err(|e| r.ledger(e))?;
    let w = j
        .bind_source(&mut g, s.packed.job, s.packed.key, &s.packed.owner.inner)
        .map_err(|e| r.binding(e))?;
    let t = j
        .bind_source(&mut g, s.tau.job, s.tau.key, &s.tau.owner.inner)
        .map_err(|e| r.binding(e))?;
    let p = j
        .bind_source(&mut g, s.perm.job, s.perm.key, &s.perm.owner.inner)
        .map_err(|e| r.binding(e))?;
    if !factor_consistent(s, w, t, p, None) {
        g.health = H::InvariantUnavailable;
        return Err(r.source(Code::Invariant));
    }
    s.meta
        .borrow(w, t, p)
        .map(Some)
        .ok_or_else(|| r.source(Code::Invariant))
}
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn solve_cod_inner<'j>(
    j: &'j JobBudgetV1,
    a: &PinnedF64V1<'_>,
    f: &NativeDenseQrRankedFactorV2<'_>,
    cod: &NativeDenseQrCodFactorV1<'_>,
    b: &PinnedF64V1<'_>,
    p: u64,
    cancel: &AtomicBool,
    counts: &mut CodSolveCountsV1,
) -> A<(NativeDenseQrResultV1<'j>, NativeDenseQrSolveReceiptV1)> {
    let report = Report::default();
    if !f.stamp.matches(&f.rank, &f.common.desc) {
        return Err(report.source(Code::Invariant));
    }
    let mut c = Context::new(QrStageV1::Solve);
    c.poll(QrPhaseV1::Entry, Coords::default(), &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
    .map_err(|e| report.lower(e))?;
    let mut i = solve_bind(j, a, &f.common, b, p, cancel, report, Some(&f.rank))?;
    {
        let d = cod.descriptor();
        cod.stamp.auth(j, &d, report)?;
        if d.primary != f.descriptor() {
            return Err(report.source(Code::WrongSource));
        }
        match_secondary(&d, report)?;
        // Existing bind counted original A/F/B unique owners. Secondary owners
        // must be independent of input owners; dedup a genuinely matching B.
        if let Some(s) = d.secondary {
            for (id, cap) in s.factor_owner_ids.into_iter().zip(s.factor_capacity_bytes) {
                if id != b.owner_id() {
                    i.distinct = i
                        .distinct
                        .checked_add(u128::from(cap))
                        .ok_or_else(|| report.source(Code::Invariant))?;
                }
            }
        }
    }
    let secondary = bind_secondary(j, cod, cancel, report)?;
    let rank = f.rank.numerical_rank;
    let q = core::solve_cod_price(
        &c,
        [i.desc.m, i.desc.n, rank, p],
        [a.len(), b.len()],
        i.shared,
    )
    .map_err(|e| report.lower(e))?;
    solve_bound_inner(
        j,
        i,
        b,
        p,
        &q,
        c,
        report,
        None,
        cancel,
        |q, i, c, d, cancel| {
            core::solve_cod_into(
                &i.factor,
                secondary.as_ref(),
                &i.rhs,
                q,
                c,
                &mut |_, _| cancel.load(Ordering::Acquire),
                d.scratch.as_mut().expect("admitted scratch").get_mut(),
                d.out.as_mut().expect("admitted X").get_mut(),
                d.residual.as_mut().expect("admitted R").get_mut(),
                rank,
                counts,
            )?;
            let rp = rank.checked_mul(p);
            let up = rank
                .checked_mul(rank.saturating_sub(1))
                .map(|v| v / 2)
                .and_then(|v| v.checked_mul(p));
            let both = rp.and_then(|v| v.checked_mul(2));
            let np = i.desc.n.checked_mul(p);
            let active = if rank == 0 { Some(0) } else { np };
            if rp != Some(counts.forward_rows_completed)
                || rp != Some(counts.gather_words)
                || rp != Some(counts.gather_normalize_attempts)
                || rp != Some(counts.forward_numerator_attempts)
                || rp != Some(counts.forward_divide_attempts)
                || up != Some(counts.forward_product_attempts)
                || up != Some(counts.forward_add_attempts)
                || both
                    != c.counts
                        .identity_applications_skipped
                        .checked_add(c.counts.reflector_applications)
                || rp != Some(counts.gather_normalized_words)
                || rp != Some(counts.secondary_decisions)
                || rp
                    != counts
                        .secondary_applications
                        .checked_add(counts.secondary_identity_skips)
                || active != Some(counts.copy_words)
                || active != Some(counts.cod_scatter_words)
                || active != Some(c.counts.scatter_words)
                || c.counts.back_rows_completed != 0
                || np != Some(c.counts.output_init_words)
            {
                return Err(c.error(
                    "R_A04_QR_RESULT_ADOPT",
                    QrPhaseV1::Commit,
                    Coords::default(),
                    None,
                    None,
                ));
            }
            Ok(())
        },
    )
}

// Actual direct COD metadata. Existing common QR reservation/commit phases
// are reused; the borrowed view replaces NativeAffine (it is not another
// retained numeric array). Return projection occurs only after drafts drop.
type CodFactorInnerReturn<'j> = A<(
    Option<NativeDenseQrFactorV1<'j>>,
    Option<NativeDenseQrFactorReceiptV1>,
)>;
type CodFactorReturn<'j> = CResult<(
    NativeDenseQrCodFactorV1<'j>,
    NativeDenseQrCodFactorReceiptV1,
)>;
type CodSolveReturn<'j> = CResult<(NativeDenseQrResultV1<'j>, NativeDenseQrCodSolveReceiptV1)>;
const COD_PRIMARY_BIND_ROLE: usize = PAY
    + 4 * size_of::<OwnerEntry>()
    + 4 * size_of::<PinEntry>()
    + 3 * size_of::<&[f64]>()
    + size_of::<&[u64]>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&NativeDenseQrRankedFactorV2>()
    + size_of::<&AtomicBool>()
    + size_of::<Report>()
    + ERROR_MAP
    + size_of::<NativeDenseQrDescriptorV1>()
    + size_of::<Option<core::PackedRef>>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<Result<&[u64], SourceBindingError>>()
    + size_of::<A<usize>>()
    + size_of::<A<()>>();
const COD_FACTOR_OUTER_RETAIN: usize = size_of::<Cell<CodViewCountsV1>>()
    + size_of::<&Cell<CodViewCountsV1>>()
    + size_of::<&NativeDenseQrRankedFactorV2>()
    + size_of::<&PinnedF64V1>();
const COD_FACTOR_ENTRY_ROLE: usize = COD_FACTOR_OUTER_RETAIN
    + size_of::<Context>()
    + size_of::<Report>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&NativeDenseQrDescriptorV1>()
    + size_of::<core::CodUpperTranspose>()
    + 3 * size_of::<usize>()
    + size_of::<u64>()
    + size_of::<core::R<core::QrFactorQuoteV1, u64>>()
    + core::QR_QUOTE_STATS_ROLE
    + max_role(
        3 * size_of::<u64>() + size_of::<&Context>(),
        3 * size_of::<u64>() + size_of::<[u64; 3]>() + size_of::<&Context>(),
    )
    + size_of::<Error>()
    + ERROR_MAP;
const COD_FACTOR_SHARED_RETAIN: usize = COD_FACTOR_OUTER_RETAIN
    + size_of::<core::CodUpperTranspose>()
    + size_of::<&NativeDenseQrDescriptorV1>()
    + size_of::<&core::CodUpperTranspose>();
const COD_FACTOR_VIEW_LOCAL: usize = max_role(
    size_of::<CodViewCountsV1>()
        + size_of::<&Cell<CodViewCountsV1>>()
        + 2 * size_of::<usize>()
        + size_of::<Option<f64>>(),
    size_of::<[usize; 3]>() + size_of::<&[u8; 32]>() + size_of::<[u8; 8]>(),
);
const COD_FACTOR_VERIFY_LOCAL: usize = 3 * size_of::<u128>()
    + size_of::<CodViewCountsV1>()
    + size_of::<&core::CodUpperTranspose>()
    + size_of::<&QrWideCountsV1>();
const COD_FACTOR_PROJECT_ROLE: usize = COD_FACTOR_OUTER_RETAIN
    + max_role(
        size_of::<CodFactorInnerReturn>()
            + size_of::<Option<NativeDenseQrFactorV1>>()
            + size_of::<Option<NativeDenseQrFactorReceiptV1>>()
            + size_of::<NativeDenseQrRankedDescriptorV2>()
            + 2 * size_of::<NativeDenseQrCodDescriptorV1>()
            + size_of::<&JobBudgetV1>()
            + size_of::<CodStamp>()
            + size_of::<CodViewCountsV1>()
            + size_of::<u64>()
            + size_of::<CodFactorReturn>(),
        size_of::<CodFactorInnerReturn>()
            + size_of::<Error>()
            + size_of::<CodViewCountsV1>()
            + size_of::<NativeDenseQrCodErrorV1>(),
    );
// Actual zero metadata debit and later cancellable publication are
// alternative phases: the ledger guard is gone before the poll/return.
const COD_ZERO_ROLE: usize = COD_FACTOR_OUTER_RETAIN
    + size_of::<Context>()
    + size_of::<Report>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + size_of::<&NativeDenseQrDescriptorV1>()
    + size_of::<u64>()
    + size_of::<Error>()
    + max_role(
        PAY + size_of::<u128>() + size_of::<Result<(), E>>() + ERROR_MAP,
        size_of::<Coords>()
            + size_of::<QrPhaseV1>()
            + size_of::<CodFactorInnerReturn>()
            + ERROR_MAP,
    );

pub const NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1: [usize; 6] = [
    COD_FACTOR_OUTER_RETAIN + COD_PRIMARY_BIND_ROLE,
    COD_FACTOR_ENTRY_ROLE,
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[1] - size_of::<Affine>() + COD_FACTOR_SHARED_RETAIN,
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[2] - size_of::<Affine>()
        + COD_FACTOR_SHARED_RETAIN
        + max_role(COD_FACTOR_VIEW_LOCAL, COD_FACTOR_VERIFY_LOCAL),
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1[3] - size_of::<Affine>() + COD_FACTOR_SHARED_RETAIN,
    max_role(COD_FACTOR_PROJECT_ROLE, COD_ZERO_ROLE),
];
// The capped lane retains one actual u64 through authentication. The
// validation helper itself has two arguments, local pair and Report, and
// a typed result. The capacity is consumed before the shared allocation.
const COD_CAP_VALIDATE_ROLE: usize = COD_FACTOR_OUTER_RETAIN
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + 5 * size_of::<u64>()
    + size_of::<&NativeDenseQrDescriptorV1>()
    + 2 * size_of::<Report>()
    + size_of::<A<()>>()
    + ERROR_MAP;
pub const NATIVE_DENSE_QR_COD_CAPPED_FACTOR_METADATA_ROLES_V1: [usize; 6] = [
    max_role(
        NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1[0] + size_of::<u64>(),
        COD_CAP_VALIDATE_ROLE,
    ),
    NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1[1],
    NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1[2],
    NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1[3],
    NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1[4],
    NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1[5],
];
const COD_SOLVE_OUTER_RETAIN: usize = size_of::<CodSolveCountsV1>()
    + size_of::<&mut CodSolveCountsV1>()
    + size_of::<&NativeDenseQrCodFactorV1>()
    + size_of::<&NativeDenseQrRankedFactorV2>();
const COD_SOLVE_BIND_ROLE: usize = COD_SOLVE_OUTER_RETAIN
    + SOLVE_ENTRY_BASE
    + SOLVE_BIND_LOCAL
    + size_of::<Option<&QrRankDecisionV2>>();
const COD_SOLVE_SECONDARY_BIND_LOCAL: usize = PAY
    + 3 * size_of::<OwnerEntry>()
    + 3 * size_of::<PinEntry>()
    + 2 * size_of::<&[f64]>()
    + size_of::<&[u64]>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&NativeDenseQrCodFactorV1>()
    + size_of::<&AtomicBool>()
    + size_of::<Report>()
    + ERROR_MAP
    + size_of::<NativeDenseQrDescriptorV1>()
    + size_of::<Option<core::PackedRef>>()
    + size_of::<Result<&[u64], SourceBindingError>>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<A<Option<core::PackedRef>>>();
const COD_SOLVE_AUTH_LOCAL: usize = size_of::<NativeDenseQrCodDescriptorV1>()
    + size_of::<NativeDenseQrDescriptorV1>()
    + size_of::<NativeDenseQrRankedDescriptorV2>()
    + size_of::<&CodStamp>()
    + size_of::<&NativeDenseQrCodDescriptorV1>()
    + size_of::<Report>()
    + size_of::<
        std::iter::Zip<std::array::IntoIter<ResourceOwnerIdV1, 3>, std::array::IntoIter<u64, 3>>,
    >()
    + size_of::<u128>()
    + size_of::<Error>();
const COD_SOLVE_QUOTE_ENTRY: usize = COD_SOLVE_OUTER_RETAIN
    + size_of::<SolveInput>()
    + size_of::<Context>()
    + size_of::<Report>()
    + size_of::<Option<core::PackedRef>>()
    + size_of::<&PinnedF64V1>()
    + size_of::<&JobBudgetV1>()
    + size_of::<&AtomicBool>()
    + max_role(
        core::COD_SOLVE_QUOTE_ROLE,
        max_role(COD_SOLVE_SECONDARY_BIND_LOCAL, COD_SOLVE_AUTH_LOCAL),
    );
const COD_SOLVE_SHARED_RETAIN: usize = COD_SOLVE_OUTER_RETAIN
    + size_of::<Option<u64>>()
    + size_of::<Option<core::PackedRef>>()
    + size_of::<u64>()
    + size_of::<&core::CodSolveQuoteV1>()
    + size_of::<&Option<core::PackedRef>>()
    + size_of::<&mut CodSolveCountsV1>()
    + 2 * size_of::<&u64>();
const COD_SOLVE_TRAVERSE_LOCAL: usize = max_role(
    size_of::<&core::PackedRef>()
        + size_of::<Option<&core::PackedRef>>()
        + size_of::<&mut [f64]>()
        + size_of::<usize>()
        + size_of::<&mut CodSolveCountsV1>(),
    5 * size_of::<Option<u64>>() + size_of::<&CodSolveCountsV1>(),
);
const COD_SOLVE_PROJECT_ROLE: usize = COD_SOLVE_OUTER_RETAIN
    + max_role(
        size_of::<SReturn>()
            + size_of::<NativeDenseQrResultV1>()
            + size_of::<NativeDenseQrSolveReceiptV1>()
            + size_of::<NativeDenseQrCodDescriptorV1>()
            + size_of::<CodSolveReturn>(),
        size_of::<SReturn>()
            + size_of::<Error>()
            + size_of::<CodSolveCountsV1>()
            + size_of::<NativeDenseQrCodErrorV1>(),
    );
pub const NATIVE_DENSE_QR_COD_SOLVE_METADATA_ROLES_V1: [usize; 6] = [
    COD_SOLVE_BIND_ROLE,
    COD_SOLVE_QUOTE_ENTRY,
    NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[1] - size_of::<core::QrSolveQuoteV1>()
        + size_of::<core::CodSolveQuoteV1>()
        + COD_SOLVE_SHARED_RETAIN,
    NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[2] - size_of::<core::QrSolveQuoteV1>()
        + size_of::<core::CodSolveQuoteV1>()
        + COD_SOLVE_SHARED_RETAIN
        + COD_SOLVE_TRAVERSE_LOCAL,
    NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1[3] + COD_SOLVE_SHARED_RETAIN,
    COD_SOLVE_PROJECT_ROLE,
];
const COD_REPIN_RETAIN: usize = size_of::<&TrackedNativeDenseQrCodFactorV1>()
    + size_of::<&NativeDenseQrRankedFactorV2>()
    + size_of::<&PinnedF64V1>()
    + size_of::<NativeDenseQrCodDescriptorV1>();
const COD_REPIN_PROJECT_ROLE: usize = COD_REPIN_RETAIN
    + max_role(
        size_of::<A<NativeDenseQrFactorV1>>()
            + size_of::<Option<NativeDenseQrFactorV1>>()
            + size_of::<CodStamp>()
            + size_of::<CResult<NativeDenseQrCodFactorV1>>(),
        size_of::<A<NativeDenseQrFactorV1>>()
            + size_of::<Error>()
            + size_of::<NativeDenseQrCodErrorV1>(),
    );
pub const NATIVE_DENSE_QR_COD_REPIN_METADATA_ROLE_V1: usize = max_role(
    COD_REPIN_RETAIN + COD_PRIMARY_BIND_ROLE,
    max_role(COD_REPIN_RETAIN + FACTOR_REPIN_ROLE, COD_REPIN_PROJECT_ROLE),
);
const _: () = {
    let mut i = 0;
    while i < 6 {
        assert!(NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        assert!(NATIVE_DENSE_QR_COD_CAPPED_FACTOR_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        assert!(NATIVE_DENSE_QR_COD_SOLVE_METADATA_ROLES_V1[i] <= SHELL_BYTES as usize);
        i += 1;
    }
    assert!(NATIVE_DENSE_QR_COD_REPIN_METADATA_ROLE_V1 <= SHELL_BYTES as usize);
};
#[cfg(test)]
#[path = "n7d3a_cod_stamp_r.rs"]
mod n7d3a_cod_stamp_r;

#[cfg(test)]
#[path = "n7d3a_cod_exact_roles_r.rs"]
mod n7d3a_cod_exact_roles_r;

#[cfg(test)]
#[path = "n7d3b_cod_capped_role_r.rs"]
mod n7d3b_cod_capped_role_r;
