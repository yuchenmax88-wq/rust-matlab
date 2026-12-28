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
const SENT: u32 = u32::MAX;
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
struct Input<'a> {
    ptr: &'a [u64],
    rows: &'a [u64],
    raw: &'a [u8],
    order: SparseOrderV1<'a>,
    quote: SymbolicInitialQuoteV1,
}
impl Input<'_> {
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
    c.begin(Ph::Symmetry)?;
    for j in 0..n {
        c.charge(G::SymCol, col(j))?;
        let mut diag = false;
        for s in input.range(j) {
            // The original row is read only inside the paid SymEntry action.
            c.charge(
                G::SymEntry,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let i = input.rows[s] as usize;
            if i == j {
                diag = true;
                continue;
            }
            let coords = co(j, i, s);
            c.charge(G::MirrorSetup, coords)?;
            let range = input.range(i);
            let (mut lo, mut hi) = (range.start, range.end);
            let mut found = false;
            while lo < hi {
                c.charge(G::MirrorCompare, coords)?;
                let mid = lo + (hi - lo) / 2;
                let v = input.rows[mid];
                if v == j as u64 {
                    found = true;
                    break;
                }
                if v < j as u64 { lo = mid + 1 } else { hi = mid }
            }
            c.charge(G::MirrorFinish, coords)?;
            if !found {
                return Err(c.err("R_A04_SPS_PATTERN_ASYMMETRY"));
            }
            c.progress.mirrors_found += 1;
        }
        c.charge(G::DiagFinish, col(j))?;
        if !diag {
            return Err(c.err("R_A04_SPS_MISSING_DIAGONAL"));
        }
        c.progress.diagonals_found += 1;
    }
    Ok(())
}
fn init_words(c: &mut Meter<'_, '_>, v: &mut Vec<u32>, n: usize, value: u32) -> S<()> {
    for i in 0..n {
        c.charge(G::InitWord, word(i))?;
        v.push(value)
    }
    Ok(())
}
fn reset_words(c: &mut Meter<'_, '_>, v: &mut [u32], value: u32) -> S<()> {
    for (i, w) in v.iter_mut().enumerate() {
        c.charge(G::InitWord, word(i))?;
        *w = value
    }
    Ok(())
}
fn permutation(input: &Input<'_>, c: &mut Meter<'_, '_>) -> S<(Vec<u32>, Vec<u32>)> {
    let n = input.quote.n as usize;
    c.begin(Ph::Permutation)?;
    let mut p = c.alloc::<u32>(Alloc::P, n)?;
    let mut q = c.alloc::<u32>(Alloc::Q, n)?;
    init_words(c, &mut q, n, SENT)?;
    for k in 0..n {
        c.charge(G::Perm, word(k))?;
        let old = match input.order {
            SparseOrderV1::Natural => k as u32,
            SparseOrderV1::Provided(v) => v[k],
        };
        if old as usize >= n || q[old as usize] != SENT {
            c.coords.row = Some(old as u64);
            return Err(c.err("R_A04_SPS_PERMUTATION"));
        }
        p.push(old);
        q[old as usize] = k as u32;
        c.progress.permutation_words_written += 1;
    }
    for k in 0..n {
        c.charge(G::PermVerify, word(k))?;
        if q[p[k] as usize] != k as u32 {
            return Err(c.identity());
        }
        c.progress.permutation_words_verified += 1;
    }
    Ok((p, q))
}
fn path_coords(k: usize, i: u32, s: usize) -> Co {
    Co {
        col: Some(k as u64),
        row: (i != SENT).then_some(i as u64),
        slot: Some(s as u64),
        word: None,
    }
}
fn tree(input: &Input<'_>, p: &[u32], q: &[u32], c: &mut Meter<'_, '_>) -> S<Vec<u32>> {
    let n = p.len();
    c.begin(Ph::Tree)?;
    let mut parent = c.alloc::<u32>(Alloc::Parent, n)?;
    let mut ancestor = c.alloc::<u32>(Alloc::Ancestor, n)?;
    init_words(c, &mut parent, n, SENT)?;
    init_words(c, &mut ancestor, n, SENT)?;
    for k in 0..n {
        c.charge(G::TreeCol, col(k))?;
        let old = p[k] as usize;
        for s in input.range(old) {
            c.charge(
                G::TreeMap,
                Co {
                    col: Some(k as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let mut i = q[input.rows[s] as usize];
            if i as usize >= k {
                continue;
            }
            loop {
                let coords = path_coords(k, i, s);
                c.charge(G::TreePathCheck, coords)?;
                if i == SENT || i as usize >= k {
                    break;
                }
                c.charge(G::TreePathStep, coords)?;
                let idx = i as usize;
                let next = ancestor[idx];
                if next != SENT && (next <= i || next as usize > k) {
                    return Err(c.identity());
                }
                ancestor[idx] = k as u32;
                if next == SENT {
                    parent[idx] = k as u32
                }
                i = next;
            }
        }
    }
    for i in 0..n {
        c.charge(G::TreeVerify, word(i))?;
        let par = parent[i];
        if par != SENT && (par as usize <= i || par as usize >= n) {
            return Err(c.identity());
        }
        c.progress.parent_words_verified += 1;
    }
    c.release(ancestor)?;
    Ok(parent)
}
enum ReachMode<'a> {
    Count,
    Emit {
        lptr: &'a [u32],
        lrows: &'a mut [u32],
    },
}
#[allow(clippy::too_many_arguments)] // explicit borrowed symbolic arrays, no ownership wrapper
fn reach(
    input: &Input<'_>,
    p: &[u32],
    q: &[u32],
    parent: &[u32],
    mark: &mut [u32],
    count: &mut [u32],
    mut mode: ReachMode<'_>,
    c: &mut Meter<'_, '_>,
) -> S<()> {
    let n = p.len();
    let (col_group, map_group, check_group, step_group, unique_group) = match mode {
        ReachMode::Count => (
            G::ReachCountCol,
            G::ReachCountMap,
            G::ReachCountCheck,
            G::ReachCountStep,
            G::ReachCountUnique,
        ),
        ReachMode::Emit { .. } => (
            G::ReachEmitCol,
            G::ReachEmitMap,
            G::ReachEmitCheck,
            G::ReachEmitStep,
            G::ReachEmitUnique,
        ),
    };
    for k in 0..n {
        c.charge(col_group, col(k))?;
        let old = p[k] as usize;
        for s in input.range(old) {
            c.charge(
                map_group,
                Co {
                    col: Some(k as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let mut j = q[input.rows[s] as usize];
            if j as usize >= k {
                continue;
            }
            loop {
                let coords = path_coords(k, j, s);
                c.charge(check_group, coords)?;
                if j as usize == k {
                    break;
                }
                if j == SENT || j as usize > k {
                    return Err(c.identity());
                }
                let idx = j as usize;
                if mark[idx] == k as u32 {
                    break;
                }
                c.charge(step_group, coords)?;
                let next = parent[idx];
                if next == SENT || next <= j || next as usize > k {
                    return Err(c.identity());
                }
                c.charge(unique_group, coords)?;
                match &mut mode {
                    ReachMode::Count => {
                        let next_fill = c
                            .progress
                            .counted_fill
                            .checked_add(1)
                            .ok_or_else(|| c.overflow())?;
                        if next_fill > c.limits.max_fill {
                            return Err(c.resource(
                                "R_A04_SPS_FILL_LIMIT",
                                Res::Fill,
                                next_fill,
                                c.limits.max_fill,
                                Some(1),
                            ));
                        }
                        let next_count = count[idx].checked_add(1).ok_or_else(|| c.overflow())?;
                        mark[idx] = k as u32;
                        count[idx] = next_count;
                        c.progress.counted_fill = next_fill;
                        c.progress.count_unique_completed += 1;
                    }
                    ReachMode::Emit { lptr, lrows } => {
                        let dst = count[idx] as usize;
                        if dst >= lptr[idx + 1] as usize || dst >= lrows.len() {
                            return Err(c.identity());
                        }
                        let next_count = count[idx].checked_add(1).ok_or_else(|| c.overflow())?;
                        mark[idx] = k as u32;
                        lrows[dst] = k as u32;
                        count[idx] = next_count;
                        c.progress.emit_unique_completed += 1;
                    }
                }
                j = next;
            }
        }
    }
    Ok(())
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
    init_words(c, &mut mark, n, SENT)?;
    init_words(c, &mut count, n, 1)?;
    c.progress.counted_fill = n as u64;
    reach(
        input,
        p,
        q,
        parent,
        &mut mark,
        &mut count,
        ReachMode::Count,
        c,
    )?;
    let mut sum = 0u64;
    let mut u = 0u64;
    for j in 0..n {
        c.charge(G::CountSumU, col(j))?;
        let v = u64::from(count[j]);
        if v == 0 {
            return Err(c.identity());
        }
        sum = sum.checked_add(v).ok_or_else(|| c.overflow())?;
        let t = v.checked_mul(v - 1).ok_or_else(|| c.overflow())? / 2;
        u = u.checked_add(t).ok_or_else(|| c.overflow())?;
    }
    if sum != c.progress.counted_fill {
        return Err(c.identity());
    }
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
    c.charge(G::PrefixInitial, word(0))?;
    lptr.push(0);
    for j in 0..n {
        c.charge(G::LPrefix, col(j))?;
        if count[j] == 0 {
            return Err(c.identity());
        }
        let end = lptr[j].checked_add(count[j]).ok_or_else(|| c.overflow())?;
        if end as usize > f {
            return Err(c.identity());
        }
        lptr.push(end);
    }
    if lptr[n] as usize != f {
        return Err(c.identity());
    }
    init_words(c, &mut lrows, f, SENT)?;
    reset_words(c, mark, SENT)?;
    for j in 0..n {
        c.charge(G::CursorDiag, col(j))?;
        let s = lptr[j] as usize;
        count[j] = lptr[j].checked_add(1).ok_or_else(|| c.overflow())?;
        lrows[s] = j as u32;
    }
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
    reach(
        input,
        p,
        q,
        parent,
        mark,
        count,
        ReachMode::Emit {
            lptr: &lptr,
            lrows: &mut lrows,
        },
        c,
    )?;
    for j in 0..n {
        c.charge(G::CursorCheck, col(j))?;
        if count[j] != lptr[j + 1] {
            return Err(c.identity());
        }
    }
    if c.progress.emit_unique_completed != c.progress.count_unique_completed {
        return Err(c.identity());
    }
    Ok(Pattern {
        source_ptr,
        source_rows,
        lptr,
        lrows,
    })
}
fn l_verify(pat: &Pattern, n: usize, c: &mut Meter<'_, '_>) -> S<()> {
    c.begin(Ph::LVerify)?;
    for j in 0..n {
        c.charge(G::LColVerify, col(j))?;
        let (lo, hi) = (pat.lptr[j] as usize, pat.lptr[j + 1] as usize);
        if lo >= hi || hi > pat.lrows.len() || pat.lrows[lo] != j as u32 {
            return Err(c.identity());
        }
        let mut prior = None;
        for s in lo..hi {
            c.charge(
                G::LRowVerify,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let row = pat.lrows[s] as usize;
            if row < j || row >= n || prior.is_some_and(|v| v >= row) {
                return Err(c.identity());
            }
            prior = Some(row);
            c.progress.l_rows_verified += 1;
        }
    }
    Ok(())
}
fn incidence(
    pat: &Pattern,
    count: &mut [u32],
    c: &mut Meter<'_, '_>,
) -> S<(Vec<u32>, Vec<[u32; 2]>)> {
    let n = count.len();
    let off = pat.lrows.len() - n;
    c.begin(Ph::Incidence)?;
    reset_words(c, count, 0)?;
    for j in 0..n {
        c.charge(G::IncCountCol, col(j))?;
        for s in pat.lptr[j] as usize + 1..pat.lptr[j + 1] as usize {
            c.charge(
                G::IncCountSlot,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let i = pat.lrows[s] as usize;
            if i <= j || i >= n {
                return Err(c.identity());
            }
            count[i] = count[i].checked_add(1).ok_or_else(|| c.overflow())?;
            c.progress.incidence_counts_completed += 1;
        }
    }
    let mut ptr = c.alloc::<u32>(Alloc::IncidentPtr, n + 1)?;
    c.charge(G::PrefixInitial, word(0))?;
    ptr.push(0);
    for j in 0..n {
        c.charge(G::IncPrefix, col(j))?;
        let end = ptr[j].checked_add(count[j]).ok_or_else(|| c.overflow())?;
        if end as usize > off {
            return Err(c.identity());
        }
        ptr.push(end);
    }
    if ptr[n] as usize != off {
        return Err(c.identity());
    }
    let mut pairs = c.alloc::<[u32; 2]>(Alloc::IncidentPairs, off)?;
    for s in 0..off {
        c.charge(G::InitPair, word(s))?;
        pairs.push([SENT, SENT])
    }
    for j in 0..n {
        c.charge(G::IncCursorReset, col(j))?;
        count[j] = ptr[j]
    }
    for j in 0..n {
        c.charge(G::IncEmitCol, col(j))?;
        for s in pat.lptr[j] as usize + 1..pat.lptr[j + 1] as usize {
            c.charge(
                G::IncEmitSlot,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let i = pat.lrows[s] as usize;
            if i <= j || i >= n {
                return Err(c.identity());
            }
            let dst = count[i] as usize;
            if dst >= ptr[i + 1] as usize || dst >= pairs.len() {
                return Err(c.identity());
            }
            let next = count[i].checked_add(1).ok_or_else(|| c.overflow())?;
            pairs[dst] = [j as u32, s as u32];
            count[i] = next;
            c.progress.incidence_writes_completed += 1;
        }
    }
    for i in 0..n {
        c.charge(
            G::IncRowVerify,
            Co {
                row: Some(i as u64),
                ..Co::default()
            },
        )?;
        let (lo, hi) = (ptr[i] as usize, ptr[i + 1] as usize);
        if lo > hi || hi > pairs.len() || count[i] as usize != hi {
            return Err(c.identity());
        }
        let mut prior = None;
        for s in lo..hi {
            c.charge(
                G::IncPairVerify,
                Co {
                    row: Some(i as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let [j, k] = pairs[s];
            let (j, k) = (j as usize, k as usize);
            if j >= i
                || prior.is_some_and(|v| v >= j)
                || k <= pat.lptr[j] as usize
                || k >= pat.lptr[j + 1] as usize
                || pat.lrows[k] as usize != i
            {
                return Err(c.identity());
            }
            prior = Some(j);
            c.progress.incidence_pairs_verified += 1;
        }
    }
    if c.progress.incidence_counts_completed != off as u64
        || c.progress.incidence_writes_completed != off as u64
        || c.progress.incidence_pairs_verified != off as u64
    {
        return Err(c.identity());
    }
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
