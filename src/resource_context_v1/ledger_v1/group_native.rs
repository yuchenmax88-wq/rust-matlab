//! Private fixed heterogeneous group prototype for future sparse phases.
//! Not public numerical functionality. All storage uses the shared ledger.
// The private future-facing prototype is exercised by scoped test modules.
#![allow(dead_code)]
// Exact fixed by-value diagnostics are priced in the disjoint role proof.
#![allow(clippy::result_large_err)]
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupRoleV1 {
    ScratchU32,
    FinalU64,
    FinalF64,
}
impl GroupRoleV1 {
    const ALL: [Self; 3] = [Self::ScratchU32, Self::FinalU64, Self::FinalF64];
    fn index(self) -> usize {
        match self {
            Self::ScratchU32 => 0,
            Self::FinalU64 => 1,
            Self::FinalF64 => 2,
        }
    }
    fn mask(self) -> u8 {
        1 << self.index()
    }
    fn size(self) -> u128 {
        match self {
            Self::ScratchU32 => size_of::<u32>() as u128,
            Self::FinalU64 => size_of::<u64>() as u128,
            Self::FinalF64 => size_of::<f64>() as u128,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GroupLengthsV1 {
    pub scratch_u32: u64,
    pub final_u64: u64,
    pub final_f64: u64,
}
impl GroupLengthsV1 {
    fn elements(self, role: GroupRoleV1) -> u64 {
        match role {
            GroupRoleV1::ScratchU32 => self.scratch_u32,
            GroupRoleV1::FinalU64 => self.final_u64,
            GroupRoleV1::FinalF64 => self.final_f64,
        }
    }
    fn bytes(self, role: GroupRoleV1) -> u128 {
        self.elements(role) as u128 * role.size()
    }
    fn total(self) -> u128 {
        self.bytes(GroupRoleV1::ScratchU32)
            + self.bytes(GroupRoleV1::FinalU64)
            + self.bytes(GroupRoleV1::FinalF64)
    }
    fn prototype_work(self) -> u128 {
        self.scratch_u32 as u128 + self.final_u64 as u128 + self.final_f64 as u128
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GroupRequestV1 {
    pub lengths: GroupLengthsV1,
    pub work_floor: u128,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupPhaseV1 {
    Entry,
    Admission,
    Native,
    Actual,
    Initialize,
    ReleaseScratch,
    PrepareShell,
    Commit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GroupErrorV1 {
    pub phase: GroupPhaseV1,
    pub role: Option<GroupRoleV1>,
    pub group_requested_bytes: u128,
    pub role_requested_bytes: Option<u128>,
    pub role_actual_capacity_bytes: Option<u64>,
    pub ledger: ResourceLedgerErrorV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GroupReceiptV1 {
    pub lengths: GroupLengthsV1,
    pub group_requested_bytes: u128,
    pub actual_capacity_elements: [u64; 3],
    pub actual_capacity_bytes: [u64; 3],
    pub index_owner: ResourceOwnerIdV1,
    pub value_owner: ResourceOwnerIdV1,
    pub work_credits: u128,
}
pub(super) struct GroupPinnedPair<'j> {
    pub indices: PinnedU64V1<'j>,
    pub values: PinnedF64V1<'j>,
    pub receipt: GroupReceiptV1,
}
use GroupPhaseV1 as Phase;
use GroupRoleV1 as Role;
type G<T> = Result<T, GroupErrorV1>;
fn wrapped(
    lengths: GroupLengthsV1,
    phase: Phase,
    role: Option<Role>,
    actual: Option<u64>,
    mut ledger: E,
) -> GroupErrorV1 {
    let group_requested_bytes = lengths.total();
    let role_requested_bytes = role.map(|r| lengths.bytes(r));
    ledger.requested_capacity =
        u64::try_from(role_requested_bytes.unwrap_or(group_requested_bytes)).ok();
    ledger.actual_capacity = if role.is_some() { actual } else { None };
    GroupErrorV1 {
        phase,
        role,
        group_requested_bytes,
        role_requested_bytes,
        role_actual_capacity_bytes: ledger.actual_capacity,
        ledger,
    }
}

struct GroupReservation<'j> {
    job: &'j JobBudgetV1,
    keys: [Key; 3],
    active: u8,
    lengths: GroupLengthsV1,
}
#[derive(Clone, Copy)]
struct RoleRecord {
    requested: u64,
    actual: Option<u64>,
    final_keys: Option<(Key, Key)>,
    shell_materialized: bool,
}
impl RoleRecord {
    fn capacity(self) -> u64 {
        self.actual.unwrap_or(self.requested)
    }
    fn epoch_pending(self) -> Option<u64> {
        let numeric = if self.actual.is_none() {
            self.requested
        } else {
            0
        };
        let shell = if self.final_keys.is_some() && !self.shell_materialized {
            OWNER_SHELL_BYTES
        } else {
            0
        };
        numeric.checked_add(shell)
    }
}
impl GroupReservation<'_> {
    fn backed(&self, role: Role) -> Reservation<'_> {
        // Non-owning adapter; the group guard exclusively owns scalar rollback.
        Reservation {
            job: self.job,
            key: self.keys[role.index()],
            active: false,
        }
    }
    fn record(&self, s: &LedgerState, role: Role) -> Option<RoleRecord> {
        if self.active & role.mask() == 0 {
            return None;
        }
        let requested = u64::try_from(self.lengths.bytes(role)).ok()?;
        match item(&s.reservations, self.keys[role.index()]).copied()? {
            ReservationEntry::Scratch {
                job,
                requested: r,
                actual,
            } if role == Role::ScratchU32 && job == self.job.key && r == requested => {
                if actual.is_some_and(|a| a < r || !(a as u128).is_multiple_of(role.size())) {
                    return None;
                }
                Some(RoleRecord {
                    requested,
                    actual,
                    final_keys: None,
                    shell_materialized: false,
                })
            }
            ReservationEntry::Host {
                job,
                owner,
                pin,
                requested: r,
                actual,
                shell_materialized,
            } if role != Role::ScratchU32 && job == self.job.key && r == requested => {
                let capacity = actual.unwrap_or(r);
                let o = item(&s.owners, owner)?;
                let p = item(&s.pins, pin)?;
                if actual.is_some_and(|a| a < r || !(a as u128).is_multiple_of(role.size()))
                    || o.committed
                    || o.capacity != capacity
                    || p.live
                    || p.ref_count != 0
                    || p.capacity != capacity
                    || p.job != job
                    || p.owner != owner
                    || (shell_materialized && actual.is_none())
                {
                    return None;
                }
                Some(RoleRecord {
                    requested,
                    actual,
                    final_keys: Some((owner, pin)),
                    shell_materialized,
                })
            }
            _ => None,
        }
    }
    fn before_native(&self, role: Role, cancel: &AtomicBool) -> R<()> {
        let mut s = self.job.ctx.admission(cancel)?;
        if s.job(self.job.key).is_err() {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        let record = self.record(&s, role).ok_or_else(|| {
            s.health = H::InvariantUnavailable;
            invariant()
        })?;
        if record.actual.is_some() || record.shell_materialized {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        Reservation::record_attempt(&mut s)
    }
    fn inspect_actual(&self, role: Role, reported: u128) -> R<()> {
        let requested = self.lengths.bytes(role) as u64;
        self.backed(role)
            .inspect_actual_role(requested, reported, role == Role::ScratchU32, true)
    }
    // Validate provisional host metadata, then use the singleton shell-transfer
    // helper while still under the same lock. The next action is Arc::new.
    fn prepare_shell(&self, role: Role, cancel: &AtomicBool) -> R<Key> {
        let mut s = self.job.ctx.admission(cancel)?;
        if s.job(self.job.key).is_err() {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        let rec = self.record(&s, role).ok_or_else(|| {
            s.health = H::InvariantUnavailable;
            invariant()
        })?;
        if rec.final_keys.is_none() || rec.actual.is_none() || rec.shell_materialized {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        self.backed(role).prepare_owner_locked(&mut s)
    }
    // Called only after ALL selected native holders have been destroyed.
    // Validate the complete selected set and all counters before any mutation.
    fn release_roles(&mut self, mask: u8) -> R<()> {
        if mask == 0 {
            return Ok(());
        }
        let mut s = self.job.ctx.cleanup();
        let cleanup = (|| {
            if mask & self.active != mask {
                return None;
            }
            let mut records: [Option<RoleRecord>; 3] = [None; 3];
            let mut amount = 0_u64;
            let mut epoch = 0_u64;
            let mut count = 0_u32;
            for role in Role::ALL {
                if mask & role.mask() == 0 {
                    continue;
                }
                let record = self.record(&s, role)?;
                for prev in records.iter().flatten() {
                    if let (Some((owner, pin)), Some((po, pp))) =
                        (record.final_keys, prev.final_keys)
                        && (owner == po || pin == pp)
                    {
                        return None;
                    }
                }
                amount = amount.checked_add(record.capacity())?;
                if s.active_policy.adaptive.is_some() {
                    epoch = epoch.checked_add(record.epoch_pending()?)?;
                }
                count = count.checked_add(1)?;
                records[role.index()] = Some(record);
            }
            let j = *item(&s.jobs, self.job.key)?;
            let pending = s.pending.checked_sub(amount)?;
            let local = j.stats.pending_bytes.checked_sub(amount)?;
            let reservations = j.stats.live_reservations.checked_sub(count)?;
            let epoch_pending = s.epoch_pending.checked_sub(epoch)?;
            // Every exact slot key/record was inspected under this lock;
            // the following primitive assignments and slot releases cannot fail.
            let j = item_mut(&mut s.jobs, self.job.key)?;
            j.stats.pending_bytes = local;
            j.stats.live_reservations = reservations;
            s.pending = pending;
            s.epoch_pending = epoch_pending;
            for role in Role::ALL {
                if let Some(record) = records[role.index()] {
                    release_validated(&mut s.reservations, self.keys[role.index()]);
                    if let Some((owner, pin)) = record.final_keys {
                        release_validated(&mut s.owners, owner);
                        release_validated(&mut s.pins, pin);
                    }
                }
            }
            self.active &= !mask;
            Some(())
        })();
        if cleanup.is_none() {
            s.health = H::InvariantUnavailable;
            Err(invariant())
        } else {
            Ok(())
        }
    }
    fn commit_pair(
        &mut self,
        indices: &mut OwnerInner<u64>,
        values: &mut OwnerInner<f64>,
        cancel: &AtomicBool,
    ) -> R<[Key; 2]> {
        let ctx = &self.job.ctx;
        let mut s = ctx.admission(cancel)?;
        let prepared = (|| {
            if self.active != Role::FinalU64.mask() | Role::FinalF64.mask() {
                return None;
            }
            let i = self.record(&s, Role::FinalU64)?;
            let f = self.record(&s, Role::FinalF64)?;
            let (io, ip) = i.final_keys?;
            let (fo, fp) = f.final_keys?;
            let ia = i.actual?;
            let fa = f.actual?;
            if io == fo
                || ip == fp
                || !i.shell_materialized
                || !f.shell_materialized
                || !matches_owner(indices, ctx, io, ia, self.lengths.final_u64)
                || !matches_owner(values, ctx, fo, fa, self.lengths.final_f64)
            {
                return None;
            }
            let total = ia.checked_add(fa)?;
            let job = s.job(self.job.key).ok()?;
            Some((
                io,
                ip,
                fo,
                fp,
                ia,
                fa,
                s.pending.checked_sub(total)?,
                s.committed.checked_add(total)?,
                job.stats.pending_bytes.checked_sub(total)?,
                job.stats.pinned_bytes.checked_add(total)?,
                job.stats.live_reservations.checked_sub(2)?,
                job.stats.distinct_pins.checked_add(2)?,
            ))
        })();
        let Some((io, ip, fo, fp, ia, fa, pending, committed, local, pinned, reservations, pins)) =
            prepared
        else {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        };
        // All preflight checks and unique Arc access complete. One lock,
        // only infallible scalar/Copy updates, commits both or neither.
        s.pending = pending;
        s.committed = committed;
        let j = &mut s.jobs[self.job.key.slot as usize]
            .entry
            .as_mut()
            .expect("validated job")
            .stats;
        j.pending_bytes = local;
        j.pinned_bytes = pinned;
        j.live_reservations = reservations;
        j.distinct_pins = pins;
        for (role, owner, pin, actual) in
            [(Role::FinalU64, io, ip, ia), (Role::FinalF64, fo, fp, fa)]
        {
            s.owners[owner.slot as usize].entry = Some(OwnerEntry {
                capacity: actual,
                committed: true,
            });
            s.pins[pin.slot as usize].entry = Some(PinEntry {
                job: self.job.key,
                owner,
                ref_count: 1,
                capacity: actual,
                live: true,
            });
            release_validated(&mut s.reservations, self.keys[role.index()]);
        }
        indices.committed = true;
        values.committed = true;
        self.active = 0;
        Ok([ip, fp])
    }
}
// Used only after exact matching generation and occupied entry validated in
// the same critical section; no second fallible half of the transaction.
fn release_validated<T>(slots: &mut [Slot<T>], key: Key) {
    let slot = &mut slots[key.slot as usize];
    slot.entry = None;
    slot.retired = slot.generation == u64::MAX;
}
fn matches_owner<T: NativeElement>(
    owner: &OwnerInner<T>,
    ctx: &Arc<ContextInner>,
    id: Key,
    actual: u64,
    n: u64,
) -> bool {
    Arc::ptr_eq(&owner.ctx, ctx)
        && owner.id == id
        && owner.capacity == actual
        && !owner.committed
        && owner.bytes.as_ref().is_some_and(|v| {
            v.len() as u128 == n as u128
                && v.capacity() as u128 * size_of::<T>() as u128 == actual as u128
        })
}

impl JobBudgetV1 {
    fn reserve_group(
        &self,
        request: GroupRequestV1,
        cancel: &AtomicBool,
    ) -> G<GroupReservation<'_>> {
        let lengths = request.lengths;
        let error = |e| wrapped(lengths, Phase::Admission, None, None, e);
        check_cancel(cancel).map_err(|e| wrapped(lengths, Phase::Entry, None, None, e))?;
        let mut s = self.ctx.admission(cancel).map_err(|e| {
            if e.code == C::Cancelled {
                wrapped(lengths, Phase::Entry, None, None, e)
            } else {
                error(e)
            }
        })?;
        let job = s.job(self.key).map_err(error)?;
        if s.pressure_unknown {
            return Err(error(pressure()));
        }
        let mut bytes = [0_u64; 3];
        let cap = (u64::MAX as u128)
            .min(usize::MAX as u128)
            .min(isize::MAX as u128);
        for role in Role::ALL {
            let wide = lengths.bytes(role);
            if wide > cap {
                return Err(wrapped(
                    lengths,
                    Phase::Admission,
                    Some(role),
                    None,
                    limit(C::Representation, D::ResidentBytes, None, wide, cap),
                ));
            }
            bytes[role.index()] = wide as u64;
        }
        let wide = lengths.total();
        if wide > u64::MAX as u128 {
            return Err(error(limit(
                C::Representation,
                D::ResidentBytes,
                None,
                wide,
                u64::MAX as u128,
            )));
        }
        let total = wide as u64;
        let reservations = LedgerState::select(
            choose_many::<_, 3>(&s.reservations, D::ReservationSlots),
            &mut s.health,
        )
        .map_err(error)?;
        let owners =
            LedgerState::select(choose_many::<_, 2>(&s.owners, D::OwnerSlots), &mut s.health)
                .map_err(error)?;
        let pins = LedgerState::select(choose_many::<_, 2>(&s.pins, D::PinSlots), &mut s.health)
            .map_err(error)?;
        let policy = s.active_policy;
        let peak = s.ctx_resident(total, &policy).map_err(error)?;
        let local_peak = LedgerState::job_resident(job, total).map_err(error)?;
        s.host(wide + 2 * OWNER_SHELL_BYTES as u128, &policy)
            .map_err(error)?;
        s.work(job, request.work_floor, &policy).map_err(error)?;
        let live = job.stats.live_reservations.checked_add(3).ok_or_else(|| {
            error(situated(
                C::Overflow,
                Some(D::ReservationSlots),
                Some(L::Job),
            ))
        })?;
        // Scalar/pin capacities guaranteed by checked admission above.
        let j = item_mut(&mut s.jobs, self.key).ok_or_else(|| error(invariant()))?;
        j.stats.pending_bytes += total;
        j.stats.live_reservations = live;
        j.stats.peak_resident_bytes = j.stats.peak_resident_bytes.max(local_peak);
        s.pending += total;
        s.peak = s.peak.max(peak);
        if policy.adaptive.is_some() {
            s.epoch_pending += total + 2 * OWNER_SHELL_BYTES;
        }
        install(
            &mut s.reservations,
            reservations[0],
            ReservationEntry::Scratch {
                job: self.key,
                requested: bytes[0],
                actual: None,
            },
        );
        for i in 0..2 {
            let requested = bytes[i + 1];
            let owner = owners[i];
            let pin = pins[i];
            install(
                &mut s.reservations,
                reservations[i + 1],
                ReservationEntry::Host {
                    job: self.key,
                    owner,
                    pin,
                    requested,
                    actual: None,
                    shell_materialized: false,
                },
            );
            install(
                &mut s.owners,
                owner,
                OwnerEntry {
                    capacity: requested,
                    committed: false,
                },
            );
            install(
                &mut s.pins,
                pin,
                PinEntry {
                    job: self.key,
                    owner,
                    ref_count: 0,
                    capacity: requested,
                    live: false,
                },
            );
        }
        Ok(GroupReservation {
            job: self,
            keys: reservations,
            active: 0b111,
            lengths,
        })
    }
    pub(super) fn run_group_prototype(
        &self,
        lengths: GroupLengthsV1,
        cancel: &AtomicBool,
    ) -> G<GroupPinnedPair<'_>> {
        let request = GroupRequestV1 {
            lengths,
            work_floor: lengths.prototype_work(),
        };
        let res = self.reserve_group(request, cancel)?;
        GroupDraft::new(res).run(cancel)
    }
}

struct GroupDraft<'j> {
    res: GroupReservation<'j>,
    scratch: Option<NativeBuffer<u32>>,
    index: Option<NativeBuffer<u64>>,
    value: Option<NativeBuffer<f64>>,
    index_arc: Option<Arc<OwnerInner<u64>>>,
    value_arc: Option<Arc<OwnerInner<f64>>>,
    actual_elements: [u64; 3],
    actual_bytes: [Option<u64>; 3],
}
impl<'j> GroupDraft<'j> {
    fn new(res: GroupReservation<'j>) -> Self {
        Self {
            res,
            scratch: None,
            index: None,
            value: None,
            index_arc: None,
            value_arc: None,
            actual_elements: [0; 3],
            actual_bytes: [None; 3],
        }
    }
    fn run(mut self, cancel: &AtomicBool) -> G<GroupPinnedPair<'j>> {
        #[cfg(test)]
        checkpoint(TestPoint::GroupAfterReservation);
        let (elements, bytes) =
            allocate_role(&self.res, Role::ScratchU32, &mut self.scratch, cancel)?;
        self.actual_elements[0] = elements;
        self.actual_bytes[0] = Some(bytes);
        let (elements, bytes) = allocate_role(&self.res, Role::FinalU64, &mut self.index, cancel)?;
        self.actual_elements[1] = elements;
        self.actual_bytes[1] = Some(bytes);
        let (elements, bytes) = allocate_role(&self.res, Role::FinalF64, &mut self.value, cancel)?;
        self.actual_elements[2] = elements;
        self.actual_bytes[2] = Some(bytes);
        // Every genuine native capacity is now accepted; no first write earlier.
        fill_role(
            &self.res,
            Role::ScratchU32,
            self.scratch.as_mut().expect("accepted scratch").get_mut(),
            0x13579bdf,
            self.actual_bytes[0],
            cancel,
        )?;
        fill_role(
            &self.res,
            Role::FinalU64,
            self.index.as_mut().expect("accepted indices").get_mut(),
            0x0123456789abcdef,
            self.actual_bytes[1],
            cancel,
        )?;
        fill_role(
            &self.res,
            Role::FinalF64,
            self.value.as_mut().expect("accepted values").get_mut(),
            -1.25,
            self.actual_bytes[2],
            cancel,
        )?;
        self.release_scratch(cancel)?;
        prepare_role(
            &self.res,
            Role::FinalU64,
            &mut self.index,
            &mut self.index_arc,
            self.actual_bytes[1],
            cancel,
        )?;
        prepare_role(
            &self.res,
            Role::FinalF64,
            &mut self.value,
            &mut self.value_arc,
            self.actual_bytes[2],
            cancel,
        )?;
        #[cfg(test)]
        checkpoint(TestPoint::GroupBeforeCommit);
        let lengths = self.res.lengths;
        let commit_error = |e| wrapped(lengths, Phase::Commit, None, None, e);
        check_cancel(cancel).map_err(commit_error)?;
        let indices = Arc::get_mut(self.index_arc.as_mut().expect("prepared indices"))
            .ok_or_else(|| commit_error(latch_invariant(self.res.job)))?;
        let values = Arc::get_mut(self.value_arc.as_mut().expect("prepared values"))
            .ok_or_else(|| commit_error(latch_invariant(self.res.job)))?;
        let [Some(a), Some(b), Some(c)] = self.actual_bytes else {
            return Err(commit_error(latch_invariant(self.res.job)));
        };
        let receipt = GroupReceiptV1 {
            lengths,
            group_requested_bytes: lengths.total(),
            actual_capacity_elements: self.actual_elements,
            actual_capacity_bytes: [a, b, c],
            index_owner: indices.id,
            value_owner: values.id,
            work_credits: lengths.prototype_work(),
        };
        let pins = self
            .res
            .commit_pair(indices, values, cancel)
            .map_err(commit_error)?;
        #[cfg(test)]
        checkpoint(TestPoint::GroupAfterCommit);
        // No fallible operation after joint commit; both typed owners move
        // exactly once to returned pins.
        let indices = TrackedU64V1 {
            inner: self.index_arc.take().expect("committed index owner"),
        };
        let values = TrackedF64V1 {
            inner: self.value_arc.take().expect("committed value owner"),
        };
        Ok(GroupPinnedPair {
            indices: PinnedU64V1 {
                job: self.res.job,
                key: pins[0],
                owner: indices,
            },
            values: PinnedF64V1 {
                job: self.res.job,
                key: pins[1],
                owner: values,
            },
            receipt,
        })
    }
    fn release_scratch(&mut self, cancel: &AtomicBool) -> G<()> {
        let lengths = self.res.lengths;
        let role = Role::ScratchU32;
        let actual = self.actual_bytes[0];
        let error = |e| wrapped(lengths, Phase::ReleaseScratch, Some(role), actual, e);
        #[cfg(test)]
        checkpoint(TestPoint::GroupBeforeScratchDrop);
        check_cancel(cancel).map_err(error)?;
        drop(self.scratch.take().expect("accepted scratch"));
        #[cfg(test)]
        checkpoint(TestPoint::GroupAfterScratchDrop);
        // Once actual destruction occurs scalar release is mandatory; cancel
        // is observed at the next safe phase.
        self.res.release_roles(role.mask()).map_err(error)?;
        #[cfg(test)]
        checkpoint(TestPoint::GroupAfterScratchRelease);
        Ok(())
    }
}
fn allocate_role<T: NativeElement>(
    res: &GroupReservation<'_>,
    role: Role,
    holder: &mut Option<NativeBuffer<T>>,
    cancel: &AtomicBool,
) -> G<(u64, u64)> {
    let lengths = res.lengths;
    let requested_elements = lengths.elements(role);
    #[cfg(test)]
    let requested_bytes = lengths.bytes(role) as u64;
    let native_error = |e| wrapped(lengths, Phase::Native, Some(role), None, e);
    res.before_native(role, cancel).map_err(native_error)?;
    #[cfg(test)]
    checkpoint(TestPoint::GroupBeforeNative {
        role,
        requested_elements,
        requested_bytes,
    });
    // No cancel gap between accounted attempt and opaque allocator call.
    *holder = Some(NativeBuffer::new());
    let buffer = holder
        .as_mut()
        .expect("provisional native holder")
        .get_mut();
    native_reserve(buffer, requested_elements as usize)
        .map_err(|_| native_error(situated(C::Alloc, Some(D::ResidentBytes), None)))?;
    let actual_elements = buffer.capacity();
    let reported = actual_elements as u128 * size_of::<T>() as u128;
    let known = u64::try_from(reported).ok();
    #[cfg(test)]
    if let Some(actual_capacity_bytes) = known {
        checkpoint(TestPoint::GroupAfterNative {
            role,
            requested_elements,
            requested_bytes,
            actual_capacity_elements: actual_elements as u64,
            actual_capacity_bytes,
            ptr: buffer.as_ptr() as usize,
        });
    }
    let actual_error = |e| wrapped(lengths, Phase::Actual, Some(role), known, e);
    res.inspect_actual(role, reported).map_err(actual_error)?;
    let actual = known.ok_or_else(|| actual_error(invariant()))?;
    #[cfg(test)]
    checkpoint(TestPoint::GroupAfterMaterialization { role });
    check_cancel(cancel).map_err(actual_error)?;
    Ok((actual_elements as u64, actual))
}
fn fill_role<T: NativeElement>(
    res: &GroupReservation<'_>,
    role: Role,
    buffer: &mut Vec<T>,
    value: T,
    actual: Option<u64>,
    cancel: &AtomicBool,
) -> G<()> {
    let lengths = res.lengths;
    let n = lengths.elements(role);
    let error = |e| wrapped(lengths, Phase::Initialize, Some(role), actual, e);
    check_cancel(cancel).map_err(error)?;
    let mut offset = 0;
    while offset < n {
        let elements = (n - offset).min(256);
        let work = elements as u128;
        #[cfg(test)]
        checkpoint(TestPoint::GroupBeforeChunk {
            role,
            offset,
            elements,
            work,
        });
        res.job.debit_work(work, cancel).map_err(error)?;
        #[cfg(test)]
        checkpoint(TestPoint::GroupBeforeData {
            role,
            offset,
            elements,
            work,
        });
        #[cfg(test)]
        checkpoint(TestPoint::GroupActualWrite {
            role,
            offset,
            elements,
            ptr: buffer.as_ptr() as usize,
        });
        buffer.resize((offset + elements) as usize, value);
        #[cfg(test)]
        checkpoint(TestPoint::GroupAfterChunk {
            role,
            offset,
            elements,
            work,
        });
        offset += elements;
    }
    Ok(())
}
fn latch_invariant(job: &JobBudgetV1) -> E {
    let mut s = job.ctx.cleanup();
    s.health = H::InvariantUnavailable;
    invariant()
}
fn prepare_role<T: NativeElement>(
    res: &GroupReservation<'_>,
    role: Role,
    raw: &mut Option<NativeBuffer<T>>,
    pending: &mut Option<Arc<OwnerInner<T>>>,
    actual: Option<u64>,
    cancel: &AtomicBool,
) -> G<()> {
    let lengths = res.lengths;
    let error = |e| wrapped(lengths, Phase::PrepareShell, Some(role), actual, e);
    #[cfg(test)]
    checkpoint(TestPoint::GroupBeforeShell { role });
    check_cancel(cancel).map_err(error)?;
    let cap = actual.ok_or_else(|| error(latch_invariant(res.job)))?;
    let buffer = raw.as_mut().ok_or_else(|| error(invariant()))?.get_mut();
    if pending.is_some()
        || buffer.len() as u128 != lengths.elements(role) as u128
        || buffer.capacity() as u128 * size_of::<T>() as u128 != cap as u128
    {
        return Err(error(latch_invariant(res.job)));
    }
    let id = res.prepare_shell(role, cancel).map_err(error)?;
    // Next action is the actual owned Arc allocation. No observer/cancel gap.
    let bytes = raw.as_mut().expect("checked raw holder").take();
    *pending = Some(Arc::new(OwnerInner {
        ctx: Arc::clone(&res.job.ctx),
        id,
        bytes: Some(bytes),
        capacity: cap,
        committed: false,
    }));
    raw.take(); // holder now contains no Vec
    #[cfg(test)]
    checkpoint(TestPoint::GroupAfterShell { role });
    Ok(())
}
fn drop_role<T: NativeElement>(
    role: Role,
    raw: &mut Option<NativeBuffer<T>>,
    pending: &mut Option<Arc<OwnerInner<T>>>,
) {
    if let Some(owner) = pending.take() {
        drop(owner);
        #[cfg(test)]
        checkpoint(TestPoint::GroupAfterVecDrop {
            role,
            prepared: true,
        });
    }
    if let Some(buffer) = raw.take() {
        drop(buffer);
        #[cfg(test)]
        checkpoint(TestPoint::GroupAfterVecDrop {
            role,
            prepared: false,
        });
    }
    #[cfg(not(test))]
    let _ = role;
}
impl Drop for GroupDraft<'_> {
    fn drop(&mut self) {
        if self.res.active == 0 {
            return;
        }
        // Actual destruction of every remaining member BEFORE any group
        // scalar release. Reverse role order; released scratch is absent.
        drop_role(Role::FinalF64, &mut self.value, &mut self.value_arc);
        drop_role(Role::FinalU64, &mut self.index, &mut self.index_arc);
        if let Some(buffer) = self.scratch.take() {
            drop(buffer);
            #[cfg(test)]
            checkpoint(TestPoint::GroupAfterVecDrop {
                role: Role::ScratchU32,
                prepared: false,
            });
        }
        if self.res.release_roles(self.res.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::GroupAfterRollback);
        }
    }
}

// Static role bounds: admission before native draft exists; current live
// native/initialize phase; prepare/commit/rollback with both pending Arc
// headers, all group containers, fixed selected keys/error/receipt and
// record/counter copies. Numeric payload capacities are charged separately.
const _: () = assert!(
    size_of::<OwnerInner<u64>>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner<u64>>()
        <= OWNER_SHELL_BYTES as usize
        && size_of::<OwnerInner<f64>>()
            + 2 * size_of::<usize>()
            + std::mem::align_of::<OwnerInner<f64>>()
            <= OWNER_SHELL_BYTES as usize
);
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<GroupRequestV1>() * 2
        + size_of::<GroupReservation<'static>>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 3
        + size_of::<OwnerEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<GroupErrorV1>() * 2
        + size_of::<E>() * 3
        + size_of::<[Key; 7]>()
        + size_of::<[u64; 3]>()
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 24]>()
        <= SHELL_BYTES as usize
);
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<GroupDraft<'static>>()
        + size_of::<GroupReceiptV1>()
        + size_of::<Reservation<'static>>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 3
        + size_of::<OwnerEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<GroupErrorV1>() * 2
        + size_of::<E>() * 3
        + size_of::<RoleRecord>() * 3
        + size_of::<Vec<u32>>()
        + size_of::<Vec<u64>>()
        + size_of::<Vec<f64>>()
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 24]>()
        <= SHELL_BYTES as usize
);
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<GroupDraft<'static>>()
        + size_of::<GroupPinnedPair<'static>>()
        + size_of::<OwnerInner<u64>>()
        + size_of::<OwnerInner<f64>>()
        + size_of::<GroupReceiptV1>()
        + size_of::<Reservation<'static>>()
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 3
        + size_of::<OwnerEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<RoleRecord>() * 3
        + size_of::<GroupErrorV1>() * 2
        + size_of::<E>() * 3
        + size_of::<[Key; 4]>()
        + size_of::<[u64; 10]>()
        + size_of::<[usize; 24]>()
        <= SHELL_BYTES as usize
);

#[cfg(test)]
#[path = "group_resource.rs"]
mod group_resource;

#[cfg(test)]
#[path = "group-reference-tests.rs"]
mod group_reference_tests;
