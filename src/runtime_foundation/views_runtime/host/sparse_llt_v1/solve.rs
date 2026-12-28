//! Reusable ordinary real sparse LLT solve, one output in original coordinates.
#![allow(clippy::result_large_err)]
#![allow(clippy::needless_range_loop)] // debit before indexed reads
use super::super::{
    DType, Dense, Handle, Policy, Shape, Value,
    array_value::DenseArrayDescriptorV1,
    csc_quote, dense_quote,
    factor_native::{BorrowReason, ShapeRule, borrow_native_matrix},
    sparse_symbolic_v1::{
        ALGORITHM as SYMBOLIC_ALGORITHM, NumericPlanBorrowV1, PATTERN_KIND, SparseOrderKindV1,
    },
};
use super::{ALGORITHM, PROFILE, SparseLltDescriptorV1, SparseLltFactorV1};
use crate::matrix::{
    factor_native::{NativeAffine, NormError, ReserveError, exact_reserve, normalize},
    factor_v1::{MAX_PAYLOAD, MAX_RESIDENT, MAX_WORK},
};
use crate::value_foundation::{MeteredDenseAdoptErrorV1, MeteredDenseAdoptEventV1};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
const META: u64 = 8192;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltSolveLimitsV1 {
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
}
impl Default for SparseLltSolveLimitsV1 {
    fn default() -> Self {
        Self {
            resident_bytes: MAX_RESIDENT,
            work: MAX_WORK,
            payload_bytes: MAX_PAYLOAD,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltSolveQuoteV1 {
    pub n: u64,
    pub p: u64,
    pub f: u64,
    pub d: u64,
    pub q: u64,
    pub h: u64,
    pub factor_retained_bytes: u64,
    pub rhs_owner_bytes: u64,
    pub output_bytes: u64,
    pub retained_output_bytes: u64,
    pub metadata_bytes: u64,
    pub resident_bytes: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub hard_limits: SparseLltSolveLimitsV1,
    pub order: SparseOrderKindV1,
    pub factor: SparseLltDescriptorV1,
    pub rhs: DenseArrayDescriptorV1,
    pub open_metadata: u64,
    pub physical_rhs_word: u64,
    pub allocate_output: u64,
    pub normalize_word: u64,
    pub forward_row_setup: u64,
    pub forward_term: u64,
    pub forward_cell: u64,
    pub backward_row_setup: u64,
    pub backward_term: u64,
    pub backward_cell: u64,
    pub adopt_metadata: u64,
    pub adopt_word: u64,
    pub adopt_build: u64,
    pub final_metadata: u64,
    pub fixed_nonpoll_work: u64,
    pub explicit_polls: u64,
    pub meter_polls_upper_bound: u64,
    pub work_floor: u64,
    pub work_upper_bound: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltSolveStageV1 {
    Quote,
    Solve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltSolvePhaseV1 {
    Entry,
    Admission,
    RhsPhysicalScan,
    Allocate,
    NormalizeColumn,
    Forward,
    Backward,
    Adopt,
    Publish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltSolveAllocationV1 {
    Output,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LltSolveCoordsV1 {
    pub rhs: Option<u64>,
    pub physical_word: Option<u64>,
    pub original_row: Option<u64>,
    pub permuted_row: Option<u64>,
    pub prior_row: Option<u64>,
    pub term_slot: Option<u64>,
    pub csc_slot: Option<u64>,
    pub output_word: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum LltSolveWorkGroupV1 {
    OpenMetadata,
    Poll,
    PhysicalRhsWord,
    AllocateOutput,
    NormalizeWord,
    ForwardRowSetup,
    ForwardTerm,
    ForwardCell,
    BackwardRowSetup,
    BackwardTerm,
    BackwardCell,
    AdoptMetadata,
    AdoptWord,
    AdoptBuild,
    FinalMetadata,
}
pub const SOLVE_WORK_GROUP_COUNT: usize = 15;
impl LltSolveWorkGroupV1 {
    fn fixed(self) -> u64 {
        use LltSolveWorkGroupV1::*;
        match self {
            OpenMetadata | FinalMetadata => 1024,
            Poll => 1,
            PhysicalRhsWord => 4,
            AllocateOutput | AdoptMetadata | AdoptBuild => 64,
            NormalizeWord | ForwardTerm | BackwardTerm => 16,
            ForwardRowSetup | ForwardCell | BackwardRowSetup | BackwardCell => 8,
            AdoptWord => 2,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltSolveEventKindV1 {
    Entry,
    Admitted,
    Begin,
    BeforeAlloc(LltSolveAllocationV1),
    BeforeAdopt,
    AfterAdopt,
    BeforePublish,
    Commit,
    Meter(LltSolveWorkGroupV1),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LltSolveEventV1 {
    pub phase: LltSolvePhaseV1,
    pub kind: LltSolveEventKindV1,
    pub coords: LltSolveCoordsV1,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LltSolveDirectionProgressV1 {
    pub row_setups_completed: u64,
    pub product_attempts: u64,
    pub products_completed: u64,
    pub add_attempts: u64,
    pub adds_completed: u64,
    pub terms_completed: u64,
    pub subtract_attempts: u64,
    pub subtracts_completed: u64,
    pub divide_attempts: u64,
    pub divides_completed: u64,
    pub stores: u64,
    pub rows_completed: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LltSolveProgressV1 {
    pub work: u64,
    pub polls: u64,
    pub factor_owner_bytes: u64,
    pub rhs_owner_bytes: u64,
    pub current_resident_bytes: u64,
    pub peak_resident_bytes: u64,
    pub scale_bits: Option<u64>,
    pub reserve_requests: u64,
    pub successful_reserves: u64,
    pub requested_capacity_bytes: Option<u64>,
    pub actual_capacity_bytes: Option<u64>,
    pub output_capacity_bytes: u64,
    pub physical_words_checked: u64,
    pub normalization_attempts: u64,
    pub normalization_completed: u64,
    pub output_initialized: u64,
    pub forward: LltSolveDirectionProgressV1,
    pub backward: LltSolveDirectionProgressV1,
    pub columns_completed: u64,
    pub adoption_attempts: u64,
    pub adoption_completed: u64,
    pub output_adoptions: u64,
    pub work_groups: [u64; SOLVE_WORK_GROUP_COUNT],
}
impl Default for LltSolveProgressV1 {
    fn default() -> Self {
        Self {
            work: 0,
            polls: 0,
            factor_owner_bytes: 0,
            rhs_owner_bytes: 0,
            current_resident_bytes: 0,
            peak_resident_bytes: 0,
            scale_bits: None,
            reserve_requests: 0,
            successful_reserves: 0,
            requested_capacity_bytes: None,
            actual_capacity_bytes: None,
            output_capacity_bytes: 0,
            physical_words_checked: 0,
            normalization_attempts: 0,
            normalization_completed: 0,
            output_initialized: 0,
            forward: Default::default(),
            backward: Default::default(),
            columns_completed: 0,
            adoption_attempts: 0,
            adoption_completed: 0,
            output_adoptions: 0,
            work_groups: [0; SOLVE_WORK_GROUP_COUNT],
        }
    }
}
impl LltSolveProgressV1 {
    pub fn group_count(&self, g: LltSolveWorkGroupV1) -> u64 {
        self.work_groups[g as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LltSolveResourceV1 {
    Resident,
    Work,
    Payload,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltSolveErrorV1 {
    pub code: &'static str,
    pub stage: LltSolveStageV1,
    pub phase: LltSolvePhaseV1,
    pub coords: LltSolveCoordsV1,
    pub event: Option<LltSolveEventV1>,
    pub group: Option<LltSolveWorkGroupV1>,
    pub resource: Option<LltSolveResourceV1>,
    pub need: Option<u64>,
    pub cap: Option<u64>,
    pub requested_delta: Option<u64>,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub original_raw_word: Option<u64>,
    pub progress: LltSolveProgressV1,
}
impl std::fmt::Display for SparseLltSolveErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for SparseLltSolveErrorV1 {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparseLltSolveReceiptV1 {
    pub quote: SparseLltSolveQuoteV1,
    pub progress: LltSolveProgressV1,
}
type S<T> = Result<T, SparseLltSolveErrorV1>;
type G = LltSolveWorkGroupV1;
type Ph = LltSolvePhaseV1;
type Res = LltSolveResourceV1;
type Kind = LltSolveEventKindV1;
type Co = LltSolveCoordsV1;
type Alloc = LltSolveAllocationV1;
type Probe<'a> = dyn FnMut(LltSolveEventV1, &LltSolveProgressV1) -> bool + 'a;
fn rhs_col(r: usize) -> Co {
    Co {
        rhs: Some(r as u64),
        ..Co::default()
    }
}
fn perm_row(r: usize, j: usize) -> Co {
    Co {
        rhs: Some(r as u64),
        permuted_row: Some(j as u64),
        ..Co::default()
    }
}
fn output_word(i: usize) -> Co {
    Co {
        output_word: Some(i as u64),
        ..Co::default()
    }
}
struct Meter<'a, 'b> {
    stage: LltSolveStageV1,
    phase: Ph,
    coords: Co,
    group: Option<G>,
    limits: SparseLltSolveLimitsV1,
    progress: LltSolveProgressV1,
    since_last: u64,
    approved_resident: u64,
    probe: &'a mut Probe<'b>,
}
impl<'a, 'b> Meter<'a, 'b> {
    fn new(
        stage: LltSolveStageV1,
        limits: SparseLltSolveLimitsV1,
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
    fn err(&self, code: &'static str) -> SparseLltSolveErrorV1 {
        SparseLltSolveErrorV1 {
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
            original_raw_word: None,
            progress: self.progress,
        }
    }
    fn arithmetic(&self, op: &'static str, raw: u64) -> SparseLltSolveErrorV1 {
        let mut e = self.err("R_A04_SPLLTS_ARITHMETIC_NONFINITE");
        e.operation = Some(op);
        e.raw_word = Some(raw);
        e
    }
    fn guard(&self, code: &'static str, op: &'static str, raw: u64) -> SparseLltSolveErrorV1 {
        let mut e = self.err(code);
        e.operation = Some(op);
        e.raw_word = Some(raw);
        e
    }
    fn overflow(&self) -> SparseLltSolveErrorV1 {
        self.err("R_A04_SPLLTS_RESOURCE_OVERFLOW")
    }
    fn identity(&self) -> SparseLltSolveErrorV1 {
        self.err("R_A04_SPLLTS_IDENTITY")
    }
    fn resource(
        &self,
        code: &'static str,
        r: Res,
        need: u64,
        cap: u64,
        delta: Option<u64>,
    ) -> SparseLltSolveErrorV1 {
        let mut e = self.err(code);
        e.resource = Some(r);
        e.need = Some(need);
        e.cap = Some(cap);
        e.requested_delta = delta;
        e
    }
    fn work_limit(&self, need: u64, delta: u64) -> SparseLltSolveErrorV1 {
        self.resource(
            "R_A04_SPLLTS_WORK_LIMIT",
            Res::Work,
            need,
            self.limits.work,
            Some(delta),
        )
    }
    fn admit_capacity(&self, need: u64) -> S<()> {
        if need > self.limits.resident_bytes {
            return Err(self.resource(
                "R_A04_SPLLTS_RESIDENT_LIMIT",
                Res::Resident,
                need,
                self.limits.resident_bytes,
                None,
            ));
        }
        let payload = need.checked_add(META).ok_or_else(|| self.overflow())?;
        if payload > self.limits.payload_bytes {
            return Err(self.resource(
                "R_A04_SPLLTS_PAYLOAD_LIMIT",
                Res::Payload,
                payload,
                self.limits.payload_bytes,
                None,
            ));
        }
        Ok(())
    }
    fn entry(&mut self) -> S<()> {
        let event = LltSolveEventV1 {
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
        let event = LltSolveEventV1 {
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
    fn alloc(&mut self, which: Alloc, n: usize) -> S<Vec<f64>> {
        self.group = None;
        self.poll(Kind::BeforeAlloc(which), Co::default())?;
        self.charge(G::AllocateOutput, Co::default())?;
        let bytes = (n as u64)
            .checked_mul(std::mem::size_of::<f64>() as u64)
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
        let v = exact_reserve::<f64>(n).map_err(|e| {
            self.err(match e {
                ReserveError::Alloc => "R_A04_SPLLTS_ALLOC",
                ReserveError::Capacity => "R_A04_SPLLTS_CAPACITY",
            })
        })?;
        let actual = (v.capacity() as u64)
            .checked_mul(std::mem::size_of::<f64>() as u64)
            .ok_or_else(|| self.overflow())?;
        if actual != bytes {
            return Err(self.err("R_A04_SPLLTS_CAPACITY"));
        }
        self.progress.actual_capacity_bytes = Some(actual);
        self.progress.output_capacity_bytes = actual;
        self.progress.successful_reserves += 1;
        self.progress.current_resident_bytes = next;
        self.progress.peak_resident_bytes = self.progress.peak_resident_bytes.max(next);
        Ok(v)
    }
}
struct Binding<'a> {
    plan: NumericPlanBorrowV1<'a>,
    values: &'a [f64],
    scale: f64,
    rhs: NativeAffine<'a>,
    quote: SparseLltSolveQuoteV1,
}
fn add(c: &Meter<'_, '_>, a: u64, b: u64) -> S<u64> {
    a.checked_add(b).ok_or_else(|| c.overflow())
}
fn mul(c: &Meter<'_, '_>, a: u64, b: u64) -> S<u64> {
    a.checked_mul(b).ok_or_else(|| c.overflow())
}
fn sum(c: &Meter<'_, '_>, a: &[u64]) -> S<u64> {
    a.iter().try_fold(0, |a, &b| add(c, a, b))
}
fn plan_identity(p: &NumericPlanBorrowV1<'_>, c: &Meter<'_, '_>) -> S<u64> {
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
    if u < d || u > mul(c, d, d + 1)? / 2 {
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
        if lens[i] as u64 != expected[i]
            || p.capacity_bytes[i] != mul(c, expected[i], if i == 7 { 8 } else { 4 })?
        {
            return Err(c.identity());
        }
    }
    let total = sum(c, &p.capacity_bytes)?;
    let formula = mul(c, 4, sum(c, &[3 * n, 3, m, 3 * f])?)?;
    if total != x.retained_plan_bytes || total != formula {
        return Err(c.identity());
    }
    Ok(total)
}
fn factor_authority<'a>(
    factor: &'a SparseLltFactorV1,
    c: &Meter<'_, '_>,
) -> S<(NumericPlanBorrowV1<'a>, &'a [f64], f64)> {
    let ff = &factor.0;
    let x = ff.desc;
    let scale = f64::from_bits(x.scale_bits);
    let eps = f64::from_bits(x.threshold_bits);
    if x.algorithm != ALGORITHM
        || x.profile != PROFILE
        || !scale.is_finite()
        || scale <= 0.0
        || !eps.is_finite()
        || eps <= 0.0
        || eps != (32.0 * f64::EPSILON) * x.n as f64
    {
        return Err(c.identity());
    }
    let p = ff.plan.numeric_authority();
    let pb = plan_identity(&p, c)?;
    if (x.n, x.m, x.f, x.u, x.order) != (p.desc.n, p.desc.m, p.desc.f, p.desc.u, p.desc.order)
        || x.pattern_digest != p.desc.pattern_digest
        || x.plan_digest != p.desc.plan_digest
        || ff.values.len() as u64 != x.f
        || ff.values.capacity() as u64 != x.f
        || x.packed_bytes != mul(c, x.f, 8)?
    {
        return Err(c.identity());
    }
    let Value::SparseCsc(s) = ff.source.0.as_ref() else {
        return Err(c.identity());
    };
    let sh = s.shape();
    if sh.axes() != [x.n, x.n] {
        return Err(c.identity());
    }
    let (ptr, rows, raw) = s.native_buffers();
    let capacities = s.native_capacities();
    let (ptr_bytes, raw_bytes) = (mul(c, x.n + 1, 8)?, mul(c, x.m, 8)?);
    if ptr.len() as u64 != x.n + 1
        || rows.len() as u64 != x.m
        || raw.len() as u64 != raw_bytes
        || capacities[0] < ptr_bytes
        || capacities[1] < raw_bytes
        || capacities[2] < raw_bytes
        || csc_quote(sh, x.m, Policy::default()).map_err(|_| c.identity())? != s.quote()
        || !s.finite_policy()
    {
        return Err(c.identity());
    }
    let sb = sum(c, &capacities)?;
    if x.retained_factor_bytes != sum(c, &[sb, pb, x.packed_bytes])? {
        return Err(c.identity());
    }
    Ok((p, &ff.values, scale))
}
fn quote(
    c: &Meter<'_, '_>,
    factor: SparseLltDescriptorV1,
    rhs: DenseArrayDescriptorV1,
    p: u64,
    h: u64,
) -> S<SparseLltSolveQuoteV1> {
    let n = factor.n;
    let f = factor.f;
    let d = f - n;
    let q = mul(c, n, p)?;
    let owner = mul(c, 8, h)?;
    let output = mul(c, 8, q)?;
    let resident = sum(c, &[factor.retained_factor_bytes, owner, output])?;
    let dp = mul(c, d, p)?;
    let mut v = SparseLltSolveQuoteV1 {
        n,
        p,
        f,
        d,
        q,
        h,
        factor_retained_bytes: factor.retained_factor_bytes,
        rhs_owner_bytes: owner,
        output_bytes: output,
        retained_output_bytes: output,
        metadata_bytes: META,
        resident_bytes: resident,
        payload_bytes: add(c, resident, META)?,
        response_bytes: 0,
        hard_limits: Default::default(),
        order: factor.order,
        factor,
        rhs,
        open_metadata: 1024,
        physical_rhs_word: mul(c, 4, h)?,
        allocate_output: 64,
        normalize_word: mul(c, 16, q)?,
        forward_row_setup: mul(c, 8, q)?,
        forward_term: mul(c, 16, dp)?,
        forward_cell: mul(c, 8, q)?,
        backward_row_setup: mul(c, 8, q)?,
        backward_term: mul(c, 16, dp)?,
        backward_cell: mul(c, 8, q)?,
        adopt_metadata: 64,
        adopt_word: mul(c, 2, q)?,
        adopt_build: 64,
        final_metadata: 1024,
        fixed_nonpoll_work: 0,
        explicit_polls: add(c, 8, mul(c, 3, p)?)?,
        meter_polls_upper_bound: 0,
        work_floor: 0,
        work_upper_bound: 0,
    };
    v.fixed_nonpoll_work = sum(
        c,
        &[
            v.open_metadata,
            v.physical_rhs_word,
            v.allocate_output,
            v.normalize_word,
            v.forward_row_setup,
            v.forward_term,
            v.forward_cell,
            v.backward_row_setup,
            v.backward_term,
            v.backward_cell,
            v.adopt_metadata,
            v.adopt_word,
            v.adopt_build,
            v.final_metadata,
        ],
    )?;
    v.meter_polls_upper_bound = v
        .fixed_nonpoll_work
        .checked_sub(2048)
        .ok_or_else(|| c.identity())?
        / 129;
    v.work_floor = add(c, v.fixed_nonpoll_work, v.explicit_polls)?;
    v.work_upper_bound = add(c, v.work_floor, v.meter_polls_upper_bound)?;
    Ok(v)
}
fn metadata<'a>(
    factor: &'a SparseLltFactorV1,
    rhs: &'a Handle,
    c: &Meter<'_, '_>,
) -> S<Binding<'a>> {
    let (plan, values, scale) = factor_authority(factor, c)?;
    let desc = factor.descriptor();
    let (a, d) = borrow_native_matrix(rhs, ShapeRule::RhsRows(desc.n)).map_err(|e| {
        c.err(match e {
            BorrowReason::Type => "R_A04_SPLLTS_TYPE",
            BorrowReason::Shape => "R_A04_SPLLTS_SHAPE",
            BorrowReason::Layout => "R_A04_SPLLTS_LAYOUT",
            BorrowReason::ResourceOverflow => "R_A04_SPLLTS_RESOURCE_OVERFLOW",
        })
    })?;
    let p = u64::try_from(a.cols).map_err(|_| c.overflow())?;
    let h = u64::try_from(a.owner.len()).map_err(|_| c.overflow())?;
    let lanes = mul(c, desc.n, p)?;
    if p == 0 || lanes > 100000 {
        return Err(c.err("R_A04_SPLLTS_SHAPE"));
    }
    let outshape =
        Shape::new(&[desc.n, p], Policy::default()).map_err(|_| c.err("R_A04_SPLLTS_SHAPE"))?;
    dense_quote(outshape, DType::F64, Policy::default())
        .map_err(|_| c.err("R_A04_SPLLTS_SHAPE"))?;
    if a.rows as u64 != desc.n || d.backing_bytes != mul(c, 8, h)? || d.logical != lanes {
        return Err(c.err("R_A04_SPLLTS_LAYOUT"));
    }
    let quote = quote(c, desc, d, p, h)?;
    Ok(Binding {
        plan,
        values,
        scale,
        rhs: a,
        quote,
    })
}
fn hard(c: &Meter<'_, '_>) -> S<()> {
    let h = SparseLltSolveLimitsV1::default();
    let l = c.limits;
    for (r, need, cap) in [
        (Res::Resident, l.resident_bytes, h.resident_bytes),
        (Res::Work, l.work, h.work),
        (Res::Payload, l.payload_bytes, h.payload_bytes),
    ] {
        if need > cap {
            return Err(c.resource("R_A04_SPLLTS_CAPABILITY", r, need, cap, None));
        }
    }
    Ok(())
}
fn admit(c: &Meter<'_, '_>, q: &SparseLltSolveQuoteV1) -> S<()> {
    c.admit_capacity(q.resident_bytes)?;
    if q.work_floor > c.limits.work {
        return Err(c.work_limit(q.work_floor, q.work_floor));
    }
    Ok(())
}
pub fn solve_quote(factor: &SparseLltFactorV1, rhs: &Handle) -> S<SparseLltSolveQuoteV1> {
    let mut probe = |_: LltSolveEventV1, _: &LltSolveProgressV1| false;
    let mut c = Meter::new(LltSolveStageV1::Quote, Default::default(), &mut probe);
    c.phase = Ph::Admission;
    let b = metadata(factor, rhs, &c)?;
    admit(&c, &b.quote)?;
    Ok(b.quote)
}
fn scan_rhs(b: &Binding<'_>, c: &mut Meter<'_, '_>) -> S<()> {
    c.begin(Ph::RhsPhysicalScan)?;
    for i in 0..b.rhs.owner.len() {
        c.charge(
            G::PhysicalRhsWord,
            Co {
                physical_word: Some(i as u64),
                ..Co::default()
            },
        )?;
        let v = b.rhs.owner[i];
        if !v.is_finite() {
            return Err(c.guard("R_A04_SPLLTS_B_NONFINITE", "rhs_nonfinite", v.to_bits()));
        }
        c.progress.physical_words_checked += 1;
    }
    Ok(())
}
fn finite(v: f64, c: &Meter<'_, '_>, op: &'static str) -> S<f64> {
    if !v.is_finite() {
        Err(c.arithmetic(op, v.to_bits()))
    } else {
        Ok(v)
    }
}
fn factor_identity(c: &Meter<'_, '_>) -> SparseLltSolveErrorV1 {
    let mut e = c.identity();
    e.operation = Some("factor_identity");
    e
}
fn phase_rhs(c: &mut Meter<'_, '_>, phase: Ph, r: usize) -> S<()> {
    c.phase = phase;
    c.group = None;
    c.poll(Kind::Begin, rhs_col(r))
}
fn norm_column(b: &Binding<'_>, r: usize, out: &mut Vec<f64>, c: &mut Meter<'_, '_>) -> S<()> {
    phase_rhs(c, Ph::NormalizeColumn, r)?;
    let n = b.quote.n as usize;
    for i in 0..n {
        c.charge(
            G::NormalizeWord,
            Co {
                rhs: Some(r as u64),
                original_row: Some(i as u64),
                ..Co::default()
            },
        )?;
        let v = b
            .rhs
            .read(i, r)
            .ok_or_else(|| c.err("R_A04_SPLLTS_LAYOUT"))?;
        c.progress.normalization_attempts += 1;
        let z = normalize(v, b.scale).map_err(|err| {
            let mut e = match err {
                NormError::Erasure(raw) => c.guard(
                    "R_A04_SPLLTS_B_NORMALIZATION_ERASURE",
                    "rhs_normalization_erasure",
                    raw,
                ),
                NormError::NonFinite(raw) => c.guard(
                    "R_A04_SPLLTS_B_NORMALIZATION_NONFINITE",
                    "rhs_normalization_nonfinite",
                    raw,
                ),
            };
            e.original_raw_word = Some(v.to_bits());
            e
        })?;
        out.push(z);
        c.progress.normalization_completed += 1;
        c.progress.output_initialized += 1;
    }
    Ok(())
}
#[derive(Clone, Copy)]
enum Direction {
    Forward,
    Backward,
}
impl Direction {
    fn progress<'a>(self, c: &'a mut Meter<'_, '_>) -> &'a mut LltSolveDirectionProgressV1 {
        match self {
            Self::Forward => &mut c.progress.forward,
            Self::Backward => &mut c.progress.backward,
        }
    }
    fn groups(self) -> (G, G, G) {
        match self {
            Self::Forward => (G::ForwardRowSetup, G::ForwardTerm, G::ForwardCell),
            Self::Backward => (G::BackwardRowSetup, G::BackwardTerm, G::BackwardCell),
        }
    }
    fn operations(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Self::Forward => (
                "forward_product",
                "forward_add",
                "forward_subtract",
                "forward_divide",
            ),
            Self::Backward => (
                "backward_product",
                "backward_add",
                "backward_subtract",
                "backward_divide",
            ),
        }
    }
}
fn triangular_row(
    b: &Binding<'_>,
    x: &mut [f64],
    r: usize,
    j: usize,
    dir: Direction,
    c: &mut Meter<'_, '_>,
) -> S<()> {
    let (setup, term, cell) = dir.groups();
    let (product_op, add_op, subtract_op, divide_op) = dir.operations();
    let plan = &b.plan;
    let n = x.len();
    let mut coords = perm_row(r, j);
    c.charge(setup, coords)?;
    let old = plan.p[j] as usize;
    coords.original_row = Some(old as u64);
    c.coords = coords;
    if old >= n {
        return Err(factor_identity(c));
    }
    let (diag, end) = (plan.lptr[j] as usize, plan.lptr[j + 1] as usize);
    if diag >= end || end > b.values.len() || plan.lrows[diag] as usize != j {
        return Err(factor_identity(c));
    }
    let diagonal = b.values[diag];
    if !diagonal.is_finite() || diagonal <= 0.0 {
        return Err(factor_identity(c));
    }
    let (start, stop) = match dir {
        Direction::Forward => {
            let lo = plan.incident_ptr[j] as usize;
            let hi = plan.incident_ptr[j + 1] as usize;
            if lo > hi || hi > plan.incident_pairs.len() {
                return Err(factor_identity(c));
            }
            (lo, hi)
        }
        Direction::Backward => (diag + 1, end),
    };
    dir.progress(c).row_setups_completed += 1;
    let mut accum = -0.0_f64;
    let mut previous = None;
    for t in start..stop {
        let term_coords = Co {
            term_slot: Some(t as u64),
            ..coords
        };
        c.charge(term, term_coords)?;
        let (k, s) = match dir {
            Direction::Forward => {
                let [k, s] = plan.incident_pairs[t];
                let (k, s) = (k as usize, s as usize);
                if k >= j || previous.is_some_and(|v| v >= k) {
                    return Err(factor_identity(c));
                }
                let (a, z) = (plan.lptr[k] as usize, plan.lptr[k + 1] as usize);
                if s <= a || s >= z || z > b.values.len() || plan.lrows[s] as usize != j {
                    return Err(factor_identity(c));
                }
                (k, s)
            }
            Direction::Backward => {
                let k = plan.lrows[t] as usize;
                if k <= j || k >= n || previous.is_some_and(|v| v >= k) {
                    return Err(factor_identity(c));
                }
                (k, t)
            }
        };
        previous = Some(k);
        c.coords.prior_row = Some(k as u64);
        c.coords.csc_slot = Some(s as u64);
        let oldk = plan.p[k] as usize;
        if oldk >= n {
            return Err(factor_identity(c));
        }
        let a = b.values[s];
        let v = x[oldk];
        if !a.is_finite() || !v.is_finite() {
            return Err(factor_identity(c));
        }
        dir.progress(c).product_attempts += 1;
        let z = finite(a * v, c, product_op)?;
        dir.progress(c).products_completed += 1;
        dir.progress(c).add_attempts += 1;
        accum = finite(accum + z, c, add_op)?;
        let progress = dir.progress(c);
        progress.adds_completed += 1;
        progress.terms_completed += 1;
    }
    coords.csc_slot = Some(diag as u64);
    c.charge(cell, coords)?;
    dir.progress(c).subtract_attempts += 1;
    let numerator = finite(x[old] - accum, c, subtract_op)?;
    dir.progress(c).subtracts_completed += 1;
    dir.progress(c).divide_attempts += 1;
    let value = finite(numerator / diagonal, c, divide_op)?;
    dir.progress(c).divides_completed += 1;
    x[old] = value;
    let progress = dir.progress(c);
    progress.stores += 1;
    progress.rows_completed += 1;
    Ok(())
}
fn complete_direction(p: &LltSolveDirectionProgressV1, q: u64, dp: u64) -> bool {
    p.row_setups_completed == q
        && p.product_attempts == dp
        && p.products_completed == dp
        && p.add_attempts == dp
        && p.adds_completed == dp
        && p.terms_completed == dp
        && p.subtract_attempts == q
        && p.subtracts_completed == q
        && p.divide_attempts == q
        && p.divides_completed == q
        && p.stores == q
        && p.rows_completed == q
}
fn numerical_ok(p: &LltSolveProgressV1, q: &SparseLltSolveQuoteV1) -> bool {
    let dp = q.d * q.p;
    p.physical_words_checked == q.h
        && p.normalization_attempts == q.q
        && p.normalization_completed == q.q
        && p.output_initialized == q.q
        && p.columns_completed == q.p
        && complete_direction(&p.forward, q.q, dp)
        && complete_direction(&p.backward, q.q, dp)
        && p.reserve_requests == 1
        && p.successful_reserves == 1
        && p.output_capacity_bytes == q.output_bytes
        && p.current_resident_bytes == q.resident_bytes
        && p.peak_resident_bytes == q.resident_bytes
}
struct PreparedOutput {
    quote: SparseLltSolveQuoteV1,
    values: Vec<f64>,
}
fn numeric(b: Binding<'_>, c: &mut Meter<'_, '_>) -> S<PreparedOutput> {
    let (n, p) = (b.quote.n as usize, b.quote.p as usize);
    scan_rhs(&b, c)?;
    c.phase = Ph::Allocate;
    let mut out = c.alloc(Alloc::Output, b.quote.q as usize)?;
    for r in 0..p {
        let from = out.len();
        norm_column(&b, r, &mut out, c)?;
        let end = from.checked_add(n).ok_or_else(|| c.identity())?;
        let x = out.get_mut(from..end).ok_or_else(|| c.identity())?;
        phase_rhs(c, Ph::Forward, r)?;
        for j in 0..n {
            triangular_row(&b, x, r, j, Direction::Forward, c)?
        }
        phase_rhs(c, Ph::Backward, r)?;
        for j in (0..n).rev() {
            triangular_row(&b, x, r, j, Direction::Backward, c)?
        }
        c.progress.columns_completed += 1;
    }
    if out.len() as u64 != b.quote.q
        || out.capacity() as u64 != b.quote.q
        || !numerical_ok(&c.progress, &b.quote)
    {
        return Err(c.identity());
    }
    // Consumed binding: no source/plan/affine borrow metadata during adoption.
    let Binding { quote, .. } = b;
    Ok(PreparedOutput { quote, values: out })
}
struct PendingOutput {
    quote: SparseLltSolveQuoteV1,
    output: Handle,
}
fn adopt(prepared: PreparedOutput, c: &mut Meter<'_, '_>) -> S<PendingOutput> {
    let PreparedOutput { quote, values } = prepared;
    c.phase(Ph::Adopt, Kind::BeforeAdopt)?;
    let ptr = values.as_ptr();
    use MeteredDenseAdoptErrorV1 as E;
    use MeteredDenseAdoptEventV1 as Event;
    let dense = Dense::from_owned_f64_metered(
        [quote.n, quote.p],
        values,
        Policy::default(),
        &mut |event| {
            match event {
                Event::BeforeMetadata => c.charge(G::AdoptMetadata, Co::default()),
                Event::BeforeWord { index } => {
                    c.charge(G::AdoptWord, output_word(index))?;
                    c.progress.adoption_attempts += 1;
                    Ok(())
                }
                Event::WordCompleted { index } => {
                    // Helper's internal finite read has actually succeeded.
                    if c.coords.output_word != Some(index as u64) {
                        return Err(c.identity());
                    }
                    c.progress.adoption_completed += 1;
                    Ok(())
                }
                Event::BeforeBuild => c.charge(G::AdoptBuild, Co::default()),
            }
        },
    )
    .map_err(|e| match e {
        E::Observer(err) => err,
        E::Metadata => c.err("R_A04_SPLLTS_RESULT_ADOPT"),
        E::NonFinite { index, raw_word } => {
            c.coords = output_word(index);
            c.guard(
                "R_A04_SPLLTS_RESULT_ADOPT",
                "result_adopt_nonfinite",
                raw_word,
            )
        }
    })?;
    let out = Handle(Arc::new(Value::dense(dense)));
    let span = out
        .array_f64_span()
        .map_err(|_| c.err("R_A04_SPLLTS_RESULT_ADOPT"))?;
    let desc = out
        .array_descriptor()
        .map_err(|_| c.err("R_A04_SPLLTS_RESULT_ADOPT"))?;
    if span.as_ptr() != ptr
        || span.len() as u64 != quote.q
        || desc.rank != 2
        || desc.axes[..2] != [quote.n, quote.p]
        || desc.logical != quote.q
        || desc.backing_bytes != quote.output_bytes
        || desc.offset_elements != 0
        || desc.strides[..2] != [1, quote.n as i64]
        || desc.read_only_view
        || c.progress.adoption_completed != quote.q
        || c.progress.adoption_attempts != quote.q
    {
        return Err(c.err("R_A04_SPLLTS_RESULT_ADOPT"));
    }
    c.progress.output_adoptions += 1;
    c.phase(Ph::Adopt, Kind::AfterAdopt)?;
    Ok(PendingOutput { quote, output: out })
}
fn publish(pending: PendingOutput, c: &mut Meter<'_, '_>) -> S<(Handle, SparseLltSolveReceiptV1)> {
    let PendingOutput { quote, output } = pending;
    c.phase(Ph::Publish, Kind::BeforePublish)?;
    c.charge(G::FinalMetadata, Co::default())?;
    if !numerical_ok(&c.progress, &quote)
        || c.progress.adoption_attempts != quote.q
        || c.progress.adoption_completed != quote.q
        || c.progress.output_adoptions != 1
        || c.progress.scale_bits != Some(quote.factor.scale_bits)
    {
        return Err(c.identity());
    }
    let final_work = c.progress.work.checked_add(1).ok_or_else(|| c.overflow())?;
    if final_work < quote.work_floor || final_work > quote.work_upper_bound {
        return Err(c.identity());
    }
    let mut receipt = SparseLltSolveReceiptV1 {
        quote,
        progress: c.progress,
    };
    c.phase(Ph::Publish, Kind::Commit)?;
    receipt.progress = c.progress;
    Ok((output, receipt))
}
pub fn solve(
    factor: &SparseLltFactorV1,
    rhs: &Handle,
    limits: SparseLltSolveLimitsV1,
    cancel: &AtomicBool,
) -> S<(Handle, SparseLltSolveReceiptV1)> {
    solve_with_probe(factor, rhs, limits, &mut |_, _| {
        cancel.load(Ordering::Acquire)
    })
}
pub(super) fn solve_with_probe(
    factor: &SparseLltFactorV1,
    rhs: &Handle,
    l: SparseLltSolveLimitsV1,
    probe: &mut Probe<'_>,
) -> S<(Handle, SparseLltSolveReceiptV1)> {
    let mut c = Meter::new(LltSolveStageV1::Solve, l, probe);
    c.entry()?;
    c.phase = Ph::Admission;
    hard(&c)?;
    let b = metadata(factor, rhs, &c)?;
    c.progress.factor_owner_bytes = b.quote.factor_retained_bytes;
    c.progress.rhs_owner_bytes = b.quote.rhs_owner_bytes;
    c.progress.scale_bits = Some(b.quote.factor.scale_bits);
    c.progress.current_resident_bytes =
        add(&c, b.quote.factor_retained_bytes, b.quote.rhs_owner_bytes)?;
    c.progress.peak_resident_bytes = c.progress.current_resident_bytes;
    admit(&c, &b.quote)?;
    c.approved_resident = b.quote.resident_bytes;
    c.open()?;
    c.poll(Kind::Admitted, Co::default())?;
    let prepared = numeric(b, &mut c)?;
    let pending = adopt(prepared, &mut c)?;
    publish(pending, &mut c)
}
// Actual logical roles: public quote, borrowed plan/source/RHS metadata,
// numerical vector header and scalar cursors, then consumed binding followed
// by adoption observer / private Dense and Arc shells, and final receipt.
// No claim of physical stack/RSS/allocator metadata; no diagnostic heap boxes.
use std::mem::size_of;
const META_BOUND: usize = META as usize;
const OBSERVERS: usize = 2 * size_of::<LltSolveEventV1>() + 256;
const BASE: usize =
    size_of::<Meter<'static, 'static>>() + size_of::<Binding<'static>>() + OBSERVERS;
const _: () = assert!(
    BASE + size_of::<Vec<f64>>() + size_of::<&mut [f64]>() + size_of::<SparseLltSolveErrorV1>()
        <= META_BOUND
);
const _: () = assert!(
    size_of::<Meter<'static, 'static>>()
        + size_of::<NumericPlanBorrowV1<'static>>()
        + size_of::<NativeAffine<'static>>()
        + size_of::<DenseArrayDescriptorV1>()
        + size_of::<SparseLltSolveQuoteV1>()
        + size_of::<SparseLltSolveErrorV1>()
        + OBSERVERS
        <= META_BOUND
);
const _: () = assert!(
    size_of::<Meter<'static, 'static>>()
        + size_of::<PreparedOutput>()
        + size_of::<MeteredDenseAdoptErrorV1<SparseLltSolveErrorV1>>()
        + size_of::<MeteredDenseAdoptEventV1>()
        + size_of::<Dense>()
        + size_of::<Value>()
        + 2 * size_of::<Handle>()
        + size_of::<DenseArrayDescriptorV1>()
        + size_of::<SparseLltSolveErrorV1>()
        + OBSERVERS
        <= META_BOUND
);
const _: () = assert!(
    size_of::<Meter<'static, 'static>>()
        + size_of::<PendingOutput>()
        + size_of::<SparseLltSolveReceiptV1>()
        + size_of::<SparseLltSolveErrorV1>()
        + size_of::<Handle>()
        + OBSERVERS
        <= META_BOUND
);

#[cfg(test)]
mod resource_regression_tests;

#[cfg(test)]
#[path = "sparse_llt_solve_v1_public_tests.rs"]
mod public_tests;
