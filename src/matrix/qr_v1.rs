//! Bounded reusable ordinary finite-F64 column-pivoted Householder QR.
#![allow(clippy::result_large_err)] // fixed typed error/actual prefix, no heap
use super::factor_native::{
    NativeAffine, NormError, ReserveError, ScanEvent, exact_reserve, normalize, scan_owner,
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
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct QrArithmeticCountsV1 {
    pub normalize_divide: u32,
    pub norm_divide: u32,
    pub norm_square: u32,
    pub norm_add: u32,
    pub norm_sqrt: u32,
    pub norm_rescale: u32,
    pub rank_threshold: u32,
    pub reflector_v0: u32,
    pub reflector_tail_divide: u32,
    pub reflector_tau_ratio: u32,
    pub reflector_tau_subtract: u32,
    pub reflector_dot_product: u32,
    pub reflector_dot_add: u32,
    pub reflector_gamma: u32,
    pub reflector_head_subtract: u32,
    pub reflector_tail_product: u32,
    pub reflector_tail_subtract: u32,
    pub residual_rescale: u32,
    pub back_product: u32,
    pub back_add: u32,
    pub back_numerator: u32,
    pub back_divide: u32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct QrCountsV1 {
    pub owner_scan_words: u32,
    pub visible_scale_words: u32,
    pub normalization_attempts: u32,
    pub normalized_words: u32,
    pub norm_calls: u32,
    pub norm_max_words: u32,
    pub norm_scaled_words: u32,
    pub norm_zero_returns: u32,
    pub candidate_norms: u32,
    pub pivot_comparisons: u32,
    pub full_column_swap_pairs: u32,
    pub permutation_swaps: u32,
    pub identity_reflectors: u32,
    pub nontrivial_reflectors: u32,
    pub pivots_completed: u32,
    pub identity_applications_skipped: u32,
    pub reflector_applications: u32,
    pub back_rows_completed: u32,
    pub scatter_words: u32,
    pub staged_columns: u32,
    pub arithmetic: QrArithmeticCountsV1,
    pub polls: u32,
    pub affine_reads: u32,
    pub tail_zero_words: u32,
    pub output_init_words: u32,
    pub source_hash_bytes: u32,
    pub factor_hash_bytes: u32,
    pub packed_capacity_bytes: u32,
    pub tau_capacity_bytes: u32,
    pub perm_capacity_bytes: u32,
    pub scratch_capacity_bytes: u32,
    pub x_capacity_bytes: u32,
    pub residual_capacity_bytes: u32,
    pub output_adopt_scan_words: u32,
    pub residual_adopt_scan_words: u32,
    pub output_adoptions: u32,
    pub residual_adoptions: u32,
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
pub struct QrErrorV1 {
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
    pub counts_prefix: QrCountsV1,
}
impl std::fmt::Display for QrErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for QrErrorV1 {}
pub(crate) type R<T> = Result<T, QrErrorV1>;
#[derive(Clone, Copy)]
pub(crate) struct Context {
    pub stage: QrStageV1,
    pub counts: QrCountsV1,
}
impl Context {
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
    ) -> QrErrorV1 {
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
    pub fn admission(&self, code: &'static str) -> QrErrorV1 {
        self.error(code, QrPhaseV1::Admission, Coords::default(), None, None)
    }
    pub fn poll(
        &mut self,
        phase: QrPhaseV1,
        pos: Coords,
        poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
    ) -> R<()> {
        self.counts.polls += 1;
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
impl Packed {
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
fn overflow(c: &Context) -> QrErrorV1 {
    c.admission("R_A04_QR_RESOURCE_OVERFLOW")
}
fn add(c: &Context, a: u64, b: u64) -> R<u64> {
    a.checked_add(b).ok_or_else(|| overflow(c))
}
fn sub(c: &Context, a: u64, b: u64) -> R<u64> {
    a.checked_sub(b).ok_or_else(|| overflow(c))
}
fn mul(c: &Context, a: u64, b: u64) -> R<u64> {
    a.checked_mul(b).ok_or_else(|| overflow(c))
}
fn sum(c: &Context, x: &[u64]) -> R<u64> {
    x.iter().try_fold(0, |a, &b| add(c, a, b))
}
fn chunks(n: u64) -> u64 {
    n.div_ceil(256)
}
fn hash_price(c: &Context, n: u64) -> R<(u64, u64)> {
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
fn stats(c: &Context, m: u64, n: u64) -> R<Stats> {
    let mut z = Stats::default();
    // Tall matrix m*n<=100000 implies n<=316. Charge 64n; never loop per RHS here.
    for k in 0..n {
        let h = sub(c, m, k)?;
        let t = sub(c, h, 1)?;
        let nc = sub(c, n, k)?;
        let s = sub(c, nc, 1)?;
        z.q = add(c, z.q, nc)?;
        z.v = add(c, z.v, mul(c, h, nc)?)?;
        z.t = add(c, z.t, t)?;
        z.u = add(c, z.u, s)?;
        z.d = add(c, z.d, mul(c, t, s)?)?;
        z.cc_h = add(c, z.cc_h, mul(c, nc, chunks(h))?)?;
        z.c_h = add(c, z.c_h, chunks(h))?;
        z.c_t = add(c, z.c_t, chunks(t))?;
        z.sc_h = add(c, z.sc_h, mul(c, s, chunks(h))?)?;
        z.c_s = add(c, z.c_s, chunks(s))?;
    }
    Ok(z)
}
pub(crate) fn factor_price(c: &Context, m: u64, n: u64, r_a: u64) -> R<QrFactorQuoteV1> {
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
    let swap_max = mul(c, 3, mul(c, add(c, m, 1)?, sub(c, n, 1)?)?)?;
    let reflector_tail_zero = mul(c, 2, z.t)?;
    let tail_pack = mul(c, 5, z.t)?;
    let scalar = mul(c, 20, n)?;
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
            mul(c, sub(c, n, 1)?, chunks(m))?,
            mul(c, 2, n)?,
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
pub(crate) fn solve_price(
    c: &Context,
    shape: [u64; 3],
    owners: [u64; 2],
    shared: bool,
) -> R<QrSolveQuoteV1> {
    let [m, n, p] = shape;
    let [r_a, r_b] = owners;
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
fn reserve<T>(len: usize, c: &Context) -> R<Vec<T>> {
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
fn scan(
    a: &NativeAffine<'_>,
    c: &mut Context,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<()> {
    scan_owner(a, c, |c, event| match event {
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
            c.counts.owner_scan_words += 1;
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
fn read(
    a: &NativeAffine<'_>,
    i: usize,
    j: usize,
    c: &mut Context,
    phase: QrPhaseV1,
    pos: Coords,
) -> R<f64> {
    c.counts.affine_reads += 1;
    a.read(i, j)
        .ok_or_else(|| c.error("R_A04_QR_LAYOUT", phase, pos, None, None))
}
fn normalize_word(v: f64, scale: f64, c: &mut Context, phase: QrPhaseV1, pos: Coords) -> R<f64> {
    c.counts.arithmetic.normalize_divide += 1;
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
fn finite(v: f64, c: &Context, phase: QrPhaseV1, pos: Coords, op: &'static str) -> R<f64> {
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
    ($c:expr,$name:ident,$value:expr,$phase:expr,$pos:expr) => {{
        $c.counts.arithmetic.$name += 1;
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
fn norm(
    words: &[f64],
    site: NormSite,
    c: &mut Context,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<f64> {
    c.counts.norm_calls += 1;
    let mut scale = 0.0_f64;
    for (block, part) in words.chunks(256).enumerate() {
        let start = site.row0 + block * 256;
        c.poll(site.max, at_row(site.pos, start), poll)?;
        for &w in part {
            c.counts.norm_max_words += 1;
            scale = scale.max(w.abs());
        }
    }
    if scale == 0.0 {
        c.counts.norm_zero_returns += 1;
        return Ok(0.0);
    }
    let mut acc = 0.0_f64;
    for (block, part) in words.chunks(256).enumerate() {
        let start = site.row0 + block * 256;
        c.poll(site.sum, at_row(site.pos, start), poll)?;
        for (i, &w) in part.iter().enumerate() {
            c.counts.norm_scaled_words += 1;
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
fn apply(
    fcol: &[f64],
    tau: f64,
    x: &mut [f64],
    site: ApplySite,
    c: &mut Context,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<()> {
    if tau == 0.0 {
        c.counts.identity_applications_skipped += 1;
        return Ok(());
    }
    c.counts.reflector_applications += 1;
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
fn source_bytes(h: &mut StreamSha, data: &[u8], c: &mut Context) -> R<()> {
    h.update(data).ok_or_else(|| overflow(c))?;
    c.counts.source_hash_bytes += data.len() as u32;
    Ok(())
}
fn factor_bytes(h: &mut StreamSha, data: &[u8], c: &mut Context) -> R<()> {
    h.update(data).ok_or_else(|| overflow(c))?;
    c.counts.factor_hash_bytes += data.len() as u32;
    Ok(())
}
pub(crate) fn factor_kernel(
    a: &NativeAffine<'_>,
    q: &QrFactorQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<Packed> {
    use QrPhaseV1::*;
    scan(a, c, poll)?;
    let m = a.rows;
    let n = a.cols;
    c.poll(SourceHeader, Coords::default(), poll)?;
    let mut source_hash = StreamSha::new();
    source_bytes(&mut source_hash, b"NV-A04-QR-A-F64-v1\0", c)?;
    source_bytes(&mut source_hash, &(m as u64).to_le_bytes(), c)?;
    source_bytes(&mut source_hash, &(n as u64).to_le_bytes(), c)?;
    let mut scale = 0.0_f64;
    for j in 0..n {
        for start in (0..m).step_by(256) {
            c.poll(SourceColumnChunk, fpos(Some(start), Some(j), None), poll)?;
            for i in start..(start + 256).min(m) {
                let w = read(a, i, j, c, SourceColumnChunk, fpos(Some(i), Some(j), None))?;
                c.counts.visible_scale_words += 1;
                scale = scale.max(w.abs());
                source_bytes(&mut source_hash, &w.to_bits().to_le_bytes(), c)?;
            }
        }
    }
    if scale == 0.0 {
        return Err(c.error(
            "R_A04_QR_ZERO_SCALE",
            SourceColumnChunk,
            Coords::default(),
            Some("scale"),
            None,
        ));
    }
    c.poll(SourceFinalize, Coords::default(), poll)?;
    let source_digest = source_hash.finish();
    c.poll(BeforeAlloc, Coords::default(), poll)?;
    let mut words = reserve::<f64>((q.packed_bytes / 8) as usize, c)?;
    c.counts.packed_capacity_bytes = (8 * words.capacity()) as u32;
    let mut tau = reserve::<f64>(n, c)?;
    c.counts.tau_capacity_bytes = (8 * tau.capacity()) as u32;
    let mut perm = reserve::<u64>(n, c)?;
    c.counts.perm_capacity_bytes = (8 * perm.capacity()) as u32;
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
                c.counts.normalization_attempts += 1;
                let w = read(a, i, j, c, PackColumnChunk, pos)?;
                let z = normalize_word(w, scale, c, PackColumnChunk, pos)?;
                words.push(z);
                c.counts.normalized_words += 1;
            }
        }
    }
    let mut initial = 0.0;
    let mut threshold = 0.0;
    for k in 0..n {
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
            c.counts.candidate_norms += 1;
            if j == k {
                chosen = x;
            } else {
                c.counts.pivot_comparisons += 1;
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
                    c.counts.full_column_swap_pairs += 1;
                }
            }
            perm.swap(k, best);
            c.counts.permutation_swaps += 1;
        }
        let scalar_pos = fpos(Some(k), Some(k), Some(k));
        c.poll(ReflectorPrepare, scalar_pos, poll)?;
        let alpha = words[k * m + k];
        let mut zero = true;
        for start in (k + 1..m).step_by(256) {
            c.poll(TailZeroChunk, fpos(Some(start), Some(k), Some(k)), poll)?;
            for i in start..(start + 256).min(m) {
                c.counts.tail_zero_words += 1;
                zero &= words[k * m + i] == 0.0;
            }
        }
        let t = if zero {
            c.counts.identity_reflectors += 1;
            0.0
        } else {
            c.counts.nontrivial_reflectors += 1;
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
        c.counts.pivots_completed += 1;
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
    c.poll(FactorHeader, Coords::default(), poll)?;
    let mut hash = StreamSha::new();
    factor_bytes(&mut hash, b"NV-A04-QR-CP-Ord-v1\0", c)?;
    factor_bytes(&mut hash, &(m as u64).to_le_bytes(), c)?;
    factor_bytes(&mut hash, &(n as u64).to_le_bytes(), c)?;
    factor_bytes(&mut hash, &scale.to_bits().to_le_bytes(), c)?;
    factor_bytes(&mut hash, &threshold.to_bits().to_le_bytes(), c)?;
    factor_bytes(&mut hash, &source_digest, c)?;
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
    if u64::from(c.counts.source_hash_bytes) != q.source_hash_bytes
        || u64::from(c.counts.factor_hash_bytes) != q.factor_hash_bytes
    {
        return Err(c.error(
            "R_A04_QR_FACTOR_IDENTITY",
            FactorFinalize,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(Packed {
        m,
        n,
        scale,
        initial,
        threshold,
        source_digest,
        factor_digest,
        words,
        tau,
        perm,
    })
}
pub(crate) fn solve_kernel(
    f: &Packed,
    b: &NativeAffine<'_>,
    q: &QrSolveQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(QrPhaseV1, Coords) -> bool,
) -> R<(Vec<f64>, Vec<f64>)> {
    use QrPhaseV1::*;
    scan(b, c, poll)?;
    let m = f.m;
    let n = f.n;
    let p = b.cols;
    c.poll(BeforeAlloc, Coords::default(), poll)?;
    let mut scratch = reserve::<f64>(m, c)?;
    c.counts.scratch_capacity_bytes = (8 * scratch.capacity()) as u32;
    let mut x = reserve::<f64>((q.output_bytes / 8) as usize, c)?;
    c.counts.x_capacity_bytes = (8 * x.capacity()) as u32;
    let mut residuals = reserve::<f64>(p, c)?;
    c.counts.residual_capacity_bytes = (8 * residuals.capacity()) as u32;
    for j in 0..p {
        scratch.clear();
        for start in (0..m).step_by(256) {
            c.poll(NormalizeChunk, spos(Some(start), j, None, None), poll)?;
            for i in start..(start + 256).min(m) {
                let pos = spos(Some(i), j, None, None);
                c.counts.normalization_attempts += 1;
                let w = read(b, i, j, c, NormalizeChunk, pos)?;
                let z = normalize_word(w, f.scale, c, NormalizeChunk, pos)?;
                scratch.push(z);
                c.counts.normalized_words += 1;
            }
        }
        for k in 0..n {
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
                &mut scratch,
                site,
                c,
                poll,
            )?;
        }
        let res_pos = spos(None, j, None, None);
        let local = norm(
            &scratch[n..],
            NormSite {
                pos: res_pos,
                row0: n,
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
        residuals.push(residual);
        for i in (0..n).rev() {
            let pos = spos(Some(i), j, None, None);
            c.poll(BackRow, pos, poll)?;
            let mut z = -0.0_f64;
            for start in (i + 1..n).step_by(256) {
                c.poll(BackTermChunk, spos(Some(i), j, None, Some(start)), poll)?;
                for k in start..(start + 256).min(n) {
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
            c.counts.back_rows_completed += 1;
        }
        // The only X allocation; initialize this column, then scatter actual
        // original column coordinates from the immutable permutation.
        for start in (0..n).step_by(256) {
            c.poll(OutputInitChunk, spos(Some(start), j, None, None), poll)?;
            let len = (start + 256).min(n) - start;
            x.extend(std::iter::repeat_n(0.0, len));
            c.counts.output_init_words += len as u32;
        }
        for start in (0..n).step_by(256) {
            c.poll(ScatterChunk, spos(Some(start), j, None, None), poll)?;
            for i in start..(start + 256).min(n) {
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
                c.counts.scatter_words += 1;
            }
        }
        c.counts.staged_columns += 1;
    }
    if x.len() != n * p
        || residuals.len() != p
        || 8 * x.capacity() as u64 != q.output_bytes
        || 8 * residuals.capacity() as u64 != q.residual_bytes
    {
        return Err(c.error(
            "R_A04_QR_CAPACITY",
            BeforeAdoptX,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok((x, residuals))
}
