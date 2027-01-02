//! Experimental shared bounded resource ledger and immutable byte carrier.
use super::{
    EnvironmentFactsV1, ResolvedResourcePolicyV1, ResourceLimitsV1, ResourcePolicyErrorV1,
    ResourceProfileV1, ResourceRequestV1, resolve_resource_policy_v1,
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
/// Context-local observation sequence; caller IDs are opaque, not timestamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceObservationEpochV1 {
    pub sequence: u64,
    pub observation_id: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceObservationSnapshotV1 {
    pub epoch: ResourceObservationEpochV1,
    pub policy: ResolvedResourcePolicyV1,
    pub ledger: ResourceContextSnapshotV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceObservationErrorCodeV1 {
    Cancelled,
    Unavailable,
    UnsupportedProfile,
    Busy,
    StaleObservation,
    Policy,
    Overflow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceObservationErrorV1 {
    pub code: ResourceObservationErrorCodeV1,
    pub current_observation_id: Option<u64>,
    pub supplied_observation_id: Option<u64>,
    pub policy_error: Option<ResourcePolicyErrorV1>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceObservationRefreshReceiptV1 {
    pub previous_epoch: ResourceObservationEpochV1,
    pub current: ResourceObservationSnapshotV1,
    pub previous_pressure_unknown: bool,
}
fn observation_error(
    code: ResourceObservationErrorCodeV1,
    current_observation_id: Option<u64>,
    supplied_observation_id: Option<u64>,
) -> ResourceObservationErrorV1 {
    ResourceObservationErrorV1 {
        code,
        current_observation_id,
        supplied_observation_id,
        policy_error: None,
    }
}

/// A logical range of bytes, with a zero-based offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteRangeV1 {
    pub offset: u64,
    pub len: u64,
}

/// A repeated scalar patch, relative to the materialized output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScalarBytePatchV1 {
    pub offset: u64,
    pub len: u64,
    pub value: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyPatchInputOperandV1 {
    Source,
    Destination,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyPatchInputCodeV1 {
    ForeignContext,
    WrongJob,
    Range,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyPatchInputErrorV1 {
    pub operand: CopyPatchInputOperandV1,
    pub code: CopyPatchInputCodeV1,
    pub need: Option<u128>,
    pub cap: Option<u128>,
    pub requested_capacity: u64,
    pub actual_capacity: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyPatchErrorV1 {
    Ledger(ResourceLedgerErrorV1),
    Input(CopyPatchInputErrorV1),
}

fn copy_input(
    operand: CopyPatchInputOperandV1,
    code: CopyPatchInputCodeV1,
    requested_capacity: u64,
    need: Option<u128>,
    cap: Option<u128>,
) -> CopyPatchErrorV1 {
    CopyPatchErrorV1::Input(CopyPatchInputErrorV1 {
        operand,
        code,
        need,
        cap,
        requested_capacity,
        actual_capacity: None,
    })
}

struct PreparedCopyPatch<'a, T: NativeElement = u8> {
    source: &'a [T],
    source_offset: usize,
    patch_offset: u64,
    patch_len: u64,
    value: T,
}
enum AllocationStrategy<'a> {
    Zero,
    CopyPatch(PreparedCopyPatch<'a>),
}

// Private, closed primitive lane: only native byte and finite real F64
// carriers can enter the shared transaction. No external implementers.
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativePrimitive {
    U8,
    U32,
    U64,
    F64,
    MnaStamp,
    MnaTerm,
    MnaCoordinate,
    MnaAuditRow,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativePrimitive {
    fn width(self) -> u128 {
        match self {
            Self::U8 => 1,
            Self::U32 => 4,
            Self::U64 | Self::F64 => 8,
            Self::MnaStamp => size_of::<crate::physics::Stamp>() as u128,
            Self::MnaTerm => size_of::<MnaTerm>() as u128,
            Self::MnaCoordinate => size_of::<MnaCoordinate>() as u128,
            Self::MnaAuditRow => size_of::<AuditRow>() as u128,
        }
    }
}
trait NativeElement: Copy + Send + Sync + 'static {
    #[cfg(feature = "runtime-scalable-value-experimental")]
    const PRIMITIVE: NativePrimitive;
    const IS_BYTE: bool;
    const IS_U64: bool = false;
}
impl NativeElement for u8 {
    #[cfg(feature = "runtime-scalable-value-experimental")]
    const PRIMITIVE: NativePrimitive = NativePrimitive::U8;
    const IS_BYTE: bool = true;
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeElement for f64 {
    const PRIMITIVE: NativePrimitive = NativePrimitive::F64;
    const IS_BYTE: bool = false;
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeElement for u64 {
    const PRIMITIVE: NativePrimitive = NativePrimitive::U64;
    const IS_BYTE: bool = false;
    const IS_U64: bool = true;
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeElement for u32 {
    const PRIMITIVE: NativePrimitive = NativePrimitive::U32;
    const IS_BYTE: bool = false;
} // fixed private raw scratch only

#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeElement for crate::physics::Stamp {
    const PRIMITIVE: NativePrimitive = NativePrimitive::MnaStamp;
    const IS_BYTE: bool = false;
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[derive(Clone, Copy)]
struct MnaTerm {
    row: u64,
    col: u64,
    ordinal: u64,
    stamp: crate::physics::Stamp,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeElement for MnaTerm {
    const PRIMITIVE: NativePrimitive = NativePrimitive::MnaTerm;
    const IS_BYTE: bool = false;
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct MnaCoordinate {
    col: u64,
    row: u64,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
const _: () = assert!(size_of::<MnaCoordinate>() == 16);
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeElement for MnaCoordinate {
    const PRIMITIVE: NativePrimitive = NativePrimitive::MnaCoordinate;
    const IS_BYTE: bool = false;
}
#[cfg(feature = "runtime-scalable-value-experimental")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct AuditRow {
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) scale_lower: f64,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl NativeElement for AuditRow {
    const PRIMITIVE: NativePrimitive = NativePrimitive::MnaAuditRow;
    const IS_BYTE: bool = false;
}
trait NativeInitializer {
    type Element: NativeElement;
    type Failure;
    fn ledger(e: E) -> Self::Failure;
    // Only external typed ingress requests a cumulative transfer floor.
    fn payload_floor(&self, _requested_bytes: u64) -> Option<u64> {
        None
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        values: &mut Vec<Self::Element>,
        n: u64,
        actual_capacity: u64,
        cancel: &AtomicBool,
    ) -> Result<(), Self::Failure>;
}
struct NativeAllocation<T: NativeElement> {
    key: Key,
    owner: Arc<OwnerInner<T>>,
    receipt: AllocationReceiptV1,
}

#[derive(Clone, Copy)]
enum SourceBindingError {
    Ledger(E),
    ForeignContext,
    WrongJob,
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
    Ok(choose_many::<T, 1>(slots, dim)?[0])
}
// All selected keys are provisional: no generation/entry changes until the
// complete caller transaction passes every capacity and resource check.
fn choose_many<T, const N: usize>(slots: &[Slot<T>], dim: D) -> R<[Key; N]> {
    let mut keys = [Key {
        slot: 0,
        generation: 0,
    }; N];
    if N == 0 {
        return Ok(keys);
    }
    let mut found = 0;
    let mut unavailable = 0_u128;
    for (index, slot) in slots.iter().enumerate() {
        if slot.entry.is_none() && !slot.retired {
            let generation = slot.generation.checked_add(1).ok_or_else(invariant)?;
            keys[found] = Key {
                slot: index as u32,
                generation,
            };
            found += 1;
            if found == N {
                return Ok(keys);
            }
        } else {
            unavailable += 1;
        }
    }
    Err(limit(
        C::MetadataLimit,
        dim,
        Some(L::Metadata),
        unavailable + N as u128,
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
    #[cfg(feature = "runtime-scalable-value-experimental")]
    Scratch {
        job: Key,
        requested: u64,
        actual: Option<u64>,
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
    active_policy: ResolvedResourcePolicyV1,
    observation_sequence: u64,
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
struct OwnerInner<T: NativeElement = u8> {
    ctx: Arc<ContextInner>,
    id: Key,
    // Native elements; field name retained for the incumbent byte carrier.
    bytes: Option<Vec<T>>,
    capacity: u64,
    committed: bool,
}
pub struct PinnedBytesV1<'j> {
    job: &'j JobBudgetV1,
    key: Key,
    owner: TrackedBytesV1,
}
struct HostAdmission {
    key: Key,
    owner: Key,
    pin: Key,
    peak: u64,
    local_peak: u64,
    adaptive: bool,
}
struct Reservation<'j> {
    job: &'j JobBudgetV1,
    key: Key,
    active: bool,
}

// V2 scalable context includes staged symbolic metadata. The fixed shell is
// quoted once at creation and included in observed materialized metadata.
#[cfg(feature = "runtime-scalable-value-experimental")]
pub const SCALABLE_CONTEXT_METADATA_SHELL_BYTES_V2: u64 = 8192;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub const NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3: u64 = 16384;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub const NATIVE_PROGRAM_DEFAULT_METADATA_BYTES: u64 = 256 * 1024 * 1024;

#[cfg(feature = "runtime-scalable-value-experimental")]
const SHELL_BYTES: u64 = SCALABLE_CONTEXT_METADATA_SHELL_BYTES_V2;
#[cfg(not(feature = "runtime-scalable-value-experimental"))]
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
        + size_of::<AllocationStrategy<'static>>()
        + size_of::<PreparedCopyPatch<'static>>() * 2
        + size_of::<ByteRangeV1>()
        + size_of::<ScalarBytePatchV1>()
        + size_of::<CopyPatchErrorV1>() * 2
        + size_of::<u128>() * 4
        + size_of::<[usize; 8]>()
        + size_of::<NativeAllocation<u8>>()
        + size_of::<[u64; 2]>() // element/byte counts supplement the old byte-only path
        <= SHELL_BYTES as usize
);
// Byte source binding is a distinct pre-reservation role: no NativeBuffer,
// pending owner, or NativeAllocation result yet exists in this call. Count
// the newly factored binding error and the full old copy input/ledger errors.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<ResourceContextQuoteV1>() * 2
        + size_of::<ResolvedResourcePolicyV1>()
        + size_of::<JobEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<OwnerInner<u8>>()
        + size_of::<JobBudgetV1>()
        + size_of::<PinnedBytesV1<'static>>() * 2
        + size_of::<PreparedCopyPatch<'static>>()
        + size_of::<ByteRangeV1>()
        + size_of::<ScalarBytePatchV1>()
        + size_of::<SourceBindingError>() * 2
        + size_of::<CopyPatchErrorV1>() * 2
        + size_of::<E>() * 3
        + size_of::<[u128; 4]>()
        + size_of::<[usize; 24]>()
        <= SHELL_BYTES as usize
);
// Optional transfer floor is a transient pre-reservation scalar; unlike
// the NativeAllocation role, no native buffer/owner/result exists yet.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<ResolvedResourcePolicyV1>() * 2
        + size_of::<JobEntry>() * 2
        + size_of::<ReservationEntry>() * 2
        + size_of::<OwnerEntry>() * 2
        + size_of::<PinEntry>() * 2
        + size_of::<Reservation<'static>>()
        + size_of::<JobBudgetV1>()
        + size_of::<E>() * 3
        + size_of::<AllocationStrategy<'static>>()
        + size_of::<PreparedCopyPatch<'static>>() * 2
        + size_of::<Option<u64>>()
        + size_of::<[u128; 8]>()
        + size_of::<[usize; 24]>()
        <= SHELL_BYTES as usize
);
// Refresh is quiescent: no allocation/copy transaction or pending owner
// exists concurrently in the same context. Count the context plus the active
// refresh frame, resolver request/results, complete receipt and snapshots,
// diagnostics, scalar scan variables and context control overhead.
const _: () = assert!(
    size_of::<ContextInner>()
        + size_of::<ResourceContextV1>()
        + size_of::<EnvironmentFactsV1>() * 2
        + size_of::<ResourceRequestV1>()
        + size_of::<ResolvedResourcePolicyV1>() * 3
        + size_of::<super::AdaptiveResolutionV1>()
        + size_of::<ResourceObservationEpochV1>() * 2
        + size_of::<ResourceContextSnapshotV1>()
        + size_of::<ResourceObservationSnapshotV1>()
        + size_of::<ResourceObservationRefreshReceiptV1>()
        + size_of::<ResourceObservationErrorV1>() * 3
        + size_of::<ResourcePolicyErrorV1>()
        + size_of::<OwnerEntry>()
        + size_of::<u128>() * 2
        + size_of::<[usize; 24]>()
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
    quote_context_with_shell(request, slots, SHELL_BYTES)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn quote_native_program_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
) -> R<ResourceContextQuoteV1> {
    quote_context_with_shell(request, slots, NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn quote_native_program_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    shell: u64,
) -> R<ResourceContextQuoteV1> {
    quote_context_with_shell(
        request,
        slots,
        shell.max(NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3),
    )
}
fn quote_context_with_shell(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    shell_bytes: u64,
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
    let total = table_bytes + shell_bytes as u128 + owner_shell_bytes;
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
            shell_bytes,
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
    create_context_with_shell(request, slots, cancel, SHELL_BYTES)
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn create_native_program_context_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
) -> R<ResourceContextV1> {
    create_context_with_shell(
        request,
        slots,
        cancel,
        NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3,
    )
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn create_native_program_context_with_shell_v1(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell: u64,
) -> R<ResourceContextV1> {
    create_context_with_shell(
        request,
        slots,
        cancel,
        shell.max(NATIVE_PROGRAM_METADATA_SHELL_BYTES_V3),
    )
}
fn create_context_with_shell(
    request: ResourceRequestV1,
    slots: LedgerSlotsV1,
    cancel: &AtomicBool,
    shell_bytes: u64,
) -> R<ResourceContextV1> {
    check_cancel(cancel)?;
    let quote = quote_context_with_shell(request, slots, shell_bytes)?;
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
            active_policy: quote.policy,
            observation_sequence: 0,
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
    fn observation_epoch(&self) -> ResourceObservationEpochV1 {
        ResourceObservationEpochV1 {
            sequence: self.observation_sequence,
            observation_id: self.active_policy.adaptive.map(|a| a.facts.observation_id),
        }
    }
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
    fn payload(
        &self,
        job: JobEntry,
        delta: u64,
        policy: &ResolvedResourcePolicyV1,
    ) -> R<(u64, u64)> {
        let global = self.payload as u128 + delta as u128;
        let local = job.stats.payload_spent as u128 + delta as u128;
        within(
            global,
            policy.project_limits.payload_bytes as u128,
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
        Ok((global as u64, local as u64))
    }
}
impl ResourceContextV1 {
    /// Returns the original creation policy, which never changes.
    /// Use current_policy or snapshot_observation_v1 after a refresh.
    pub fn policy(&self) -> ResolvedResourcePolicyV1 {
        self.inner.quote.policy
    }
    pub fn metadata_quote(&self) -> LedgerMetadataQuoteV1 {
        self.inner.quote.metadata
    }
    /// Untagged compatibility snapshot; do not compare observed counters
    /// across refreshes without their observation epoch.
    pub fn snapshot(&self) -> R<ResourceContextSnapshotV1> {
        let s = self.inner.diagnostic()?;
        Ok(self.snapshot_locked(&s))
    }
    fn snapshot_locked(&self, s: &LedgerState) -> ResourceContextSnapshotV1 {
        let (live_job_slots, retired_jobs) = count(&s.jobs);
        let leaked_jobs = s
            .jobs
            .iter()
            .filter(|slot| slot.entry.is_some_and(|j| j.closed))
            .count() as u32;
        let (live_owners, retired_owners) = count(&s.owners);
        let (live_reservations, retired_reservations) = count(&s.reservations);
        let (live_pin_slots, retired_pins) = count(&s.pins);
        ResourceContextSnapshotV1 {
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
        }
    }

    /// Current policy under the same lock used for resource admission.
    pub fn current_policy(&self) -> Result<ResolvedResourcePolicyV1, ResourceObservationErrorV1> {
        let s = self.inner.diagnostic().map_err(|_| {
            observation_error(ResourceObservationErrorCodeV1::Unavailable, None, None)
        })?;
        Ok(s.active_policy)
    }

    /// Atomically couples current policy, epoch, and ledger counters.
    pub fn snapshot_observation_v1(
        &self,
    ) -> Result<ResourceObservationSnapshotV1, ResourceObservationErrorV1> {
        let s = self.inner.diagnostic().map_err(|_| {
            observation_error(ResourceObservationErrorCodeV1::Unavailable, None, None)
        })?;
        Ok(ResourceObservationSnapshotV1 {
            epoch: s.observation_epoch(),
            policy: s.active_policy,
            ledger: self.snapshot_locked(&s),
        })
    }

    /// Refreshes caller-supplied remaining facts only while the context is
    /// quiescent. The caller asserts that new facts already include all
    /// retained allocations; an increasing ID is not proof of OS freshness.
    pub fn refresh_observation_v1(
        &self,
        facts: EnvironmentFactsV1,
        cancel: &AtomicBool,
    ) -> Result<ResourceObservationRefreshReceiptV1, ResourceObservationErrorV1> {
        use ResourceObservationErrorCodeV1 as O;
        let supplied = Some(facts.observation_id);
        check_cancel(cancel).map_err(|_| observation_error(O::Cancelled, None, supplied))?;
        #[cfg(test)]
        checkpoint(TestPoint::BeforeRefreshLock);
        let mut s = self.inner.admission(cancel).map_err(|e| {
            observation_error(
                if e.code == C::Cancelled {
                    O::Cancelled
                } else {
                    O::Unavailable
                },
                None,
                supplied,
            )
        })?;
        let initial = self.inner.quote.policy;
        if initial.profile != ResourceProfileV1::AdaptiveLocalV1 {
            return Err(observation_error(O::UnsupportedProfile, None, supplied));
        }
        let previous_epoch = s.observation_epoch();
        let current = previous_epoch.observation_id;
        let (Some(initial_adaptive), Some(current_id)) = (initial.adaptive, current) else {
            s.health = H::InvariantUnavailable;
            return Err(observation_error(O::Unavailable, None, supplied));
        };
        // Idle jobs still own worker leases; no job may cross an epoch.
        if s.jobs.iter().any(|slot| slot.entry.is_some()) {
            return Err(observation_error(O::Busy, current, supplied));
        }
        // With no live job, these charges/slots cannot be present in a valid state.
        if s.reservations.iter().any(|slot| slot.entry.is_some())
            || s.pins.iter().any(|slot| slot.entry.is_some())
            || s.workers != 0
            || s.pending != 0
            || s.disk != 0
            || s.epoch_pending != 0
        {
            s.health = H::InvariantUnavailable;
            return Err(observation_error(O::Unavailable, None, supplied));
        }
        let mut owner_bytes = 0_u128;
        for slot in &s.owners {
            if let Some(owner) = slot.entry {
                if !owner.committed || slot.retired || slot.generation == 0 {
                    s.health = H::InvariantUnavailable;
                    return Err(observation_error(O::Unavailable, None, supplied));
                }
                // At most u32::MAX slots, each capacity at most u64::MAX.
                let Some(total) = owner_bytes.checked_add(owner.capacity as u128) else {
                    s.health = H::InvariantUnavailable;
                    return Err(observation_error(O::Unavailable, None, supplied));
                };
                owner_bytes = total;
            }
        }
        if owner_bytes != s.committed as u128 {
            s.health = H::InvariantUnavailable;
            return Err(observation_error(O::Unavailable, None, supplied));
        }
        if facts.observation_id <= current_id {
            return Err(observation_error(O::StaleObservation, current, supplied));
        }
        let policy = resolve_resource_policy_v1(ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: initial.project_limits,
            host_headroom: initial_adaptive.host.requested_headroom,
            disk_headroom: initial_adaptive.requested_disk_headroom,
            facts,
        })
        .map_err(|e| ResourceObservationErrorV1 {
            policy_error: Some(e),
            ..observation_error(O::Policy, current, supplied)
        })?;
        let sequence = s
            .observation_sequence
            .checked_add(1)
            .ok_or_else(|| observation_error(O::Overflow, current, supplied))?;
        let epoch = ResourceObservationEpochV1 {
            sequence,
            observation_id: supplied,
        };
        let previous_pressure_unknown = s.pressure_unknown;
        // Complete the bounded metadata-only snapshot scan before the final
        // cancellation check, then prepare the receipt without another scan.
        let mut ledger = self.snapshot_locked(&s);
        ledger.host_epoch_unmaterialized = 0;
        ledger.host_epoch_materialized = 0;
        ledger.pressure_unknown = false;
        let receipt = ResourceObservationRefreshReceiptV1 {
            previous_epoch,
            current: ResourceObservationSnapshotV1 {
                epoch,
                policy,
                ledger,
            },
            previous_pressure_unknown,
        };
        // Deterministic test-only final safe point: no callback/reentry under
        // the mutex, only a direct flag injection before the real check.
        #[cfg(test)]
        TEST_REFRESH_CANCEL_BEFORE_COMMIT.with(|inject| {
            if inject.get() {
                cancel.store(true, Ordering::Release);
            }
        });
        check_cancel(cancel).map_err(|_| observation_error(O::Cancelled, current, supplied))?;
        // Linearization point: no allocation, fallible action, or metadata
        // scan after these assignments. Existing committed owners remain charged.
        s.active_policy = policy;
        s.observation_sequence = sequence;
        s.epoch_pending = 0;
        s.epoch_materialized = 0;
        s.pressure_unknown = false;
        drop(s);
        #[cfg(test)]
        checkpoint(TestPoint::AfterRefreshCommit);
        Ok(receipt)
    }

    pub fn open_job(&self, limits: ResourceLimitsV1, cancel: &AtomicBool) -> R<JobBudgetV1> {
        let mut s = self.inner.admission(cancel)?;
        let policy = s.active_policy;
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
        let (global, local) = s.work(job, delta, &s.active_policy)?;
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
        let (global, local) = s.payload(job, delta, &s.active_policy)?;
        item_mut(&mut s.jobs, self.key)
            .ok_or_else(invariant)?
            .stats
            .payload_spent = local;
        s.payload = global;
        Ok(())
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    fn debit_ingress(&self, work: u128, payload: u64, cancel: &AtomicBool) -> R<()> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        // Frozen precedence: context/job work, then context/job payload.
        let (global_work, local_work) = s.work(job, work, &s.active_policy)?;
        let (global_payload, local_payload) = s.payload(job, payload, &s.active_policy)?;
        // All checks precede either mutation. The one lock makes this a
        // single debit of the prepaid element chunk, before source reads.
        let stats = &mut item_mut(&mut s.jobs, self.key).ok_or_else(invariant)?.stats;
        stats.work_spent = local_work;
        stats.payload_spent = local_payload;
        s.work = global_work;
        s.payload = global_payload;
        Ok(())
    }
    /// Export uses the same atomic work/payload transfer debit as ingress.
    /// The caller must pay before reading or encoding the actual output words.
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn debit_export(&self, work: u128, payload: u64, cancel: &AtomicBool) -> R<()> {
        self.debit_ingress(work, payload, cancel)
    }
    pub fn reserve_disk(&self, bytes: u64, cancel: &AtomicBool) -> R<DiskLeaseV1<'_>> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        let key = LedgerState::select(choose(&s.reservations, D::ReservationSlots), &mut s.health)?;
        let global = s.disk as u128 + bytes as u128;
        let local = job.stats.disk_reserved as u128 + bytes as u128;
        let policy = s.active_policy;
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
        let (key, owner) = self.pin_owner(&owner.inner, cancel)?;
        Ok(PinnedBytesV1 {
            job: self,
            key,
            owner: TrackedBytesV1 { inner: owner },
        })
    }
    fn pin_owner<T: NativeElement>(
        &self,
        owner: &Arc<OwnerInner<T>>,
        cancel: &AtomicBool,
    ) -> R<(Key, Arc<OwnerInner<T>>)> {
        let mut s = self.ctx.admission(cancel)?;
        let job = s.job(self.key)?;
        if !Arc::ptr_eq(&self.ctx, &owner.ctx) {
            return Err(error(C::ForeignOwner));
        }
        let id = owner.id;
        let record = item(&s.owners, id).ok_or_else(|| error(C::StaleToken))?;
        if !record.committed || record.capacity != owner.capacity {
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
            let peak = LedgerState::job_resident(job, owner.capacity)?;
            let j = item_mut(&mut s.jobs, self.key).ok_or_else(invariant)?;
            j.stats.pinned_bytes += owner.capacity;
            j.stats.distinct_pins += 1;
            j.stats.peak_resident_bytes = j.stats.peak_resident_bytes.max(peak);
            install(
                &mut s.pins,
                key,
                PinEntry {
                    job: self.key,
                    owner: id,
                    ref_count: 1,
                    capacity: owner.capacity,
                    live: true,
                },
            );
            key
        };
        Ok((key, Arc::clone(owner)))
    }
    fn reserve_host(&self, n: u64, work_floor: u128, cancel: &AtomicBool) -> R<Reservation<'_>> {
        self.reserve_host_floors(n, work_floor, None, cancel)
    }
    // One prospective host-admission implementation, used by actual reservation
    // and optional preflight. Provisional keys never mutate generations or slots.
    fn check_host_admission(
        &self,
        s: &mut LedgerState,
        n: u64,
        work_floor: u128,
        payload_floor: Option<u64>,
    ) -> R<HostAdmission> {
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
        let policy = s.active_policy;
        let peak = s.ctx_resident(n, &policy)?;
        let local_peak = LedgerState::job_resident(job, n)?;
        s.host(n as u128 + OWNER_SHELL_BYTES as u128, &policy)?;
        s.work(job, work_floor, &policy)?;
        if let Some(payload_floor) = payload_floor {
            s.payload(job, payload_floor, &policy)?;
        }
        Ok(HostAdmission {
            key,
            owner,
            pin,
            peak,
            local_peak,
            adaptive: policy.adaptive.is_some(),
        })
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    fn preflight_host(&self, n: u64, work_floor: u128, cancel: &AtomicBool) -> R<()> {
        let mut s = self.ctx.admission(cancel)?;
        self.check_host_admission(&mut s, n, work_floor, None)?;
        Ok(())
    }
    fn reserve_host_floors(
        &self,
        n: u64,
        work_floor: u128,
        payload_floor: Option<u64>,
        cancel: &AtomicBool,
    ) -> R<Reservation<'_>> {
        let mut s = self.ctx.admission(cancel)?;
        let HostAdmission {
            key,
            owner,
            pin,
            peak,
            local_peak,
            adaptive,
        } = self.check_host_admission(&mut s, n, work_floor, payload_floor)?;
        let j = item_mut(&mut s.jobs, self.key).ok_or_else(invariant)?;
        j.stats.pending_bytes += n;
        j.stats.live_reservations += 1;
        j.stats.peak_resident_bytes = j.stats.peak_resident_bytes.max(local_peak);
        s.pending += n;
        s.peak = s.peak.max(peak);
        if adaptive {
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
        let result =
            self.allocate_inner(n, n as u128, AllocationStrategy::Zero, cancel, &mut actual);
        result.map_err(|e| allocation(e, n, actual))
    }
    /// Materializes a source range into a distinct tracked owner, replacing a
    /// destination subrange with the scalar. The original pinned owner is unchanged.
    pub fn copy_with_patch<'j>(
        &'j self,
        source: &PinnedBytesV1<'_>,
        source_range: ByteRangeV1,
        patch: ScalarBytePatchV1,
        cancel: &AtomicBool,
    ) -> Result<(PinnedBytesV1<'j>, AllocationReceiptV1), CopyPatchErrorV1> {
        let prepared = self.prepare_copy_patch(source, source_range, patch, cancel)?;
        let n = source_range.len;
        let work_floor = 2 * n as u128 - patch.len as u128;
        let mut actual = None;
        self.allocate_inner(
            n,
            work_floor,
            AllocationStrategy::CopyPatch(prepared),
            cancel,
            &mut actual,
        )
        .map_err(|e| CopyPatchErrorV1::Ledger(allocation(e, n, actual)))
    }

    fn bind_source<'s, T: NativeElement>(
        &self,
        s: &mut LedgerState,
        source_job: &JobBudgetV1,
        source_key: Key,
        owner: &'s OwnerInner<T>,
    ) -> Result<&'s [T], SourceBindingError> {
        if !Arc::ptr_eq(&self.ctx, &source_job.ctx) {
            return Err(SourceBindingError::ForeignContext);
        }
        if self.key != source_job.key {
            return Err(SourceBindingError::WrongJob);
        }
        let bytes = owner.bytes.as_ref();
        let size = size_of::<T>() as u128;
        let valid_owner = Arc::ptr_eq(&self.ctx, &owner.ctx)
            && owner.committed
            && bytes.is_some_and(|v| {
                v.len() as u128 * size <= owner.capacity as u128
                    && v.capacity() as u128 * size == owner.capacity as u128
            })
            && item(&s.owners, owner.id)
                .is_some_and(|o| o.committed && o.capacity == owner.capacity)
            && item(&s.pins, source_key).is_some_and(|p| {
                p.live
                    && p.ref_count > 0
                    && p.job == self.key
                    && p.owner == owner.id
                    && p.capacity == owner.capacity
            });
        let Some(bytes) = bytes.filter(|_| valid_owner) else {
            s.health = H::InvariantUnavailable;
            return Err(SourceBindingError::Ledger(invariant()));
        };
        Ok(bytes.as_slice())
    }

    // Metadata-only validation. The immutable borrow of the source keeps its
    // exact pin/owner alive across the later independent allocation transaction.
    fn prepare_copy_patch<'s>(
        &self,
        source: &'s PinnedBytesV1<'_>,
        source_range: ByteRangeV1,
        patch: ScalarBytePatchV1,
        cancel: &AtomicBool,
    ) -> Result<PreparedCopyPatch<'s>, CopyPatchErrorV1> {
        use CopyPatchInputCodeV1 as InputCode;
        use CopyPatchInputOperandV1 as Operand;
        let n = source_range.len;
        let ledger = |e| CopyPatchErrorV1::Ledger(allocation(e, n, None));
        let mut s = self.ctx.admission(cancel).map_err(ledger)?;
        s.job(self.key).map_err(ledger)?;
        if s.pressure_unknown {
            return Err(ledger(pressure()));
        }
        let bytes = self
            .bind_source(&mut s, source.job, source.key, &source.owner.inner)
            .map_err(|e| match e {
                SourceBindingError::Ledger(e) => ledger(e),
                SourceBindingError::ForeignContext => {
                    copy_input(Operand::Source, InputCode::ForeignContext, n, None, None)
                }
                SourceBindingError::WrongJob => {
                    copy_input(Operand::Source, InputCode::WrongJob, n, None, None)
                }
            })?;
        let source_need = source_range.offset as u128 + n as u128;
        let source_cap = bytes.len() as u128;
        if source_need > source_cap {
            return Err(copy_input(
                Operand::Source,
                InputCode::Range,
                n,
                Some(source_need),
                Some(source_cap),
            ));
        }
        let destination_need = patch.offset as u128 + patch.len as u128;
        if destination_need > n as u128 {
            return Err(copy_input(
                Operand::Destination,
                InputCode::Range,
                n,
                Some(destination_need),
                Some(n as u128),
            ));
        }
        // A valid range into an existing Vec is addressable. Retain the same
        // representation check used by the shared allocation transaction.
        let cap = (usize::MAX as u128).min(isize::MAX as u128);
        if n as u128 > cap {
            return Err(ledger(limit(
                C::Representation,
                D::ResidentBytes,
                None,
                n as u128,
                cap,
            )));
        }
        let source_offset = usize::try_from(source_range.offset).map_err(|_| {
            ledger(limit(
                C::Representation,
                D::ResidentBytes,
                None,
                source_range.offset as u128,
                cap,
            ))
        })?;
        Ok(PreparedCopyPatch {
            source: bytes,
            source_offset,
            patch_offset: patch.offset,
            patch_len: patch.len,
            value: patch.value,
        })
    }

    fn allocate_inner(
        &self,
        n: u64,
        work_floor: u128,
        strategy: AllocationStrategy<'_>,
        cancel: &AtomicBool,
        actual: &mut Option<u64>,
    ) -> R<(PinnedBytesV1<'_>, AllocationReceiptV1)> {
        let out = self.allocate_transaction(n, n, work_floor, strategy, cancel, actual)?;
        Ok((
            PinnedBytesV1 {
                job: self,
                key: out.key,
                owner: TrackedBytesV1 { inner: out.owner },
            },
            out.receipt,
        ))
    }

    fn allocate_transaction<I: NativeInitializer>(
        &self,
        elements: u64,
        requested_bytes: u64,
        work_floor: u128,
        strategy: I,
        cancel: &AtomicBool,
        actual: &mut Option<u64>,
    ) -> Result<NativeAllocation<I::Element>, I::Failure> {
        let mut reservation = match strategy.payload_floor(requested_bytes) {
            None => self.reserve_host(requested_bytes, work_floor, cancel),
            Some(payload) => {
                self.reserve_host_floors(requested_bytes, work_floor, Some(payload), cancel)
            }
        }
        .map_err(I::ledger)?;
        checkpoint(TestPoint::AfterReservation);
        reservation.before_allocate(cancel).map_err(I::ledger)?;
        checkpoint(TestPoint::BeforeNative);
        let mut bytes = NativeBuffer::<I::Element>::new();
        // Representation of contiguous requested bytes was proved at admission.
        native_reserve(bytes.get_mut(), elements as usize)
            .map_err(|_| I::ledger(situated(C::Alloc, Some(D::ResidentBytes), None)))?;
        let capacity_elements = bytes.get_mut().capacity();
        // Native Vec capacity is bounded by contiguous isize bytes; widened
        // element-size multiplication is exact, then checked for u64 reporting.
        let reported = capacity_elements as u128 * size_of::<I::Element>() as u128;
        *actual = u64::try_from(reported).ok();
        if let Some(cap) = *actual {
            if I::Element::IS_BYTE {
                checkpoint(TestPoint::AfterNative {
                    requested: requested_bytes,
                    actual: cap,
                    ptr: bytes.get_mut().as_ptr() as usize,
                });
            } else if !I::Element::IS_U64 {
                #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
                checkpoint(TestPoint::F64AfterNative {
                    requested_elements: elements,
                    requested_bytes,
                    actual_capacity_elements: capacity_elements as u64,
                    actual_capacity_bytes: cap,
                    ptr: bytes.get_mut().as_ptr() as usize,
                });
            } else {
                #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
                checkpoint(TestPoint::U64AfterNative {
                    requested_elements: elements,
                    requested_bytes,
                    actual_capacity_elements: capacity_elements as u64,
                    actual_capacity_bytes: cap,
                    ptr: bytes.get_mut().as_ptr() as usize,
                });
            }
        }
        // Mandatory returned-cap inspection even if cancellation arose in native call.
        reservation
            .inspect_actual(requested_bytes, reported)
            .map_err(I::ledger)?;
        let cap = actual.ok_or_else(|| I::ledger(invariant()))?;
        checkpoint(TestPoint::AfterMaterialization);
        check_cancel(cancel).map_err(I::ledger)?;
        strategy.initialize(self, bytes.get_mut(), elements, cap, cancel)?;
        checkpoint(TestPoint::BeforeOwnerShell);
        let owner = reservation.prepare_owner(cancel).map_err(I::ledger)?;
        let mut pending = Arc::new(OwnerInner {
            ctx: Arc::clone(&self.ctx),
            id: owner,
            bytes: Some(bytes.take()),
            capacity: cap,
            committed: false,
        });
        checkpoint(TestPoint::BeforeCommit);
        let unique = Arc::get_mut(&mut pending).ok_or_else(|| I::ledger(invariant()))?;
        let key = reservation.commit(unique, cancel).map_err(I::ledger)?;
        checkpoint(TestPoint::AfterCommit);
        Ok(NativeAllocation {
            key,
            owner: pending,
            receipt: AllocationReceiptV1 {
                owner,
                requested_bytes,
                actual_capacity_bytes: cap,
                initialized_bytes: requested_bytes,
                work_credits: work_floor,
            },
        })
    }
    fn initialize_fill<T: NativeElement>(
        &self,
        bytes: &mut Vec<T>,
        n: u64,
        value: T,
        cancel: &AtomicBool,
    ) -> R<()> {
        let mut initialized = 0_u64;
        while initialized < n {
            if T::IS_BYTE {
                checkpoint(TestPoint::BeforeChunk { initialized });
            }
            let chunk = (n - initialized).min(256);
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            if !T::IS_BYTE {
                checkpoint(TestPoint::F64BeforeChunk {
                    kind: F64ChunkKind::Fill,
                    output_offset: initialized,
                    elements: chunk,
                    source_offset: None,
                    work: chunk as u128,
                });
            }
            self.debit_work(chunk as u128, cancel)?;
            #[cfg(test)]
            if T::IS_BYTE {
                checkpoint(TestPoint::BeforeZeroWrite { initialized, chunk });
            }
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            if !T::IS_BYTE {
                checkpoint(TestPoint::F64BeforeData {
                    kind: F64ChunkKind::Fill,
                    output_offset: initialized,
                    elements: chunk,
                    source_offset: None,
                    work: chunk as u128,
                });
            }
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            if !T::IS_BYTE {
                checkpoint(TestPoint::ActualF64Bulk {
                    kind: F64ChunkKind::Fill,
                    offset: initialized,
                    len: chunk,
                    source: None,
                });
            }
            bytes.resize((initialized + chunk) as usize, value);
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            if !T::IS_BYTE {
                checkpoint(TestPoint::F64AfterChunk {
                    kind: F64ChunkKind::Fill,
                    output_offset: initialized,
                    elements: chunk,
                    source_offset: None,
                    work: chunk as u128,
                });
            }
            initialized += chunk;
            if T::IS_BYTE {
                checkpoint(TestPoint::AfterChunk { initialized });
            }
        }
        Ok(())
    }

    fn initialize_copy_patch<T: NativeElement>(
        &self,
        bytes: &mut Vec<T>,
        n: u64,
        prepared: PreparedCopyPatch<'_, T>,
        cancel: &AtomicBool,
    ) -> R<()> {
        // Source and destination ends were validated against existing Vec
        // length and output length. No chunk crosses a segment boundary.
        let mut initialized = 0_u64;
        let prefix = if prepared.patch_len == 0 {
            n
        } else {
            prepared.patch_offset
        };
        let fill_end = prefix + prepared.patch_len;
        while initialized < n {
            let (end, fill) = if initialized < prefix {
                (prefix, false)
            } else if initialized < fill_end {
                (fill_end, true)
            } else {
                (n, false)
            };
            let chunk = (end - initialized).min(256);
            #[cfg(test)]
            let kind = if fill {
                CopyPatchChunkKind::Fill
            } else {
                CopyPatchChunkKind::Copy
            };
            #[cfg(test)]
            let source_offset = if fill {
                None
            } else {
                Some(prepared.source_offset as u64 + initialized)
            };
            #[cfg(test)]
            if T::IS_BYTE {
                checkpoint(TestPoint::BeforeCopyPatchChunk {
                    kind,
                    initialized,
                    chunk,
                    source_offset,
                });
            }
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            let f64_kind = if fill {
                F64ChunkKind::Patch
            } else {
                F64ChunkKind::Copy
            };
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            if !T::IS_BYTE {
                checkpoint(TestPoint::F64BeforeChunk {
                    kind: f64_kind,
                    output_offset: initialized,
                    elements: chunk,
                    source_offset,
                    work: if fill {
                        chunk as u128
                    } else {
                        2 * chunk as u128
                    },
                });
            }

            self.debit_work(
                if fill {
                    chunk as u128
                } else {
                    2 * chunk as u128
                },
                cancel,
            )?;
            #[cfg(test)]
            if T::IS_BYTE {
                checkpoint(TestPoint::BeforeCopyPatchWrite {
                    kind,
                    initialized,
                    chunk,
                    source_offset,
                });
            }
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            if !T::IS_BYTE {
                checkpoint(TestPoint::F64BeforeData {
                    kind: f64_kind,
                    output_offset: initialized,
                    elements: chunk,
                    source_offset,
                    work: if fill {
                        chunk as u128
                    } else {
                        2 * chunk as u128
                    },
                });
            }

            if fill {
                // Overwritten source bytes are never indexed/read.
                #[cfg(test)]
                if T::IS_BYTE {
                    checkpoint(TestPoint::ActualCopyPatchFill { initialized, chunk });
                }
                #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
                if !T::IS_BYTE {
                    checkpoint(TestPoint::ActualF64Bulk {
                        kind: F64ChunkKind::Patch,
                        offset: initialized,
                        len: chunk,
                        source: None,
                    });
                }
                bytes.resize((initialized + chunk) as usize, prepared.value);
            } else {
                let start = prepared.source_offset + initialized as usize;
                #[cfg(test)]
                if T::IS_BYTE {
                    checkpoint(TestPoint::ActualCopyPatchRead {
                        offset: start as u64,
                        chunk,
                    });
                }
                #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
                if !T::IS_BYTE {
                    checkpoint(TestPoint::ActualF64Bulk {
                        kind: F64ChunkKind::Copy,
                        offset: initialized,
                        len: chunk,
                        source: Some(start as u64),
                    });
                }
                bytes.extend_from_slice(&prepared.source[start..start + chunk as usize]);
            }
            #[cfg(test)]
            if T::IS_BYTE {
                checkpoint(TestPoint::AfterCopyPatchChunk {
                    kind,
                    initialized,
                    chunk,
                    source_offset,
                });
            }
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            if !T::IS_BYTE {
                checkpoint(TestPoint::F64AfterChunk {
                    kind: f64_kind,
                    output_offset: initialized,
                    elements: chunk,
                    source_offset,
                    work: if fill {
                        chunk as u128
                    } else {
                        2 * chunk as u128
                    },
                });
            }

            initialized += chunk;
        }
        Ok(())
    }
}
impl NativeInitializer for AllocationStrategy<'_> {
    type Element = u8;
    type Failure = E;
    fn ledger(e: E) -> E {
        e
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        values: &mut Vec<u8>,
        n: u64,
        _actual: u64,
        cancel: &AtomicBool,
    ) -> R<()> {
        match self {
            Self::Zero => job.initialize_fill(values, n, 0, cancel),
            Self::CopyPatch(prepared) => job.initialize_copy_patch(values, n, prepared, cancel),
        }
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
        self.prepare_owner_locked(&mut s)
    }
    fn prepare_owner_locked(&self, s: &mut LedgerState) -> R<Key> {
        let (owner, pin, requested, actual, shell_materialized) = self.entry(s)?;
        if actual.is_none() || shell_materialized {
            s.health = H::InvariantUnavailable;
            return Err(invariant());
        }
        if s.active_policy.adaptive.is_some() {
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
        Self::record_attempt(&mut s)
    }
    fn record_attempt(s: &mut LedgerState) -> R<()> {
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
        self.inspect_actual_role(n, reported, false, false)
    }
    fn inspect_actual_role(
        &self,
        n: u64,
        reported: u128,
        scratch: bool,
        strict_group: bool,
    ) -> R<()> {
        let ctx = &self.job.ctx;
        let mut s = ctx.cleanup();
        let adaptive = s.active_policy.adaptive.is_some();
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
            let host = if scratch {
                #[cfg(feature = "runtime-scalable-value-experimental")]
                {
                    match item(&s.reservations, self.key).copied() {
                        Some(ReservationEntry::Scratch {
                            job,
                            requested,
                            actual: None,
                        }) if job == self.job.key && requested == n => None,
                        _ => return Err(invariant()),
                    }
                }
                #[cfg(not(feature = "runtime-scalable-value-experimental"))]
                {
                    return Err(invariant());
                }
            } else {
                let (owner, pin, requested, old, shell_materialized) = self.entry(&s)?;
                if requested != n || old.is_some() || shell_materialized {
                    return Err(invariant());
                }
                if strict_group {
                    let valid_owner =
                        item(&s.owners, owner).is_some_and(|o| !o.committed && o.capacity == n);
                    let valid_pin = item(&s.pins, pin).is_some_and(|p| {
                        !p.live
                            && p.ref_count == 0
                            && p.capacity == n
                            && p.owner == owner
                            && p.job == self.job.key
                    });
                    if !valid_owner || !valid_pin {
                        return Err(invariant());
                    }
                }
                Some((owner, pin))
            };
            let job = s.job(self.job.key)?;
            let delta = actual - n;
            let policy = s.active_policy;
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
            if host.is_some_and(|(owner, pin)| {
                item(&s.owners, owner).is_none() || item(&s.pins, pin).is_none()
            }) || item(&s.jobs, self.job.key).is_none()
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
            if let Some((owner, pin)) = host {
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
            } else {
                #[cfg(feature = "runtime-scalable-value-experimental")]
                {
                    s.reservations[self.key.slot as usize].entry =
                        Some(ReservationEntry::Scratch {
                            job: self.job.key,
                            requested: n,
                            actual: Some(actual),
                        });
                }
            }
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
    fn commit<T: NativeElement>(
        &mut self,
        unique: &mut OwnerInner<T>,
        cancel: &AtomicBool,
    ) -> R<Key> {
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
            let epoch_pending = if s.active_policy.adaptive.is_some() {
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
fn release_pin(job: &JobBudgetV1, key: Key, owner: Key, capacity: u64) {
    let mut s = job.ctx.cleanup();
    let cleanup = (|| {
        let p = *item(&s.pins, key)?;
        if !p.live
            || p.ref_count == 0
            || p.job != job.key
            || p.owner != owner
            || p.capacity != capacity
        {
            return None;
        }
        if p.ref_count > 1 {
            item_mut(&mut s.pins, key)?.ref_count = p.ref_count - 1;
            return Some(());
        }
        let j = item_mut(&mut s.jobs, job.key)?;
        let pinned = j.stats.pinned_bytes.checked_sub(p.capacity)?;
        let pins = j.stats.distinct_pins.checked_sub(1)?;
        j.stats.pinned_bytes = pinned;
        j.stats.distinct_pins = pins;
        release(&mut s.pins, key).then_some(())
    })();
    if cleanup.is_none() {
        s.health = H::InvariantUnavailable;
    }
    // The field owner is dropped only after this whole Drop method returns,
    // including release of its local mutex guard.
}
impl Drop for PinnedBytesV1<'_> {
    fn drop(&mut self) {
        release_pin(
            self.job,
            self.key,
            self.owner.owner_id(),
            self.owner.capacity_bytes(),
        );
    }
}
impl<T: NativeElement> Drop for OwnerInner<T> {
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
struct NativeBuffer<T: NativeElement = u8>(Option<Vec<T>>);
impl<T: NativeElement> NativeBuffer<T> {
    fn new() -> Self {
        Self(Some(Vec::new()))
    }
    fn get_mut(&mut self) -> &mut Vec<T> {
        self.0.as_mut().expect("private live buffer")
    }
    fn take(&mut self) -> Vec<T> {
        self.0.take().expect("private live buffer")
    }
}
impl<T: NativeElement> Drop for NativeBuffer<T> {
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
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CopyPatchChunkKind {
    Copy,
    Fill,
}
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum F64ChunkKind {
    Fill,
    Copy,
    Patch,
    Scale,
    SourceLiteral,
    Binary,
    IndexGather,
    IndexAssign,
    DynamicIndex,
}
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum U64ChunkKind {
    Progression,
    Ingress,
}
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CscScanPhase {
    PointerChunk,
    ColumnEnd,
    RowChunk,
    ValueChunk,
}
// Exact test-only receipt checkpoints intentionally remain Copy and allocation-free.
#[cfg_attr(
    all(test, feature = "runtime-scalable-value-experimental"),
    allow(clippy::large_enum_variant)
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TestPoint {
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftBeforeNative {
        plane: usize,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftAfterNative {
        plane: usize,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftAfterMaterialized {
        plane: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftBeforePrepare {
        plane: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftAfterPrepare {
        plane: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftAfterVecDrop {
        plane: usize,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftBeforePay {
        phase: NativeFftPhaseV1,
        site: NativeFftSiteV1,
        count: u64,
        work: u128,
        counts: NativeFftCountsV1,
        paid_work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftAfterPay {
        phase: NativeFftPhaseV1,
        site: NativeFftSiteV1,
        count: u64,
        work: u128,
        counts: NativeFftCountsV1,
        paid_work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftAfterChunk {
        phase: NativeFftPhaseV1,
        site: NativeFftSiteV1,
        count: u64,
        work: u128,
        counts: NativeFftCountsV1,
        paid_work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftBeforeCommit {
        counts: NativeFftCountsV1,
        paid_work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeFftAfterCommit {
        counts: NativeFftCountsV1,
        paid_work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileBeforeNative {
        plane: usize,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileAfterNative {
        plane: usize,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileAfterMaterialized {
        plane: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileBeforePrepare {
        plane: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileAfterPrepare {
        plane: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileAfterVecDrop {
        plane: usize,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileBeforeCommit {},
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeComplexFileAfterCommit {},
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuPoll {
        stage: crate::matrix::factor_v1::LuStageV1,
        phase: crate::matrix::factor_v1::LuPhaseV1,
        coords: crate::matrix::factor_v1::Coords,
        counts: crate::matrix::factor_v1::LuCountsPrefixV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuBeforeAdoptChunk {
        offset: u64,
        elements: u64,
        counts: crate::matrix::factor_v1::LuCountsPrefixV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuBeforeCommit {
        stage: crate::matrix::factor_v1::LuStageV1,
        counts: crate::matrix::factor_v1::LuCountsPrefixV1,
        reserved_work: u64,
        actual_capacity_bytes: [Option<u64>; 2],
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuBeforeNative {
        role: NativeDenseLuRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuAfterNative {
        role: NativeDenseLuRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuAfterMaterialization {
        role: NativeDenseLuRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuBeforePrepare {
        role: NativeDenseLuRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuAfterPrepare {
        role: NativeDenseLuRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseLuAfterVecDrop {
        role: NativeDenseLuRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholPoll {
        stage: crate::matrix::chol_v1::CholStageV1,
        phase: crate::matrix::chol_v1::CholPhaseV1,
        coords: crate::matrix::chol_v1::Coords,
        counts: crate::matrix::chol_v1::CholWideCountsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholBeforeAdoptChunk {
        offset: u64,
        elements: u64,
        counts: crate::matrix::chol_v1::CholWideCountsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholBeforeCommit {
        stage: crate::matrix::chol_v1::CholStageV1,
        counts: crate::matrix::chol_v1::CholWideCountsV1,
        reserved_work: u64,
        actual_capacity_bytes: [Option<u64>; 1],
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholBeforeNative {
        role: NativeDenseCholRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholAfterNative {
        role: NativeDenseCholRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholAfterMaterialization {
        role: NativeDenseCholRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholBeforePrepare {
        role: NativeDenseCholRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholAfterPrepare {
        role: NativeDenseCholRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseCholAfterVecDrop {
        role: NativeDenseCholRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrPoll {
        stage: crate::matrix::qr_v1::QrStageV1,
        phase: crate::matrix::qr_v1::QrPhaseV1,
        coords: crate::matrix::qr_v1::Coords,
        counts: crate::matrix::qr_v1::QrWideCountsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrRankTailChunk {
        offset: u64,
        elements: u64,
        rank: u64,
        counts: crate::matrix::qr_v1::QrWideCountsV1,
        padded_words: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrBeforeAdoptChunk {
        role: NativeDenseQrRoleV1,
        offset: u64,
        elements: u64,
        counts: crate::matrix::qr_v1::QrWideCountsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrBeforeCommit {
        stage: crate::matrix::qr_v1::QrStageV1,
        counts: crate::matrix::qr_v1::QrWideCountsV1,
        reserved_work: u64,
        actual_capacity_bytes: [Option<u64>; 3],
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrBeforeNative {
        role: NativeDenseQrRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrAfterNative {
        role: NativeDenseQrRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrAfterMaterialization {
        role: NativeDenseQrRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrBeforePrepare {
        role: NativeDenseQrRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrAfterPrepare {
        role: NativeDenseQrRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrAfterVecDrop {
        role: NativeDenseQrRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrBeforeScratchDrop {
        role: NativeDenseQrRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrAfterScratchDrop {
        role: NativeDenseQrRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeDenseQrAfterScratchRelease {
        role: NativeDenseQrRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlBeforeAdmit {
        elements: u64,
        requested_bytes: u128,
        work_floor: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterAdmit {
        elements: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlBeforeNative {
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterNative {
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterMaterialization,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlBeforeInterpolateAction {
        index: u64,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterInterpolateAction {
        index: u64,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlBeforeInterpolateData {
        index: u64,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterInterpolateValue {
        index: u64,
        left_bits: u64,
        right_bits: u64,
        result_bits: u64,
        initialized: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlBeforeRowSeal,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterRowSeal {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlBeforeOwnerShell,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterOwnerShell,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivePwlAfterDrop {
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveAfterBind {
        drive_owner_ids: [ResourceOwnerIdV1; 3],
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveBeforeAction {
        stage: NativeMnaDriveStageV1,
        index: Option<u64>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveAfterAction {
        stage: NativeMnaDriveStageV1,
        index: Option<u64>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveBeforeData {
        stage: NativeMnaDriveStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveV2BeforeCellData {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveV2AfterCellValue {
        index: u64,
        raw_word: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveV2AfterCellIdentity {
        index: u64,
        ordinal: u64,
        tag: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveBeforeSeal {
        stage: NativeMnaDriveStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveAfterSeal {
        stage: NativeMnaDriveStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveBeforeScanBarrier,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDriveAfterScanBarrier {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanBeforeProgramPinsPush {
        program_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanAfterProgramPinsPush {
        program_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanBeforeProgramBind {
        program_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanAfterProgramBind {
        program_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanBeforeBoundProgramPush {
        program_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanAfterBoundProgramPush {
        program_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanBeforeRowPush {
        transition_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanAfterRowPush {
        transition_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanBeforeConsumer,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanObservationBeforeOutputWork {
        frame: NativePhysicsTextTimedPlanObservationFrameV1,
        work: u128,
        progress: NativePhysicsTextTimedPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanObservationAfterOutputWork {
        frame: NativePhysicsTextTimedPlanObservationFrameV1,
        work: u128,
        progress: NativePhysicsTextTimedPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanObservationBeforeOutputWrite {
        frame: NativePhysicsTextTimedPlanObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsTextTimedPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanObservationAfterOutputWrite {
        frame: NativePhysicsTextTimedPlanObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsTextTimedPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanObservationBeforeRead {
        ordinal: u64,
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTimedPlanObservationRead {
        ordinal: u64,
        index: u64,
        bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsFailureRecorded {
        stage: NativePhysicsStageV1,
        accepted_prefix: u64,
        emitted_prefix: u64,
        response_bytes: u64,
        job: Option<ResourceJobSnapshotV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsBeforeRetiredDrop {
        owner: ResourceOwnerIdV1,
        accepted_prefix: u64,
        emitted_prefix: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAdaptiveObservationBeforeOutputWork {
        frame: NativePhysicsAdaptiveObservationFrameV1,
        work: u128,
        progress: NativePhysicsAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAdaptiveObservationAfterOutputWork {
        frame: NativePhysicsAdaptiveObservationFrameV1,
        work: u128,
        progress: NativePhysicsAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAdaptiveObservationBeforeRead {
        ordinal: u64,
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAdaptiveObservationRead {
        ordinal: u64,
        index: u64,
        bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAdaptiveObservationBeforeOutputWrite {
        frame: NativePhysicsAdaptiveObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAdaptiveObservationAfterOutputWrite {
        frame: NativePhysicsAdaptiveObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationBeforeOutputWork {
        frame: NativePhysicsGeneralAdaptiveObservationFrameV1,
        work: u128,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationAfterOutputWork {
        frame: NativePhysicsGeneralAdaptiveObservationFrameV1,
        work: u128,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationBeforeOutputWrite {
        frame: NativePhysicsGeneralAdaptiveObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationAfterOutputWrite {
        frame: NativePhysicsGeneralAdaptiveObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationBeforeOutputFlush {
        frame: NativePhysicsGeneralAdaptiveObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationAfterOutputFlush {
        frame: NativePhysicsGeneralAdaptiveObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationBeforeRead {
        ordinal: u64,
        index: u64,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsGeneralAdaptiveObservationRead {
        ordinal: u64,
        index: u64,
        bits: u64,
        progress: NativePhysicsGeneralAdaptiveObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanObservationBeforeOutputWork {
        frame: NativePhysicsTextEventPlanObservationFrameV1,
        work: u128,
        progress: NativePhysicsTextEventPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanObservationAfterOutputWork {
        frame: NativePhysicsTextEventPlanObservationFrameV1,
        work: u128,
        progress: NativePhysicsTextEventPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanObservationBeforeRead {
        ordinal: u64,
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanObservationRead {
        ordinal: u64,
        index: u64,
        bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanObservationBeforeOutputWrite {
        frame: NativePhysicsTextEventPlanObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsTextEventPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanObservationAfterOutputWrite {
        frame: NativePhysicsTextEventPlanObservationFrameV1,
        bytes: u64,
        progress: NativePhysicsTextEventPlanObservationProgressV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsObservationBeforeOutputWork {
        frame: NativePhysicsObservationFrameV2,
        work: u128,
        progress: NativePhysicsObservationProgressV2,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsObservationAfterOutputWork {
        frame: NativePhysicsObservationFrameV2,
        work: u128,
        progress: NativePhysicsObservationProgressV2,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsObservationRead {
        ordinal: u64,
        index: u64,
        bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsObservationBeforeOutputWrite {
        frame: NativePhysicsObservationFrameV2,
        bytes: u64,
        progress: NativePhysicsObservationProgressV2,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsObservationFailureRecorded {
        stage: NativePhysicsStageV1,
        frame: Option<NativePhysicsObservationFrameV2>,
        progress: NativePhysicsObservationProgressV2,
        job: Option<ResourceJobSnapshotV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsObservationBeforeRetiredDrop {
        owner: ResourceOwnerIdV1,
        progress: NativePhysicsObservationProgressV2,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsRefinedObservationBeforeOutputWork {
        frame: NativePhysicsRefinedObservationFrameV3,
        work: u128,
        progress: NativePhysicsRefinedObservationProgressV3,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsRefinedObservationAfterOutputWork {
        frame: NativePhysicsRefinedObservationFrameV3,
        work: u128,
        progress: NativePhysicsRefinedObservationProgressV3,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsRefinedObservationRead {
        ordinal: u64,
        index: u64,
        bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsRefinedObservationBeforeOutputWrite {
        frame: NativePhysicsRefinedObservationFrameV3,
        bytes: u64,
        progress: NativePhysicsRefinedObservationProgressV3,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsRefinedObservationFailureRecorded {
        stage: NativePhysicsStageV1,
        frame: Option<NativePhysicsRefinedObservationFrameV3>,
        progress: NativePhysicsRefinedObservationProgressV3,
        job: Option<ResourceJobSnapshotV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsRefinedObservationBeforeRetiredDrop {
        owner: ResourceOwnerIdV1,
        progress: NativePhysicsRefinedObservationProgressV3,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsBeforeHeader {},
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAfterHeaderAuthorization {},
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsBeforeFileRead {
        offset: u64,
        words: u64,
        is_f64: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsBeforeFileEof {
        offset: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsBeforeOutputWork {
        stage: NativePhysicsStageV1,
        accepted_prefix: u64,
        emitted_prefix: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsAfterOutputWork {
        stage: NativePhysicsStageV1,
        accepted_prefix: u64,
        emitted_prefix: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsBeforeOutputWrite {
        stage: NativePhysicsStageV1,
        bytes: u64,
        accepted_prefix: u64,
        emitted_prefix: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsBeforeAdmit {
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsBeforeNative {
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsAfterNative {
        requested_bytes: u64,
        actual_capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsAfterActual {
        actual_capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsBeforePush {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsAfterPush {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsAfterVecDrop {
        actual_capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsEventPlanRowsAfterRelease {
        actual_capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTextBeforeRefill {
        stage: NativePhysicsStageV1,
        offset: u64,
        bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTextAfterRefillAuthorization {
        stage: NativePhysicsStageV1,
        offset: u64,
        bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTextBeforeEof {
        offset: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTextAfterEofAuthorization {
        offset: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativePhysicsTextSectionCommitted {
        stage: NativePhysicsStageV1,
        owner: ResourceOwnerIdV1,
        capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaScheduleBeforePair {
        stage: group_native::NativeMnaDrivenScheduleStageV1,
        ordinal: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaScheduleAfterAuthorization {
        stage: group_native::NativeMnaDrivenScheduleStageV1,
        ordinal: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaScheduleBeforeSeal {
        stage: group_native::NativeMnaDrivenScheduleStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaTimedEventRosterBeforeAction {
        stage: group_native::NativeMnaDrivenTimedEventRosterStageV1,
        row_index: Option<u64>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaTimedEventRosterAfterAction {
        stage: group_native::NativeMnaDrivenTimedEventRosterStageV1,
        row_index: Option<u64>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaTimedEventRosterBeforeRowRead {
        stage: group_native::NativeMnaDrivenTimedEventRosterStageV1,
        row_index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaTimedEventRosterAfterRowRead {
        stage: group_native::NativeMnaDrivenTimedEventRosterStageV1,
        row_index: u64,
        schedule_ordinal: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaTimedEventRosterBeforeSeal {
        stage: group_native::NativeMnaDrivenTimedEventRosterStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaTimedEventRosterAfterSeal {
        stage: group_native::NativeMnaDrivenTimedEventRosterStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenBdf2AcceptanceAfterBind {
        program_owner_ids: [ResourceOwnerIdV1; 3],
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
        guess_owner_id: ResourceOwnerIdV1,
        previous_lineage_id: u64,
        previous_owner_id: ResourceOwnerIdV1,
        older_lineage_id: u64,
        older_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenEventAcceptanceAfterBind {
        old_program_owner_ids: [ResourceOwnerIdV1; 3],
        right_program_owner_ids: [ResourceOwnerIdV1; 3],
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
        guess_owner_id: ResourceOwnerIdV1,
        previous_lineage_id: u64,
        previous_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenBeAcceptanceAfterBind {
        program_owner_ids: [ResourceOwnerIdV1; 3],
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
        guess_owner_id: ResourceOwnerIdV1,
        previous_lineage_id: u64,
        previous_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenAcceptanceAfterBind {
        program_owner_ids: [ResourceOwnerIdV1; 3],
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenBeforeCursorAction {
        phase: group_native::NativeMnaDrivenCursorPhaseV1,
        record: u64,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenAfterCursorAction {
        phase: group_native::NativeMnaDrivenCursorPhaseV1,
        record: u64,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenBeforeCursorData {
        phase: group_native::NativeMnaDrivenCursorPhaseV1,
        record: u64,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaDrivenAfterCursorData {
        phase: group_native::NativeMnaDrivenCursorPhaseV1,
        record: u64,
        tag: u64,
        selected_index: Option<u64>,
        effective_bits: Option<u64>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceAfterBind {
        guess_owner_id: ResourceOwnerIdV1,
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEventAcceptanceAfterBind {
        guess_owner_id: ResourceOwnerIdV1,
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
        previous_lineage_id: u64,
        previous_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaBeAcceptanceAfterBind {
        guess_owner_id: ResourceOwnerIdV1,
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
        previous_lineage_id: u64,
        previous_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaBdf2AcceptanceAfterBind {
        guess_owner_id: ResourceOwnerIdV1,
        structure_owner_ids: [ResourceOwnerIdV1; 2],
        branch_kind_owner_id: Option<ResourceOwnerIdV1>,
        previous_lineage_id: u64,
        previous_owner_id: ResourceOwnerIdV1,
        older_lineage_id: u64,
        older_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeBeforeAction {
        stage: NativeMnaAdaptiveBeStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeAfterAction {
        stage: NativeMnaAdaptiveBeStageV1,
        index: Option<u64>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeBeforeData {
        stage: NativeMnaAdaptiveBeStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeBeforeSeal {
        stage: NativeMnaAdaptiveBeStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeAfterSeal {
        stage: NativeMnaAdaptiveBeStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeControllerBeforeAction {
        stage: NativeMnaAdaptiveBeControllerStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeControllerAfterAction {
        stage: NativeMnaAdaptiveBeControllerStageV1,
        index: Option<u64>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeControllerBeforeData {
        stage: NativeMnaAdaptiveBeControllerStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeControllerBeforeSeal {
        stage: NativeMnaAdaptiveBeControllerStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeControllerAfterSeal {
        stage: NativeMnaAdaptiveBeControllerStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceBeforeAction {
        stage: NativeMnaInitialAcceptanceStageV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceAfterAction {
        stage: NativeMnaInitialAcceptanceStageV1,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceBeforeData {
        stage: NativeMnaInitialAcceptanceStageV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceBeforeSeal {
        stage: NativeMnaInitialAcceptanceStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceAfterSeal {
        stage: NativeMnaInitialAcceptanceStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceBeforeRepin {
        owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceAfterRepin {
        owner_id: ResourceOwnerIdV1,
        capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceAfterMove {
        owner_id: ResourceOwnerIdV1,
        capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaInitialAcceptanceBeforeFinalAdmission {
        lineage_id: u64,
        owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeGuardRosterBeforeAction {
        stage: NativeMnaAdaptiveBeGuardTransitionRosterStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeGuardRosterAfterAction {
        stage: NativeMnaAdaptiveBeGuardTransitionRosterStageV1,
        index: Option<u64>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeGuardRosterBeforeData {
        stage: NativeMnaAdaptiveBeGuardTransitionRosterStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeGuardRosterBeforeSeal {
        stage: NativeMnaAdaptiveBeGuardTransitionRosterStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeGuardRosterAfterSeal {
        stage: NativeMnaAdaptiveBeGuardTransitionRosterStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAdaptiveBeGuardTransitionBeforeRestart {
        event_lineage_id: u64,
        event_owner_id: ResourceOwnerIdV1,
        event_time_bits: u64,
        event_publication: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalBeforeAction {
        stage: NativeMnaPhysicalAuditStageV1,
        index: Option<u64>,
        role: Option<NativeMnaPhysicalAuditRoleV1>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalAfterAction {
        stage: NativeMnaPhysicalAuditStageV1,
        index: Option<u64>,
        role: Option<NativeMnaPhysicalAuditRoleV1>,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalBeforeData {
        stage: NativeMnaPhysicalAuditStageV1,
        index: Option<u64>,
        role: Option<NativeMnaPhysicalAuditRoleV1>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalAfterReservation,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalBeforeNative {
        role: NativeMnaPhysicalAuditRoleV1,
        requested_elements: u64,
        requested_bytes: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalAfterNative {
        role: NativeMnaPhysicalAuditRoleV1,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalBeforeSeal,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalAfterSeal {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalBeforeRelease {
        role: NativeMnaPhysicalAuditRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalAfterRelease {
        role: NativeMnaPhysicalAuditRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalRefinementWitness {
        witness: NativeMnaStorageLawViolationV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalRefinementBeforeEligibility {
        witness: NativeMnaStorageLawViolationV1,
        first_x_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalRefinementAfterEligibility {
        witness: NativeMnaStorageLawViolationV1,
        eligible: bool,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalRefinementDecision {
        candidate_owner_id: ResourceOwnerIdV1,
        within: bool,
        strict_descent: bool,
        decision: NativeMnaNonlinearDecisionReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalRefinementAfterAudit {
        first: bool,
        passed: bool,
        owner: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresDefectAfterPlanReservation,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresDefectBeforePlanRelease,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresDefectAfterPlanRelease,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresDefectBeforeAction {
        stage: GmresExactDefectStageV1,
        row_stage: Option<NativeCscDefectStageV1>,
        site: NativeCscDefectSiteV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresDefectAfterAction {
        stage: GmresExactDefectStageV1,
        row_stage: Option<NativeCscDefectStageV1>,
        site: NativeCscDefectSiteV1,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresDefectBeforeData {
        stage: GmresExactDefectStageV1,
        row_stage: Option<NativeCscDefectStageV1>,
        site: NativeCscDefectSiteV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectBeforeAction {
        stage: NativeCscDefectStageV1,
        site: NativeCscDefectSiteV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterAction {
        stage: NativeCscDefectStageV1,
        site: NativeCscDefectSiteV1,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectBeforeData {
        stage: NativeCscDefectStageV1,
        site: NativeCscDefectSiteV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterInitialBarrier {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterReservation,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectBeforeNative {
        role: NativeCscDefectRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterNative {
        role: NativeCscDefectRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterMaterialization {
        role: NativeCscDefectRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectBeforeScratchDrop {
        role: NativeCscDefectRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterScratchDrop {
        role: NativeCscDefectRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterScratchRelease {
        role: NativeCscDefectRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectBeforeOwnerShell {
        role: NativeCscDefectRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterOwnerShell {
        role: NativeCscDefectRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscDefectAfterVecDrop {
        role: NativeCscDefectRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenBeforeGauge {
        descriptor: NativeMnaEvaluationDescriptorV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenAfterGauge {
        outcome: NativeMnaVoltageGaugeOutcomeV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenBeforeCanonical {
        descriptor: NativeMnaEvaluationDescriptorV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenAfterCanonical {
        matrix: NativeCscDescriptorV1,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenBeforeRank {
        matrix: NativeCscDescriptorV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenAfterRank {
        outcome: NativeCscRankOutcomeV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenBeforePhysical {
        descriptor: NativeMnaEvaluationDescriptorV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaOpenAfterPhysical {
        passed: bool,
        owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeBeforeAction {
        stage: NativeMnaVoltageGaugeStageV1,
        site: NativeMnaVoltageGaugeSiteV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeAfterAction {
        stage: NativeMnaVoltageGaugeStageV1,
        site: NativeMnaVoltageGaugeSiteV1,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeDeviceRead {
        record: u64,
        tag: u64,
        parameter_offset: u64,
        raw_base_bits: u64,
        effective_bits: u64,
        mode: NativeMnaEvaluationMethodV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeEdge {
        record: u64,
        from: u64,
        to: u64,
        merged: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeGroundRoot {
        root: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeNodeCheck {
        node: u64,
        root: u64,
        ground_root: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeBeforeNative {
        role: NativeMnaVoltageGaugeRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeAfterNative {
        role: NativeMnaVoltageGaugeRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeBeforeScratchDrop {
        role: NativeMnaVoltageGaugeRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeAfterScratchDrop {
        role: NativeMnaVoltageGaugeRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeAfterScratchRelease {
        role: NativeMnaVoltageGaugeRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeBeforeSeal {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeMnaVoltageGaugeAfterSeal {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationOpenConductanceNoOp {
        record: u64,
        raw_bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaPhysicalOpenConductanceNoOp {
        record: u64,
        raw_bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscLuAfterAction {
        stage: NativeCscLuStageV1,
        site: NativeCscLuSiteV1,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscLuBeforeCommit {
        factor: bool,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankBeforeAction {
        stage: NativeCscRankStageV1,
        site: NativeCscRankSiteV1,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankAfterAction {
        stage: NativeCscRankStageV1,
        site: NativeCscRankSiteV1,
        cost: u64,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankActualAction {
        stage: NativeCscRankStageV1,
        site: NativeCscRankSiteV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankBeforeNative {
        role: NativeCscRankRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankAfterNative {
        role: NativeCscRankRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankBeforeScratchDrop {
        role: NativeCscRankRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankAfterScratchDrop {
        role: NativeCscRankRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankAfterScratchRelease {
        role: NativeCscRankRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankBeforeSeal {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    NativeCscRankAfterSeal {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAdaptiveBeforeAction {
        phase: NativeRlcAdaptivePhaseV1,
        stage: NativeRlcAdaptiveStageV1,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAdaptiveAfterAction {
        phase: NativeRlcAdaptivePhaseV1,
        stage: NativeRlcAdaptiveStageV1,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAdaptiveAfterScheduleSeal {
        phase: NativeRlcAdaptivePhaseV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAdaptiveBeforeIssue {
        attempt: NativeRlcAdaptiveAttemptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAdaptiveAfterIssue {
        attempt: NativeRlcAdaptiveAttemptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAdaptiveAfterAccept {
        time_bits: u64,
        history_owner_ids: [Option<ResourceOwnerIdV1>; 3],
        stats: NativeRlcAdaptiveStatsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAdaptiveAfterReject {
        time_bits: u64,
        history_owner_ids: [Option<ResourceOwnerIdV1>; 3],
        stats: NativeRlcAdaptiveStatsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeAction {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterAction {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeIndicator {
        phase: NativeRlcPhaseV1,
        candidate_ptr: usize,
        len: u64,
        tolerance_ptr: usize,
        oldest_ptr: Option<usize>,
        inputs: NativeRlcStorageIndicatorInputsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcIndicatorBeforeAction {
        phase: NativeRlcIndicatorPhaseV1,
        stage: NativeRlcIndicatorStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcIndicatorAfterAction {
        phase: NativeRlcIndicatorPhaseV1,
        stage: NativeRlcIndicatorStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterIndicator {
        receipt: NativeRlcStorageIndicatorReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterTrialAudit {
        phase: NativeRlcPhaseV1,
        candidate_ptr: usize,
        len: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeTrialCheck {
        phase: NativeRlcPhaseV1,
        candidate_ptr: usize,
        len: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcTrialCheckEntered {
        phase: NativeRlcPhaseV1,
        candidate_ptr: usize,
        len: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterTrialCheck {
        phase: NativeRlcPhaseV1,
        candidate_ptr: usize,
        len: u64,
        accepted: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeCoefficient {
        phase: NativeRlcPhaseV1,
        method: NativeRlcMethodV1,
        h_bits: u64,
        previous_h_bits: Option<u64>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterCoefficient {
        phase: NativeRlcPhaseV1,
        discretization: NativeRlcDiscretizationV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeRowProposal {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        sweep: u8,
        candidate_ptr: usize,
        proposal_ptr: usize,
        witness_ptrs: [usize; 4],
        score_ptr: usize,
        target_ptr: usize,
        len: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcRowProposalScratchReady {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        sweep: u8,
        role_ptrs: [usize; 2],
        actual_capacity_bytes: [u64; 2],
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterRowProposal {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        sweep: u8,
        receipt: NativeRlcRowSelectionReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeEquationProbe {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        kind: NativeRlcEquationProbeKindV1,
        candidate_ptr: usize,
        len: u64,
        witness_ptrs: [usize; 4],
        rhs_ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcEquationProbeScratchReady {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        kind: NativeRlcEquationProbeKindV1,
        role_ptrs: [usize; 4],
        actual_capacity_bytes: [u64; 4],
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterEquationProbe {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        kind: NativeRlcEquationProbeKindV1,
        layout: NativeRlcEquationProbeLayoutV1,
        receipt: NativeRlcEquationProbeReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeEquationCorrection {
        candidate_ptr: usize,
        rhs_ptr: usize,
        delta_ptr: usize,
        scale_ptr: usize,
        scale_owner_id: ResourceOwnerIdV1,
        len: u64,
        base_workspace_elements: u64,
        working_workspace_elements: u64,
        workspace_elements: u64,
        scratch_capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterEquationCorrection {
        candidate_ptr: usize,
        rhs_ptr: usize,
        delta_ptr: usize,
        scale_ptr: usize,
        scale_owner_id: ResourceOwnerIdV1,
        len: u64,
        correction_rhs_norm_bits: Option<u64>,
        correction_tolerance_bits: Option<u64>,
        correction_residual_norm_bits: Option<u64>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresEquationProposal {
        candidate_ptr: usize,
        proposal_ptr: usize,
        len: u64,
        changed_columns: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresEquationDecision {
        candidate_ptr: usize,
        proposal_ptr: usize,
        len: u64,
        status: NativeRlcEquationCorrectionStatusV1,
        adopted: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeNative {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterNative {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterVecDrop {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeInternalCommit {
        phase: NativeRlcPhaseV1,
        group: NativeRlcCommitGroupV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterInternalCommit {
        phase: NativeRlcPhaseV1,
        group: NativeRlcCommitGroupV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterRollback {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeGmres {
        phase: NativeRlcPhaseV1,
        rhs_owner_ids: [ResourceOwnerIdV1; 2],
        rhs_ptrs: [usize; 2],
        len: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforePlanPublish,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterPlanPublish,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterMaterialization {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeScratchDrop {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterScratchDrop {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterScratchRelease {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcBeforeShell {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    RlcAfterShell {
        phase: NativeRlcPhaseV1,
        stage: NativeRlcStageV1,
        role: NativeRlcRoleV1,
    },
    #[cfg(all(
        test,
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    ArrayBeforeSpan {
        span: NativeArraySpanV1,
    },
    #[cfg(all(
        test,
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    ArrayAfterAuthorization {
        span: NativeArraySpanV1,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(
        test,
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-foundation-experimental"
    ))]
    ArrayAfterSpan {
        span: NativeArraySpanV1,
    },

    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterScratchFloor {
        stage: NativeMnaCorrectionStageV1,
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionBeforeAction {
        stage: NativeMnaCorrectionStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterAction {
        stage: NativeMnaCorrectionStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionBeforeNative {
        role: NativeMnaCorrectionRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterNative {
        role: NativeMnaCorrectionRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterScratchRelease {
        role: NativeMnaCorrectionRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionBeforeOwnerShell {
        role: NativeMnaCorrectionRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterOwnerShell {
        role: NativeMnaCorrectionRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionBeforeCandidateScale {
        damping_bits: u64,
        delta_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterCandidateScale {
        receipt: NativeMnaDampingReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionBeforeCandidateAdd {
        damping_bits: u64,
        direction_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionVerifyRow {
        row: u64,
        center_bits: u64,
        error_bits: u64,
        unit: NativeMnaResidualUnitV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAuditUnitRow {
        row: u64,
        unit: NativeMnaResidualUnitV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionMeritRow {
        row: u64,
        old_center_bits: u64,
        old_error_bits: u64,
        new_center_bits: u64,
        new_error_bits: u64,
        unit: NativeMnaResidualUnitV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearBeforeAction {
        stage: NativeMnaNonlinearStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearAfterAction {
        stage: NativeMnaNonlinearStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearInitialRow {
        row: u64,
        center_bits: u64,
        error_bits: u64,
        unit: NativeMnaResidualUnitV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearDecisionRow {
        row: u64,
        old_center_bits: u64,
        old_error_bits: u64,
        new_center_bits: u64,
        new_error_bits: u64,
        unit: NativeMnaResidualUnitV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearInitialBeforeSeal,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearInitialAfterSeal,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearBeforeDecisionSeal,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearAfterDecisionSeal {
        candidate_owner_id: ResourceOwnerIdV1,
        outcome: NativeMnaNonlinearDecisionOutcomeV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearBeforeDirection {
        direction_index: u64,
        current_x_owner_id: ResourceOwnerIdV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaNonlinearBeforeTrial {
        trial_index: u64,
        delta_owner_id: ResourceOwnerIdV1,
        damping_bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionBeforeVerifySeal,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaCorrectionAfterVerifySeal,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSourceParameterRead {
        record: u64,
        ordinal: u8,
        offset: u64,
        raw_word: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationDiodeBeforeLaw {
        record: u64,
        parameter_offset: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationDiodeLawInputs {
        record: u64,
        parameter_offset: u64,
        is_bits: u64,
        nvt_bits: u64,
        from_bits: u64,
        to_bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationDiodeAfterLaw {
        record: u64,
        current_bits: u64,
        conductance_bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationBeforeAction {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterAction {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationBeforeNative {
        role: NativeMnaEvaluationRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterNative {
        role: NativeMnaEvaluationRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterScratchRelease {
        role: NativeMnaEvaluationRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationBeforeOwnerShell {
        role: NativeMnaEvaluationRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterOwnerShell {
        role: NativeMnaEvaluationRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureBranchKindPush {
        record: u64,
        branch_index: u64,
        tag: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationBeforeCoefficient {
        method: NativeMnaEvaluationMethodV1,
        h_bits: u64,
        previous_h_bits: Option<u64>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterCoefficient {
        discretization: NativeMnaDiscretizationV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationAfterCoefficientSeal {
        work: WorkPrepayReceiptV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationStorageBeforeStamp {
        record: u64,
        branch: u64,
        method: NativeMnaEvaluationMethodV1,
        previous_owner_id: Option<ResourceOwnerIdV1>,
        older_owner_id: Option<ResourceOwnerIdV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaEvaluationStorageStampInputs {
        record: u64,
        branch: u64,
        method: NativeMnaEvaluationMethodV1,
        previous_owner_id: Option<ResourceOwnerIdV1>,
        older_owner_id: Option<ResourceOwnerIdV1>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureBeforeAction {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterAction {
        phase: NativeMnaPhaseV1,
        stage: NativeMnaStageV1,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureTouch {
        stage: NativeMnaStageV1,
        record: u64,
        ordinal: u64,
        col: u64,
        row: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureUnique {
        read: u64,
        write: u64,
        col: u64,
        row: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterDedup {
        terms: u64,
        structural_nnz: u64,
        max_col_len: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructurePointerPush {
        index: u64,
        value: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureRowPush {
        index: u64,
        value: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureBeforeNative {
        role: NativeMnaStructureRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterNative {
        role: NativeMnaStructureRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterMaterialization {
        stage: NativeMnaStageV1,
        role: NativeMnaStructureRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureBeforeScratchDrop {
        stage: NativeMnaStageV1,
        role: NativeMnaStructureRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterScratchDrop {
        stage: NativeMnaStageV1,
        role: NativeMnaStructureRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterScratchRelease,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureBeforeOwnerShell {
        role: NativeMnaStructureRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterOwnerShell {
        role: NativeMnaStructureRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterVecDrop {
        stage: NativeMnaStageV1,
        role: NativeMnaStructureRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaStructureAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaBeforeNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterMaterialization {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaBeforeScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterScratchRelease {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaBeforeShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterVecDrop {
        role: usize,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaBeforeAction {
        stage: NativeDcCompileStageV2,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterAction {
        stage: NativeDcCompileStageV2,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveBeforeNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterMaterialization {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveBeforeScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterScratchRelease {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveBeforeShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterVecDrop {
        role: usize,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveBeforeAction {
        stage: NativeDcSolveStageV2,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterAction {
        stage: NativeDcSolveStageV2,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    MnaSolveAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterMaterialization {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterScratchRelease {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterVecDrop {
        role: usize,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterReservation,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeExactPrior {
        prior_owner_id: ResourceOwnerIdV1,
        prior_ptr: usize,
        candidate_ptr: usize,
        scratch_ptr: usize,
        len: u64,
        scratch_prefix_elements: u64,
        workspace_elements: u64,
        scratch_capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterExactPrior {
        prior_owner_id: ResourceOwnerIdV1,
        prior_ptr: usize,
        candidate_ptr: usize,
        scratch_ptr: usize,
        len: u64,
        scratch_prefix_elements: u64,
        workspace_elements: u64,
        scratch_capacity_bytes: u64,
        original_exact: bool,
        reused: bool,
        normalized_residual_bits: Option<u64>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeExactProjection {
        candidate_ptr: usize,
        scratch_ptr: usize,
        len: u64,
        scratch_prefix_elements: u64,
        workspace_elements: u64,
        scratch_capacity_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterExactProjection {
        candidate_ptr: usize,
        scratch_ptr: usize,
        len: u64,
        scratch_prefix_elements: u64,
        workspace_elements: u64,
        scratch_capacity_bytes: u64,
        sweeps: u64,
        proved_columns: u64,
        changed_columns: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresBeforeAction {
        operation: &'static str,
        index: Option<u64>,
        cost: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GmresAfterAction {
        operation: &'static str,
        index: Option<u64>,
        cost: u64,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GemmBeforeSpan {
        span: crate::matrix::f3_ordinary::core::GemmCoreSpanV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GemmAfterAuthorization {
        span: crate::matrix::f3_ordinary::core::GemmCoreSpanV1,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GemmAfterSpan {
        span: crate::matrix::f3_ordinary::core::GemmCoreSpanV1,
    },

    #[cfg(all(
        test,
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-sparse-llt-solve-experimental"
    ))]
    ContextSolveBeforeCoreCharge {
        phase: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolvePhaseV1,
        group: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolveWorkGroupV1,
        coords: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolveCoordsV1,
    },
    #[cfg(all(
        test,
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-sparse-llt-solve-experimental"
    ))]
    ContextSolveAfterCoreCharge {
        phase: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolvePhaseV1,
        group: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolveWorkGroupV1,
        coords: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolveCoordsV1,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(
        test,
        feature = "runtime-scalable-value-experimental",
        feature = "runtime-sparse-llt-solve-experimental"
    ))]
    ContextSolveAfterCoreWrite {
        phase: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolvePhaseV1,
        coords: crate::runtime_foundation::host::sparse_llt_v1::solve::LltSolveCoordsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterReservation,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltBeforeNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterNative {
        role: usize,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterMaterialization {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltBeforeWrite {
        role: usize,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterWrite {
        role: usize,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltBeforeScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterScratchDrop {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterScratchRelease {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltBeforeShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterShell {
        role: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterVecDrop {
        role: usize,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltBeforeCoreCharge {
        phase: crate::runtime_foundation::host::sparse_llt_v1::LltPhaseV1,
        group: crate::runtime_foundation::host::sparse_llt_v1::LltWorkGroupV1,
        coords: crate::runtime_foundation::host::sparse_llt_v1::LltCoordsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextLltAfterCoreCharge {
        phase: crate::runtime_foundation::host::sparse_llt_v1::LltPhaseV1,
        group: crate::runtime_foundation::host::sparse_llt_v1::LltWorkGroupV1,
        coords: crate::runtime_foundation::host::sparse_llt_v1::LltCoordsV1,
        authorized: u128,
        prepaid: u128,
    },

    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextSymbolicBeforeCoreCharge {
        phase: crate::runtime_foundation::host::sparse_symbolic_v1::SymbolicPhaseV1,
        group: crate::runtime_foundation::host::sparse_symbolic_v1::WorkGroupV1,
        coords: crate::runtime_foundation::host::sparse_symbolic_v1::SymbolicCoordsV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextSymbolicAfterCoreCharge {
        phase: crate::runtime_foundation::host::sparse_symbolic_v1::SymbolicPhaseV1,
        group: crate::runtime_foundation::host::sparse_symbolic_v1::WorkGroupV1,
        coords: crate::runtime_foundation::host::sparse_symbolic_v1::SymbolicCoordsV1,
        authorized: u128,
        prepaid: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextSymbolicBeforeAppend {
        role: SymbolicRoleV1,
        index: u64,
        elements: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextSymbolicAfterAppend {
        role: SymbolicRoleV1,
        index: u64,
        elements: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ContextSymbolicBeforeHashWord {
        phase: crate::runtime_foundation::host::sparse_symbolic_v1::SymbolicPhaseV1,
        index: u64,
    },

    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupActualWrite {
        role: group_native::GroupRoleV1,
        offset: u64,
        elements: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicActualWrite {
        stage: group_native::SymbolicStageV1,
        role: group_native::SymbolicRoleV1,
        offset: u64,
        elements: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    PlanRetainBeforeLock,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    PlanRetainAfterSuccess,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    PlanPinBeforeLock,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    PlanPinAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterStageReservation {
        stage: SymbolicStageV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicBeforeNative {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterNative {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterMaterialization {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicBeforeChunk {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicBeforeData {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterChunk {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicBeforeScratchDrop {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterScratchDrop {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterScratchRelease {
        stage: SymbolicStageV1,
        role: SymbolicRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicBeforeShell {
        role: SymbolicRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterShell {
        role: SymbolicRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterVecDrop {
        role: SymbolicRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SymbolicAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterReservation,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupBeforeNative {
        role: GroupRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterNative {
        role: GroupRoleV1,
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterMaterialization {
        role: GroupRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupBeforeChunk {
        role: GroupRoleV1,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupBeforeData {
        role: GroupRoleV1,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterChunk {
        role: GroupRoleV1,
        offset: u64,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupBeforeScratchDrop,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterScratchDrop,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterScratchRelease,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupBeforeShell {
        role: GroupRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterShell {
        role: GroupRoleV1,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupBeforeCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterCommit,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterVecDrop {
        role: GroupRoleV1,
        prepared: bool,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    GroupAfterRollback,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualSpmvInit {
        start: u64,
        elems: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualSpmvX {
        column: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualSpmvPtr {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualSpmvRow {
        slot: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualSpmvValue {
        slot: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualSpmvOutputRead {
        row: u64,
        slot: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualSpmvOutputWrite {
        row: u64,
        slot: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvBeforeInit {
        start: u64,
        elems: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvBeforeInitData {
        start: u64,
        elems: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvAfterInit {
        start: u64,
        elems: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvBeforeColumn {
        column: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvBeforeColumnData {
        column: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvAfterColumnRead {
        column: u64,
        start: u64,
        end: u64,
        x_word: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvBeforeEntries {
        column: u64,
        first_slot: u64,
        entries: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvBeforeEntriesData {
        column: u64,
        first_slot: u64,
        entries: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvAfterEntries {
        column: u64,
        first_slot: u64,
        entries: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    SpmvNonFinite {
        op: SpmvArithmeticOpV1,
        row: u64,
        column: u64,
        slot: u64,
        raw_word: u64,
        paid_chunk_work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscBeforeChunk {
        phase: CscScanPhase,
        index: u64,
        column: Option<u64>,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscBeforeData {
        phase: CscScanPhase,
        index: u64,
        column: Option<u64>,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscAfterChunk {
        phase: CscScanPhase,
        index: u64,
        column: Option<u64>,
        elements: u64,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscActualRead {
        phase: CscScanPhase,
        index: u64,
        column: Option<u64>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    CscBeforeView,

    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    U64AfterNative {
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    U64BeforeChunk {
        kind: U64ChunkKind,
        output_offset: u64,
        elements: u64,
        source_offset: Option<u64>,
        work: u128,
        payload: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    U64BeforeData {
        kind: U64ChunkKind,
        output_offset: u64,
        elements: u64,
        source_offset: Option<u64>,
        work: u128,
        payload: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    U64AfterChunk {
        kind: U64ChunkKind,
        output_offset: u64,
        elements: u64,
        source_offset: Option<u64>,
        work: u128,
        payload: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualU64ProgressionWrite {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualU64IngressCopy {
        offset: u64,
        elements: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64IngressBeforeChunk {
        output_offset: u64,
        elements: u64,
        source_offset: u64,
        work: u128,
        payload: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64IngressBeforeData {
        output_offset: u64,
        elements: u64,
        source_offset: u64,
        work: u128,
        payload: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64IngressAfterChunk {
        output_offset: u64,
        elements: u64,
        source_offset: u64,
        work: u128,
        payload: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64IngressNonFinite {
        index: u64,
        raw_word: u64,
        initialized: u64,
        paid_chunk_work: u128,
        paid_chunk_payload: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualF64IngressRead {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualF64IngressPush {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualF64Read {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    BinaryActualRead {
        operand: u8,
        logical: u64,
        physical: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    IndexActualRead {
        logical: u64,
        source_logical: u64,
        physical: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    PresentActualRead {
        logical: u64,
        physical: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    DynamicIndexSelectorBeforeDebit {
        slot: u8,
        register: usize,
        owner: ResourceOwnerIdV1,
        pin_key: ResourceOwnerIdV1,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    DynamicIndexSelectorAfterDebit {
        slot: u8,
        register: usize,
        owner: ResourceOwnerIdV1,
        pin_key: ResourceOwnerIdV1,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    DynamicIndexSelectorActualRead {
        slot: u8,
        register: usize,
        owner: ResourceOwnerIdV1,
        pin_key: ResourceOwnerIdV1,
        physical: u64,
        raw_bits: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    DynamicIndexSourcePinBound {
        owner: ResourceOwnerIdV1,
        pin_key: ResourceOwnerIdV1,
        source_logical: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    IndexAssignActualRead {
        operand: u8,
        logical: u64,
        source_logical: u64,
        physical: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualF64Push {
        index: u64,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    ActualF64Bulk {
        kind: F64ChunkKind,
        offset: u64,
        len: u64,
        source: Option<u64>,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64AfterNative {
        requested_elements: u64,
        requested_bytes: u64,
        actual_capacity_elements: u64,
        actual_capacity_bytes: u64,
        ptr: usize,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64BeforeChunk {
        kind: F64ChunkKind,
        output_offset: u64,
        elements: u64,
        source_offset: Option<u64>,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64BeforeData {
        kind: F64ChunkKind,
        output_offset: u64,
        elements: u64,
        source_offset: Option<u64>,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64AfterChunk {
        kind: F64ChunkKind,
        output_offset: u64,
        elements: u64,
        source_offset: Option<u64>,
        work: u128,
    },
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    F64NonFinite {
        index: u64,
        raw_word: u64,
        initialized: u64,
        paid_chunk_work: u128,
    },
    #[cfg(test)]
    ActualCopyPatchRead {
        offset: u64,
        chunk: u64,
    },
    #[cfg(test)]
    ActualCopyPatchFill {
        initialized: u64,
        chunk: u64,
    },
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
    #[cfg(test)]
    BeforeCopyPatchChunk {
        kind: CopyPatchChunkKind,
        initialized: u64,
        chunk: u64,
        source_offset: Option<u64>,
    },
    #[cfg(test)]
    BeforeCopyPatchWrite {
        kind: CopyPatchChunkKind,
        initialized: u64,
        chunk: u64,
        source_offset: Option<u64>,
    },
    #[cfg(test)]
    AfterCopyPatchChunk {
        kind: CopyPatchChunkKind,
        initialized: u64,
        chunk: u64,
        source_offset: Option<u64>,
    },
    BeforeOwnerShell,
    BeforeCommit,
    AfterCommit,
    #[cfg(test)]
    BeforeRefreshLock,
    #[cfg(test)]
    AfterRefreshCommit,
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
    #[cfg(feature = "runtime-scalable-value-experimental")]
    static TEST_PLAN_PIN_CANCEL_BEFORE_COMMIT:std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
    #[cfg(feature = "runtime-scalable-value-experimental")]
    static TEST_PLAN_RETAIN_CANCEL_BEFORE_SHARE:std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
    static TEST_REFRESH_CANCEL_BEFORE_COMMIT:std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}
#[cfg(test)]
fn checkpoint(point: TestPoint) {
    TEST_PROBE.with(|probe| {
        if let Some(f) = probe.borrow_mut().as_mut() {
            f(point);
        }
    });
}
fn native_reserve<T: NativeElement>(
    v: &mut Vec<T>,
    n: usize,
) -> Result<(), std::collections::TryReserveError> {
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

#[cfg(test)]
mod copy_patch_resource;
#[cfg(test)]
mod refresh_resource;

#[cfg(test)]
#[path = "copy-patch-reference-tests.rs"]
mod copy_patch_reference_tests;

#[cfg(feature = "runtime-scalable-value-experimental")]
mod f64_native;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use f64_native::*;
#[cfg(feature = "runtime-scalable-value-experimental")]
mod f64_file;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use f64_file::FileF64Error;
#[cfg(feature = "runtime-scalable-value-experimental")]
mod native_physics;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use native_physics::*;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod f64_resource;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
fn resource_actual_common_roles() -> (usize, usize, usize, usize) {
    (
        size_of::<OwnerInner>() + 2 * size_of::<usize>() + std::mem::align_of::<OwnerInner>(),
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
            + size_of::<AllocationStrategy<'static>>()
            + size_of::<PreparedCopyPatch<'static>>() * 2
            + size_of::<ByteRangeV1>()
            + size_of::<ScalarBytePatchV1>()
            + size_of::<CopyPatchErrorV1>() * 2
            + size_of::<u128>() * 4
            + size_of::<[usize; 8]>()
            + size_of::<NativeAllocation<u8>>()
            + size_of::<[u64; 2]>(),
        size_of::<ContextInner>()
            + size_of::<ResourceContextQuoteV1>() * 2
            + size_of::<ResolvedResourcePolicyV1>()
            + size_of::<JobEntry>() * 2
            + size_of::<PinEntry>() * 2
            + size_of::<OwnerEntry>() * 2
            + size_of::<OwnerInner<u8>>()
            + size_of::<JobBudgetV1>()
            + size_of::<PinnedBytesV1<'static>>() * 2
            + size_of::<PreparedCopyPatch<'static>>()
            + size_of::<ByteRangeV1>()
            + size_of::<ScalarBytePatchV1>()
            + size_of::<SourceBindingError>() * 2
            + size_of::<CopyPatchErrorV1>() * 2
            + size_of::<E>() * 3
            + size_of::<[u128; 4]>()
            + size_of::<[usize; 24]>(),
        size_of::<ContextInner>()
            + size_of::<ResourceContextV1>()
            + size_of::<EnvironmentFactsV1>() * 2
            + size_of::<ResourceRequestV1>()
            + size_of::<ResolvedResourcePolicyV1>() * 3
            + size_of::<super::AdaptiveResolutionV1>()
            + size_of::<ResourceObservationEpochV1>() * 2
            + size_of::<ResourceContextSnapshotV1>()
            + size_of::<ResourceObservationSnapshotV1>()
            + size_of::<ResourceObservationRefreshReceiptV1>()
            + size_of::<ResourceObservationErrorV1>() * 3
            + size_of::<ResourcePolicyErrorV1>()
            + size_of::<OwnerEntry>()
            + size_of::<u128>() * 2
            + size_of::<[usize; 24]>(),
    )
}

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "f64-reference-tests.rs"]
mod f64_reference_tests;

#[cfg(feature = "runtime-scalable-value-experimental")]
mod u64_native;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use u64_native::*;

#[cfg(feature = "runtime-scalable-value-experimental")]
mod csc_native;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use csc_native::*;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use f64_file::FILE_SECTION_METADATA_ROLE as NATIVE_FILE_SECTION_METADATA_ROLE;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
std::thread_local! {
    pub(crate) static TEST_NATIVE_CSC_CALC_CONTEXT_PROBE: std::cell::RefCell<Option<fn(&ResourceContextV1)>> = const { std::cell::RefCell::new(None) };
    pub(crate) static TEST_NATIVE_DENSE_LU_CALC_CONTEXT_PROBE: std::cell::RefCell<Option<fn(&ResourceContextV1)>> = const { std::cell::RefCell::new(None) };
    pub(crate) static TEST_NATIVE_DENSE_CHOL_CALC_CONTEXT_PROBE: std::cell::RefCell<Option<fn(&ResourceContextV1)>> = const { std::cell::RefCell::new(None) };
    pub(crate) static TEST_NATIVE_DENSE_QR_CALC_CONTEXT_PROBE: std::cell::RefCell<Option<fn(&ResourceContextV1)>> = const { std::cell::RefCell::new(None) };
    pub(crate) static TEST_NATIVE_COMPLEX_CALC_CONTEXT_PROBE: std::cell::RefCell<Option<fn(&ResourceContextV1)>> = const { std::cell::RefCell::new(None) };
}

#[cfg(feature = "runtime-scalable-value-experimental")]
mod spmv_native;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use spmv_native::*;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod csc_resource;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod spmv_resource;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod u64_ingress_resource;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "csc-reference-tests.rs"]
mod csc_reference_tests;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "spmv-reference-tests.rs"]
mod spmv_reference_tests;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "u64-ingress-reference-tests.rs"]
mod u64_ingress_reference_tests;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "index-csc-reference-model.rs"]
mod index_csc_reference_model;

#[cfg(feature = "runtime-scalable-value-experimental")]
mod group_native;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use group_native::COMPLEX_FILE_METADATA_ROLE;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
use group_native::GroupRoleV1;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use group_native::NATIVE_FFT_METADATA_ROLE;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NativeFftCauseV1, NativeFftCountsV1, NativeFftErrorV1, NativeFftPhaseV1, NativeFftQuoteV1,
    NativeFftReceiptV1, NativeFftSiteV1, native_fft_quote_v1,
};

#[cfg(feature = "runtime-scalable-value-experimental")]
mod plan_native;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod work_prepay;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    CONTEXT_SYMBOLIC_METADATA_ROLES_V2, ContextSparseArraysV1, ContextSparseIndexWidthV1,
    ContextSparseIngressCodeV1, ContextSparseOrderKindV1, ContextSparseOrderV1,
    ContextSparseSymbolicDescriptorV1, ContextSparseSymbolicErrorV1,
    ContextSparseSymbolicReceiptV1, PinnedSparseSymbolicPlanV1, TrackedSparseSymbolicPlanV1,
};

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use crate::runtime_foundation::host::sparse_symbolic_v1::context_prepay_meter::{
    ContextMeterCodeV1, ContextMeterErrorV1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{GroupPhaseV1, SymbolicGroupErrorV1, SymbolicRoleV1, SymbolicStageV1};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use plan_native::{PinPlanErrorV1, PinRoleV1, PlanAuthorityCodeV1, PlanAuthorityErrorV1};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use work_prepay::WorkPrepayReceiptV1;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
pub(crate) fn context_symbolic_core_observe(
    phase: crate::runtime_foundation::host::sparse_symbolic_v1::SymbolicPhaseV1,
    group: crate::runtime_foundation::host::sparse_symbolic_v1::WorkGroupV1,
    coords: crate::runtime_foundation::host::sparse_symbolic_v1::SymbolicCoordsV1,
    receipt: Option<WorkPrepayReceiptV1>,
) {
    match receipt {
        None => checkpoint(TestPoint::ContextSymbolicBeforeCoreCharge {
            phase,
            group,
            coords,
        }),
        Some(r) => checkpoint(TestPoint::ContextSymbolicAfterCoreCharge {
            phase,
            group,
            coords,
            authorized: r.authorized,
            prepaid: r.prepaid,
        }),
    }
}

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    CONTEXT_LLT_METADATA_ROLES_V2, ContextLltCoreCodeV1, ContextLltCoreErrorV1,
    ContextLltIngressCodeV1, ContextLltNativeErrorV1, ContextSparseLltDescriptorV1,
    ContextSparseLltErrorV1, ContextSparseLltReceiptV1, NUMERIC_COUNTER_COUNT, NumericCounterV1,
    PinnedContextSparseLltFactorV1, TrackedContextSparseLltFactorV1,
};

#[cfg(all(
    feature = "runtime-scalable-value-experimental",
    feature = "runtime-sparse-llt-solve-experimental"
))]
mod context_solve;
#[cfg(all(
    feature = "runtime-scalable-value-experimental",
    feature = "runtime-sparse-llt-solve-experimental"
))]
pub use context_solve::*;

#[cfg(feature = "runtime-scalable-value-experimental")]
mod gemm_native;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use gemm_native::*;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    GMRES_METADATA_ROLES_V2, GmresErrorV1, GmresInputCodeV1, GmresNumericalCodeV1, GmresOperandV1,
    GmresPolicyFieldV1, GmresPolicyV1, GmresProgressV1, GmresReceiptV1,
};

#[cfg(all(
    feature = "runtime-scalable-value-experimental",
    feature = "runtime-foundation-experimental"
))]
mod array_native;
#[cfg(all(
    feature = "runtime-scalable-value-experimental",
    feature = "runtime-foundation-experimental"
))]
pub use array_native::*;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "ledger_v1/array_resource_r.rs"]
mod array_resource_r;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use group_native::GmresCheckedFailure;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    MNA_COMPILE_METADATA_ROLES_V2, NativeDcCompileCodeV2, NativeDcCompileErrorV2,
    NativeDcCompileOperandV2, NativeDcCompileReceiptV2, NativeDcCompileRoleV2,
    NativeDcCompileStageV2, NativeDcCompiledV2,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "dc1_resource_r.rs"]
mod dc1_resource_r;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    MNA_CORRECTION_METADATA_ROLES_V1, MNA_EVALUATION_METADATA_ROLES_V1,
    MNA_STRUCTURE_METADATA_ROLES_V1, NATIVE_MNA_NONLINEAR_METADATA_ROLES_V1,
    NATIVE_MNA_NONLINEAR_METADATA_SHELL_BYTES_V1, NativeMnaCoordinateStorageV1,
    NativeMnaCorrectionAcceptanceV1, NativeMnaCorrectionAuditErrorV1,
    NativeMnaCorrectionAuditReceiptV1, NativeMnaCorrectionCauseV1, NativeMnaCorrectionCodeV1,
    NativeMnaCorrectionErrorV1, NativeMnaCorrectionOperandV1, NativeMnaCorrectionPaidV1,
    NativeMnaCorrectionPolicyV1, NativeMnaCorrectionReceiptV1, NativeMnaCorrectionRoleV1,
    NativeMnaCorrectionSolverPrefixV1, NativeMnaCorrectionStageV1, NativeMnaCorrectionToleranceV1,
    NativeMnaCorrectionVerifyReceiptV1, NativeMnaDampingReceiptV1, NativeMnaDirectionProfileV1,
    NativeMnaDiscretizationV1, NativeMnaErrorV1, NativeMnaEvaluationDescriptorV1,
    NativeMnaEvaluationMethodV1, NativeMnaEvaluationModeV1, NativeMnaEvaluationPhysicsCodeV1,
    NativeMnaEvaluationReceiptV1, NativeMnaEvaluationRoleV1, NativeMnaEvaluationV1,
    NativeMnaInitialCheckReceiptV1, NativeMnaInputCodeV1, NativeMnaInvariantCodeV1,
    NativeMnaMeritBoundsV1, NativeMnaMeritReceiptV1, NativeMnaMeritScaleV1, NativeMnaMeritSideV1,
    NativeMnaModeEvaluationErrorV1, NativeMnaNonlinearCauseV1, NativeMnaNonlinearCountsV1,
    NativeMnaNonlinearDecisionOutcomeV1, NativeMnaNonlinearDecisionReceiptV1,
    NativeMnaNonlinearErrorV1, NativeMnaNonlinearInputOperandV1, NativeMnaNonlinearLimitCodeV1,
    NativeMnaNonlinearOutcomeV1, NativeMnaNonlinearPermitV1, NativeMnaNonlinearPolicyV1,
    NativeMnaNonlinearReceiptV1, NativeMnaNonlinearStageV1, NativeMnaNonlinearWorkV1,
    NativeMnaNormalizationReceiptV1, NativeMnaOperandV1, NativeMnaPhaseV1, NativeMnaResidualUnitV1,
    NativeMnaSourceDescriptorV1, NativeMnaSourceReceiptV1, NativeMnaSourceV1, NativeMnaStageV1,
    NativeMnaStructureFamilyV1, NativeMnaStructureReceiptV1, NativeMnaStructureRoleV1,
    NativeMnaStructureV1, NativeMnaTrialAcceptanceReceiptV1,
    create_native_mna_nonlinear_context_v1, quote_native_mna_nonlinear_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    MNA_SOLVE_METADATA_ROLES_V2, NativeDcSolveErrorV2, NativeDcSolveInputCodeV2,
    NativeDcSolveOperandV2, NativeDcSolveReceiptV2, NativeDcSolveRoleV2, NativeDcSolveStageV2,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
pub(crate) fn session_test_reserve_extra(n: usize) {
    TEST_RESERVE_EXTRA.with(|x| x.set(n));
}

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    GmresEquationCorrectionObservationPhaseV1, GmresEquationCorrectionObservationV1,
    GmresRowProjectionObservationPhaseV1, GmresRowProjectionObservationV1,
    MnaOriginalProjectionBindObservationV1, RlcEquationProbeObservationV1,
    RlcRowProposalObservationV1, TEST_GMRES_EQUATION_CORRECTION_PROBE,
    TEST_GMRES_ROW_PROJECTION_PROBE, TEST_MNA_ORIGINAL_PROJECTION_BIND_PROBE,
    TEST_RLC_EQUATION_PROBE, TEST_RLC_ROW_PROPOSAL_PROBE,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    GmresExactProjectionAlgorithmV1, GmresExactProjectionReceiptV1, GmresPrivatePrefixV1,
    GmresTrialCheckBoundaryV1, NATIVE_RLC_ADAPTIVE_METADATA_ROLES_V1,
    NATIVE_RLC_ADAPTIVE_METADATA_SHELL_BYTES_V1, NATIVE_RLC_METADATA_ROLES_V1,
    NativeRlcAdaptiveAcceptedReceiptV1, NativeRlcAdaptiveAdvanceV1, NativeRlcAdaptiveAttemptV1,
    NativeRlcAdaptiveBindErrorV1, NativeRlcAdaptiveBindFailureV1, NativeRlcAdaptiveBindInputCodeV1,
    NativeRlcAdaptiveControllerV1, NativeRlcAdaptiveEntryErrorV1, NativeRlcAdaptivePermitV1,
    NativeRlcAdaptivePhaseV1, NativeRlcAdaptivePolicyV1, NativeRlcAdaptiveRejectedReceiptV1,
    NativeRlcAdaptiveStageV1, NativeRlcAdaptiveStatsV1, NativeRlcAdaptiveStatusV1,
    NativeRlcAdaptiveTerminalCodeV1, NativeRlcAdaptiveTerminalEvidenceV1, NativeRlcAuditReceiptV1,
    NativeRlcAuditedTrialPrefixV1, NativeRlcBdf2EnergyV1, NativeRlcBePlanV1,
    NativeRlcCommitGroupV1, NativeRlcCompileReceiptV1, NativeRlcCorrectionRhsStatusV1,
    NativeRlcDiscretizationV1, NativeRlcEnergyV1, NativeRlcEquationCorrectionReceiptV1,
    NativeRlcEquationCorrectionStatusV1, NativeRlcEquationProbeKindV1,
    NativeRlcEquationProbeLayoutV1, NativeRlcEquationProbeReceiptV1,
    NativeRlcEquationRefinementAlgorithmV1, NativeRlcErrorV1, NativeRlcHistoryV1,
    NativeRlcIndicatorArithmeticOperationV1, NativeRlcIndicatorErrorV1,
    NativeRlcIndicatorInputCodeV1, NativeRlcIndicatorOperandV1, NativeRlcIndicatorPhaseV1,
    NativeRlcIndicatorStageV1, NativeRlcIndicatorTrialFailureV1, NativeRlcInputCodeV1,
    NativeRlcIntervalEnergyV1, NativeRlcMethodV1, NativeRlcOperandV1, NativeRlcPhaseV1,
    NativeRlcPhysicalReceiptV1, NativeRlcPhysicsCodeV1, NativeRlcPlanDescriptorV1,
    NativeRlcPlanReceiptV1, NativeRlcPriorAlgorithmV1, NativeRlcPriorReceiptV1,
    NativeRlcProjectionAlgorithmV1, NativeRlcProjectionReceiptV1, NativeRlcRankCodeV1,
    NativeRlcRankNormalizeReceiptV1, NativeRlcRhsReceiptV1, NativeRlcRoleCapsV1, NativeRlcRoleV1,
    NativeRlcRowProjectionAlgorithmV1, NativeRlcRowProjectionReceiptV1,
    NativeRlcRowProjectionStatusV1, NativeRlcRowSelectionReceiptV1, NativeRlcSolvePreparationV1,
    NativeRlcSolveReceiptV1, NativeRlcSourceReceiptV1, NativeRlcSourceV1, NativeRlcStageV1,
    NativeRlcStateDescriptorV1, NativeRlcStatePhaseV1, NativeRlcStateV1, NativeRlcStepPlanV1,
    NativeRlcStorageIndicatorDecisionV1, NativeRlcStorageIndicatorEvidenceV1,
    NativeRlcStorageIndicatorInputsV1, NativeRlcStorageIndicatorPartialV1,
    NativeRlcStorageIndicatorReceiptV1, NativeRlcStorageToleranceDescriptorV1,
    NativeRlcStorageToleranceV1, NativeRlcVariableBdf2EnergyV1,
    create_native_rlc_adaptive_context_v1, quote_native_rlc_adaptive_context_v1,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{MnaCorrectionAuditObservationV1, TEST_MNA_CORRECTION_AUDIT_PROBE};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{MnaDrivePwlBracketObservationV1, TEST_MNA_DRIVE_PWL_BRACKET_PROBE};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{MnaDriveSampleObservationV1, TEST_MNA_DRIVE_SAMPLE_PROBE};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    MnaDrivenEndpointObservationV1, NativeMnaDrivenEndpointPhaseV1, TEST_MNA_DRIVEN_ENDPOINT_PROBE,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    MnaInitialAcceptanceTerminalObservationV1, TEST_MNA_INITIAL_ACCEPTANCE_TERMINAL_PROBE,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{MnaPhysicalBindObservationV1, TEST_MNA_PHYSICAL_BIND_PROBE};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1,
    NATIVE_MNA_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_ROLES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_EVENT_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_ROLES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_ENDPOINT_LOCALIZER_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_ROLES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_LOCALIZER_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_ROLES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_ROLES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARD_TRANSITION_ROSTER_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_ROLES_V1,
    NATIVE_MNA_ADAPTIVE_BE_GUARDED_CONTROLLER_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_ADAPTIVE_BE_METADATA_ROLES_V1, NATIVE_MNA_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1,
    NativeMnaAdaptiveBeCauseV1, NativeMnaAdaptiveBeCodeV1,
    NativeMnaAdaptiveBeControllerAdvanceReceiptV1, NativeMnaAdaptiveBeControllerCauseV1,
    NativeMnaAdaptiveBeControllerCodeV1, NativeMnaAdaptiveBeControllerCountersV1,
    NativeMnaAdaptiveBeControllerErrorV1, NativeMnaAdaptiveBeControllerGridCheckV1,
    NativeMnaAdaptiveBeControllerOutcomeV1, NativeMnaAdaptiveBeControllerPermitV1,
    NativeMnaAdaptiveBeControllerPolicyV1, NativeMnaAdaptiveBeControllerStageV1,
    NativeMnaAdaptiveBeControllerStatusV1, NativeMnaAdaptiveBeControllerV1,
    NativeMnaAdaptiveBeGridV1, NativeMnaAdaptiveBeGuardCrossingV1,
    NativeMnaAdaptiveBeGuardDirectionV1, NativeMnaAdaptiveBeGuardEndpointEventErrorV1,
    NativeMnaAdaptiveBeGuardEndpointEventPermitV1, NativeMnaAdaptiveBeGuardEndpointEventReceiptV1,
    NativeMnaAdaptiveBeGuardEndpointLocalizerAdvanceReceiptV1,
    NativeMnaAdaptiveBeGuardEndpointLocalizerErrorV1,
    NativeMnaAdaptiveBeGuardEndpointLocalizerPermitV1,
    NativeMnaAdaptiveBeGuardEndpointLocalizerStatusV1, NativeMnaAdaptiveBeGuardEndpointLocalizerV1,
    NativeMnaAdaptiveBeGuardEndpointRetentionReceiptV1,
    NativeMnaAdaptiveBeGuardLocalizerAdvanceReceiptV1,
    NativeMnaAdaptiveBeGuardLocalizerBeginReceiptV1, NativeMnaAdaptiveBeGuardLocalizerBracketV1,
    NativeMnaAdaptiveBeGuardLocalizerDecisionV1, NativeMnaAdaptiveBeGuardLocalizerErrorV1,
    NativeMnaAdaptiveBeGuardLocalizerPermitV1, NativeMnaAdaptiveBeGuardLocalizerPlanV1,
    NativeMnaAdaptiveBeGuardLocalizerPolicyV1, NativeMnaAdaptiveBeGuardLocalizerProgressV1,
    NativeMnaAdaptiveBeGuardLocalizerStatusV1, NativeMnaAdaptiveBeGuardLocalizerV1,
    NativeMnaAdaptiveBeGuardPendingEndpointV1, NativeMnaAdaptiveBeGuardReceiptV1,
    NativeMnaAdaptiveBeGuardSampleV1, NativeMnaAdaptiveBeGuardTransitionFailureV1,
    NativeMnaAdaptiveBeGuardTransitionPendingRestartV1, NativeMnaAdaptiveBeGuardTransitionPermitV1,
    NativeMnaAdaptiveBeGuardTransitionPlanV1, NativeMnaAdaptiveBeGuardTransitionReceiptV1,
    NativeMnaAdaptiveBeGuardTransitionRosterBeginErrorV1,
    NativeMnaAdaptiveBeGuardTransitionRosterBindCauseV1,
    NativeMnaAdaptiveBeGuardTransitionRosterBindErrorV1,
    NativeMnaAdaptiveBeGuardTransitionRosterBindReceiptV1,
    NativeMnaAdaptiveBeGuardTransitionRosterCodeV1,
    NativeMnaAdaptiveBeGuardTransitionRosterCursorV1,
    NativeMnaAdaptiveBeGuardTransitionRosterDescriptorV1,
    NativeMnaAdaptiveBeGuardTransitionRosterOwnedPhaseV1,
    NativeMnaAdaptiveBeGuardTransitionRosterPermitV1,
    NativeMnaAdaptiveBeGuardTransitionRosterRowV1, NativeMnaAdaptiveBeGuardTransitionRosterStageV1,
    NativeMnaAdaptiveBeGuardTransitionRosterStatusV1,
    NativeMnaAdaptiveBeGuardTransitionRosterStepCauseV1,
    NativeMnaAdaptiveBeGuardTransitionRosterStepErrorV1,
    NativeMnaAdaptiveBeGuardTransitionRosterStepOutcomeV1,
    NativeMnaAdaptiveBeGuardTransitionRosterStepReceiptV1,
    NativeMnaAdaptiveBeGuardTransitionRosterV1, NativeMnaAdaptiveBeGuardV1,
    NativeMnaAdaptiveBeGuardedAdvanceReceiptV1, NativeMnaAdaptiveBeGuardedBeginReceiptV1,
    NativeMnaAdaptiveBeGuardedControllerErrorV1, NativeMnaAdaptiveBeGuardedControllerPermitV1,
    NativeMnaAdaptiveBeGuardedControllerV1, NativeMnaAdaptiveBeOutcomeV1,
    NativeMnaAdaptiveBePermitV1, NativeMnaAdaptiveBeSampleKindV1, NativeMnaAdaptiveBeStageV1,
    NativeMnaAdaptiveBeStepSummaryV1, NativeMnaAdaptiveBeToleranceV1,
    NativeMnaAdaptiveBeTrialErrorV1, NativeMnaAdaptiveBeTrialReceiptV1, NativeMnaAdaptiveBeUnitV1,
    NativeMnaAdaptiveBeWitnessV1, create_native_mna_adaptive_be_context_v1,
    create_native_mna_adaptive_be_controller_context_v1,
    create_native_mna_adaptive_be_guard_endpoint_event_context_v1,
    create_native_mna_adaptive_be_guard_endpoint_localizer_context_v1,
    create_native_mna_adaptive_be_guard_localizer_context_v1,
    create_native_mna_adaptive_be_guard_transition_context_v1,
    create_native_mna_adaptive_be_guard_transition_roster_context_v1,
    create_native_mna_adaptive_be_guarded_controller_context_v1,
    quote_native_mna_adaptive_be_context_v1, quote_native_mna_adaptive_be_controller_context_v1,
    quote_native_mna_adaptive_be_guard_endpoint_event_context_v1,
    quote_native_mna_adaptive_be_guard_endpoint_localizer_context_v1,
    quote_native_mna_adaptive_be_guard_localizer_context_v1,
    quote_native_mna_adaptive_be_guard_transition_context_v1,
    quote_native_mna_adaptive_be_guard_transition_roster_context_v1,
    quote_native_mna_adaptive_be_guarded_controller_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVE_METADATA_ROLES_V1, NATIVE_MNA_DRIVE_NEXT_KNOT_METADATA_ROLES_V1,
    NativeMnaDriveBindReceiptV1, NativeMnaDriveCauseV1, NativeMnaDriveCodeV1,
    NativeMnaDriveCompletedV1, NativeMnaDriveErrorV1, NativeMnaDriveKnotV1,
    NativeMnaDriveNextKnotReceiptV1, NativeMnaDriveNextKnotRelationV1, NativeMnaDriveOperandV1,
    NativeMnaDriveProgramDescriptorV1, NativeMnaDriveProgramV1, NativeMnaDriveSampleDescriptorV1,
    NativeMnaDriveSampleReceiptV1, NativeMnaDriveSampleV1, NativeMnaDriveStageV1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVE_PWL_METADATA_ROLES_V1, NATIVE_MNA_DRIVE_PWL_METADATA_SHELL_BYTES_V1,
    NativeMnaDriveInterpolatedDescriptorV1, NativeMnaDriveInterpolatedSampleV1,
    NativeMnaDriveInterpolationErrorV1, NativeMnaDriveInterpolationReceiptV1,
    NativeMnaDrivePwlCauseV1, NativeMnaDrivePwlDescriptorV1, NativeMnaDrivePwlErrorV1,
    NativeMnaDrivePwlPermitV1, NativeMnaDrivePwlReceiptV1, NativeMnaDrivePwlSampleV1,
    NativeMnaDrivePwlStageV1, create_native_mna_drive_pwl_context_v1,
    quote_native_mna_drive_pwl_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_BDF2_METADATA_ROLES_V1, NATIVE_MNA_DRIVEN_BE_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_EVENT_METADATA_ROLES_V1, NATIVE_MNA_DRIVEN_EVENT_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_DRIVEN_METADATA_ROLES_V1, NATIVE_MNA_DRIVEN_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_SCHEDULED_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_TRAJECTORY_METADATA_SHELL_BYTES_V1, NativeMnaDrivenAcceptanceErrorV1,
    NativeMnaDrivenAcceptanceReceiptV1, NativeMnaDrivenAcceptanceStageV1,
    NativeMnaDrivenAcceptedStateDescriptorV1, NativeMnaDrivenAcceptedStateV1,
    NativeMnaDrivenBdf2AcceptanceReceiptV1, NativeMnaDrivenCursorPhaseV1,
    NativeMnaDrivenEventAcceptanceErrorV1, NativeMnaDrivenEventAcceptanceReceiptV1,
    NativeMnaDrivenEventPermitV1, NativeMnaDrivenPermitV1, NativeMnaDrivenRetiredStateV1,
    NativeMnaDrivenScheduleBindReceiptV1, NativeMnaDrivenScheduleCauseV1,
    NativeMnaDrivenScheduleCodeV1, NativeMnaDrivenScheduleDescriptorV1,
    NativeMnaDrivenScheduleErrorV1, NativeMnaDrivenScheduleOperandV1,
    NativeMnaDrivenScheduleSelectionReceiptV1, NativeMnaDrivenScheduleStageV1,
    NativeMnaDrivenScheduleV1, NativeMnaDrivenScheduledInitialReceiptV1,
    NativeMnaDrivenScheduledPermitV1, NativeMnaDrivenScheduledPullV1,
    NativeMnaDrivenScheduledTrajectoryErrorV1, NativeMnaDrivenScheduledTrajectoryV1,
    NativeMnaDrivenTrajectoryAdvanceV1, NativeMnaDrivenTrajectoryErrorV1,
    NativeMnaDrivenTrajectoryMethodV1, NativeMnaDrivenTrajectoryPermitV1,
    NativeMnaDrivenTrajectoryStepReceiptV1, NativeMnaDrivenTrajectoryV1,
    create_native_mna_driven_context_v1, create_native_mna_driven_event_context_v1,
    create_native_mna_driven_scheduled_context_v1, create_native_mna_driven_trajectory_context_v1,
    quote_native_mna_driven_context_v1, quote_native_mna_driven_event_context_v1,
    quote_native_mna_driven_scheduled_context_v1, quote_native_mna_driven_trajectory_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenGeneralTimedEventErrorV1, NativeMnaDrivenGeneralTimedEventInitialReceiptV1,
    NativeMnaDrivenGeneralTimedEventPermitV1, NativeMnaDrivenGeneralTimedEventPullV1,
    NativeMnaDrivenGeneralTimedEventTrajectoryV1,
    create_native_mna_driven_general_timed_event_context_v1,
    quote_native_mna_driven_general_timed_event_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_GENERAL_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenGeneralTimedEventRosterCursorV1, NativeMnaDrivenGeneralTimedEventRosterErrorV1,
    NativeMnaDrivenGeneralTimedEventRosterPermitV1, NativeMnaDrivenGeneralTimedEventRosterPullV1,
    NativeMnaDrivenGeneralTimedEventRosterV1,
    create_native_mna_driven_general_timed_event_roster_context_v1,
    quote_native_mna_driven_general_timed_event_roster_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenOpenTimedEventErrorV1, NativeMnaDrivenOpenTimedEventInitialReceiptV1,
    NativeMnaDrivenOpenTimedEventPermitV1, NativeMnaDrivenOpenTimedEventPullV1,
    NativeMnaDrivenOpenTimedEventTrajectoryV1,
    create_native_mna_driven_open_timed_event_context_v1,
    quote_native_mna_driven_open_timed_event_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_OPEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenOpenTimedEventRosterCursorV1, NativeMnaDrivenOpenTimedEventRosterErrorV1,
    NativeMnaDrivenOpenTimedEventRosterPermitV1, NativeMnaDrivenOpenTimedEventRosterPullV1,
    NativeMnaDrivenOpenTimedEventRosterV1,
    create_native_mna_driven_open_timed_event_roster_context_v1,
    quote_native_mna_driven_open_timed_event_roster_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_SCHEDULED_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_TRAJECTORY_PHYSICAL_REFINEMENT_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenScheduledPhysicalRefinementErrorV1,
    NativeMnaDrivenScheduledPhysicalRefinementPullV1,
    NativeMnaDrivenTrajectoryPhysicalRefinementAdvanceV1,
    NativeMnaDrivenTrajectoryPhysicalRefinementErrorV1,
    NativeMnaDrivenTrajectoryPhysicalRefinementStepReceiptV1,
    NativeMnaPhysicalRefinementAuditPrefixV1, NativeMnaPhysicalRefinementCauseV1,
    NativeMnaPhysicalRefinementErrorV1, NativeMnaPhysicalRefinementEvidenceV1,
    NativeMnaPhysicalRefinementPermitV1, NativeMnaPhysicalRefinementReceiptV1,
    NativeMnaPhysicalRefinementRefusalV1, NativeMnaStorageLawViolationV1,
    create_native_mna_driven_physical_refinement_context_v1,
    create_native_mna_driven_scheduled_physical_refinement_context_v1,
    create_native_mna_driven_trajectory_physical_refinement_context_v1,
    quote_native_mna_driven_physical_refinement_context_v1,
    quote_native_mna_driven_scheduled_physical_refinement_context_v1,
    quote_native_mna_driven_trajectory_physical_refinement_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_TIMED_EVENT_METADATA_SHELL_BYTES_V1, NativeMnaDrivenTimedEventErrorV1,
    NativeMnaDrivenTimedEventInputCodeV1, NativeMnaDrivenTimedEventPermitV1,
    NativeMnaDrivenTimedEventPullV1, NativeMnaDrivenTimedEventTrajectoryV1,
    create_native_mna_driven_timed_event_context_v1,
    quote_native_mna_driven_timed_event_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_TIMED_EVENT_ROSTER_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenTimedEventRosterBindErrorV1, NativeMnaDrivenTimedEventRosterBindReceiptV1,
    NativeMnaDrivenTimedEventRosterCauseV1, NativeMnaDrivenTimedEventRosterCodeV1,
    NativeMnaDrivenTimedEventRosterCursorV1, NativeMnaDrivenTimedEventRosterDescriptorV1,
    NativeMnaDrivenTimedEventRosterErrorV1, NativeMnaDrivenTimedEventRosterPermitV1,
    NativeMnaDrivenTimedEventRosterPullV1, NativeMnaDrivenTimedEventRosterRowV1,
    NativeMnaDrivenTimedEventRosterSelectionV1, NativeMnaDrivenTimedEventRosterStageV1,
    NativeMnaDrivenTimedEventRosterV1, create_native_mna_driven_timed_event_roster_context_v1,
    quote_native_mna_driven_timed_event_roster_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_ROLES_V1,
    NATIVE_MNA_GENERAL_ADAPTIVE_BE_CONTROLLER_METADATA_SHELL_BYTES_V1,
    NativeMnaGeneralAdaptiveBeControllerAdvanceReceiptV1,
    NativeMnaGeneralAdaptiveBeControllerCauseV1, NativeMnaGeneralAdaptiveBeControllerErrorV1,
    NativeMnaGeneralAdaptiveBeControllerPermitV1, NativeMnaGeneralAdaptiveBeControllerPolicyV1,
    NativeMnaGeneralAdaptiveBeControllerV1,
    create_native_mna_general_adaptive_be_controller_context_v1,
    quote_native_mna_general_adaptive_be_controller_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_ROLES_V1,
    NATIVE_MNA_GENERAL_ADAPTIVE_BE_METADATA_SHELL_BYTES_V1, NativeMnaGeneralAdaptiveBeCauseV1,
    NativeMnaGeneralAdaptiveBePermitV1, NativeMnaGeneralAdaptiveBeStepProofV1,
    NativeMnaGeneralAdaptiveBeTrialErrorV1, NativeMnaGeneralAdaptiveBeTrialReceiptV1,
    create_native_mna_general_adaptive_be_context_v1,
    quote_native_mna_general_adaptive_be_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_PHYSICAL_METADATA_ROLES_V1, NativeMnaDiodeContributionV1,
    NativeMnaDiodePhysicalLawCodeV1, NativeMnaPhysicalAuditCauseV1, NativeMnaPhysicalAuditErrorV1,
    NativeMnaPhysicalAuditReceiptV1, NativeMnaPhysicalAuditRoleV1, NativeMnaPhysicalAuditStageV1,
    NativeMnaPhysicalReceiptV1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_TRANSIENT_METADATA_ROLES_V1, NATIVE_MNA_TRANSIENT_METADATA_SHELL_BYTES_V1,
    NativeMnaAcceptedStateDescriptorV1, NativeMnaAcceptedStateV1, NativeMnaBdf2AcceptanceReceiptV1,
    NativeMnaInitialAcceptanceCauseV1, NativeMnaInitialAcceptanceCodeV1,
    NativeMnaInitialAcceptanceCompletedV1, NativeMnaInitialAcceptanceDispositionV1,
    NativeMnaInitialAcceptanceErrorV1, NativeMnaInitialAcceptanceOperandV1,
    NativeMnaInitialAcceptanceReceiptV1, NativeMnaInitialAcceptanceStageV1,
    NativeMnaTransientAcceptanceErrorV1, NativeMnaTransientAcceptanceReceiptV1,
    NativeMnaTransientPermitV1, create_native_mna_transient_context_v1,
    quote_native_mna_transient_context_v1,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    RlcHistoryObservationV1, RlcRhsObservationV1, TEST_RLC_HISTORY_PROBE, TEST_RLC_RHS_PROBE,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    GmresProjectionObservationPhaseV1, GmresProjectionObservationV1, TEST_GMRES_PROJECTION_PROBE,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    GmresPriorObservationPhaseV1, GmresPriorObservationV1, TEST_GMRES_PRIOR_PROBE,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    CscDefectPlanObservationV1, CscDefectRowObservationPhaseV1, CscDefectRowObservationV1,
    TEST_CSC_DEFECT_PLAN_PROBE, TEST_CSC_DEFECT_ROW_PROBE,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_CSC_DEFECT_METADATA_ROLES_V1, NATIVE_CSC_DEFECT_ROW_STRIDE_V1, NativeCscDefectCauseV1,
    NativeCscDefectErrorV1, NativeCscDefectInputCodeV1, NativeCscDefectNumericCodeV1,
    NativeCscDefectOperandV1, NativeCscDefectReceiptV1, NativeCscDefectRoleV1,
    NativeCscDefectSiteV1, NativeCscDefectStageV1,
};

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_CSC_LU_FACTOR_METADATA_ROLES_V1, NATIVE_CSC_LU_REPIN_ROLE_V1,
    NATIVE_CSC_LU_SOLVE_METADATA_ROLES_V1, NativeCscLuAuditEvidenceV1, NativeCscLuAuditV1,
    NativeCscLuBackendV1, NativeCscLuCauseV1, NativeCscLuDescriptorV1, NativeCscLuErrorV1,
    NativeCscLuFactorProgressV1, NativeCscLuFactorReceiptV1, NativeCscLuFactorV1,
    NativeCscLuFailureCodeV1, NativeCscLuPolicyV1, NativeCscLuProfileV1, NativeCscLuProgressV1,
    NativeCscLuRankEvidenceV1, NativeCscLuRatioV1, NativeCscLuRoleV1, NativeCscLuScalingV1,
    NativeCscLuSiteV1, NativeCscLuSolvePolicyV1, NativeCscLuSolveProgressV1,
    NativeCscLuSolveReceiptV1, NativeCscLuStageV1, TrackedNativeCscLuFactorV1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_CSC_RANK_METADATA_ROLES_V1, NativeCscRankCauseV1, NativeCscRankErrorV1,
    NativeCscRankInputCodeV1, NativeCscRankOperandV1, NativeCscRankOutcomeV1, NativeCscRankProofV1,
    NativeCscRankReceiptV1, NativeCscRankRoleV1, NativeCscRankSingularCodeV1, NativeCscRankSiteV1,
    NativeCscRankStageV1, NativeCscRankUnprovenCodeV1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use group_native::{native_csc_lu_factor_lengths_v1, native_csc_lu_solve_lengths_v1};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b1a_csc_rank_paid_boundary_r;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_VOLTAGE_GAUGE_METADATA_ROLES_V1, NativeMnaVoltageGaugeCauseV1,
    NativeMnaVoltageGaugeErrorV1, NativeMnaVoltageGaugeOutcomeV1, NativeMnaVoltageGaugeReceiptV1,
    NativeMnaVoltageGaugeRoleV1, NativeMnaVoltageGaugeSiteV1, NativeMnaVoltageGaugeStageV1,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b1b1_voltage_gauge_paid_boundary_r;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_GENERAL_EVENT_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenGeneralEventAcceptanceCauseV1, NativeMnaDrivenGeneralEventAcceptanceErrorV1,
    NativeMnaDrivenGeneralEventAcceptanceReceiptV1,
    create_native_mna_driven_general_event_context_v1,
    quote_native_mna_driven_general_event_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_GENERAL_METADATA_ROLES_V1, NATIVE_MNA_DRIVEN_GENERAL_METADATA_SHELL_BYTES_V1,
    NativeMnaDrivenGeneralAcceptanceCauseV1, NativeMnaDrivenGeneralAcceptanceErrorV1,
    NativeMnaDrivenGeneralAcceptanceReceiptV1, NativeMnaDrivenGeneralPermitV1,
    create_native_mna_driven_general_context_v1, quote_native_mna_driven_general_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_GENERAL_METADATA_ROLES_V1, NATIVE_MNA_GENERAL_METADATA_SHELL_BYTES_V1,
    NativeMnaGeneralAcceptanceCauseV1, NativeMnaGeneralAcceptanceErrorV1,
    NativeMnaGeneralAcceptanceReceiptV1, NativeMnaGeneralDiagnosticCauseV1,
    NativeMnaGeneralDirectionCauseV1, NativeMnaGeneralDirectionFailureV1,
    NativeMnaGeneralDirectionProgressV1, NativeMnaGeneralDirectionReceiptV1,
    NativeMnaGeneralLinearPolicyV1, NativeMnaGeneralPermitV1, NativeMnaGeneralPolicyCodeV1,
    NativeMnaGeneralPolicyErrorV1, create_native_mna_general_context_v1,
    quote_native_mna_general_context_v1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_OPEN_METADATA_ROLES_V1, NATIVE_MNA_OPEN_METADATA_SHELL_BYTES_V1,
    NativeMnaOpenAcceptanceCauseV1, NativeMnaOpenAcceptanceErrorV1,
    NativeMnaOpenAcceptanceReceiptV1, NativeMnaOpenCanonicalReceiptV1,
    NativeMnaOpenDiagnosticCauseV1, NativeMnaOpenDiagnosticProgressV1, NativeMnaOpenPermitV1,
    create_native_mna_open_context_v1, quote_native_mna_open_context_v1,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b1b2_open_acceptance_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2a_zero_g_drive_paid_boundary_r;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_MNA_DRIVEN_OPEN_EVENT_METADATA_ROLES_V1, NATIVE_MNA_DRIVEN_OPEN_METADATA_ROLES_V1,
    NATIVE_MNA_DRIVEN_OPEN_METADATA_SHELL_BYTES_V1, NativeMnaDrivenOpenAcceptanceCauseV1,
    NativeMnaDrivenOpenAcceptanceErrorV1, NativeMnaDrivenOpenAcceptanceReceiptV1,
    NativeMnaDrivenOpenEventAcceptanceCauseV1, NativeMnaDrivenOpenEventAcceptanceErrorV1,
    NativeMnaDrivenOpenEventAcceptanceReceiptV1, NativeMnaDrivenOpenPermitV1,
    create_native_mna_driven_open_context_v1, quote_native_mna_driven_open_context_v1,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2b_driven_open_acceptance_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2c_driven_open_event_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2d_open_timed_event_gate_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2d_open_timed_event_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2e_open_timed_roster_gate_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2e_open_timed_roster_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2f1_open_timed_plan_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5b2f2_open_timed_plan_output_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a1_csc_lu_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a2_mna_general_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a3_mna_driven_general_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a4_mna_driven_general_event_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a5_mna_driven_general_timed_event_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a6_mna_driven_general_timed_roster_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a7a_general_timed_plan_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6a7b_general_timed_plan_output_paid_boundary_r;

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    GmresDefectMeritBoundsV1, GmresDefectRatioWitnessV1, GmresExactDefectErrorV1,
    GmresExactDefectFailureCauseV1, GmresExactDefectLocalCauseV1, GmresExactDefectPartialV1,
    GmresExactDefectReceiptV1, GmresExactDefectRefusalV1, GmresExactDefectStageV1,
    GmresExactDefectStatusV1, GmresProjectedProofPartialV1,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[allow(unused_imports)]
pub(crate) use group_native::{
    GmresDefectObservationPhaseV1, GmresDefectPhaseObservationV1, GmresDefectPlanObservationV1,
    GmresDefectProbePhaseV1, GmresDefectRowObservationV1, TEST_GMRES_DEFECT_PHASE_PROBE,
    TEST_GMRES_DEFECT_PLAN_PROBE, TEST_GMRES_DEFECT_ROW_PROBE,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n2d7_vcvs_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n2d8_current_controlled_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n2d9_diode_physical_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n2d10_diode_wire_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n3a_adaptive_be_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n3b_adaptive_controller_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n3b_adaptive_controller_retained_pair_supplement_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n3c_knot_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n3d_adaptive_output_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n3e_adaptive_file_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4a_guard_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4b_localizer_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4c1_event_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4c2a_endpoint_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4c2b_endpoint_event_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4c2c_post_event_restart_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4d1_transition_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4d2_roster_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4d3a_text_event_plan_paid_boundary_r;
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n4d3b_event_plan_output_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5a1_conductance_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5a2_g_drive_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5a3a_timed_event_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5a3b1_timed_roster_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5a3b2a_timed_plan_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n5a3b2b_timed_plan_output_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6b1_general_adaptive_be_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6b2_general_controller_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n6b3_general_adaptive_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n7a1_primary_csc_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
mod n7a2_primary_lu_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
pub(crate) fn native_dense_lu_poll_test(
    phase: crate::matrix::factor_v1::LuPhaseV1,
    coords: crate::matrix::factor_v1::Coords,
    counts: crate::matrix::factor_v1::LuCountsPrefixV1,
) {
    use crate::matrix::factor_v1::{LuCountsPrefixV1, LuStageV1};
    checkpoint(TestPoint::NativeDenseLuPoll {
        stage: match counts {
            LuCountsPrefixV1::Factor(_) => LuStageV1::Factor,
            LuCountsPrefixV1::Solve(_) => LuStageV1::Solve,
        },
        phase,
        coords,
        counts,
    });
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_DENSE_LU_FACTOR_METADATA_ROLES_V1, NATIVE_DENSE_LU_REPIN_ROLE_V1,
    NATIVE_DENSE_LU_SOLVE_METADATA_ROLES_V1, NativeDenseLuCauseV1, NativeDenseLuDescriptorV1,
    NativeDenseLuErrorV1, NativeDenseLuFactorReceiptV1, NativeDenseLuFactorV1, NativeDenseLuRoleV1,
    NativeDenseLuSolveReceiptV1, NativeDenseLuSourceCodeV1, TrackedNativeDenseLuFactorV1,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
pub(crate) fn native_dense_chol_poll_test(
    stage: crate::matrix::chol_v1::CholStageV1,
    phase: crate::matrix::chol_v1::CholPhaseV1,
    coords: crate::matrix::chol_v1::Coords,
    counts: crate::matrix::chol_v1::CholWideCountsV1,
) {
    checkpoint(TestPoint::NativeDenseCholPoll {
        stage,
        phase,
        coords,
        counts,
    });
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use crate::matrix::chol_v1::{CholWideCountsV1, CholWideErrorV1};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_DENSE_CHOL_FACTOR_METADATA_ROLES_V1, NATIVE_DENSE_CHOL_REPIN_ROLE_V1,
    NATIVE_DENSE_CHOL_SOLVE_METADATA_ROLES_V1, NativeDenseCholCauseV1, NativeDenseCholDescriptorV1,
    NativeDenseCholErrorV1, NativeDenseCholFactorReceiptV1, NativeDenseCholFactorV1,
    NativeDenseCholRoleV1, NativeDenseCholSolveReceiptV1, NativeDenseCholSourceCodeV1,
    TrackedNativeDenseCholFactorV1,
};
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
pub(crate) fn native_dense_qr_poll_test(
    stage: crate::matrix::qr_v1::QrStageV1,
    phase: crate::matrix::qr_v1::QrPhaseV1,
    coords: crate::matrix::qr_v1::Coords,
    counts: crate::matrix::qr_v1::QrWideCountsV1,
) {
    checkpoint(TestPoint::NativeDenseQrPoll {
        stage,
        phase,
        coords,
        counts,
    });
}
#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
pub(crate) fn native_dense_qr_rank_tail_test(
    offset: u64,
    elements: u64,
    rank: u64,
    counts: crate::matrix::qr_v1::QrWideCountsV1,
    padded_words: u64,
) {
    checkpoint(TestPoint::NativeDenseQrRankTailChunk {
        offset,
        elements,
        rank,
        counts,
        padded_words,
    })
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use crate::matrix::qr_v1::{
    QrRankDecisionV2, QrRankProgressV2, QrRankReasonV2, QrWideCountsV1, QrWideErrorV1,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_DENSE_QR_FACTOR_METADATA_ROLES_V1, NATIVE_DENSE_QR_RANKED_FACTOR_METADATA_ROLES_V2,
    NATIVE_DENSE_QR_RANKED_REPIN_ROLE_V2, NATIVE_DENSE_QR_RANKED_SOLVE_METADATA_ROLES_V2,
    NATIVE_DENSE_QR_REPIN_ROLE_V1, NATIVE_DENSE_QR_SOLVE_METADATA_ROLES_V1, NativeDenseQrCauseV1,
    NativeDenseQrDescriptorV1, NativeDenseQrErrorV1, NativeDenseQrFactorReceiptV1,
    NativeDenseQrFactorV1, NativeDenseQrRankedDescriptorV2, NativeDenseQrRankedErrorV2,
    NativeDenseQrRankedFactorReceiptV2, NativeDenseQrRankedFactorV2,
    NativeDenseQrRankedSolveReceiptV2, NativeDenseQrRoleV1, NativeDenseQrSolveReceiptV1,
    NativeDenseQrSourceCodeV1, TrackedNativeDenseQrFactorV1, TrackedNativeDenseQrRankedFactorV2,
};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NativeDenseQrResultDescriptorV1, NativeDenseQrResultV1, TrackedNativeDenseQrResultV1,
};

#[cfg(feature = "runtime-scalable-value-experimental")]
pub use crate::matrix::qr_v1::{CodSolveCountsV1, CodViewCountsV1};
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use group_native::{
    NATIVE_DENSE_QR_COD_CAPPED_FACTOR_METADATA_ROLES_V1,
    NATIVE_DENSE_QR_COD_FACTOR_METADATA_ROLES_V1, NATIVE_DENSE_QR_COD_REPIN_METADATA_ROLE_V1,
    NATIVE_DENSE_QR_COD_SOLVE_METADATA_ROLES_V1, NativeDenseQrCodDescriptorV1,
    NativeDenseQrCodErrorV1, NativeDenseQrCodFactorReceiptV1, NativeDenseQrCodFactorV1,
    NativeDenseQrCodSolveReceiptV1, NativeDenseQrCodStageV1, TrackedNativeDenseQrCodFactorV1,
};

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "ledger_v1/n7b1_dense_lu_paid_boundary_r.rs"]
mod n7b1_dense_lu_paid_boundary_r;

#[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
#[path = "ledger_v1/n7c1_dense_chol_paid_boundary_r.rs"]
mod n7c1_dense_chol_paid_boundary_r;

#[cfg(test)]
#[path = "ledger_v1/n7d1_dense_qr_resource_r.rs"]
mod n7d1_dense_qr_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7d2_dense_qr_ranked_resource_r.rs"]
mod n7d2_dense_qr_ranked_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7d3a_cod_resource_r.rs"]
mod n7d3a_cod_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7d3a_cod_auth_adoption_r.rs"]
mod n7d3a_cod_auth_adoption_r;

#[cfg(test)]
#[path = "ledger_v1/n7d3b_cod_cap_zero_r.rs"]
mod n7d3b_cod_cap_zero_r;

#[cfg(test)]
#[path = "ledger_v1/n7d3b_cod_cap_context_r.rs"]
mod n7d3b_cod_cap_context_r;

#[cfg(test)]
#[path = "ledger_v1/n7d4a_rect_resource_r.rs"]
mod n7d4a_rect_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7d4a_rect_shape_direct_r.rs"]
mod n7d4a_rect_shape_direct_r;

#[cfg(test)]
#[path = "ledger_v1/n7d4b_rect_cod_context_r.rs"]
mod n7d4b_rect_cod_context_r;

#[cfg(test)]
#[path = "ledger_v1/n7e1_complex_group_resource_r.rs"]
mod n7e1_complex_group_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7e1_complex_empty_resource_r.rs"]
mod n7e1_complex_empty_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7e1_complex_atomic_resource_r.rs"]
mod n7e1_complex_atomic_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7e1_complex_primary_ingress_cleanup_r.rs"]
mod n7e1_complex_primary_ingress_cleanup_r;

#[cfg(test)]
#[path = "ledger_v1/n7e2_fft_direct_resource_r.rs"]
mod n7e2_fft_direct_resource_r;

#[cfg(test)]
#[path = "ledger_v1/n7e2_fft_paid_prefix_r.rs"]
mod n7e2_fft_paid_prefix_r;

#[cfg(test)]
#[path = "ledger_v1/n7e2_fft_small_and_atomic_r.rs"]
mod n7e2_fft_small_and_atomic_r;

#[cfg(test)]
#[path = "ledger_v1/n7e2_fft_primary_cleanup_r.rs"]
mod n7e2_fft_primary_cleanup_r;
