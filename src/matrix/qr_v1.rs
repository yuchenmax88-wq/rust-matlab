//! Bounded reusable ordinary finite-F64 column-pivoted Householder QR.
#![allow(clippy::result_large_err)] // fixed typed error/actual prefix, no heap
use super::factor_native::{
    NativeAffine, NormError, ReserveError, ScanEvent, exact_reserve, normalize, scan_words,
};
pub use super::factor_v1::LuLimitsV1 as QrLimitsV1;
use super::factor_v1::{MAX_PAYLOAD, MAX_RESIDENT, MAX_RESPONSE, MAX_WORK};
use crate::content_digest::StreamSha;
pub const ALGORITHM: &str = "dense-qr-cp-householder-v1";
pub const PROFILE: &str = "ordinary-f64-v1";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrStageV1 {
    Factor,
    Solve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrPhaseV1 {
    Entry,
    Admission,
    Admitted,
    ScanChunk,
    SourceHeader,
    SourceColumnChunk,
    SourceFinalize,
    BeforeAlloc,
    PermInit,
    PackColumnChunk,
    CandidateMaxChunk,
    CandidateSumChunk,
    PivotDecision,
    FullSwapChunk,
    ReflectorPrepare,
    TailZeroChunk,
    TailPackChunk,
    TrailingDotChunk,
    TrailingUpdateChunk,
    FactorHeader,
    PermDigest,
    TauDigest,
    PackedDigestColumnChunk,
    FactorFinalize,
    NormalizeChunk,
    ReflectorDecision,
    ApplyDotChunk,
    ApplyUpdateChunk,
    ResidualMaxChunk,
    ResidualSumChunk,
    ResidualFinalize,
    BackRow,
    BackTermChunk,
    OutputInitChunk,
    ScatterChunk,
    BeforeAdoptX,
    AfterAdoptX,
    BeforeAdoptResidual,
    AfterAdoptResidual,
    Commit,
    RankTailChunk,
    CodZeroPublish,
    CodGatherChunk,
    CodForwardRow,
    CodForwardTermChunk,
    CodReverseDecision,
    CodReverseDotChunk,
    CodReverseUpdateChunk,
    CodCopyChunk,
    CodScatterChunk,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct QrArithmeticCountsV1<W = u32> {
    pub normalize_divide: W,
    pub norm_divide: W,
    pub norm_square: W,
    pub norm_add: W,
    pub norm_sqrt: W,
    pub norm_rescale: W,
    pub rank_threshold: W,
    pub reflector_v0: W,
    pub reflector_tail_divide: W,
    pub reflector_tau_ratio: W,
    pub reflector_tau_subtract: W,
    pub reflector_dot_product: W,
    pub reflector_dot_add: W,
    pub reflector_gamma: W,
    pub reflector_head_subtract: W,
    pub reflector_tail_product: W,
    pub reflector_tail_subtract: W,
    pub residual_rescale: W,
    pub back_product: W,
    pub back_add: W,
    pub back_numerator: W,
    pub back_divide: W,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct QrCountsV1<W = u32> {
    pub owner_scan_words: W,
    pub visible_scale_words: W,
    pub normalization_attempts: W,
    pub normalized_words: W,
    pub norm_calls: W,
    pub norm_max_words: W,
    pub norm_scaled_words: W,
    pub norm_zero_returns: W,
    pub candidate_norms: W,
    pub pivot_comparisons: W,
    pub full_column_swap_pairs: W,
    pub permutation_swaps: W,
    pub identity_reflectors: W,
    pub nontrivial_reflectors: W,
    pub pivots_completed: W,
    pub identity_applications_skipped: W,
    pub reflector_applications: W,
    pub back_rows_completed: W,
    pub scatter_words: W,
    pub staged_columns: W,
    pub arithmetic: QrArithmeticCountsV1<W>,
    pub polls: W,
    pub affine_reads: W,
    pub tail_zero_words: W,
    pub output_init_words: W,
    pub source_hash_bytes: W,
    pub factor_hash_bytes: W,
    pub packed_capacity_bytes: W,
    pub tau_capacity_bytes: W,
    pub perm_capacity_bytes: W,
    pub scratch_capacity_bytes: W,
    pub x_capacity_bytes: W,
    pub residual_capacity_bytes: W,
    pub output_adopt_scan_words: W,
    pub residual_adopt_scan_words: W,
    pub output_adoptions: W,
    pub residual_adoptions: W,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct Coords {
    pub physical_word: Option<u64>,
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub pivot: Option<u64>,
    pub rhs_col: Option<u64>,
    pub term: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QrErrorV1<W = u32> {
    pub code: &'static str,
    pub stage: QrStageV1,
    pub phase: QrPhaseV1,
    pub physical_word: Option<u64>,
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub pivot: Option<u64>,
    pub rhs_col: Option<u64>,
    pub term: Option<u64>,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub counts_prefix: QrCountsV1<W>,
}
impl<W: std::fmt::Debug> std::fmt::Display for QrErrorV1<W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl<W: std::fmt::Debug> std::error::Error for QrErrorV1<W> {}
pub type QrWideCountsV1 = QrCountsV1<u64>;
pub type QrWideErrorV1 = QrErrorV1<u64>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrRankReasonV2 {
    FullColumnRank,
    Threshold,
    ZeroScale,
    FullRowRank,
}
impl QrRankReasonV2 {
    pub fn label(self) -> &'static str {
        match self {
            Self::FullColumnRank => "full-column-rank",
            Self::Threshold => "threshold",
            Self::ZeroScale => "zero-scale",
            Self::FullRowRank => "full-row-rank",
        }
    }
    fn code(self) -> u64 {
        match self {
            Self::FullColumnRank => 0,
            Self::Threshold => 1,
            Self::ZeroScale => 2,
            Self::FullRowRank => 3,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QrRankDecisionV2 {
    pub numerical_rank: u64,
    pub rank_reason: QrRankReasonV2,
    pub original_scale_bits: u64,
    pub stopping_pivot_norm_bits: Option<u64>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QrRankProgressV2 {
    pub completed_rank: u64,
    pub padded_words: u64,
    pub decision: Option<QrRankDecisionV2>,
}
pub(crate) trait RankPolicy {
    fn progress(&mut self) -> Option<&mut QrRankProgressV2>;
    fn set_original_scale(&mut self, _bits: u64) {}
    fn original_scale(&self) -> u64 {
        0
    }
}
pub(crate) struct StrictRank;
impl RankPolicy for StrictRank {
    fn progress(&mut self) -> Option<&mut QrRankProgressV2> {
        None
    }
}
#[derive(Default)]
pub(crate) struct RankedPolicy {
    pub progress: QrRankProgressV2,
    original_scale: u64,
}
impl RankPolicy for RankedPolicy {
    fn progress(&mut self) -> Option<&mut QrRankProgressV2> {
        Some(&mut self.progress)
    }
    fn set_original_scale(&mut self, bits: u64) {
        self.original_scale = bits;
    }
    fn original_scale(&self) -> u64 {
        self.original_scale
    }
}

pub(crate) type R<T, W = u32> = Result<T, QrErrorV1<W>>;
pub(crate) trait Counter: Copy + Default + std::fmt::Debug + Into<u64> {
    fn add(self, v: u64) -> Option<Self>;
    #[cfg(test)]
    fn rank_tail_hook(
        _offset: u64,
        _elements: u64,
        _rank: u64,
        _counts: QrCountsV1<Self>,
        _padded_words: u64,
    ) {
    }
    #[cfg(test)]
    fn native_poll(
        _stage: QrStageV1,
        _phase: QrPhaseV1,
        _coords: Coords,
        _counts: QrCountsV1<Self>,
    ) {
    }
}
impl Counter for u32 {
    fn add(self, v: u64) -> Option<Self> {
        self.checked_add(u32::try_from(v).ok()?)
    }
}
impl Counter for u64 {
    fn add(self, v: u64) -> Option<Self> {
        self.checked_add(v)
    }
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    fn rank_tail_hook(
        offset: u64,
        elements: u64,
        rank: u64,
        counts: QrWideCountsV1,
        padded_words: u64,
    ) {
        crate::resource_context_v1::ledger_v1::native_dense_qr_rank_tail_test(
            offset,
            elements,
            rank,
            counts,
            padded_words,
        )
    }
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    fn native_poll(stage: QrStageV1, phase: QrPhaseV1, coords: Coords, counts: QrWideCountsV1) {
        crate::resource_context_v1::ledger_v1::native_dense_qr_poll_test(
            stage, phase, coords, counts,
        );
    }
}
macro_rules! count {($c:ident,$($field:ident).+,$v:expr)=>{{
 $c.counts.$($field).+ = $c.counts.$($field).+.add($v).ok_or_else(||overflow($c))?;
}};}

#[derive(Clone, Copy)]
pub(crate) struct Context<W = u32> {
    pub stage: QrStageV1,
    pub counts: QrCountsV1<W>,
}
impl<W: Counter> Context<W> {
    pub fn new(stage: QrStageV1) -> Self {
        Self {
            stage,
            counts: QrCountsV1::default(),
        }
    }
    pub fn error(
        &self,
        code: &'static str,
        phase: QrPhaseV1,
        pos: Coords,
        operation: Option<&'static str>,
        raw_word: Option<u64>,
    ) -> QrErrorV1<W> {
        QrErrorV1 {
            code,
            stage: self.stage,
            phase,
            physical_word: pos.physical_word,
            row: pos.row,
            col: pos.col,
            pivot: pos.pivot,
            rhs_col: pos.rhs_col,
            term: pos.term,
            operation,
            raw_word,
            counts_prefix: self.counts,
        }
    }
    pub fn admission(&self, code: &'static str) -> QrErrorV1<W> {
        self.error(code, QrPhaseV1::Admission, Coords::default(), None, None)
    }
    pub fn poll(
        &mut self,
        phase: QrPhaseV1,
        pos: Coords,
        poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    ) -> R<(), W> {
        count!(self, polls, 1);
        #[cfg(test)]
        W::native_poll(self.stage, phase, pos, self.counts);
        if poll(phase, pos) {
            Err(self.error("R_CANCELLED", phase, pos, None, None))
        } else {
            Ok(())
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QrFactorQuoteV1 {
    pub m: u64,
    pub n: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub tau_bytes: u64,
    pub permutation_bytes: u64,
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub full_scan: u64,
    pub visible_scale: u64,
    pub pack_norm: u64,
    pub affine: u64,
    pub candidate_norm: u64,
    pub candidate_select: u64,
    pub perm_init: u64,
    pub swap_max: u64,
    pub reflector_tail_zero: u64,
    pub tail_pack: u64,
    pub scalar: u64,
    pub trailing_apply: u64,
    pub source_hash: u64,
    pub factor_hash: u64,
    pub source_hash_bytes: u64,
    pub factor_hash_bytes: u64,
    pub source_hash_blocks: u64,
    pub factor_hash_blocks: u64,
    pub metadata: u64,
    pub poll: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QrSolveQuoteV1 {
    pub m: u64,
    pub n: u64,
    pub p: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub tau_bytes: u64,
    pub permutation_bytes: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub rhs_full_bytes: u64,
    pub rhs_additional_resident_bytes: u64,
    pub scratch_bytes: u64,
    pub output_bytes: u64,
    pub residual_bytes: u64,
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub scan: u64,
    pub normalization: u64,
    pub affine: u64,
    pub reflector_decisions: u64,
    pub apply: u64,
    pub residual_norm: u64,
    pub residual_rescale: u64,
    pub back_terms: u64,
    pub back_cell: u64,
    pub output_init: u64,
    pub scatter: u64,
    pub adoption: u64,
    pub metadata: u64,
    pub poll: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QrFactorReceiptV1 {
    pub counts: QrCountsV1,
    pub reserved_work: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub tau_bytes: u64,
    pub permutation_bytes: u64,
    pub factor_numeric_resident_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QrSolveReceiptV1 {
    pub counts: QrCountsV1,
    pub reserved_work: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub rhs_full_bytes: u64,
    pub rhs_additional_resident_bytes: u64,
    pub scratch_bytes: u64,
    pub output_bytes: u64,
    pub residual_bytes: u64,
    pub solve_numeric_resident_bytes: u64,
}
pub(crate) struct Packed {
    m: usize,
    n: usize,
    scale: f64,
    initial: f64,
    threshold: f64,
    source_digest: [u8; 32],
    factor_digest: [u8; 32],
    words: Vec<f64>,
    tau: Vec<f64>,
    perm: Vec<u64>,
}
#[derive(Clone, Copy)]
pub(crate) struct PackedSeed {
    scale: f64,
    source_digest: [u8; 32],
}
#[derive(Clone, Copy)]
pub(crate) struct PackedMeta {
    m: usize,
    n: usize,
    scale: f64,
    initial: f64,
    threshold: f64,
    source_digest: [u8; 32],
    factor_digest: [u8; 32],
}
impl PackedMeta {
    pub(crate) fn m(self) -> usize {
        self.m
    }
    pub(crate) fn n(self) -> usize {
        self.n
    }
    pub(crate) fn scale(self) -> f64 {
        self.scale
    }
    pub(crate) fn initial(self) -> f64 {
        self.initial
    }
    pub(crate) fn threshold(self) -> f64 {
        self.threshold
    }
    pub(crate) fn source_digest(self) -> [u8; 32] {
        self.source_digest
    }
    pub(crate) fn factor_digest(self) -> [u8; 32] {
        self.factor_digest
    }
    pub(crate) fn borrow<'a>(
        self,
        words: &'a [f64],
        tau: &'a [f64],
        perm: &'a [u64],
    ) -> Option<PackedRef<'a>> {
        self.borrow_ranked(words, tau, perm, None)
    }
    pub(crate) fn borrow_ranked<'a>(
        self,
        words: &'a [f64],
        tau: &'a [f64],
        perm: &'a [u64],
        rank: Option<&QrRankDecisionV2>,
    ) -> Option<PackedRef<'a>> {
        let rank_ok = match rank {
            None => self.initial.is_finite() && self.initial > 0.,
            Some(r) => {
                let orig = f64::from_bits(r.original_scale_bits);
                let stop = r.stopping_pivot_norm_bits.map(f64::from_bits);
                match r.rank_reason {
                    QrRankReasonV2::FullColumnRank | QrRankReasonV2::FullRowRank => {
                        (self.m < self.n) == matches!(r.rank_reason, QrRankReasonV2::FullRowRank)
                            && r.numerical_rank == self.m.min(self.n) as u64
                            && r.original_scale_bits == self.scale.to_bits()
                            && self.initial.is_finite()
                            && self.initial > 0.
                            && stop.is_none()
                    }
                    QrRankReasonV2::Threshold => {
                        r.numerical_rank < self.m.min(self.n) as u64
                            && orig.is_finite()
                            && orig > 0.
                            && r.original_scale_bits == self.scale.to_bits()
                            && self.initial.is_finite()
                            && self.initial > 0.
                            && stop.is_some_and(|v| v.is_finite() && v >= 0. && v <= self.threshold)
                    }
                    QrRankReasonV2::ZeroScale => {
                        r.numerical_rank == 0
                            && r.original_scale_bits == 0
                            && self.scale.to_bits() == 1.0f64.to_bits()
                            && self.initial.to_bits() == 0
                            && self.threshold.to_bits() == 0
                            && r.stopping_pivot_norm_bits == Some(0)
                    }
                }
            }
        };
        (rank_ok
            && (rank.is_some() || self.m >= self.n)
            && self.m > 0
            && self.n > 0
            && self.m.checked_mul(self.n) == Some(words.len())
            && tau.len() == self.n
            && perm.len() == self.n
            && self.scale.is_finite()
            && self.scale > 0.
            && self.threshold.is_finite()
            && self.threshold >= 0.)
            .then_some(PackedRef {
                m: self.m,
                n: self.n,
                scale: self.scale,
                words,
                tau,
                perm,
            })
    }
}
pub(crate) struct PackedRef<'a> {
    m: usize,
    n: usize,
    scale: f64,
    words: &'a [f64],
    tau: &'a [f64],
    perm: &'a [u64],
}
impl Packed {
    fn borrow(&self) -> PackedRef<'_> {
        PackedRef {
            m: self.m,
            n: self.n,
            scale: self.scale,
            words: &self.words,
            tau: &self.tau,
            perm: &self.perm,
        }
    }
    pub fn m(&self) -> usize {
        self.m
    }
    pub fn n(&self) -> usize {
        self.n
    }
    pub fn scale(&self) -> f64 {
        self.scale
    }
    pub fn initial_max_norm(&self) -> f64 {
        self.initial
    }
    pub fn rank_threshold(&self) -> f64 {
        self.threshold
    }
    pub fn source_digest(&self) -> [u8; 32] {
        self.source_digest
    }
    pub fn factor_digest(&self) -> [u8; 32] {
        self.factor_digest
    }
    pub fn capacities(&self) -> (u64, u64, u64) {
        (
            8 * self.words.capacity() as u64,
            8 * self.tau.capacity() as u64,
            8 * self.perm.capacity() as u64,
        )
    }
    pub fn identity_ok(&self) -> bool {
        self.m >= self.n
            && self.n > 0
            && self.m.checked_mul(self.n) == Some(self.words.len())
            && self.words.len() == self.words.capacity()
            && self.tau.len() == self.n
            && self.tau.capacity() == self.n
            && self.perm.len() == self.n
            && self.perm.capacity() == self.n
            && self.scale.is_finite()
            && self.scale > 0.0
            && self.initial.is_finite()
            && self.initial > 0.0
            && self.threshold.is_finite()
            && self.threshold >= 0.0
    }
    #[cfg(test)]
    pub(crate) fn witness(&self) -> (&[f64], &[f64], &[u64]) {
        (&self.words, &self.tau, &self.perm)
    }
}
const _: () = assert!(std::mem::size_of::<QrErrorV1>() <= 640);
const _: () = assert!(
    std::mem::size_of::<QrFactorQuoteV1>() + std::mem::size_of::<QrFactorReceiptV1>() <= 768
);
const _: () =
    assert!(std::mem::size_of::<QrSolveQuoteV1>() + std::mem::size_of::<QrSolveReceiptV1>() <= 768);
const _: () = assert!(std::mem::size_of::<Context>() + std::mem::size_of::<StreamSha>() <= 384);
pub(crate) fn validate_limits(l: QrLimitsV1, c: &Context) -> R<()> {
    if l.resident_bytes > MAX_RESIDENT
        || l.work > MAX_WORK
        || l.payload_bytes > MAX_PAYLOAD
        || l.response_bytes > MAX_RESPONSE
    {
        return Err(c.admission("R_A04_QR_CAPABILITY"));
    }
    Ok(())
}
pub(crate) fn admit(
    c: &Context,
    l: QrLimitsV1,
    resident: u64,
    work: u64,
    payload: u64,
    response: u64,
) -> R<()> {
    for (need, cap, code) in [
        (resident, l.resident_bytes, "R_A04_QR_BACKING_LIMIT"),
        (work, l.work, "R_A04_QR_WORK_LIMIT"),
        (payload, l.payload_bytes, "R_A04_QR_PAYLOAD_LIMIT"),
        (response, l.response_bytes, "R_A04_QR_RESPONSE_LIMIT"),
    ] {
        if need > cap {
            return Err(c.admission(code));
        }
    }
    Ok(())
}
fn overflow<W: Counter>(c: &Context<W>) -> QrErrorV1<W> {
    c.admission("R_A04_QR_RESOURCE_OVERFLOW")
}
fn add<W: Counter>(c: &Context<W>, a: u64, b: u64) -> R<u64, W> {
    a.checked_add(b).ok_or_else(|| overflow(c))
}
fn sub<W: Counter>(c: &Context<W>, a: u64, b: u64) -> R<u64, W> {
    a.checked_sub(b).ok_or_else(|| overflow(c))
}
fn mul<W: Counter>(c: &Context<W>, a: u64, b: u64) -> R<u64, W> {
    a.checked_mul(b).ok_or_else(|| overflow(c))
}
fn sum<W: Counter>(c: &Context<W>, x: &[u64]) -> R<u64, W> {
    x.iter().try_fold(0, |a, &b| add(c, a, b))
}
fn chunks(n: u64) -> u64 {
    n.div_ceil(256)
}
fn hash_price<W: Counter>(c: &Context<W>, n: u64) -> R<(u64, u64), W> {
    let blocks = add(c, n, 9)?.div_ceil(64);
    Ok((add(c, n, mul(c, 64, blocks)?)?, blocks))
}
#[derive(Default)]
struct Stats {
    q: u64,
    v: u64,
    t: u64,
    u: u64,
    d: u64,
    cc_h: u64,
    c_h: u64,
    c_t: u64,
    sc_h: u64,
    c_s: u64,
}
// Constant-time exact grouped prefix, checked before any numerical scan.
fn chunk_prefix(x: u128) -> Option<(u128, u128)> {
    let q = x / 256;
    let r = x % 256;
    let tri = q.checked_mul(q + 1)? / 2;
    let cube = if q == 0 {
        0
    } else {
        q.checked_mul(q + 1)?.checked_mul(q - 1)? / 3
    };
    let c = 256u128
        .checked_mul(tri)?
        .checked_add(r.checked_mul(q + 1)?)?;
    let j = 65536u128
        .checked_mul(cube)?
        .checked_add(32896u128.checked_mul(tri)?)?
        .checked_add(
            (q + 1).checked_mul(
                256u128
                    .checked_mul(q)?
                    .checked_mul(r)?
                    .checked_add(r.checked_mul(r + 1)? / 2)?,
            )?,
        )?;
    Some((c, j))
}
// The same concrete old shell contains either rectangular phase:
// scalar: m,n,d,down,a,b,s1,s2 and at most four checked-expression
// operands, plus narrowed values and their returned five-word tuple;
// prefix: m,down,a,b,cm,jm,ca,ja,c_h,c_t (d,n and s1/s2 are
// finished), seven chunk_prefix scalars, three expression operands,
// and the five already narrowed scalar sums. The Option prefix pair,
// context, Stats and outer Result are separately retained below.
const QR_RECT_STATS_SCALAR_ROLE: usize =
    (6 + 2 + 4) * std::mem::size_of::<u128>() + 2 * std::mem::size_of::<[u64; 5]>();
const QR_RECT_STATS_PREFIX_ROLE: usize =
    (10 + 7 + 3) * std::mem::size_of::<u128>() + std::mem::size_of::<[u64; 5]>();
const QR_RECT_STATS_LOCAL_ROLE: usize = if QR_RECT_STATS_SCALAR_ROLE > QR_RECT_STATS_PREFIX_ROLE {
    QR_RECT_STATS_SCALAR_ROLE
} else {
    QR_RECT_STATS_PREFIX_ROLE
};
const _: () = assert!(QR_RECT_STATS_LOCAL_ROLE <= 25 * std::mem::size_of::<u128>());
pub(crate) const QR_QUOTE_STATS_ROLE: usize = std::mem::size_of::<Stats>()
    + std::mem::size_of::<R<Stats, u64>>()
    + 25 * std::mem::size_of::<u128>()
    + std::mem::size_of::<Option<(u128, u128)>>()
    + std::mem::size_of::<&Context<u64>>();
fn stats<W: Counter>(c: &Context<W>, m: u64, n: u64) -> R<Stats, W> {
    let calculate = || -> Option<Stats> {
        let m = u128::from(m);
        let n = u128::from(n);
        let d = m.min(n);
        let down = d.checked_sub(1)?;
        let a = m.checked_sub(d)?.checked_add(1)?;
        let b = n.checked_sub(d)?.checked_add(1)?;
        let narrow = |x| u64::try_from(x).ok();
        // The old tall case b=1 gives the same grouped polynomial. Narrow
        // the five scalar sums before visiting the chunk-prefix routine.
        let (q, v, t, u, di) = {
            let s1 = d.checked_mul(down)? / 2;
            let s2 = d.checked_mul(down)?.checked_mul(2 * d - 1)? / 6;
            let q = narrow(d.checked_mul(b)?.checked_add(s1)?)?;
            let v = narrow(
                d.checked_mul(a)?
                    .checked_mul(b)?
                    .checked_add(a.checked_add(b)?.checked_mul(s1)?)?
                    .checked_add(s2)?,
            )?;
            let t = narrow(d.checked_mul(a - 1)?.checked_add(s1)?)?;
            let u = narrow(d.checked_mul(b - 1)?.checked_add(s1)?)?;
            let di = narrow(
                d.checked_mul(a - 1)?
                    .checked_mul(b - 1)?
                    .checked_add(a.checked_add(b)?.checked_sub(2)?.checked_mul(s1)?)?
                    .checked_add(s2)?,
            )?;
            (q, v, t, u, di)
        };
        let (cm, jm) = chunk_prefix(m)?;
        let (ca, ja) = chunk_prefix(a - 1)?;
        let c_h = cm.checked_sub(ca)?;
        let c_t =
            chunk_prefix(m - 1)?
                .0
                .checked_sub(if a == 1 { 0 } else { chunk_prefix(a - 2)?.0 })?;
        let c_s = chunk_prefix(down)?.0;
        let offset = jm.checked_sub(ja)?.checked_sub(a.checked_mul(c_h)?)?;
        let cc_h = b.checked_mul(c_h)?.checked_add(offset)?;
        let sc_h = cc_h.checked_sub(c_h)?;
        Some(Stats {
            q,
            v,
            t,
            u,
            d: di,
            cc_h: narrow(cc_h)?,
            c_h: narrow(c_h)?,
            c_t: narrow(c_t)?,
            sc_h: narrow(sc_h)?,
            c_s: narrow(c_s)?,
        })
    };
    calculate().ok_or_else(|| overflow(c))
}
#[inline(always)]
pub(crate) fn factor_price<W: Counter>(
    c: &Context<W>,
    m: u64,
    n: u64,
    r_a: u64,
) -> R<QrFactorQuoteV1, W> {
    if m < n {
        return Err(overflow(c));
    }
    factor_price_rect(c, m, n, r_a)
}
fn factor_price_rect<W: Counter>(
    c: &Context<W>,
    m: u64,
    n: u64,
    r_a: u64,
) -> R<QrFactorQuoteV1, W> {
    let z = stats(c, m, n)?;
    let l = mul(c, m, n)?;
    let source_retained_full_bytes = mul(c, 8, r_a)?;
    let packed_bytes = mul(c, 8, l)?;
    let tau_bytes = mul(c, 8, n)?;
    let permutation_bytes = tau_bytes;
    let resident_bytes = sum(
        c,
        &[
            source_retained_full_bytes,
            packed_bytes,
            tau_bytes,
            permutation_bytes,
        ],
    )?;
    let payload_bytes = add(c, resident_bytes, 2048)?;
    let response_bytes = 0;
    let full_scan = r_a;
    let visible_scale = mul(c, 2, l)?;
    let pack_norm = mul(c, 5, l)?;
    let affine = mul(c, 16, l)?;
    let candidate_norm = add(c, mul(c, 8, z.v)?, mul(c, 4, z.q)?)?;
    let candidate_select = mul(c, 3, z.q)?;
    let perm_init = n;
    let swap_max = mul(c, 3, mul(c, add(c, m, 1)?, m.min(sub(c, n, 1)?))?)?;
    let reflector_tail_zero = mul(c, 2, z.t)?;
    let tail_pack = mul(c, 5, z.t)?;
    let scalar = mul(c, 20, m.min(n))?;
    let trailing_apply = add(c, mul(c, 6, z.u)?, mul(c, 9, z.d)?)?;
    let source_hash_bytes = add(c, 35, packed_bytes)?;
    let factor_hash_bytes = sum(c, &[84, tau_bytes, permutation_bytes, packed_bytes])?;
    let (source_hash, source_hash_blocks) = hash_price(c, source_hash_bytes)?;
    let (factor_hash, factor_hash_blocks) = hash_price(c, factor_hash_bytes)?;
    let metadata = add(c, 1536, mul(c, 64, n)?)?;
    let poll = sum(
        c,
        &[
            8,
            chunks(r_a),
            mul(c, 3, mul(c, n, chunks(m))?)?,
            mul(c, 3, chunks(n))?,
            mul(c, 2, z.cc_h)?,
            mul(c, m.min(sub(c, n, 1)?), chunks(m))?,
            mul(c, 2, m.min(n))?,
            mul(c, 2, z.c_t)?,
            mul(c, 2, z.sc_h)?,
        ],
    )?;
    let work = sum(
        c,
        &[
            full_scan,
            visible_scale,
            pack_norm,
            affine,
            candidate_norm,
            candidate_select,
            perm_init,
            swap_max,
            reflector_tail_zero,
            tail_pack,
            scalar,
            trailing_apply,
            source_hash,
            factor_hash,
            metadata,
            poll,
        ],
    )?;
    Ok(QrFactorQuoteV1 {
        m,
        n,
        source_retained_full_bytes,
        packed_bytes,
        tau_bytes,
        permutation_bytes,
        resident_bytes,
        work,
        payload_bytes,
        response_bytes,
        full_scan,
        visible_scale,
        pack_norm,
        affine,
        candidate_norm,
        candidate_select,
        perm_init,
        swap_max,
        reflector_tail_zero,
        tail_pack,
        scalar,
        trailing_apply,
        source_hash,
        factor_hash,
        source_hash_bytes,
        factor_hash_bytes,
        source_hash_blocks,
        factor_hash_blocks,
        metadata,
        poll,
    })
}
pub(crate) fn solve_price<W: Counter>(
    c: &Context<W>,
    shape: [u64; 3],
    owners: [u64; 2],
    shared: bool,
) -> R<QrSolveQuoteV1, W> {
    let [m, n, p] = shape;
    let [r_a, r_b] = owners;
    if m < n {
        return Err(overflow(c));
    }
    let z = stats(c, m, n)?;
    let l = mul(c, m, n)?;
    let mp = mul(c, m, p)?;
    let np = mul(c, n, p)?;
    let tail = sub(c, m, n)?;
    let source_retained_full_bytes = mul(c, 8, r_a)?;
    let packed_bytes = mul(c, 8, l)?;
    let tau_bytes = mul(c, 8, n)?;
    let permutation_bytes = tau_bytes;
    let rhs_full_bytes = mul(c, 8, r_b)?;
    let rhs_additional_resident_bytes = if shared { 0 } else { rhs_full_bytes };
    let scratch_bytes = mul(c, 8, m)?;
    let output_bytes = mul(c, 8, np)?;
    let residual_bytes = mul(c, 8, p)?;
    let resident_bytes = sum(
        c,
        &[
            source_retained_full_bytes,
            packed_bytes,
            tau_bytes,
            permutation_bytes,
            rhs_additional_resident_bytes,
            scratch_bytes,
            output_bytes,
            residual_bytes,
        ],
    )?;
    let payload_bytes = add(c, resident_bytes, 2048)?;
    let response_bytes = 0;
    let scan = r_b;
    let normalization = mul(c, 5, mp)?;
    let affine = mul(c, 8, mp)?;
    let reflector_decisions = np;
    let apply = mul(c, p, add(c, mul(c, 6, n)?, mul(c, 9, z.t)?)?)?;
    let residual_norm = mul(c, p, add(c, mul(c, 8, tail)?, 4)?)?;
    let residual_rescale = mul(c, 5, p)?;
    let back_terms = mul(c, 4, mul(c, z.u, p)?)?;
    let back_cell = mul(c, 5, np)?;
    let output_init = np;
    let scatter = mul(c, 5, np)?;
    let adoption = add(c, np, p)?;
    let metadata = add(c, 1536, mul(c, 64, n)?)?;
    let per_rhs = sum(
        c,
        &[
            chunks(m),
            mul(c, 2, n)?,
            mul(c, 2, z.c_h)?,
            mul(c, 2, chunks(tail))?,
            1,
            z.c_s,
            mul(c, 2, chunks(n))?,
        ],
    )?;
    let poll = sum(c, &[8, chunks(r_b), mul(c, p, per_rhs)?])?;
    let work = sum(
        c,
        &[
            scan,
            normalization,
            affine,
            reflector_decisions,
            apply,
            residual_norm,
            residual_rescale,
            back_terms,
            back_cell,
            output_init,
            scatter,
            adoption,
            metadata,
            poll,
        ],
    )?;
    Ok(QrSolveQuoteV1 {
        m,
        n,
        p,
        source_retained_full_bytes,
        packed_bytes,
        tau_bytes,
        permutation_bytes,
        rhs_owner_shared_with_retained_a: shared,
        rhs_full_bytes,
        rhs_additional_resident_bytes,
        scratch_bytes,
        output_bytes,
        residual_bytes,
        resident_bytes,
        work,
        payload_bytes,
        response_bytes,
        scan,
        normalization,
        affine,
        reflector_decisions,
        apply,
        residual_norm,
        residual_rescale,
        back_terms,
        back_cell,
        output_init,
        scatter,
        adoption,
        metadata,
        poll,
    })
}
fn reserve<T, W: Counter>(len: usize, c: &Context<W>) -> R<Vec<T>, W> {
    exact_reserve(len).map_err(|e| {
        c.error(
            match e {
                ReserveError::Alloc => "R_A04_QR_ALLOC",
                ReserveError::Capacity => "R_A04_QR_CAPACITY",
            },
            QrPhaseV1::BeforeAlloc,
            Coords::default(),
            Some("allocate"),
            None,
        )
    })
}
pub(crate) fn factor_ranked_price<W: Counter>(
    c: &Context<W>,
    m: u64,
    n: u64,
    owner: u64,
) -> R<QrFactorQuoteV1, W> {
    let mut q = factor_price_rect(c, m, n, owner)?;
    let bytes = add(c, q.factor_hash_bytes, 41)?;
    let (price, blocks) = hash_price(c, bytes)?;
    q.work = sum(
        c,
        &[sub(c, q.work, q.factor_hash)?, price, n, chunks(n), 64],
    )?;
    q.factor_hash_bytes = bytes;
    q.factor_hash = price;
    q.factor_hash_blocks = blocks;
    q.metadata = add(c, q.metadata, 64)?;
    q.poll = add(c, q.poll, chunks(n))?;
    Ok(q)
}
pub(crate) fn solve_ranked_price<W: Counter>(
    c: &Context<W>,
    shape: [u64; 3],
    owners: [u64; 2],
    shared: bool,
) -> R<QrSolveQuoteV1, W> {
    let mut q = solve_price(c, shape, owners, shared)?;
    let [_, n, p] = shape;
    let residual = mul(c, 8, mul(c, n, p)?)?;
    let poll = mul(c, 2, mul(c, p, chunks(n))?)?;
    q.residual_norm = add(c, q.residual_norm, residual)?;
    q.poll = add(c, q.poll, poll)?;
    q.work = sum(c, &[q.work, residual, poll])?;
    Ok(q)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodViewCountsV1 {
    pub stored_reads: u64,
    pub implicit_zero_reads: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodSolveCountsV1 {
    pub gather_words: u64,
    pub gather_normalize_attempts: u64,
    pub gather_normalized_words: u64,
    pub forward_product_attempts: u64,
    pub forward_add_attempts: u64,
    pub forward_numerator_attempts: u64,
    pub forward_divide_attempts: u64,
    pub forward_rows_completed: u64,
    pub secondary_decisions: u64,
    pub secondary_applications: u64,
    pub secondary_identity_skips: u64,
    pub copy_words: u64,
    pub cod_scatter_words: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CodSolveQuoteV1 {
    pub work: u64,
    pub poll: u64,
    pub resident_bytes: u64,
    pub scratch_bytes: u64,
    pub output_bytes: u64,
    pub residual_bytes: u64,
    pub scan: u64,
    pub normalization: u64,
    pub affine: u64,
    pub primary_decisions: u64,
    pub primary_apply: u64,
    pub residual_norm: u64,
    pub residual_rescale: u64,
    pub output_init: u64,
    pub gather: u64,
    pub forward_terms: u64,
    pub forward_rows: u64,
    pub secondary_decisions: u64,
    pub secondary_apply: u64,
    pub copy: u64,
    pub scatter: u64,
    pub adoption: u64,
    pub metadata: u64,
}
pub(crate) fn factor_cod_price<W: Counter>(
    c: &Context<W>,
    n: u64,
    r: u64,
    physical: u64,
) -> R<QrFactorQuoteV1, W> {
    let mut q = factor_price(c, n, r, physical)?;
    let bytes = add(c, q.source_hash_bytes, 72)?;
    let (price, blocks) = hash_price(c, bytes)?;
    q.work = sum(c, &[sub(c, q.work, q.source_hash)?, price, 64])?;
    q.source_hash_bytes = bytes;
    q.source_hash = price;
    q.source_hash_blocks = blocks;
    q.metadata = add(c, q.metadata, 64)?;
    Ok(q)
}
pub(crate) const COD_SOLVE_QUOTE_ROLE: usize = std::mem::size_of::<CodSolveQuoteV1>()
    + std::mem::size_of::<R<CodSolveQuoteV1, u64>>()
    + std::mem::size_of::<[u64; 4]>()
    + std::mem::size_of::<[u64; 2]>()
    + std::mem::size_of::<bool>()
    + std::mem::size_of::<&Context<u64>>()
    + if QR_QUOTE_STATS_ROLE + std::mem::size_of::<Stats>() + 12 * std::mem::size_of::<u64>()
        > 30 * std::mem::size_of::<u64>() + std::mem::size_of::<[u64; 21]>()
    {
        QR_QUOTE_STATS_ROLE + std::mem::size_of::<Stats>() + 12 * std::mem::size_of::<u64>()
    } else {
        30 * std::mem::size_of::<u64>() + std::mem::size_of::<[u64; 21]>()
    };
pub(crate) fn solve_cod_price<W: Counter>(
    c: &Context<W>,
    shape: [u64; 4],
    owners: [u64; 2],
    shared: bool,
) -> R<CodSolveQuoteV1, W> {
    let [m, n, r, p] = shape;
    let [a, b] = owners;
    if n == 0 || m == 0 || r > m.min(n) || p == 0 {
        return Err(overflow(c));
    }
    let mn = mul(c, m, n)?;
    let nr = mul(c, n, r)?;
    let mp = mul(c, m, p)?;
    let np = mul(c, n, p)?;
    let rp = mul(c, r, p)?;
    let tail = sub(c, m, r)?;
    let (u, tm, tn, jm, jn, cf) = if r == 0 {
        (0, 0, 0, 0, 0, 0)
    } else {
        let z = stats(c, m, r)?;
        let z2 = stats(c, n, r)?;
        (z.u, z.t, z2.t, z.c_h, z2.c_h, z.c_s)
    };
    let scratch_bytes = mul(c, 8, if r == 0 { m } else { m.max(n) })?;
    let output_bytes = mul(c, 8, np)?;
    let residual_bytes = mul(c, 8, p)?;
    let resident_bytes = mul(
        c,
        8,
        sum(
            c,
            &[
                a,
                mn,
                mul(c, 2, n)?,
                nr,
                mul(c, 2, r)?,
                if shared { 0 } else { b },
                scratch_bytes / 8,
                np,
                p,
            ],
        )?,
    )?;
    let scan = b;
    let normalization = mul(c, 5, mp)?;
    let affine = mul(c, 8, mp)?;
    let primary_decisions = rp;
    let primary_apply = mul(c, p, add(c, mul(c, 6, r)?, mul(c, 9, tm)?)?)?;
    let residual_norm = mul(c, p, add(c, mul(c, 8, tail)?, 4)?)?;
    let residual_rescale = mul(c, 5, p)?;
    let output_init = np;
    let gather = mul(c, 8, rp)?;
    let forward_terms = mul(c, 4, mul(c, u, p)?)?;
    let forward_rows = mul(c, 5, rp)?;
    let secondary_decisions = rp;
    let secondary_apply = mul(c, p, add(c, mul(c, 6, r)?, mul(c, 9, tn)?)?)?;
    let (copy, scatter) = if r == 0 {
        (0, 0)
    } else {
        (mul(c, 2, np)?, mul(c, 5, np)?)
    };
    let adoption = add(c, np, p)?;
    let metadata = sum(c, &[1536, mul(c, 64, n)?, 64])?;
    let per = sum(
        c,
        &[
            chunks(m),
            r,
            mul(c, 2, jm)?,
            mul(c, 2, chunks(tail))?,
            1,
            chunks(n),
            chunks(r),
            r,
            cf,
            r,
            mul(c, 2, jn)?,
            if r > 0 { mul(c, 2, chunks(n))? } else { 0 },
        ],
    )?;
    let poll = sum(c, &[8, chunks(b), mul(c, p, per)?])?;
    let work = sum(
        c,
        &[
            scan,
            normalization,
            affine,
            primary_decisions,
            primary_apply,
            residual_norm,
            residual_rescale,
            output_init,
            gather,
            forward_terms,
            forward_rows,
            secondary_decisions,
            secondary_apply,
            copy,
            scatter,
            adoption,
            metadata,
            poll,
        ],
    )?;
    Ok(CodSolveQuoteV1 {
        work,
        poll,
        resident_bytes,
        scratch_bytes,
        output_bytes,
        residual_bytes,
        scan,
        normalization,
        affine,
        primary_decisions,
        primary_apply,
        residual_norm,
        residual_rescale,
        output_init,
        gather,
        forward_terms,
        forward_rows,
        secondary_decisions,
        secondary_apply,
        copy,
        scatter,
        adoption,
        metadata,
    })
}
// Native affine and the actual borrowed masked transpose use the identical
// physical scan, packing, normalization, CPQR and digest traversal.
pub(crate) trait QrSource {
    fn dims(&self) -> (usize, usize);
    fn owner(&self) -> &[f64];
    fn word(&self, i: usize, j: usize) -> Option<f64>;
    fn verified<W: Counter>(&self, _counts: &QrCountsV1<W>) -> bool {
        true
    }
    fn source_header<W: Counter>(&self, h: &mut StreamSha, c: &mut Context<W>) -> R<(), W> {
        let (m, n) = self.dims();
        source_bytes(h, b"NV-A04-QR-A-F64-v1\0", c)?;
        source_bytes(h, &(m as u64).to_le_bytes(), c)?;
        source_bytes(h, &(n as u64).to_le_bytes(), c)
    }
}
impl QrSource for NativeAffine<'_> {
    fn dims(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }
    fn owner(&self) -> &[f64] {
        self.owner
    }
    fn word(&self, i: usize, j: usize) -> Option<f64> {
        self.read(i, j)
    }
}
pub(crate) struct CodUpperTranspose<'a> {
    pub words: &'a [f64],
    pub m: usize,
    pub n: usize,
    pub r: usize,
    pub source_digest: &'a [u8; 32],
    pub factor_digest: &'a [u8; 32],
    pub counts: &'a std::cell::Cell<CodViewCountsV1>,
}
impl QrSource for CodUpperTranspose<'_> {
    fn dims(&self) -> (usize, usize) {
        (self.n, self.r)
    }
    fn owner(&self) -> &[f64] {
        self.words
    }
    fn word(&self, j: usize, i: usize) -> Option<f64> {
        if j >= self.n || i >= self.r {
            return None;
        }
        let mut c = self.counts.get();
        let w = if j < i {
            c.implicit_zero_reads = c.implicit_zero_reads.checked_add(1)?;
            0.
        } else {
            let w = *self.words.get(j.checked_mul(self.m)?.checked_add(i)?)?;
            c.stored_reads = c.stored_reads.checked_add(1)?;
            w
        };
        self.counts.set(c);
        Some(w)
    }
    fn verified<W: Counter>(&self, counts: &QrCountsV1<W>) -> bool {
        let logical = (self.n as u128) * (self.r as u128);
        let zeros = (self.r as u128) * (self.r.saturating_sub(1) as u128);
        let total = 2 * logical;
        let actual = self.counts.get();
        u128::from(counts.owner_scan_words.into()) == self.words.len() as u128
            && u128::from(counts.affine_reads.into()) == total
            && u128::from(actual.implicit_zero_reads) == zeros
            && u128::from(actual.stored_reads) == total - zeros
    }
    fn source_header<W: Counter>(&self, h: &mut StreamSha, c: &mut Context<W>) -> R<(), W> {
        source_bytes(h, b"NV-A04-QR-COD-T-v1\0", c)?;
        for d in [self.m, self.n, self.r] {
            source_bytes(h, &(d as u64).to_le_bytes(), c)?;
        }
        source_bytes(h, self.source_digest, c)?;
        source_bytes(h, self.factor_digest, c)
    }
}
fn scan<W: Counter, S: QrSource>(
    a: &S,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<(), W> {
    scan_words(a.owner(), c, |c, event| match event {
        ScanEvent::Chunk(start) => c.poll(
            QrPhaseV1::ScanChunk,
            Coords {
                physical_word: Some(start as u64),
                ..Coords::default()
            },
            poll,
        ),
        ScanEvent::Word {
            index,
            bits,
            finite,
        } => {
            count!(c, owner_scan_words, 1);
            if finite {
                Ok(())
            } else {
                let code = match c.stage {
                    QrStageV1::Factor => "R_A04_QR_A_NONFINITE",
                    QrStageV1::Solve => "R_A04_QR_B_NONFINITE",
                };
                Err(c.error(
                    code,
                    QrPhaseV1::ScanChunk,
                    Coords {
                        physical_word: Some(index as u64),
                        ..Coords::default()
                    },
                    Some("scan"),
                    Some(bits),
                ))
            }
        }
    })
}
fn fpos(i: Option<usize>, j: Option<usize>, k: Option<usize>) -> Coords {
    Coords {
        row: i.map(|x| x as u64),
        col: j.map(|x| x as u64),
        pivot: k.map(|x| x as u64),
        ..Coords::default()
    }
}
fn spos(i: Option<usize>, j: usize, k: Option<usize>, term: Option<usize>) -> Coords {
    Coords {
        row: i.map(|x| x as u64),
        rhs_col: Some(j as u64),
        pivot: k.map(|x| x as u64),
        term: term.map(|x| x as u64),
        ..Coords::default()
    }
}
fn at_row(pos: Coords, i: usize) -> Coords {
    Coords {
        row: Some(i as u64),
        ..pos
    }
}
fn read<W: Counter, S: QrSource>(
    a: &S,
    i: usize,
    j: usize,
    c: &mut Context<W>,
    phase: QrPhaseV1,
    pos: Coords,
) -> R<f64, W> {
    count!(c, affine_reads, 1);
    a.word(i, j)
        .ok_or_else(|| c.error("R_A04_QR_LAYOUT", phase, pos, None, None))
}
fn normalize_word<W: Counter>(
    v: f64,
    scale: f64,
    c: &mut Context<W>,
    phase: QrPhaseV1,
    pos: Coords,
) -> R<f64, W> {
    count!(c, arithmetic.normalize_divide, 1);
    normalize(v, scale).map_err(|e| {
        let (code, bits) = match (c.stage, e) {
            (QrStageV1::Factor, NormError::NonFinite(x)) => {
                ("R_A04_QR_A_NORMALIZATION_NONFINITE", x)
            }
            (QrStageV1::Factor, NormError::Erasure(x)) => ("R_A04_QR_A_NORMALIZATION_ERASURE", x),
            (QrStageV1::Solve, NormError::NonFinite(x)) => {
                ("R_A04_QR_B_NORMALIZATION_NONFINITE", x)
            }
            (QrStageV1::Solve, NormError::Erasure(x)) => ("R_A04_QR_B_NORMALIZATION_ERASURE", x),
        };
        c.error(code, phase, pos, Some("normalize_divide"), Some(bits))
    })
}
fn finite<W: Counter>(
    v: f64,
    c: &Context<W>,
    phase: QrPhaseV1,
    pos: Coords,
    op: &'static str,
) -> R<f64, W> {
    if v.is_finite() {
        return Ok(v);
    }
    let code = if matches!(
        phase,
        QrPhaseV1::ResidualMaxChunk | QrPhaseV1::ResidualSumChunk | QrPhaseV1::ResidualFinalize
    ) {
        "R_A04_QR_RESIDUAL_NONFINITE"
    } else {
        match c.stage {
            QrStageV1::Factor => "R_A04_QR_FACTOR_NONFINITE",
            QrStageV1::Solve => "R_A04_QR_SOLVE_NONFINITE",
        }
    };
    Err(c.error(code, phase, pos, Some(op), Some(v.to_bits())))
}
// Increment attempted operation immediately BEFORE the separately-rounded op.
macro_rules! rn {
    ($c:ident,$name:ident,$value:expr,$phase:expr,$pos:expr) => {{
        count!($c, arithmetic.$name, 1);
        let v = $value;
        finite(v, $c, $phase, $pos, stringify!($name))
    }};
}
#[derive(Clone, Copy)]
struct NormSite {
    pos: Coords,
    row0: usize,
    max: QrPhaseV1,
    sum: QrPhaseV1,
}
fn norm<W: Counter>(
    words: &[f64],
    site: NormSite,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<f64, W> {
    count!(c, norm_calls, 1);
    let mut scale = 0.0_f64;
    for (block, part) in words.chunks(256).enumerate() {
        let start = site.row0 + block * 256;
        c.poll(site.max, at_row(site.pos, start), poll)?;
        for &w in part {
            count!(c, norm_max_words, 1);
            scale = scale.max(w.abs());
        }
    }
    if scale == 0.0 {
        count!(c, norm_zero_returns, 1);
        return Ok(0.0);
    }
    let mut acc = 0.0_f64;
    for (block, part) in words.chunks(256).enumerate() {
        let start = site.row0 + block * 256;
        c.poll(site.sum, at_row(site.pos, start), poll)?;
        for (i, &w) in part.iter().enumerate() {
            count!(c, norm_scaled_words, 1);
            let pos = at_row(site.pos, start + i);
            let r = rn!(c, norm_divide, w / scale, site.sum, pos)?;
            let r2 = rn!(c, norm_square, r * r, site.sum, pos)?;
            acc = rn!(c, norm_add, acc + r2, site.sum, pos)?;
        }
    }
    let pos = at_row(site.pos, site.row0);
    let root = rn!(c, norm_sqrt, acc.sqrt(), site.sum, pos)?;
    rn!(c, norm_rescale, root * scale, site.sum, pos)
}
#[derive(Clone, Copy)]
struct ApplySite {
    k: usize,
    pos: Coords,
    dot: QrPhaseV1,
    update: QrPhaseV1,
}
// The actual nested norm/apply routines share one typed error result
// slot; their argument/site and scalar roles overlap the outer traversal.
pub(crate) const QR_TRAVERSE_NESTED_ROLE: usize = std::mem::size_of::<NormSite>()
    + std::mem::size_of::<ApplySite>()
    + 2 * std::mem::size_of::<&[f64]>()
    + std::mem::size_of::<&mut [f64]>()
    + std::mem::size_of::<&mut Context<u64>>()
    + std::mem::size_of::<&mut &std::sync::atomic::AtomicBool>()
    + std::mem::size_of::<R<f64, u64>>()
    + 5 * std::mem::size_of::<usize>()
    + 5 * std::mem::size_of::<f64>();
fn apply<W: Counter>(
    fcol: &[f64],
    tau: f64,
    x: &mut [f64],
    site: ApplySite,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<(), W> {
    if tau == 0.0 {
        count!(c, identity_applications_skipped, 1);
        return Ok(());
    }
    count!(c, reflector_applications, 1);
    let k = site.k;
    let m = x.len();
    let mut dot = 0.0;
    for start in (k..m).step_by(256) {
        c.poll(site.dot, at_row(site.pos, start), poll)?;
        for i in start..(start + 256).min(m) {
            if i == k {
                dot = x[k];
                continue;
            }
            let pos = at_row(site.pos, i);
            let prod = rn!(c, reflector_dot_product, fcol[i] * x[i], site.dot, pos)?;
            dot = rn!(c, reflector_dot_add, dot + prod, site.dot, pos)?;
        }
    }
    let mut gamma = 0.0;
    for start in (k..m).step_by(256) {
        c.poll(site.update, at_row(site.pos, start), poll)?;
        if start == k {
            gamma = rn!(
                c,
                reflector_gamma,
                tau * dot,
                site.update,
                at_row(site.pos, k)
            )?;
        }
        for i in start..(start + 256).min(m) {
            let pos = at_row(site.pos, i);
            if i == k {
                x[i] = rn!(c, reflector_head_subtract, x[i] - gamma, site.update, pos)?;
                continue;
            }
            let prod = rn!(c, reflector_tail_product, fcol[i] * gamma, site.update, pos)?;
            x[i] = rn!(c, reflector_tail_subtract, x[i] - prod, site.update, pos)?;
        }
    }
    Ok(())
}
fn source_bytes<W: Counter>(h: &mut StreamSha, data: &[u8], c: &mut Context<W>) -> R<(), W> {
    h.update(data).ok_or_else(|| overflow(c))?;
    count!(
        c,
        source_hash_bytes,
        u64::try_from(data.len()).map_err(|_| overflow(c))?
    );
    Ok(())
}
fn factor_bytes<W: Counter>(h: &mut StreamSha, data: &[u8], c: &mut Context<W>) -> R<(), W> {
    h.update(data).ok_or_else(|| overflow(c))?;
    count!(
        c,
        factor_hash_bytes,
        u64::try_from(data.len()).map_err(|_| overflow(c))?
    );
    Ok(())
}
pub(crate) fn factor_scan<W: Counter>(
    a: &NativeAffine<'_>,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<PackedSeed, W> {
    factor_scan_policy(a, c, poll, &mut StrictRank)
}
pub(crate) fn factor_scan_policy<W: Counter, P: RankPolicy, S: QrSource>(
    a: &S,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    policy: &mut P,
) -> R<PackedSeed, W> {
    use QrPhaseV1::*;
    scan(a, c, poll)?;
    let (m, n) = a.dims();
    c.poll(SourceHeader, Coords::default(), poll)?;
    let mut source_hash = StreamSha::new();
    a.source_header(&mut source_hash, c)?;
    let mut scale = 0.0_f64;
    for j in 0..n {
        for start in (0..m).step_by(256) {
            c.poll(SourceColumnChunk, fpos(Some(start), Some(j), None), poll)?;
            for i in start..(start + 256).min(m) {
                let w = read(a, i, j, c, SourceColumnChunk, fpos(Some(i), Some(j), None))?;
                count!(c, visible_scale_words, 1);
                scale = scale.max(w.abs());
                source_bytes(&mut source_hash, &w.to_bits().to_le_bytes(), c)?;
            }
        }
    }
    if scale == 0.0 && policy.progress().is_none() {
        return Err(c.error(
            "R_A04_QR_ZERO_SCALE",
            SourceColumnChunk,
            Coords::default(),
            Some("scale"),
            None,
        ));
    }
    policy.set_original_scale(scale.to_bits());
    if scale == 0.0 {
        scale = 1.0;
    }
    c.poll(SourceFinalize, Coords::default(), poll)?;
    let source_digest = source_hash.finish();
    c.poll(BeforeAlloc, Coords::default(), poll)?;
    Ok(PackedSeed {
        scale,
        source_digest,
    })
}
pub(crate) fn factor_kernel(
    a: &NativeAffine<'_>,
    q: &QrFactorQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<Packed> {
    let seed = factor_scan(a, c, poll)?;
    let mut words = reserve::<f64, u32>((q.packed_bytes / 8) as usize, c)?;
    count!(c, packed_capacity_bytes, words.capacity() as u64 * 8);
    let n = a.cols;
    let mut tau = reserve::<f64, u32>(n, c)?;
    count!(c, tau_capacity_bytes, tau.capacity() as u64 * 8);
    let mut perm = reserve::<u64, u32>(n, c)?;
    count!(c, perm_capacity_bytes, perm.capacity() as u64 * 8);
    let meta = factor_into(a, q, c, poll, seed, &mut words, &mut tau, &mut perm)?;
    Ok(Packed {
        m: meta.m,
        n: meta.n,
        scale: meta.scale,
        initial: meta.initial,
        threshold: meta.threshold,
        source_digest: meta.source_digest,
        factor_digest: meta.factor_digest,
        words,
        tau,
        perm,
    })
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn factor_into<W: Counter>(
    a: &NativeAffine<'_>,
    q: &QrFactorQuoteV1,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    seed: PackedSeed,
    words: &mut Vec<f64>,
    tau: &mut Vec<f64>,
    perm: &mut Vec<u64>,
) -> R<PackedMeta, W> {
    factor_into_policy(a, q, c, poll, seed, words, tau, perm, &mut StrictRank)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn factor_into_policy<W: Counter, P: RankPolicy, S: QrSource>(
    a: &S,
    q: &QrFactorQuoteV1,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    seed: PackedSeed,
    words: &mut Vec<f64>,
    tau: &mut Vec<f64>,
    perm: &mut Vec<u64>,
    policy: &mut P,
) -> R<PackedMeta, W> {
    use QrPhaseV1::*;
    let (m, n) = a.dims();
    let PackedSeed {
        scale,
        source_digest,
    } = seed;
    if !words.is_empty()
        || !tau.is_empty()
        || !perm.is_empty()
        || words.capacity() as u64 * 8 < q.packed_bytes
        || tau.capacity() < n
        || perm.capacity() < n
    {
        return Err(c.error(
            "R_A04_QR_CAPACITY",
            BeforeAlloc,
            Coords::default(),
            None,
            None,
        ));
    }
    for start in (0..n).step_by(256) {
        c.poll(PermInit, fpos(None, Some(start), None), poll)?;
        for j in start..(start + 256).min(n) {
            perm.push(j as u64);
        }
    }
    for j in 0..n {
        for start in (0..m).step_by(256) {
            c.poll(PackColumnChunk, fpos(Some(start), Some(j), None), poll)?;
            for i in start..(start + 256).min(m) {
                let pos = fpos(Some(i), Some(j), None);
                count!(c, normalization_attempts, 1);
                let w = read(a, i, j, c, PackColumnChunk, pos)?;
                let z = normalize_word(w, scale, c, PackColumnChunk, pos)?;
                words.push(z);
                count!(c, normalized_words, 1);
            }
        }
    }
    let mut initial = 0.0;
    let mut threshold = 0.0;
    for k in 0..m.min(n) {
        let mut best = k;
        let mut chosen = 0.0;
        for j in k..n {
            let site = NormSite {
                pos: fpos(None, Some(j), Some(k)),
                row0: k,
                max: CandidateMaxChunk,
                sum: CandidateSumChunk,
            };
            let x = norm(&words[j * m + k..(j + 1) * m], site, c, poll)?;
            count!(c, candidate_norms, 1);
            if j == k {
                chosen = x;
            } else {
                count!(c, pivot_comparisons, 1);
                if x > chosen {
                    chosen = x;
                    best = j;
                }
            }
        }
        let decision = fpos(None, Some(best), Some(k));
        c.poll(PivotDecision, decision, poll)?;
        if k == 0 {
            initial = chosen;
            threshold = rn!(
                c,
                rank_threshold,
                (16.0 * f64::EPSILON * m.max(n) as f64) * initial,
                PivotDecision,
                fpos(Some(k), Some(best), Some(k))
            )?;
        }
        if chosen <= threshold {
            let original_scale_bits = policy.original_scale();
            if let Some(progress) = policy.progress() {
                // Only actual zero source admits rank zero; a nonzero source
                // must retain the original failure if its first norm vanishes.
                if k != 0 || original_scale_bits == 0 || chosen > 0. {
                    progress.decision = Some(QrRankDecisionV2 {
                        numerical_rank: k as u64,
                        rank_reason: if original_scale_bits == 0 {
                            QrRankReasonV2::ZeroScale
                        } else {
                            QrRankReasonV2::Threshold
                        },
                        original_scale_bits,
                        stopping_pivot_norm_bits: Some(chosen.to_bits()),
                    });
                    break;
                }
            }
            return Err(c.error(
                "R_A04_QR_RANK_DEFICIENT",
                PivotDecision,
                decision,
                Some("pivot_norm_le_threshold"),
                Some(chosen.to_bits()),
            ));
        }
        if best != k {
            for start in (0..m).step_by(256) {
                c.poll(FullSwapChunk, fpos(Some(start), Some(best), Some(k)), poll)?;
                for i in start..(start + 256).min(m) {
                    words.swap(k * m + i, best * m + i);
                    count!(c, full_column_swap_pairs, 1);
                }
            }
            perm.swap(k, best);
            count!(c, permutation_swaps, 1);
        }
        let scalar_pos = fpos(Some(k), Some(k), Some(k));
        c.poll(ReflectorPrepare, scalar_pos, poll)?;
        let alpha = words[k * m + k];
        let mut zero = true;
        for start in (k + 1..m).step_by(256) {
            c.poll(TailZeroChunk, fpos(Some(start), Some(k), Some(k)), poll)?;
            for i in start..(start + 256).min(m) {
                count!(c, tail_zero_words, 1);
                zero &= words[k * m + i] == 0.0;
            }
        }
        let t = if zero {
            count!(c, identity_reflectors, 1);
            0.0
        } else {
            count!(c, nontrivial_reflectors, 1);
            let beta = -chosen.copysign(alpha);
            let v0 = rn!(c, reflector_v0, alpha - beta, ReflectorPrepare, scalar_pos)?;
            if v0 == 0.0 {
                return Err(c.error(
                    "R_A04_QR_FACTOR_IDENTITY",
                    ReflectorPrepare,
                    scalar_pos,
                    Some("reflector_v0"),
                    Some(v0.to_bits()),
                ));
            }
            for start in (k + 1..m).step_by(256) {
                c.poll(TailPackChunk, fpos(Some(start), Some(k), Some(k)), poll)?;
                for i in start..(start + 256).min(m) {
                    let pos = fpos(Some(i), Some(k), Some(k));
                    words[k * m + i] = rn!(
                        c,
                        reflector_tail_divide,
                        words[k * m + i] / v0,
                        TailPackChunk,
                        pos
                    )?;
                }
            }
            let ratio = rn!(
                c,
                reflector_tau_ratio,
                alpha / beta,
                ReflectorPrepare,
                scalar_pos
            )?;
            let t = rn!(
                c,
                reflector_tau_subtract,
                1.0 - ratio,
                ReflectorPrepare,
                scalar_pos
            )?;
            words[k * m + k] = beta;
            t
        };
        tau.push(t);
        count!(c, pivots_completed, 1);
        if let Some(progress) = policy.progress() {
            progress.completed_rank = c.counts.pivots_completed.into();
        }
        for j in k + 1..n {
            let site = ApplySite {
                k,
                pos: fpos(None, Some(j), Some(k)),
                dot: TrailingDotChunk,
                update: TrailingUpdateChunk,
            };
            let (left, right) = words.split_at_mut(j * m);
            let reflector = &left[k * m..(k + 1) * m];
            apply(reflector, t, &mut right[..m], site, c, poll)?;
        }
    }
    let original_scale_bits = policy.original_scale();
    if let Some(progress) = policy.progress() {
        if progress.decision.is_none() {
            progress.decision = Some(QrRankDecisionV2 {
                numerical_rank: progress.completed_rank,
                rank_reason: if m < n {
                    QrRankReasonV2::FullRowRank
                } else {
                    QrRankReasonV2::FullColumnRank
                },
                original_scale_bits,
                stopping_pivot_norm_bits: None,
            });
        }
        let r = usize::try_from(progress.completed_rank).map_err(|_| overflow(c))?;
        for start in (r..n).step_by(256) {
            let len = (n - start).min(256);
            #[cfg(test)]
            W::rank_tail_hook(
                start as u64,
                len as u64,
                progress.completed_rank,
                c.counts,
                progress.padded_words,
            );
            c.poll(RankTailChunk, fpos(None, Some(start), None), poll)?;
            tau.extend(std::iter::repeat_n(0., len));
            progress.padded_words = add(c, progress.padded_words, len as u64)?;
        }
    }
    c.poll(FactorHeader, Coords::default(), poll)?;
    let mut hash = StreamSha::new();
    if policy.progress().is_some() {
        factor_bytes(&mut hash, b"NV-A04-QR-CP-Rank-v2\0", c)?;
    } else {
        factor_bytes(&mut hash, b"NV-A04-QR-CP-Ord-v1\0", c)?;
    }
    factor_bytes(&mut hash, &(m as u64).to_le_bytes(), c)?;
    factor_bytes(&mut hash, &(n as u64).to_le_bytes(), c)?;
    factor_bytes(&mut hash, &scale.to_bits().to_le_bytes(), c)?;
    factor_bytes(&mut hash, &threshold.to_bits().to_le_bytes(), c)?;
    factor_bytes(&mut hash, &source_digest, c)?;
    if let Some(progress) = policy.progress() {
        let d = progress.decision.ok_or_else(|| overflow(c))?;
        for v in [
            d.numerical_rank,
            d.rank_reason.code(),
            d.original_scale_bits,
            d.stopping_pivot_norm_bits.unwrap_or(0),
            initial.to_bits(),
        ] {
            factor_bytes(&mut hash, &v.to_le_bytes(), c)?;
        }
    }
    for (block, part) in perm.chunks(256).enumerate() {
        c.poll(PermDigest, fpos(None, Some(block * 256), None), poll)?;
        for &x in part {
            factor_bytes(&mut hash, &x.to_le_bytes(), c)?;
        }
    }
    for (block, part) in tau.chunks(256).enumerate() {
        c.poll(TauDigest, fpos(None, Some(block * 256), None), poll)?;
        for &x in part {
            factor_bytes(&mut hash, &x.to_bits().to_le_bytes(), c)?;
        }
    }
    for j in 0..n {
        for (block, part) in words[j * m..(j + 1) * m].chunks(256).enumerate() {
            c.poll(
                PackedDigestColumnChunk,
                fpos(Some(block * 256), Some(j), None),
                poll,
            )?;
            for &x in part {
                factor_bytes(&mut hash, &x.to_bits().to_le_bytes(), c)?;
            }
        }
    }
    c.poll(FactorFinalize, Coords::default(), poll)?;
    let factor_digest = hash.finish();
    if c.counts.source_hash_bytes.into() != q.source_hash_bytes
        || c.counts.factor_hash_bytes.into() != q.factor_hash_bytes
    {
        return Err(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            FactorFinalize,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(PackedMeta {
        m,
        n,
        scale,
        initial,
        threshold,
        source_digest,
        factor_digest,
    })
}
pub(crate) fn solve_scan<W: Counter>(
    b: &NativeAffine<'_>,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<(), W> {
    scan(b, c, poll)?;
    c.poll(QrPhaseV1::BeforeAlloc, Coords::default(), poll)
}
pub(crate) fn solve_kernel(
    f: &Packed,
    b: &NativeAffine<'_>,
    q: &QrSolveQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<(Vec<f64>, Vec<f64>)> {
    solve_scan(b, c, poll)?;
    let mut scratch = reserve::<f64, u32>(f.m, c)?;
    count!(c, scratch_capacity_bytes, scratch.capacity() as u64 * 8);
    let mut x = reserve::<f64, u32>((q.output_bytes / 8) as usize, c)?;
    count!(c, x_capacity_bytes, x.capacity() as u64 * 8);
    let mut residuals = reserve::<f64, u32>(b.cols, c)?;
    count!(c, residual_capacity_bytes, residuals.capacity() as u64 * 8);
    solve_into(
        &f.borrow(),
        b,
        q,
        c,
        poll,
        &mut scratch,
        &mut x,
        &mut residuals,
    )?;
    if x.capacity() as u64 * 8 != q.output_bytes
        || residuals.capacity() as u64 * 8 != q.residual_bytes
    {
        return Err(c.error(
            "R_A04_QR_CAPACITY",
            QrPhaseV1::BeforeAdoptX,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok((x, residuals))
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn solve_into<W: Counter>(
    f: &PackedRef<'_>,
    b: &NativeAffine<'_>,
    q: &QrSolveQuoteV1,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    scratch: &mut Vec<f64>,
    x: &mut Vec<f64>,
    residuals: &mut Vec<f64>,
) -> R<(), W> {
    solve_into_rank(f, b, q, c, poll, scratch, x, residuals, None)
}
fn init_result_column<W: Counter>(
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    x: &mut Vec<f64>,
    n: usize,
    j: usize,
) -> R<(), W> {
    use QrPhaseV1::*;
    for start in (0..n).step_by(256) {
        c.poll(OutputInitChunk, spos(Some(start), j, None, None), poll)?;
        let len = (start + 256).min(n) - start;
        x.extend(std::iter::repeat_n(0.0, len));
        count!(c, output_init_words, len as u64);
    }
    Ok(())
}
fn primary_rhs_column<W: Counter>(
    f: &PackedRef<'_>,
    b: &NativeAffine<'_>,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    scratch: &mut Vec<f64>,
    r: usize,
    j: usize,
) -> R<f64, W> {
    use QrPhaseV1::*;
    let m = f.m;
    scratch.clear();
    for start in (0..m).step_by(256) {
        c.poll(NormalizeChunk, spos(Some(start), j, None, None), poll)?;
        for i in start..(start + 256).min(m) {
            let pos = spos(Some(i), j, None, None);
            count!(c, normalization_attempts, 1);
            let w = read(b, i, j, c, NormalizeChunk, pos)?;
            let z = normalize_word(w, f.scale, c, NormalizeChunk, pos)?;
            scratch.push(z);
            count!(c, normalized_words, 1);
        }
    }
    for k in 0..r {
        let pos = spos(Some(k), j, Some(k), None);
        c.poll(ReflectorDecision, pos, poll)?;
        let site = ApplySite {
            k,
            pos,
            dot: ApplyDotChunk,
            update: ApplyUpdateChunk,
        };
        apply(
            &f.words[k * m..(k + 1) * m],
            f.tau[k],
            scratch,
            site,
            c,
            poll,
        )?;
    }
    let res_pos = spos(None, j, None, None);
    let local = norm(
        &scratch[r..],
        NormSite {
            pos: res_pos,
            row0: r,
            max: ResidualMaxChunk,
            sum: ResidualSumChunk,
        },
        c,
        poll,
    )?;
    c.poll(ResidualFinalize, res_pos, poll)?;
    let residual = rn!(
        c,
        residual_rescale,
        local * f.scale,
        ResidualFinalize,
        res_pos
    )?;
    if local != 0.0 && residual == 0.0 {
        return Err(c.error(
            "R_A04_QR_RESIDUAL_ERASURE",
            ResidualFinalize,
            res_pos,
            Some("residual_rescale"),
            Some(residual.to_bits()),
        ));
    }
    Ok(residual)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn solve_into_rank<W: Counter>(
    f: &PackedRef<'_>,
    b: &NativeAffine<'_>,
    q: &QrSolveQuoteV1,
    c: &mut Context<W>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    scratch: &mut Vec<f64>,
    x: &mut Vec<f64>,
    residuals: &mut Vec<f64>,
    rank: Option<u64>,
) -> R<(), W> {
    use QrPhaseV1::*;
    let m = f.m;
    let n = f.n;
    let r = rank
        .map_or(Ok(n), usize::try_from)
        .map_err(|_| overflow(c))?;
    if r > n {
        return Err(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            Entry,
            Coords::default(),
            None,
            None,
        ));
    }
    let p = b.cols;
    if !scratch.is_empty()
        || !x.is_empty()
        || !residuals.is_empty()
        || scratch.capacity() < m
        || x.capacity() as u64 * 8 < q.output_bytes
        || residuals.capacity() < p
    {
        return Err(c.error(
            "R_A04_QR_CAPACITY",
            BeforeAlloc,
            Coords::default(),
            None,
            None,
        ));
    }
    for j in 0..p {
        let residual = primary_rhs_column(f, b, c, poll, scratch, r, j)?;
        residuals.push(residual);
        for i in (0..r).rev() {
            let pos = spos(Some(i), j, None, None);
            c.poll(BackRow, pos, poll)?;
            let mut z = -0.0_f64;
            for start in (i + 1..r).step_by(256) {
                c.poll(BackTermChunk, spos(Some(i), j, None, Some(start)), poll)?;
                for k in start..(start + 256).min(r) {
                    let term = spos(Some(i), j, None, Some(k));
                    let product = rn!(
                        c,
                        back_product,
                        f.words[k * m + i] * scratch[k],
                        BackTermChunk,
                        term
                    )?;
                    z = rn!(c, back_add, z + product, BackTermChunk, term)?;
                }
            }
            let numerator = rn!(c, back_numerator, scratch[i] - z, BackRow, pos)?;
            scratch[i] = rn!(c, back_divide, numerator / f.words[i * m + i], BackRow, pos)?;
            count!(c, back_rows_completed, 1);
        }
        // The only X allocation; initialize this column, then scatter actual
        // original column coordinates from the immutable permutation.
        init_result_column(c, poll, x, n, j)?;
        for start in (0..r).step_by(256) {
            c.poll(ScatterChunk, spos(Some(start), j, None, None), poll)?;
            for i in start..(start + 256).min(r) {
                let pi = f.perm[i];
                if pi >= n as u64 {
                    return Err(c.error(
                        "R_A04_QR_FACTOR_IDENTITY",
                        ScatterChunk,
                        Coords {
                            term: Some(pi),
                            ..spos(Some(i), j, None, None)
                        },
                        None,
                        None,
                    ));
                }
                x[j * n + pi as usize] = scratch[i];
                count!(c, scatter_words, 1);
            }
        }
        count!(c, staged_columns, 1);
    }
    if x.len() != n * p
        || residuals.len() != p
        || 8 * x.capacity() as u64 != c.counts.x_capacity_bytes.into()
        || 8 * residuals.capacity() as u64 != c.counts.residual_capacity_bytes.into()
    {
        return Err(c.error(
            "R_A04_QR_CAPACITY",
            BeforeAdoptX,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(())
}

macro_rules! cod_count {
    ($c:ident,$p:ident,$f:ident) => {{
        $p.$f = $p.$f.checked_add(1).ok_or_else(|| overflow($c))?;
    }};
}
macro_rules! cod_rn {
    ($c:ident,$p:ident,$f:ident,$value:expr,$phase:expr,$pos:expr) => {{
        cod_count!($c, $p, $f);
        finite($value, $c, $phase, $pos, stringify!($f))
    }};
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn solve_cod_into(
    f: &PackedRef<'_>,
    secondary: Option<&PackedRef<'_>>,
    b: &NativeAffine<'_>,
    q: &CodSolveQuoteV1,
    c: &mut Context<u64>,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    scratch: &mut Vec<f64>,
    x: &mut Vec<f64>,
    residuals: &mut Vec<f64>,
    rank: u64,
    counts: &mut CodSolveCountsV1,
) -> R<(), u64> {
    use QrPhaseV1::*;
    let (m, n, p) = (f.m, f.n, b.cols);
    let r = usize::try_from(rank).map_err(|_| overflow(c))?;
    if r > m.min(n)
        || secondary.is_some_and(|z| z.m != n || z.n != r)
        || secondary.is_none() != (r == 0)
    {
        return Err(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            Entry,
            Coords::default(),
            None,
            None,
        ));
    }
    if !scratch.is_empty()
        || !x.is_empty()
        || !residuals.is_empty()
        || scratch.capacity() < if r == 0 { m } else { m.max(n) }
        || x.capacity() as u64 * 8 < q.output_bytes
        || residuals.capacity() < p
    {
        return Err(c.error(
            "R_A04_QR_CAPACITY",
            BeforeAlloc,
            Coords::default(),
            None,
            None,
        ));
    }
    for j in 0..p {
        let residual = primary_rhs_column(f, b, c, poll, scratch, r, j)?;
        residuals.push(residual);
        init_result_column(c, poll, x, n, j)?;
        if let Some(z) = secondary {
            let col = &mut x[j * n..(j + 1) * n];
            for start in (0..r).step_by(256) {
                c.poll(CodGatherChunk, spos(Some(start), j, None, None), poll)?;
                for i in start..(start + 256).min(r) {
                    let pos = spos(Some(i), j, None, None);
                    let pi = usize::try_from(z.perm[i]).map_err(|_| overflow(c))?;
                    if pi >= r {
                        return Err(c.error(
                            "R_A04_QR_FACTOR_IDENTITY",
                            CodGatherChunk,
                            pos,
                            None,
                            None,
                        ));
                    }
                    let g = scratch[pi];
                    cod_count!(c, counts, gather_words);
                    cod_count!(c, counts, gather_normalize_attempts);
                    col[i] = normalize_word(g, z.scale, c, CodGatherChunk, pos)?;
                    cod_count!(c, counts, gather_normalized_words);
                }
            }
            for i in 0..r {
                let pos = spos(Some(i), j, None, None);
                c.poll(CodForwardRow, pos, poll)?;
                let mut sum = -0.0f64;
                for start in (0..i).step_by(256) {
                    c.poll(
                        CodForwardTermChunk,
                        spos(Some(i), j, None, Some(start)),
                        poll,
                    )?;
                    for k in start..(start + 256).min(i) {
                        let term = spos(Some(i), j, None, Some(k));
                        let prod = cod_rn!(
                            c,
                            counts,
                            forward_product_attempts,
                            z.words[i * n + k] * col[k],
                            CodForwardTermChunk,
                            term
                        )?;
                        sum = cod_rn!(
                            c,
                            counts,
                            forward_add_attempts,
                            sum + prod,
                            CodForwardTermChunk,
                            term
                        )?;
                    }
                }
                let numerator = cod_rn!(
                    c,
                    counts,
                    forward_numerator_attempts,
                    col[i] - sum,
                    CodForwardRow,
                    pos
                )?;
                col[i] = cod_rn!(
                    c,
                    counts,
                    forward_divide_attempts,
                    numerator / z.words[i * n + i],
                    CodForwardRow,
                    pos
                )?;
                cod_count!(c, counts, forward_rows_completed);
            }
            for k in (0..r).rev() {
                let pos = spos(Some(k), j, Some(k), None);
                c.poll(CodReverseDecision, pos, poll)?;
                cod_count!(c, counts, secondary_decisions);
                if z.tau[k] == 0. {
                    cod_count!(c, counts, secondary_identity_skips);
                } else {
                    cod_count!(c, counts, secondary_applications);
                }
                apply(
                    &z.words[k * n..(k + 1) * n],
                    z.tau[k],
                    col,
                    ApplySite {
                        k,
                        pos,
                        dot: CodReverseDotChunk,
                        update: CodReverseUpdateChunk,
                    },
                    c,
                    poll,
                )?;
            }
            for start in (0..n).step_by(256) {
                c.poll(CodCopyChunk, spos(Some(start), j, None, None), poll)?;
                for i in start..(start + 256).min(n) {
                    if i < m {
                        scratch[i] = col[i];
                    } else {
                        scratch.push(col[i]);
                    }
                    cod_count!(c, counts, copy_words);
                }
            }
            if scratch.len() != m.max(n) {
                return Err(c.error(
                    "R_A04_QR_CAPACITY",
                    CodCopyChunk,
                    spos(None, j, None, None),
                    None,
                    None,
                ));
            }
            for start in (0..n).step_by(256) {
                c.poll(CodScatterChunk, spos(Some(start), j, None, None), poll)?;
                for i in start..(start + 256).min(n) {
                    let pi = usize::try_from(f.perm[i]).map_err(|_| overflow(c))?;
                    if pi >= n {
                        return Err(c.error(
                            "R_A04_QR_FACTOR_IDENTITY",
                            CodScatterChunk,
                            spos(Some(i), j, None, None),
                            None,
                            None,
                        ));
                    }
                    col[pi] = scratch[i];
                    cod_count!(c, counts, cod_scatter_words);
                    count!(c, scatter_words, 1);
                }
            }
        }
        count!(c, staged_columns, 1);
    }
    if x.len() != n * p
        || residuals.len() != p
        || 8 * x.capacity() as u64 != c.counts.x_capacity_bytes
        || 8 * residuals.capacity() as u64 != c.counts.residual_capacity_bytes
    {
        return Err(c.error(
            "R_A04_QR_CAPACITY",
            BeforeAdoptX,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(())
}
#[cfg(test)]
#[path = "n7d1_qr_quote_r.rs"]
mod n7d1_qr_quote_r;

#[cfg(test)]
#[path = "n7d2_qr_ranked_quote_r.rs"]
mod n7d2_qr_ranked_quote_r;

#[cfg(test)]
#[path = "n7d3a_cod_quote_r.rs"]
mod n7d3a_cod_quote_r;

#[cfg(test)]
#[path = "n7d3a_cod_quote_role_r.rs"]
mod n7d3a_cod_quote_role_r;

#[cfg(test)]
#[path = "n7d4a_rect_quote_r.rs"]
mod n7d4a_rect_quote_r;

#[cfg(test)]
#[path = "n7d4a_rect_stats_role_r.rs"]
mod n7d4a_rect_stats_role_r;
