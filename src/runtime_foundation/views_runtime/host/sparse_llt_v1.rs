//! Explicit ordinary real F64 numerical sparse LLT on an immutable symbolic plan.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)] // metered accesses occur after debit
use super::sparse_symbolic_v1::{
    ALGORITHM as SYMBOLIC_ALGORITHM, NumericPlanBorrowV1, PATTERN_KIND, SparseOrderKindV1,
    SparseSymbolicPlanV1,
};
use super::*;
use crate::content_digest::StreamSha;
use crate::matrix::{
    factor_native::{NormError, ReserveError, exact_reserve, normalize},
    factor_v1::{MAX_PAYLOAD, MAX_RESIDENT, MAX_WORK},
};
use std::sync::atomic::{AtomicBool, Ordering};

// Explicit 01b-only logical metadata surcharge; old 01a policy unchanged.
const META: u64 = 8192;
const SENT: u32 = u32::MAX;
pub const ALGORITHM: &str = "sparse-llt-left-looking-csc-v1";
pub const PROFILE: &str = "ordinary-f64-v1";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltLimitsV1 {
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
}
impl Default for SparseLltLimitsV1 {
    fn default() -> Self {
        Self {
            resident_bytes: MAX_RESIDENT,
            work: MAX_WORK,
            payload_bytes: MAX_PAYLOAD,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltQuoteV1 {
    pub n: u64,
    pub m: u64,
    pub f: u64,
    pub u: u64,
    pub h: u64,
    pub d: u64,
    pub source_owner_bytes: u64,
    pub plan_owner_bytes: u64,
    pub packed_bytes: u64,
    pub dot_bytes: u64,
    pub mark_bytes: u64,
    pub retained_factor_bytes: u64,
    pub metadata_bytes: u64,
    pub resident_bytes: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub hard_limits: SparseLltLimitsV1,
    pub order: SparseOrderKindV1,
    pub open_metadata: u64,
    pub final_metadata: u64,
    pub rebind_ptr: u64,
    pub rebind_row: u64,
    pub raw_word: u64,
    pub original_sym_col: u64,
    pub original_entry: u64,
    pub mirror_setup: u64,
    pub mirror_value_compare: u64,
    pub source_hash_header_bytes: u64,
    pub source_hash_bytes: u64,
    pub source_hash_blocks: u64,
    pub source_hash_work: u64,
    pub alloc: u64,
    pub init_value: u64,
    pub init_dot: u64,
    pub init_mark: u64,
    pub factor_col: u64,
    pub slot_prepare: u64,
    pub source_map: u64,
    pub normalize_scatter: u64,
    pub incident_entry: u64,
    pub update: u64,
    pub final_cell: u64,
    pub diag_guard_sqrt: u64,
    pub offdiag_divide: u64,
    pub release: u64,
    pub factor_hash_header_bytes: u64,
    pub factor_hash_bytes: u64,
    pub factor_hash_blocks: u64,
    pub factor_hash_encode_work: u64,
    pub factor_hash_work: u64,
    pub fixed_nonpoll_work: u64,
    pub mirror_compare_min_steps: u64,
    pub mirror_compare_max_steps: u64,
    pub explicit_polls: u64,
    pub meter_polls_upper_bound: u64,
    pub work_floor: u64,
    pub work_upper_bound: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltStageV1 {
    Quote,
    Factor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltPhaseV1 {
    Entry,
    Admission,
    RebindPointers,
    RebindRows,
    Raw,
    OriginalSymmetry,
    HashSource,
    Numeric,
    HashFactor,
    BeforePublish,
    Commit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltAllocationV1 {
    Values,
    Dot,
    Mark,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LltCoordsV1 {
    pub original_col: Option<u64>,
    pub original_row: Option<u64>,
    pub original_slot: Option<u64>,
    pub mirror_slot: Option<u64>,
    pub col: Option<u64>,
    pub row: Option<u64>,
    pub prior_col: Option<u64>,
    pub prior_slot: Option<u64>,
    pub target_slot: Option<u64>,
    pub word: Option<u64>,
}
type Co = LltCoordsV1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum LltWorkGroupV1 {
    OpenMetadata,
    Poll,
    RebindPtr,
    RebindRow,
    RawWord,
    OriginalSymCol,
    OriginalEntry,
    MirrorSetup,
    MirrorCompare,
    MirrorValueCompare,
    HashHeaderByteChunk,
    HashFeed,
    HashFinish,
    Alloc,
    InitValue,
    InitDot,
    InitMark,
    FactorCol,
    SlotPrepare,
    SourceMap,
    NormalizeScatter,
    IncidentEntry,
    Update,
    FinalCell,
    DiagGuardSqrt,
    OffdiagDivide,
    Release,
    HashEncodeWord,
    FinalMetadata,
}
pub const LLT_WORK_GROUP_COUNT: usize = LltWorkGroupV1::FinalMetadata as usize + 1;
impl LltWorkGroupV1 {
    fn fixed(self) -> u64 {
        use LltWorkGroupV1::*;
        match self {
            OpenMetadata | FinalMetadata => 1024,
            Poll => 1,
            RebindPtr | RebindRow | RawWord | OriginalSymCol | MirrorCompare | FactorCol => 4,
            OriginalEntry | SlotPrepare | IncidentEntry | FinalCell => 8,
            MirrorSetup | MirrorValueCompare | OffdiagDivide => 6,
            Alloc | Release => 64,
            InitValue | InitDot | InitMark | HashEncodeWord => 2,
            SourceMap => 5,
            NormalizeScatter | Update | DiagGuardSqrt => 12,
            HashHeaderByteChunk | HashFeed | HashFinish => 0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltEventKindV1 {
    Entry,
    Admitted,
    Begin,
    BeforeAlloc(LltAllocationV1),
    BeforePublish,
    Commit,
    Meter(LltWorkGroupV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LltEventV1 {
    pub phase: LltPhaseV1,
    pub kind: LltEventKindV1,
    pub coords: LltCoordsV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LltProgressV1 {
    pub work: u64,
    pub polls: u64,
    pub current_resident_bytes: u64,
    pub peak_resident_bytes: u64,
    pub reserve_requests: u64,
    pub successful_reserves: u64,
    pub scratch_drops: u64,
    pub requested_capacity_bytes: Option<u64>,
    pub actual_capacity_bytes: Option<u64>,
    pub source_owner_bytes: u64,
    pub plan_owner_bytes: u64,
    pub packed_capacity_bytes: u64,
    pub dot_capacity_bytes: u64,
    pub mark_capacity_bytes: u64,
    pub scale_bits: Option<u64>,
    pub threshold_bits: Option<u64>,
    pub rebind_ptr_completed: u64,
    pub rebind_row_completed: u64,
    pub raw_words_checked: u64,
    pub scale_words_completed: u64,
    pub original_diagonals_checked: u64,
    pub mirror_comparisons_completed: u64,
    pub mirror_steps: u64,
    pub hash_header_bytes: u64,
    pub hash_feed_bytes: u64,
    pub hash_compression_blocks: u64,
    pub init_values: u64,
    pub init_dot: u64,
    pub init_mark: u64,
    pub slots_prepared: u64,
    pub source_maps_completed: u64,
    pub normalization_attempts: u64,
    pub normalization_completed: u64,
    pub incident_reads_completed: u64,
    pub product_attempts: u64,
    pub products_completed: u64,
    pub dot_add_attempts: u64,
    pub dot_adds_completed: u64,
    pub updates_completed: u64,
    pub subtract_attempts: u64,
    pub subtracts_completed: u64,
    pub diagonal_checks: u64,
    pub ratio_attempts: u64,
    pub ratios_completed: u64,
    pub sqrt_attempts: u64,
    pub sqrts_completed: u64,
    pub divide_attempts: u64,
    pub divides_completed: u64,
    pub pivots_completed: u64,
    pub slots_written: u64,
    pub columns_completed: u64,
    pub work_groups: [u64; LLT_WORK_GROUP_COUNT],
}
impl Default for LltProgressV1 {
    fn default() -> Self {
        Self {
            work: 0,
            polls: 0,
            current_resident_bytes: 0,
            peak_resident_bytes: 0,
            reserve_requests: 0,
            successful_reserves: 0,
            scratch_drops: 0,
            requested_capacity_bytes: None,
            actual_capacity_bytes: None,
            source_owner_bytes: 0,
            plan_owner_bytes: 0,
            packed_capacity_bytes: 0,
            dot_capacity_bytes: 0,
            mark_capacity_bytes: 0,
            scale_bits: None,
            threshold_bits: None,
            rebind_ptr_completed: 0,
            rebind_row_completed: 0,
            raw_words_checked: 0,
            scale_words_completed: 0,
            original_diagonals_checked: 0,
            mirror_comparisons_completed: 0,
            mirror_steps: 0,
            hash_header_bytes: 0,
            hash_feed_bytes: 0,
            hash_compression_blocks: 0,
            init_values: 0,
            init_dot: 0,
            init_mark: 0,
            slots_prepared: 0,
            source_maps_completed: 0,
            normalization_attempts: 0,
            normalization_completed: 0,
            incident_reads_completed: 0,
            product_attempts: 0,
            products_completed: 0,
            dot_add_attempts: 0,
            dot_adds_completed: 0,
            updates_completed: 0,
            subtract_attempts: 0,
            subtracts_completed: 0,
            diagonal_checks: 0,
            ratio_attempts: 0,
            ratios_completed: 0,
            sqrt_attempts: 0,
            sqrts_completed: 0,
            divide_attempts: 0,
            divides_completed: 0,
            pivots_completed: 0,
            slots_written: 0,
            columns_completed: 0,
            work_groups: [0; LLT_WORK_GROUP_COUNT],
        }
    }
}
impl LltProgressV1 {
    pub fn group_count(&self, g: LltWorkGroupV1) -> u64 {
        self.work_groups[g as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltResourceV1 {
    Resident,
    Work,
    Payload,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltErrorV1 {
    pub code: &'static str,
    pub stage: LltStageV1,
    pub phase: LltPhaseV1,
    pub coords: LltCoordsV1,
    pub event: Option<LltEventV1>,
    pub group: Option<LltWorkGroupV1>,
    pub resource: Option<LltResourceV1>,
    pub need: Option<u64>,
    pub cap: Option<u64>,
    pub requested_delta: Option<u64>,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub mirror_raw_word: Option<u64>,
    pub original_raw_word: Option<u64>,
    pub expected: Option<u64>,
    pub actual: Option<u64>,
    pub progress: LltProgressV1,
}
impl std::fmt::Display for SparseLltErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for SparseLltErrorV1 {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltDescriptorV1 {
    pub algorithm: &'static str,
    pub profile: &'static str,
    pub order: SparseOrderKindV1,
    pub n: u64,
    pub m: u64,
    pub f: u64,
    pub u: u64,
    pub scale_bits: u64,
    pub threshold_bits: u64,
    pub retained_factor_bytes: u64,
    pub packed_bytes: u64,
    pub pattern_digest: [u8; 32],
    pub plan_digest: [u8; 32],
    pub source_digest: [u8; 32],
    pub factor_digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltReceiptV1 {
    pub quote: SparseLltQuoteV1,
    pub progress: LltProgressV1,
}
#[allow(dead_code)] // numeric source/plan authority and factors retained for next solve lane
struct FactorInner {
    desc: SparseLltDescriptorV1,
    plan: SparseSymbolicPlanV1,
    source: Handle,
    values: Vec<f64>,
}
#[derive(Clone)]
pub struct SparseLltFactorV1(Arc<FactorInner>);
impl std::fmt::Debug for SparseLltFactorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SparseLltFactorV1")
            .field("descriptor", &self.0.desc)
            .finish()
    }
}
impl SparseLltFactorV1 {
    pub fn descriptor(&self) -> SparseLltDescriptorV1 {
        self.0.desc
    }
    #[cfg(test)]
    #[allow(dead_code)]
    pub(super) fn factor_values(&self) -> &[f64] {
        &self.0.values
    }
    #[cfg(test)]
    #[allow(dead_code)]
    pub(super) fn retained_authorities(&self) -> (&SparseSymbolicPlanV1, &Handle) {
        (&self.0.plan, &self.0.source)
    }
}
type S<T> = Result<T, SparseLltErrorV1>;
type G = LltWorkGroupV1;
type Ph = LltPhaseV1;
type Res = LltResourceV1;
type Kind = LltEventKindV1;
type Alloc = LltAllocationV1;
type Probe<'a> = dyn FnMut(LltEventV1, &LltProgressV1) -> bool + 'a;
fn word(i: usize) -> Co {
    Co {
        word: Some(i as u64),
        ..Co::default()
    }
}
fn original_col(j: usize) -> Co {
    Co {
        original_col: Some(j as u64),
        ..Co::default()
    }
}
fn original_slot(j: usize, s: usize) -> Co {
    Co {
        original_col: Some(j as u64),
        original_slot: Some(s as u64),
        ..Co::default()
    }
}
fn col(j: usize) -> Co {
    Co {
        col: Some(j as u64),
        ..Co::default()
    }
}
fn target(j: usize, s: usize) -> Co {
    Co {
        col: Some(j as u64),
        target_slot: Some(s as u64),
        ..Co::default()
    }
}
struct Meter<'a, 'b> {
    stage: LltStageV1,
    phase: Ph,
    coords: Co,
    group: Option<G>,
    limits: SparseLltLimitsV1,
    progress: LltProgressV1,
    since_last: u64,
    approved_resident: u64,
    probe: &'a mut Probe<'b>,
}
impl<'a, 'b> Meter<'a, 'b> {
    fn new(stage: LltStageV1, limits: SparseLltLimitsV1, probe: &'a mut Probe<'b>) -> Self {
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
    fn err(&self, code: &'static str) -> SparseLltErrorV1 {
        SparseLltErrorV1 {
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
            operation: None,
            raw_word: None,
            mirror_raw_word: None,
            original_raw_word: None,
            expected: None,
            actual: None,
            progress: self.progress,
        }
    }
    fn arithmetic(&self, op: &'static str, raw: u64) -> SparseLltErrorV1 {
        let mut e = self.err("R_A04_SPLLT_ARITHMETIC_NONFINITE");
        e.operation = Some(op);
        e.raw_word = Some(raw);
        e
    }
    fn guard(&self, code: &'static str, op: &'static str, raw: u64) -> SparseLltErrorV1 {
        let mut e = self.err(code);
        e.operation = Some(op);
        e.raw_word = Some(raw);
        e
    }
    fn mismatch(&self, expected: u64, actual: u64) -> SparseLltErrorV1 {
        let mut e = self.err("R_A04_SPLLT_PATTERN_MISMATCH");
        e.expected = Some(expected);
        e.actual = Some(actual);
        e
    }
    fn overflow(&self) -> SparseLltErrorV1 {
        self.err("R_A04_SPLLT_RESOURCE_OVERFLOW")
    }
    fn identity(&self) -> SparseLltErrorV1 {
        self.err("R_A04_SPLLT_IDENTITY")
    }
    fn resource(
        &self,
        code: &'static str,
        r: Res,
        need: u64,
        cap: u64,
        delta: Option<u64>,
    ) -> SparseLltErrorV1 {
        let mut e = self.err(code);
        e.resource = Some(r);
        e.need = Some(need);
        e.cap = Some(cap);
        e.requested_delta = delta;
        e
    }
    fn work_limit(&self, need: u64, delta: u64) -> SparseLltErrorV1 {
        self.resource(
            "R_A04_SPLLT_WORK_LIMIT",
            Res::Work,
            need,
            self.limits.work,
            Some(delta),
        )
    }
    fn admit_capacity(&self, need: u64) -> S<()> {
        if need > self.limits.resident_bytes {
            return Err(self.resource(
                "R_A04_SPLLT_RESIDENT_LIMIT",
                Res::Resident,
                need,
                self.limits.resident_bytes,
                None,
            ));
        }
        let payload = need.checked_add(META).ok_or_else(|| self.overflow())?;
        if payload > self.limits.payload_bytes {
            return Err(self.resource(
                "R_A04_SPLLT_PAYLOAD_LIMIT",
                Res::Payload,
                payload,
                self.limits.payload_bytes,
                None,
            ));
        }
        Ok(())
    }
    fn entry(&mut self) -> S<()> {
        let event = LltEventV1 {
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
        let event = LltEventV1 {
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
                ReserveError::Alloc => "R_A04_SPLLT_ALLOC",
                ReserveError::Capacity => "R_A04_SPLLT_CAPACITY",
            })
        })?;
        let actual = (v.capacity() as u64)
            .checked_mul(std::mem::size_of::<T>() as u64)
            .ok_or_else(|| self.overflow())?;
        if actual != bytes {
            return Err(self.err("R_A04_SPLLT_CAPACITY"));
        }
        self.progress.actual_capacity_bytes = Some(actual);
        match which {
            Alloc::Values => self.progress.packed_capacity_bytes = actual,
            Alloc::Dot => self.progress.dot_capacity_bytes = actual,
            Alloc::Mark => self.progress.mark_capacity_bytes = actual,
        }
        self.progress.successful_reserves += 1;
        self.progress.current_resident_bytes = next;
        self.progress.peak_resident_bytes = self.progress.peak_resident_bytes.max(next);
        Ok(v)
    }
    fn release<T>(&mut self, v: Vec<T>) -> S<()> {
        self.charge(G::Release, Co::default())?;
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
struct Binding<'a> {
    plan: NumericPlanBorrowV1<'a>,
    ptr: &'a [u64],
    rows: &'a [u64],
    raw: &'a [u8],
    quote: SparseLltQuoteV1,
}
impl Binding<'_> {
    fn range(&self, j: usize) -> std::ops::Range<usize> {
        self.ptr[j] as usize..self.ptr[j + 1] as usize
    }
}
fn checked_add(c: &Meter<'_, '_>, a: u64, b: u64) -> S<u64> {
    a.checked_add(b).ok_or_else(|| c.overflow())
}
fn checked_mul(c: &Meter<'_, '_>, a: u64, b: u64) -> S<u64> {
    a.checked_mul(b).ok_or_else(|| c.overflow())
}
fn checked_sum(c: &Meter<'_, '_>, a: &[u64]) -> S<u64> {
    a.iter().try_fold(0, |a, &b| checked_add(c, a, b))
}
fn quote(c: &Meter<'_, '_>, plan: &NumericPlanBorrowV1<'_>, s: u64) -> S<SparseLltQuoteV1> {
    let desc = plan.desc;
    let (n, m, f, u) = (desc.n, desc.m, desc.f, desc.u);
    let (h, d) = ((m - n) / 2, f - n);
    let p = desc.retained_plan_bytes;
    let packed = checked_mul(c, 8, f)?;
    let dot = checked_mul(c, 8, n)?;
    let mark = checked_mul(c, 4, n)?;
    let retained = checked_sum(c, &[s, p, packed])?;
    let b = checked_sum(c, &[retained, dot, mark])?;
    let payload = checked_add(c, b, META)?;
    let mut q = SparseLltQuoteV1 {
        n,
        m,
        f,
        u,
        h,
        d,
        source_owner_bytes: s,
        plan_owner_bytes: p,
        packed_bytes: packed,
        dot_bytes: dot,
        mark_bytes: mark,
        retained_factor_bytes: retained,
        metadata_bytes: META,
        resident_bytes: b,
        payload_bytes: payload,
        response_bytes: 0,
        hard_limits: Default::default(),
        order: desc.order,
        open_metadata: 1024,
        final_metadata: 1024,
        rebind_ptr: checked_mul(c, 4, n + 1)?,
        rebind_row: checked_mul(c, 4, m)?,
        raw_word: checked_mul(c, 4, m)?,
        original_sym_col: checked_mul(c, 4, n)?,
        original_entry: checked_mul(c, 8, m)?,
        mirror_setup: checked_mul(c, 6, h)?,
        mirror_value_compare: checked_mul(c, 6, h)?,
        source_hash_header_bytes: 76,
        source_hash_bytes: checked_add(c, 76, checked_mul(c, 8, m)?)?,
        source_hash_blocks: 0,
        source_hash_work: 0,
        alloc: 3 * 64,
        init_value: checked_mul(c, 2, f)?,
        init_dot: checked_mul(c, 2, n)?,
        init_mark: checked_mul(c, 2, n)?,
        factor_col: checked_mul(c, 4, n)?,
        slot_prepare: checked_mul(c, 8, f)?,
        source_map: checked_mul(c, 5, m)?,
        normalize_scatter: checked_mul(c, 12, h + n)?,
        incident_entry: checked_mul(c, 8, d)?,
        update: checked_mul(c, 12, u)?,
        final_cell: checked_mul(c, 8, f)?,
        diag_guard_sqrt: checked_mul(c, 12, n)?,
        offdiag_divide: checked_mul(c, 6, d)?,
        release: 2 * 64,
        factor_hash_header_bytes: 140,
        factor_hash_bytes: checked_add(c, 140, checked_mul(c, 8, f)?)?,
        factor_hash_blocks: 0,
        factor_hash_encode_work: checked_mul(c, 2, f)?,
        factor_hash_work: 0,
        fixed_nonpoll_work: 0,
        mirror_compare_min_steps: h,
        mirror_compare_max_steps: checked_mul(c, h, u64::from(u64::BITS - n.leading_zeros()))?,
        explicit_polls: 14,
        meter_polls_upper_bound: 0,
        work_floor: 0,
        work_upper_bound: 0,
    };
    q.source_hash_blocks = checked_add(c, q.source_hash_bytes, 9)?.div_ceil(64);
    q.factor_hash_blocks = checked_add(c, q.factor_hash_bytes, 9)?.div_ceil(64);
    q.source_hash_work = checked_sum(
        c,
        &[
            q.source_hash_header_bytes,
            q.source_hash_bytes,
            checked_mul(c, 64, q.source_hash_blocks)?,
        ],
    )?;
    q.factor_hash_work = checked_sum(
        c,
        &[
            q.factor_hash_header_bytes,
            q.factor_hash_bytes,
            checked_mul(c, 64, q.factor_hash_blocks)?,
            q.factor_hash_encode_work,
        ],
    )?;
    q.fixed_nonpoll_work = checked_sum(
        c,
        &[
            q.open_metadata,
            q.final_metadata,
            q.rebind_ptr,
            q.rebind_row,
            q.raw_word,
            q.original_sym_col,
            q.original_entry,
            q.mirror_setup,
            q.mirror_value_compare,
            q.source_hash_work,
            q.factor_hash_work,
            q.alloc,
            q.init_value,
            q.init_dot,
            q.init_mark,
            q.factor_col,
            q.slot_prepare,
            q.source_map,
            q.normalize_scatter,
            q.incident_entry,
            q.update,
            q.final_cell,
            q.diag_guard_sqrt,
            q.offdiag_divide,
            q.release,
        ],
    )?;
    q.work_floor = checked_sum(
        c,
        &[
            q.fixed_nonpoll_work,
            checked_mul(c, 4, q.mirror_compare_min_steps)?,
            q.explicit_polls,
        ],
    )?;
    let upper_nonpoll = checked_add(
        c,
        q.fixed_nonpoll_work,
        checked_mul(c, 4, q.mirror_compare_max_steps)?,
    )?;
    q.meter_polls_upper_bound = upper_nonpoll
        .checked_sub(2048)
        .ok_or_else(|| c.identity())?
        / 129;
    q.work_upper_bound = checked_sum(
        c,
        &[upper_nonpoll, q.explicit_polls, q.meter_polls_upper_bound],
    )?;
    Ok(q)
}
fn plan_identity(c: &Meter<'_, '_>, p: &NumericPlanBorrowV1<'_>) -> S<()> {
    let x = p.desc;
    let (n, m, f, u) = (x.n, x.m, x.f, x.u);
    if x.algorithm != SYMBOLIC_ALGORITHM
        || x.pattern_kind != PATTERN_KIND
        || n == 0
        || n > 100000
        || m < n
        || m > 300000
        || m > n * n
        || (m - n) % 2 != 0
        || f < n + (m - n) / 2
        || f > 300000
    {
        return Err(c.identity());
    }
    let d = f - n;
    if u < d || u > checked_mul(c, d, d + 1)? / 2 {
        return Err(c.identity());
    }
    let lens = [
        p.source_ptr.len(),
        p.source_rows.len(),
        p.p.len(),
        p.q.len(),
        p.lptr.len(),
        p.lrows.len(),
        p.incident_ptr.len(),
        p.incident_pairs.len(),
    ];
    let expected = [n + 1, m, n, n, n + 1, f, n + 1, d];
    for i in 0..8 {
        let bytes = checked_mul(c, expected[i], if i == 7 { 8 } else { 4 })?;
        if lens[i] as u64 != expected[i] || p.capacity_bytes[i] != bytes {
            return Err(c.identity());
        }
    }
    let total = checked_sum(c, &p.capacity_bytes)?;
    let formula = checked_mul(c, 4, checked_sum(c, &[3 * n, 3, m, 3 * f])?)?;
    if total != x.retained_plan_bytes || total != formula {
        return Err(c.identity());
    }
    Ok(())
}
fn metadata<'a>(
    a: &'a Handle,
    plan: &'a SparseSymbolicPlanV1,
    c: &mut Meter<'_, '_>,
) -> S<Binding<'a>> {
    let Value::SparseCsc(s) = a.0.as_ref() else {
        return Err(c.err("R_A04_SPLLT_TYPE"));
    };
    let sh = s.shape();
    let [n, nc] = sh.axes() else {
        return Err(c.err("R_A04_SPLLT_SHAPE"));
    };
    let n = *n;
    if n == 0 || n != *nc || n > 100000 {
        return Err(c.err("R_A04_SPLLT_SHAPE"));
    }
    let (ptr, rows, raw) = s.native_buffers();
    let m = u64::try_from(rows.len()).map_err(|_| c.overflow())?;
    let expected = csc_quote(sh, m, Policy::default()).map_err(|_| c.err("R_A04_SPLLT_LAYOUT"))?;
    let actual = s.native_capacities();
    let rb = checked_mul(c, 8, m)?;
    let pb = checked_mul(c, 8, n + 1)?;
    if s.quote() != expected
        || !s.finite_policy()
        || ptr.len() as u64 != n + 1
        || raw.len() as u64 != rb
        || actual[0] < pb
        || actual[1] < rb
        || actual[2] < rb
    {
        return Err(c.err("R_A04_SPLLT_LAYOUT"));
    }
    let owner = checked_sum(c, &actual)?;
    let p = plan.numeric_authority();
    plan_identity(c, &p)?;
    if n != p.desc.n {
        return Err(c.err("R_A04_SPLLT_SHAPE"));
    }
    if m != p.desc.m {
        return Err(c.mismatch(p.desc.m, m));
    }
    if ptr[0] != 0 {
        c.coords = word(0);
        return Err(c.mismatch(0, ptr[0]));
    }
    if ptr[n as usize] != m {
        c.coords = word(n as usize);
        return Err(c.mismatch(m, ptr[n as usize]));
    }
    let quote = quote(c, &p, owner)?;
    Ok(Binding {
        plan: p,
        ptr,
        rows,
        raw,
        quote,
    })
}
fn hard(c: &Meter<'_, '_>) -> S<()> {
    let h = SparseLltLimitsV1::default();
    let l = c.limits;
    for (r, need, cap) in [
        (Res::Resident, l.resident_bytes, h.resident_bytes),
        (Res::Work, l.work, h.work),
        (Res::Payload, l.payload_bytes, h.payload_bytes),
    ] {
        if need > cap {
            return Err(c.resource("R_A04_SPLLT_CAPABILITY", r, need, cap, None));
        }
    }
    Ok(())
}
fn admit(c: &Meter<'_, '_>, q: &SparseLltQuoteV1) -> S<()> {
    c.admit_capacity(q.resident_bytes)?;
    if q.work_floor > c.limits.work {
        return Err(c.work_limit(q.work_floor, q.work_floor));
    }
    Ok(())
}
pub fn factor_quote(plan: &SparseSymbolicPlanV1, a: &Handle) -> S<SparseLltQuoteV1> {
    let mut probe = |_: LltEventV1, _: &LltProgressV1| false;
    let mut c = Meter::new(LltStageV1::Quote, Default::default(), &mut probe);
    c.phase = Ph::Admission;
    let b = metadata(a, plan, &mut c)?;
    admit(&c, &b.quote)?;
    Ok(b.quote)
}
fn raw_word(raw: &[u8], i: usize) -> u64 {
    // Exact metadata established len=8M and all slot bounds before access.
    u64::from_le_bytes(raw.as_chunks::<8>().0[i])
}
fn rebind(b: &Binding<'_>, c: &mut Meter<'_, '_>) -> S<()> {
    c.begin(Ph::RebindPointers)?;
    for i in 0..b.ptr.len() {
        c.charge(G::RebindPtr, word(i))?;
        let (expected, actual) = (u64::from(b.plan.source_ptr[i]), b.ptr[i]);
        if actual != expected {
            return Err(c.mismatch(expected, actual));
        }
        c.progress.rebind_ptr_completed += 1;
    }
    c.begin(Ph::RebindRows)?;
    for i in 0..b.rows.len() {
        c.charge(
            G::RebindRow,
            Co {
                original_slot: Some(i as u64),
                ..Co::default()
            },
        )?;
        let (expected, actual) = (u64::from(b.plan.source_rows[i]), b.rows[i]);
        if actual != expected {
            return Err(c.mismatch(expected, actual));
        }
        c.progress.rebind_row_completed += 1;
    }
    c.begin(Ph::Raw)?;
    for i in 0..b.rows.len() {
        c.charge(
            G::RawWord,
            Co {
                original_slot: Some(i as u64),
                ..Co::default()
            },
        )?;
        let bits = raw_word(b.raw, i);
        let v = f64::from_bits(bits);
        if !v.is_finite() {
            return Err(c.guard("R_A04_SPLLT_NONFINITE", "source_nonfinite", bits));
        }
        if v == 0.0 {
            return Err(c.guard("R_A04_SPLLT_EXPLICIT_ZERO", "source_explicit_zero", bits));
        }
        c.progress.raw_words_checked += 1;
    }
    Ok(())
}
fn original_symmetry(b: &Binding<'_>, c: &mut Meter<'_, '_>) -> S<(f64, f64)> {
    let n = b.quote.n as usize;
    let mut scale = 0.0_f64;
    c.begin(Ph::OriginalSymmetry)?;
    for j in 0..n {
        c.charge(G::OriginalSymCol, original_col(j))?;
        for s in b.range(j) {
            let mut coords = original_slot(j, s);
            c.charge(G::OriginalEntry, coords)?;
            let i = b.rows[s] as usize;
            let bits = raw_word(b.raw, s);
            let v = f64::from_bits(bits);
            coords.original_row = Some(i as u64);
            c.coords = coords;
            if i == j {
                if v <= 0.0 {
                    return Err(c.guard(
                        "R_A04_SPLLT_DIAGONAL_NONPOSITIVE",
                        "original_diagonal_nonpositive",
                        bits,
                    ));
                }
                c.progress.original_diagonals_checked += 1;
            } else if i > j {
                c.charge(G::MirrorSetup, coords)?;
                let r = b.range(i);
                let (mut lo, mut hi) = (r.start, r.end);
                let mut found = None;
                while lo < hi {
                    c.charge(G::MirrorCompare, coords)?;
                    let mid = lo + (hi - lo) / 2;
                    let row = b.rows[mid];
                    c.progress.mirror_steps += 1;
                    if row == j as u64 {
                        found = Some(mid);
                        break;
                    }
                    if row < j as u64 {
                        lo = mid + 1
                    } else {
                        hi = mid
                    }
                }
                c.charge(G::MirrorValueCompare, coords)?;
                let s = found.ok_or_else(|| c.identity())?;
                c.coords.mirror_slot = Some(s as u64);
                let mirror = raw_word(b.raw, s);
                if bits != mirror {
                    let mut e = c.guard(
                        "R_A04_SPLLT_NOT_SYMMETRIC",
                        "original_pair_not_symmetric",
                        bits,
                    );
                    e.mirror_raw_word = Some(mirror);
                    return Err(e);
                }
                c.progress.mirror_comparisons_completed += 1;
            }
            scale = scale.max(v.abs());
            c.progress.scale_words_completed += 1;
        }
    }
    let threshold = (32.0 * f64::EPSILON) * n as f64;
    if !scale.is_finite() || scale <= 0.0 || !threshold.is_finite() || threshold <= 0.0 {
        return Err(c.identity());
    }
    c.progress.scale_bits = Some(scale.to_bits());
    c.progress.threshold_bits = Some(threshold.to_bits());
    Ok((scale, threshold))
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
    fn factor_words(&mut self, c: &mut Meter<'_, '_>, v: &[f64]) -> S<()> {
        let mut buf = [0u8; 64];
        for start in (0..v.len()).step_by(8) {
            let end = (start + 8).min(v.len());
            let k = end - start;
            for i in start..end {
                c.charge(G::HashEncodeWord, word(i))?;
                let offset = (i - start) * 8;
                buf[offset..offset + 8].copy_from_slice(&v[i].to_bits().to_le_bytes());
            }
            self.feed(c, &buf[..8 * k])?;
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
fn hash_source(b: &Binding<'_>, c: &mut Meter<'_, '_>) -> S<[u8; 32]> {
    c.begin(Ph::HashSource)?;
    let mut h = HashStream::new();
    const DOMAIN: &[u8] = b"nv-sparse-llt-source-f64-v1\0";
    let (n, m) = (b.quote.n, b.quote.m);
    h.header(c, 76, |i| {
        if i < DOMAIN.len() {
            return DOMAIN[i];
        }
        let i = i - DOMAIN.len();
        if i < 8 {
            return n.to_le_bytes()[i];
        }
        if i < 16 {
            return m.to_le_bytes()[i - 8];
        }
        b.plan.desc.pattern_digest[i - 16]
    })?;
    for block in b.raw.chunks(64) {
        h.feed(c, block)?
    }
    h.finish(c, b.quote.source_hash_bytes)
}
fn hash_factor(
    values: &[f64],
    d: &SparseLltDescriptorV1,
    c: &mut Meter<'_, '_>,
    expected: u64,
) -> S<[u8; 32]> {
    c.begin(Ph::HashFactor)?;
    let mut h = HashStream::new();
    const DOMAIN: &[u8] = b"nv-sparse-llt-factor-ord-v1\0";
    h.header(c, 140, |i| {
        if i < DOMAIN.len() {
            return DOMAIN[i];
        }
        let i = i - DOMAIN.len();
        let shape = [d.n, d.m, d.f, d.u];
        if i < 32 {
            return shape[i / 8].to_le_bytes()[i % 8];
        }
        if i < 64 {
            return d.plan_digest[i - 32];
        }
        if i < 96 {
            return d.source_digest[i - 64];
        }
        if i < 104 {
            return d.scale_bits.to_le_bytes()[i - 96];
        }
        d.threshold_bits.to_le_bytes()[i - 104]
    })?;
    h.factor_words(c, values)?;
    h.finish(c, expected)
}
fn lrange(p: &NumericPlanBorrowV1<'_>, j: usize) -> std::ops::Range<usize> {
    p.lptr[j] as usize..p.lptr[j + 1] as usize
}
fn target_slot(
    p: &NumericPlanBorrowV1<'_>,
    marks: &[u32],
    row: usize,
    lo: usize,
    hi: usize,
    c: &Meter<'_, '_>,
) -> S<usize> {
    if row >= marks.len() {
        return Err(c.identity());
    }
    let s = marks[row] as usize;
    if s < lo || s >= hi || s >= p.lrows.len() || p.lrows[s] as usize != row {
        return Err(c.identity());
    }
    Ok(s)
}
fn finite(v: f64, c: &Meter<'_, '_>, op: &'static str) -> S<f64> {
    if !v.is_finite() {
        Err(c.arithmetic(op, v.to_bits()))
    } else {
        Ok(v)
    }
}
fn complete_counts(p: &LltProgressV1, q: &SparseLltQuoteV1) -> bool {
    p.init_values == q.f
        && p.init_dot == q.n
        && p.init_mark == q.n
        && p.slots_prepared == q.f
        && p.source_maps_completed == q.m
        && p.normalization_attempts == q.h + q.n
        && p.normalization_completed == q.h + q.n
        && p.incident_reads_completed == q.d
        && p.product_attempts == q.u
        && p.products_completed == q.u
        && p.dot_add_attempts == q.u
        && p.dot_adds_completed == q.u
        && p.updates_completed == q.u
        && p.subtract_attempts == q.f
        && p.subtracts_completed == q.f
        && p.diagonal_checks == q.n
        && p.ratio_attempts == q.n
        && p.ratios_completed == q.n
        && p.sqrt_attempts == q.n
        && p.sqrts_completed == q.n
        && p.pivots_completed == q.n
        && p.divide_attempts == q.d
        && p.divides_completed == q.d
        && p.slots_written == q.f
        && p.columns_completed == q.n
}
fn numeric(b: &Binding<'_>, scale: f64, eps: f64, c: &mut Meter<'_, '_>) -> S<Vec<f64>> {
    let p = &b.plan;
    let n = b.quote.n as usize;
    let f = b.quote.f as usize;
    c.begin(Ph::Numeric)?;
    let mut values = c.alloc::<f64>(Alloc::Values, f)?;
    for i in 0..f {
        c.charge(G::InitValue, word(i))?;
        values.push(0.0);
        c.progress.init_values += 1
    }
    let mut dot = c.alloc::<f64>(Alloc::Dot, n)?;
    for i in 0..n {
        c.charge(G::InitDot, word(i))?;
        dot.push(0.0);
        c.progress.init_dot += 1
    }
    let mut mark = c.alloc::<u32>(Alloc::Mark, n)?;
    for i in 0..n {
        c.charge(G::InitMark, word(i))?;
        mark.push(SENT);
        c.progress.init_mark += 1
    }
    for j in 0..n {
        c.charge(G::FactorCol, col(j))?;
        let r = lrange(p, j);
        let (lo, hi) = (r.start, r.end);
        let old = p.p[j] as usize;
        if lo >= hi || hi > f || old >= n {
            return Err(c.identity());
        }
        for s in lo..hi {
            c.charge(G::SlotPrepare, target(j, s))?;
            let i = p.lrows[s] as usize;
            c.coords.row = Some(i as u64);
            if i < j || i >= n || (s == lo && i != j) {
                return Err(c.identity());
            }
            mark[i] = s as u32;
            dot[i] = 0.0;
            c.progress.slots_prepared += 1;
        }
        for s in b.range(old) {
            let mut coords = Co {
                col: Some(j as u64),
                original_col: Some(old as u64),
                original_slot: Some(s as u64),
                ..Co::default()
            };
            c.charge(G::SourceMap, coords)?;
            let oldrow = b.rows[s] as usize;
            if oldrow >= n {
                return Err(c.identity());
            }
            let i = p.q[oldrow] as usize;
            if i >= n {
                return Err(c.identity());
            }
            coords.row = Some(i as u64);
            coords.original_row = Some(oldrow as u64);
            c.progress.source_maps_completed += 1;
            if i < j {
                continue;
            }
            c.charge(G::NormalizeScatter, coords)?;
            let dst = target_slot(p, &mark, i, lo, hi, c)?;
            c.coords.target_slot = Some(dst as u64);
            if values[dst].to_bits() != 0 {
                return Err(c.identity());
            }
            let bits = raw_word(b.raw, s);
            let v = f64::from_bits(bits);
            c.progress.normalization_attempts += 1;
            let z = normalize(v, scale).map_err(|err| {
                let mut e = match err {
                    NormError::Erasure(raw) => c.guard(
                        "R_A04_SPLLT_NORMALIZATION_ERASURE",
                        "normalize_erasure",
                        raw,
                    ),
                    NormError::NonFinite(raw) => c.arithmetic("normalize_nonfinite", raw),
                };
                e.original_raw_word = Some(bits);
                e
            })?;
            values[dst] = z;
            c.progress.normalization_completed += 1;
        }
        let (ia, ib) = (p.incident_ptr[j] as usize, p.incident_ptr[j + 1] as usize);
        if ia > ib || ib > p.incident_pairs.len() {
            return Err(c.identity());
        }
        let mut previous = None;
        for ix in ia..ib {
            // No prefetch of the prior pair before its metered entry.
            c.charge(
                G::IncidentEntry,
                Co {
                    col: Some(j as u64),
                    row: Some(j as u64),
                    word: Some(ix as u64),
                    ..Co::default()
                },
            )?;
            let [k, s] = p.incident_pairs[ix];
            let (k, s) = (k as usize, s as usize);
            c.coords.prior_col = Some(k as u64);
            c.coords.prior_slot = Some(s as u64);
            if k >= j || previous.is_some_and(|x| x >= k) {
                return Err(c.identity());
            }
            previous = Some(k);
            let r = lrange(p, k);
            if s <= r.start || s >= r.end || r.end > f || p.lrows[s] as usize != j {
                return Err(c.identity());
            }
            let lj = values[s];
            if !lj.is_finite() {
                return Err(c.identity());
            }
            c.progress.incident_reads_completed += 1;
            for t in s..r.end {
                let coords = Co {
                    col: Some(j as u64),
                    prior_col: Some(k as u64),
                    prior_slot: Some(t as u64),
                    ..Co::default()
                };
                c.charge(G::Update, coords)?;
                let i = p.lrows[t] as usize;
                c.coords.row = Some(i as u64);
                if i < j {
                    return Err(c.identity());
                }
                let dst = target_slot(p, &mark, i, lo, hi, c)?;
                c.coords.target_slot = Some(dst as u64);
                c.progress.product_attempts += 1;
                let product = finite(values[t] * lj, c, "dot_product")?;
                c.progress.products_completed += 1;
                c.progress.dot_add_attempts += 1;
                let sum = finite(dot[i] + product, c, "dot_add")?;
                c.progress.dot_adds_completed += 1;
                dot[i] = sum;
                c.progress.updates_completed += 1;
            }
        }
        let mut cached_diag = 0.0_f64;
        for s in lo..hi {
            c.charge(G::FinalCell, target(j, s))?;
            let i = p.lrows[s] as usize;
            c.coords.row = Some(i as u64);
            if target_slot(p, &mark, i, lo, hi, c)? != s {
                return Err(c.identity());
            }
            let original = values[s];
            let sum = dot[i];
            c.progress.subtract_attempts += 1;
            let d = finite(original - sum, c, "cell_subtract")?;
            c.progress.subtracts_completed += 1;
            let coords = c.coords;
            let z = if s == lo {
                c.charge(G::DiagGuardSqrt, coords)?;
                c.progress.diagonal_checks += 1;
                if d <= 0.0 {
                    return Err(c.guard(
                        "R_A04_SPLLT_NOT_SPD",
                        "schur_diag_nonpositive",
                        d.to_bits(),
                    ));
                }
                let denom = original.abs().max(sum);
                if !denom.is_finite() || denom <= 0.0 {
                    return Err(c.identity());
                }
                c.progress.ratio_attempts += 1;
                let ratio = finite(d / denom, c, "diag_ratio")?;
                c.progress.ratios_completed += 1;
                if ratio <= eps {
                    return Err(c.guard(
                        "R_A04_SPLLT_NEAR_PIVOT",
                        "diag_ratio_le_threshold",
                        ratio.to_bits(),
                    ));
                }
                c.progress.sqrt_attempts += 1;
                let z = finite(d.sqrt(), c, "diag_sqrt")?;
                c.progress.sqrts_completed += 1;
                if z <= 0.0 {
                    return Err(c.identity());
                }
                cached_diag = z;
                c.progress.pivots_completed += 1;
                z
            } else {
                c.charge(G::OffdiagDivide, coords)?;
                c.progress.divide_attempts += 1;
                let z = finite(d / cached_diag, c, "offdiag_divide")?;
                c.progress.divides_completed += 1;
                z
            };
            values[s] = z;
            c.progress.slots_written += 1;
        }
        c.progress.columns_completed += 1;
    }
    if !complete_counts(&c.progress, &b.quote)
        || values.len() != f
        || values.capacity() != f
        || dot.capacity() != n
        || mark.capacity() != n
    {
        return Err(c.identity());
    }
    c.release(dot)?;
    c.release(mark)?;
    Ok(values)
}
struct PreparedFactor {
    quote: SparseLltQuoteV1,
    desc: SparseLltDescriptorV1,
    values: Vec<f64>,
}
fn prepare_final(
    b: Binding<'_>,
    values: Vec<f64>,
    mut desc: SparseLltDescriptorV1,
    c: &mut Meter<'_, '_>,
) -> S<PreparedFactor> {
    let q = &b.quote;
    desc.factor_digest = hash_factor(&values, &desc, c, q.factor_hash_bytes)?;
    c.phase(Ph::BeforePublish, Kind::BeforePublish)?;
    c.charge(G::FinalMetadata, Co::default())?;
    let p = &c.progress;
    if !complete_counts(p, q)
        || values.len() as u64 != q.f
        || values.capacity() as u64 != q.f
        || p.rebind_ptr_completed != q.n + 1
        || p.rebind_row_completed != q.m
        || p.raw_words_checked != q.m
        || p.scale_words_completed != q.m
        || p.original_diagonals_checked != q.n
        || p.mirror_comparisons_completed != q.h
        || p.mirror_steps < q.mirror_compare_min_steps
        || p.mirror_steps > q.mirror_compare_max_steps
        || p.hash_header_bytes != q.source_hash_header_bytes + q.factor_hash_header_bytes
        || p.hash_feed_bytes != q.source_hash_bytes + q.factor_hash_bytes
        || p.hash_compression_blocks != q.source_hash_blocks + q.factor_hash_blocks
        || p.group_count(G::HashEncodeWord) != q.f
        || p.reserve_requests != 3
        || p.successful_reserves != 3
        || p.scratch_drops != 2
        || p.packed_capacity_bytes != q.packed_bytes
        || p.dot_capacity_bytes != q.dot_bytes
        || p.mark_capacity_bytes != q.mark_bytes
        || p.current_resident_bytes != q.retained_factor_bytes
        || p.peak_resident_bytes != q.resident_bytes
        || p.scale_bits != Some(desc.scale_bits)
        || p.threshold_bits != Some(desc.threshold_bits)
    {
        return Err(c.identity());
    }
    // Work bound includes the final Commit callback credit, not a prediction of
    // dynamic progress. No callback or ledger entries are invented by this check.
    let final_work = p.work.checked_add(1).ok_or_else(|| c.overflow())?;
    if final_work < q.work_floor || final_work > q.work_upper_bound {
        return Err(c.identity());
    }
    // Consume the binding here; its borrowed array descriptors are no longer
    // needed when the already validated result moves to publication.
    let Binding { quote, .. } = b;
    Ok(PreparedFactor {
        quote,
        desc,
        values,
    })
}
fn publish(
    plan: &SparseSymbolicPlanV1,
    a: &Handle,
    prepared: PreparedFactor,
    c: &mut Meter<'_, '_>,
) -> S<(SparseLltFactorV1, SparseLltReceiptV1)> {
    // Destructure into the two pending result roles; temporary quote, descriptor
    // and values bindings end before the actual Commit callback.
    let (pending, mut receipt) = {
        let PreparedFactor {
            quote,
            desc,
            values,
        } = prepared;
        let pending = SparseLltFactorV1(Arc::new(FactorInner {
            desc,
            plan: plan.clone(),
            source: a.clone(),
            values,
        }));
        let receipt = SparseLltReceiptV1 {
            quote,
            progress: c.progress,
        };
        (pending, receipt)
    };
    c.phase(Ph::Commit, Kind::Commit)?;
    receipt.progress = c.progress;
    Ok((pending, receipt))
}
pub fn factor(
    plan: &SparseSymbolicPlanV1,
    a: &Handle,
    limits: SparseLltLimitsV1,
    cancel: &AtomicBool,
) -> S<(SparseLltFactorV1, SparseLltReceiptV1)> {
    factor_with_probe(plan, a, limits, &mut |_, _| cancel.load(Ordering::Acquire))
}
pub(super) fn factor_with_probe(
    plan: &SparseSymbolicPlanV1,
    a: &Handle,
    l: SparseLltLimitsV1,
    probe: &mut Probe<'_>,
) -> S<(SparseLltFactorV1, SparseLltReceiptV1)> {
    let mut c = Meter::new(LltStageV1::Factor, l, probe);
    c.entry()?;
    c.phase = Ph::Admission;
    hard(&c)?;
    let b = metadata(a, plan, &mut c)?;
    c.progress.source_owner_bytes = b.quote.source_owner_bytes;
    c.progress.plan_owner_bytes = b.quote.plan_owner_bytes;
    c.progress.current_resident_bytes = b
        .quote
        .source_owner_bytes
        .checked_add(b.quote.plan_owner_bytes)
        .ok_or_else(|| c.overflow())?;
    c.progress.peak_resident_bytes = c.progress.current_resident_bytes;
    admit(&c, &b.quote)?;
    c.approved_resident = b.quote.resident_bytes;
    c.open()?;
    c.poll(Kind::Admitted, Co::default())?;
    rebind(&b, &mut c)?;
    let (scale, eps) = original_symmetry(&b, &mut c)?;
    let source_digest = hash_source(&b, &mut c)?;
    let values = numeric(&b, scale, eps, &mut c)?;
    let q = &b.quote;
    let desc = SparseLltDescriptorV1 {
        algorithm: ALGORITHM,
        profile: PROFILE,
        order: q.order,
        n: q.n,
        m: q.m,
        f: q.f,
        u: q.u,
        scale_bits: scale.to_bits(),
        threshold_bits: eps.to_bits(),
        retained_factor_bytes: q.retained_factor_bytes,
        packed_bytes: q.packed_bytes,
        pattern_digest: b.plan.desc.pattern_digest,
        plan_digest: b.plan.desc.plan_digest,
        source_digest,
        factor_digest: [0; 32],
    };
    let prepared = prepare_final(b, values, desc, &mut c)?;
    publish(plan, a, prepared, &mut c)
}
// Logical role envelopes, not allocator/physical stack measurements. Binding
// includes all source and plan borrow slices and exact quote. Numeric/hash,
// preparation/transfer and pending-commit states have distinct lifetimes.
// This new 01b-only 8192-byte payload surcharge accounts for the larger
// receipts, error snapshots and coordinates; no heap boxing or omitted roles.
use std::mem::size_of;
const META_BOUND: usize = META as usize;
const BASE: usize = size_of::<Meter<'static, 'static>>()
    + size_of::<Binding<'static>>()
    + 2 * size_of::<LltEventV1>()
    + 256;
const PREPARE_ACTIVE: usize = BASE
    + size_of::<SparseLltDescriptorV1>()
    + size_of::<Vec<f64>>()
    + size_of::<HashStream>()
    + 64
    + size_of::<SparseLltErrorV1>();
const TRANSFER: usize = size_of::<Meter<'static, 'static>>()
    + size_of::<PreparedFactor>()
    + size_of::<SparseLltErrorV1>()
    + 2 * size_of::<LltEventV1>()
    + size_of::<&Handle>()
    + size_of::<&SparseSymbolicPlanV1>()
    + 256;
const PUBLICATION: usize = size_of::<Meter<'static, 'static>>()
    + size_of::<FactorInner>()
    + size_of::<SparseLltFactorV1>()
    + size_of::<SparseLltReceiptV1>()
    + size_of::<SparseLltErrorV1>()
    + 2 * size_of::<LltEventV1>()
    + size_of::<&Handle>()
    + size_of::<&SparseSymbolicPlanV1>()
    + 256;
const _: () = assert!(
    BASE + 3 * size_of::<Vec<f64>>() + size_of::<HashStream>() + 64 + size_of::<SparseLltErrorV1>()
        <= META_BOUND
);
const _: () = assert!(
    size_of::<Meter<'static, 'static>>()
        + size_of::<NumericPlanBorrowV1<'static>>()
        + 3 * size_of::<&[u64]>()
        + size_of::<SparseLltQuoteV1>()
        + size_of::<SparseLltErrorV1>()
        + 256
        <= META_BOUND
);
const _: () = assert!(PREPARE_ACTIVE <= META_BOUND);
const _: () = assert!(TRANSFER <= META_BOUND);
const _: () = assert!(PUBLICATION <= META_BOUND);

#[cfg(test)]
mod resource_regression_tests;

#[cfg(test)]
#[path = "sparse_llt_v1_public_tests.rs"]
mod public_tests;

#[cfg(feature = "runtime-sparse-llt-solve-experimental")]
pub mod solve;
