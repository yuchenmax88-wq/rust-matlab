//! Actual native reusable sparse LLT. All arithmetic is shared with the bounded
//! backend; one heterogeneous phase owns final F64 and two private scratch lanes.
#![allow(clippy::result_large_err)]
use super::super::plan_native::{
    self, PinSetMember, PlanOwnersV1, PlanPinsV1, RetainedStructureV1, TrackedPlanStorageV1,
};
use super::super::work_prepay::{WorkPrepayReceiptV1, WorkPrepayV1};
use super::*;
use crate::content_digest::StreamSha;
use crate::runtime_foundation::host::{
    sparse_llt_v1::{
        LltCoordsV1 as Co, LltPhaseV1 as Ph, LltWorkGroupV1 as G,
        shared_numeric::{
            self as kernel, NumericBinding, NumericMeter, NumericPlan, OriginalIndices, PairRead,
            RawWords,
        },
    },
    sparse_symbolic_v1::shared_kernel::IndexWord as CoreWord,
};
pub use kernel::{NUMERIC_COUNTER_COUNT, NumericCounterV1};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextLltIngressCodeV1 {
    NonSquare,
    ShapeMismatch,
    CountMismatch,
    ForeignContext,
    WrongJob,
    AuthorityInvariant,
    Ledger(E),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextLltCoreCodeV1 {
    Ledger(E),
    Numerical(&'static str),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextLltCoreErrorV1 {
    pub code: ContextLltCoreCodeV1,
    pub phase: Ph,
    pub group: Option<G>,
    pub coords: Co,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub mirror_raw_word: Option<u64>,
    pub original_raw_word: Option<u64>,
    pub expected: Option<u64>,
    pub actual: Option<u64>,
    pub scale_bits: Option<u64>,
    pub threshold_bits: Option<u64>,
    pub completed: [u128; NUMERIC_COUNTER_COUNT],
    pub initialized: [u64; 3],
    pub work: WorkPrepayReceiptV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextLltNativeErrorV1 {
    pub phase: Phase,
    pub role: Option<usize>,
    pub group_requested_bytes: u128,
    pub role_requested_bytes: Option<u128>,
    pub role_actual_capacity_bytes: Option<u64>,
    pub ledger: E,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // allocation-free diagnostic includes actual paid prefix; shell-priced
pub enum ContextSparseLltErrorV1 {
    Authority(plan_native::PlanAuthorityErrorV1),
    Ingress(ContextLltIngressCodeV1),
    Core(ContextLltCoreErrorV1),
    Native(ContextLltNativeErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextSparseLltDescriptorV1 {
    pub n: u64,
    pub m: u64,
    pub f: u64,
    pub u: u128,
    pub width: ContextSparseIndexWidthV1,
    pub scale_bits: u64,
    pub threshold_bits: u64,
    pub pattern_digest: [u8; 32],
    pub plan_digest: [u8; 32],
    pub source_digest: [u8; 32],
    pub factor_digest: [u8; 32],
    pub owner_ids: [ResourceOwnerIdV1; 12],
    pub capacity_bytes: [u64; 12],
    pub distinct_backing_bytes: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextSparseLltReceiptV1 {
    pub work: WorkPrepayReceiptV1,
    pub completed: [u128; NUMERIC_COUNTER_COUNT],
    pub initialized: [u64; 3],
    pub lengths: [u64; 3],
    pub requested_bytes: [u128; 3],
    pub actual_capacity_bytes: [u64; 3],
}
#[derive(Clone)]
pub struct TrackedContextSparseLltFactorV1 {
    plan: TrackedSparseSymbolicPlanV1,
    current: RetainedStructureV1,
    source: TrackedF64V1,
    factor: TrackedF64V1,
    descriptor: ContextSparseLltDescriptorV1,
}
pub struct PinnedContextSparseLltFactorV1<'j> {
    plan: PinnedSparseSymbolicPlanV1<'j>,
    current: [PinnedU64V1<'j>; 2],
    source: PinnedF64V1<'j>,
    factor: PinnedF64V1<'j>,
    descriptor: ContextSparseLltDescriptorV1,
}
impl TrackedContextSparseLltFactorV1 {
    pub fn descriptor(&self) -> ContextSparseLltDescriptorV1 {
        self.descriptor
    }
}
impl PinnedContextSparseLltFactorV1<'_> {
    // Shared S4 authority seam: no allocation, scan, or descriptor-only proof.
    #[allow(dead_code)] // next scoped solve consumes this genuine pin check
    pub(in crate::resource_context_v1::ledger_v1) fn bind_job(
        &self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> Result<(), ContextLltIngressCodeV1> {
        let mut s = job
            .ctx
            .admission(cancel)
            .map_err(ContextLltIngressCodeV1::Ledger)?;
        s.job(job.key).map_err(ContextLltIngressCodeV1::Ledger)?;
        let map = |e| match e {
            SourceBindingError::ForeignContext => ContextLltIngressCodeV1::ForeignContext,
            SourceBindingError::WrongJob => ContextLltIngressCodeV1::WrongJob,
            SourceBindingError::Ledger(e) => ContextLltIngressCodeV1::Ledger(e),
        };
        for p in &self.plan.storage.source {
            job.bind_source(&mut s, p.job, p.key, &p.owner.inner)
                .map_err(map)?;
        }
        match &self.plan.storage.owners {
            PlanPinsV1::Compact(a) => {
                for p in a {
                    job.bind_source(&mut s, p.job, p.key, &p.owner)
                        .map_err(map)?;
                }
            }
            PlanPinsV1::Wide(a) => {
                for p in a {
                    job.bind_source(&mut s, p.job, p.key, &p.owner)
                        .map_err(map)?;
                }
            }
        }
        for p in &self.current {
            job.bind_source(&mut s, p.job, p.key, &p.owner.inner)
                .map_err(map)?;
        }
        job.bind_source(
            &mut s,
            self.source.job,
            self.source.key,
            &self.source.owner.inner,
        )
        .map_err(map)?;
        job.bind_source(
            &mut s,
            self.factor.job,
            self.factor.key,
            &self.factor.owner.inner,
        )
        .map_err(map)?;
        check_cancel(cancel).map_err(ContextLltIngressCodeV1::Ledger)
    }
    pub fn descriptor(&self) -> ContextSparseLltDescriptorV1 {
        self.descriptor
    }
    pub fn factor_values(&self) -> &[f64] {
        self.factor.as_slice()
    }
    pub fn source_ptr(&self) -> &[u64] {
        self.current[0].as_slice()
    }
    pub fn source_rows(&self) -> &[u64] {
        self.current[1].as_slice()
    }
    pub fn source_values(&self) -> &[f64] {
        self.source.as_slice()
    }
    pub fn plan_arrays(&self) -> ContextSparseArraysV1<'_> {
        self.plan.arrays()
    }
}
type A<T> = Result<T, ContextSparseLltErrorV1>;
impl From<ContextLltCoreErrorV1> for ContextSparseLltErrorV1 {
    fn from(e: ContextLltCoreErrorV1) -> Self {
        Self::Core(e)
    }
}
struct Meter<'j, 'c> {
    work: WorkPrepayV1<'j, 'c>,
    phase: Ph,
    group: Option<G>,
    coords: Co,
    completed: [u128; NUMERIC_COUNTER_COUNT],
    initialized: [u64; 3],
    scale_bits: Option<u64>,
    threshold_bits: Option<u64>,
}
impl<'j, 'c> Meter<'j, 'c> {
    fn new(job: &'j JobBudgetV1, cancel: &'c AtomicBool) -> Self {
        Self {
            work: WorkPrepayV1::new(job, cancel),
            phase: Ph::Entry,
            group: None,
            coords: Co::default(),
            completed: [0; NUMERIC_COUNTER_COUNT],
            initialized: [0; 3],
            scale_bits: None,
            threshold_bits: None,
        }
    }
    fn err(&self, code: ContextLltCoreCodeV1) -> ContextLltCoreErrorV1 {
        ContextLltCoreErrorV1 {
            code,
            phase: self.phase,
            group: self.group,
            coords: self.coords,
            operation: None,
            raw_word: None,
            mirror_raw_word: None,
            original_raw_word: None,
            expected: None,
            actual: None,
            scale_bits: self.scale_bits,
            threshold_bits: self.threshold_bits,
            completed: self.completed,
            initialized: self.initialized,
            work: self.work.receipt(),
        }
    }
    fn ledger(&self, e: E) -> ContextLltCoreErrorV1 {
        self.err(ContextLltCoreCodeV1::Ledger(e))
    }
    fn extra(&mut self) -> Result<(), ContextLltCoreErrorV1> {
        self.work.charge(1).map_err(|e| self.ledger(e))
    }
    fn barrier(&mut self, floor: u128) -> Result<(), ContextLltCoreErrorV1> {
        self.work.barrier(floor).map_err(|e| self.ledger(e))
    }
    fn seal(self) -> Result<WorkPrepayReceiptV1, ContextLltCoreErrorV1> {
        let snapshot = self.err(ContextLltCoreCodeV1::Numerical("R_CONTEXT_SPLLT_SEAL"));
        self.work.seal().map_err(|e| ContextLltCoreErrorV1 {
            code: ContextLltCoreCodeV1::Ledger(e),
            ..snapshot
        })
    }
}
impl NumericMeter for Meter<'_, '_> {
    type Error = ContextLltCoreErrorV1;
    fn begin(&mut self, phase: Ph) -> Result<(), Self::Error> {
        self.phase = phase;
        self.group = None;
        self.coords = Co::default();
        self.barrier(0)
    }
    fn charge(&mut self, g: G, coords: Co) -> Result<(), Self::Error> {
        self.group = Some(g);
        self.coords = coords;
        #[cfg(test)]
        checkpoint(TestPoint::ContextLltBeforeCoreCharge {
            phase: self.phase,
            group: g,
            coords,
        });
        self.extra()?;
        #[cfg(test)]
        {
            let r = self.work.receipt();
            checkpoint(TestPoint::ContextLltAfterCoreCharge {
                phase: self.phase,
                group: g,
                coords,
                authorized: r.authorized,
                prepaid: r.prepaid,
            });
        }
        Ok(())
    }
    fn coords(&self) -> Co {
        self.coords
    }
    fn coords_mut(&mut self) -> &mut Co {
        &mut self.coords
    }
    fn bump(&mut self, c: NumericCounterV1) {
        self.completed[c as usize] = self.completed[c as usize]
            .checked_add(1)
            .expect("bounded by paid credits");
    }
    fn set_scale(&mut self, s: u64, t: u64) {
        self.scale_bits = Some(s);
        self.threshold_bits = Some(t);
    }
    fn identity(&self) -> Self::Error {
        self.err(ContextLltCoreCodeV1::Numerical("R_A04_SPLLT_IDENTITY"))
    }
    fn guard(&self, code: &'static str, op: &'static str, raw: u64) -> Self::Error {
        ContextLltCoreErrorV1 {
            operation: Some(op),
            raw_word: Some(raw),
            ..self.err(ContextLltCoreCodeV1::Numerical(code))
        }
    }
    fn arithmetic(&self, op: &'static str, raw: u64) -> Self::Error {
        self.guard("R_A04_SPLLT_ARITHMETIC_NONFINITE", op, raw)
    }
    fn mismatch(&self, expected: u64, actual: u64) -> Self::Error {
        ContextLltCoreErrorV1 {
            expected: Some(expected),
            actual: Some(actual),
            ..self.err(ContextLltCoreCodeV1::Numerical(
                "R_A04_SPLLT_PATTERN_MISMATCH",
            ))
        }
    }
    fn with_mirror(mut e: Self::Error, raw: u64) -> Self::Error {
        e.mirror_raw_word = Some(raw);
        e
    }
    fn with_original(mut e: Self::Error, raw: u64) -> Self::Error {
        e.original_raw_word = Some(raw);
        e
    }
}
const TABLE_C: [RoleSpec; 3] = [
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::U32, false),
];
const TABLE_W: [RoleSpec; 3] = [
    RoleSpec::new(NativePrimitive::F64, true),
    RoleSpec::new(NativePrimitive::F64, false),
    RoleSpec::new(NativePrimitive::U64, false),
];
struct Draft<'j, W: IndexWord> {
    core: PhaseReservation<'j, 3>,
    values: Option<NativeBuffer<f64>>,
    dot: Option<NativeBuffer<f64>>,
    mark: Option<NativeBuffer<W>>,
    pending: Option<Arc<OwnerInner<f64>>>,
    actual: [u64; 3],
}
impl<W: IndexWord> Drop for Draft<'_, W> {
    fn drop(&mut self) {
        if self.core.active == 0 {
            return;
        }
        drop_shared(RoleOp::numeric(2), &mut self.mark, &mut None);
        drop_shared(RoleOp::numeric(1), &mut self.dot, &mut None);
        drop_shared(RoleOp::numeric(0), &mut self.values, &mut self.pending);
        if self.core.release_roles(self.core.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::ContextLltAfterRollback);
        }
    }
}
fn native_err(
    req: [u128; 3],
    phase: Phase,
    role: Option<usize>,
    actual: Option<u64>,
    mut e: E,
) -> ContextSparseLltErrorV1 {
    let group = req.iter().sum();
    let r = role.map(|i| req[i]);
    e.requested_capacity = u64::try_from(r.unwrap_or(group)).ok();
    e.actual_capacity = if role.is_some() { actual } else { None };
    ContextSparseLltErrorV1::Native(ContextLltNativeErrorV1 {
        phase,
        role,
        group_requested_bytes: group,
        role_requested_bytes: r,
        role_actual_capacity_bytes: e.actual_capacity,
        ledger: e,
    })
}
fn ingress(e: SourceBindingError) -> ContextSparseLltErrorV1 {
    ContextSparseLltErrorV1::Ingress(match e {
        SourceBindingError::ForeignContext => ContextLltIngressCodeV1::ForeignContext,
        SourceBindingError::WrongJob => ContextLltIngressCodeV1::WrongJob,
        SourceBindingError::Ledger(e) => ContextLltIngressCodeV1::Ledger(e),
    })
}
fn ledger(e: E) -> ContextSparseLltErrorV1 {
    ContextSparseLltErrorV1::Ingress(ContextLltIngressCodeV1::Ledger(e))
}
impl JobBudgetV1 {
    pub fn factor_sparse_llt(
        &self,
        view: &CanonicalCscViewV1<'_>,
        plan: &PinnedSparseSymbolicPlanV1<'_>,
        cancel: &AtomicBool,
    ) -> A<(TrackedContextSparseLltFactorV1, ContextSparseLltReceiptV1)> {
        let current = self
            .retain_structure(view, cancel)
            .map_err(ContextSparseLltErrorV1::Authority)?;
        let desc = plan.descriptor();
        let source = view.descriptor();
        let mut s = self.ctx.admission(cancel).map_err(ledger)?;
        s.job(self.key).map_err(ledger)?;
        let v = view.value_pin;
        let vals = self
            .bind_source(&mut s, v.job, v.key, &v.owner.inner)
            .map_err(ingress)?;
        if v.owner.inner.id != source.value_owner
            || v.owner.inner.capacity != source.value_capacity_bytes
            || !std::ptr::eq(vals, view.values())
            || vals.len() as u64 != source.nnz
        {
            s.health = H::InvariantUnavailable;
            return Err(ledger(invariant()));
        }
        let pp = &plan.storage.source[0];
        let pr = &plan.storage.source[1];
        self.bind_source(&mut s, pp.job, pp.key, &pp.owner.inner)
            .map_err(ingress)?;
        self.bind_source(&mut s, pr.job, pr.key, &pr.owner.inner)
            .map_err(ingress)?;
        let owners = match &plan.storage.owners {
            PlanPinsV1::Compact(a) => {
                for p in a {
                    self.bind_source(&mut s, p.job, p.key, &p.owner)
                        .map_err(ingress)?;
                }
                PlanOwnersV1::Compact(std::array::from_fn(|i| Arc::clone(&a[i].owner)))
            }
            PlanPinsV1::Wide(a) => {
                for p in a {
                    self.bind_source(&mut s, p.job, p.key, &p.owner)
                        .map_err(ingress)?;
                }
                PlanOwnersV1::Wide(std::array::from_fn(|i| Arc::clone(&a[i].owner)))
            }
        };
        drop(s);
        if source.shape.rows != source.shape.cols {
            return Err(ContextSparseLltErrorV1::Ingress(
                ContextLltIngressCodeV1::NonSquare,
            ));
        }
        if source.shape.cols != desc.n {
            return Err(ContextSparseLltErrorV1::Ingress(
                ContextLltIngressCodeV1::ShapeMismatch,
            ));
        }
        if source.nnz != desc.m {
            return Err(ContextSparseLltErrorV1::Ingress(
                ContextLltIngressCodeV1::CountMismatch,
            ));
        }
        let source_owner = v.share();
        let retained_plan = TrackedSparseSymbolicPlanV1 {
            storage: TrackedPlanStorageV1 {
                source: RetainedStructureV1 {
                    shape: plan.storage.shape,
                    nnz: plan.storage.nnz,
                    ptr: pp.share(),
                    rows: pr.share(),
                },
                owners,
            },
            descriptor: desc,
        };
        let n = usize::try_from(desc.n).map_err(|_| ledger(invariant()))?;
        let f = usize::try_from(desc.f).map_err(|_| ledger(invariant()))?;
        let original = OriginalIndices::U64(plan.source_ptr());
        let original_rows = OriginalIndices::U64(plan.source_rows());
        let raw = RawWords::F64(vals);
        macro_rules! binding {
            ($p:expr,$q:expr,$lp:expr,$lr:expr,$ip:expr,$pairs:expr) => {
                NumericBinding {
                    plan: NumericPlan {
                        source_ptr: original,
                        source_rows: original_rows,
                        p: $p,
                        q: $q,
                        lptr: $lp,
                        lrows: $lr,
                        incident_ptr: $ip,
                        incident_pairs: PairRead::Flat($pairs),
                    },
                    ptr: view.col_ptr(),
                    rows: view.row_idx(),
                    raw,
                    n,
                    f,
                }
            };
        }
        let (factor, receipt, scale_bits, threshold_bits, source_digest, factor_digest) =
            match plan.arrays() {
                ContextSparseArraysV1::Compact {
                    p,
                    q,
                    lptr,
                    lrows,
                    incptr,
                    pairs,
                } => numeric::<u32>(
                    self,
                    &binding!(p, q, lptr, lrows, incptr, pairs),
                    desc,
                    cancel,
                )?,
                ContextSparseArraysV1::Wide {
                    p,
                    q,
                    lptr,
                    lrows,
                    incptr,
                    pairs,
                } => numeric::<u64>(
                    self,
                    &binding!(p, q, lptr, lrows, incptr, pairs),
                    desc,
                    cancel,
                )?,
            };
        let mut out = TrackedContextSparseLltFactorV1 {
            plan: retained_plan,
            current,
            source: source_owner,
            factor,
            descriptor: ContextSparseLltDescriptorV1 {
                n: desc.n,
                m: desc.m,
                f: desc.f,
                u: desc.u,
                width: desc.width,
                scale_bits,
                threshold_bits,
                pattern_digest: desc.pattern_digest,
                plan_digest: desc.plan_digest,
                source_digest,
                factor_digest,
                owner_ids: [Key {
                    slot: 0,
                    generation: 0,
                }; 12],
                capacity_bytes: [0; 12],
                distinct_backing_bytes: 0,
            },
        };
        let members = out.members();
        let ids = members.map(PinSetMember::id);
        let caps = members.map(PinSetMember::capacity);
        let mut total = 0;
        for (i, a) in members.iter().enumerate() {
            if !members[..i].iter().any(|b| a.same(*b)) {
                total += a.capacity() as u128;
            }
        }
        out.descriptor.owner_ids = ids;
        out.descriptor.capacity_bytes = caps;
        out.descriptor.distinct_backing_bytes = total;
        Ok((out, receipt))
    }
    pub fn pin_sparse_llt<'j>(
        &'j self,
        factor: &TrackedContextSparseLltFactorV1,
        cancel: &AtomicBool,
    ) -> Result<PinnedContextSparseLltFactorV1<'j>, plan_native::PinPlanErrorV1> {
        let role = plan_native::ROLES;
        use plan_native::PinRoleV1::*;
        let roles = [
            role[0],
            role[1],
            role[2],
            role[3],
            role[4],
            role[5],
            role[6],
            role[7],
            CurrentPtr,
            CurrentRows,
            CurrentValues,
            FactorValues,
        ];
        let keys = self.pin_fixed(factor.members(), roles, cancel)?;
        #[cfg(test)]
        checkpoint(TestPoint::PlanPinAfterCommit);
        let [a, b, c, d, e, f, g, h, i, j, k, l] = keys;
        Ok(PinnedContextSparseLltFactorV1 {
            plan: PinnedSparseSymbolicPlanV1 {
                storage: self.materialize_plan_pins(&factor.plan.storage, [a, b, c, d, e, f, g, h]),
                descriptor: factor.plan.descriptor,
            },
            current: [
                PinnedU64V1 {
                    job: self,
                    key: i,
                    owner: factor.current.ptr.clone(),
                },
                PinnedU64V1 {
                    job: self,
                    key: j,
                    owner: factor.current.rows.clone(),
                },
            ],
            source: PinnedF64V1 {
                job: self,
                key: k,
                owner: factor.source.clone(),
            },
            factor: PinnedF64V1 {
                job: self,
                key: l,
                owner: factor.factor.clone(),
            },
            descriptor: factor.descriptor,
        })
    }
}
impl TrackedContextSparseLltFactorV1 {
    fn members(&self) -> [PinSetMember<'_>; 12] {
        let [a, b, c, d, e, f, g, h] = self.plan.storage.members();
        [
            a,
            b,
            c,
            d,
            e,
            f,
            g,
            h,
            PinSetMember::U64(&self.current.ptr.inner),
            PinSetMember::U64(&self.current.rows.inner),
            PinSetMember::F64(&self.source.inner),
            PinSetMember::F64(&self.factor.inner),
        ]
    }
}
fn hash(h: &mut StreamSha, data: &[u8], c: &mut Meter<'_, '_>) -> A<()> {
    c.extra()?;
    h.update(data).ok_or_else(|| c.identity().into())
}
fn hash_raw(h: &mut StreamSha, raw: RawWords<'_>, len: usize, c: &mut Meter<'_, '_>) -> A<()> {
    for i in 0..len {
        c.extra()?;
        h.update(&raw.bits(i).to_le_bytes())
            .ok_or_else(|| c.identity())?;
    }
    Ok(())
}
fn init<T: NativeElement>(
    b: &mut Option<NativeBuffer<T>>,
    role: usize,
    n: u64,
    value: T,
    g: G,
    c: &mut Meter<'_, '_>,
) -> A<()> {
    let v = b.as_mut().expect("accepted role").get_mut();
    for i in 0..n {
        c.charge(
            g,
            Co {
                word: Some(i),
                ..Co::default()
            },
        )?;
        if v.len() >= v.capacity() {
            return Err(c.identity().into());
        }
        #[cfg(test)]
        checkpoint(TestPoint::ContextLltBeforeWrite {
            role,
            offset: i,
            elements: 1,
            work: 1,
        });
        v.push(value);
        #[cfg(test)]
        checkpoint(TestPoint::ContextLltAfterWrite {
            role,
            offset: i,
            elements: 1,
            work: 1,
        });
        c.initialized[role] += 1;
    }
    Ok(())
}
#[allow(clippy::type_complexity)]
fn numeric<W: IndexWord + CoreWord>(
    job: &JobBudgetV1,
    b: &NumericBinding<'_, W>,
    desc: ContextSparseSymbolicDescriptorV1,
    cancel: &AtomicBool,
) -> A<(
    TrackedF64V1,
    ContextSparseLltReceiptV1,
    u64,
    u64,
    [u8; 32],
    [u8; 32],
)> {
    let mut c = Meter::new(job, cancel);
    c.begin(Ph::Admission)?;
    let n = desc.n;
    let m = desc.m;
    let f = desc.f;
    let u = desc.u;
    if n == 0
        || m < n
        || !(m - n).is_multiple_of(2)
        || f < n + (m - n) / 2
        || u < u128::from(f - n)
        || u > u128::from(f - n) * u128::from(f - n + 1) / 2
    {
        return Err(c.identity().into());
    }
    // SHA-256 encodes bit length in u64; refuse before streaming either domain.
    let source_bytes = b"nv-context-sparse-llt-source-v1\0".len() as u128 + 32 + 16 + 8 * m as u128;
    let factor_bytes =
        b"nv-context-sparse-llt-factor-v1\0".len() as u128 + 64 + 24 + 16 + 16 + 8 * f as u128;
    if source_bytes > u64::MAX as u128 / 8 || factor_bytes > u64::MAX as u128 / 8 {
        return Err(c
            .err(ContextLltCoreCodeV1::Numerical(
                "R_A04_SPLLT_RESOURCE_OVERFLOW",
            ))
            .into());
    }
    kernel::rebind(b, &mut c)?;
    let (scale, eps) = kernel::original_symmetry(b, &mut c)?;
    c.begin(Ph::HashSource)?;
    let mut h = StreamSha::new();
    hash(&mut h, b"nv-context-sparse-llt-source-v1\0", &mut c)?;
    hash(&mut h, &desc.plan_digest, &mut c)?;
    hash(&mut h, &n.to_le_bytes(), &mut c)?;
    hash(&mut h, &m.to_le_bytes(), &mut c)?;
    hash_raw(&mut h, b.raw, b.rows.len(), &mut c)?;
    c.extra()?;
    let source_digest = h.finish();
    c.begin(Ph::Numeric)?;
    let lengths = [f, n, n];
    let req = [
        8 * f as u128,
        8 * n as u128,
        size_of::<W>() as u128 * n as u128,
    ];
    let floor = 1_u128
        + 3
        + f as u128
        + 2 * n as u128
        + n as u128
        + f as u128
        + m as u128
        + (u128::from(m) + u128::from(n)) / 2
        + u128::from(f - n)
        + u
        + f as u128
        + n as u128
        + u128::from(f - n);
    c.barrier(floor)?;
    c.extra()?;
    let table = if size_of::<W>() == 4 {
        &TABLE_C
    } else {
        &TABLE_W
    };
    let mut d = Draft::<W> {
        core: PhaseReservation::new(job, table),
        values: None,
        dot: None,
        mark: None,
        pending: None,
        actual: [0; 3],
    };
    d.core
        .admit_stage::<3, 1>(
            [0, 1, 2],
            lengths,
            c.work.additional_needed(floor - 1),
            cancel,
        )
        .map_err(|e| native_err(req, e.phase, e.role, None, e.error))?;
    #[cfg(test)]
    checkpoint(TestPoint::ContextLltAfterReservation);
    macro_rules! alloc {
        ($r:literal,$field:ident) => {{
            c.extra()?;
            let (_, actual) = allocate_shared(&d.core, RoleOp::numeric($r), &mut d.$field, cancel)
                .map_err(|e| native_err(req, e.phase, Some($r), e.actual, e.error))?;
            d.actual[$r] = actual;
        }};
    }
    alloc!(0, values);
    alloc!(1, dot);
    alloc!(2, mark);
    init(&mut d.values, 0, f, 0.0, G::InitValue, &mut c)?;
    init(&mut d.dot, 1, n, 0.0, G::InitDot, &mut c)?;
    init(&mut d.mark, 2, n, W::SENT, G::InitMark, &mut c)?;
    kernel::columns(
        b,
        scale,
        eps,
        d.values.as_mut().unwrap().get_mut(),
        d.dot.as_mut().unwrap().get_mut(),
        d.mark.as_mut().unwrap().get_mut(),
        &mut c,
    )?;
    use NumericCounterV1 as N;
    let d_count = (f - n) as u128;
    let half = (m as u128 + n as u128) / 2;
    let want = [
        (N::RebindPtrCompleted, n as u128 + 1),
        (N::RebindRowCompleted, m as u128),
        (N::RawWordsChecked, m as u128),
        (N::OriginalDiagonalsChecked, n as u128),
        (N::MirrorComparisonsCompleted, (m - n) as u128 / 2),
        (N::ScaleWordsCompleted, m as u128),
        (N::SlotsPrepared, f as u128),
        (N::SourceMapsCompleted, m as u128),
        (N::NormalizationAttempts, half),
        (N::NormalizationCompleted, half),
        (N::IncidentReadsCompleted, d_count),
        (N::ProductAttempts, u),
        (N::ProductsCompleted, u),
        (N::DotAddAttempts, u),
        (N::DotAddsCompleted, u),
        (N::UpdatesCompleted, u),
        (N::SubtractAttempts, f as u128),
        (N::SubtractsCompleted, f as u128),
        (N::DiagonalChecks, n as u128),
        (N::RatioAttempts, n as u128),
        (N::RatiosCompleted, n as u128),
        (N::SqrtAttempts, n as u128),
        (N::SqrtsCompleted, n as u128),
        (N::PivotsCompleted, n as u128),
        (N::DivideAttempts, d_count),
        (N::DividesCompleted, d_count),
        (N::SlotsWritten, f as u128),
        (N::ColumnsCompleted, n as u128),
    ];
    if c.initialized != lengths || want.iter().any(|&(i, v)| c.completed[i as usize] != v) {
        return Err(c.identity().into());
    }
    macro_rules! release {
        ($r:literal,$field:ident) => {{
            c.extra()?;
            release_scratch_shared(
                &mut d.core,
                RoleOp::numeric($r),
                &mut d.$field,
                Some(d.actual[$r]),
                cancel,
            )
            .map_err(|e| native_err(req, e.phase, Some($r), e.actual, e.error))?;
        }};
    }
    release!(1, dot);
    release!(2, mark);
    c.begin(Ph::HashFactor)?;
    let mut h = StreamSha::new();
    hash(&mut h, b"nv-context-sparse-llt-factor-v1\0", &mut c)?;
    hash(&mut h, &desc.plan_digest, &mut c)?;
    hash(&mut h, &source_digest, &mut c)?;
    for x in [n, m, f] {
        hash(&mut h, &x.to_le_bytes(), &mut c)?;
    }
    hash(&mut h, &u.to_le_bytes(), &mut c)?;
    hash(&mut h, &scale.to_bits().to_le_bytes(), &mut c)?;
    hash(&mut h, &eps.to_bits().to_le_bytes(), &mut c)?;
    hash_raw(
        &mut h,
        RawWords::F64(d.values.as_ref().unwrap().0.as_deref().unwrap()),
        b.f,
        &mut c,
    )?;
    c.extra()?;
    let factor_digest = h.finish();
    c.begin(Ph::BeforePublish)?;
    c.extra()?;
    c.barrier(0)?;
    prepare_shared(
        &d.core,
        RoleOp::numeric(0),
        &mut d.values,
        &mut d.pending,
        Some(d.actual[0]),
        cancel,
    )
    .map_err(|e| native_err(req, e.phase, Some(0), e.actual, e.error))?;
    c.begin(Ph::Commit)?;
    c.extra()?;
    let completed = c.completed;
    let initialized = c.initialized;
    let work = c.seal()?;
    let receipt = ContextSparseLltReceiptV1 {
        work,
        completed,
        initialized,
        lengths,
        requested_bytes: req,
        actual_capacity_bytes: d.actual,
    };
    #[cfg(test)]
    checkpoint(TestPoint::ContextLltBeforeCommit);
    let p = d
        .pending
        .as_mut()
        .and_then(Arc::get_mut)
        .ok_or_else(|| native_err(req, Phase::Commit, None, None, latch_invariant(job)))?;
    let [key] = d
        .core
        .commit_set([PendingCommitMember::from_unique(0, p)], cancel)
        .map_err(|e| native_err(req, Phase::Commit, None, None, e))?;
    #[cfg(test)]
    checkpoint(TestPoint::ContextLltAfterCommit);
    let pin = PinnedF64V1 {
        job,
        key,
        owner: TrackedF64V1 {
            inner: d.pending.take().expect("committed"),
        },
    };
    let factor = pin.share();
    drop(pin);
    Ok((
        factor,
        receipt,
        scale.to_bits(),
        eps.to_bits(),
        source_digest,
        factor_digest,
    ))
}
// Conservative fixed logical metadata roles. Native numeric payload and owner
// shells independently charged, no claim of actual stack or RSS.
const fn factor_roles<W: IndexWord + CoreWord>() -> [usize; 4] {
    let outer = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<NativeCscDescriptorV1>()
        + size_of::<TrackedSparseSymbolicPlanV1>()
        + size_of::<RetainedStructureV1>()
        + size_of::<TrackedF64V1>()
        + size_of::<ContextSparseSymbolicDescriptorV1>()
        + size_of::<NumericBinding<'static, W>>()
        + size_of::<ContextSparseLltErrorV1>()
        + size_of::<[usize; 32]>();
    let live = outer
        + size_of::<Draft<'static, W>>()
        + size_of::<Meter<'static, 'static>>()
        + size_of::<ContextLltCoreErrorV1>()
        + size_of::<[u128; 3]>()
        + size_of::<[u64; 3]>();
    let native = live
        + 2 * size_of::<JobEntry>()
        + size_of::<ResolvedResourcePolicyV1>()
        + size_of::<RoleFailure>()
        + size_of::<StageFailure>()
        + size_of::<[Key; 3]>() * 3
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<ReservationEntry>()
        + size_of::<[usize; 24]>();
    let arithmetic = live
        + size_of::<[(NumericCounterV1, u128); 28]>()
        + size_of::<Co>() * 2
        + size_of::<[usize; 24]>();
    let hash = live + size_of::<StreamSha>() + size_of::<[u8; 64]>() + size_of::<[usize; 16]>();
    let commit = outer
        + size_of::<Draft<'static, W>>()
        + size_of::<ContextSparseLltReceiptV1>()
        + size_of::<ContextSparseLltDescriptorV1>()
        + size_of::<TrackedContextSparseLltFactorV1>()
        + size_of::<PendingCommitMember<'static>>()
        + size_of::<CommitKeyRecord>()
        + size_of::<JobEntry>()
        + size_of::<RoleRecord>()
        + size_of::<[usize; 24]>();
    [native, arithmetic, hash, commit]
}
pub const CONTEXT_LLT_METADATA_ROLES_V2: [usize; 4] = factor_roles::<u64>();
const _: () = {
    let a = factor_roles::<u32>();
    let b = factor_roles::<u64>();
    let mut i = 0;
    while i < 4 {
        assert!(a[i] <= SHELL_BYTES as usize && b[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

#[cfg(test)]
#[path = "context_factor_resource_r.rs"]
mod resource_r;
