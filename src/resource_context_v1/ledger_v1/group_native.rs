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
    fn mask(self) -> u16 {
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
pub enum GroupPhaseV1 {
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

#[derive(Clone, Copy)]
struct RoleSpec {
    primitive: NativePrimitive,
    final_owner: bool,
}
impl RoleSpec {
    const fn new(primitive: NativePrimitive, final_owner: bool) -> Self {
        Self {
            primitive,
            final_owner,
        }
    }
    fn bytes(self, n: u64) -> u128 {
        n as u128 * self.primitive.width()
    }
}
const TABLE3: [RoleSpec; 3] = [
    RoleSpec::new(NativePrimitive::U32, false),
    RoleSpec::new(NativePrimitive::U64, true),
    RoleSpec::new(NativePrimitive::F64, true),
];
struct PhaseReservation<'j, const N: usize> {
    job: &'j JobBudgetV1,
    table: &'static [RoleSpec; N],
    keys: [Key; N],
    lengths: [u64; N],
    active: u16,
    used: u16,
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
struct StageFailure {
    role: Option<usize>,
    phase: Phase,
    error: E,
}
fn stage_error(error: E) -> StageFailure {
    StageFailure {
        role: None,
        phase: if error.code == C::Cancelled {
            Phase::Entry
        } else {
            Phase::Admission
        },
        error,
    }
}
fn bit(role: usize) -> u16 {
    1_u16 << role
}
impl<'j, const N: usize> PhaseReservation<'j, N> {
    fn new(job: &'j JobBudgetV1, table: &'static [RoleSpec; N]) -> Self {
        assert!(N <= 16);
        Self {
            job,
            table,
            keys: [Key {
                slot: 0,
                generation: 0,
            }; N],
            lengths: [0; N],
            active: 0,
            used: 0,
        }
    }
    #[inline(always)]
    fn admit_stage<const R: usize, const F: usize>(
        &mut self,
        roles: [usize; R],
        lengths: [u64; R],
        work_floor: u128,
        cancel: &AtomicBool,
    ) -> Result<(), StageFailure> {
        self.admit_stage_checked::<{ R }, F, false>(roles, lengths, work_floor, cancel)
    }
    fn admit_stage_checked<const R: usize, const F: usize, const PAYLOAD: bool>(
        &mut self,
        roles: [usize; R],
        lengths: [u64; R],
        work_floor: u128,
        cancel: &AtomicBool,
    ) -> Result<(), StageFailure> {
        check_cancel(cancel).map_err(stage_error)?;
        let mut s = self.job.ctx.admission(cancel).map_err(stage_error)?;
        let job = s.job(self.job.key).map_err(stage_error)?;
        if s.pressure_unknown {
            return Err(stage_error(pressure()));
        }
        let mut mask = 0_u16;
        let mut finals = 0_usize;
        for role in roles {
            if role >= N || (mask | self.used | self.active) & bit(role) != 0 {
                s.health = H::InvariantUnavailable;
                return Err(stage_error(invariant()));
            }
            mask |= bit(role);
            if self.table[role].final_owner {
                finals += 1;
            }
        }
        if finals != F {
            s.health = H::InvariantUnavailable;
            return Err(stage_error(invariant()));
        }
        let cap = (u64::MAX as u128)
            .min(usize::MAX as u128)
            .min(isize::MAX as u128);
        let mut bytes = [0_u64; R];
        let mut wide = 0_u128;
        for (i, role) in roles.into_iter().enumerate() {
            let requested = self.table[role].bytes(lengths[i]);
            if requested > cap {
                return Err(StageFailure {
                    role: Some(role),
                    phase: Phase::Admission,
                    error: limit(C::Representation, D::ResidentBytes, None, requested, cap),
                });
            }
            bytes[i] = requested as u64;
            // Each role fits u64, and the compile-time role count cannot exceed 16.
            wide += requested;
        }
        if wide > u64::MAX as u128 {
            return Err(stage_error(limit(
                C::Representation,
                D::ResidentBytes,
                None,
                wide,
                u64::MAX as u128,
            )));
        }
        let total = wide as u64;
        let reservations = LedgerState::select(
            choose_many::<_, { R }>(&s.reservations, D::ReservationSlots),
            &mut s.health,
        )
        .map_err(stage_error)?;
        let owners = LedgerState::select(
            choose_many::<_, { F }>(&s.owners, D::OwnerSlots),
            &mut s.health,
        )
        .map_err(stage_error)?;
        let pins =
            LedgerState::select(choose_many::<_, { F }>(&s.pins, D::PinSlots), &mut s.health)
                .map_err(stage_error)?;
        let policy = s.active_policy;
        let peak = s.ctx_resident(total, &policy).map_err(stage_error)?;
        let local_peak = LedgerState::job_resident(job, total).map_err(stage_error)?;
        let observed = wide + F as u128 * OWNER_SHELL_BYTES as u128;
        s.host(observed, &policy).map_err(stage_error)?;
        s.work(job, work_floor, &policy).map_err(stage_error)?;
        // In the two-final-plane file lane the complete group byte extent
        // is exactly the ingress payload. The old lane is zero-state.
        if PAYLOAD {
            s.payload(job, total, &policy).map_err(stage_error)?;
        }
        let live = job
            .stats
            .live_reservations
            .checked_add(R as u32)
            .ok_or_else(|| {
                stage_error(situated(
                    C::Overflow,
                    Some(D::ReservationSlots),
                    Some(L::Job),
                ))
            })?;
        let pending = s
            .pending
            .checked_add(total)
            .ok_or_else(|| stage_error(invariant()))?;
        let local = job
            .stats
            .pending_bytes
            .checked_add(total)
            .ok_or_else(|| stage_error(invariant()))?;
        let epoch = if policy.adaptive.is_some() {
            s.epoch_pending
                .checked_add(u64::try_from(observed).map_err(|_| stage_error(invariant()))?)
                .ok_or_else(|| stage_error(invariant()))?
        } else {
            s.epoch_pending
        };
        // Every key, counter and cap validated before any install.
        let j = item_mut(&mut s.jobs, self.job.key).ok_or_else(|| stage_error(invariant()))?;
        j.stats.pending_bytes = local;
        j.stats.live_reservations = live;
        j.stats.peak_resident_bytes = j.stats.peak_resident_bytes.max(local_peak);
        s.pending = pending;
        s.peak = s.peak.max(peak);
        s.epoch_pending = epoch;
        let mut f = 0;
        for (i, role) in roles.into_iter().enumerate() {
            let key = reservations[i];
            let requested = bytes[i];
            if self.table[role].final_owner {
                let owner = owners[f];
                let pin = pins[f];
                f += 1;
                install(
                    &mut s.reservations,
                    key,
                    ReservationEntry::Host {
                        job: self.job.key,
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
                        job: self.job.key,
                        owner,
                        ref_count: 0,
                        capacity: requested,
                        live: false,
                    },
                );
            } else {
                install(
                    &mut s.reservations,
                    key,
                    ReservationEntry::Scratch {
                        job: self.job.key,
                        requested,
                        actual: None,
                    },
                );
            }
            self.keys[role] = key;
            self.lengths[role] = lengths[i];
        }
        self.active |= mask;
        self.used |= mask;
        Ok(())
    }
    fn backed(&self, role: usize) -> Reservation<'_> {
        Reservation {
            job: self.job,
            key: self.keys[role],
            active: false,
        }
    }
    fn record(&self, s: &LedgerState, role: usize) -> Option<RoleRecord> {
        if role >= N || self.active & bit(role) == 0 {
            return None;
        }
        let spec = self.table[role];
        let requested = u64::try_from(spec.bytes(self.lengths[role])).ok()?;
        let valid = |actual: Option<u64>| {
            !actual.is_some_and(|a| {
                a < requested || !(a as u128).is_multiple_of(spec.primitive.width())
            })
        };
        match item(&s.reservations, self.keys[role]).copied()? {
            ReservationEntry::Scratch {
                job,
                requested: r,
                actual,
            } if !spec.final_owner && job == self.job.key && r == requested && valid(actual) => {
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
            } if spec.final_owner && job == self.job.key && r == requested && valid(actual) => {
                let capacity = actual.unwrap_or(r);
                let o = item(&s.owners, owner)?;
                let p = item(&s.pins, pin)?;
                if o.committed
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
    fn before_native(&self, role: usize, cancel: &AtomicBool) -> R<()> {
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
    fn inspect_actual(&self, role: usize, reported: u128) -> R<()> {
        let spec = self.table[role];
        let requested = spec.bytes(self.lengths[role]) as u64;
        self.backed(role)
            .inspect_actual_role(requested, reported, !spec.final_owner, true)
    }
    fn prepare_shell(&self, role: usize, cancel: &AtomicBool) -> R<Key> {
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
    fn release_roles(&mut self, mask: u16) -> R<()> {
        if mask == 0 {
            return Ok(());
        }
        let mut s = self.job.ctx.cleanup();
        let cleanup = (|| {
            if mask & self.active != mask {
                return None;
            }
            // First pass: validate and precompute all scalar deltas and the
            // compact exact final keys. No numeric data is read.
            let mut final_keys: [Option<(Key, Key)>; N] = [None; N];
            let mut amount = 0_u64;
            let mut epoch = 0_u64;
            let mut count = 0_u32;
            for role in 0..N {
                if mask & bit(role) == 0 {
                    continue;
                }
                let record = self.record(&s, role)?;
                for prior in 0..role {
                    if mask & bit(prior) != 0 && self.keys[prior] == self.keys[role] {
                        return None;
                    }
                    if let (Some((owner, pin)), Some((po, pp))) =
                        (record.final_keys, final_keys[prior])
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
                final_keys[role] = record.final_keys;
            }
            let j = *item(&s.jobs, self.job.key)?;
            let pending = s.pending.checked_sub(amount)?;
            let local = j.stats.pending_bytes.checked_sub(amount)?;
            let reservations = j.stats.live_reservations.checked_sub(count)?;
            let epoch_pending = s.epoch_pending.checked_sub(epoch)?;
            let j = item_mut(&mut s.jobs, self.job.key)?;
            j.stats.pending_bytes = local;
            j.stats.live_reservations = reservations;
            s.pending = pending;
            s.epoch_pending = epoch_pending;
            for (role, final_keys) in final_keys.into_iter().enumerate() {
                if mask & bit(role) == 0 {
                    continue;
                }
                release_validated(&mut s.reservations, self.keys[role]);
                if let Some((owner, pin)) = final_keys {
                    release_validated(&mut s.owners, owner);
                    release_validated(&mut s.pins, pin);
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
    fn commit_set<const F: usize>(
        &mut self,
        mut members: [PendingCommitMember<'_>; F],
        cancel: &AtomicBool,
    ) -> R<[Key; F]> {
        let mut s = self.job.ctx.admission(cancel)?;
        let prepared = (|| {
            let mut keys = [CommitKeyRecord::EMPTY; F];
            let mut total = 0_u64;
            let mut mask = 0_u16;
            for (i, m) in members.iter().enumerate() {
                if m.role >= N || mask & bit(m.role) != 0 {
                    return None;
                }
                mask |= bit(m.role);
                let rec = self.record(&s, m.role)?;
                let (owner, pin) = rec.final_keys?;
                let actual = rec.actual?;
                if !rec.shell_materialized
                    || !m.matches(
                        self.job,
                        self.table[m.role],
                        owner,
                        actual,
                        self.lengths[m.role],
                    )
                {
                    return None;
                }
                for prior in &keys[..i] {
                    if prior.owner == owner
                        || prior.pin == pin
                        || self.keys[prior.role] == self.keys[m.role]
                    {
                        return None;
                    }
                }
                total = total.checked_add(actual)?;
                keys[i] = CommitKeyRecord {
                    role: m.role,
                    owner,
                    pin,
                    actual,
                };
            }
            if mask != self.active {
                return None;
            }
            let job = s.job(self.job.key).ok()?;
            Some((
                keys,
                s.pending.checked_sub(total)?,
                s.committed.checked_add(total)?,
                job.stats.pending_bytes.checked_sub(total)?,
                job.stats.pinned_bytes.checked_add(total)?,
                job.stats.live_reservations.checked_sub(F as u32)?,
                job.stats.distinct_pins.checked_add(F as u32)?,
            ))
        })();
        let Some((keys, pending, committed, local, pinned, reservations, pins)) = prepared else {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        };
        // Every member and all counters validated. No fallible operation,
        // callback, or cancellation check between these scalar assignments.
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
        for (k, m) in keys.iter().zip(&mut members) {
            s.owners[k.owner.slot as usize].entry = Some(OwnerEntry {
                capacity: k.actual,
                committed: true,
            });
            s.pins[k.pin.slot as usize].entry = Some(PinEntry {
                job: self.job.key,
                owner: k.owner,
                ref_count: 1,
                capacity: k.actual,
                live: true,
            });
            release_validated(&mut s.reservations, self.keys[k.role]);
            *m.committed = true;
        }
        self.active = 0;
        Ok(keys.map(|k| k.pin))
    }
}
#[derive(Clone, Copy)]
struct CommitKeyRecord {
    role: usize,
    owner: Key,
    pin: Key,
    actual: u64,
}
impl CommitKeyRecord {
    const EMPTY: Self = Self {
        role: 0,
        owner: Key {
            slot: 0,
            generation: 0,
        },
        pin: Key {
            slot: 0,
            generation: 0,
        },
        actual: 0,
    };
}
struct PendingCommitMember<'a> {
    role: usize,
    ctx: &'a Arc<ContextInner>,
    id: Key,
    capacity: u64,
    metadata: Option<(u64, u128)>,
    primitive: NativePrimitive,
    committed: &'a mut bool,
}
impl<'a> PendingCommitMember<'a> {
    fn from_unique<T: NativeElement>(role: usize, owner: &'a mut OwnerInner<T>) -> Self {
        let metadata = owner.bytes.as_ref().map(|v| {
            (
                v.len() as u64,
                v.capacity() as u128 * size_of::<T>() as u128,
            )
        });
        Self {
            role,
            ctx: &owner.ctx,
            id: owner.id,
            capacity: owner.capacity,
            metadata,
            primitive: T::PRIMITIVE,
            committed: &mut owner.committed,
        }
    }
    fn matches(&self, job: &JobBudgetV1, spec: RoleSpec, id: Key, actual: u64, n: u64) -> bool {
        Arc::ptr_eq(self.ctx, &job.ctx)
            && self.id == id
            && self.capacity == actual
            && !*self.committed
            && self.primitive == spec.primitive
            && self.metadata == Some((n, actual as u128))
    }
}
fn release_validated<T>(slots: &mut [Slot<T>], key: Key) {
    let slot = &mut slots[key.slot as usize];
    slot.entry = None;
    slot.retired = slot.generation == u64::MAX;
}

// Exact original three-role adapter. The only underlying reservation state is
// the shared fixed-schema core; the original lengths remain for diagnostics.
struct GroupReservation<'j> {
    core: PhaseReservation<'j, 3>,
    lengths: GroupLengthsV1,
}
impl<'j> std::ops::Deref for GroupReservation<'j> {
    type Target = PhaseReservation<'j, 3>;
    fn deref(&self) -> &Self::Target {
        &self.core
    }
}
impl std::ops::DerefMut for GroupReservation<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.core
    }
}
impl GroupReservation<'_> {
    fn record(&self, s: &LedgerState, role: Role) -> Option<RoleRecord> {
        self.core.record(s, role.index())
    }
    fn before_native(&self, role: Role, cancel: &AtomicBool) -> R<()> {
        self.core.before_native(role.index(), cancel)
    }
    fn inspect_actual(&self, role: Role, reported: u128) -> R<()> {
        self.core.inspect_actual(role.index(), reported)
    }
    fn prepare_shell(&self, role: Role, cancel: &AtomicBool) -> R<Key> {
        self.core.prepare_shell(role.index(), cancel)
    }
    fn release_roles(&mut self, mask: u16) -> R<()> {
        self.core.release_roles(mask)
    }
    fn commit_pair(
        &mut self,
        indices: &mut OwnerInner<u64>,
        values: &mut OwnerInner<f64>,
        cancel: &AtomicBool,
    ) -> R<[Key; 2]> {
        self.core.commit_set(
            [
                PendingCommitMember::from_unique(1, indices),
                PendingCommitMember::from_unique(2, values),
            ],
            cancel,
        )
    }
}
impl JobBudgetV1 {
    fn reserve_group(
        &self,
        request: GroupRequestV1,
        cancel: &AtomicBool,
    ) -> G<GroupReservation<'_>> {
        let lengths = request.lengths;
        let mut core = PhaseReservation::new(self, &TABLE3);
        core.admit_stage::<3, 2>(
            [0, 1, 2],
            [lengths.scratch_u32, lengths.final_u64, lengths.final_f64],
            request.work_floor,
            cancel,
        )
        .map_err(|e| {
            wrapped(
                lengths,
                e.phase,
                e.role.map(|r| Role::ALL[r]),
                None,
                e.error,
            )
        })?;
        Ok(GroupReservation { core, lengths })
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
        release_scratch_shared(
            &mut self.res.core,
            RoleOp::old(role),
            &mut self.scratch,
            self.actual_bytes[0],
            cancel,
        )
        .map_err(|e| old_failure(lengths, role, e))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicRoleV1 {
    P,
    Q,
    Parent,
    Ancestor,
    Mark,
    Count,
    LPtr,
    LRows,
    IncPtr,
    IncPairs,
}
impl SymbolicRoleV1 {
    const ALL: [Self; 10] = [
        Self::P,
        Self::Q,
        Self::Parent,
        Self::Ancestor,
        Self::Mark,
        Self::Count,
        Self::LPtr,
        Self::LRows,
        Self::IncPtr,
        Self::IncPairs,
    ];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicStageV1 {
    Tree,
    Count,
    Emit,
    Incidence,
    Commit,
}
use SymbolicStageV1 as Stage;
#[derive(Clone, Copy)]
enum Lane {
    Prototype,
    Symbolic(Stage),
    Numeric,
    Iterative,
    Mna,
    MnaSolve,
    MnaStructure(NativeMnaStageV1, NativeMnaStructureRoleV1),
    MnaEvaluation(NativeMnaEvaluationRoleV1),
    MnaCorrection(NativeMnaCorrectionRoleV1),
    Defect(NativeCscDefectRoleV1),
    CscRank(NativeCscRankRoleV1),
    CscLu,
    DenseLu(NativeDenseLuRoleV1),
    DenseChol(NativeDenseCholRoleV1),
    DenseQr(NativeDenseQrRoleV1),
    ComplexFile,
    Fft,
    MnaVoltageGauge(NativeMnaVoltageGaugeRoleV1),
    MnaPhysical(NativeMnaPhysicalAuditRoleV1),
    DrivePwl,
    Rlc(NativeRlcPhaseV1, NativeRlcStageV1, NativeRlcRoleV1),
}
#[derive(Clone, Copy)]
struct RoleOp {
    lane: Lane,
    role: usize,
}
impl RoleOp {
    fn old(role: Role) -> Self {
        Self {
            lane: Lane::Prototype,
            role: role.index(),
        }
    }
    fn symbolic(stage: Stage, role: usize) -> Self {
        Self {
            lane: Lane::Symbolic(stage),
            role,
        }
    }
    fn numeric(role: usize) -> Self {
        Self {
            lane: Lane::Numeric,
            role,
        }
    }
    fn iterative(role: usize) -> Self {
        Self {
            lane: Lane::Iterative,
            role,
        }
    }
    fn mna(role: usize) -> Self {
        Self {
            lane: Lane::Mna,
            role,
        }
    }
    fn defect(public_role: NativeCscDefectRoleV1, role: usize) -> Self {
        Self {
            lane: Lane::Defect(public_role),
            role,
        }
    }
    fn csc_lu(role: usize) -> Self {
        Self {
            lane: Lane::CscLu,
            role,
        }
    }
    fn dense_lu(role: NativeDenseLuRoleV1, slot: usize) -> Self {
        Self {
            lane: Lane::DenseLu(role),
            role: slot,
        }
    }
    fn dense_chol(role: NativeDenseCholRoleV1, slot: usize) -> Self {
        Self {
            lane: Lane::DenseChol(role),
            role: slot,
        }
    }
    fn dense_qr(role: NativeDenseQrRoleV1, slot: usize) -> Self {
        Self {
            lane: Lane::DenseQr(role),
            role: slot,
        }
    }

    fn csc_rank(public_role: NativeCscRankRoleV1, role: usize) -> Self {
        Self {
            lane: Lane::CscRank(public_role),
            role,
        }
    }
    fn mna_voltage_gauge(public_role: NativeMnaVoltageGaugeRoleV1, role: usize) -> Self {
        Self {
            lane: Lane::MnaVoltageGauge(public_role),
            role,
        }
    }
    fn mna_correction(public_role: NativeMnaCorrectionRoleV1, role: usize) -> Self {
        Self {
            lane: Lane::MnaCorrection(public_role),
            role,
        }
    }
    fn mna_evaluation(public_role: NativeMnaEvaluationRoleV1, role: usize) -> Self {
        Self {
            lane: Lane::MnaEvaluation(public_role),
            role,
        }
    }
    fn mna_structure(
        stage: NativeMnaStageV1,
        public_role: NativeMnaStructureRoleV1,
        role: usize,
    ) -> Self {
        Self {
            lane: Lane::MnaStructure(stage, public_role),
            role,
        }
    }
    fn mna_solve(role: usize) -> Self {
        Self {
            lane: Lane::MnaSolve,
            role,
        }
    }
    fn rlc(
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        public_role: NativeRlcRoleV1,
        role: usize,
    ) -> Self {
        Self {
            lane: Lane::Rlc(phase, stage, public_role),
            role,
        }
    }
    #[cfg(test)]
    fn before_native(self, requested_elements: u64, requested_bytes: u64) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(role) => checkpoint(TestPoint::NativeDenseLuBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::DenseChol(role) => checkpoint(TestPoint::NativeDenseCholBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::Fft => checkpoint(TestPoint::NativeFftBeforeNative {
                plane: self.role,
                requested_elements,
                requested_bytes,
            }),
            Lane::ComplexFile => checkpoint(TestPoint::NativeComplexFileBeforeNative {
                plane: self.role,
                requested_elements,
                requested_bytes,
            }),
            Lane::DenseQr(role) => checkpoint(TestPoint::NativeDenseQrBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::DrivePwl => checkpoint(TestPoint::MnaDrivePwlBeforeNative {
                requested_elements,
                requested_bytes,
            }),
            Lane::MnaPhysical(role) => checkpoint(TestPoint::MnaPhysicalBeforeNative {
                role,
                requested_elements,
                requested_bytes: u128::from(requested_bytes),
            }),
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::CscRank(role) => checkpoint(TestPoint::NativeCscRankBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::MnaVoltageGauge(role) => {
                checkpoint(TestPoint::NativeMnaVoltageGaugeBeforeNative {
                    role,
                    requested_elements,
                    requested_bytes,
                })
            }
            Lane::MnaCorrection(role) => checkpoint(TestPoint::MnaCorrectionBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::MnaEvaluation(role) => checkpoint(TestPoint::MnaEvaluationBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::MnaStructure(_, role) => checkpoint(TestPoint::MnaStructureBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::Rlc(phase, stage, role) => checkpoint(TestPoint::RlcBeforeNative {
                phase,
                stage,
                role,
                requested_elements,
                requested_bytes,
            }),
            Lane::Prototype => checkpoint(TestPoint::GroupBeforeNative {
                role: Role::ALL[self.role],
                requested_elements,
                requested_bytes,
            }),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicBeforeNative {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
                requested_elements,
                requested_bytes,
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresBeforeNative {
                role: self.role,
                requested_elements,
                requested_bytes,
            }),
            Lane::Mna => checkpoint(TestPoint::MnaBeforeNative {
                role: self.role,
                requested_elements,
                requested_bytes,
            }),
            Lane::MnaSolve => checkpoint(TestPoint::MnaSolveBeforeNative {
                role: self.role,
                requested_elements,
                requested_bytes,
            }),
            Lane::Numeric => checkpoint(TestPoint::ContextLltBeforeNative {
                role: self.role,
                requested_elements,
                requested_bytes,
            }),
        }
    }
    #[cfg(test)]
    fn after_native(
        self,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    ) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(role) => checkpoint(TestPoint::NativeDenseLuAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::DenseChol(role) => checkpoint(TestPoint::NativeDenseCholAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::Fft => checkpoint(TestPoint::NativeFftAfterNative {
                plane: self.role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::ComplexFile => checkpoint(TestPoint::NativeComplexFileAfterNative {
                plane: self.role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::DenseQr(role) => checkpoint(TestPoint::NativeDenseQrAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::DrivePwl => checkpoint(TestPoint::MnaDrivePwlAfterNative {
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::CscRank(role) => checkpoint(TestPoint::NativeCscRankAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::MnaVoltageGauge(role) => {
                checkpoint(TestPoint::NativeMnaVoltageGaugeAfterNative {
                    role,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ptr,
                })
            }
            Lane::MnaCorrection(role) => checkpoint(TestPoint::MnaCorrectionAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::MnaEvaluation(role) => checkpoint(TestPoint::MnaEvaluationAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::MnaStructure(_, role) => checkpoint(TestPoint::MnaStructureAfterNative {
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::Rlc(phase, stage, role) => checkpoint(TestPoint::RlcAfterNative {
                phase,
                stage,
                role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::Prototype => checkpoint(TestPoint::GroupAfterNative {
                role: Role::ALL[self.role],
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicAfterNative {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresAfterNative {
                role: self.role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::Mna => checkpoint(TestPoint::MnaAfterNative {
                role: self.role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::MnaSolve => checkpoint(TestPoint::MnaSolveAfterNative {
                role: self.role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
            Lane::Numeric => checkpoint(TestPoint::ContextLltAfterNative {
                role: self.role,
                requested_elements,
                requested_bytes,
                actual_capacity_elements,
                actual_capacity_bytes,
                ptr,
            }),
        }
    }
    #[cfg(test)]
    fn materialized(self) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(role) => {
                checkpoint(TestPoint::NativeDenseLuAfterMaterialization { role })
            }
            Lane::DenseChol(role) => {
                checkpoint(TestPoint::NativeDenseCholAfterMaterialization { role })
            }
            Lane::Fft => checkpoint(TestPoint::NativeFftAfterMaterialized { plane: self.role }),
            Lane::ComplexFile => {
                checkpoint(TestPoint::NativeComplexFileAfterMaterialized { plane: self.role })
            }
            Lane::DenseQr(role) => {
                checkpoint(TestPoint::NativeDenseQrAfterMaterialization { role })
            }
            Lane::DrivePwl => checkpoint(TestPoint::MnaDrivePwlAfterMaterialization),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectAfterMaterialization { role }),
            Lane::CscRank(_) => {}
            Lane::MnaVoltageGauge(_) => {}
            Lane::MnaCorrection(_) => {}
            Lane::MnaEvaluation(_) => {}
            Lane::MnaStructure(stage, role) => {
                checkpoint(TestPoint::MnaStructureAfterMaterialization { stage, role })
            }
            Lane::Rlc(phase, stage, role) => {
                checkpoint(TestPoint::RlcAfterMaterialization { phase, stage, role })
            }
            Lane::Prototype => checkpoint(TestPoint::GroupAfterMaterialization {
                role: Role::ALL[self.role],
            }),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicAfterMaterialization {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresAfterMaterialization { role: self.role }),
            Lane::Mna => checkpoint(TestPoint::MnaAfterMaterialization { role: self.role }),
            Lane::MnaSolve => {
                checkpoint(TestPoint::MnaSolveAfterMaterialization { role: self.role })
            }
            Lane::Numeric => {
                checkpoint(TestPoint::ContextLltAfterMaterialization { role: self.role })
            }
        }
    }
    #[cfg(test)]
    fn before_chunk(self, offset: u64, elements: u64, work: u128) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(_) => unreachable!("dense LU uses shared prepaid core"),
            Lane::DenseChol(_) => unreachable!("dense Cholesky uses shared prepaid core"),
            Lane::Fft | Lane::ComplexFile | Lane::DenseQr(_) => {
                unreachable!("dense QR uses shared prepaid core")
            }
            Lane::DrivePwl => unreachable!("PWL owns its paid row initialization"),
            Lane::MnaPhysical(_) => {}
            Lane::Prototype => checkpoint(TestPoint::GroupBeforeChunk {
                role: Role::ALL[self.role],
                offset,
                elements,
                work,
            }),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicBeforeChunk {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
                offset,
                elements,
                work,
            }),
            Lane::Iterative
            | Lane::Mna
            | Lane::MnaSolve
            | Lane::MnaStructure(..)
            | Lane::MnaEvaluation(..)
            | Lane::MnaCorrection(..)
            | Lane::Defect(..)
            | Lane::CscRank(..)
            | Lane::MnaVoltageGauge(..)
            | Lane::Rlc(..) => {
                unreachable!("GMRES/MNA have own paid scratch initialization")
            }
            Lane::Numeric => checkpoint(TestPoint::ContextLltBeforeWrite {
                role: self.role,
                offset,
                elements,
                work,
            }),
        }
    }
    #[cfg(test)]
    fn before_data(self, offset: u64, elements: u64, work: u128) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(_) => unreachable!("dense LU uses shared prepaid core"),
            Lane::DenseChol(_) => unreachable!("dense Cholesky uses shared prepaid core"),
            Lane::Fft | Lane::ComplexFile | Lane::DenseQr(_) => {
                unreachable!("dense QR uses shared prepaid core")
            }
            Lane::DrivePwl => unreachable!("PWL owns its paid row initialization"),
            Lane::MnaPhysical(_) => {}
            Lane::Prototype => checkpoint(TestPoint::GroupBeforeData {
                role: Role::ALL[self.role],
                offset,
                elements,
                work,
            }),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicBeforeData {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
                offset,
                elements,
                work,
            }),
            Lane::Iterative
            | Lane::Mna
            | Lane::MnaSolve
            | Lane::MnaStructure(..)
            | Lane::MnaEvaluation(..)
            | Lane::MnaCorrection(..)
            | Lane::Defect(..)
            | Lane::CscRank(..)
            | Lane::MnaVoltageGauge(..)
            | Lane::Rlc(..) => {
                unreachable!("GMRES/MNA have own paid scratch initialization")
            }
            Lane::Numeric => checkpoint(TestPoint::ContextLltBeforeWrite {
                role: self.role,
                offset,
                elements,
                work,
            }),
        }
    }
    #[cfg(test)]
    fn after_chunk(self, offset: u64, elements: u64, work: u128) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(_) => unreachable!("dense LU uses shared prepaid core"),
            Lane::DenseChol(_) => unreachable!("dense Cholesky uses shared prepaid core"),
            Lane::Fft | Lane::ComplexFile | Lane::DenseQr(_) => {
                unreachable!("dense QR uses shared prepaid core")
            }
            Lane::DrivePwl => unreachable!("PWL owns its paid row initialization"),
            Lane::MnaPhysical(_) => {}
            Lane::Prototype => checkpoint(TestPoint::GroupAfterChunk {
                role: Role::ALL[self.role],
                offset,
                elements,
                work,
            }),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicAfterChunk {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
                offset,
                elements,
                work,
            }),
            Lane::Iterative
            | Lane::Mna
            | Lane::MnaSolve
            | Lane::MnaStructure(..)
            | Lane::MnaEvaluation(..)
            | Lane::MnaCorrection(..)
            | Lane::Defect(..)
            | Lane::CscRank(..)
            | Lane::MnaVoltageGauge(..)
            | Lane::Rlc(..) => {
                unreachable!("GMRES/MNA have own paid scratch initialization")
            }
            Lane::Numeric => checkpoint(TestPoint::ContextLltAfterWrite {
                role: self.role,
                offset,
                elements,
                work,
            }),
        }
    }
    #[cfg(test)]
    fn before_scratch_drop(self) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(_) => unreachable!("dense LU has no scratch role"),
            Lane::DenseChol(_) => unreachable!("dense Cholesky has no scratch role"),
            Lane::Fft | Lane::ComplexFile => unreachable!("planar pair has no scratch"),
            Lane::DenseQr(role) => checkpoint(TestPoint::NativeDenseQrBeforeScratchDrop { role }),
            Lane::DrivePwl => unreachable!("PWL owns its paid row initialization"),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectBeforeScratchDrop { role }),
            Lane::CscRank(role) => checkpoint(TestPoint::NativeCscRankBeforeScratchDrop { role }),
            Lane::MnaVoltageGauge(role) => {
                checkpoint(TestPoint::NativeMnaVoltageGaugeBeforeScratchDrop { role })
            }
            Lane::MnaCorrection(_) => {}
            Lane::MnaEvaluation(_) => {}
            Lane::MnaStructure(stage, role) => {
                checkpoint(TestPoint::MnaStructureBeforeScratchDrop { stage, role })
            }
            Lane::Rlc(phase, stage, role) => {
                checkpoint(TestPoint::RlcBeforeScratchDrop { phase, stage, role })
            }
            Lane::Prototype => checkpoint(TestPoint::GroupBeforeScratchDrop),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicBeforeScratchDrop {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresBeforeScratchDrop { role: self.role }),
            Lane::Mna => checkpoint(TestPoint::MnaBeforeScratchDrop { role: self.role }),
            Lane::MnaSolve => checkpoint(TestPoint::MnaSolveBeforeScratchDrop { role: self.role }),
            Lane::Numeric => checkpoint(TestPoint::ContextLltBeforeScratchDrop { role: self.role }),
        }
    }
    #[cfg(test)]
    fn after_scratch_drop(self) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(_) => unreachable!("dense LU has no scratch role"),
            Lane::DenseChol(_) => unreachable!("dense Cholesky has no scratch role"),
            Lane::Fft | Lane::ComplexFile => unreachable!("planar pair has no scratch"),
            Lane::DenseQr(role) => checkpoint(TestPoint::NativeDenseQrAfterScratchDrop { role }),
            Lane::DrivePwl => unreachable!("PWL owns its paid row initialization"),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectAfterScratchDrop { role }),
            Lane::CscRank(role) => checkpoint(TestPoint::NativeCscRankAfterScratchDrop { role }),
            Lane::MnaVoltageGauge(role) => {
                checkpoint(TestPoint::NativeMnaVoltageGaugeAfterScratchDrop { role })
            }
            Lane::MnaCorrection(_) => {}
            Lane::MnaEvaluation(_) => {}
            Lane::MnaStructure(stage, role) => {
                checkpoint(TestPoint::MnaStructureAfterScratchDrop { stage, role })
            }
            Lane::Rlc(phase, stage, role) => {
                checkpoint(TestPoint::RlcAfterScratchDrop { phase, stage, role })
            }
            Lane::Prototype => checkpoint(TestPoint::GroupAfterScratchDrop),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicAfterScratchDrop {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresAfterScratchDrop { role: self.role }),
            Lane::Mna => checkpoint(TestPoint::MnaAfterScratchDrop { role: self.role }),
            Lane::MnaSolve => checkpoint(TestPoint::MnaSolveAfterScratchDrop { role: self.role }),
            Lane::Numeric => checkpoint(TestPoint::ContextLltAfterScratchDrop { role: self.role }),
        }
    }
    #[cfg(test)]
    fn after_scratch_release(self) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(_) => unreachable!("dense LU has no scratch role"),
            Lane::DenseChol(_) => unreachable!("dense Cholesky has no scratch role"),
            Lane::Fft | Lane::ComplexFile => unreachable!("planar pair has no scratch"),
            Lane::DenseQr(role) => checkpoint(TestPoint::NativeDenseQrAfterScratchRelease { role }),
            Lane::DrivePwl => unreachable!("PWL owns its paid row initialization"),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectAfterScratchRelease { role }),
            Lane::CscRank(role) => checkpoint(TestPoint::NativeCscRankAfterScratchRelease { role }),
            Lane::MnaVoltageGauge(role) => {
                checkpoint(TestPoint::NativeMnaVoltageGaugeAfterScratchRelease { role })
            }
            Lane::MnaCorrection(role) => {
                checkpoint(TestPoint::MnaCorrectionAfterScratchRelease { role })
            }
            Lane::MnaEvaluation(role) => {
                checkpoint(TestPoint::MnaEvaluationAfterScratchRelease { role })
            }
            Lane::MnaStructure(..) => checkpoint(TestPoint::MnaStructureAfterScratchRelease),
            Lane::Rlc(phase, stage, role) => {
                checkpoint(TestPoint::RlcAfterScratchRelease { phase, stage, role })
            }
            Lane::Prototype => checkpoint(TestPoint::GroupAfterScratchRelease),
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicAfterScratchRelease {
                stage,
                role: SymbolicRoleV1::ALL[self.role],
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresAfterScratchRelease { role: self.role }),
            Lane::Mna => checkpoint(TestPoint::MnaAfterScratchRelease { role: self.role }),
            Lane::MnaSolve => {
                checkpoint(TestPoint::MnaSolveAfterScratchRelease { role: self.role })
            }
            Lane::Numeric => {
                checkpoint(TestPoint::ContextLltAfterScratchRelease { role: self.role })
            }
        }
    }
    #[cfg(test)]
    fn before_shell(self) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(role) => checkpoint(TestPoint::NativeDenseLuBeforePrepare { role }),
            Lane::DenseChol(role) => checkpoint(TestPoint::NativeDenseCholBeforePrepare { role }),
            Lane::Fft => checkpoint(TestPoint::NativeFftBeforePrepare { plane: self.role }),
            Lane::ComplexFile => {
                checkpoint(TestPoint::NativeComplexFileBeforePrepare { plane: self.role })
            }
            Lane::DenseQr(role) => checkpoint(TestPoint::NativeDenseQrBeforePrepare { role }),
            Lane::DrivePwl => checkpoint(TestPoint::MnaDrivePwlBeforeOwnerShell),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectBeforeOwnerShell { role }),
            Lane::CscRank(_) => unreachable!("rank has only scratch"),
            Lane::MnaVoltageGauge(_) => unreachable!("rank has only scratch"),
            Lane::MnaCorrection(role) => {
                checkpoint(TestPoint::MnaCorrectionBeforeOwnerShell { role })
            }
            Lane::MnaEvaluation(role) => {
                checkpoint(TestPoint::MnaEvaluationBeforeOwnerShell { role })
            }
            Lane::MnaStructure(_, role) => {
                checkpoint(TestPoint::MnaStructureBeforeOwnerShell { role })
            }
            Lane::Rlc(phase, stage, role) => {
                checkpoint(TestPoint::RlcBeforeShell { phase, stage, role })
            }
            Lane::Prototype => checkpoint(TestPoint::GroupBeforeShell {
                role: Role::ALL[self.role],
            }),
            Lane::Symbolic(_) => checkpoint(TestPoint::SymbolicBeforeShell {
                role: SymbolicRoleV1::ALL[self.role],
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresBeforeShell { role: self.role }),
            Lane::Mna => checkpoint(TestPoint::MnaBeforeShell { role: self.role }),
            Lane::MnaSolve => checkpoint(TestPoint::MnaSolveBeforeShell { role: self.role }),
            Lane::Numeric => checkpoint(TestPoint::ContextLltBeforeShell { role: self.role }),
        }
    }
    #[cfg(test)]
    fn after_shell(self) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(role) => checkpoint(TestPoint::NativeDenseLuAfterPrepare { role }),
            Lane::DenseChol(role) => checkpoint(TestPoint::NativeDenseCholAfterPrepare { role }),
            Lane::Fft => checkpoint(TestPoint::NativeFftAfterPrepare { plane: self.role }),
            Lane::ComplexFile => {
                checkpoint(TestPoint::NativeComplexFileAfterPrepare { plane: self.role })
            }
            Lane::DenseQr(role) => checkpoint(TestPoint::NativeDenseQrAfterPrepare { role }),
            Lane::DrivePwl => checkpoint(TestPoint::MnaDrivePwlAfterOwnerShell),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectAfterOwnerShell { role }),
            Lane::CscRank(_) => unreachable!("rank has only scratch"),
            Lane::MnaVoltageGauge(_) => unreachable!("rank has only scratch"),
            Lane::MnaCorrection(role) => {
                checkpoint(TestPoint::MnaCorrectionAfterOwnerShell { role })
            }
            Lane::MnaEvaluation(role) => {
                checkpoint(TestPoint::MnaEvaluationAfterOwnerShell { role })
            }
            Lane::MnaStructure(_, role) => {
                checkpoint(TestPoint::MnaStructureAfterOwnerShell { role })
            }
            Lane::Rlc(phase, stage, role) => {
                checkpoint(TestPoint::RlcAfterShell { phase, stage, role })
            }
            Lane::Prototype => checkpoint(TestPoint::GroupAfterShell {
                role: Role::ALL[self.role],
            }),
            Lane::Symbolic(_) => checkpoint(TestPoint::SymbolicAfterShell {
                role: SymbolicRoleV1::ALL[self.role],
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresAfterShell { role: self.role }),
            Lane::Mna => checkpoint(TestPoint::MnaAfterShell { role: self.role }),
            Lane::MnaSolve => checkpoint(TestPoint::MnaSolveAfterShell { role: self.role }),
            Lane::Numeric => checkpoint(TestPoint::ContextLltAfterShell { role: self.role }),
        }
    }
    #[cfg(test)]
    fn after_drop(self, prepared: bool) {
        match self.lane {
            Lane::CscLu => {}
            Lane::DenseLu(role) => {
                checkpoint(TestPoint::NativeDenseLuAfterVecDrop { role, prepared })
            }
            Lane::DenseChol(role) => {
                checkpoint(TestPoint::NativeDenseCholAfterVecDrop { role, prepared })
            }
            Lane::Fft => checkpoint(TestPoint::NativeFftAfterVecDrop {
                plane: self.role,
                prepared,
            }),
            Lane::ComplexFile => checkpoint(TestPoint::NativeComplexFileAfterVecDrop {
                plane: self.role,
                prepared,
            }),
            Lane::DenseQr(role) => {
                checkpoint(TestPoint::NativeDenseQrAfterVecDrop { role, prepared })
            }
            Lane::DrivePwl => checkpoint(TestPoint::MnaDrivePwlAfterDrop { prepared }),
            Lane::MnaPhysical(_) => {}
            Lane::Defect(role) => checkpoint(TestPoint::CscDefectAfterVecDrop { role, prepared }),
            Lane::CscRank(_) => unreachable!("rank uses explicit actual scratch rollback"),
            Lane::MnaVoltageGauge(_) => unreachable!("rank uses explicit actual scratch rollback"),
            Lane::MnaCorrection(_) => {}
            Lane::MnaEvaluation(_) => {}
            Lane::MnaStructure(stage, role) => checkpoint(TestPoint::MnaStructureAfterVecDrop {
                stage,
                role,
                prepared,
            }),
            Lane::Rlc(phase, stage, role) => checkpoint(TestPoint::RlcAfterVecDrop {
                phase,
                stage,
                role,
                prepared,
            }),
            Lane::Prototype => checkpoint(TestPoint::GroupAfterVecDrop {
                role: Role::ALL[self.role],
                prepared,
            }),
            Lane::Symbolic(_) => checkpoint(TestPoint::SymbolicAfterVecDrop {
                role: SymbolicRoleV1::ALL[self.role],
                prepared,
            }),
            Lane::Iterative => checkpoint(TestPoint::GmresAfterVecDrop {
                role: self.role,
                prepared,
            }),
            Lane::Mna => checkpoint(TestPoint::MnaAfterVecDrop {
                role: self.role,
                prepared,
            }),
            Lane::MnaSolve => checkpoint(TestPoint::MnaSolveAfterVecDrop {
                role: self.role,
                prepared,
            }),
            Lane::Numeric => checkpoint(TestPoint::ContextLltAfterVecDrop {
                role: self.role,
                prepared,
            }),
        }
    }
}
struct RoleFailure {
    phase: Phase,
    actual: Option<u64>,
    error: E,
}
fn failure(phase: Phase, actual: Option<u64>, error: E) -> RoleFailure {
    RoleFailure {
        phase,
        actual,
        error,
    }
}
fn allocate_shared<T: NativeElement, const N: usize>(
    res: &PhaseReservation<'_, N>,
    op: RoleOp,
    holder: &mut Option<NativeBuffer<T>>,
    cancel: &AtomicBool,
) -> Result<(u64, u64), RoleFailure> {
    let role = op.role;
    let requested_elements = res.lengths[role];
    let spec = res.table[role];
    let native_error = |e| failure(Phase::Native, None, e);
    if T::PRIMITIVE != spec.primitive || holder.is_some() {
        return Err(native_error(latch_invariant(res.job)));
    }
    res.before_native(role, cancel).map_err(native_error)?;
    #[cfg(test)]
    op.before_native(requested_elements, spec.bytes(requested_elements) as u64);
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
    if let Some(actual) = known {
        op.after_native(
            requested_elements,
            spec.bytes(requested_elements) as u64,
            actual_elements as u64,
            actual,
            buffer.as_ptr() as usize,
        );
    }
    let actual_error = |e| failure(Phase::Actual, known, e);
    res.inspect_actual(role, reported).map_err(actual_error)?;
    let actual = known.ok_or_else(|| actual_error(invariant()))?;
    #[cfg(test)]
    op.materialized();
    check_cancel(cancel).map_err(actual_error)?;
    Ok((actual_elements as u64, actual))
}
fn fill_shared<T: NativeElement, const N: usize>(
    res: &PhaseReservation<'_, N>,
    op: RoleOp,
    buffer: &mut Vec<T>,
    value: T,
    actual: Option<u64>,
    cancel: &AtomicBool,
) -> Result<(), RoleFailure> {
    let role = op.role;
    let n = res.lengths[role];
    let error = |e| failure(Phase::Initialize, actual, e);
    check_cancel(cancel).map_err(error)?;
    if T::PRIMITIVE != res.table[role].primitive {
        return Err(error(latch_invariant(res.job)));
    }
    let mut offset = 0;
    while offset < n {
        let elements = (n - offset).min(256);
        let work = elements as u128;
        #[cfg(test)]
        op.before_chunk(offset, elements, work);
        res.job.debit_work(work, cancel).map_err(error)?;
        #[cfg(test)]
        op.before_data(offset, elements, work);
        #[cfg(test)]
        match op.lane {
            Lane::Prototype => checkpoint(TestPoint::GroupActualWrite {
                role: Role::ALL[op.role],
                offset,
                elements,
                ptr: buffer.as_ptr() as usize,
            }),
            Lane::Numeric
            | Lane::Iterative
            | Lane::Mna
            | Lane::MnaSolve
            | Lane::MnaStructure(..)
            | Lane::MnaEvaluation(..)
            | Lane::MnaCorrection(..)
            | Lane::Defect(..)
            | Lane::CscRank(..)
            | Lane::CscLu
            | Lane::DenseLu(_)
            | Lane::DenseChol(_)
            | Lane::DenseQr(_)
            | Lane::ComplexFile
            | Lane::Fft
            | Lane::MnaVoltageGauge(..)
            | Lane::MnaPhysical(..)
            | Lane::DrivePwl
            | Lane::Rlc(..) => {
                unreachable!("numeric uses shared paid initialization")
            }
            Lane::Symbolic(stage) => checkpoint(TestPoint::SymbolicActualWrite {
                stage,
                role: SymbolicRoleV1::ALL[op.role],
                offset,
                elements,
                ptr: buffer.as_ptr() as usize,
            }),
        }
        buffer.resize((offset + elements) as usize, value);
        #[cfg(test)]
        op.after_chunk(offset, elements, work);
        offset += elements;
    }
    Ok(())
}
fn latch_invariant(job: &JobBudgetV1) -> E {
    let mut s = job.ctx.cleanup();
    s.health = H::InvariantUnavailable;
    invariant()
}
fn prepare_shared<T: NativeElement, const N: usize>(
    res: &PhaseReservation<'_, N>,
    op: RoleOp,
    raw: &mut Option<NativeBuffer<T>>,
    pending: &mut Option<Arc<OwnerInner<T>>>,
    actual: Option<u64>,
    cancel: &AtomicBool,
) -> Result<(), RoleFailure> {
    let role = op.role;
    let error = |e| failure(Phase::PrepareShell, actual, e);
    #[cfg(test)]
    op.before_shell();
    check_cancel(cancel).map_err(error)?;
    let cap = actual.ok_or_else(|| error(latch_invariant(res.job)))?;
    let buffer = raw.as_mut().ok_or_else(|| error(invariant()))?.get_mut();
    if pending.is_some()
        || T::PRIMITIVE != res.table[role].primitive
        || buffer.len() as u128 != res.lengths[role] as u128
        || buffer.capacity() as u128 * size_of::<T>() as u128 != cap as u128
    {
        return Err(error(latch_invariant(res.job)));
    }
    let id = res.prepare_shell(role, cancel).map_err(error)?;
    let bytes = raw.as_mut().expect("checked raw holder").take();
    *pending = Some(Arc::new(OwnerInner {
        ctx: Arc::clone(&res.job.ctx),
        id,
        bytes: Some(bytes),
        capacity: cap,
        committed: false,
    }));
    raw.take();
    #[cfg(test)]
    op.after_shell();
    Ok(())
}
fn drop_shared<T: NativeElement>(
    op: RoleOp,
    raw: &mut Option<NativeBuffer<T>>,
    pending: &mut Option<Arc<OwnerInner<T>>>,
) {
    if let Some(owner) = pending.take() {
        drop(owner);
        #[cfg(test)]
        op.after_drop(true);
    }
    if let Some(buffer) = raw.take() {
        drop(buffer);
        #[cfg(test)]
        op.after_drop(false);
    }
    #[cfg(not(test))]
    let _ = op;
}
fn release_scratch_shared<T: NativeElement, const N: usize>(
    res: &mut PhaseReservation<'_, N>,
    op: RoleOp,
    raw: &mut Option<NativeBuffer<T>>,
    actual: Option<u64>,
    cancel: &AtomicBool,
) -> Result<(), RoleFailure> {
    let error = |e| failure(Phase::ReleaseScratch, actual, e);
    #[cfg(test)]
    op.before_scratch_drop();
    check_cancel(cancel).map_err(error)?;
    if res.table[op.role].final_owner || T::PRIMITIVE != res.table[op.role].primitive {
        return Err(error(latch_invariant(res.job)));
    }
    drop(raw.take().expect("accepted scratch"));
    #[cfg(test)]
    op.after_scratch_drop();
    res.release_roles(bit(op.role)).map_err(error)?;
    #[cfg(test)]
    op.after_scratch_release();
    Ok(())
}
fn old_failure(lengths: GroupLengthsV1, role: Role, e: RoleFailure) -> GroupErrorV1 {
    wrapped(lengths, e.phase, Some(role), e.actual, e.error)
}
fn allocate_role<T: NativeElement>(
    res: &GroupReservation<'_>,
    role: Role,
    holder: &mut Option<NativeBuffer<T>>,
    cancel: &AtomicBool,
) -> G<(u64, u64)> {
    allocate_shared(&res.core, RoleOp::old(role), holder, cancel)
        .map_err(|e| old_failure(res.lengths, role, e))
}
fn fill_role<T: NativeElement>(
    res: &GroupReservation<'_>,
    role: Role,
    buffer: &mut Vec<T>,
    value: T,
    actual: Option<u64>,
    cancel: &AtomicBool,
) -> G<()> {
    fill_shared(&res.core, RoleOp::old(role), buffer, value, actual, cancel)
        .map_err(|e| old_failure(res.lengths, role, e))
}
fn prepare_role<T: NativeElement>(
    res: &GroupReservation<'_>,
    role: Role,
    raw: &mut Option<NativeBuffer<T>>,
    pending: &mut Option<Arc<OwnerInner<T>>>,
    actual: Option<u64>,
    cancel: &AtomicBool,
) -> G<()> {
    prepare_shared(&res.core, RoleOp::old(role), raw, pending, actual, cancel)
        .map_err(|e| old_failure(res.lengths, role, e))
}
fn drop_role<T: NativeElement>(
    role: Role,
    raw: &mut Option<NativeBuffer<T>>,
    pending: &mut Option<Arc<OwnerInner<T>>>,
) {
    drop_shared(RoleOp::old(role), raw, pending);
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
        drop_shared(RoleOp::old(Role::ScratchU32), &mut self.scratch, &mut None);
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
        + size_of::<StageFailure>()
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
        + size_of::<RoleFailure>()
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
        + size_of::<[PendingCommitMember<'static>; 2]>()
        + size_of::<[CommitKeyRecord; 2]>()
        + size_of::<[Option<(Key, Key)>; 3]>()
        + size_of::<[Key; 4]>()
        + size_of::<[u64; 10]>()
        + size_of::<[usize; 24]>()
        <= SHELL_BYTES as usize
);

// Fixed symbolic-shaped storage rehearsal. These are synthetic role lengths
// and per-role constants, NOT a sparse symbolic algorithm or source authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicGroupWidthV1 {
    CompactU32,
    WideU64,
}
use SymbolicGroupWidthV1 as Width;
impl Width {
    fn primitive(self) -> NativePrimitive {
        match self {
            Self::CompactU32 => NativePrimitive::U32,
            Self::WideU64 => NativePrimitive::U64,
        }
    }
    fn table(self) -> &'static [RoleSpec; 10] {
        match self {
            Self::CompactU32 => &TABLE10_COMPACT,
            Self::WideU64 => &TABLE10_WIDE,
        }
    }
}
const fn symbolic_table(primitive: NativePrimitive) -> [RoleSpec; 10] {
    [
        RoleSpec::new(primitive, true),
        RoleSpec::new(primitive, true),
        RoleSpec::new(primitive, false),
        RoleSpec::new(primitive, false),
        RoleSpec::new(primitive, false),
        RoleSpec::new(primitive, false),
        RoleSpec::new(primitive, true),
        RoleSpec::new(primitive, true),
        RoleSpec::new(primitive, true),
        RoleSpec::new(primitive, true),
    ]
}
const TABLE10_COMPACT: [RoleSpec; 10] = symbolic_table(NativePrimitive::U32);
const TABLE10_WIDE: [RoleSpec; 10] = symbolic_table(NativePrimitive::U64);
const LENGTHS10: [u64; 10] = [3, 3, 3, 3, 3, 3, 4, 3, 4, 0];
const FINAL_IDS: [usize; 6] = [0, 1, 6, 7, 8, 9];
fn stage_elements(stage: Stage) -> u128 {
    match stage {
        Stage::Tree => 12,
        Stage::Count => 6,
        Stage::Emit => 7,
        Stage::Incidence => 4,
        Stage::Commit => 17,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicGroupErrorV1 {
    pub stage: SymbolicStageV1,
    pub phase: GroupPhaseV1,
    pub role: Option<SymbolicRoleV1>,
    pub group_requested_bytes: u128,
    pub role_requested_bytes: Option<u128>,
    pub role_actual_capacity_bytes: Option<u64>,
    pub ledger: ResourceLedgerErrorV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SymbolicGroupReceiptV1 {
    pub width: SymbolicGroupWidthV1,
    pub lengths: [u64; 10],
    pub stage_requested_bytes: [u128; 4],
    pub actual_capacity_elements: [u64; 10],
    pub actual_capacity_bytes: [u64; 10],
    pub final_owner_ids: [ResourceOwnerIdV1; 6],
    pub work_credits: u128,
}
type SG<T> = Result<T, SymbolicGroupErrorV1>;
fn symbol_error(
    width: Width,
    stage: Stage,
    phase: Phase,
    role: Option<usize>,
    actual: Option<u64>,
    mut ledger: E,
) -> SymbolicGroupErrorV1 {
    let w = width.primitive().width();
    let group_requested_bytes = w * stage_elements(stage);
    let role_requested_bytes = role.map(|r| LENGTHS10[r] as u128 * w);
    ledger.requested_capacity =
        u64::try_from(role_requested_bytes.unwrap_or(group_requested_bytes)).ok();
    ledger.actual_capacity = if role.is_some() { actual } else { None };
    SymbolicGroupErrorV1 {
        stage,
        phase,
        role: role.map(|r| SymbolicRoleV1::ALL[r]),
        group_requested_bytes,
        role_requested_bytes,
        role_actual_capacity_bytes: ledger.actual_capacity,
        ledger,
    }
}
pub(super) trait IndexWord: NativeElement + From<u32> {}
impl IndexWord for u32 {}
impl IndexWord for u64 {}
pub(super) struct SymbolicPinnedOwner<'j, T: IndexWord> {
    pub(super) job: &'j JobBudgetV1,
    pub(super) key: Key,
    pub(super) owner: Arc<OwnerInner<T>>,
}
impl<T: IndexWord> SymbolicPinnedOwner<'_, T> {
    pub(super) fn as_slice(&self) -> &[T] {
        self.owner
            .bytes
            .as_deref()
            .expect("committed symbolic owner")
    }
    pub(super) fn owner_id(&self) -> ResourceOwnerIdV1 {
        self.owner.id
    }
    pub(super) fn capacity_bytes(&self) -> u64 {
        self.owner.capacity
    }
    pub(super) fn capacity_elements(&self) -> u64 {
        self.owner
            .bytes
            .as_ref()
            .expect("committed symbolic owner")
            .capacity() as u64
    }
}
impl<T: IndexWord> Drop for SymbolicPinnedOwner<'_, T> {
    fn drop(&mut self) {
        release_pin(self.job, self.key, self.owner.id, self.owner.capacity);
    }
}
pub(super) struct SymbolicBundle<'j, T: IndexWord> {
    pub owners: [SymbolicPinnedOwner<'j, T>; 6],
    pub receipt: SymbolicGroupReceiptV1,
}
pub(super) enum SymbolicGroupBundleV1<'j> {
    Compact(SymbolicBundle<'j, u32>),
    Wide(SymbolicBundle<'j, u64>),
}
impl JobBudgetV1 {
    pub(super) fn run_symbolic_group_prototype(
        &self,
        width: Width,
        cancel: &AtomicBool,
    ) -> SG<SymbolicGroupBundleV1<'_>> {
        match width {
            Width::CompactU32 => SymbolicDraft::<u32>::new(self, width)
                .run(cancel)
                .map(SymbolicGroupBundleV1::Compact),
            Width::WideU64 => SymbolicDraft::<u64>::new(self, width)
                .run(cancel)
                .map(SymbolicGroupBundleV1::Wide),
        }
    }
}
struct SymbolicDraft<'j, W: IndexWord> {
    core: PhaseReservation<'j, 10>,
    width: Width,
    raw: [Option<NativeBuffer<W>>; 10],
    pending: [Option<Arc<OwnerInner<W>>>; 6],
    actual: [u64; 10],
}
impl<'j, W: IndexWord> SymbolicDraft<'j, W> {
    fn new(job: &'j JobBudgetV1, width: Width) -> Self {
        Self {
            core: PhaseReservation::new(job, width.table()),
            width,
            raw: std::array::from_fn(|_| None),
            pending: std::array::from_fn(|_| None),
            actual: [0; 10],
        }
    }
    fn run_stage<const R: usize, const F: usize>(
        &mut self,
        stage: Stage,
        roles: [usize; R],
        cancel: &AtomicBool,
    ) -> SG<()> {
        let lengths = roles.map(|r| LENGTHS10[r]);
        let width = self.width;
        let work_floor = lengths.iter().map(|&n| n as u128).sum();
        self.core
            .admit_stage::<{ R }, F>(roles, lengths, work_floor, cancel)
            .map_err(|e| {
                let phase = if e.phase == Phase::Entry && stage != Stage::Tree {
                    Phase::Admission
                } else {
                    e.phase
                };
                symbol_error(width, stage, phase, e.role, None, e.error)
            })?;
        #[cfg(test)]
        checkpoint(TestPoint::SymbolicAfterStageReservation { stage });
        for role in roles {
            let op = RoleOp::symbolic(stage, role);
            let (_, bytes) = allocate_shared(&self.core, op, &mut self.raw[role], cancel)
                .map_err(|e| symbol_error(width, stage, e.phase, Some(role), e.actual, e.error))?;
            self.actual[role] = bytes;
        }
        // All actual capacities of this stage accepted before any first write.
        for role in roles {
            let op = RoleOp::symbolic(stage, role);
            let buffer = self.raw[role]
                .as_mut()
                .expect("accepted stage allocation")
                .get_mut();
            fill_shared(
                &self.core,
                op,
                buffer,
                W::from(role as u32 + 1),
                Some(self.actual[role]),
                cancel,
            )
            .map_err(|e| symbol_error(width, stage, e.phase, Some(role), e.actual, e.error))?;
        }
        Ok(())
    }
    fn release_scratch(&mut self, stage: Stage, role: usize, cancel: &AtomicBool) -> SG<()> {
        let width = self.width;
        release_scratch_shared(
            &mut self.core,
            RoleOp::symbolic(stage, role),
            &mut self.raw[role],
            Some(self.actual[role]),
            cancel,
        )
        .map_err(|e| symbol_error(width, stage, e.phase, Some(role), e.actual, e.error))
    }
    fn run(mut self, cancel: &AtomicBool) -> SG<SymbolicBundle<'j, W>> {
        self.run_stage::<4, 2>(Stage::Tree, [0, 1, 2, 3], cancel)?;
        self.release_scratch(Stage::Tree, 3, cancel)?;
        self.run_stage::<2, 0>(Stage::Count, [4, 5], cancel)?;
        self.run_stage::<2, 2>(Stage::Emit, [6, 7], cancel)?;
        self.release_scratch(Stage::Emit, 2, cancel)?;
        self.release_scratch(Stage::Emit, 4, cancel)?;
        self.run_stage::<2, 2>(Stage::Incidence, [8, 9], cancel)?;
        self.release_scratch(Stage::Incidence, 5, cancel)?;
        let width = self.width;
        for (i, role) in FINAL_IDS.into_iter().enumerate() {
            prepare_shared(
                &self.core,
                RoleOp::symbolic(Stage::Commit, role),
                &mut self.raw[role],
                &mut self.pending[i],
                Some(self.actual[role]),
                cancel,
            )
            .map_err(|e| {
                symbol_error(width, Stage::Commit, e.phase, Some(role), e.actual, e.error)
            })?;
        }
        #[cfg(test)]
        checkpoint(TestPoint::SymbolicBeforeCommit);
        let commit_error = |e| symbol_error(width, Stage::Commit, Phase::Commit, None, None, e);
        check_cancel(cancel).map_err(commit_error)?;
        let w = width.primitive().width() as u64;
        let ids = self
            .pending
            .each_ref()
            .map(|o| o.as_ref().expect("prepared owner").id);
        let receipt = SymbolicGroupReceiptV1 {
            width,
            lengths: LENGTHS10,
            stage_requested_bytes: [12, 6, 7, 4].map(|x| x * w as u128),
            actual_capacity_elements: self.actual.map(|n| n / w),
            actual_capacity_bytes: self.actual,
            final_owner_ids: ids,
            work_credits: 29,
        };
        let owners = self.commit_owners(cancel).map_err(commit_error)?;
        Ok(SymbolicBundle { owners, receipt })
    }
    fn commit_owners(&mut self, cancel: &AtomicBool) -> R<[SymbolicPinnedOwner<'j, W>; 6]> {
        fn unique<T: NativeElement>(
            p: &mut Option<Arc<OwnerInner<T>>>,
        ) -> Option<&mut OwnerInner<T>> {
            p.as_mut().and_then(Arc::get_mut)
        }
        let [p, q, lp, lr, ip, ir] = &mut self.pending;
        let (Some(p), Some(q), Some(lp), Some(lr), Some(ip), Some(ir)) = (
            unique(p),
            unique(q),
            unique(lp),
            unique(lr),
            unique(ip),
            unique(ir),
        ) else {
            return Err(latch_invariant(self.core.job));
        };
        let members = [
            PendingCommitMember::from_unique(0, p),
            PendingCommitMember::from_unique(1, q),
            PendingCommitMember::from_unique(6, lp),
            PendingCommitMember::from_unique(7, lr),
            PendingCommitMember::from_unique(8, ip),
            PendingCommitMember::from_unique(9, ir),
        ];
        let pins = self.core.commit_set(members, cancel)?;
        #[cfg(test)]
        checkpoint(TestPoint::SymbolicAfterCommit);
        let owners = std::array::from_fn(|i| SymbolicPinnedOwner {
            job: self.core.job,
            key: pins[i],
            owner: self.pending[i].take().expect("committed owner"),
        });
        Ok(owners)
    }
}
impl<W: IndexWord> Drop for SymbolicDraft<'_, W> {
    fn drop(&mut self) {
        if self.core.active == 0 {
            return;
        }
        for role in (0..10).rev() {
            let op = RoleOp::symbolic(Stage::Commit, role);
            if let Some(i) = FINAL_IDS.iter().position(|&r| r == role) {
                drop_shared(op, &mut self.raw[role], &mut self.pending[i]);
            } else {
                drop_shared(op, &mut self.raw[role], &mut None);
            }
        }
        if self.core.release_roles(self.core.active).is_ok() {
            #[cfg(test)]
            checkpoint(TestPoint::SymbolicAfterRollback);
        }
    }
}

// Actual logical shell roles for the synthetic phased driver. Previous
// native buffers and pending Arc headers are included in the full draft.
// Numeric payload and each persistent OwnerInner shell are independently
// charged by the ledger. No claim of physical stack/RSS or S2 future fit.
pub(super) const fn symbolic_roles<W: IndexWord>() -> [usize; 5] {
    // Incremental stage admission while the whole earlier draft exists.
    let admission = size_of::<ContextInner>()
        + size_of::<SymbolicDraft<'static, W>>()
        + size_of::<[usize; 4]>()
        + size_of::<[u64; 4]>() * 2
        + size_of::<[Key; 4]>()
        + size_of::<[Key; 2]>() * 2
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<StageFailure>()
        + size_of::<SymbolicGroupErrorV1>()
        + size_of::<E>() * 3
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 24]>();
    // One current actual-cap inspection or physical fill/shell transfer;
    // not another native allocation list.
    let native = size_of::<ContextInner>()
        + size_of::<SymbolicDraft<'static, W>>()
        + size_of::<Reservation<'static>>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<RoleRecord>()
        + size_of::<NativeBuffer<W>>()
        + size_of::<OwnerInner<W>>()
        + size_of::<RoleFailure>()
        + size_of::<SymbolicGroupErrorV1>() * 2
        + size_of::<E>() * 3
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 24]>();
    // Separate all-role rollback; the complete fixed compact validated keys
    // array and current record coexist, no full role-record array hidden.
    let rollback = size_of::<ContextInner>()
        + size_of::<SymbolicDraft<'static, W>>()
        + size_of::<[Option<(Key, Key)>; 10]>()
        + size_of::<RoleRecord>()
        + size_of::<ReservationEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<JobEntry>() * 2
        + size_of::<E>() * 3
        + size_of::<SymbolicGroupErrorV1>() * 2
        + size_of::<NativeBuffer<W>>()
        + size_of::<Arc<OwnerInner<W>>>()
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 24]>();
    // Commit-set actual live scope: whole draft, prebuilt receipt, six
    // unique member snapshots, six compact validated keys, final pin keys,
    // one scanned record and checked totals. Returned bundle isn't built yet.
    let commit = size_of::<ContextInner>()
        + size_of::<SymbolicDraft<'static, W>>()
        + size_of::<SymbolicGroupReceiptV1>()
        + size_of::<[PendingCommitMember<'static>; 6]>()
        + size_of::<[CommitKeyRecord; 6]>()
        + size_of::<[Key; 6]>()
        + size_of::<JobEntry>()
        + size_of::<RoleRecord>()
        + size_of::<ReservationEntry>()
        + size_of::<OwnerEntry>()
        + size_of::<PinEntry>()
        + size_of::<SymbolicGroupErrorV1>()
        + size_of::<E>() * 2
        + size_of::<[u64; 10]>()
        + size_of::<[usize; 24]>();
    // Postcommit move-only result role, commit-set member arrays now gone.
    let after = size_of::<ContextInner>()
        + size_of::<SymbolicDraft<'static, W>>()
        + size_of::<SymbolicBundle<'static, W>>()
        + size_of::<SymbolicGroupReceiptV1>()
        + size_of::<[Key; 6]>()
        + size_of::<[usize; 24]>();
    [admission, native, rollback, commit, after]
}
const _: () = assert!(
    size_of::<OwnerInner<u32>>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner<u32>>()
        <= OWNER_SHELL_BYTES as usize
);
const _: () = {
    let compact = symbolic_roles::<u32>();
    let wide = symbolic_roles::<u64>();
    let mut i = 0;
    while i < 5 {
        assert!(compact[i] <= SHELL_BYTES as usize && wide[i] <= SHELL_BYTES as usize);
        i += 1;
    }
};

#[cfg(test)]
#[path = "group_resource.rs"]
mod group_resource;
#[cfg(test)]
#[path = "symbolic_group_resource.rs"]
mod symbolic_group_resource;

#[cfg(test)]
#[path = "group-reference-tests.rs"]
mod group_reference_tests;
#[cfg(test)]
mod symbolic_group_reference_tests;

// The two independent components share a role-length contract, not storage.
// This test deliberately does not present the fixed rehearsal as a plan.
#[cfg(all(test, feature = "runtime-sparse-symbolic-experimental"))]
#[test]
fn combined_symbolic_role_shape_and_authority_boundary() {
    use crate::runtime_experimental::host::{
        Handle,
        sparse_symbolic_v1::{SparseOrderV1, SparseSymbolicLimitsV1, analyze},
    };
    let cancel = AtomicBool::new(false);
    let limits = ResourceLimitsV1 {
        resident_bytes: 4096,
        work_credits: 4096,
        payload_bytes: 4096,
        disk_bytes: 0,
        workers: 1,
    };
    let ctx = create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(limits),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 6,
            reservations: 7,
            pins: 6,
            metadata_bytes: u64::MAX,
        },
        &cancel,
    )
    .unwrap();
    let job = ctx.open_job(limits, &cancel).unwrap();
    let a = Handle::csc_canonical(
        [3, 3],
        vec![0, 1, 2, 3],
        vec![0, 1, 2],
        [2.0_f64; 3]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let before = ctx.snapshot().unwrap();
    let (plan, _) = analyze(
        &a,
        SparseOrderV1::Natural,
        SparseSymbolicLimitsV1::default(),
        &cancel,
    )
    .unwrap();
    assert_eq!(ctx.snapshot().unwrap(), before);
    assert_eq!(plan.descriptor().f, 3);
    assert_eq!(plan.descriptor().u, 0);
    let (p, q) = plan.permutation();
    let (lp, lr) = plan.factor_pattern();
    // Incidence shape follows from n and F; private arrays are independently
    // checked by the symbolic graph corpus, without broadening visibility.
    let n = plan.descriptor().n as usize;
    let f = plan.descriptor().f as usize;
    let lengths = [p.len(), q.len(), lp.len(), lr.len(), n + 1, 2 * (f - n)];
    for width in [Width::CompactU32, Width::WideU64] {
        let bundle = job.run_symbolic_group_prototype(width, &cancel).unwrap();
        let actual = match &bundle {
            SymbolicGroupBundleV1::Compact(x) => x.owners.each_ref().map(|o| o.as_slice().len()),
            SymbolicGroupBundleV1::Wide(x) => x.owners.each_ref().map(|o| o.as_slice().len()),
        };
        assert_eq!(actual, lengths);
        assert_eq!(ctx.snapshot().unwrap().live_owners, 6);
        drop(bundle);
        assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
        assert_eq!(ctx.snapshot().unwrap().pending_bytes, 0);
    }
    // A genuine non-diagonal graph has a larger factor pattern, and cannot
    // be represented by the rehearsal's hard-coded diagonal role shape.
    let a = Handle::csc_canonical(
        [3, 3],
        vec![0, 2, 5, 7],
        vec![0, 1, 0, 1, 2, 1, 2],
        [4.0_f64, -1., -1., 4., -1., -1., 4.]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let (plan, _) = analyze(
        &a,
        SparseOrderV1::Natural,
        SparseSymbolicLimitsV1::default(),
        &cancel,
    )
    .unwrap();
    assert_eq!(plan.descriptor().f, 5);
    assert_eq!(plan.descriptor().u, 2);
    assert_ne!(plan.factor_pattern().1.len(), lengths[3]);
    assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
}

mod context_analyze;
pub use context_analyze::*;

mod context_factor;
pub use context_factor::*;

mod context_gmres;
pub use context_gmres::*;

mod context_mna_compile;
pub use context_mna_compile::*;
mod context_mna_structure;
pub use context_mna_structure::*;

mod context_mna_solve;
pub use context_mna_solve::*;
mod event_plan_rows;
#[cfg(test)]
pub(super) use event_plan_rows::TEST_EVENT_PLAN_ROWS_RESERVE_EXTRA;
pub(super) use event_plan_rows::{
    EVENT_PLAN_ROWS_ROLE, EventPlanRows, ScopedPlanRows, scoped_plan_rows_role,
};
mod context_mna_correction;
pub use context_mna_correction::*;
mod context_mna_drive;
#[cfg(test)]
mod n5b2a_zero_g_drive_diagnostic_r;
pub use context_mna_drive::*;

#[cfg(test)]
mod dc2_resource_r;

mod context_rlc;
pub use context_rlc::*;

mod context_csc_defect;
pub use context_csc_defect::*;
mod context_csc_rank;
pub use context_csc_rank::*;
mod context_csc_lu;
pub use context_csc_lu::*;
mod context_dense_lu;
pub use context_dense_lu::*;
mod context_dense_chol;
pub use context_dense_chol::*;
mod context_dense_qr;
pub use context_dense_qr::*;
mod context_mna_voltage_gauge;
pub use context_mna_voltage_gauge::*;

mod context_complex_file;
pub(crate) use context_complex_file::COMPLEX_FILE_METADATA_ROLE;

mod context_fft;
pub use context_fft::*;
