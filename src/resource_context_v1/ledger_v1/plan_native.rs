//! Private structural ownership and fixed-eight atomic pin admission.
//! Prototype arrays are resource-only, never usable by numerical factor/solve.
#![allow(dead_code)] // private stage; actual symbolic kernel follows separately
#![allow(clippy::result_large_err)] // fixed allocation-free diagnostic, role-priced
use super::*;
use group_native::{
    SymbolicGroupBundleV1, SymbolicGroupErrorV1, SymbolicGroupWidthV1, SymbolicPinnedOwner,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinRoleV1 {
    SourcePtr,
    SourceRows,
    P,
    Q,
    LPtr,
    LRows,
    IncPtr,
    IncPairs,
    CurrentPtr,
    CurrentRows,
    CurrentValues,
    FactorValues,
}
pub(super) const ROLES: [PinRoleV1; 8] = [
    PinRoleV1::SourcePtr,
    PinRoleV1::SourceRows,
    PinRoleV1::P,
    PinRoleV1::Q,
    PinRoleV1::LPtr,
    PinRoleV1::LRows,
    PinRoleV1::IncPtr,
    PinRoleV1::IncPairs,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanAuthorityCodeV1 {
    Ledger(E),
    ForeignContext,
    WrongJob,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanAuthorityErrorV1 {
    pub role: Option<PinRoleV1>,
    pub code: PlanAuthorityCodeV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PlanPrototypeErrorV1 {
    Authority(PlanAuthorityErrorV1),
    Group(SymbolicGroupErrorV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PinPlanErrorV1 {
    pub role: Option<PinRoleV1>,
    pub ledger: E,
}
#[derive(Clone)]
pub(super) struct RetainedStructureV1 {
    pub(super) shape: CscShapeV1,
    pub(super) nnz: u64,
    pub(super) ptr: TrackedU64V1,
    pub(super) rows: TrackedU64V1,
}
#[derive(Clone)]
pub(super) enum PlanOwnersV1 {
    Compact([Arc<OwnerInner<u32>>; 6]),
    Wide([Arc<OwnerInner<u64>>; 6]),
}
#[derive(Clone)]
pub(super) struct TrackedPlanStorageV1 {
    pub(super) source: RetainedStructureV1,
    pub(super) owners: PlanOwnersV1,
}
pub(super) enum PlanPinsV1<'j> {
    Compact([SymbolicPinnedOwner<'j, u32>; 6]),
    Wide([SymbolicPinnedOwner<'j, u64>; 6]),
}
pub(super) struct PinnedPlanStorageV1<'j> {
    pub(super) shape: CscShapeV1,
    pub(super) nnz: u64,
    pub(super) source: [PinnedU64V1<'j>; 2],
    pub(super) owners: PlanPinsV1<'j>,
}
fn authority(role: Option<PinRoleV1>, code: PlanAuthorityCodeV1) -> PlanAuthorityErrorV1 {
    PlanAuthorityErrorV1 { role, code }
}
fn binding(role: PinRoleV1, e: SourceBindingError) -> PlanAuthorityErrorV1 {
    authority(
        Some(role),
        match e {
            SourceBindingError::Ledger(e) => PlanAuthorityCodeV1::Ledger(e),
            SourceBindingError::ForeignContext => PlanAuthorityCodeV1::ForeignContext,
            SourceBindingError::WrongJob => PlanAuthorityCodeV1::WrongJob,
        },
    )
}
fn auth_invariant(s: &mut LedgerState, role: PinRoleV1) -> PlanAuthorityErrorV1 {
    s.health = H::InvariantUnavailable;
    authority(Some(role), PlanAuthorityCodeV1::Ledger(invariant()))
}
fn pin_error(role: Option<PinRoleV1>, ledger: E) -> PinPlanErrorV1 {
    PinPlanErrorV1 { role, ledger }
}
fn pin_invariant(s: &mut LedgerState, role: Option<PinRoleV1>) -> PinPlanErrorV1 {
    s.health = H::InvariantUnavailable;
    pin_error(role, invariant())
}

impl JobBudgetV1 {
    pub(super) fn retain_structure(
        &self,
        view: &CanonicalCscViewV1<'_>,
        cancel: &AtomicBool,
    ) -> Result<RetainedStructureV1, PlanAuthorityErrorV1> {
        let ledger = |e| authority(None, PlanAuthorityCodeV1::Ledger(e));
        #[cfg(test)]
        checkpoint(TestPoint::PlanRetainBeforeLock);
        let mut s = self.ctx.admission(cancel).map_err(ledger)?;
        s.job(self.key).map_err(ledger)?;
        if !Arc::ptr_eq(&self.ctx, &view._job.ctx) {
            return Err(authority(None, PlanAuthorityCodeV1::ForeignContext));
        }
        if self.key != view._job.key {
            return Err(authority(None, PlanAuthorityCodeV1::WrongJob));
        }
        let p = view.ptr_pin;
        let r = view.row_pin;
        let d = view.descriptor;
        let ptr = self
            .bind_source(&mut s, p.job, p.key, &p.owner.inner)
            .map_err(|e| binding(PinRoleV1::SourcePtr, e))?;
        let rows = self
            .bind_source(&mut s, r.job, r.key, &r.owner.inner)
            .map_err(|e| binding(PinRoleV1::SourceRows, e))?;
        if p.owner.inner.id != d.ptr_owner
            || p.owner.inner.capacity != d.ptr_capacity_bytes
            || ptr.len() as u128 != d.shape.cols as u128 + 1
            || !std::ptr::eq(ptr, view.ptr)
        {
            return Err(auth_invariant(&mut s, PinRoleV1::SourcePtr));
        }
        if r.owner.inner.id != d.row_owner
            || r.owner.inner.capacity != d.row_capacity_bytes
            || rows.len() as u128 != d.nnz as u128
            || !std::ptr::eq(rows, view.rows)
        {
            return Err(auth_invariant(&mut s, PinRoleV1::SourceRows));
        }
        #[cfg(test)]
        TEST_PLAN_RETAIN_CANCEL_BEFORE_SHARE.with(|f| {
            if f.get() {
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        });
        check_cancel(cancel).map_err(ledger)?;
        drop(s);
        let result = RetainedStructureV1 {
            shape: d.shape,
            nnz: d.nnz,
            ptr: p.share(),
            rows: r.share(),
        };
        #[cfg(test)]
        checkpoint(TestPoint::PlanRetainAfterSuccess);
        Ok(result)
    }
    pub(super) fn run_symbolic_group_plan_prototype(
        &self,
        view: &CanonicalCscViewV1<'_>,
        width: SymbolicGroupWidthV1,
        cancel: &AtomicBool,
    ) -> Result<TrackedPlanStorageV1, PlanPrototypeErrorV1> {
        let source = self
            .retain_structure(view, cancel)
            .map_err(PlanPrototypeErrorV1::Authority)?;
        let group = self
            .run_symbolic_group_prototype(width, cancel)
            .map_err(PlanPrototypeErrorV1::Group)?;
        // All six native owners committed atomically. Share actual Arc owners;
        // temporary group pins then drop exactly once. No postcommit refusal.
        let owners = match &group {
            SymbolicGroupBundleV1::Compact(b) => {
                PlanOwnersV1::Compact(std::array::from_fn(|i| Arc::clone(&b.owners[i].owner)))
            }
            SymbolicGroupBundleV1::Wide(b) => {
                PlanOwnersV1::Wide(std::array::from_fn(|i| Arc::clone(&b.owners[i].owner)))
            }
        };
        drop(group);
        Ok(TrackedPlanStorageV1 { source, owners })
    }
    pub(super) fn pin_plan_storage<'j>(
        &'j self,
        plan: &TrackedPlanStorageV1,
        cancel: &AtomicBool,
    ) -> Result<PinnedPlanStorageV1<'j>, PinPlanErrorV1> {
        let keys = self.pin_fixed(plan.members(), ROLES, cancel)?;
        #[cfg(test)]
        checkpoint(TestPoint::PlanPinAfterCommit);
        Ok(self.materialize_plan_pins(plan, keys))
    }
    pub(super) fn materialize_plan_pins<'j>(
        &'j self,
        plan: &TrackedPlanStorageV1,
        keys: [Key; 8],
    ) -> PinnedPlanStorageV1<'j> {
        // Input borrow guarantees all owners survive until actual guards exist.
        let source = [
            PinnedU64V1 {
                job: self,
                key: keys[0],
                owner: plan.source.ptr.clone(),
            },
            PinnedU64V1 {
                job: self,
                key: keys[1],
                owner: plan.source.rows.clone(),
            },
        ];
        let owners = match &plan.owners {
            PlanOwnersV1::Compact(a) => {
                PlanPinsV1::Compact(std::array::from_fn(|i| SymbolicPinnedOwner {
                    job: self,
                    key: keys[i + 2],
                    owner: Arc::clone(&a[i]),
                }))
            }
            PlanOwnersV1::Wide(a) => {
                PlanPinsV1::Wide(std::array::from_fn(|i| SymbolicPinnedOwner {
                    job: self,
                    key: keys[i + 2],
                    owner: Arc::clone(&a[i]),
                }))
            }
        };
        PinnedPlanStorageV1 {
            shape: plan.source.shape,
            nnz: plan.source.nnz,
            source,
            owners,
        }
    }
}
#[derive(Clone, Copy)]
pub(super) enum PinSetMember<'s> {
    U32(&'s Arc<OwnerInner<u32>>),
    U64(&'s Arc<OwnerInner<u64>>),
    F64(&'s Arc<OwnerInner<f64>>),
}
impl PinSetMember<'_> {
    pub(super) fn id(self) -> Key {
        match self {
            Self::U32(a) => a.id,
            Self::U64(a) => a.id,
            Self::F64(a) => a.id,
        }
    }
    pub(super) fn capacity(self) -> u64 {
        match self {
            Self::U32(a) => a.capacity,
            Self::U64(a) => a.capacity,
            Self::F64(a) => a.capacity,
        }
    }
    pub(super) fn same(self, b: Self) -> bool {
        match (self, b) {
            (Self::U32(a), Self::U32(b)) => Arc::ptr_eq(a, b),
            (Self::U64(a), Self::U64(b)) => Arc::ptr_eq(a, b),
            (Self::F64(a), Self::F64(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
    fn validate(
        self,
        ctx: &Arc<ContextInner>,
        s: &mut LedgerState,
        role: PinRoleV1,
    ) -> Result<(), PinPlanErrorV1> {
        match self {
            Self::U32(a) => validate_owner(a, ctx, s, role),
            Self::U64(a) => validate_owner(a, ctx, s, role),
            Self::F64(a) => validate_owner(a, ctx, s, role),
        }
    }
}
fn validate_owner<T: NativeElement>(
    owner: &Arc<OwnerInner<T>>,
    ctx: &Arc<ContextInner>,
    s: &mut LedgerState,
    role: PinRoleV1,
) -> Result<(), PinPlanErrorV1> {
    if !Arc::ptr_eq(ctx, &owner.ctx) {
        return Err(pin_error(Some(role), error(C::ForeignOwner)));
    }
    let Some(record) = item(&s.owners, owner.id) else {
        return Err(pin_error(Some(role), error(C::StaleToken)));
    };
    let valid = record.committed
        && owner.committed
        && record.capacity == owner.capacity
        && owner.bytes.as_ref().is_some_and(|v| {
            v.len() as u128 * size_of::<T>() as u128 <= owner.capacity as u128
                && v.capacity() as u128 * size_of::<T>() as u128 == owner.capacity as u128
        });
    if !valid {
        return Err(pin_invariant(s, Some(role)));
    }
    Ok(())
}
impl TrackedPlanStorageV1 {
    pub(super) fn members(&self) -> [PinSetMember<'_>; 8] {
        let mut result = [PinSetMember::U64(&self.source.ptr.inner); 8];
        result[1] = PinSetMember::U64(&self.source.rows.inner);
        match &self.owners {
            PlanOwnersV1::Compact(a) => {
                for (slot, owner) in result[2..].iter_mut().zip(a) {
                    *slot = PinSetMember::U32(owner);
                }
            }
            PlanOwnersV1::Wide(a) => {
                for (slot, owner) in result[2..].iter_mut().zip(a) {
                    *slot = PinSetMember::U64(owner);
                }
            }
        }
        result
    }
    pub(super) fn owner_ids(&self) -> [ResourceOwnerIdV1; 8] {
        self.members().map(PinSetMember::id)
    }
    pub(super) fn distinct_backing_bytes(&self) -> u128 {
        let m = self.members();
        let mut sum = 0;
        for (i, a) in m.iter().enumerate() {
            if !m[..i].iter().any(|b| a.same(*b)) {
                sum += a.capacity() as u128;
            }
        }
        sum
    }
}
const ZERO_KEY: Key = Key {
    slot: 0,
    generation: 0,
};
#[derive(Clone, Copy)]
struct UniquePin {
    owner: Key,
    capacity: u64,
    pin: Key,
    ref_count_after: u64,
    first_role: u8,
    multiplicity: u8,
    existing: bool,
}
const EMPTY: UniquePin = UniquePin {
    owner: ZERO_KEY,
    capacity: 0,
    pin: ZERO_KEY,
    ref_count_after: 0,
    first_role: 0,
    multiplicity: 0,
    existing: false,
};
fn select_pin_keys12(slots: &[Slot<PinEntry>], n: usize) -> R<[Key; 12]> {
    let mut keys = [ZERO_KEY; 12];
    macro_rules! select {
        ($n:literal) => {
            keys[..$n].copy_from_slice(&choose_many::<_, $n>(slots, D::PinSlots)?)
        };
    }
    match n {
        0 => {}
        1 => select!(1),
        2 => select!(2),
        3 => select!(3),
        4 => select!(4),
        5 => select!(5),
        6 => select!(6),
        7 => select!(7),
        8 => select!(8),
        9 => select!(9),
        10 => select!(10),
        11 => select!(11),
        12 => select!(12),
        _ => return Err(invariant()),
    }
    Ok(keys)
}
impl JobBudgetV1 {
    pub(super) fn pin_fixed<const N: usize>(
        &self,
        members: [PinSetMember<'_>; N],
        roles: [PinRoleV1; N],
        cancel: &AtomicBool,
    ) -> Result<[Key; N], PinPlanErrorV1> {
        let ledger = |e| pin_error(None, e);
        #[cfg(test)]
        checkpoint(TestPoint::PlanPinBeforeLock);
        let mut s = self.ctx.admission(cancel).map_err(ledger)?;
        let job = s.job(self.key).map_err(ledger)?;
        let mut unique = [EMPTY; N];
        let mut count = 0;
        let mut mapping = [0_u8; N];
        // Authority of every role is resolved before any refcount/cap admission.
        for (i, m) in members.iter().copied().enumerate() {
            m.validate(&self.ctx, &mut s, roles[i])?;
            if let Some(k) = unique[..count].iter().position(|u| u.owner == m.id()) {
                if !m.same(members[unique[k].first_role as usize]) {
                    return Err(pin_invariant(&mut s, Some(roles[i])));
                }
                unique[k].multiplicity += 1;
                mapping[i] = k as u8;
            } else {
                unique[count] = UniquePin {
                    owner: m.id(),
                    capacity: m.capacity(),
                    first_role: i as u8,
                    multiplicity: 1,
                    ..EMPTY
                };
                mapping[i] = count as u8;
                count += 1;
            }
        }
        let mut extra = 0_u128;
        let mut new_count = 0_usize;
        for u in &mut unique[..count] {
            let role = Some(roles[u.first_role as usize]);
            let mut existing = None;
            for (index, slot) in s.pins.iter().enumerate() {
                if let Some(p) = slot
                    .entry
                    .filter(|p| p.live && p.job == self.key && p.owner == u.owner)
                {
                    if existing.is_some()
                        || slot.retired
                        || p.capacity != u.capacity
                        || p.ref_count == 0
                    {
                        return Err(pin_invariant(&mut s, role));
                    }
                    existing = Some((
                        Key {
                            slot: index as u32,
                            generation: slot.generation,
                        },
                        p.ref_count,
                    ));
                }
            }
            if let Some((key, old)) = existing {
                u.pin = key;
                u.existing = true;
                u.ref_count_after = old.checked_add(u.multiplicity as u64).ok_or_else(|| {
                    pin_error(role, situated(C::Overflow, Some(D::PinSlots), Some(L::Job)))
                })?;
            } else {
                extra += u.capacity as u128;
                new_count += 1;
                u.ref_count_after = u.multiplicity as u64;
            }
        }
        let delta = u64::try_from(extra).map_err(|_| pin_invariant(&mut s, None))?;
        let selected = LedgerState::select(select_pin_keys12(&s.pins, new_count), &mut s.health)
            .map_err(ledger)?;
        let mut next = 0;
        for u in &mut unique[..count] {
            if !u.existing {
                u.pin = selected[next];
                next += 1;
            }
        }
        let peak = LedgerState::job_resident(job, delta).map_err(ledger)?;
        let pinned = job
            .stats
            .pinned_bytes
            .checked_add(delta)
            .ok_or_else(|| pin_invariant(&mut s, None))?;
        let distinct = job
            .stats
            .distinct_pins
            .checked_add(new_count as u32)
            .ok_or_else(|| pin_invariant(&mut s, None))?;
        // The only seam inside the lock sets a flag; no callbacks or reentry.
        #[cfg(test)]
        TEST_PLAN_PIN_CANCEL_BEFORE_COMMIT.with(|f| {
            if f.get() {
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        });
        check_cancel(cancel).map_err(ledger)?;
        // All slots/keys/counters checked before the first mutation.
        for u in &unique[..count] {
            if u.existing {
                item_mut(&mut s.pins, u.pin)
                    .expect("validated live pin")
                    .ref_count = u.ref_count_after;
            } else {
                install(
                    &mut s.pins,
                    u.pin,
                    PinEntry {
                        job: self.key,
                        owner: u.owner,
                        ref_count: u.ref_count_after,
                        capacity: u.capacity,
                        live: true,
                    },
                );
            }
        }
        let j = item_mut(&mut s.jobs, self.key).expect("validated live job");
        j.stats.pinned_bytes = pinned;
        j.stats.distinct_pins = distinct;
        j.stats.peak_resident_bytes = j.stats.peak_resident_bytes.max(peak);
        let keys = mapping.map(|i| unique[i as usize].pin);
        drop(s);
        Ok(keys)
    }
}

// Fixed logical live-metadata roles, not a physical stack/RSS claim. Borrowed
// native buffers and owner shells are independently charged by ledger. Scopes
// are retention, fixed preflight/commit, guard publication, and group bridge.
const fn plan_roles() -> [usize; 5] {
    let retain = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<JobEntry>()
        + size_of::<CanonicalCscViewV1<'static>>()
        + size_of::<PinnedU64V1<'static>>() * 2
        + size_of::<NativeCscDescriptorV1>() * 2
        + size_of::<CscShapeV1>()
        + size_of::<RetainedStructureV1>()
        + size_of::<SourceBindingError>() * 2
        + size_of::<PlanAuthorityErrorV1>() * 2
        + size_of::<E>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<[&[u64]; 2]>()
        + size_of::<[usize; 24]>();
    let bind = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<JobEntry>() * 2
        + size_of::<TrackedPlanStorageV1>()
        + size_of::<[PinSetMember<'static>; 8]>()
        + size_of::<[UniquePin; 8]>()
        + size_of::<[u8; 8]>()
        + size_of::<[Key; 8]>() * 3
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>() * 2
        + size_of::<PinPlanErrorV1>() * 2
        + size_of::<E>() * 2
        + size_of::<[u128; 4]>()
        + size_of::<[usize; 24]>();
    let publish = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<TrackedPlanStorageV1>()
        + size_of::<[Key; 8]>()
        + size_of::<PinnedPlanStorageV1<'static>>()
        + size_of::<PlanPinsV1<'static>>()
        + size_of::<[PinnedU64V1<'static>; 2]>()
        + size_of::<PinPlanErrorV1>()
        + size_of::<[usize; 24]>();
    // During S1b call only retained source and outer references/width are live;
    // error mapping or result construction occurs after return, separately.
    let r = group_native::symbolic_roles::<u32>();
    let w = group_native::symbolic_roles::<u64>();
    let mut i = 0;
    let mut m = 0;
    while i < 5 {
        if r[i] > m {
            m = r[i];
        }
        if w[i] > m {
            m = w[i];
        }
        i += 1;
    }
    let nested = m
        + size_of::<RetainedStructureV1>()
        + size_of::<[usize; 3]>()
        + size_of::<SymbolicGroupWidthV1>();
    let compose = size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + size_of::<RetainedStructureV1>()
        + size_of::<SymbolicGroupBundleV1<'static>>()
        + size_of::<PlanOwnersV1>()
        + size_of::<TrackedPlanStorageV1>()
        + size_of::<PlanPrototypeErrorV1>()
        + size_of::<[usize; 24]>();
    [retain, bind, publish, nested, compose]
}
const _: () = {
    let roles = plan_roles();
    let mut i = 0;
    while i < roles.len() {
        assert!(roles[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

// Resource-only prototype tests use this private alias; actual analyzer constructs
// identical storage only after generic mathematical validation and atomic commit.
pub(super) type TrackedSymbolicPlanPrototypeV1 = TrackedPlanStorageV1;
pub(super) type PinnedSymbolicPlanPrototypeV1<'j> = PinnedPlanStorageV1<'j>;
impl JobBudgetV1 {
    pub(super) fn pin_plan_prototype<'j>(
        &'j self,
        plan: &TrackedSymbolicPlanPrototypeV1,
        cancel: &AtomicBool,
    ) -> Result<PinnedSymbolicPlanPrototypeV1<'j>, PinPlanErrorV1> {
        self.pin_plan_storage(plan, cancel)
    }
}

#[cfg(test)]
mod plan_reference_tests;

#[cfg(test)]
#[path = "plan_resource.rs"]
mod plan_resource;
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<JobBudgetV1>()
        + 2 * size_of::<JobEntry>()
        + size_of::<[PinSetMember<'static>; 12]>()
        + size_of::<[UniquePin; 12]>()
        + size_of::<[u8; 12]>()
        + 3 * size_of::<[Key; 12]>()
        + size_of::<OwnerEntry>()
        + 2 * size_of::<PinEntry>()
        + 2 * size_of::<PinPlanErrorV1>()
        + 2 * size_of::<E>()
        + size_of::<[u128; 4]>()
        + size_of::<[usize; 24]>()
        + size_of::<super::group_native::TrackedContextSparseLltFactorV1>()
        + size_of::<super::group_native::PinnedContextSparseLltFactorV1<'static>>()
        <= SHELL_BYTES as usize
);
