//! Ordinary finite binary64 SPD-only reusable lower-packed Cholesky.
#![allow(clippy::result_large_err)] // fixed progress/error snapshots without heap
use super::factor_native::{
    NativeAffine, NormError, ReserveError, ScanEvent, exact_reserve, normalize, scan_owner,
};
pub use super::factor_v1::LuLimitsV1 as CholLimitsV1;
use super::factor_v1::{MAX_PAYLOAD, MAX_RESIDENT, MAX_RESPONSE, MAX_WORK};
use crate::content_digest::StreamSha;
pub const ALGORITHM: &str = "dense-chol-llt-v1";
pub const PROFILE: &str = "ordinary-f64-v1";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CholStageV1 {
    Factor,
    Solve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CholPhaseV1 {
    Entry,
    Admission,
    Admitted,
    ScanChunk,
    SourceHeader,
    SourceColumnChunk,
    SourceFinalize,
    BeforeAlloc,
    PackLowerChunk,
    FactorCell,
    FactorDotChunk,
    FactorHeader,
    PackedDigestColumnChunk,
    FactorFinalize,
    NormalizeChunk,
    ForwardRow,
    ForwardDotChunk,
    BackwardRow,
    BackwardDotChunk,
    BeforeAdoptX,
    AfterAdoptX,
    Commit,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CholArithmeticCountsV1<W = u32> {
    pub normalize_divide: W,
    pub dot_product: W,
    pub dot_add: W,
    pub cell_subtract: W,
    pub diag_ratio: W,
    pub diag_sqrt: W,
    pub offdiag_divide: W,
    pub forward_product: W,
    pub forward_add: W,
    pub forward_numerator: W,
    pub forward_divide: W,
    pub backward_product: W,
    pub backward_add: W,
    pub backward_numerator: W,
    pub backward_divide: W,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CholCountsV1<W = u32> {
    pub owner_scan_words: W,
    pub visible_scan_words: W,
    pub affine_reads: W,
    pub diagonal_checks: W,
    pub symmetry_checks: W,
    pub normalization_attempts: W,
    pub normalized_words: W,
    pub diagonal_pivots: W,
    pub pivots_completed: W,
    pub factor_cells_completed: W,
    pub forward_rows_completed: W,
    pub backward_rows_completed: W,
    pub staged_columns: W,
    pub arithmetic: CholArithmeticCountsV1<W>,
    pub polls: W,
    pub source_hash_bytes: W,
    pub factor_hash_bytes: W,
    pub packed_capacity_bytes: W,
    pub x_capacity_bytes: W,
    pub output_adopt_scan_words: W,
    pub output_adoptions: W,
    pub mirror_reads: W,
    pub packed_cell_reads: W,
    pub packed_cell_writes: W,
    pub packed_dot_reads: W,
    pub factor_cursor_advances: W,
    pub packed_col_advances: W,
    pub forward_term_reads: W,
    pub backward_term_reads: W,
    pub forward_cursor_advances: W,
    pub backward_cursor_advances: W,
    pub forward_x_term_reads: W,
    pub backward_x_term_reads: W,
    pub forward_diagonal_reads: W,
    pub backward_diagonal_reads: W,
    pub backward_col_retreats: W,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Coords {
    pub physical_word: Option<u64>,
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub pivot: Option<u64>,
    pub rhs_col: Option<u64>,
    pub term: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CholErrorV1<W = u32> {
    pub code: &'static str,
    pub stage: CholStageV1,
    pub phase: CholPhaseV1,
    pub physical_word: Option<u64>,
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub pivot: Option<u64>,
    pub rhs_col: Option<u64>,
    pub term: Option<u64>,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub mirror_raw_word: Option<u64>,
    pub counts_prefix: CholCountsV1<W>,
    pub scale_so_far: Option<u64>,
    pub threshold_bits: Option<u64>,
}
impl<W: std::fmt::Debug> std::fmt::Display for CholErrorV1<W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl<W: std::fmt::Debug> std::error::Error for CholErrorV1<W> {}
pub type CholWideCountsV1 = CholCountsV1<u64>;
pub type CholWideErrorV1 = CholErrorV1<u64>;
pub(crate) type R<T, W = u32> = Result<T, CholErrorV1<W>>;
pub(crate) trait Counter: Copy + Default + std::fmt::Debug + Into<u64> {
    fn add(self, v: u64) -> Option<Self>;
    #[cfg(test)]
    fn native_poll(
        _stage: CholStageV1,
        _phase: CholPhaseV1,
        _coords: Coords,
        _counts: CholCountsV1<Self>,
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
    fn native_poll(
        stage: CholStageV1,
        phase: CholPhaseV1,
        coords: Coords,
        counts: CholWideCountsV1,
    ) {
        crate::resource_context_v1::ledger_v1::native_dense_chol_poll_test(
            stage, phase, coords, counts,
        );
    }
}
// All original arithmetic/progress increments use one checked same-width path.
macro_rules! count {
    ($c:ident, $($field:ident).+, $v:expr) => {{
        $c.counts.$($field).+ = $c.counts.$($field).+.add($v).ok_or_else(|| overflow($c))?;
    }};
}
#[derive(Clone, Copy)]
pub(crate) struct Context<W = u32> {
    pub stage: CholStageV1,
    pub counts: CholCountsV1<W>,
    scale_bits: Option<u64>,
    threshold_bits: Option<u64>,
}
impl<W: Counter> Context<W> {
    pub fn new(stage: CholStageV1) -> Self {
        Self {
            stage,
            counts: CholCountsV1::default(),
            scale_bits: None,
            threshold_bits: None,
        }
    }
    pub fn error(
        &self,
        code: &'static str,
        phase: CholPhaseV1,
        pos: Coords,
        operation: Option<&'static str>,
        raw_word: Option<u64>,
    ) -> CholErrorV1<W> {
        CholErrorV1 {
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
            mirror_raw_word: None,
            counts_prefix: self.counts,
            scale_so_far: self.scale_bits,
            threshold_bits: self.threshold_bits,
        }
    }
    pub fn admission(&self, code: &'static str) -> CholErrorV1<W> {
        self.error(code, CholPhaseV1::Admission, Coords::default(), None, None)
    }
    fn identity(&self, phase: CholPhaseV1, pos: Coords) -> CholErrorV1<W> {
        self.error("R_A04_CHOL_FACTOR_IDENTITY", phase, pos, None, None)
    }
    pub fn poll(
        &mut self,
        phase: CholPhaseV1,
        pos: Coords,
        poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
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
pub struct CholFactorQuoteV1 {
    pub n: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub physical_scan: u64,
    pub visible_scale: u64,
    pub original_diag_guard: u64,
    pub mirror_compare: u64,
    pub source_affine: u64,
    pub normalize_pack: u64,
    pub pack_affine: u64,
    pub factor_dot_arithmetic: u64,
    pub packed_dot_cursor: u64,
    pub packed_cell_cursor: u64,
    pub packed_col_base: u64,
    pub cell_arithmetic: u64,
    pub diagonal: u64,
    pub offdiag: u64,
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
pub struct CholSolveQuoteV1 {
    pub n: u64,
    pub p: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub rhs_full_bytes: u64,
    pub rhs_additional_resident_bytes: u64,
    pub output_bytes: u64,
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub physical_scan: u64,
    pub normalization: u64,
    pub affine: u64,
    pub dot_arithmetic: u64,
    pub packed_term_cursor: u64,
    pub x_term_address: u64,
    pub packed_row_setup: u64,
    pub row_arithmetic: u64,
    pub x_row_address: u64,
    pub adoption: u64,
    pub metadata: u64,
    pub poll: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CholFactorReceiptV1 {
    pub counts: CholCountsV1,
    pub reserved_work: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub factor_numeric_resident_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CholSolveReceiptV1 {
    pub counts: CholCountsV1,
    pub reserved_work: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub rhs_full_bytes: u64,
    pub rhs_additional_resident_bytes: u64,
    pub output_bytes: u64,
    pub solve_numeric_resident_bytes: u64,
}
/// Private authority; no public deserializer or mutable/raw factor importer.
pub(crate) struct Packed {
    n: usize,
    scale: f64,
    threshold: f64,
    source_digest: [u8; 32],
    factor_digest: [u8; 32],
    words: Vec<f64>,
}
#[derive(Clone, Copy)]
pub(crate) struct PackedSeed {
    scale: f64,
    threshold: f64,
    source_digest: [u8; 32],
}
#[derive(Clone, Copy)]
pub(crate) struct PackedMeta {
    n: usize,
    scale: f64,
    threshold: f64,
    source_digest: [u8; 32],
    factor_digest: [u8; 32],
}
impl PackedMeta {
    pub(crate) fn n(self) -> usize {
        self.n
    }
    pub(crate) fn scale(self) -> f64 {
        self.scale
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
    pub(crate) fn borrow(self, words: &[f64]) -> Option<PackedRef<'_>> {
        (self.n > 0
            && self
                .n
                .checked_add(1)
                .and_then(|v| v.checked_mul(self.n))
                .map(|v| v / 2)
                == Some(words.len())
            && self.scale.is_finite()
            && self.scale > 0.
            && self.threshold == (32. * f64::EPSILON) * self.n as f64)
            .then_some(PackedRef {
                n: self.n,
                scale: self.scale,
                words,
            })
    }
}
pub(crate) struct PackedRef<'a> {
    n: usize,
    scale: f64,
    words: &'a [f64],
}
impl Packed {
    fn borrow(&self) -> PackedRef<'_> {
        PackedRef {
            n: self.n,
            scale: self.scale,
            words: &self.words,
        }
    }
    pub fn n(&self) -> usize {
        self.n
    }
    pub fn scale(&self) -> f64 {
        self.scale
    }
    pub fn threshold(&self) -> f64 {
        self.threshold
    }
    pub fn source_digest(&self) -> [u8; 32] {
        self.source_digest
    }
    pub fn factor_digest(&self) -> [u8; 32] {
        self.factor_digest
    }
    pub fn capacity(&self) -> u64 {
        8 * self.words.capacity() as u64
    }
    pub fn identity_ok(&self) -> bool {
        self.n > 0
            && self
                .n
                .checked_add(1)
                .and_then(|x| x.checked_mul(self.n))
                .map(|x| x / 2)
                == Some(self.words.len())
            && self.words.capacity() == self.words.len()
            && self.scale.is_finite()
            && self.scale > 0.0
            && self.threshold == (32.0 * f64::EPSILON) * self.n as f64
    }
    #[cfg(test)]
    pub(crate) fn witness(&self) -> &[f64] {
        &self.words
    }
}
const _: () = assert!(std::mem::size_of::<CholErrorV1>() <= 640);
const _: () = assert!(
    std::mem::size_of::<CholFactorQuoteV1>() + std::mem::size_of::<CholFactorReceiptV1>() <= 768
);
const _: () = assert!(
    std::mem::size_of::<CholSolveQuoteV1>() + std::mem::size_of::<CholSolveReceiptV1>() <= 768
);
const _: () = assert!(std::mem::size_of::<Context>() + std::mem::size_of::<StreamSha>() <= 384);
pub(crate) fn validate_limits(l: CholLimitsV1, c: &Context) -> R<()> {
    if l.resident_bytes > MAX_RESIDENT
        || l.work > MAX_WORK
        || l.payload_bytes > MAX_PAYLOAD
        || l.response_bytes > MAX_RESPONSE
    {
        return Err(c.admission("R_A04_CHOL_CAPABILITY"));
    }
    Ok(())
}
pub(crate) fn admit(
    c: &Context,
    l: CholLimitsV1,
    resident: u64,
    work: u64,
    payload: u64,
    response: u64,
) -> R<()> {
    for (need, cap, code) in [
        (resident, l.resident_bytes, "R_A04_CHOL_BACKING_LIMIT"),
        (work, l.work, "R_A04_CHOL_WORK_LIMIT"),
        (payload, l.payload_bytes, "R_A04_CHOL_PAYLOAD_LIMIT"),
        (response, l.response_bytes, "R_A04_CHOL_RESPONSE_LIMIT"),
    ] {
        if need > cap {
            return Err(c.admission(code));
        }
    }
    Ok(())
}
fn overflow<W: Counter>(c: &Context<W>) -> CholErrorV1<W> {
    c.admission("R_A04_CHOL_RESOURCE_OVERFLOW")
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
#[derive(Clone, Copy)]
struct Stats {
    l: u64,
    s: u64,
    t: u64,
    d: u64,
    pack_chunks: u64,
    factor_dot_chunks: u64,
    row_dot_chunks: u64,
}
// Actual checked constant-time stats pricing temporaries, including the
// grouped u128 terms and returned scalar extent record.
pub(crate) const CHOL_QUOTE_STATS_ROLE: usize = std::mem::size_of::<Stats>()
    + 7 * std::mem::size_of::<u128>()
    + 7 * std::mem::size_of::<u64>()
    + std::mem::size_of::<R<Stats, u64>>()
    + std::mem::size_of::<&Context<u64>>();
fn stats<W: Counter>(c: &Context<W>, n: u64) -> R<Stats, W> {
    let l = mul(c, n, n)?;
    let down = sub(c, n, 1)?;
    let up = add(c, n, 1)?;
    let s = mul(c, n, up)? / 2;
    let t = mul(c, n, down)? / 2;
    let d = mul(c, mul(c, n, down)?, up)? / 6;
    let q = u128::from(down / 256);
    let r = u128::from(down % 256);
    // n^3 has already been checked in u64 above; all of these
    // nonnegative grouped intermediates are therefore bounded in u128.
    let tri = q.checked_mul(q + 1).ok_or_else(|| overflow(c))? / 2;
    let cubic = if q == 0 {
        0
    } else {
        q.checked_mul(q + 1)
            .and_then(|v| v.checked_mul(q - 1))
            .ok_or_else(|| overflow(c))?
            / 3
    };
    let row = 256u128
        .checked_mul(tri)
        .and_then(|v| v.checked_add(r * (q + 1)))
        .ok_or_else(|| overflow(c))?;
    let weighted = 65536u128
        .checked_mul(cubic)
        .and_then(|v| v.checked_add(32896 * tri))
        .and_then(|v| v.checked_add((q + 1) * (256 * q * r + r * (r + 1) / 2)))
        .ok_or_else(|| overflow(c))?;
    let factor = u128::from(n)
        .checked_mul(row)
        .and_then(|v| v.checked_sub(weighted))
        .ok_or_else(|| overflow(c))?;
    let narrow = |v| u64::try_from(v).map_err(|_| overflow(c));
    Ok(Stats {
        l,
        s,
        t,
        d,
        pack_chunks: narrow(row + u128::from(chunks(n)))?,
        factor_dot_chunks: narrow(factor)?,
        row_dot_chunks: narrow(row)?,
    })
}
pub(crate) fn factor_price<W: Counter>(
    c: &Context<W>,
    n: u64,
    r_a: u64,
) -> R<CholFactorQuoteV1, W> {
    let z = stats(c, n)?;
    let source_retained_full_bytes = mul(c, 8, r_a)?;
    let packed_bytes = mul(c, 8, z.s)?;
    let resident_bytes = add(c, source_retained_full_bytes, packed_bytes)?;
    let payload_bytes = add(c, resident_bytes, 2048)?;
    let response_bytes = 0;
    let physical_scan = r_a;
    let visible_scale = mul(c, 2, z.l)?;
    let original_diag_guard = mul(c, 2, n)?;
    let mirror_compare = mul(c, 2, z.t)?;
    let source_affine = mul(c, 8, add(c, z.l, z.t)?)?;
    let normalize_pack = mul(c, 5, z.s)?;
    let pack_affine = mul(c, 8, z.s)?;
    let factor_dot_arithmetic = mul(c, 4, z.d)?;
    let packed_dot_cursor = mul(c, 6, z.d)?;
    let packed_cell_cursor = mul(c, 8, z.s)?;
    let packed_col_base = mul(c, 3, n)?;
    let cell_arithmetic = mul(c, 4, z.s)?;
    let diagonal = mul(c, 12, n)?;
    let offdiag = mul(c, 2, z.t)?;
    let source_hash_bytes = add(c, 29, mul(c, 8, z.l)?)?;
    let factor_hash_bytes = add(c, 79, packed_bytes)?;
    let (source_hash, source_hash_blocks) = hash_price(c, source_hash_bytes)?;
    let (factor_hash, factor_hash_blocks) = hash_price(c, factor_hash_bytes)?;
    let metadata = add(c, 1536, mul(c, 64, n)?)?;
    let poll = sum(
        c,
        &[
            8,
            chunks(r_a),
            mul(c, n, chunks(n))?,
            mul(c, 2, z.pack_chunks)?,
            z.s,
            z.factor_dot_chunks,
        ],
    )?;
    let work = sum(
        c,
        &[
            physical_scan,
            visible_scale,
            original_diag_guard,
            mirror_compare,
            source_affine,
            normalize_pack,
            pack_affine,
            factor_dot_arithmetic,
            packed_dot_cursor,
            packed_cell_cursor,
            packed_col_base,
            cell_arithmetic,
            diagonal,
            offdiag,
            source_hash,
            factor_hash,
            metadata,
            poll,
        ],
    )?;
    Ok(CholFactorQuoteV1 {
        n,
        source_retained_full_bytes,
        packed_bytes,
        resident_bytes,
        work,
        payload_bytes,
        response_bytes,
        physical_scan,
        visible_scale,
        original_diag_guard,
        mirror_compare,
        source_affine,
        normalize_pack,
        pack_affine,
        factor_dot_arithmetic,
        packed_dot_cursor,
        packed_cell_cursor,
        packed_col_base,
        cell_arithmetic,
        diagonal,
        offdiag,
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
    n: u64,
    p: u64,
    r_a: u64,
    r_b: u64,
    shared: bool,
) -> R<CholSolveQuoteV1, W> {
    let z = stats(c, n)?;
    let np = mul(c, n, p)?;
    let tp = mul(c, z.t, p)?;
    let source_retained_full_bytes = mul(c, 8, r_a)?;
    let packed_bytes = mul(c, 8, z.s)?;
    let rhs_full_bytes = mul(c, 8, r_b)?;
    let rhs_additional_resident_bytes = if shared { 0 } else { rhs_full_bytes };
    let output_bytes = mul(c, 8, np)?;
    let resident_bytes = sum(
        c,
        &[
            source_retained_full_bytes,
            packed_bytes,
            rhs_additional_resident_bytes,
            output_bytes,
        ],
    )?;
    let payload_bytes = add(c, resident_bytes, 2048)?;
    let response_bytes = 0;
    let physical_scan = r_b;
    let normalization = mul(c, 5, np)?;
    let affine = mul(c, 8, np)?;
    let dot_arithmetic = mul(c, 8, tp)?;
    let packed_term_cursor = mul(c, 8, tp)?;
    let x_term_address = mul(c, 4, tp)?;
    let packed_row_setup = mul(c, 24, np)?;
    let row_arithmetic = mul(c, 12, np)?;
    let x_row_address = mul(c, 8, np)?;
    let adoption = np;
    let metadata = add(c, 1536, mul(c, 64, n)?)?;
    let per_rhs = sum(c, &[chunks(n), mul(c, 2, n)?, mul(c, 2, z.row_dot_chunks)?])?;
    let poll = sum(c, &[6, chunks(r_b), mul(c, p, per_rhs)?])?;
    let work = sum(
        c,
        &[
            physical_scan,
            normalization,
            affine,
            dot_arithmetic,
            packed_term_cursor,
            x_term_address,
            packed_row_setup,
            row_arithmetic,
            x_row_address,
            adoption,
            metadata,
            poll,
        ],
    )?;
    Ok(CholSolveQuoteV1 {
        n,
        p,
        source_retained_full_bytes,
        packed_bytes,
        rhs_owner_shared_with_retained_a: shared,
        rhs_full_bytes,
        rhs_additional_resident_bytes,
        output_bytes,
        resident_bytes,
        work,
        payload_bytes,
        response_bytes,
        physical_scan,
        normalization,
        affine,
        dot_arithmetic,
        packed_term_cursor,
        x_term_address,
        packed_row_setup,
        row_arithmetic,
        x_row_address,
        adoption,
        metadata,
        poll,
    })
}
fn reserve<T, W: Counter>(len: usize, c: &Context<W>) -> R<Vec<T>, W> {
    exact_reserve(len).map_err(|e| {
        c.error(
            match e {
                ReserveError::Alloc => "R_A04_CHOL_ALLOC",
                ReserveError::Capacity => "R_A04_CHOL_CAPACITY",
            },
            CholPhaseV1::BeforeAlloc,
            Coords::default(),
            Some("allocate"),
            None,
        )
    })
}
fn scan<W: Counter>(
    a: &NativeAffine<'_>,
    c: &mut Context<W>,
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
) -> R<(), W> {
    scan_owner(a, c, |c, event| match event {
        ScanEvent::Chunk(start) => c.poll(
            CholPhaseV1::ScanChunk,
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
                    CholStageV1::Factor => "R_A04_CHOL_A_NONFINITE",
                    CholStageV1::Solve => "R_A04_CHOL_B_NONFINITE",
                };
                Err(c.error(
                    code,
                    CholPhaseV1::ScanChunk,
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
fn fpos(i: usize, j: usize) -> Coords {
    Coords {
        row: Some(i as u64),
        col: Some(j as u64),
        ..Coords::default()
    }
}
fn cell(i: usize, j: usize, k: Option<usize>) -> Coords {
    Coords {
        pivot: Some(j as u64),
        term: k.map(|x| x as u64),
        ..fpos(i, j)
    }
}
fn spos(i: usize, j: usize, k: Option<usize>) -> Coords {
    Coords {
        row: Some(i as u64),
        rhs_col: Some(j as u64),
        term: k.map(|x| x as u64),
        ..Coords::default()
    }
}
fn read<W: Counter>(
    a: &NativeAffine<'_>,
    i: usize,
    j: usize,
    c: &mut Context<W>,
    phase: CholPhaseV1,
    pos: Coords,
) -> R<f64, W> {
    count!(c, affine_reads, 1);
    a.read(i, j)
        .ok_or_else(|| c.error("R_A04_CHOL_LAYOUT", phase, pos, None, None))
}
fn normalize_word<W: Counter>(
    v: f64,
    scale: f64,
    c: &mut Context<W>,
    phase: CholPhaseV1,
    pos: Coords,
) -> R<f64, W> {
    count!(c, normalization_attempts, 1);
    count!(c, arithmetic.normalize_divide, 1);
    let z = normalize(v, scale).map_err(|e| {
        let (code, bits) = match (c.stage, e) {
            (CholStageV1::Factor, NormError::NonFinite(x)) => {
                ("R_A04_CHOL_A_NORMALIZATION_NONFINITE", x)
            }
            (CholStageV1::Factor, NormError::Erasure(x)) => {
                ("R_A04_CHOL_A_NORMALIZATION_ERASURE", x)
            }
            (CholStageV1::Solve, NormError::NonFinite(x)) => {
                ("R_A04_CHOL_B_NORMALIZATION_NONFINITE", x)
            }
            (CholStageV1::Solve, NormError::Erasure(x)) => {
                ("R_A04_CHOL_B_NORMALIZATION_ERASURE", x)
            }
        };
        c.error(code, phase, pos, Some("normalize_divide"), Some(bits))
    })?;
    count!(c, normalized_words, 1);
    Ok(z)
}
fn finite<W: Counter>(
    v: f64,
    c: &Context<W>,
    phase: CholPhaseV1,
    pos: Coords,
    op: &'static str,
) -> R<f64, W> {
    if v.is_finite() {
        return Ok(v);
    }
    Err(c.error(
        match c.stage {
            CholStageV1::Factor => "R_A04_CHOL_FACTOR_NONFINITE",
            CholStageV1::Solve => "R_A04_CHOL_SOLVE_NONFINITE",
        },
        phase,
        pos,
        Some(op),
        Some(v.to_bits()),
    ))
}
macro_rules! rn {
    ($c:ident,$name:ident,$value:expr,$phase:expr,$pos:expr) => {{
        count!($c, arithmetic.$name, 1);
        let v = $value;
        finite(v, $c, $phase, $pos, stringify!($name))
    }};
}
fn advance<W: Counter>(
    n: usize,
    k: usize,
    cursor: usize,
    c: &Context<W>,
    phase: CholPhaseV1,
    pos: Coords,
) -> R<usize, W> {
    n.checked_sub(k)
        .and_then(|x| x.checked_sub(1))
        .and_then(|x| cursor.checked_add(x))
        .ok_or_else(|| c.identity(phase, pos))
}
fn get<W: Counter>(
    words: &[f64],
    i: usize,
    c: &Context<W>,
    phase: CholPhaseV1,
    pos: Coords,
) -> R<f64, W> {
    words.get(i).copied().ok_or_else(|| c.identity(phase, pos))
}
fn put<W: Counter>(
    words: &mut [f64],
    i: usize,
    v: f64,
    c: &Context<W>,
    phase: CholPhaseV1,
    pos: Coords,
) -> R<(), W> {
    *words.get_mut(i).ok_or_else(|| c.identity(phase, pos))? = v;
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
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
) -> R<PackedSeed, W> {
    use CholPhaseV1::*;
    let n = a.rows;
    let threshold = (32.0 * f64::EPSILON) * n as f64;
    let mut scale = 0.0_f64;
    c.scale_bits = Some(scale.to_bits());
    c.threshold_bits = Some(threshold.to_bits());
    if !threshold.is_finite() || threshold <= 0.0 {
        return Err(c.identity(Admitted, Coords::default()));
    }
    scan(a, c, poll)?;
    c.poll(SourceHeader, Coords::default(), poll)?;
    let mut source = StreamSha::new();
    source_bytes(&mut source, b"NV-A04-CHOL-A-F64-v1\0", c)?;
    source_bytes(&mut source, &(n as u64).to_le_bytes(), c)?;
    for j in 0..n {
        for start in (0..n).step_by(256) {
            c.poll(SourceColumnChunk, fpos(start, j), poll)?;
            for i in start..(start + 256).min(n) {
                let pos = fpos(i, j);
                let w = read(a, i, j, c, SourceColumnChunk, pos)?;
                count!(c, visible_scan_words, 1);
                scale = scale.max(w.abs());
                c.scale_bits = Some(scale.to_bits());
                // Include the primary raw word even on a subsequent guard refusal.
                source_bytes(&mut source, &w.to_bits().to_le_bytes(), c)?;
                if i == j {
                    count!(c, diagonal_checks, 1);
                    if w <= 0.0 {
                        return Err(c.error(
                            "R_A04_CHOL_DIAGONAL_NONPOSITIVE",
                            SourceColumnChunk,
                            pos,
                            Some("diagonal_nonpositive"),
                            Some(w.to_bits()),
                        ));
                    }
                } else if i > j {
                    count!(c, mirror_reads, 1);
                    let mirror = read(a, j, i, c, SourceColumnChunk, pos)?;
                    count!(c, symmetry_checks, 1);
                    if w != mirror {
                        let mut e = c.error(
                            "R_A04_CHOL_NOT_SYMMETRIC",
                            SourceColumnChunk,
                            pos,
                            Some("mirror_not_equal"),
                            Some(w.to_bits()),
                        );
                        e.mirror_raw_word = Some(mirror.to_bits());
                        return Err(e);
                    }
                }
            }
        }
    }
    if scale <= 0.0 || !scale.is_finite() {
        return Err(c.identity(SourceColumnChunk, Coords::default()));
    }
    c.poll(SourceFinalize, Coords::default(), poll)?;
    let source_digest = source.finish();
    c.poll(BeforeAlloc, Coords::default(), poll)?;
    Ok(PackedSeed {
        scale,
        threshold,
        source_digest,
    })
}
pub(crate) fn factor_kernel(
    a: &NativeAffine<'_>,
    q: &CholFactorQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
) -> R<Packed> {
    let seed = factor_scan(a, c, poll)?;
    let mut words = reserve::<f64, u32>((q.packed_bytes / 8) as usize, c)?;
    count!(c, packed_capacity_bytes, words.capacity() as u64 * 8);
    let meta = factor_into(a, q, c, poll, seed, &mut words)?;
    Ok(Packed {
        n: meta.n,
        scale: meta.scale,
        threshold: meta.threshold,
        source_digest: meta.source_digest,
        factor_digest: meta.factor_digest,
        words,
    })
}
pub(crate) fn factor_into<W: Counter>(
    a: &NativeAffine<'_>,
    q: &CholFactorQuoteV1,
    c: &mut Context<W>,
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
    seed: PackedSeed,
    words: &mut Vec<f64>,
) -> R<PackedMeta, W> {
    use CholPhaseV1::*;
    let n = a.rows;
    let PackedSeed {
        scale,
        threshold,
        source_digest,
    } = seed;
    if !words.is_empty() || words.capacity() as u64 * 8 < q.packed_bytes {
        return Err(c.identity(BeforeAlloc, Coords::default()));
    }
    for j in 0..n {
        for start in (j..n).step_by(256) {
            c.poll(PackLowerChunk, fpos(start, j), poll)?;
            for i in start..(start + 256).min(n) {
                let pos = fpos(i, j);
                let w = read(a, i, j, c, PackLowerChunk, pos)?;
                words.push(normalize_word(w, scale, c, PackLowerChunk, pos)?);
            }
        }
    }
    let mut base = 0usize;
    for j in 0..n {
        let mut cached_diag = 0.0;
        for i in j..n {
            let pos = cell(i, j, None);
            c.poll(FactorCell, pos, poll)?;
            let delta = i
                .checked_sub(j)
                .ok_or_else(|| c.identity(FactorCell, pos))?;
            let idx = base
                .checked_add(delta)
                .ok_or_else(|| c.identity(FactorCell, pos))?;
            count!(c, packed_cell_reads, 1);
            let original = get(words, idx, c, FactorCell, pos)?;
            let mut dot = 0.0_f64;
            let mut cursor_j = j;
            for start in (0..j).step_by(256) {
                c.poll(FactorDotChunk, cell(i, j, Some(start)), poll)?;
                for k in start..(start + 256).min(j) {
                    let term = cell(i, j, Some(k));
                    let idx_i = cursor_j
                        .checked_add(delta)
                        .ok_or_else(|| c.identity(FactorDotChunk, term))?;
                    count!(c, packed_dot_reads, 1);
                    let li = get(words, idx_i, c, FactorDotChunk, term)?;
                    count!(c, packed_dot_reads, 1);
                    let lj = get(words, cursor_j, c, FactorDotChunk, term)?;
                    let product = rn!(c, dot_product, li * lj, FactorDotChunk, term)?;
                    dot = rn!(c, dot_add, dot + product, FactorDotChunk, term)?;
                    cursor_j = advance(n, k, cursor_j, c, FactorDotChunk, term)?;
                    count!(c, factor_cursor_advances, 1);
                }
            }
            if cursor_j != base {
                return Err(c.identity(FactorCell, pos));
            }
            let mut d = rn!(c, cell_subtract, original - dot, FactorCell, pos)?;
            if i == j {
                count!(c, diagonal_pivots, 1);
                if d <= 0.0 {
                    return Err(c.error(
                        "R_A04_CHOL_NOT_SPD",
                        FactorCell,
                        pos,
                        Some("schur_diag_nonpositive"),
                        Some(d.to_bits()),
                    ));
                }
                let denom = original.abs().max(dot);
                if !denom.is_finite() || denom <= 0.0 {
                    return Err(c.identity(FactorCell, pos));
                }
                let ratio = rn!(c, diag_ratio, d / denom, FactorCell, pos)?;
                if ratio <= threshold {
                    return Err(c.error(
                        "R_A04_CHOL_NEAR_PIVOT",
                        FactorCell,
                        pos,
                        Some("diag_ratio_le_threshold"),
                        Some(ratio.to_bits()),
                    ));
                }
                d = rn!(c, diag_sqrt, d.sqrt(), FactorCell, pos)?;
                if d <= 0.0 {
                    return Err(c.identity(FactorCell, pos));
                }
                cached_diag = d;
            } else {
                d = rn!(c, offdiag_divide, d / cached_diag, FactorCell, pos)?;
            }
            put(words, idx, d, c, FactorCell, pos)?;
            count!(c, packed_cell_writes, 1);
            count!(c, factor_cells_completed, 1);
            if i == j {
                count!(c, pivots_completed, 1);
            }
        }
        base = n
            .checked_sub(j)
            .and_then(|x| base.checked_add(x))
            .ok_or_else(|| c.identity(FactorCell, cell(j, j, None)))?;
        count!(c, packed_col_advances, 1);
    }
    if base != words.len() {
        return Err(c.identity(FactorHeader, Coords::default()));
    }
    c.poll(FactorHeader, Coords::default(), poll)?;
    let mut hash = StreamSha::new();
    factor_bytes(&mut hash, b"NV-A04-CHOL-LLT-Ord-v1\0", c)?;
    factor_bytes(&mut hash, &(n as u64).to_le_bytes(), c)?;
    factor_bytes(&mut hash, &scale.to_bits().to_le_bytes(), c)?;
    factor_bytes(&mut hash, &threshold.to_bits().to_le_bytes(), c)?;
    factor_bytes(&mut hash, &source_digest, c)?;
    let mut base = 0usize;
    for j in 0..n {
        let end = n
            .checked_sub(j)
            .and_then(|x| base.checked_add(x))
            .ok_or_else(|| c.identity(PackedDigestColumnChunk, fpos(j, j)))?;
        let col = words
            .get(base..end)
            .ok_or_else(|| c.identity(PackedDigestColumnChunk, fpos(j, j)))?;
        for (block, part) in col.chunks(256).enumerate() {
            c.poll(PackedDigestColumnChunk, fpos(j + block * 256, j), poll)?;
            for &w in part {
                factor_bytes(&mut hash, &w.to_bits().to_le_bytes(), c)?;
            }
        }
        base = end;
    }
    if base != words.len() {
        return Err(c.identity(FactorFinalize, Coords::default()));
    }
    c.poll(FactorFinalize, Coords::default(), poll)?;
    let factor_digest = hash.finish();
    if c.counts.source_hash_bytes.into() != q.source_hash_bytes
        || c.counts.factor_hash_bytes.into() != q.factor_hash_bytes
    {
        return Err(c.identity(FactorFinalize, Coords::default()));
    }
    Ok(PackedMeta {
        n,
        scale,
        threshold,
        source_digest,
        factor_digest,
    })
}
pub(crate) fn solve_scan<W: Counter>(
    b: &NativeAffine<'_>,
    c: &mut Context<W>,
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
) -> R<(), W> {
    scan(b, c, poll)?;
    c.poll(CholPhaseV1::BeforeAlloc, Coords::default(), poll)
}
pub(crate) fn solve_kernel(
    f: &Packed,
    b: &NativeAffine<'_>,
    q: &CholSolveQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
) -> R<Vec<f64>> {
    solve_scan(b, c, poll)?;
    let mut x = reserve::<f64, u32>((q.output_bytes / 8) as usize, c)?;
    count!(c, x_capacity_bytes, x.capacity() as u64 * 8);
    solve_into(&f.borrow(), b, q, c, poll, &mut x)?;
    if x.capacity() as u64 * 8 != q.output_bytes {
        return Err(c.identity(CholPhaseV1::BeforeAdoptX, Coords::default()));
    }
    Ok(x)
}
pub(crate) fn solve_into<W: Counter>(
    f: &PackedRef<'_>,
    b: &NativeAffine<'_>,
    q: &CholSolveQuoteV1,
    c: &mut Context<W>,
    poll: &mut impl FnMut(CholPhaseV1, Coords) -> bool,
    x: &mut Vec<f64>,
) -> R<(), W> {
    use CholPhaseV1::*;
    let n = f.n;
    let p = b.cols;
    if !x.is_empty() || x.capacity() as u64 * 8 < q.output_bytes {
        return Err(c.identity(BeforeAlloc, Coords::default()));
    }
    for j in 0..p {
        let from = x.len();
        for start in (0..n).step_by(256) {
            c.poll(NormalizeChunk, spos(start, j, None), poll)?;
            for i in start..(start + 256).min(n) {
                let pos = spos(i, j, None);
                let w = read(b, i, j, c, NormalizeChunk, pos)?;
                x.push(normalize_word(w, f.scale, c, NormalizeChunk, pos)?);
            }
        }
        let end = from
            .checked_add(n)
            .ok_or_else(|| c.identity(ForwardRow, spos(0, j, None)))?;
        let col = x
            .get_mut(from..end)
            .ok_or_else(|| c.identity(ForwardRow, spos(0, j, None)))?;
        self::apply_chol_column!(f, n, j, col, c, poll);

        count!(c, staged_columns, 1);
    }
    if x.len() as u64 != q.output_bytes / 8
        || 8 * x.capacity() as u64 != c.counts.x_capacity_bytes.into()
    {
        return Err(c.error(
            "R_A04_CHOL_CAPACITY",
            BeforeAdoptX,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(())
}

// Shared normalized-column triangular body; one arithmetic source for both routes.
macro_rules! apply_chol_column {
    ($f:ident, $n:ident, $j:ident, $col:ident, $c:ident, $poll:ident) => {{
        // Ascending forward solve. Cursor starts at L[i,0]; after every
        // completed term, advance by the difference of packed column bases,
        // including the last term; then it points at the diagonal L[i,i].
        for i in 0..$n {
            let pos = spos(i, $j, None);
            $c.poll(ForwardRow, pos, $poll)?;
            let mut z = -0.0_f64;
            let mut cursor = i;
            for start in (0..i).step_by(256) {
                $c.poll(ForwardDotChunk, spos(i, $j, Some(start)), $poll)?;
                for k in start..(start + 256).min(i) {
                    let term = spos(i, $j, Some(k));
                    count!($c, forward_term_reads, 1);
                    let l = get(&$f.words, cursor, $c, ForwardDotChunk, term)?;
                    count!($c, forward_x_term_reads, 1);
                    let v = get($col, k, $c, ForwardDotChunk, term)?;
                    let product = rn!($c, forward_product, l * v, ForwardDotChunk, term)?;
                    z = rn!($c, forward_add, z + product, ForwardDotChunk, term)?;
                    cursor = advance($n, k, cursor, $c, ForwardDotChunk, term)?;
                    count!($c, forward_cursor_advances, 1);
                }
            }
            let orig = get($col, i, $c, ForwardRow, pos)?;
            let v = rn!($c, forward_numerator, orig - z, ForwardRow, pos)?;
            count!($c, forward_diagonal_reads, 1);
            let diag = get(&$f.words, cursor, $c, ForwardRow, pos)?;
            let result = rn!($c, forward_divide, v / diag, ForwardRow, pos)?;
            put($col, i, result, $c, ForwardRow, pos)?;
            count!($c, forward_rows_completed, 1);
        }
        // Reverse column base begins at final packed scalar and retreats
        // by preceding column length. Dot terms within a column contiguous.
        let mut base = $f
            .words
            .len()
            .checked_sub(1)
            .ok_or_else(|| $c.identity(BackwardRow, spos($n - 1, $j, None)))?;
        for i in (0..$n).rev() {
            let pos = spos(i, $j, None);
            $c.poll(BackwardRow, pos, $poll)?;
            let mut z = -0.0_f64;
            let mut cursor = base
                .checked_add(1)
                .ok_or_else(|| $c.identity(BackwardRow, pos))?;
            for start in (i + 1..$n).step_by(256) {
                $c.poll(BackwardDotChunk, spos(i, $j, Some(start)), $poll)?;
                for k in start..(start + 256).min($n) {
                    let term = spos(i, $j, Some(k));
                    count!($c, backward_term_reads, 1);
                    let l = get(&$f.words, cursor, $c, BackwardDotChunk, term)?;
                    count!($c, backward_x_term_reads, 1);
                    let v = get($col, k, $c, BackwardDotChunk, term)?;
                    let product = rn!($c, backward_product, l * v, BackwardDotChunk, term)?;
                    z = rn!($c, backward_add, z + product, BackwardDotChunk, term)?;
                    cursor = cursor
                        .checked_add(1)
                        .ok_or_else(|| $c.identity(BackwardDotChunk, term))?;
                    count!($c, backward_cursor_advances, 1);
                }
            }
            let expected = $n
                .checked_sub(i)
                .and_then(|x| base.checked_add(x))
                .ok_or_else(|| $c.identity(BackwardRow, pos))?;
            if cursor != expected {
                return Err($c.identity(BackwardRow, pos));
            }
            let orig = get($col, i, $c, BackwardRow, pos)?;
            let v = rn!($c, backward_numerator, orig - z, BackwardRow, pos)?;
            count!($c, backward_diagonal_reads, 1);
            let diag = get(&$f.words, base, $c, BackwardRow, pos)?;
            let result = rn!($c, backward_divide, v / diag, BackwardRow, pos)?;
            put($col, i, result, $c, BackwardRow, pos)?;
            count!($c, backward_rows_completed, 1);
            if i > 0 {
                base = $n
                    .checked_sub(i)
                    .and_then(|x| x.checked_add(1))
                    .and_then(|x| base.checked_sub(x))
                    .ok_or_else(|| $c.identity(BackwardRow, pos))?;
                count!($c, backward_col_retreats, 1);
            }
        }
        if base != 0 {
            return Err($c.identity(BackwardRow, spos(0, $j, None)));
        }
    }};
}
use apply_chol_column;

#[cfg(feature = "runtime-condition-experimental")]
#[allow(dead_code)] // private prerequisite; no estimator or public caller yet
mod normalized_column {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NormalizedColumnBoundaryPhaseV1 {
        Entry,
        Admission,
        InputChunk,
        BeforeBody,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NormalizedColumnEventV1 {
        Entry,
        InputChunk { start: u64 },
        BeforeBody,
        Body { phase: CholPhaseV1, coords: Coords },
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct NormalizedColumnProgressV1 {
        pub checked_words: u32,
        pub boundary_polls: u32,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct NormalizedColumnBoundaryErrorV1 {
        pub code: &'static str,
        pub phase: NormalizedColumnBoundaryPhaseV1,
        pub word: Option<u64>,
        pub raw_word: Option<u64>,
        pub need: Option<u64>,
        pub cap: Option<u64>,
        pub progress: NormalizedColumnProgressV1,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[allow(clippy::large_enum_variant)] // keep exact native diagnostic by value, without allocation
    pub(crate) enum NormalizedColumnErrorV1 {
        Boundary(NormalizedColumnBoundaryErrorV1),
        Body {
            error: CholErrorV1,
            progress: NormalizedColumnProgressV1,
        },
    }

    impl From<NormalizedColumnBoundaryErrorV1> for NormalizedColumnErrorV1 {
        fn from(error: NormalizedColumnBoundaryErrorV1) -> Self {
            Self::Boundary(error)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct NormalizedColumnQuoteV1 {
        pub n: u64,
        pub dot_arithmetic: u64,
        pub packed_term_cursor: u64,
        pub x_term_address: u64,
        pub packed_row_setup: u64,
        pub row_arithmetic: u64,
        pub x_row_address: u64,
        pub body_poll: u64,
        pub finite_check: u64,
        pub boundary_poll: u64,
        pub metadata: u64,
        pub work: u64,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct NormalizedColumnReceiptV1 {
        pub reserved_work: u64,
        pub progress: NormalizedColumnProgressV1,
        pub body_counts: CholCountsV1,
    }

    // Logical metadata roles, not a measurement of stack or process RSS.
    const _: () = assert!(
        std::mem::size_of::<NormalizedColumnQuoteV1>()
            + std::mem::size_of::<NormalizedColumnReceiptV1>()
            + std::mem::size_of::<NormalizedColumnErrorV1>()
            + std::mem::size_of::<NormalizedColumnBoundaryErrorV1>()
            + std::mem::size_of::<NormalizedColumnProgressV1>()
            + std::mem::size_of::<NormalizedColumnEventV1>()
            + std::mem::size_of::<Context>()
            + std::mem::size_of::<Stats>()
            + std::mem::size_of::<CholErrorV1>()
            <= 2048
    );

    fn boundary(
        code: &'static str,
        phase: NormalizedColumnBoundaryPhaseV1,
        progress: NormalizedColumnProgressV1,
    ) -> NormalizedColumnBoundaryErrorV1 {
        NormalizedColumnBoundaryErrorV1 {
            code,
            phase,
            word: None,
            raw_word: None,
            need: None,
            cap: None,
            progress,
        }
    }

    fn admission(
        code: &'static str,
        progress: NormalizedColumnProgressV1,
    ) -> NormalizedColumnBoundaryErrorV1 {
        boundary(code, NormalizedColumnBoundaryPhaseV1::Admission, progress)
    }

    fn resource_overflow(progress: NormalizedColumnProgressV1) -> NormalizedColumnBoundaryErrorV1 {
        admission("R_A04_CHOL_NORMALIZED_RESOURCE_OVERFLOW", progress)
    }

    fn normalized_order(
        f: &Packed,
        progress: NormalizedColumnProgressV1,
    ) -> Result<u64, NormalizedColumnBoundaryErrorV1> {
        // Revalidate immutable factor metadata, not the retained source or words.
        if !f.identity_ok() {
            return Err(admission("R_A04_CHOL_NORMALIZED_IDENTITY", progress));
        }
        let n = u64::try_from(f.n).map_err(|_| resource_overflow(progress))?;
        let square = n
            .checked_mul(n)
            .ok_or_else(|| resource_overflow(progress))?;
        if n == 0 || square > 100_000 {
            return Err(admission("R_A04_CHOL_NORMALIZED_SHAPE", progress));
        }
        Ok(n)
    }

    fn quote_for_n(
        n: u64,
        progress: NormalizedColumnProgressV1,
    ) -> Result<NormalizedColumnQuoteV1, NormalizedColumnBoundaryErrorV1> {
        // Use the same checked integer statistics and charge coefficients as
        // physical solve; no fictitious physical carrier or full solve quote.
        let c = Context::<u32>::new(CholStageV1::Solve);
        let calculate = || -> R<NormalizedColumnQuoteV1> {
            let z = stats(&c, n)?;
            let dot_arithmetic = mul(&c, 8, z.t)?;
            let packed_term_cursor = mul(&c, 8, z.t)?;
            let x_term_address = mul(&c, 4, z.t)?;
            let packed_row_setup = mul(&c, 24, n)?;
            let row_arithmetic = mul(&c, 12, n)?;
            let x_row_address = mul(&c, 8, n)?;
            let body_poll = sum(&c, &[mul(&c, 2, n)?, mul(&c, 2, z.row_dot_chunks)?])?;
            let finite_check = n;
            let boundary_poll = add(&c, chunks(n), 2)?;
            let metadata = add(&c, 512, mul(&c, 64, n)?)?;
            let work = sum(
                &c,
                &[
                    dot_arithmetic,
                    packed_term_cursor,
                    x_term_address,
                    packed_row_setup,
                    row_arithmetic,
                    x_row_address,
                    body_poll,
                    finite_check,
                    boundary_poll,
                    metadata,
                ],
            )?;
            Ok(NormalizedColumnQuoteV1 {
                n,
                dot_arithmetic,
                packed_term_cursor,
                x_term_address,
                packed_row_setup,
                row_arithmetic,
                x_row_address,
                body_poll,
                finite_check,
                boundary_poll,
                metadata,
                work,
            })
        };
        calculate().map_err(|_| resource_overflow(progress))
    }

    /// Private integer-only pricing of an existing normalized operator.
    pub(crate) fn normalized_column_price(
        f: &Packed,
    ) -> Result<NormalizedColumnQuoteV1, NormalizedColumnBoundaryErrorV1> {
        let progress = NormalizedColumnProgressV1::default();
        let n = normalized_order(f, progress)?;
        quote_for_n(n, progress)
    }

    fn poll_boundary(
        event: NormalizedColumnEventV1,
        phase: NormalizedColumnBoundaryPhaseV1,
        word: Option<u64>,
        progress: &mut NormalizedColumnProgressV1,
        poll: &mut impl FnMut(NormalizedColumnEventV1) -> bool,
    ) -> Result<(), NormalizedColumnBoundaryErrorV1> {
        progress.boundary_polls += 1;
        if poll(event) {
            Err(NormalizedColumnBoundaryErrorV1 {
                word,
                ..boundary("R_CANCELLED", phase, *progress)
            })
        } else {
            Ok(())
        }
    }

    /// Apply M^{-1} for M=A/s in the existing borrowed scratch. On any
    /// error the caller must discard the scratch; no outer commit occurs here.
    pub(crate) fn apply_normalized_column(
        f: &Packed,
        col: &mut [f64],
        work_cap: u64,
        poll: &mut impl FnMut(NormalizedColumnEventV1) -> bool,
    ) -> Result<NormalizedColumnReceiptV1, NormalizedColumnErrorV1> {
        let mut progress = NormalizedColumnProgressV1::default();
        poll_boundary(
            NormalizedColumnEventV1::Entry,
            NormalizedColumnBoundaryPhaseV1::Entry,
            None,
            &mut progress,
            poll,
        )?;
        let order = normalized_order(f, progress)?;
        if col.len() != f.n {
            return Err(admission("R_A04_CHOL_NORMALIZED_SHAPE", progress).into());
        }
        if work_cap > MAX_WORK {
            return Err(NormalizedColumnBoundaryErrorV1 {
                need: Some(work_cap),
                cap: Some(MAX_WORK),
                ..admission("R_A04_CHOL_NORMALIZED_WORK_CAPABILITY", progress)
            }
            .into());
        }
        let quote = quote_for_n(order, progress)?;
        if quote.work > work_cap {
            return Err(NormalizedColumnBoundaryErrorV1 {
                need: Some(quote.work),
                cap: Some(work_cap),
                ..admission("R_A04_CHOL_NORMALIZED_WORK_LIMIT", progress)
            }
            .into());
        }
        // The validated n^2 shape cap makes chunk offsets/counters bounded.
        // Visit all actual input words before any mutation.
        for (chunk, words) in col.chunks(256).enumerate() {
            let start = (chunk * 256) as u64;
            poll_boundary(
                NormalizedColumnEventV1::InputChunk { start },
                NormalizedColumnBoundaryPhaseV1::InputChunk,
                Some(start),
                &mut progress,
                poll,
            )?;
            for &word in words {
                let index = u64::from(progress.checked_words);
                progress.checked_words += 1;
                if !word.is_finite() {
                    return Err(NormalizedColumnBoundaryErrorV1 {
                        word: Some(index),
                        raw_word: Some(word.to_bits()),
                        ..boundary(
                            "R_A04_CHOL_NORMALIZED_INPUT_NONFINITE",
                            NormalizedColumnBoundaryPhaseV1::InputChunk,
                            progress,
                        )
                    }
                    .into());
                }
            }
        }
        poll_boundary(
            NormalizedColumnEventV1::BeforeBody,
            NormalizedColumnBoundaryPhaseV1::BeforeBody,
            None,
            &mut progress,
            poll,
        )?;

        let mut context = Context::new(CholStageV1::Solve);
        let native = (|| -> R<()> {
            use CholPhaseV1::*;
            let n = f.n;
            let j = 0usize;
            let c = &mut context;
            let body_poll =
                &mut |phase, coords| poll(NormalizedColumnEventV1::Body { phase, coords });
            super::apply_chol_column!(f, n, j, col, c, body_poll);
            Ok(())
        })();
        native.map_err(|error| NormalizedColumnErrorV1::Body { error, progress })?;
        Ok(NormalizedColumnReceiptV1 {
            reserved_work: quote.work,
            progress,
            body_counts: context.counts,
        })
    }
}

#[cfg(feature = "runtime-condition-experimental")]
#[allow(unused_imports)] // frozen private types for future condition consumers and tests
pub(crate) use normalized_column::*;

#[cfg(all(test, feature = "runtime-condition-experimental"))]
mod normalized_column_tests;

#[cfg(test)]
#[path = "n7c1_chol_counter_quote_boundary_r.rs"]
mod n7c1_chol_counter_quote_boundary_r;
