//! Actual scoped CSC symbolic analysis using one shared traversal and staged native owners.
#![allow(clippy::result_large_err)]
pub use super::super::plan_native::{PinPlanErrorV1, PlanAuthorityErrorV1};
use super::super::plan_native::{
    PinnedPlanStorageV1, PlanOwnersV1, PlanPinsV1, TrackedPlanStorageV1,
};
use super::super::work_prepay::WorkPrepayReceiptV1;
pub use super::SymbolicGroupWidthV1 as ContextSparseIndexWidthV1;
use super::*;
use crate::content_digest::StreamSha;
use crate::runtime_foundation::host::sparse_symbolic_v1::{
    SymbolicPhaseV1 as Ph,
    context_prepay_meter::{ContextMeterErrorV1, ContextPrepayMeterV1 as Meter},
    shared_kernel as core,
};
use core::{CoreMeter, IndexWord as CoreWord};
#[derive(Clone, Copy)]
pub enum ContextSparseOrderV1<'a> {
    Natural,
    Provided(&'a PinnedU64V1<'a>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSparseOrderKindV1 {
    Natural,
    Provided,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSparseIngressCodeV1 {
    NonSquare,
    PermutationLength,
    ForeignContext,
    WrongJob,
    Ledger(E),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSparseSymbolicErrorV1 {
    Authority(PlanAuthorityErrorV1),
    Ingress(ContextSparseIngressCodeV1),
    Native(SymbolicGroupErrorV1),
    Core(ContextMeterErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextSparseSymbolicDescriptorV1 {
    pub n: u64,
    pub m: u64,
    pub f: u64,
    pub u: u128,
    pub width: ContextSparseIndexWidthV1,
    pub order: ContextSparseOrderKindV1,
    pub pattern_digest: [u8; 32],
    pub plan_digest: [u8; 32],
    pub owner_ids: [ResourceOwnerIdV1; 8],
    pub capacity_bytes: [u64; 8],
    pub distinct_backing_bytes: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextSparseSymbolicReceiptV1 {
    pub work: WorkPrepayReceiptV1,
    pub completed: [u64; 11],
    pub lengths: [u64; 10],
    pub stage_requested_bytes: [u128; 4],
    pub actual_capacity_bytes: [u64; 10],
}
#[derive(Clone)]
pub struct TrackedSparseSymbolicPlanV1 {
    pub(super) storage: TrackedPlanStorageV1,
    pub(super) descriptor: ContextSparseSymbolicDescriptorV1,
}
pub struct PinnedSparseSymbolicPlanV1<'j> {
    pub(super) storage: PinnedPlanStorageV1<'j>,
    pub(super) descriptor: ContextSparseSymbolicDescriptorV1,
}
pub enum ContextSparseArraysV1<'a> {
    Compact {
        p: &'a [u32],
        q: &'a [u32],
        lptr: &'a [u32],
        lrows: &'a [u32],
        incptr: &'a [u32],
        pairs: &'a [u32],
    },
    Wide {
        p: &'a [u64],
        q: &'a [u64],
        lptr: &'a [u64],
        lrows: &'a [u64],
        incptr: &'a [u64],
        pairs: &'a [u64],
    },
}
impl TrackedSparseSymbolicPlanV1 {
    pub fn descriptor(&self) -> ContextSparseSymbolicDescriptorV1 {
        self.descriptor
    }
}
impl PinnedSparseSymbolicPlanV1<'_> {
    pub fn descriptor(&self) -> ContextSparseSymbolicDescriptorV1 {
        self.descriptor
    }
    pub fn source_ptr(&self) -> &[u64] {
        self.storage.source[0].as_slice()
    }
    pub fn source_rows(&self) -> &[u64] {
        self.storage.source[1].as_slice()
    }
    pub fn arrays(&self) -> ContextSparseArraysV1<'_> {
        match &self.storage.owners {
            PlanPinsV1::Compact(a) => ContextSparseArraysV1::Compact {
                p: a[0].as_slice(),
                q: a[1].as_slice(),
                lptr: a[2].as_slice(),
                lrows: a[3].as_slice(),
                incptr: a[4].as_slice(),
                pairs: a[5].as_slice(),
            },
            PlanPinsV1::Wide(a) => ContextSparseArraysV1::Wide {
                p: a[0].as_slice(),
                q: a[1].as_slice(),
                lptr: a[2].as_slice(),
                lrows: a[3].as_slice(),
                incptr: a[4].as_slice(),
                pairs: a[5].as_slice(),
            },
        }
    }
}
type A<T> = Result<T, ContextSparseSymbolicErrorV1>;
impl From<ContextMeterErrorV1> for ContextSparseSymbolicErrorV1 {
    fn from(e: ContextMeterErrorV1) -> Self {
        Self::Core(e)
    }
}
fn native_err(
    width: Width,
    lengths: &[u64; 10],
    stage: Stage,
    phase: Phase,
    role: Option<usize>,
    actual: Option<u64>,
    mut e: E,
) -> ContextSparseSymbolicErrorV1 {
    let w = width.primitive().width();
    let roles: &[usize] = match stage {
        Stage::Tree => &[0, 1, 2, 3],
        Stage::Count => &[4, 5],
        Stage::Emit => &[6, 7],
        Stage::Incidence => &[8, 9],
        Stage::Commit => &FINAL_IDS,
    };
    let group = roles.iter().map(|&r| lengths[r] as u128 * w).sum();
    let req = role.map(|r| lengths[r] as u128 * w);
    e.requested_capacity = u64::try_from(req.unwrap_or(group)).ok();
    e.actual_capacity = if role.is_some() { actual } else { None };
    ContextSparseSymbolicErrorV1::Native(SymbolicGroupErrorV1 {
        stage,
        phase,
        role: role.map(|r| SymbolicRoleV1::ALL[r]),
        group_requested_bytes: group,
        role_requested_bytes: req,
        role_actual_capacity_bytes: e.actual_capacity,
        ledger: e,
    })
}
struct Words<'a, W> {
    v: &'a mut Vec<W>,
    limit: usize,
    #[cfg(test)]
    role: SymbolicRoleV1,
}
impl<W: CoreWord> core::AppendWords<W> for Words<'_, W> {
    fn words(&self) -> &[W] {
        self.v
    }
    fn words_mut(&mut self) -> &mut [W] {
        self.v
    }
    fn append(&mut self, v: W) -> bool {
        if self.v.len() >= self.limit || self.v.len() >= self.v.capacity() {
            return false;
        }
        #[cfg(test)]
        let index = self.v.len() as u64;
        #[cfg(test)]
        checkpoint(TestPoint::ContextSymbolicBeforeAppend {
            role: self.role,
            index,
            elements: 1,
        });
        self.v.push(v);
        #[cfg(test)]
        checkpoint(TestPoint::ContextSymbolicAfterAppend {
            role: self.role,
            index,
            elements: 1,
        });
        true
    }
}
impl<W: CoreWord> core::PairStore<W> for Words<'_, W> {
    fn len_pairs(&self) -> usize {
        self.v.len() / 2
    }
    fn append_pair(&mut self, p: [W; 2]) -> bool {
        if self.limit - self.v.len() < 2 || self.v.capacity() - self.v.len() < 2 {
            return false;
        }
        #[cfg(test)]
        let index = self.v.len() as u64;
        #[cfg(test)]
        checkpoint(TestPoint::ContextSymbolicBeforeAppend {
            role: self.role,
            index,
            elements: 2,
        });
        self.v.extend_from_slice(&p);
        #[cfg(test)]
        checkpoint(TestPoint::ContextSymbolicAfterAppend {
            role: self.role,
            index,
            elements: 2,
        });
        true
    }
    fn set_pair(&mut self, i: usize, p: [W; 2]) {
        #[cfg(test)]
        checkpoint(TestPoint::ContextSymbolicBeforeAppend {
            role: self.role,
            index: 2 * i as u64,
            elements: 2,
        });
        self.v[2 * i..2 * i + 2].copy_from_slice(&p);
        #[cfg(test)]
        checkpoint(TestPoint::ContextSymbolicAfterAppend {
            role: self.role,
            index: 2 * i as u64,
            elements: 2,
        });
    }
    fn pair(&self, i: usize) -> [W; 2] {
        [self.v[2 * i], self.v[2 * i + 1]]
    }
}
fn words<W: NativeElement>(
    b: &mut Option<NativeBuffer<W>>,
    len: u64,
    _role: usize,
) -> Words<'_, W> {
    Words {
        v: b.as_mut().expect("accepted role").get_mut(),
        limit: usize::try_from(len).expect("admitted length"),
        #[cfg(test)]
        role: SymbolicRoleV1::ALL[_role],
    }
}
fn read<W: NativeElement>(b: &Option<NativeBuffer<W>>) -> &[W] {
    b.as_ref()
        .expect("accepted role")
        .0
        .as_deref()
        .expect("live buffer")
}
fn mut_words<W: NativeElement>(b: &mut Option<NativeBuffer<W>>) -> &mut [W] {
    b.as_mut().expect("accepted role").get_mut()
}
fn stage<W: IndexWord + CoreWord, const R: usize, const F: usize>(
    d: &mut SymbolicDraft<'_, W>,
    meter: &mut Meter<'_, '_, W>,
    phase: Stage,
    roles: [usize; R],
    lengths: &[u64; 10],
    cancel: &AtomicBool,
) -> A<()> {
    meter.charge_extra(1)?;
    let lens = roles.map(|r| lengths[r]);
    let floor = R as u128
        + roles
            .iter()
            .map(|&r| {
                if r == 9 {
                    lengths[r] as u128 / 2
                } else {
                    lengths[r] as u128
                }
            })
            .sum::<u128>();
    meter.barrier(floor)?;
    let width = d.width;
    d.core
        .admit_stage::<{ R }, F>(roles, lens, meter.additional_needed(floor), cancel)
        .map_err(|e| native_err(width, lengths, phase, e.phase, e.role, None, e.error))?;
    #[cfg(test)]
    checkpoint(TestPoint::SymbolicAfterStageReservation { stage: phase });
    for r in roles {
        meter.charge_extra(1)?;
        let (_, bytes) =
            allocate_shared(&d.core, RoleOp::symbolic(phase, r), &mut d.raw[r], cancel).map_err(
                |e| native_err(width, lengths, phase, e.phase, Some(r), e.actual, e.error),
            )?;
        d.actual[r] = bytes;
    }
    Ok(())
}
fn release<W: IndexWord + CoreWord>(
    d: &mut SymbolicDraft<'_, W>,
    meter: &mut Meter<'_, '_, W>,
    stage: Stage,
    r: usize,
    lengths: &[u64; 10],
    cancel: &AtomicBool,
) -> A<()> {
    meter.charge_extra(1)?;
    release_scratch_shared(
        &mut d.core,
        RoleOp::symbolic(stage, r),
        &mut d.raw[r],
        Some(d.actual[r]),
        cancel,
    )
    .map_err(|e| native_err(d.width, lengths, stage, e.phase, Some(r), e.actual, e.error))
}
fn hash_update<W: CoreWord>(h: &mut StreamSha, x: &[u8], meter: &mut Meter<'_, '_, W>) -> A<()> {
    meter.charge_extra(1)?;
    h.update(x).ok_or_else(|| meter.overflow().into())
}
fn hash_words<W: CoreWord, T: CoreWord>(
    h: &mut StreamSha,
    a: &[T],
    _phase: Ph,
    meter: &mut Meter<'_, '_, W>,
) -> A<()> {
    let mut i = 0;
    while i < a.len() {
        meter.charge_extra(1)?;
        #[cfg(test)]
        checkpoint(TestPoint::ContextSymbolicBeforeHashWord {
            phase: _phase,
            index: i as u64,
        });
        let b = a[i].to_u64().to_le_bytes();
        h.update(&b[..size_of::<T>()])
            .ok_or_else(|| meter.overflow())?;
        i += 1;
    }
    Ok(())
}
fn hash_finish<W: CoreWord>(h: StreamSha, meter: &mut Meter<'_, '_, W>) -> A<[u8; 32]> {
    meter.charge_extra(1)?;
    Ok(h.finish())
}
impl JobBudgetV1 {
    pub fn analyze_sparse_symbolic(
        &self,
        view: &CanonicalCscViewV1<'_>,
        order: ContextSparseOrderV1<'_>,
        width: ContextSparseIndexWidthV1,
        max_fill: Option<u64>,
        max_updates: Option<u128>,
        cancel: &AtomicBool,
    ) -> A<(TrackedSparseSymbolicPlanV1, ContextSparseSymbolicReceiptV1)> {
        let source = self
            .retain_structure(view, cancel)
            .map_err(ContextSparseSymbolicErrorV1::Authority)?;
        let desc = view.descriptor();
        if desc.shape.rows != desc.shape.cols {
            return Err(ContextSparseSymbolicErrorV1::Ingress(
                ContextSparseIngressCodeV1::NonSquare,
            ));
        }
        let (core_order, kind) = match order {
            ContextSparseOrderV1::Natural => {
                (core::Order::Natural, ContextSparseOrderKindV1::Natural)
            }
            ContextSparseOrderV1::Provided(p) => {
                let mut s = self.ctx.admission(cancel).map_err(|e| {
                    ContextSparseSymbolicErrorV1::Ingress(ContextSparseIngressCodeV1::Ledger(e))
                })?;
                s.job(self.key).map_err(|e| {
                    ContextSparseSymbolicErrorV1::Ingress(ContextSparseIngressCodeV1::Ledger(e))
                })?;
                let v = self
                    .bind_source(&mut s, p.job, p.key, &p.owner.inner)
                    .map_err(|e| {
                        ContextSparseSymbolicErrorV1::Ingress(match e {
                            SourceBindingError::Ledger(e) => ContextSparseIngressCodeV1::Ledger(e),
                            SourceBindingError::ForeignContext => {
                                ContextSparseIngressCodeV1::ForeignContext
                            }
                            SourceBindingError::WrongJob => ContextSparseIngressCodeV1::WrongJob,
                        })
                    })?;
                if v.len() as u64 != desc.shape.cols {
                    return Err(ContextSparseSymbolicErrorV1::Ingress(
                        ContextSparseIngressCodeV1::PermutationLength,
                    ));
                }
                (core::Order::U64(v), ContextSparseOrderKindV1::Provided)
            }
        };
        let input = core::Structure {
            ptr: view.col_ptr(),
            rows: view.row_idx(),
        };
        let n = desc.shape.cols;
        let m = desc.nnz;
        let (owners, receipt, f, u, pattern_digest, plan_digest) = match width {
            Width::CompactU32 => {
                let (a, r, f, u, p, h) = analyze::<u32>(
                    self,
                    input,
                    core_order,
                    kind,
                    width,
                    n,
                    m,
                    max_fill,
                    max_updates,
                    cancel,
                )?;
                (PlanOwnersV1::Compact(a), r, f, u, p, h)
            }
            Width::WideU64 => {
                let (a, r, f, u, p, h) = analyze::<u64>(
                    self,
                    input,
                    core_order,
                    kind,
                    width,
                    n,
                    m,
                    max_fill,
                    max_updates,
                    cancel,
                )?;
                (PlanOwnersV1::Wide(a), r, f, u, p, h)
            }
        };
        let storage = TrackedPlanStorageV1 { source, owners };
        let owner_ids = storage.owner_ids();
        let capacity_bytes = [
            desc.ptr_capacity_bytes,
            desc.row_capacity_bytes,
            receipt.actual_capacity_bytes[0],
            receipt.actual_capacity_bytes[1],
            receipt.actual_capacity_bytes[6],
            receipt.actual_capacity_bytes[7],
            receipt.actual_capacity_bytes[8],
            receipt.actual_capacity_bytes[9],
        ];
        let descriptor = ContextSparseSymbolicDescriptorV1 {
            n,
            m,
            f,
            u,
            width,
            order: kind,
            pattern_digest,
            plan_digest,
            owner_ids,
            capacity_bytes,
            distinct_backing_bytes: storage.distinct_backing_bytes(),
        };
        Ok((
            TrackedSparseSymbolicPlanV1 {
                storage,
                descriptor,
            },
            receipt,
        ))
    }
    pub fn pin_sparse_symbolic<'j>(
        &'j self,
        plan: &TrackedSparseSymbolicPlanV1,
        cancel: &AtomicBool,
    ) -> Result<PinnedSparseSymbolicPlanV1<'j>, PinPlanErrorV1> {
        Ok(PinnedSparseSymbolicPlanV1 {
            storage: self.pin_plan_storage(&plan.storage, cancel)?,
            descriptor: plan.descriptor,
        })
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn analyze<W: IndexWord + CoreWord>(
    job: &JobBudgetV1,
    input: core::Structure<'_>,
    order: core::Order<'_>,
    kind: ContextSparseOrderKindV1,
    width: Width,
    n: u64,
    m: u64,
    max_fill: Option<u64>,
    max_updates: Option<u128>,
    cancel: &AtomicBool,
) -> A<(
    [Arc<OwnerInner<W>>; 6],
    ContextSparseSymbolicReceiptV1,
    u64,
    u128,
    [u8; 32],
    [u8; 32],
)> {
    let mut meter = Meter::<W>::new(job, cancel, n, max_fill.unwrap_or(u64::MAX), max_updates)?;
    let nu = usize::try_from(n).map_err(|_| meter.overflow())?;
    let mut d = SymbolicDraft::<W>::new(job, width);
    let mut lengths = [n, n, n, n, n, n, 0, 0, 0, 0];
    core::symmetry(input, nu, &mut meter)?;
    meter.begin(Ph::Permutation)?;
    stage::<W, 4, 2>(
        &mut d,
        &mut meter,
        Stage::Tree,
        [0, 1, 2, 3],
        &lengths,
        cancel,
    )?;
    {
        let [p, q, parent, ancestor, ..] = &mut d.raw;
        core::permutation(
            order,
            nu,
            &mut words(p, n, 0),
            &mut words(q, n, 1),
            &mut meter,
        )?;
        meter.begin(Ph::Tree)?;
        core::tree(
            input,
            read(p),
            read(q),
            &mut words(parent, n, 2),
            &mut words(ancestor, n, 3),
            &mut meter,
        )?;
    }
    release(&mut d, &mut meter, Stage::Tree, 3, &lengths, cancel)?;
    meter.begin(Ph::Count)?;
    stage::<W, 2, 0>(&mut d, &mut meter, Stage::Count, [4, 5], &lengths, cancel)?;
    let u = {
        let [p, q, parent, _, mark, count, ..] = &mut d.raw;
        core::count(
            input,
            read(p),
            read(q),
            read(parent),
            &mut words(mark, n, 4),
            &mut words(count, n, 5),
            &mut meter,
        )?
    };
    let f = meter.receipt().fill;
    if u != meter.receipt().updates {
        return Err(meter.identity().into());
    }
    let off = f - n;
    let fu = usize::try_from(f).map_err(|_| meter.overflow())?;
    let ou = usize::try_from(off).map_err(|_| meter.overflow())?;
    lengths[6] = n + 1;
    lengths[7] = f;
    lengths[8] = n + 1;
    lengths[9] = off.checked_mul(2).ok_or_else(|| meter.overflow())?;
    meter.begin(Ph::Emit)?;
    stage::<W, 2, 2>(&mut d, &mut meter, Stage::Emit, [6, 7], &lengths, cancel)?;
    {
        let [p, q, parent, _, mark, count, lp, lr, ..] = &mut d.raw;
        core::emit_prefix_diag(
            nu,
            fu,
            &mut words(lp, n + 1, 6),
            &mut words(lr, f, 7),
            mut_words(mark),
            mut_words(count),
            &mut meter,
        )?;
        core::emit_reach_finish(
            input,
            read(p),
            read(q),
            read(parent),
            mut_words(mark),
            mut_words(count),
            read(lp),
            mut_words(lr),
            &mut meter,
        )?;
    }
    release(&mut d, &mut meter, Stage::Emit, 2, &lengths, cancel)?;
    release(&mut d, &mut meter, Stage::Emit, 4, &lengths, cancel)?;
    core::l_verify(read(&d.raw[6]), read(&d.raw[7]), nu, &mut meter)?;
    meter.begin(Ph::Incidence)?;
    stage::<W, 2, 2>(
        &mut d,
        &mut meter,
        Stage::Incidence,
        [8, 9],
        &lengths,
        cancel,
    )?;
    {
        let [_, _, _, _, _, count, lp, lr, ip, ir] = &mut d.raw;
        core::incidence_count(read(lp), read(lr), mut_words(count), &mut meter)?;
        core::incidence_prefix(&mut words(ip, n + 1, 8), read(count), ou, &mut meter)?;
        core::incidence_emit_verify(
            read(lp),
            read(lr),
            read(ip),
            &mut words(ir, lengths[9], 9),
            mut_words(count),
            ou,
            &mut meter,
        )?;
    }
    release(&mut d, &mut meter, Stage::Incidence, 5, &lengths, cancel)?;
    meter.begin(Ph::HashPattern)?;
    let pattern_bytes =
        b"nv-context-sparse-pattern-v1\0".len() as u128 + 16 + 8 * (n as u128 + 1 + m as u128);
    let plan_bytes = b"nv-context-sparse-llt-plan-v1\0".len() as u128
        + 2
        + 24
        + 16
        + 32
        + size_of::<W>() as u128 * (2 * n as u128 + 2 + 3 * f as u128);
    if pattern_bytes > u64::MAX as u128 / 8 || plan_bytes > u64::MAX as u128 / 8 {
        return Err(meter.overflow().into());
    }
    meter.barrier(n as u128 + 1 + m as u128 + 4)?;
    let mut h = StreamSha::new();
    hash_update(&mut h, b"nv-context-sparse-pattern-v1\0", &mut meter)?;
    hash_update(&mut h, &n.to_le_bytes(), &mut meter)?;
    hash_update(&mut h, &m.to_le_bytes(), &mut meter)?;
    hash_words(&mut h, input.ptr, Ph::HashPattern, &mut meter)?;
    hash_words(&mut h, input.rows, Ph::HashPattern, &mut meter)?;
    let pattern = hash_finish(h, &mut meter)?;
    meter.begin(Ph::HashPlan)?;
    meter.barrier(2 * n as u128 + 2 + 3 * f as u128 + 8)?;
    let mut h = StreamSha::new();
    hash_update(&mut h, b"nv-context-sparse-llt-plan-v1\0", &mut meter)?;
    hash_update(
        &mut h,
        &[
            size_of::<W>() as u8,
            if kind == ContextSparseOrderKindV1::Natural {
                0
            } else {
                1
            },
        ],
        &mut meter,
    )?;
    for v in [n, m, f] {
        hash_update(&mut h, &v.to_le_bytes(), &mut meter)?;
    }
    hash_update(&mut h, &u.to_le_bytes(), &mut meter)?;
    hash_update(&mut h, &pattern, &mut meter)?;
    for r in FINAL_IDS {
        hash_words(&mut h, read(&d.raw[r]), Ph::HashPlan, &mut meter)?;
    }
    let digest = hash_finish(h, &mut meter)?;
    meter.begin(Ph::BeforePublish)?;
    for (i, r) in FINAL_IDS.into_iter().enumerate() {
        meter.charge_extra(1)?;
        meter.barrier(0)?;
        prepare_shared(
            &d.core,
            RoleOp::symbolic(Stage::Commit, r),
            &mut d.raw[r],
            &mut d.pending[i],
            Some(d.actual[r]),
            cancel,
        )
        .map_err(|e| {
            native_err(
                width,
                &lengths,
                Stage::Commit,
                e.phase,
                Some(r),
                e.actual,
                e.error,
            )
        })?;
    }
    meter.begin(Ph::Commit)?;
    meter.charge_extra(1)?;
    let metered = meter.seal()?;
    let w = width.primitive().width();
    let stage_requested_bytes = [
        4 * n as u128,
        2 * n as u128,
        n as u128 + 1 + f as u128,
        n as u128 + 1 + 2 * off as u128,
    ]
    .map(|v| v * w);
    let receipt = ContextSparseSymbolicReceiptV1 {
        work: metered.work,
        completed: metered.completed,
        lengths,
        stage_requested_bytes,
        actual_capacity_bytes: d.actual,
    };
    #[cfg(test)]
    checkpoint(TestPoint::SymbolicBeforeCommit);
    let pins = d
        .commit_owners(cancel)
        .map_err(|e| native_err(width, &lengths, Stage::Commit, Phase::Commit, None, None, e))?;
    let owners = std::array::from_fn(|i| Arc::clone(&pins[i].owner));
    drop(pins);
    Ok((owners, receipt, f, u, pattern, digest))
}

// Conservative logical live metadata envelope. Existing S1b role proofs already
// include the complete native draft and lock/slot/error records. Add the real
// source authority, outer descriptor/result, one actual meter, error/receipt,
// hash state and bounded traversal/pointer/length locals. This intentionally
// overprices some disjoint temporaries; it is not a physical stack/RSS bound.
const fn context_symbolic_roles<W: IndexWord + CoreWord>() -> [usize; 5] {
    let base = group_native::symbolic_roles::<W>();
    let outer = size_of::<super::super::plan_native::RetainedStructureV1>()
        + size_of::<core::Structure<'static>>()
        + size_of::<core::Order<'static>>()
        + size_of::<NativeCscDescriptorV1>()
        + size_of::<[u64; 10]>()
        + size_of::<[usize; 24]>()
        + size_of::<ContextSparseSymbolicErrorV1>()
        + size_of::<ContextSparseSymbolicDescriptorV1>();
    let meter = size_of::<Meter<'static, 'static, W>>()
        + size_of::<ContextMeterErrorV1>()
        + size_of::<WorkPrepayReceiptV1>();
    let hash = size_of::<StreamSha>() + size_of::<[u8; 64]>() + size_of::<[u128; 4]>();
    let receipt =
        size_of::<ContextSparseSymbolicReceiptV1>() + size_of::<[Arc<OwnerInner<W>>; 6]>();
    [
        base[0] + outer + meter,
        base[1] + outer + meter + hash,
        base[2] + outer + meter,
        base[3] + outer + meter + receipt,
        base[4] + outer + receipt,
    ]
}
/// Conservative role sizes included in the scalable V2 metadata shell quote.
pub const CONTEXT_SYMBOLIC_METADATA_ROLES_V2: [usize; 5] = context_symbolic_roles::<u64>();
const _: () = {
    let c = context_symbolic_roles::<u32>();
    let w = context_symbolic_roles::<u64>();
    let mut i = 0;
    while i < 5 {
        assert!(c[i] <= SHELL_BYTES as usize && w[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

#[cfg(test)]
#[path = "context_resource_r.rs"]
mod resource_r;
