//! Immutable structural CSC symbolic LLT plan: no numeric factor or SPD proof.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)] // explicit indexes keep reads after the per-word debit
use super::*;
use crate::content_digest::StreamSha;
use crate::matrix::{
    factor_native::{ReserveError, exact_reserve},
    factor_v1::{MAX_PAYLOAD, MAX_RESIDENT, MAX_WORK},
};
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_FILL: u64 = 300_000;
const META: u64 = 4096;
pub const ALGORITHM: &str = "sparse-llt-symbolic-csc-v1";
pub const PATTERN_KIND: &str = "symmetric-full-canonical-nonzero-f64-v1";
#[derive(Clone, Copy, Debug)]
pub enum SparseOrderV1<'a> {
    Natural,
    Provided(&'a Vec<u32>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SparseOrderKindV1 {
    Natural,
    Provided,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseSymbolicLimitsV1 {
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub max_fill: u64,
}
impl Default for SparseSymbolicLimitsV1 {
    fn default() -> Self {
        Self {
            resident_bytes: MAX_RESIDENT,
            work: MAX_WORK,
            payload_bytes: MAX_PAYLOAD,
            max_fill: MAX_FILL,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicInitialQuoteV1 {
    pub n: u64,
    pub m: u64,
    pub source_owner_bytes: u64,
    pub permutation_owner_bytes: u64,
    pub phase1_resident_bytes: u64,
    pub fill_lower_bound: u64,
    pub mathematical_fill_upper_bound: u64,
    pub hard_limits: SparseSymbolicLimitsV1,
    pub order: SparseOrderKindV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicStageV1 {
    Quote,
    Analyze,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicPhaseV1 {
    Entry,
    Admission,
    Pointers,
    Rows,
    Raw,
    Symmetry,
    Permutation,
    Tree,
    Count,
    FillAdmission,
    Emit,
    LVerify,
    Incidence,
    HashPattern,
    HashPlan,
    BeforePublish,
    Commit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicAllocationV1 {
    P,
    Q,
    Parent,
    Ancestor,
    Mark,
    Count,
    SourcePtr,
    SourceRows,
    LPtr,
    LRows,
    IncidentPtr,
    IncidentPairs,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SymbolicCoordsV1 {
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub slot: Option<u64>,
    pub word: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum WorkGroupV1 {
    OpenMetadata,
    Poll,
    PtrPair,
    SourceRowCol,
    SourceRow,
    RawWord,
    SymCol,
    SymEntry,
    MirrorSetup,
    MirrorCompare,
    MirrorFinish,
    DiagFinish,
    Alloc,
    InitWord,
    Perm,
    PermVerify,
    TreeCol,
    TreeMap,
    TreePathCheck,
    TreePathStep,
    TreeVerify,
    Drop,
    ReachCountCol,
    ReachCountMap,
    ReachCountCheck,
    ReachCountStep,
    ReachCountUnique,
    CountSumU,
    FillAdmission,
    PrefixInitial,
    LPrefix,
    CursorDiag,
    CopyWord,
    ReachEmitCol,
    ReachEmitMap,
    ReachEmitCheck,
    ReachEmitStep,
    ReachEmitUnique,
    CursorCheck,
    LColVerify,
    LRowVerify,
    IncCountCol,
    IncCountSlot,
    IncPrefix,
    InitPair,
    IncCursorReset,
    IncEmitCol,
    IncEmitSlot,
    IncRowVerify,
    IncPairVerify,
    HashHeaderByteChunk,
    HashEncodeWord,
    HashFeed,
    HashFinish,
    FinalMetadata,
}
pub const WORK_GROUP_COUNT: usize = WorkGroupV1::FinalMetadata as usize + 1;
impl WorkGroupV1 {
    fn fixed(self) -> u64 {
        use WorkGroupV1::*;
        match self {
            OpenMetadata | FinalMetadata => 1024,
            Poll => 1,
            PtrPair | SourceRow | RawWord | SymCol | SymEntry | MirrorCompare | PermVerify
            | TreeCol | TreeVerify | ReachCountCol | CopyWord | ReachEmitCol | CursorCheck
            | LColVerify | LRowVerify | IncCountCol | InitPair | IncCursorReset | IncEmitCol
            | IncRowVerify => 4,
            SourceRowCol | MirrorFinish | DiagFinish | InitWord | TreePathCheck
            | ReachCountCheck | PrefixInitial | ReachEmitCheck | HashEncodeWord => 2,
            MirrorSetup | Perm | ReachCountUnique | CursorDiag | ReachEmitUnique | IncCountSlot => {
                6
            }
            Alloc | Drop | FillAdmission => 64,
            TreeMap | ReachCountMap | ReachEmitMap => 5,
            TreePathStep | ReachCountStep | CountSumU | LPrefix | ReachEmitStep | IncPrefix
            | IncEmitSlot | IncPairVerify => 8,
            HashHeaderByteChunk | HashFeed | HashFinish => 0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicEventKindV1 {
    Entry,
    Admitted,
    Begin,
    BeforeAlloc(SymbolicAllocationV1),
    BeforeFillAdmission,
    AfterFillAdmission,
    BeforePublish,
    Commit,
    Meter(WorkGroupV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicEventV1 {
    pub phase: SymbolicPhaseV1,
    pub kind: SymbolicEventKindV1,
    pub coords: SymbolicCoordsV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicProgressV1 {
    pub work: u64,
    pub polls: u64,
    pub fill_lower_bound: u64,
    pub counted_fill: u64,
    pub current_resident_bytes: u64,
    pub peak_resident_bytes: u64,
    pub reserve_requests: u64,
    pub successful_reserves: u64,
    pub scratch_drops: u64,
    pub requested_capacity_bytes: Option<u64>,
    pub actual_capacity_bytes: Option<u64>,
    pub pointer_pairs_checked: u64,
    pub source_rows_checked: u64,
    pub raw_words_checked: u64,
    pub mirrors_found: u64,
    pub diagonals_found: u64,
    pub permutation_words_written: u64,
    pub permutation_words_verified: u64,
    pub parent_words_verified: u64,
    pub count_unique_completed: u64,
    pub emit_unique_completed: u64,
    pub copied_source_words: u64,
    pub l_rows_verified: u64,
    pub incidence_counts_completed: u64,
    pub incidence_writes_completed: u64,
    pub incidence_pairs_verified: u64,
    pub hash_header_bytes: u64,
    pub hash_feed_bytes: u64,
    pub hash_compression_blocks: u64,
    pub work_groups: [u64; WORK_GROUP_COUNT],
}
impl Default for SymbolicProgressV1 {
    fn default() -> Self {
        Self {
            work: 0,
            polls: 0,
            fill_lower_bound: 0,
            counted_fill: 0,
            current_resident_bytes: 0,
            peak_resident_bytes: 0,
            reserve_requests: 0,
            successful_reserves: 0,
            scratch_drops: 0,
            requested_capacity_bytes: None,
            actual_capacity_bytes: None,
            pointer_pairs_checked: 0,
            source_rows_checked: 0,
            raw_words_checked: 0,
            mirrors_found: 0,
            diagonals_found: 0,
            permutation_words_written: 0,
            permutation_words_verified: 0,
            parent_words_verified: 0,
            count_unique_completed: 0,
            emit_unique_completed: 0,
            copied_source_words: 0,
            l_rows_verified: 0,
            incidence_counts_completed: 0,
            incidence_writes_completed: 0,
            incidence_pairs_verified: 0,
            hash_header_bytes: 0,
            hash_feed_bytes: 0,
            hash_compression_blocks: 0,
            work_groups: [0; WORK_GROUP_COUNT],
        }
    }
}
impl SymbolicProgressV1 {
    pub fn group_count(&self, g: WorkGroupV1) -> u64 {
        self.work_groups[g as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolicResourceV1 {
    Resident,
    Work,
    Payload,
    Fill,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicErrorV1 {
    pub code: &'static str,
    pub stage: SymbolicStageV1,
    pub phase: SymbolicPhaseV1,
    pub coords: SymbolicCoordsV1,
    pub event: Option<SymbolicEventV1>,
    pub group: Option<WorkGroupV1>,
    pub resource: Option<SymbolicResourceV1>,
    pub need: Option<u64>,
    pub cap: Option<u64>,
    pub requested_delta: Option<u64>,
    pub raw_word: Option<u64>,
    pub progress: SymbolicProgressV1,
}
impl std::fmt::Display for SymbolicErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for SymbolicErrorV1 {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicPlanDescriptorV1 {
    pub algorithm: &'static str,
    pub pattern_kind: &'static str,
    pub order: SparseOrderKindV1,
    pub n: u64,
    pub m: u64,
    pub f: u64,
    pub u: u64,
    pub retained_plan_bytes: u64,
    pub pattern_digest: [u8; 32],
    pub plan_digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicReceiptV1 {
    pub initial: SymbolicInitialQuoteV1,
    pub n: u64,
    pub m: u64,
    pub f: u64,
    pub u: u64,
    pub phase2_resident_bytes: u64,
    pub phase3_resident_bytes: u64,
    pub retained_plan_bytes: u64,
    pub resident_bytes: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub progress: SymbolicProgressV1,
}
#[allow(dead_code)] // retained original identity and incidence for next numeric lane
struct PlanInner {
    desc: SymbolicPlanDescriptorV1,
    source_ptr: Vec<u32>,
    source_rows: Vec<u32>,
    p: Vec<u32>,
    q: Vec<u32>,
    lptr: Vec<u32>,
    lrows: Vec<u32>,
    incident_ptr: Vec<u32>,
    incident_pairs: Vec<[u32; 2]>,
}
#[derive(Clone)]
pub struct SparseSymbolicPlanV1(Arc<PlanInner>);
impl std::fmt::Debug for SparseSymbolicPlanV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SparseSymbolicPlanV1")
            .field("descriptor", &self.0.desc)
            .finish()
    }
}
impl SparseSymbolicPlanV1 {
    pub fn descriptor(&self) -> SymbolicPlanDescriptorV1 {
        self.0.desc
    }
    pub fn permutation(&self) -> (&[u32], &[u32]) {
        (&self.0.p, &self.0.q)
    }
    pub fn factor_pattern(&self) -> (&[u32], &[u32]) {
        (&self.0.lptr, &self.0.lrows)
    }
    #[cfg(test)]
    #[allow(dead_code)] // independent internal witness
    pub(super) fn row_incidence(&self) -> (&[u32], &[[u32; 2]]) {
        (&self.0.incident_ptr, &self.0.incident_pairs)
    }
    #[cfg(test)]
    #[allow(dead_code)] // independent internal witness
    pub(super) fn original_pattern(&self) -> (&[u32], &[u32]) {
        (&self.0.source_ptr, &self.0.source_rows)
    }
}
type S<T> = Result<T, SymbolicErrorV1>;
type G = WorkGroupV1;
type Ph = SymbolicPhaseV1;
type Res = SymbolicResourceV1;
type Kind = SymbolicEventKindV1;
type Co = SymbolicCoordsV1;
type Alloc = SymbolicAllocationV1;
type Probe<'a> = dyn FnMut(SymbolicEventV1, &SymbolicProgressV1) -> bool + 'a;
fn co(col: usize, row: usize, slot: usize) -> Co {
    Co {
        row: Some(row as u64),
        col: Some(col as u64),
        slot: Some(slot as u64),
        word: None,
    }
}
fn col(j: usize) -> Co {
    Co {
        col: Some(j as u64),
        ..Co::default()
    }
}
fn word(i: usize) -> Co {
    Co {
        word: Some(i as u64),
        ..Co::default()
    }
}
struct Meter<'a, 'b> {
    stage: SymbolicStageV1,
    phase: Ph,
    coords: Co,
    group: Option<G>,
    limits: SparseSymbolicLimitsV1,
    progress: SymbolicProgressV1,
    since_last: u64,
    approved_resident: u64,
    probe: &'a mut Probe<'b>,
}
impl<'a, 'b> Meter<'a, 'b> {
    fn new(
        stage: SymbolicStageV1,
        limits: SparseSymbolicLimitsV1,
        probe: &'a mut Probe<'b>,
    ) -> Self {
        Self {
            stage,
            phase: Ph::Entry,
            coords: Co::default(),
            group: None,
            limits,
            progress: Default::default(),
            since_last: 0,
            approved_resident: 0,
            probe,
        }
    }
    fn err(&self, code: &'static str) -> SymbolicErrorV1 {
        SymbolicErrorV1 {
            code,
            stage: self.stage,
            phase: self.phase,
            coords: self.coords,
            event: None,
            group: self.group,
            resource: None,
            need: None,
            cap: None,
            requested_delta: None,
            raw_word: None,
            progress: self.progress,
        }
    }
    fn overflow(&self) -> SymbolicErrorV1 {
        self.err("R_A04_SPS_RESOURCE_OVERFLOW")
    }
    fn identity(&self) -> SymbolicErrorV1 {
        self.err("R_A04_SPS_IDENTITY")
    }
    fn resource(
        &self,
        code: &'static str,
        r: Res,
        need: u64,
        cap: u64,
        delta: Option<u64>,
    ) -> SymbolicErrorV1 {
        let mut e = self.err(code);
        e.resource = Some(r);
        e.need = Some(need);
        e.cap = Some(cap);
        e.requested_delta = delta;
        e
    }
    fn work_limit(&self, need: u64, delta: u64) -> SymbolicErrorV1 {
        self.resource(
            "R_A04_SPS_WORK_LIMIT",
            Res::Work,
            need,
            self.limits.work,
            Some(delta),
        )
    }
    fn admit_capacity(&self, need: u64) -> S<()> {
        if need > self.limits.resident_bytes {
            return Err(self.resource(
                "R_A04_SPS_RESIDENT_LIMIT",
                Res::Resident,
                need,
                self.limits.resident_bytes,
                None,
            ));
        }
        let payload = need.checked_add(META).ok_or_else(|| self.overflow())?;
        if payload > self.limits.payload_bytes {
            return Err(self.resource(
                "R_A04_SPS_PAYLOAD_LIMIT",
                Res::Payload,
                payload,
                self.limits.payload_bytes,
                None,
            ));
        }
        Ok(())
    }
    fn entry(&mut self) -> S<()> {
        let event = SymbolicEventV1 {
            phase: Ph::Entry,
            kind: Kind::Entry,
            coords: Co::default(),
        };
        self.progress.polls = 1;
        if (self.probe)(event, &self.progress) {
            let mut e = self.err("R_CANCELLED");
            e.event = Some(event);
            return Err(e);
        }
        Ok(())
    }
    fn open(&mut self) -> S<()> {
        self.group = Some(G::OpenMetadata);
        if self.limits.work < 1025 {
            return Err(self.work_limit(1025, 1025));
        }
        self.progress.work = 1025;
        self.progress.work_groups[G::OpenMetadata as usize] = 1;
        self.progress.work_groups[G::Poll as usize] = 1;
        self.since_last = 0;
        Ok(())
    }
    fn poll(&mut self, kind: Kind, coords: Co) -> S<()> {
        self.coords = coords;
        let previous_group = self.group;
        self.group = Some(G::Poll);
        let need = self
            .progress
            .work
            .checked_add(1)
            .ok_or_else(|| self.overflow())?;
        if need > self.limits.work {
            return Err(self.work_limit(need, 1));
        }
        self.progress.work = need;
        self.progress.polls += 1;
        self.progress.work_groups[G::Poll as usize] += 1;
        self.since_last = 0;
        self.group = previous_group;
        let event = SymbolicEventV1 {
            phase: self.phase,
            kind,
            coords,
        };
        if (self.probe)(event, &self.progress) {
            let mut e = self.err("R_CANCELLED");
            e.event = Some(event);
            return Err(e);
        }
        Ok(())
    }
    fn phase(&mut self, phase: Ph, kind: Kind) -> S<()> {
        self.phase = phase;
        self.group = None;
        self.poll(kind, Co::default())
    }
    fn begin(&mut self, phase: Ph) -> S<()> {
        self.phase(phase, Kind::Begin)
    }
    fn charge(&mut self, g: G, coords: Co) -> S<()> {
        self.charge_weight(g, g.fixed(), coords)
    }
    fn charge_weight(&mut self, g: G, delta: u64, coords: Co) -> S<()> {
        self.coords = coords;
        self.group = Some(g);
        if delta <= 128
            && self
                .since_last
                .checked_add(delta)
                .ok_or_else(|| self.overflow())?
                > 256
        {
            self.poll(Kind::Meter(g), coords)?;
        }
        let need = self
            .progress
            .work
            .checked_add(delta)
            .ok_or_else(|| self.overflow())?;
        if need > self.limits.work {
            return Err(self.work_limit(need, delta));
        }
        self.progress.work = need;
        self.progress.work_groups[g as usize] += 1;
        self.since_last = self
            .since_last
            .checked_add(delta)
            .ok_or_else(|| self.overflow())?;
        Ok(())
    }
    fn alloc<T>(&mut self, which: Alloc, n: usize) -> S<Vec<T>> {
        self.group = None;
        self.poll(Kind::BeforeAlloc(which), Co::default())?;
        self.charge(G::Alloc, Co::default())?;
        let bytes = (n as u64)
            .checked_mul(std::mem::size_of::<T>() as u64)
            .ok_or_else(|| self.overflow())?;
        let next = self
            .progress
            .current_resident_bytes
            .checked_add(bytes)
            .ok_or_else(|| self.overflow())?;
        if next > self.approved_resident {
            return Err(self.identity());
        }
        self.admit_capacity(next)?;
        self.progress.reserve_requests += 1;
        self.progress.requested_capacity_bytes = Some(bytes);
        self.progress.actual_capacity_bytes = None;
        let v = exact_reserve::<T>(n).map_err(|e| {
            self.err(match e {
                ReserveError::Alloc => "R_A04_SPS_ALLOC",
                ReserveError::Capacity => "R_A04_SPS_CAPACITY",
            })
        })?;
        let actual = (v.capacity() as u64)
            .checked_mul(std::mem::size_of::<T>() as u64)
            .ok_or_else(|| self.overflow())?;
        if actual != bytes {
            return Err(self.err("R_A04_SPS_CAPACITY"));
        }
        self.progress.actual_capacity_bytes = Some(actual);
        self.progress.successful_reserves += 1;
        self.progress.current_resident_bytes = next;
        self.progress.peak_resident_bytes = self.progress.peak_resident_bytes.max(next);
        Ok(v)
    }
    fn release<T>(&mut self, v: Vec<T>) -> S<()> {
        self.charge(G::Drop, Co::default())?;
        let bytes = (v.capacity() as u64)
            .checked_mul(std::mem::size_of::<T>() as u64)
            .ok_or_else(|| self.overflow())?;
        self.progress.current_resident_bytes = self
            .progress
            .current_resident_bytes
            .checked_sub(bytes)
            .ok_or_else(|| self.identity())?;
        drop(v);
        self.progress.scratch_drops += 1;
        Ok(())
    }
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod context_prepay_meter;
pub(crate) mod shared_kernel;
use shared_kernel::{CoreMeter, Counter, Order as CoreOrder, Structure as CoreStructure};

impl CoreMeter for Meter<'_, '_> {
    type Error = SymbolicErrorV1;
    type Total = u64;
    type CountTicket = u64;
    fn begin(&mut self, phase: Ph) -> S<()> {
        Meter::begin(self, phase)
    }
    fn charge(&mut self, group: G, coords: Co) -> S<()> {
        Meter::charge(self, group, coords)
    }
    fn identity(&self) -> SymbolicErrorV1 {
        Meter::identity(self)
    }
    fn overflow(&self) -> SymbolicErrorV1 {
        Meter::overflow(self)
    }
    fn err(&self, code: &'static str) -> SymbolicErrorV1 {
        Meter::err(self, code)
    }
    fn bad_permutation(&mut self, raw: u64) -> SymbolicErrorV1 {
        self.coords.row = Some(raw);
        self.err("R_A04_SPS_PERMUTATION")
    }
    fn complete(&mut self, field: Counter) {
        let count = match field {
            Counter::Mirrors => &mut self.progress.mirrors_found,
            Counter::Diagonals => &mut self.progress.diagonals_found,
            Counter::PermutationWritten => &mut self.progress.permutation_words_written,
            Counter::PermutationVerified => &mut self.progress.permutation_words_verified,
            Counter::ParentVerified => &mut self.progress.parent_words_verified,
            Counter::CountUnique => &mut self.progress.count_unique_completed,
            Counter::EmitUnique => &mut self.progress.emit_unique_completed,
            Counter::LRowsVerified => &mut self.progress.l_rows_verified,
            Counter::IncCounts => &mut self.progress.incidence_counts_completed,
            Counter::IncWrites => &mut self.progress.incidence_writes_completed,
            Counter::IncPairsVerified => &mut self.progress.incidence_pairs_verified,
        };
        *count += 1;
    }
    fn completed(&self, field: Counter) -> u64 {
        match field {
            Counter::Mirrors => self.progress.mirrors_found,
            Counter::Diagonals => self.progress.diagonals_found,
            Counter::PermutationWritten => self.progress.permutation_words_written,
            Counter::PermutationVerified => self.progress.permutation_words_verified,
            Counter::ParentVerified => self.progress.parent_words_verified,
            Counter::CountUnique => self.progress.count_unique_completed,
            Counter::EmitUnique => self.progress.emit_unique_completed,
            Counter::LRowsVerified => self.progress.l_rows_verified,
            Counter::IncCounts => self.progress.incidence_counts_completed,
            Counter::IncWrites => self.progress.incidence_writes_completed,
            Counter::IncPairsVerified => self.progress.incidence_pairs_verified,
        }
    }
    fn start_count(&mut self, n: u64) {
        self.progress.counted_fill = n;
    }
    fn counted_fill(&self) -> u64 {
        self.progress.counted_fill
    }
    fn prepare_count_unique(&mut self) -> S<u64> {
        let next_fill = self
            .progress
            .counted_fill
            .checked_add(1)
            .ok_or_else(|| self.overflow())?;
        if next_fill > self.limits.max_fill {
            return Err(self.resource(
                "R_A04_SPS_FILL_LIMIT",
                Res::Fill,
                next_fill,
                self.limits.max_fill,
                Some(1),
            ));
        }
        Ok(next_fill)
    }
    fn commit_count_unique(&mut self, ticket: u64) {
        self.progress.counted_fill = ticket;
        self.complete(Counter::CountUnique);
    }
}

struct Input<'a> {
    ptr: &'a [u64],
    rows: &'a [u64],
    raw: &'a [u8],
    order: SparseOrderV1<'a>,
    quote: SymbolicInitialQuoteV1,
}
impl Input<'_> {
    fn structure(&self) -> CoreStructure<'_> {
        CoreStructure {
            ptr: self.ptr,
            rows: self.rows,
        }
    }
    fn range(&self, j: usize) -> std::ops::Range<usize> {
        self.ptr[j] as usize..self.ptr[j + 1] as usize
    }
}
fn metadata<'a>(a: &'a Handle, order: SparseOrderV1<'a>, c: &Meter<'_, '_>) -> S<Input<'a>> {
    let Value::SparseCsc(s) = a.0.as_ref() else {
        return Err(c.err("R_A04_SPS_TYPE"));
    };
    let sh = s.shape();
    let [n, cols] = sh.axes() else {
        return Err(c.err("R_A04_SPS_SHAPE"));
    };
    let n = *n;
    if n == 0 || n != *cols || n > 100000 {
        return Err(c.err("R_A04_SPS_SHAPE"));
    }
    let (ptr, rows, raw) = s.native_buffers();
    let m = u64::try_from(rows.len()).map_err(|_| c.overflow())?;
    let expected = csc_quote(sh, m, Policy::default()).map_err(|_| c.err("R_A04_SPS_LAYOUT"))?;
    let cap = s.native_capacities();
    let raw_bytes = m.checked_mul(8).ok_or_else(|| c.overflow())?;
    let ptr_bytes = n
        .checked_add(1)
        .and_then(|v| v.checked_mul(8))
        .ok_or_else(|| c.overflow())?;
    if s.quote() != expected
        || !s.finite_policy()
        || ptr.len() as u64 != n + 1
        || raw.len() as u64 != raw_bytes
        || cap[0] < ptr_bytes
        || cap[1] < raw_bytes
        || cap[2] < raw_bytes
    {
        return Err(c.err("R_A04_SPS_LAYOUT"));
    }
    let source_owner_bytes = cap
        .into_iter()
        .try_fold(0u64, u64::checked_add)
        .ok_or_else(|| c.overflow())?;
    if ptr.first() != Some(&0) || ptr.last() != Some(&m) {
        return Err(c.err("R_A04_SPS_STRUCTURE"));
    }
    let (permutation_owner_bytes, kind) = match order {
        SparseOrderV1::Natural => (0, SparseOrderKindV1::Natural),
        SparseOrderV1::Provided(p) => {
            if p.len() as u64 != n {
                return Err(c.err("R_A04_SPS_PERMUTATION"));
            }
            (
                (p.capacity() as u64)
                    .checked_mul(4)
                    .ok_or_else(|| c.overflow())?,
                SparseOrderKindV1::Provided,
            )
        }
    };
    let phase1_resident_bytes = source_owner_bytes
        .checked_add(permutation_owner_bytes)
        .and_then(|v| v.checked_add(20 * n))
        .ok_or_else(|| c.overflow())?;
    Ok(Input {
        ptr,
        rows,
        raw,
        order,
        quote: SymbolicInitialQuoteV1 {
            n,
            m,
            source_owner_bytes,
            permutation_owner_bytes,
            phase1_resident_bytes,
            fill_lower_bound: n,
            mathematical_fill_upper_bound: n * (n + 1) / 2,
            hard_limits: Default::default(),
            order: kind,
        },
    })
}
pub fn analyze_quote(a: &Handle, order: SparseOrderV1<'_>) -> S<SymbolicInitialQuoteV1> {
    let mut probe = |_: SymbolicEventV1, _: &SymbolicProgressV1| false;
    let mut c = Meter::new(SymbolicStageV1::Quote, Default::default(), &mut probe);
    c.phase = Ph::Admission;
    let input = metadata(a, order, &c)?;
    c.admit_capacity(input.quote.phase1_resident_bytes)?;
    Ok(input.quote)
}
fn limits(c: &Meter<'_, '_>) -> S<()> {
    let h = SparseSymbolicLimitsV1::default();
    let l = c.limits;
    for (r, need, cap) in [
        (Res::Resident, l.resident_bytes, h.resident_bytes),
        (Res::Work, l.work, h.work),
        (Res::Payload, l.payload_bytes, h.payload_bytes),
        (Res::Fill, l.max_fill, h.max_fill),
    ] {
        if need > cap {
            return Err(c.resource("R_A04_SPS_CAPABILITY", r, need, cap, None));
        }
    }
    Ok(())
}
fn ingress(input: &Input<'_>, c: &mut Meter<'_, '_>) -> S<()> {
    let n = input.quote.n as usize;
    let m = input.quote.m as usize;
    c.begin(Ph::Pointers)?;
    for j in 0..n {
        c.charge(G::PtrPair, col(j))?;
        if input.ptr[j] > input.ptr[j + 1] || input.ptr[j + 1] > m as u64 {
            return Err(c.err("R_A04_SPS_STRUCTURE"));
        }
        c.progress.pointer_pairs_checked += 1;
    }
    c.begin(Ph::Rows)?;
    for j in 0..n {
        c.charge(G::SourceRowCol, col(j))?;
        let mut prior = None;
        for s in input.range(j) {
            c.charge(
                G::SourceRow,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let r = input.rows[s];
            c.coords.row = Some(r);
            if r >= n as u64 || prior.is_some_and(|v| v >= r) {
                return Err(c.err("R_A04_SPS_STRUCTURE"));
            }
            prior = Some(r);
            c.progress.source_rows_checked += 1;
        }
    }
    c.begin(Ph::Raw)?;
    for (s, raw) in input.raw.as_chunks::<8>().0.iter().enumerate() {
        c.charge(G::RawWord, word(s))?;
        let bits = u64::from_le_bytes(*raw);
        let v = f64::from_bits(bits);
        if !v.is_finite() || v == 0.0 {
            let mut e = c.err("R_A04_SPS_STRUCTURE");
            e.raw_word = Some(bits);
            return Err(e);
        }
        c.progress.raw_words_checked += 1;
    }
    shared_kernel::symmetry(input.structure(), n, c)
}
fn permutation(input: &Input<'_>, c: &mut Meter<'_, '_>) -> S<(Vec<u32>, Vec<u32>)> {
    let n = input.quote.n as usize;
    c.begin(Ph::Permutation)?;
    let mut p = c.alloc::<u32>(Alloc::P, n)?;
    let mut q = c.alloc::<u32>(Alloc::Q, n)?;
    let order = match input.order {
        SparseOrderV1::Natural => CoreOrder::Natural,
        SparseOrderV1::Provided(v) => CoreOrder::U32(v),
    };
    shared_kernel::permutation(order, n, &mut p, &mut q, c)?;
    Ok((p, q))
}
fn tree(input: &Input<'_>, p: &[u32], q: &[u32], c: &mut Meter<'_, '_>) -> S<Vec<u32>> {
    let n = p.len();
    c.begin(Ph::Tree)?;
    let mut parent = c.alloc::<u32>(Alloc::Parent, n)?;
    let mut ancestor = c.alloc::<u32>(Alloc::Ancestor, n)?;
    shared_kernel::tree(input.structure(), p, q, &mut parent, &mut ancestor, c)?;
    c.release(ancestor)?;
    Ok(parent)
}
fn count_phase(
    input: &Input<'_>,
    p: &[u32],
    q: &[u32],
    parent: &[u32],
    c: &mut Meter<'_, '_>,
) -> S<(Vec<u32>, Vec<u32>, u64)> {
    let n = p.len();
    c.begin(Ph::Count)?;
    let mut mark = c.alloc::<u32>(Alloc::Mark, n)?;
    let mut count = c.alloc::<u32>(Alloc::Count, n)?;
    let u = shared_kernel::count(input.structure(), p, q, parent, &mut mark, &mut count, c)?;
    Ok((mark, count, u))
}
fn hash_work(words: u64, header: u64) -> u64 {
    let bytes = 4 * words + header;
    bytes + 64 * (bytes + 9).div_ceil(64) + header + 2 * words
}
fn static_floor(n: u64, m: u64, f: u64) -> u64 {
    let off = f - n;
    // All sizes bounded by policy: floor < 40M, no overflow in these groups.
    6 * 64
        + 4
        + 8 * n
        + 2 * f
        + 2 * n
        + 6 * n
        + 4 * (n + 1 + m)
        + 4 * n
        + 5 * m
        + 4 * n
        + 3 * 64
        + 4 * n
        + 4 * f
        + 2 * n
        + 4 * n
        + 6 * off
        + 8 * n
        + 4 * off
        + 4 * n
        + 4 * n
        + 8 * off
        + 4 * n
        + 8 * off
        + hash_work(n + 1 + m, 37)
        + hash_work(2 * n + 2 + 3 * f, 96)
        + 1024
}
#[derive(Clone, Copy)]
struct FinalSizes {
    r2: u64,
    r3: u64,
    retained: u64,
    peak: u64,
}
fn fill_admission(input: &Input<'_>, c: &mut Meter<'_, '_>) -> S<FinalSizes> {
    c.phase(Ph::FillAdmission, Kind::BeforeFillAdmission)?;
    c.charge(G::FillAdmission, Co::default())?;
    let (n, m, f) = (input.quote.n, input.quote.m, c.progress.counted_fill);
    if f < n || c.progress.count_unique_completed != f - n {
        return Err(c.identity());
    }
    let source = input
        .quote
        .source_owner_bytes
        .checked_add(input.quote.permutation_owner_bytes)
        .ok_or_else(|| c.overflow())?;
    let retained = 4 * (3 * n + 3 + m + 3 * f);
    let r2 = source
        .checked_add(28 * n + 8 + 4 * m + 4 * f)
        .ok_or_else(|| c.overflow())?;
    let r3 = source
        .checked_add(retained + 4 * n)
        .ok_or_else(|| c.overflow())?;
    let peak = r2.max(r3).max(input.quote.phase1_resident_bytes);
    // R1 admitted already. R2/R3 resident before either payload.
    c.admit_capacity(peak)?;
    let floor = static_floor(n, m, f);
    let need = c
        .progress
        .work
        .checked_add(floor)
        .ok_or_else(|| c.overflow())?;
    if need > c.limits.work {
        return Err(c.work_limit(need, floor));
    }
    c.approved_resident = r2;
    c.phase(Ph::FillAdmission, Kind::AfterFillAdmission)?;
    Ok(FinalSizes {
        r2,
        r3,
        retained,
        peak,
    })
}
struct Pattern {
    source_ptr: Vec<u32>,
    source_rows: Vec<u32>,
    lptr: Vec<u32>,
    lrows: Vec<u32>,
}
fn emit(
    input: &Input<'_>,
    p: &[u32],
    q: &[u32],
    parent: &[u32],
    mark: &mut [u32],
    count: &mut [u32],
    c: &mut Meter<'_, '_>,
) -> S<Pattern> {
    let n = p.len();
    let f = c.progress.counted_fill as usize;
    c.begin(Ph::Emit)?;
    let mut source_ptr = c.alloc::<u32>(Alloc::SourcePtr, n + 1)?;
    let mut source_rows = c.alloc::<u32>(Alloc::SourceRows, input.quote.m as usize)?;
    let mut lptr = c.alloc::<u32>(Alloc::LPtr, n + 1)?;
    let mut lrows = c.alloc::<u32>(Alloc::LRows, f)?;
    shared_kernel::emit_prefix_diag(n, f, &mut lptr, &mut lrows, mark, count, c)?;
    for j in 0..input.ptr.len() {
        c.charge(G::CopyWord, word(j))?;
        source_ptr.push(u32::try_from(input.ptr[j]).map_err(|_| c.identity())?);
        c.progress.copied_source_words += 1;
    }
    for j in 0..input.rows.len() {
        c.charge(G::CopyWord, word(j))?;
        source_rows.push(u32::try_from(input.rows[j]).map_err(|_| c.identity())?);
        c.progress.copied_source_words += 1;
    }
    shared_kernel::emit_reach_finish(
        input.structure(),
        p,
        q,
        parent,
        mark,
        count,
        &lptr,
        &mut lrows,
        c,
    )?;
    Ok(Pattern {
        source_ptr,
        source_rows,
        lptr,
        lrows,
    })
}
fn l_verify(pat: &Pattern, n: usize, c: &mut Meter<'_, '_>) -> S<()> {
    shared_kernel::l_verify(&pat.lptr, &pat.lrows, n, c)
}
fn incidence(
    pat: &Pattern,
    count: &mut [u32],
    c: &mut Meter<'_, '_>,
) -> S<(Vec<u32>, Vec<[u32; 2]>)> {
    let n = count.len();
    let off = pat.lrows.len() - n;
    c.begin(Ph::Incidence)?;
    shared_kernel::incidence_count(&pat.lptr, &pat.lrows, count, c)?;
    let mut ptr = c.alloc::<u32>(Alloc::IncidentPtr, n + 1)?;
    shared_kernel::incidence_prefix(&mut ptr, count, off, c)?;
    let mut pairs = c.alloc::<[u32; 2]>(Alloc::IncidentPairs, off)?;
    shared_kernel::incidence_emit_verify(&pat.lptr, &pat.lrows, &ptr, &mut pairs, count, off, c)?;
    Ok((ptr, pairs))
}
struct HashStream {
    h: StreamSha,
    bytes: u64,
}
impl HashStream {
    fn new() -> Self {
        Self {
            h: StreamSha::new(),
            bytes: 0,
        }
    }
    fn feed(&mut self, c: &mut Meter<'_, '_>, data: &[u8]) -> S<()> {
        let k = data.len() as u64;
        let next = self.bytes.checked_add(k).ok_or_else(|| c.overflow())?;
        let blocks = next / 64 - self.bytes / 64;
        c.charge_weight(G::HashFeed, k + 64 * blocks, word(self.bytes as usize))?;
        self.h.update(data).ok_or_else(|| c.overflow())?;
        self.bytes = next;
        c.progress.hash_feed_bytes += k;
        c.progress.hash_compression_blocks += blocks;
        Ok(())
    }
    fn header(
        &mut self,
        c: &mut Meter<'_, '_>,
        len: usize,
        mut at: impl FnMut(usize) -> u8,
    ) -> S<()> {
        let mut buf = [0u8; 64];
        for start in (0..len).step_by(64) {
            let end = (start + 64).min(len);
            let k = end - start;
            c.charge_weight(G::HashHeaderByteChunk, k as u64, word(start))?;
            for i in start..end {
                buf[i - start] = at(i)
            }
            c.progress.hash_header_bytes += k as u64;
            self.feed(c, &buf[..k])?;
        }
        Ok(())
    }
    fn words(
        &mut self,
        c: &mut Meter<'_, '_>,
        len: usize,
        mut at: impl FnMut(usize) -> u32,
    ) -> S<()> {
        let mut buf = [0u8; 64];
        for start in (0..len).step_by(16) {
            let end = (start + 16).min(len);
            let k = end - start;
            for i in start..end {
                c.charge(G::HashEncodeWord, word(i))?;
                let offset = (i - start) * 4;
                buf[offset..offset + 4].copy_from_slice(&at(i).to_le_bytes());
            }
            self.feed(c, &buf[..4 * k])?;
        }
        Ok(())
    }
    fn finish(self, c: &mut Meter<'_, '_>, expected: u64) -> S<[u8; 32]> {
        if self.bytes != expected {
            return Err(c.identity());
        }
        let padding = (self.bytes + 9).div_ceil(64) - self.bytes / 64;
        c.charge_weight(G::HashFinish, 64 * padding, word(self.bytes as usize))?;
        let digest = self.h.finish();
        c.progress.hash_compression_blocks += padding;
        Ok(digest)
    }
}
fn hash_pattern(pat: &Pattern, n: u64, m: u64, c: &mut Meter<'_, '_>) -> S<[u8; 32]> {
    c.begin(Ph::HashPattern)?;
    let mut h = HashStream::new();
    const DOMAIN: &[u8] = b"nv-sparse-pattern-v1\0";
    h.header(c, 37, |i| {
        if i < DOMAIN.len() {
            DOMAIN[i]
        } else if i < DOMAIN.len() + 8 {
            n.to_le_bytes()[i - DOMAIN.len()]
        } else {
            m.to_le_bytes()[i - DOMAIN.len() - 8]
        }
    })?;
    h.words(c, pat.source_ptr.len(), |i| pat.source_ptr[i])?;
    h.words(c, pat.source_rows.len(), |i| pat.source_rows[i])?;
    h.finish(c, 37 + 4 * (n + 1 + m))
}
struct PlanArrays {
    p: Vec<u32>,
    q: Vec<u32>,
    pat: Pattern,
    incident_ptr: Vec<u32>,
    incident_pairs: Vec<[u32; 2]>,
}
fn hash_plan(
    a: &PlanArrays,
    desc: &SymbolicPlanDescriptorV1,
    c: &mut Meter<'_, '_>,
) -> S<[u8; 32]> {
    c.begin(Ph::HashPlan)?;
    let mut h = HashStream::new();
    const DOMAIN: &[u8] = b"nv-sparse-llt-symbolic-plan-v1\0";
    h.header(c, 96, |i| {
        if i < DOMAIN.len() {
            return DOMAIN[i];
        }
        let i = i - DOMAIN.len();
        let words = [desc.n, desc.m, desc.f, desc.u];
        if i < 32 {
            return words[i / 8].to_le_bytes()[i % 8];
        }
        if i == 32 {
            return match desc.order {
                SparseOrderKindV1::Natural => 0,
                SparseOrderKindV1::Provided => 1,
            };
        }
        desc.pattern_digest[i - 33]
    })?;
    for v in [&a.p, &a.q, &a.pat.lptr, &a.pat.lrows, &a.incident_ptr] {
        h.words(c, v.len(), |i| v[i])?
    }
    h.words(c, 2 * a.incident_pairs.len(), |i| {
        a.incident_pairs[i / 2][i % 2]
    })?;
    h.finish(c, 96 + 4 * (2 * desc.n + 2 + 3 * desc.f))
}
fn cap_exact<T>(v: &Vec<T>, len: usize) -> bool {
    v.len() == len && v.capacity() == len
}
fn finalize(
    input: &Input<'_>,
    a: PlanArrays,
    sizes: FinalSizes,
    u: u64,
    c: &mut Meter<'_, '_>,
) -> S<(SparseSymbolicPlanV1, SymbolicReceiptV1)> {
    let (n, m, f) = (input.quote.n, input.quote.m, c.progress.counted_fill);
    let pattern_digest = hash_pattern(&a.pat, n, m, c)?;
    let mut desc = SymbolicPlanDescriptorV1 {
        algorithm: ALGORITHM,
        pattern_kind: PATTERN_KIND,
        order: input.quote.order,
        n,
        m,
        f,
        u,
        retained_plan_bytes: sizes.retained,
        pattern_digest,
        plan_digest: [0; 32],
    };
    desc.plan_digest = hash_plan(&a, &desc, c)?;
    c.phase(Ph::BeforePublish, Kind::BeforePublish)?;
    c.charge(G::FinalMetadata, Co::default())?;
    let (nz, mz, fz) = (n as usize, m as usize, f as usize);
    if !cap_exact(&a.p, nz)
        || !cap_exact(&a.q, nz)
        || !cap_exact(&a.pat.source_ptr, nz + 1)
        || !cap_exact(&a.pat.source_rows, mz)
        || !cap_exact(&a.pat.lptr, nz + 1)
        || !cap_exact(&a.pat.lrows, fz)
        || !cap_exact(&a.incident_ptr, nz + 1)
        || !cap_exact(&a.incident_pairs, fz - nz)
        || c.progress.peak_resident_bytes != sizes.peak
        || c.progress.successful_reserves != 12
        || c.progress.scratch_drops != 4
        || c.progress.reserve_requests != 12
        || c.progress.current_resident_bytes
            != input.quote.source_owner_bytes + input.quote.permutation_owner_bytes + sizes.retained
    {
        return Err(c.identity());
    }
    // Fixed final metadata check: actual completed structural ledger, no rescan.
    let pattern_bytes = 37 + 4 * (n + 1 + m);
    let plan_bytes = 96 + 4 * (2 * n + 2 + 3 * f);
    let progress = &c.progress;
    if progress.pointer_pairs_checked != n
        || progress.source_rows_checked != m
        || progress.raw_words_checked != m
        || progress.diagonals_found != n
        || progress.mirrors_found != m - n
        || progress.permutation_words_written != n
        || progress.permutation_words_verified != n
        || progress.parent_words_verified != n
        || progress.count_unique_completed != f - n
        || progress.emit_unique_completed != f - n
        || progress.copied_source_words != n + 1 + m
        || progress.l_rows_verified != f
        || progress.incidence_counts_completed != f - n
        || progress.incidence_writes_completed != f - n
        || progress.incidence_pairs_verified != f - n
        || progress.hash_header_bytes != 133
        || progress.hash_feed_bytes != pattern_bytes + plan_bytes
        || progress.hash_compression_blocks
            != (pattern_bytes + 9).div_ceil(64) + (plan_bytes + 9).div_ceil(64)
        || progress.group_count(G::HashEncodeWord) != (n + 1 + m) + (2 * n + 2 + 3 * f)
    {
        return Err(c.identity());
    }
    // Pending immutable authority is private; cancellation drops it before any
    // observable successful publication. Arc allocation follows Rust OOM policy.
    let pending = SparseSymbolicPlanV1(Arc::new(PlanInner {
        desc,
        source_ptr: a.pat.source_ptr,
        source_rows: a.pat.source_rows,
        p: a.p,
        q: a.q,
        lptr: a.pat.lptr,
        lrows: a.pat.lrows,
        incident_ptr: a.incident_ptr,
        incident_pairs: a.incident_pairs,
    }));
    let mut receipt = SymbolicReceiptV1 {
        initial: input.quote,
        n,
        m,
        f,
        u,
        phase2_resident_bytes: sizes.r2,
        phase3_resident_bytes: sizes.r3,
        retained_plan_bytes: sizes.retained,
        resident_bytes: sizes.peak,
        payload_bytes: sizes.peak + META,
        response_bytes: 0,
        progress: c.progress,
    };
    c.phase(Ph::Commit, Kind::Commit)?;
    receipt.progress = c.progress;
    Ok((pending, receipt))
}
pub fn analyze(
    a: &Handle,
    order: SparseOrderV1<'_>,
    limits: SparseSymbolicLimitsV1,
    cancel: &AtomicBool,
) -> S<(SparseSymbolicPlanV1, SymbolicReceiptV1)> {
    analyze_with_probe(a, order, limits, &mut |_, _| cancel.load(Ordering::Acquire))
}
pub(super) fn analyze_with_probe(
    a: &Handle,
    order: SparseOrderV1<'_>,
    l: SparseSymbolicLimitsV1,
    probe: &mut Probe<'_>,
) -> S<(SparseSymbolicPlanV1, SymbolicReceiptV1)> {
    let mut c = Meter::new(SymbolicStageV1::Analyze, l, probe);
    c.entry()?;
    c.phase = Ph::Admission;
    limits(&c)?;
    let input = metadata(a, order, &c)?;
    c.progress.fill_lower_bound = input.quote.n;
    c.progress.current_resident_bytes = input
        .quote
        .source_owner_bytes
        .checked_add(input.quote.permutation_owner_bytes)
        .ok_or_else(|| c.overflow())?;
    c.progress.peak_resident_bytes = c.progress.current_resident_bytes;
    if input.quote.n > l.max_fill {
        return Err(c.resource(
            "R_A04_SPS_FILL_LIMIT",
            Res::Fill,
            input.quote.n,
            l.max_fill,
            None,
        ));
    }
    c.admit_capacity(input.quote.phase1_resident_bytes)?;
    c.approved_resident = input.quote.phase1_resident_bytes;
    c.open()?;
    c.poll(Kind::Admitted, Co::default())?;
    ingress(&input, &mut c)?;
    let (p, q) = permutation(&input, &mut c)?;
    let parent = tree(&input, &p, &q, &mut c)?;
    let (mut mark, mut count, u) = count_phase(&input, &p, &q, &parent, &mut c)?;
    let sizes = fill_admission(&input, &mut c)?;
    let pat = emit(&input, &p, &q, &parent, &mut mark, &mut count, &mut c)?;
    c.release(parent)?;
    c.release(mark)?;
    l_verify(&pat, p.len(), &mut c)?;
    c.approved_resident = sizes.r3;
    let (incident_ptr, incident_pairs) = incidence(&pat, &mut count, &mut c)?;
    c.release(count)?;
    finalize(
        &input,
        PlanArrays {
            p,
            q,
            pat,
            incident_ptr,
            incident_pairs,
        },
        sizes,
        u,
        &mut c,
    )
}
// Fixed logical metadata roles, not native stack/RSS measurements. Eight
// retained and four scratch vector headers conservatively coexist in proof.
use std::mem::size_of;
const ROLE_BASE: usize = size_of::<Meter<'static, 'static>>()
    + 12 * size_of::<Vec<u32>>()
    + size_of::<Input<'static>>()
    + size_of::<SymbolicInitialQuoteV1>()
    + size_of::<FinalSizes>()
    + size_of::<HashStream>()
    + 64
    + 2 * size_of::<SymbolicEventV1>()
    + 256;
const _: () = assert!(ROLE_BASE + size_of::<SymbolicErrorV1>() <= 4096);
const _: () = assert!(
    ROLE_BASE + shared_kernel::LEGACY_EXTRA_ROLE_BYTES + size_of::<SymbolicErrorV1>() <= 4096
);
const _: () = assert!(
    size_of::<Meter<'static, 'static>>()
        + size_of::<Input<'static>>()
        + size_of::<SymbolicInitialQuoteV1>()
        + size_of::<SymbolicErrorV1>()
        + 256
        <= 4096
);
const _: () = assert!(
    size_of::<Meter<'static, 'static>>()
        + size_of::<Input<'static>>()
        + size_of::<PlanInner>()
        + size_of::<SparseSymbolicPlanV1>()
        + size_of::<SymbolicReceiptV1>()
        + size_of::<SymbolicErrorV1>()
        + 2 * size_of::<SymbolicEventV1>()
        + 256
        <= 4096
);

#[cfg(test)]
#[path = "sparse_symbolic_v1_public_tests.rs"]
mod public_tests;

#[cfg(test)]
mod resource_regression_tests;

#[cfg(feature = "runtime-sparse-llt-experimental")]
pub(super) struct NumericPlanBorrowV1<'a> {
    pub desc: SymbolicPlanDescriptorV1,
    pub source_ptr: &'a [u32],
    pub source_rows: &'a [u32],
    pub p: &'a [u32],
    pub q: &'a [u32],
    pub lptr: &'a [u32],
    pub lrows: &'a [u32],
    pub incident_ptr: &'a [u32],
    pub incident_pairs: &'a [[u32; 2]],
    pub capacity_bytes: [u64; 8],
}
#[cfg(feature = "runtime-sparse-llt-experimental")]
impl SparseSymbolicPlanV1 {
    pub(super) fn numeric_authority(&self) -> NumericPlanBorrowV1<'_> {
        let p = &self.0;
        NumericPlanBorrowV1 {
            desc: p.desc,
            source_ptr: &p.source_ptr,
            source_rows: &p.source_rows,
            p: &p.p,
            q: &p.q,
            lptr: &p.lptr,
            lrows: &p.lrows,
            incident_ptr: &p.incident_ptr,
            incident_pairs: &p.incident_pairs,
            capacity_bytes: [
                p.source_ptr.capacity() as u64 * 4,
                p.source_rows.capacity() as u64 * 4,
                p.p.capacity() as u64 * 4,
                p.q.capacity() as u64 * 4,
                p.lptr.capacity() as u64 * 4,
                p.lrows.capacity() as u64 * 4,
                p.incident_ptr.capacity() as u64 * 4,
                p.incident_pairs.capacity() as u64 * 8,
            ],
        }
    }
}
