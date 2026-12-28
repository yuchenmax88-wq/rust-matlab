//! Experimental shared bounded resource ledger and immutable byte carrier.
use super::{
    ResolvedResourcePolicyV1, ResourceLimitsV1, ResourcePolicyErrorV1, ResourceRequestV1,
    resolve_resource_policy_v1,
};
use std::mem::size_of;
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LedgerSlotsV1 {
    pub jobs: u32,
    pub owners: u32,
    pub reservations: u32,
    pub pins: u32,
    pub metadata_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LedgerMetadataQuoteV1 {
    pub jobs_bytes: u64,
    pub owners_bytes: u64,
    pub reservations_bytes: u64,
    pub pins_bytes: u64,
    pub table_bytes: u64,
    pub shell_bytes: u64,
    pub owner_shell_bytes: u64,
    pub metadata_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceContextQuoteV1 {
    pub policy: ResolvedResourcePolicyV1,
    pub slots: LedgerSlotsV1,
    pub metadata: LedgerMetadataQuoteV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceOwnerIdV1 {
    pub slot: u32,
    pub generation: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceLedgerCodeV1 {
    Policy,
    Cancelled,
    Unavailable,
    ForeignOwner,
    StaleToken,
    Closed,
    InvalidRequest,
    Representation,
    Overflow,
    MetadataLimit,
    ResidentLimit,
    HeadroomLimit,
    PayloadLimit,
    WorkLimit,
    DiskLimit,
    WorkerLimit,
    Alloc,
    Capacity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceLedgerDimensionV1 {
    MetadataBytes,
    JobSlots,
    OwnerSlots,
    ReservationSlots,
    PinSlots,
    ResidentBytes,
    HostAdditionalBytes,
    PayloadBytes,
    WorkCredits,
    DiskBytes,
    DiskAdditionalBytes,
    Workers,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceLedgerLayerV1 {
    Context,
    Job,
    Observed,
    Metadata,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceLedgerErrorV1 {
    pub code: ResourceLedgerCodeV1,
    pub dimension: Option<ResourceLedgerDimensionV1>,
    pub layer: Option<ResourceLedgerLayerV1>,
    pub need: Option<u128>,
    pub cap: Option<u128>,
    pub requested_capacity: Option<u64>,
    pub actual_capacity: Option<u64>,
    pub policy_error: Option<ResourcePolicyErrorV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceLedgerHealthV1 {
    Ready,
    LeakedGuard,
    InvariantUnavailable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceContextSnapshotV1 {
    pub committed_bytes: u64,
    pub pending_bytes: u64,
    pub peak_resident_bytes: u64,
    pub work_spent: u128,
    pub payload_spent: u64,
    pub disk_reserved: u64,
    pub workers_held: u32,
    pub active_jobs: u32,
    pub live_owners: u32,
    pub live_reservations: u32,
    pub live_pin_slots: u32,
    pub metadata_bytes: u64,
    pub host_epoch_unmaterialized: u64,
    pub host_epoch_materialized: u64,
    pub pressure_unknown: bool,
    pub allocator_attempts: u64,
    pub allocator_returns: u64,
    pub accepted_allocations: u64,
    pub health: ResourceLedgerHealthV1,
    pub live_job_slots: u32,
    pub leaked_jobs: u32,
    pub retired_jobs: u32,
    pub retired_owners: u32,
    pub retired_reservations: u32,
    pub retired_pins: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceJobSnapshotV1 {
    pub pinned_bytes: u64,
    pub pending_bytes: u64,
    pub peak_resident_bytes: u64,
    pub work_spent: u128,
    pub payload_spent: u64,
    pub disk_reserved: u64,
    pub workers_held: u32,
    pub distinct_pins: u32,
    pub live_reservations: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocationReceiptV1 {
    pub owner: ResourceOwnerIdV1,
    pub requested_bytes: u64,
    pub actual_capacity_bytes: u64,
    pub initialized_bytes: u64,
    pub work_credits: u128,
}
type E = ResourceLedgerErrorV1;
type R<T> = Result<T, E>;
use ResourceLedgerCodeV1 as C;
use ResourceLedgerDimensionV1 as D;
use ResourceLedgerHealthV1 as H;
use ResourceLedgerLayerV1 as L;
fn error(code: C) -> E {
    E {
        code,
        dimension: None,
        layer: None,
        need: None,
        cap: None,
        requested_capacity: None,
        actual_capacity: None,
        policy_error: None,
    }
}
fn situated(code: C, dimension: Option<D>, layer: Option<L>) -> E {
    E {
        dimension,
        layer,
        ..error(code)
    }
}
fn limit(code: C, dimension: D, layer: Option<L>, need: u128, cap: u128) -> E {
    E {
        need: Some(need),
        cap: Some(cap),
        ..situated(code, Some(dimension), layer)
    }
}
fn allocation(mut e: E, requested: u64, actual: Option<u64>) -> E {
    e.requested_capacity = Some(requested);
    e.actual_capacity = actual;
    e
}
fn check_cancel(cancel: &AtomicBool) -> R<()> {
    if cancel.load(Ordering::Acquire) {
        Err(error(C::Cancelled))
    } else {
        Ok(())
    }
}
fn within(need: u128, cap: u128, code: C, dim: D, layer: L) -> R<()> {
    if need > cap {
        Err(limit(code, dim, Some(layer), need, cap))
    } else {
        Ok(())
    }
}
fn add_work(a: u128, b: u128, layer: L) -> R<u128> {
    a.checked_add(b)
        .ok_or_else(|| situated(C::Overflow, Some(D::WorkCredits), Some(layer)))
}
fn invariant() -> E {
    error(C::Unavailable)
}
fn pressure() -> E {
    situated(
        C::Unavailable,
        Some(D::HostAdditionalBytes),
        Some(L::Observed),
    )
}
type Key = ResourceOwnerIdV1;

struct Slot<T> {
    generation: u64,
    entry: Option<T>,
    retired: bool,
}
impl<T> Slot<T> {
    fn empty() -> Self {
        Self {
            generation: 0,
            entry: None,
            retired: false,
        }
    }
}
fn choose<T>(slots: &[Slot<T>], dim: D) -> R<Key> {
    let mut unavailable = 0_u128;
    for (index, slot) in slots.iter().enumerate() {
        if slot.entry.is_none() && !slot.retired {
            let generation = slot.generation.checked_add(1).ok_or_else(invariant)?;
            return Ok(Key {
                slot: index as u32,
                generation,
            });
        }
        unavailable += 1;
    }
    Err(limit(
        C::MetadataLimit,
        dim,
        Some(L::Metadata),
        unavailable + 1,
        slots.len() as u128,
    ))
}
fn item<T>(slots: &[Slot<T>], key: Key) -> Option<&T> {
    let slot = slots.get(key.slot as usize)?;
    if slot.generation != key.generation || slot.retired {
        return None;
    }
    slot.entry.as_ref()
}
fn item_mut<T>(slots: &mut [Slot<T>], key: Key) -> Option<&mut T> {
    let slot = slots.get_mut(key.slot as usize)?;
    if slot.generation != key.generation || slot.retired {
        return None;
    }
    slot.entry.as_mut()
}
// Keys are selected and validated under the same mutex before installation.
fn install<T>(slots: &mut [Slot<T>], key: Key, value: T) {
    let slot = &mut slots[key.slot as usize];
    slot.generation = key.generation;
    slot.entry = Some(value);
}
// Release only an exact occupied generation.
fn release<T>(slots: &mut [Slot<T>], key: Key) -> bool {
    let Some(slot) = slots.get_mut(key.slot as usize) else {
        return false;
    };
    if slot.generation != key.generation || slot.retired || slot.entry.is_none() {
        return false;
    }
    slot.entry = None;
    slot.retired = slot.generation == u64::MAX;
    true
}
fn count<T>(slots: &[Slot<T>]) -> (u32, u32) {
    let occupied = slots.iter().filter(|s| s.entry.is_some()).count() as u32;
    let retired = slots.iter().filter(|s| s.retired).count() as u32;
    (occupied, retired)
}

#[derive(Clone, Copy)]
struct JobEntry {
    limits: ResourceLimitsV1,
    stats: ResourceJobSnapshotV1,
    closed: bool,
}
#[derive(Clone, Copy)]
struct OwnerEntry {
    capacity: u64,
    committed: bool,
}
#[derive(Clone, Copy)]
enum ReservationEntry {
    Host {
        job: Key,
        owner: Key,
        pin: Key,
        requested: u64,
        actual: Option<u64>,
        shell_materialized: bool,
    },
    Disk {
        job: Key,
        bytes: u64,
    },
}
#[derive(Clone, Copy)]
struct PinEntry {
    job: Key,
    owner: Key,
    ref_count: u64,
    capacity: u64,
    live: bool,
}
struct LedgerState {
    jobs: Vec<Slot<JobEntry>>,
    owners: Vec<Slot<OwnerEntry>>,
    reservations: Vec<Slot<ReservationEntry>>,
    pins: Vec<Slot<PinEntry>>,
    committed: u64,
    pending: u64,
    peak: u64,
    work: u128,
    payload: u64,
    disk: u64,
    workers: u32,
    epoch_pending: u64,
    epoch_materialized: u64,
    pressure_unknown: bool,
    attempts: u64,
    returns: u64,
    accepted: u64,
    health: H,
}
struct ContextInner {
    quote: ResourceContextQuoteV1,
    state: Mutex<LedgerState>,
}
#[derive(Clone)]
pub struct ResourceContextV1 {
    inner: Arc<ContextInner>,
}
pub struct JobBudgetV1 {
    ctx: Arc<ContextInner>,
    key: Key,
}
pub struct DiskLeaseV1<'j> {
    job: &'j JobBudgetV1,
    key: Key,
    bytes: u64,
}
#[derive(Clone)]
pub struct TrackedBytesV1 {
    inner: Arc<OwnerInner>,
}
struct OwnerInner {
    ctx: Arc<ContextInner>,
    id: Key,
    bytes: Option<Vec<u8>>,
    capacity: u64,
    committed: bool,
}
pub struct PinnedBytesV1<'j> {
    job: &'j JobBudgetV1,
    key: Key,
    owner: TrackedBytesV1,
}
struct Reservation<'j> {
    job: &'j JobBudgetV1,
    key: Key,
    active: bool,
}

const SHELL_BYTES: u64 = 4096;
const OWNER_SHELL_BYTES: u64 = 256;
const _: () = assert!(
    size_of::<OwnerInner>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner>()
        <= OWNER_SHELL_BYTES as usize
);
// Logical shell price: one context control block, one in-construction owner/control
// block, bounded public records and operation-local stack/control metadata. The
// fixed tables are independently accounted by actual slot capacity, not here.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<OwnerInner>()
        + size_of::<ResourceContextQuoteV1>() * 2
        + size_of::<ResourceContextSnapshotV1>()
        + size_of::<ResourceJobSnapshotV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<E>() * 3
        + size_of::<ResourceRequestV1>()
        + size_of::<ResourceContextV1>()
        + size_of::<JobBudgetV1>()
        + size_of::<Reservation<'static>>()
        + size_of::<DiskLeaseV1<'static>>()
        + size_of::<PinnedBytesV1<'static>>()
        + size_of::<AllocationReceiptV1>()
        + size_of::<Vec<u8>>() * 5
        + size_of::<usize>() * 16
        <= SHELL_BYTES as usize
);
fn table_quote<T>(n: u32) -> R<u64> {
    let bytes = (n as u128)
        .checked_mul(size_of::<Slot<T>>() as u128)
        .ok_or_else(|| situated(C::Overflow, Some(D::MetadataBytes), Some(L::Metadata)))?;
    let cap = (u64::MAX as u128)
        .min(usize::MAX as u128)
        .min(isize::MAX as u128);
    if bytes > cap {
        return Err(limit(
            C::Representation,
            D::MetadataBytes,
            Some(L::Metadata),
            bytes,
            cap,
        ));
    }
    Ok(bytes as u64)
}
pub fn quote_resource_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> R<ResourceContextQuoteV1> {
    let policy = resolve_resource_policy_v1(request).map_err(|e| E {
        policy_error: Some(e),
        ..error(C::Policy)
    })?;
    let jobs_bytes = table_quote::<JobEntry>(slots.jobs)?;
    let owners_bytes = table_quote::<OwnerEntry>(slots.owners)?;
    let reservations_bytes = table_quote::<ReservationEntry>(slots.reservations)?;
    let pins_bytes = table_quote::<PinEntry>(slots.pins)?;
    let table_bytes =
        jobs_bytes as u128 + owners_bytes as u128 + reservations_bytes as u128 + pins_bytes as u128;
    let owner_shell_bytes = (slots.owners as u128) * OWNER_SHELL_BYTES as u128;
    let total = table_bytes + SHELL_BYTES as u128 + owner_shell_bytes;
    if total > u64::MAX as u128 {
        return Err(limit(
            C::Representation,
            D::MetadataBytes,
            Some(L::Metadata),
            total,
            u64::MAX as u128,
        ));
    }
    within(
        total,
        slots.metadata_bytes as u128,
        C::MetadataLimit,
        D::MetadataBytes,
        L::Metadata,
    )?;
    if let Some(a) = policy.adaptive {
        within(
            total,
            a.host.additional_bytes as u128,
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
        )?;
    }
    Ok(ResourceContextQuoteV1 {
        policy,
        slots,
        metadata: LedgerMetadataQuoteV1 {
            jobs_bytes,
            owners_bytes,
            reservations_bytes,
            pins_bytes,
            table_bytes: table_bytes as u64,
            shell_bytes: SHELL_BYTES,
            owner_shell_bytes: owner_shell_bytes as u64,
            metadata_bytes: total as u64,
        },
    })
}
fn make_table<T>(kind: TableKind, n: u32, bytes: u64, cancel: &AtomicBool) -> R<Vec<Slot<T>>> {
    check_cancel(cancel)?;
    let mut table = Vec::new();
    #[cfg(test)]
    let requested_slots = TEST_METADATA_EXTRA.with(|extra| {
        let (target, add) = extra.get();
        if target == Some(kind) {
            (n as usize).checked_add(add).expect("valid test reserve")
        } else {
            n as usize
        }
    });
    #[cfg(not(test))]
    let requested_slots = n as usize;
    #[cfg(test)]
    checkpoint(TestPoint::BeforeMetadataReserve { table: kind });
    table.try_reserve_exact(requested_slots).map_err(|_| {
        allocation(
            situated(C::Alloc, Some(D::MetadataBytes), Some(L::Metadata)),
            bytes,
            None,
        )
    })?;
    let actual = (table.capacity() as u128) * (size_of::<Slot<T>>() as u128);
    let actual = u64::try_from(actual).map_err(|_| {
        allocation(
            limit(
                C::Representation,
                D::MetadataBytes,
                Some(L::Metadata),
                actual,
                u64::MAX as u128,
            ),
            bytes,
            None,
        )
    })?;
    checkpoint(TestPoint::AfterMetadataReserve {
        table: kind,
        requested_bytes: bytes,
        actual_bytes: actual,
        ptr: table.as_ptr() as usize,
    });
    if actual != bytes {
        return Err(allocation(
            situated(C::Capacity, Some(D::MetadataBytes), Some(L::Metadata)),
            bytes,
            Some(actual),
        ));
    }
    let mut done = 0;
    while done < n {
        check_cancel(cancel).map_err(|e| allocation(e, bytes, Some(actual)))?;
        let chunk = (n - done).min(256);
        for _ in 0..chunk {
            table.push(Slot::empty());
        }
        done += chunk;
    }
    check_cancel(cancel).map_err(|e| allocation(e, bytes, Some(actual)))?;
    Ok(table)
}
pub fn create_resource_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> R<ResourceContextV1> {
    check_cancel(cancel)?;
    let quote = quote_resource_context_v1(request, slots)?;
    let jobs = make_table(
        TableKind::Jobs,
        slots.jobs,
        quote.metadata.jobs_bytes,
        cancel,
    )?;
    let owners = make_table(
        TableKind::Owners,
        slots.owners,
        quote.metadata.owners_bytes,
        cancel,
    )?;
    let reservations = make_table(
        TableKind::Reservations,
        slots.reservations,
        quote.metadata.reservations_bytes,
        cancel,
    )?;
    let pins = make_table(
        TableKind::Pins,
        slots.pins,
        quote.metadata.pins_bytes,
        cancel,
    )?;
    check_cancel(cancel)?;
    let epoch_materialized = if quote.policy.adaptive.is_some() {
        quote.metadata.table_bytes + quote.metadata.shell_bytes
    } else {
        0
    };
    let inner = Arc::new(ContextInner {
        quote,
        state: Mutex::new(LedgerState {
            jobs,
            owners,
            reservations,
            pins,
            committed: 0,
            pending: 0,
            peak: 0,
            work: 0,
            payload: 0,
            disk: 0,
            workers: 0,
            epoch_pending: 0,
            epoch_materialized,
            pressure_unknown: false,
            attempts: 0,
            returns: 0,
            accepted: 0,
            health: H::Ready,
        }),
    });
    check_cancel(cancel)?;
    Ok(ResourceContextV1 { inner })
}
impl ContextInner {
    fn diagnostic(&self) -> R<MutexGuard<'_, LedgerState>> {
        let guard = self.state.lock().map_err(|_| invariant())?;
        if guard.health == H::InvariantUnavailable {
            Err(invariant())
        } else {
            Ok(guard)
        }
    }
    fn admission(&self, cancel: &AtomicBool) -> R<MutexGuard<'_, LedgerState>> {
        check_cancel(cancel)?;
        let guard = self.state.lock().map_err(|_| invariant())?;
        check_cancel(cancel)?;
        if guard.health != H::Ready {
            Err(invariant())
        } else {
            Ok(guard)
        }
    }
    fn cleanup(&self) -> MutexGuard<'_, LedgerState> {
        match self.state.lock() {
            Ok(g) => g,
            Err(p) => {
                let mut g = p.into_inner();
                g.health = H::InvariantUnavailable;
                g
            }
        }
    }
}
impl LedgerState {
    fn job(&self, key: Key) -> R<JobEntry> {
        let e = item(&self.jobs, key).ok_or_else(|| error(C::StaleToken))?;
        if e.closed {
            Err(error(C::Closed))
        } else {
            Ok(*e)
        }
    }
    fn select<T>(result: R<T>, health: &mut H) -> R<T> {
        if matches!(&result,Err(e) if e.code==C::Unavailable) {
            *health = H::InvariantUnavailable;
        }
        result
    }
    fn ctx_resident(&self, delta: u64, policy: &ResolvedResourcePolicyV1) -> R<u64> {
        let need = self.committed as u128 + self.pending as u128 + delta as u128;
        within(
            need,
            policy.project_limits.resident_bytes as u128,
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
        )?;
        Ok(need as u64)
    }
    fn job_resident(job: JobEntry, delta: u64) -> R<u64> {
        let need = job.stats.pinned_bytes as u128 + job.stats.pending_bytes as u128 + delta as u128;
        within(
            need,
            job.limits.resident_bytes as u128,
            C::ResidentLimit,
            D::ResidentBytes,
            L::Job,
        )?;
        Ok(need as u64)
    }
    fn host(&self, delta: u128, policy: &ResolvedResourcePolicyV1) -> R<()> {
        if let Some(a) = policy.adaptive {
            let need = self.epoch_pending as u128 + self.epoch_materialized as u128 + delta;
            within(
                need,
                a.host.additional_bytes as u128,
                C::HeadroomLimit,
                D::HostAdditionalBytes,
                L::Observed,
            )?;
        }
        Ok(())
    }
    fn work(
        &self,
        job: JobEntry,
        delta: u128,
        policy: &ResolvedResourcePolicyV1,
    ) -> R<(u128, u128)> {
        let global = add_work(self.work, delta, L::Context)?;
        within(
            global,
            policy.project_limits.work_credits,
            C::WorkLimit,
            D::WorkCredits,
            L::Context,
        )?;
        let local = add_work(job.stats.work_spent, delta, L::Job)?;
        within(
            local,
            job.limits.work_credits,
            C::WorkLimit,
            D::WorkCredits,
            L::Job,
        )?;
        Ok((global, local))
    }
}
impl ResourceContextV1 {
    pub fn policy(&self) -> ResolvedResourcePolicyV1 {
        self.inner.quote.policy
    }
    pub fn metadata_quote(&self) -> LedgerMetadataQuoteV1 {
        self.inner.quote.metadata
    }
    pub fn snapshot(&self) -> R<ResourceContextSnapshotV1> {
        let s = self.inner.diagnostic()?;
        let (live_job_slots, retired_jobs) = count(&s.jobs);
        let leaked_jobs = s
            .jobs
            .iter()
            .filter(|slot| slot.entry.is_some_and(|j| j.closed))
            .count() as u32;
        let (live_owners, retired_owners) = count(&s.owners);
        let (live_reservations, retired_reservations) = count(&s.reservations);
        let (live_pin_slots, retired_pins) = count(&s.pins);
        Ok(ResourceContextSnapshotV1 {
            committed_bytes: s.committed,
            pending_bytes: s.pending,
            peak_resident_bytes: s.peak,
            work_spent: s.work,
            payload_spent: s.payload,
            disk_reserved: s.disk,
            workers_held: s.workers,
            active_jobs: live_job_slots - leaked_jobs,
            live_owners,
            live_reservations,
            live_pin_slots,
            metadata_bytes: self.inner.quote.metadata.metadata_bytes,
            host_epoch_unmaterialized: s.epoch_pending,
            host_epoch_materialized: s.epoch_materialized,
            pressure_unknown: s.pressure_unknown,
            allocator_attempts: s.attempts,
            allocator_returns: s.returns,
            accepted_allocations: s.accepted,
            health: s.health,
            live_job_slots,
            leaked_jobs,
            retired_jobs,
            retired_owners,
            retired_reservations,
            retired_pins,
        })
    }
    pub fn open_job(&self, limits: ResourceLimitsV1, cancel: &AtomicBool) -> R<JobBudgetV1> {
        let mut s = self.inner.admission(cancel)?;
        let policy = self.policy();
        if limits.workers == 0 {
            return Err(limit(C::InvalidRequest, D::Workers, Some(L::Job), 1, 0));
        }
        let cap = policy.project_limits;
        for (dim, need, cap) in [
            (
                D::ResidentBytes,
                limits.resident_bytes as u128,
                cap.resident_bytes as u128,
            ),
            (D::WorkCredits, limits.work_credits, cap.work_credits),
            (
                D::PayloadBytes,
                limits.payload_bytes as u128,
                cap.payload_bytes as u128,
            ),
            (
                D::DiskBytes,
                limits.disk_bytes as u128,
                cap.disk_bytes as u128,
            ),
            (D::Workers, limits.workers as u128, cap.workers as u128),
        ] {
            within(need, cap, C::InvalidRequest, dim, L::Context)?;
        }
        let key = LedgerState::select(choose(&s.jobs, D::JobSlots), &mut s.health)?;
        let workers = s.workers as u128 + limits.workers as u128;
        within(
            workers,
            cap.workers as u128,
            C::WorkerLimit,
            D::Workers,
            L::Context,
        )?;
        if let Some(known) = policy.adaptive.and_then(|a| a.workers_available) {
            within(
                workers,
                known as u128,
                C::WorkerLimit,
                D::Workers,
                L::Observed,
            )?;
        }
        install(
            &mut s.jobs,
            key,
            JobEntry {
                limits,
                closed: false,
                stats: ResourceJobSnapshotV1 {
                    pinned_bytes: 0,
                    pending_bytes: 0,
                    peak_resident_bytes: 0,
                    work_spent: 0,
                    payload_spent: 0,
                    disk_reserved: 0,
                    workers_held: limits.workers,
                    distinct_pins: 0,
                    live_reservations: 0,
                },
            },
        );
        s.workers = workers as u32;
        Ok(JobBudgetV1 {
            ctx: Arc::clone(&self.inner),
            key,
        })
    }
}
impl JobBudgetV1 {
    pub fn snapshot(&self) -> R<ResourceJobSnapshotV1> {
        Ok(self.ctx.diagnostic()?.job(self.key)?.stats)
    }
    pub fn debit_work(&self, delta: u128, cancel: &AtomicBool) -> R<()> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        let (global, local) = s.work(job, delta, &self.ctx.quote.policy)?;
        item_mut(&mut s.jobs, self.key)
            .ok_or_else(invariant)?
            .stats
            .work_spent = local;
        s.work = global;
        Ok(())
    }
    pub fn debit_payload(&self, delta: u64, cancel: &AtomicBool) -> R<()> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        let global = s.payload as u128 + delta as u128;
        let local = job.stats.payload_spent as u128 + delta as u128;
        within(
            global,
            self.ctx.quote.policy.project_limits.payload_bytes as u128,
            C::PayloadLimit,
            D::PayloadBytes,
            L::Context,
        )?;
        within(
            local,
            job.limits.payload_bytes as u128,
            C::PayloadLimit,
            D::PayloadBytes,
            L::Job,
        )?;
        item_mut(&mut s.jobs, self.key)
            .ok_or_else(invariant)?
            .stats
            .payload_spent = local as u64;
        s.payload = global as u64;
        Ok(())
    }
    pub fn reserve_disk(&self, bytes: u64, cancel: &AtomicBool) -> R<DiskLeaseV1<'_>> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        let key = LedgerState::select(choose(&s.reservations, D::ReservationSlots), &mut s.health)?;
        let global = s.disk as u128 + bytes as u128;
        let local = job.stats.disk_reserved as u128 + bytes as u128;
        let policy = self.ctx.quote.policy;
        within(
            global,
            policy.project_limits.disk_bytes as u128,
            C::DiskLimit,
            D::DiskBytes,
            L::Context,
        )?;
        within(
            local,
            job.limits.disk_bytes as u128,
            C::DiskLimit,
            D::DiskBytes,
            L::Job,
        )?;
        if let Some(disk) = policy.adaptive.and_then(|a| a.disk) {
            within(
                global,
                disk.additional_bytes as u128,
                C::DiskLimit,
                D::DiskAdditionalBytes,
                L::Observed,
            )?;
        }
        let j = item_mut(&mut s.jobs, self.key).ok_or_else(invariant)?;
        j.stats.disk_reserved = local as u64;
        j.stats.live_reservations += 1; // one free reservation slot proves this fits u32
        install(
            &mut s.reservations,
            key,
            ReservationEntry::Disk {
                job: self.key,
                bytes,
            },
        );
        s.disk = global as u64;
        Ok(DiskLeaseV1 {
            job: self,
            key,
            bytes,
        })
    }
    pub fn pin<'j>(&'j self, owner: &TrackedBytesV1, cancel: &AtomicBool) -> R<PinnedBytesV1<'j>> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        if !Arc::ptr_eq(&self.ctx, &owner.inner.ctx) {
            return Err(error(C::ForeignOwner));
        }
        let id = owner.owner_id();
        let record = item(&s.owners, id).ok_or_else(|| error(C::StaleToken))?;
        if !record.committed || record.capacity != owner.capacity_bytes() {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        let existing = s.pins.iter().enumerate().find_map(|(index, slot)| {
            slot.entry
                .filter(|p| p.live && p.job == self.key && p.owner == id)
                .map(|_| Key {
                    slot: index as u32,
                    generation: slot.generation,
                })
        });
        let key = if let Some(key) = existing {
            let p = item_mut(&mut s.pins, key).ok_or_else(invariant)?;
            p.ref_count = p
                .ref_count
                .checked_add(1)
                .ok_or_else(|| situated(C::Overflow, Some(D::PinSlots), Some(L::Job)))?;
            key
        } else {
            let key = LedgerState::select(choose(&s.pins, D::PinSlots), &mut s.health)?;
            let peak = LedgerState::job_resident(job, owner.capacity_bytes())?;
            let j = item_mut(&mut s.jobs, self.key).ok_or_else(invariant)?;
            j.stats.pinned_bytes += owner.capacity_bytes();
            j.stats.distinct_pins += 1;
            j.stats.peak_resident_bytes = j.stats.peak_resident_bytes.max(peak);
            install(
                &mut s.pins,
                key,
                PinEntry {
                    job: self.key,
                    owner: id,
                    ref_count: 1,
                    capacity: owner.capacity_bytes(),
                    live: true,
                },
            );
            key
        };
        Ok(PinnedBytesV1 {
            job: self,
            key,
            owner: owner.clone(),
        })
    }
    fn reserve_host(&self, n: u64, cancel: &AtomicBool) -> R<Reservation<'_>> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        if s.pressure_unknown {
            return Err(pressure());
        }
        let cap = (usize::MAX as u128).min(isize::MAX as u128);
        if n as u128 > cap {
            return Err(limit(
                C::Representation,
                D::ResidentBytes,
                None,
                n as u128,
                cap,
            ));
        }
        let key = LedgerState::select(choose(&s.reservations, D::ReservationSlots), &mut s.health)?;
        let owner = LedgerState::select(choose(&s.owners, D::OwnerSlots), &mut s.health)?;
        let pin = LedgerState::select(choose(&s.pins, D::PinSlots), &mut s.health)?;
        let policy = self.ctx.quote.policy;
        let peak = s.ctx_resident(n, &policy)?;
        let local_peak = LedgerState::job_resident(job, n)?;
        s.host(n as u128 + OWNER_SHELL_BYTES as u128, &policy)?;
        s.work(job, n as u128, &policy)?;
        let j = item_mut(&mut s.jobs, self.key).ok_or_else(invariant)?;
        j.stats.pending_bytes += n;
        j.stats.live_reservations += 1;
        j.stats.peak_resident_bytes = j.stats.peak_resident_bytes.max(local_peak);
        s.pending += n;
        s.peak = s.peak.max(peak);
        if policy.adaptive.is_some() {
            s.epoch_pending += n + OWNER_SHELL_BYTES;
        }
        install(
            &mut s.reservations,
            key,
            ReservationEntry::Host {
                job: self.key,
                owner,
                pin,
                requested: n,
                actual: None,
                shell_materialized: false,
            },
        );
        install(
            &mut s.owners,
            owner,
            OwnerEntry {
                capacity: n,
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
                capacity: n,
                live: false,
            },
        );
        Ok(Reservation {
            job: self,
            key,
            active: true,
        })
    }
    pub fn allocate_zeroed(
        &self,
        n: u64,
        cancel: &AtomicBool,
    ) -> R<(PinnedBytesV1<'_>, AllocationReceiptV1)> {
        let mut actual = None;
        let result = self.allocate_inner(n, cancel, &mut actual);
        result.map_err(|e| allocation(e, n, actual))
    }
    fn allocate_inner(
        &self,
        n: u64,
        cancel: &AtomicBool,
        actual: &mut Option<u64>,
    ) -> R<(PinnedBytesV1<'_>, AllocationReceiptV1)> {
        let mut reservation = self.reserve_host(n, cancel)?;
        checkpoint(TestPoint::AfterReservation);
        reservation.before_allocate(cancel)?;
        checkpoint(TestPoint::BeforeNative);
        let mut bytes = NativeBuffer::new();
        native_reserve(bytes.get_mut(), n as usize)
            .map_err(|_| situated(C::Alloc, Some(D::ResidentBytes), None))?;
        let reported = bytes.get_mut().capacity() as u128;
        *actual = u64::try_from(reported).ok();
        if let Some(cap) = *actual {
            checkpoint(TestPoint::AfterNative {
                requested: n,
                actual: cap,
                ptr: bytes.get_mut().as_ptr() as usize,
            });
        }
        // Every Ok native return is recorded even if cancelled or denied.
        reservation.inspect_actual(n, reported)?;
        let cap = actual.ok_or_else(invariant)?;
        checkpoint(TestPoint::AfterMaterialization);
        check_cancel(cancel)?;
        let mut initialized = 0_u64;
        while initialized < n {
            checkpoint(TestPoint::BeforeChunk { initialized });
            let chunk = (n - initialized).min(256);
            self.debit_work(chunk as u128, cancel)?;
            // Accepted capacity >= n; this resize cannot reallocate.
            #[cfg(test)]
            checkpoint(TestPoint::BeforeZeroWrite { initialized, chunk });
            bytes.get_mut().resize((initialized + chunk) as usize, 0);
            initialized += chunk;
            checkpoint(TestPoint::AfterChunk { initialized });
        }
        checkpoint(TestPoint::BeforeOwnerShell);
        let owner = reservation.prepare_owner(cancel)?;
        let mut pending = Arc::new(OwnerInner {
            ctx: Arc::clone(&self.ctx),
            id: owner,
            bytes: Some(bytes.take()),
            capacity: cap,
            committed: false,
        });
        checkpoint(TestPoint::BeforeCommit);
        let unique = Arc::get_mut(&mut pending).ok_or_else(invariant)?;
        let key = reservation.commit(unique, cancel)?;
        checkpoint(TestPoint::AfterCommit);
        Ok((
            PinnedBytesV1 {
                job: self,
                key,
                owner: TrackedBytesV1 { inner: pending },
            },
            AllocationReceiptV1 {
                owner,
                requested_bytes: n,
                actual_capacity_bytes: cap,
                initialized_bytes: n,
                work_credits: n as u128,
            },
        ))
    }
}
impl Reservation<'_> {
    fn entry(&self, s: &LedgerState) -> R<(Key, Key, u64, Option<u64>, bool)> {
        match item(&s.reservations, self.key).copied() {
            Some(ReservationEntry::Host {
                job,
                owner,
                pin,
                requested,
                actual,
                shell_materialized,
            }) if job == self.job.key => Ok((owner, pin, requested, actual, shell_materialized)),
            _ => Err(invariant()),
        }
    }
    // Immediately followed by private Arc construction. A materialized
    // reservation already paid the shell pending amount; no new cap charge.
    fn prepare_owner(&self, cancel: &AtomicBool) -> R<Key> {
        let mut s = self.job.ctx.admission(cancel)?;
        let (owner, pin, requested, actual, shell_materialized) = self.entry(&s)?;
        if actual.is_none() || shell_materialized {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        if self.job.ctx.quote.policy.adaptive.is_some() {
            let pending = s
                .epoch_pending
                .checked_sub(OWNER_SHELL_BYTES)
                .ok_or_else(invariant)?;
            let materialized = s
                .epoch_materialized
                .checked_add(OWNER_SHELL_BYTES)
                .ok_or_else(invariant)?;
            s.epoch_pending = pending;
            s.epoch_materialized = materialized;
        }
        s.reservations[self.key.slot as usize].entry = Some(ReservationEntry::Host {
            job: self.job.key,
            owner,
            pin,
            requested,
            actual,
            shell_materialized: true,
        });
        Ok(owner)
    }
    fn before_allocate(&self, cancel: &AtomicBool) -> R<()> {
        let mut s = self.job.ctx.admission(cancel)?;
        self.entry(&s)?;
        if s.pressure_unknown {
            return Err(pressure());
        }
        s.attempts = s
            .attempts
            .checked_add(1)
            .ok_or_else(|| situated(C::Overflow, None, Some(L::Context)))?;
        Ok(())
    }
    fn inspect_actual(&self, n: u64, reported: u128) -> R<()> {
        let ctx = &self.job.ctx;
        let mut s = ctx.cleanup();
        let adaptive = ctx.quote.policy.adaptive.is_some();
        let result = (|| {
            s.returns = s
                .returns
                .checked_add(1)
                .ok_or_else(|| situated(C::Overflow, None, Some(L::Context)))?;
            if s.health != H::Ready {
                return Err(invariant());
            }
            if s.pressure_unknown {
                return Err(pressure());
            }
            let actual = u64::try_from(reported).map_err(|_| {
                limit(
                    C::Representation,
                    D::ResidentBytes,
                    None,
                    reported,
                    u64::MAX as u128,
                )
            })?;
            if actual < n {
                return Err(situated(C::Capacity, Some(D::ResidentBytes), None));
            }
            let (owner, pin, requested, old, shell_materialized) = self.entry(&s)?;
            if requested != n || old.is_some() || shell_materialized {
                return Err(invariant());
            }
            let job = s.job(self.job.key)?;
            let delta = actual - n;
            let policy = ctx.quote.policy;
            let peak = s.ctx_resident(delta, &policy)?;
            let local_peak = LedgerState::job_resident(job, delta)?;
            s.host(delta as u128, &policy)?;
            let accepted = s
                .accepted
                .checked_add(1)
                .ok_or_else(|| situated(C::Overflow, None, Some(L::Context)))?;
            // Compute all checked values before updating any record.
            let epoch_pending = if adaptive {
                s.epoch_pending.checked_sub(n).ok_or_else(invariant)?
            } else {
                0
            };
            let epoch_materialized = if adaptive {
                s.epoch_materialized
                    .checked_add(actual)
                    .ok_or_else(invariant)?
            } else {
                0
            };
            if item(&s.owners, owner).is_none()
                || item(&s.pins, pin).is_none()
                || item(&s.jobs, self.job.key).is_none()
            {
                return Err(invariant());
            }
            s.pending += delta;
            s.peak = s.peak.max(peak);
            s.accepted = accepted;
            s.epoch_pending = epoch_pending;
            s.epoch_materialized = epoch_materialized;
            let j = &mut s.jobs[self.job.key.slot as usize]
                .entry
                .as_mut()
                .expect("validated job")
                .stats;
            j.pending_bytes += delta;
            j.peak_resident_bytes = j.peak_resident_bytes.max(local_peak);
            s.owners[owner.slot as usize].entry = Some(OwnerEntry {
                capacity: actual,
                committed: false,
            });
            s.pins[pin.slot as usize].entry = Some(PinEntry {
                job: self.job.key,
                owner,
                ref_count: 0,
                capacity: actual,
                live: false,
            });
            s.reservations[self.key.slot as usize].entry = Some(ReservationEntry::Host {
                job: self.job.key,
                owner,
                pin,
                requested: n,
                actual: Some(actual),
                shell_materialized: false,
            });
            Ok(())
        })();
        if let Err(e) = result {
            if adaptive
                && (reported != n as u128 || e.code == C::Overflow || e.code == C::Unavailable)
            {
                s.pressure_unknown = true;
            }
            if e.code == C::Unavailable && e.dimension.is_none() && s.health == H::Ready {
                s.health = H::InvariantUnavailable;
            }
            return Err(e);
        }
        Ok(())
    }
    fn commit(&mut self, unique: &mut OwnerInner, cancel: &AtomicBool) -> R<Key> {
        let mut s = self.job.ctx.admission(cancel)?;
        let (owner, pin, _, actual, shell_materialized) = self.entry(&s)?;
        if !shell_materialized {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        let actual = actual.ok_or_else(invariant)?;
        let job = s.job(self.job.key)?;
        let o = item(&s.owners, owner).ok_or_else(invariant)?;
        let p = item(&s.pins, pin).ok_or_else(invariant)?;
        if o.committed
            || o.capacity != actual
            || p.live
            || p.ref_count != 0
            || p.capacity != actual
            || p.owner != owner
            || p.job != self.job.key
            || unique.id != owner
            || unique.capacity != actual
            || unique.committed
        {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        let global_pending = s.pending.checked_sub(actual).ok_or_else(invariant)?;
        let committed = s.committed.checked_add(actual).ok_or_else(invariant)?;
        let local_pending = job
            .stats
            .pending_bytes
            .checked_sub(actual)
            .ok_or_else(invariant)?;
        let pinned = job
            .stats
            .pinned_bytes
            .checked_add(actual)
            .ok_or_else(invariant)?;
        let reservations = job
            .stats
            .live_reservations
            .checked_sub(1)
            .ok_or_else(invariant)?;
        let pins = job
            .stats
            .distinct_pins
            .checked_add(1)
            .ok_or_else(invariant)?;
        // All keys/counters validated. Primitive and Copy record assignments only.
        s.pending = global_pending;
        s.committed = committed;
        let j = &mut s.jobs[self.job.key.slot as usize]
            .entry
            .as_mut()
            .expect("validated job")
            .stats;
        j.pending_bytes = local_pending;
        j.pinned_bytes = pinned;
        j.live_reservations = reservations;
        j.distinct_pins = pins;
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
        let slot = &mut s.reservations[self.key.slot as usize];
        slot.entry = None;
        slot.retired = slot.generation == u64::MAX;
        unique.committed = true;
        self.active = false;
        Ok(pin)
    }
}
impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let mut s = self.job.ctx.cleanup();
        let cleanup = (|| {
            let (owner, pin, requested, actual, shell_materialized) = self.entry(&s).ok()?;
            let capacity = actual.unwrap_or(requested);
            let o = item(&s.owners, owner)?;
            let p = item(&s.pins, pin)?;
            if o.committed
                || o.capacity != capacity
                || p.live
                || p.ref_count != 0
                || p.capacity != capacity
                || p.job != self.job.key
                || p.owner != owner
            {
                return None;
            }
            let j = *item(&s.jobs, self.job.key)?;
            let pending = s.pending.checked_sub(capacity)?;
            let local = j.stats.pending_bytes.checked_sub(capacity)?;
            let reservations = j.stats.live_reservations.checked_sub(1)?;
            let epoch_pending = if self.job.ctx.quote.policy.adaptive.is_some() {
                let numeric_pending = if actual.is_none() { requested } else { 0 };
                let shell_pending = if shell_materialized {
                    0
                } else {
                    OWNER_SHELL_BYTES
                };
                s.epoch_pending
                    .checked_sub(numeric_pending.checked_add(shell_pending)?)?
            } else {
                s.epoch_pending
            };
            let j = item_mut(&mut s.jobs, self.job.key)?;
            j.stats.pending_bytes = local;
            j.stats.live_reservations = reservations;
            s.pending = pending;
            s.epoch_pending = epoch_pending;
            // Matching keys were verified above while this mutex was held.
            if !release(&mut s.reservations, self.key)
                || !release(&mut s.owners, owner)
                || !release(&mut s.pins, pin)
            {
                return None;
            }
            Some(())
        })();
        if cleanup.is_none() {
            s.health = H::InvariantUnavailable;
        }
    }
}
impl DiskLeaseV1<'_> {
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}
impl Drop for DiskLeaseV1<'_> {
    fn drop(&mut self) {
        let mut s = self.job.ctx.cleanup();
        let cleanup = (|| {
            match item(&s.reservations, self.key)? {
                ReservationEntry::Disk { job, bytes }
                    if *job == self.job.key && *bytes == self.bytes => {}
                _ => return None,
            }
            let disk = s.disk.checked_sub(self.bytes)?;
            let j = item_mut(&mut s.jobs, self.job.key)?;
            let local = j.stats.disk_reserved.checked_sub(self.bytes)?;
            let reservations = j.stats.live_reservations.checked_sub(1)?;
            j.stats.disk_reserved = local;
            j.stats.live_reservations = reservations;
            s.disk = disk;
            release(&mut s.reservations, self.key).then_some(())
        })();
        if cleanup.is_none() {
            s.health = H::InvariantUnavailable;
        }
    }
}
impl Drop for JobBudgetV1 {
    fn drop(&mut self) {
        let mut s = self.ctx.cleanup();
        let Some(job) = item(&s.jobs, self.key).copied() else {
            s.health = H::InvariantUnavailable;
            return;
        };
        if job.closed {
            s.health = H::InvariantUnavailable;
            return;
        }
        if job.stats.distinct_pins != 0
            || job.stats.live_reservations != 0
            || job.stats.disk_reserved != 0
            || job.stats.pinned_bytes != 0
            || job.stats.pending_bytes != 0
        {
            if let Some(j) = item_mut(&mut s.jobs, self.key) {
                j.closed = true;
            }
            if s.health == H::Ready {
                s.health = H::LeakedGuard;
            }
            return;
        }
        let Some(workers) = s.workers.checked_sub(job.stats.workers_held) else {
            s.health = H::InvariantUnavailable;
            return;
        };
        if release(&mut s.jobs, self.key) {
            s.workers = workers;
        } else {
            s.health = H::InvariantUnavailable;
        }
    }
}
impl TrackedBytesV1 {
    pub fn owner_id(&self) -> ResourceOwnerIdV1 {
        self.inner.id
    }
    pub fn len(&self) -> u64 {
        self.inner.bytes.as_ref().map_or(0, |v| v.len() as u64)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn capacity_bytes(&self) -> u64 {
        self.inner.capacity
    }
    pub fn same_owner(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}
impl PinnedBytesV1<'_> {
    pub fn as_slice(&self) -> &[u8] {
        self.owner
            .inner
            .bytes
            .as_deref()
            .expect("committed owner bytes")
    }
    pub fn owner_id(&self) -> ResourceOwnerIdV1 {
        self.owner.owner_id()
    }
    pub fn capacity_bytes(&self) -> u64 {
        self.owner.capacity_bytes()
    }
    pub fn share(&self) -> TrackedBytesV1 {
        self.owner.clone()
    }
}
impl Drop for PinnedBytesV1<'_> {
    fn drop(&mut self) {
        let mut s = self.job.ctx.cleanup();
        let cleanup = (|| {
            let p = *item(&s.pins, self.key)?;
            if !p.live
                || p.ref_count == 0
                || p.job != self.job.key
                || p.owner != self.owner.owner_id()
                || p.capacity != self.owner.capacity_bytes()
            {
                return None;
            }
            if p.ref_count > 1 {
                item_mut(&mut s.pins, self.key)?.ref_count = p.ref_count - 1;
                return Some(());
            }
            let j = item_mut(&mut s.jobs, self.job.key)?;
            let pinned = j.stats.pinned_bytes.checked_sub(p.capacity)?;
            let pins = j.stats.distinct_pins.checked_sub(1)?;
            j.stats.pinned_bytes = pinned;
            j.stats.distinct_pins = pins;
            release(&mut s.pins, self.key).then_some(())
        })();
        if cleanup.is_none() {
            s.health = H::InvariantUnavailable;
        }
        // The field owner is dropped only after this whole Drop method returns,
        // including release of its local mutex guard.
    }
}
impl Drop for OwnerInner {
    fn drop(&mut self) {
        let bytes = self.bytes.take();
        drop(bytes);
        checkpoint(TestPoint::AfterVecDrop {
            owner: Some(self.id),
        });
        if !self.committed {
            return;
        }
        let mut s = self.ctx.cleanup();
        let cleanup = (|| {
            let o = item(&s.owners, self.id)?;
            if !o.committed || o.capacity != self.capacity {
                return None;
            }
            let committed = s.committed.checked_sub(self.capacity)?;
            if !release(&mut s.owners, self.id) {
                return None;
            }
            s.committed = committed;
            Some(())
        })();
        if cleanup.is_none() {
            s.health = H::InvariantUnavailable;
        }
    }
}

// Native Vec ownership stays outside the ledger mutex. The test-only callback
// observes the actual deallocation before the reservation guard is released.
struct NativeBuffer(Option<Vec<u8>>);
impl NativeBuffer {
    fn new() -> Self {
        Self(Some(Vec::new()))
    }
    fn get_mut(&mut self) -> &mut Vec<u8> {
        self.0.as_mut().expect("private live buffer")
    }
    fn take(&mut self) -> Vec<u8> {
        self.0.take().expect("private live buffer")
    }
}
impl Drop for NativeBuffer {
    fn drop(&mut self) {
        if let Some(bytes) = self.0.take() {
            drop(bytes);
            checkpoint(TestPoint::AfterVecDrop { owner: None });
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TableKind {
    Jobs,
    Owners,
    Reservations,
    Pins,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TestPoint {
    #[cfg(test)]
    BeforeMetadataReserve {
        table: TableKind,
    },
    AfterMetadataReserve {
        table: TableKind,
        requested_bytes: u64,
        actual_bytes: u64,
        ptr: usize,
    },
    AfterReservation,
    BeforeNative,
    AfterNative {
        requested: u64,
        actual: u64,
        ptr: usize,
    },
    AfterMaterialization,
    BeforeChunk {
        initialized: u64,
    },
    #[cfg(test)]
    BeforeZeroWrite {
        initialized: u64,
        chunk: u64,
    },
    AfterChunk {
        initialized: u64,
    },
    BeforeOwnerShell,
    BeforeCommit,
    AfterCommit,
    AfterVecDrop {
        owner: Option<ResourceOwnerIdV1>,
    },
}
#[cfg(not(test))]
#[inline(always)]
fn checkpoint(_point: TestPoint) {}
#[cfg(test)]
type TestProbe = Option<Box<dyn FnMut(TestPoint)>>;
#[cfg(test)]
thread_local! {
    static TEST_PROBE:std::cell::RefCell<TestProbe> = const {std::cell::RefCell::new(None)};
    static TEST_RESERVE_EXTRA:std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
    static TEST_METADATA_EXTRA:std::cell::Cell<(Option<TableKind>,usize)> = const {std::cell::Cell::new((None,0))};
}
#[cfg(test)]
fn checkpoint(point: TestPoint) {
    TEST_PROBE.with(|probe| {
        if let Some(f) = probe.borrow_mut().as_mut() {
            f(point);
        }
    });
}
fn native_reserve(v: &mut Vec<u8>, n: usize) -> Result<(), std::collections::TryReserveError> {
    #[cfg(test)]
    let n =
        TEST_RESERVE_EXTRA.with(|extra| n.checked_add(extra.get()).expect("valid test reserve"));
    v.try_reserve_exact(n)
}

#[cfg(test)]
#[path = "ledger-reference-tests.rs"]
mod ledger_reference_tests;

#[cfg(test)]
mod resource_overlay;
