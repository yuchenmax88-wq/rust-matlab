//! Ordinary finite binary64 reusable suffix-pivot LU (A04-01a).
#![allow(clippy::result_large_err)] // bounded error snapshot, no diagnostic heap
use crate::content_digest::StreamSha;

pub const ALGORITHM: &str = "dense-lu-pp-suffix-v1";
pub const PROFILE: &str = "ordinary-f64-v1";
pub const MAX_RESIDENT: u64 = 8 * 1024 * 1024;
pub const MAX_WORK: u64 = 40_000_000;
pub const MAX_PAYLOAD: u64 = 16 * 1024 * 1024;
pub const MAX_RESPONSE: u64 = 2 * 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuLimitsV1 {
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
}
impl Default for LuLimitsV1 {
    fn default() -> Self {
        Self {
            resident_bytes: MAX_RESIDENT,
            work: MAX_WORK,
            payload_bytes: MAX_PAYLOAD,
            response_bytes: 0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuStageV1 {
    Factor,
    Solve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuPhaseV1 {
    Entry,
    Admission,
    Admitted,
    ScanChunk,
    SourceColumn,
    PackRow,
    Pivot,
    Eliminate,
    DigestRow,
    NormalizeColumn,
    ForwardPivot,
    BackRow,
    BeforeAdopt,
    Commit,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LuFactorCountsV1 {
    pub full_source_scan_words: u64,
    pub source_visible_scale_words: u64,
    pub normalization_attempts: u64,
    pub normalized_coefficients: u64,
    pub pivot_search_comparisons: u64,
    pub pivots_completed: u64,
    pub pivot_active_growth_checks: u64,
    pub pivot_suffix_swaps: u64,
    pub multiplier_divisions: u64,
    pub coefficient_products: u64,
    pub coefficient_subtractions: u64,
    pub coefficient_growth_checks: u64,
    pub affine_reads: u64,
    pub polls: u64,
    pub source_hash_bytes: u64,
    pub factor_hash_bytes: u64,
    pub packed_capacity_bytes: u64,
    pub pivot_capacity_bytes: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LuSolveCountsV1 {
    pub full_rhs_scan_words: u64,
    pub rhs_normalization_attempts: u64,
    pub normalized_rhs_words: u64,
    pub forward_pivots_completed: u64,
    pub forward_row_swaps: u64,
    pub forward_products: u64,
    pub forward_subtractions: u64,
    pub back_products: u64,
    pub back_adds: u64,
    pub back_numerator_subtractions: u64,
    pub back_divisions: u64,
    pub back_rows_completed: u64,
    pub affine_reads: u64,
    pub polls: u64,
    pub output_capacity_bytes: u64,
    pub output_adopt_finite_scan: u64,
    pub output_adoptions: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuCountsPrefixV1 {
    Factor(LuFactorCountsV1),
    Solve(LuSolveCountsV1),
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
pub struct LuErrorV1 {
    pub code: &'static str,
    pub stage: LuStageV1,
    pub phase: LuPhaseV1,
    pub physical_word: Option<u64>,
    pub row: Option<u64>,
    pub col: Option<u64>,
    pub pivot: Option<u64>,
    pub rhs_col: Option<u64>,
    pub term: Option<u64>,
    pub operation: Option<&'static str>,
    pub raw_word: Option<u64>,
    pub counts_prefix: LuCountsPrefixV1,
}
impl std::fmt::Display for LuErrorV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:?}/{:?}", self.code, self.stage, self.phase)
    }
}
impl std::error::Error for LuErrorV1 {}
pub(crate) type L<T> = Result<T, LuErrorV1>;
#[derive(Clone, Copy)]
pub(crate) struct Context {
    pub counts: LuCountsPrefixV1,
    #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
    native_dense_lu: bool,
}
impl Context {
    pub fn new(stage: LuStageV1) -> Self {
        Self {
            counts: match stage {
                LuStageV1::Factor => LuCountsPrefixV1::Factor(LuFactorCountsV1::default()),
                LuStageV1::Solve => LuCountsPrefixV1::Solve(LuSolveCountsV1::default()),
            },
            #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
            native_dense_lu: false,
        }
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn new_native_dense_lu(stage: LuStageV1) -> Self {
        #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
        {
            let mut c = Self::new(stage);
            c.native_dense_lu = true;
            c
        }
        #[cfg(not(test))]
        {
            Self::new(stage)
        }
    }
    pub fn f(&mut self) -> &mut LuFactorCountsV1 {
        if let LuCountsPrefixV1::Factor(x) = &mut self.counts {
            x
        } else {
            unreachable!()
        }
    }
    pub fn s(&mut self) -> &mut LuSolveCountsV1 {
        if let LuCountsPrefixV1::Solve(x) = &mut self.counts {
            x
        } else {
            unreachable!()
        }
    }
    pub fn error(
        &self,
        code: &'static str,
        phase: LuPhaseV1,
        coords: Coords,
        operation: Option<&'static str>,
        raw_word: Option<u64>,
    ) -> LuErrorV1 {
        LuErrorV1 {
            code,
            stage: match self.counts {
                LuCountsPrefixV1::Factor(_) => LuStageV1::Factor,
                LuCountsPrefixV1::Solve(_) => LuStageV1::Solve,
            },
            phase,
            physical_word: coords.physical_word,
            row: coords.row,
            col: coords.col,
            pivot: coords.pivot,
            rhs_col: coords.rhs_col,
            term: coords.term,
            operation,
            raw_word,
            counts_prefix: self.counts,
        }
    }
    pub fn admission(&self, code: &'static str) -> LuErrorV1 {
        self.error(code, LuPhaseV1::Admission, Coords::default(), None, None)
    }
    pub fn poll(
        &mut self,
        phase: LuPhaseV1,
        coords: Coords,
        poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
    ) -> L<()> {
        match &mut self.counts {
            LuCountsPrefixV1::Factor(x) => x.polls += 1,
            LuCountsPrefixV1::Solve(x) => x.polls += 1,
        }
        #[cfg(all(test, feature = "runtime-scalable-value-experimental"))]
        if self.native_dense_lu {
            crate::resource_context_v1::ledger_v1::native_dense_lu_poll_test(
                phase,
                coords,
                self.counts,
            );
        }
        if poll(phase, coords) {
            return Err(self.error("R_CANCELLED", phase, coords, None, None));
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuFactorQuoteV1 {
    pub n: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub pivot_bytes: u64,
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub physical_scan: u64,
    pub scale: u64,
    pub normalize_pack: u64,
    pub pivot_select_record: u64,
    pub active_swap_max: u64,
    pub multiplier: u64,
    pub coefficient_update: u64,
    pub growth_guard: u64,
    pub signed_affine_address: u64,
    pub metadata: u64,
    pub source_hash: u64,
    pub factor_hash: u64,
    pub source_hash_bytes: u64,
    pub factor_hash_bytes: u64,
    pub source_hash_blocks: u64,
    pub factor_hash_blocks: u64,
    pub poll: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuSolveQuoteV1 {
    pub n: u64,
    pub p: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub pivot_bytes: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub rhs_full_bytes: u64,
    pub rhs_additional_resident_bytes: u64,
    pub output_bytes: u64,
    pub resident_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
    pub physical_scan: u64,
    pub normalize: u64,
    pub swap_max: u64,
    pub forward: u64,
    pub back_terms: u64,
    pub back_cell: u64,
    pub output_adopt_finite_scan: u64,
    pub affine_address: u64,
    pub metadata: u64,
    pub poll: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuFactorReceiptV1 {
    pub counts: LuFactorCountsV1,
    pub reserved_work: u64,
    pub source_retained_full_bytes: u64,
    pub packed_bytes: u64,
    pub pivot_bytes: u64,
    pub factor_numeric_resident_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LuSolveReceiptV1 {
    pub counts: LuSolveCountsV1,
    pub reserved_work: u64,
    pub rhs_owner_shared_with_retained_a: bool,
    pub rhs_full_bytes: u64,
    pub rhs_additional_resident_bytes: u64,
    pub output_bytes: u64,
    pub solve_numeric_resident_bytes: u64,
}
#[rustfmt::skip] #[cfg(not(feature = "runtime-qr-experimental"))] pub(crate) struct Affine<'a> {
    pub owner: &'a [f64],
    pub rows: usize,
    pub cols: usize,
    pub offset: u64,
    pub strides: [i64; 2],
}
// Only this backend constructs Packed; fields immutable once Arc-backed by host.
pub(crate) struct Packed {
    n: usize,
    scale: f64,
    eps: f64,
    source_digest: [u8; 32],
    factor_digest: [u8; 32],
    words: Vec<f64>,
    pivots: Vec<u64>,
}
impl Packed {
    pub fn n(&self) -> usize {
        self.n
    }
    pub fn scale(&self) -> f64 {
        self.scale
    }
    pub fn eps(&self) -> f64 {
        self.eps
    }
    pub fn source_digest(&self) -> [u8; 32] {
        self.source_digest
    }
    pub fn factor_digest(&self) -> [u8; 32] {
        self.factor_digest
    }
    pub fn capacities(&self) -> (u64, u64) {
        (
            self.words.capacity() as u64 * 8,
            self.pivots.capacity() as u64 * 8,
        )
    }
    #[cfg(test)]
    pub(crate) fn witness(&self) -> (&[f64], &[u64]) {
        (&self.words, &self.pivots)
    }
}
const _: () = assert!(
    std::mem::size_of::<LuFactorQuoteV1>() + std::mem::size_of::<LuFactorReceiptV1>() <= 512
);
const _: () =
    assert!(std::mem::size_of::<LuSolveQuoteV1>() + std::mem::size_of::<LuSolveReceiptV1>() <= 512);
const _: () = assert!(std::mem::size_of::<StreamSha>() <= 256);
pub(crate) fn validate_limits(l: LuLimitsV1, c: &Context) -> L<()> {
    if l.resident_bytes > MAX_RESIDENT
        || l.work > MAX_WORK
        || l.payload_bytes > MAX_PAYLOAD
        || l.response_bytes > MAX_RESPONSE
    {
        return Err(c.admission("R_A04_CAPABILITY"));
    }
    Ok(())
}
pub(crate) fn admit(
    c: &Context,
    l: LuLimitsV1,
    resident: u64,
    work: u64,
    payload: u64,
    response: u64,
) -> L<()> {
    for (need, cap, code) in [
        (resident, l.resident_bytes, "R_A04_BACKING_LIMIT"),
        (work, l.work, "R_A04_WORK_LIMIT"),
        (payload, l.payload_bytes, "R_A04_PAYLOAD_LIMIT"),
        (response, l.response_bytes, "R_A04_RESPONSE_LIMIT"),
    ] {
        if need > cap {
            return Err(c.admission(code));
        }
    }
    Ok(())
}
fn overflow(c: &Context) -> LuErrorV1 {
    c.admission("R_A04_RESOURCE_OVERFLOW")
}
fn add(c: &Context, a: u64, b: u64) -> L<u64> {
    a.checked_add(b).ok_or_else(|| overflow(c))
}
fn mul(c: &Context, a: u64, b: u64) -> L<u64> {
    a.checked_mul(b).ok_or_else(|| overflow(c))
}
fn sum(c: &Context, xs: &[u64]) -> L<u64> {
    xs.iter().try_fold(0, |a, &b| add(c, a, b))
}
fn triangular(c: &Context, n: u64) -> L<u64> {
    Ok(mul(c, n, n.checked_sub(1).ok_or_else(|| overflow(c))?)? / 2)
}
fn hash_price(c: &Context, n: u64) -> L<(u64, u64)> {
    let blocks = add(c, n, 9)?.div_ceil(64);
    Ok((add(c, n, mul(c, 64, blocks)?)?, blocks))
}
pub(crate) fn factor_price(c: &Context, n: u64, r_a: u64) -> L<LuFactorQuoteV1> {
    let nn = mul(c, n, n)?;
    let q = triangular(c, n)?;
    let t = mul(
        c,
        mul(c, n, n.checked_sub(1).ok_or_else(|| overflow(c))?)?,
        mul(c, 2, n)?.checked_sub(1).ok_or_else(|| overflow(c))?,
    )? / 6;
    let source_retained_full_bytes = mul(c, 8, r_a)?;
    let packed_bytes = mul(c, 8, nn)?;
    let pivot_bytes = mul(c, 8, n)?;
    let resident_bytes = sum(c, &[source_retained_full_bytes, packed_bytes, pivot_bytes])?;
    let payload_bytes = add(c, resident_bytes, 1536)?;
    let response_bytes = 0;
    let physical_scan = r_a;
    let scale = mul(c, 2, nn)?;
    let normalize_pack = mul(c, 5, nn)?;
    let pivot_select_record = add(c, mul(c, 3, q)?, mul(c, 4, n)?)?;
    let active_swap_max = mul(c, 3, add(c, q, n)?)?;
    let multiplier = mul(c, 5, q)?;
    let coefficient_update = mul(c, 5, t)?;
    let growth_guard = sum(c, &[q, n, t])?;
    let signed_affine_address = mul(c, 16, nn)?;
    let metadata = 1024;
    let source_hash_bytes = add(c, 24, packed_bytes)?;
    let factor_hash_bytes = sum(c, &[68, pivot_bytes, packed_bytes])?;
    let (source_hash, source_hash_blocks) = hash_price(c, source_hash_bytes)?;
    let (factor_hash, factor_hash_blocks) = hash_price(c, factor_hash_bytes)?;
    let poll = sum(c, &[3, mul(c, 4, n)?, q, r_a.div_ceil(256)])?;
    let work = sum(
        c,
        &[
            physical_scan,
            scale,
            normalize_pack,
            pivot_select_record,
            active_swap_max,
            multiplier,
            coefficient_update,
            growth_guard,
            signed_affine_address,
            metadata,
            source_hash,
            factor_hash,
            poll,
        ],
    )?;
    Ok(LuFactorQuoteV1 {
        n,
        source_retained_full_bytes,
        packed_bytes,
        pivot_bytes,
        resident_bytes,
        work,
        payload_bytes,
        response_bytes,
        physical_scan,
        scale,
        normalize_pack,
        pivot_select_record,
        active_swap_max,
        multiplier,
        coefficient_update,
        growth_guard,
        signed_affine_address,
        metadata,
        source_hash,
        factor_hash,
        source_hash_bytes,
        factor_hash_bytes,
        source_hash_blocks,
        factor_hash_blocks,
        poll,
    })
}
pub(crate) fn solve_price(
    c: &Context,
    n: u64,
    p: u64,
    r_a: u64,
    r_b: u64,
    shared: bool,
) -> L<LuSolveQuoteV1> {
    let nn = mul(c, n, n)?;
    let np = mul(c, n, p)?;
    let qp = mul(c, triangular(c, n)?, p)?;
    let source_retained_full_bytes = mul(c, 8, r_a)?;
    let packed_bytes = mul(c, 8, nn)?;
    let pivot_bytes = mul(c, 8, n)?;
    let rhs_full_bytes = mul(c, 8, r_b)?;
    let rhs_additional_resident_bytes = if shared { 0 } else { rhs_full_bytes };
    let output_bytes = mul(c, 8, np)?;
    let resident_bytes = sum(
        c,
        &[
            source_retained_full_bytes,
            packed_bytes,
            pivot_bytes,
            rhs_additional_resident_bytes,
            output_bytes,
        ],
    )?;
    let payload_bytes = add(c, resident_bytes, 1536)?;
    let response_bytes = 0;
    let physical_scan = r_b;
    let normalize = mul(c, 5, np)?;
    let swap_max = mul(c, 3, np)?;
    let forward = mul(c, 5, qp)?;
    let back_terms = mul(c, 4, qp)?;
    let back_cell = mul(c, 5, np)?;
    let output_adopt_finite_scan = np;
    let affine_address = mul(c, 8, np)?;
    let metadata = 1536;
    let poll = sum(c, &[4, p, mul(c, 2, np)?, r_b.div_ceil(256)])?;
    let work = sum(
        c,
        &[
            physical_scan,
            normalize,
            swap_max,
            forward,
            back_terms,
            back_cell,
            output_adopt_finite_scan,
            affine_address,
            metadata,
            poll,
        ],
    )?;
    Ok(LuSolveQuoteV1 {
        n,
        p,
        source_retained_full_bytes,
        packed_bytes,
        pivot_bytes,
        rhs_owner_shared_with_retained_a: shared,
        rhs_full_bytes,
        rhs_additional_resident_bytes,
        output_bytes,
        resident_bytes,
        work,
        payload_bytes,
        response_bytes,
        physical_scan,
        normalize,
        swap_max,
        forward,
        back_terms,
        back_cell,
        output_adopt_finite_scan,
        affine_address,
        metadata,
        poll,
    })
}
#[rustfmt::skip] #[cfg(not(feature = "runtime-qr-experimental"))] impl Affine<'_> {
    fn get(&self, i: usize, j: usize, c: &Context, phase: LuPhaseV1, coords: Coords) -> L<f64> {
        let v = (i as i128)
            .checked_mul(i128::from(self.strides[0]))
            .and_then(|row| i128::from(self.offset).checked_add(row))
            .and_then(|partial| {
                (j as i128)
                    .checked_mul(i128::from(self.strides[1]))
                    .and_then(|col| partial.checked_add(col))
            });
        v.and_then(|x| usize::try_from(x).ok())
            .and_then(|x| self.owner.get(x))
            .copied()
            .ok_or_else(|| c.error("R_A04_LAYOUT", phase, coords, None, None))
    }
}
#[rustfmt::skip] #[cfg(not(feature = "runtime-qr-experimental"))] fn reserve<T>(n: usize, c: &Context, phase: LuPhaseV1) -> L<Vec<T>> {
    let coords = Coords::default();
    let mut v = Vec::new();
    v.try_reserve_exact(n)
        .map_err(|_| c.error("R_A04_ALLOC", phase, coords, Some("allocate"), None))?;
    if v.capacity() != n {
        return Err(c.error("R_A04_CAPACITY", phase, coords, Some("allocate"), None));
    }
    Ok(v)
}
#[rustfmt::skip] #[cfg(not(feature = "runtime-qr-experimental"))] fn scan(
    a: &Affine<'_>,
    c: &mut Context,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
) -> L<()> {
    for (chunk, words) in a.owner.chunks(256).enumerate() {
        let mut p = Coords {
            physical_word: Some((chunk * 256) as u64),
            ..Coords::default()
        };
        c.poll(LuPhaseV1::ScanChunk, p, poll)?;
        for (i, &word) in words.iter().enumerate() {
            let code = match &mut c.counts {
                LuCountsPrefixV1::Factor(x) => {
                    x.full_source_scan_words += 1;
                    "R_A04_A_NONFINITE"
                }
                LuCountsPrefixV1::Solve(x) => {
                    x.full_rhs_scan_words += 1;
                    "R_A04_B_NONFINITE"
                }
            };
            if !word.is_finite() {
                p.physical_word = Some((chunk * 256 + i) as u64);
                return Err(c.error(
                    code,
                    LuPhaseV1::ScanChunk,
                    p,
                    Some("scan"),
                    Some(word.to_bits()),
                ));
            }
        }
    }
    Ok(())
}
#[rustfmt::skip] #[cfg(not(feature = "runtime-qr-experimental"))] fn normalized(
    v: f64,
    scale: f64,
    c: &Context,
    phase: LuPhaseV1,
    coords: Coords,
    nonfinite: &'static str,
    erasure: &'static str,
) -> L<f64> {
    let z = v / scale;
    if !z.is_finite() {
        Err(c.error(
            nonfinite,
            phase,
            coords,
            Some("divide_scale"),
            Some(z.to_bits()),
        ))
    } else if v != 0.0 && z == 0.0 {
        Err(c.error(
            erasure,
            phase,
            coords,
            Some("divide_scale"),
            Some(z.to_bits()),
        ))
    } else {
        Ok(z)
    }
}
fn finite(
    v: f64,
    c: &Context,
    phase: LuPhaseV1,
    coords: Coords,
    op: &'static str,
    code: &'static str,
) -> L<f64> {
    if !v.is_finite() {
        Err(c.error(code, phase, coords, Some(op), Some(v.to_bits())))
    } else {
        Ok(v)
    }
}
fn growth(v: f64, eps: f64, c: &Context, phase: LuPhaseV1, coords: Coords) -> L<()> {
    let prod = v.abs() * eps;
    if !prod.is_finite() || prod >= 1.0 {
        return Err(c.error(
            "R_A04_GROWTH",
            phase,
            coords,
            Some("growth_product"),
            Some(v.to_bits()),
        ));
    }
    Ok(())
}
fn rc(i: usize, j: usize, k: Option<usize>) -> Coords {
    Coords {
        row: Some(i as u64),
        col: Some(j as u64),
        pivot: k.map(|x| x as u64),
        ..Coords::default()
    }
}
fn rhs(i: usize, j: usize, pivot: Option<usize>, term: Option<usize>) -> Coords {
    Coords {
        row: Some(i as u64),
        rhs_col: Some(j as u64),
        pivot: pivot.map(|x| x as u64),
        term: term.map(|x| x as u64),
        ..Coords::default()
    }
}
// Hash actual bytes incrementally. Prefix bookkeeping is an actual count.
fn source_bytes(h: &mut StreamSha, data: &[u8], c: &mut Context) -> L<()> {
    h.update(data).ok_or_else(|| overflow(c))?;
    c.f().source_hash_bytes += data.len() as u64;
    Ok(())
}
fn factor_bytes(h: &mut StreamSha, data: &[u8], c: &mut Context) -> L<()> {
    h.update(data).ok_or_else(|| overflow(c))?;
    c.f().factor_hash_bytes += data.len() as u64;
    Ok(())
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedSeed {
    n: usize,
    scale: f64,
    eps: f64,
    source_digest: [u8; 32],
}
/// Immutable metadata issued by the actual shared numerical core.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedMeta {
    seed: PackedSeed,
    factor_digest: [u8; 32],
}
impl PackedMeta {
    pub(crate) fn n(&self) -> usize {
        self.seed.n
    }
    pub(crate) fn scale(&self) -> f64 {
        self.seed.scale
    }
    pub(crate) fn eps(&self) -> f64 {
        self.seed.eps
    }
    pub(crate) fn source_digest(&self) -> [u8; 32] {
        self.seed.source_digest
    }
    pub(crate) fn factor_digest(&self) -> [u8; 32] {
        self.factor_digest
    }
    pub(crate) fn borrow<'a>(&self, words: &'a [f64], pivots: &'a [u64]) -> Option<PackedRef<'a>> {
        (self.n() > 0
            && self.n().checked_mul(self.n()) == Some(words.len())
            && pivots.len() == self.n()
            && self.scale().is_finite()
            && self.scale() > 0.
            && self.eps() == 16.0 * f64::EPSILON * self.n() as f64)
            .then_some(PackedRef {
                n: self.n(),
                scale: self.scale(),
                words,
                pivots,
            })
    }
}
pub(crate) struct PackedRef<'a> {
    n: usize,
    scale: f64,
    words: &'a [f64],
    pivots: &'a [u64],
}
pub(crate) fn factor_kernel(
    a: &Affine<'_>,
    q: &LuFactorQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
) -> L<Packed> {
    let seed = factor_scan(a, c, poll)?;
    let mut words = reserve::<f64>((q.packed_bytes / 8) as usize, c, LuPhaseV1::PackRow)?;
    c.f().packed_capacity_bytes = words.capacity() as u64 * 8;
    let mut pivots = reserve::<u64>(seed.n, c, LuPhaseV1::PackRow)?;
    c.f().pivot_capacity_bytes = pivots.capacity() as u64 * 8;
    let meta = factor_into(a, q, c, poll, seed, &mut words, &mut pivots)?;
    if meta.n() != seed.n
        || words.capacity() as u64 * 8 != q.packed_bytes
        || pivots.capacity() as u64 * 8 != q.pivot_bytes
    {
        return Err(c.error(
            "R_A04_FACTOR_IDENTITY",
            LuPhaseV1::DigestRow,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(Packed {
        n: meta.n(),
        scale: meta.scale(),
        eps: meta.eps(),
        source_digest: meta.source_digest(),
        factor_digest: meta.factor_digest(),
        words,
        pivots,
    })
}
pub(crate) fn factor_scan(
    a: &Affine<'_>,
    c: &mut Context,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
) -> L<PackedSeed> {
    use LuPhaseV1::*;
    scan(a, c, poll)?;
    let n = a.rows;
    let mut source = StreamSha::new();
    source_bytes(&mut source, b"NV-A04-A-F64-v1\0", c)?;
    source_bytes(&mut source, &(n as u64).to_le_bytes(), c)?;
    let mut scale = 0.0_f64;
    for j in 0..n {
        c.poll(
            SourceColumn,
            Coords {
                col: Some(j as u64),
                ..Coords::default()
            },
            poll,
        )?;
        for i in 0..n {
            c.f().affine_reads += 1;
            let w = a.get(i, j, c, SourceColumn, rc(i, j, None))?;
            c.f().source_visible_scale_words += 1;
            scale = scale.max(w.abs());
            source_bytes(&mut source, &w.to_bits().to_le_bytes(), c)?;
        }
    }
    if scale == 0.0 {
        return Err(c.error(
            "R_A04_ZERO_SCALE",
            SourceColumn,
            Coords::default(),
            Some("scale"),
            None,
        ));
    }
    let source_digest = source.finish();
    let eps = 16.0 * f64::EPSILON * n as f64;
    Ok(PackedSeed {
        n,
        scale,
        eps,
        source_digest,
    })
}
pub(crate) fn factor_into(
    a: &Affine<'_>,
    q: &LuFactorQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
    seed: PackedSeed,
    words: &mut Vec<f64>,
    pivots: &mut Vec<u64>,
) -> L<PackedMeta> {
    use LuPhaseV1::*;
    let PackedSeed {
        n,
        scale,
        eps,
        source_digest,
    } = seed;
    if !words.is_empty()
        || !pivots.is_empty()
        || words.capacity() < (q.packed_bytes / 8) as usize
        || pivots.capacity() < n
    {
        return Err(c.error(
            "R_A04_CAPACITY",
            PackRow,
            Coords::default(),
            Some("allocate"),
            None,
        ));
    }
    for i in 0..n {
        c.poll(
            PackRow,
            Coords {
                row: Some(i as u64),
                ..Coords::default()
            },
            poll,
        )?;
        for j in 0..n {
            c.f().normalization_attempts += 1;
            c.f().affine_reads += 1;
            let pos = rc(i, j, None);
            let w = a.get(i, j, c, PackRow, pos)?;
            let z = normalized(
                w,
                scale,
                c,
                PackRow,
                pos,
                "R_A04_A_NORMALIZATION_NONFINITE",
                "R_A04_A_NORMALIZATION_ERASURE",
            )?;
            words.push(z);
            c.f().normalized_coefficients += 1;
        }
    }
    for k in 0..n {
        c.poll(
            Pivot,
            Coords {
                pivot: Some(k as u64),
                ..Coords::default()
            },
            poll,
        )?;
        let mut p = k;
        for i in k + 1..n {
            c.f().pivot_search_comparisons += 1;
            if words[i * n + k].abs() > words[p * n + k].abs() {
                p = i;
            }
        }
        let chosen = words[p * n + k];
        if chosen.abs() <= eps {
            return Err(c.error(
                "R_A04_NEAR_PIVOT",
                Pivot,
                rc(p, k, Some(k)),
                Some("pivot_abs_le_eps"),
                Some(chosen.to_bits()),
            ));
        }
        // Historical multiplier slots j<k deliberately do not move.
        if p != k {
            for j in k..n {
                words.swap(k * n + j, p * n + j);
                c.f().pivot_suffix_swaps += 1;
            }
        }
        for j in k..n {
            c.f().pivot_active_growth_checks += 1;
            growth(words[k * n + j], eps, c, Pivot, rc(k, j, Some(k)))?;
        }
        pivots.push(p as u64);
        c.f().pivots_completed += 1;
        for i in k + 1..n {
            c.poll(Eliminate, rc(i, k, Some(k)), poll)?;
            c.f().multiplier_divisions += 1;
            let mult = finite(
                words[i * n + k] / words[k * n + k],
                c,
                Eliminate,
                rc(i, k, Some(k)),
                "multiplier_divide",
                "R_A04_FACTOR_NONFINITE",
            )?;
            words[i * n + k] = mult;
            for j in k + 1..n {
                let pos = rc(i, j, Some(k));
                c.f().coefficient_products += 1;
                let product = finite(
                    mult * words[k * n + j],
                    c,
                    Eliminate,
                    pos,
                    "coefficient_product",
                    "R_A04_FACTOR_NONFINITE",
                )?;
                c.f().coefficient_subtractions += 1;
                let v = finite(
                    words[i * n + j] - product,
                    c,
                    Eliminate,
                    pos,
                    "coefficient_subtract",
                    "R_A04_FACTOR_NONFINITE",
                )?;
                c.f().coefficient_growth_checks += 1;
                growth(v, eps, c, Eliminate, pos)?;
                words[i * n + j] = v;
            }
        }
    }
    let mut hash = StreamSha::new();
    factor_bytes(&mut hash, b"NV-A04-LU-PP-Ord-v1\0", c)?;
    factor_bytes(&mut hash, &(n as u64).to_le_bytes(), c)?;
    factor_bytes(&mut hash, &scale.to_bits().to_le_bytes(), c)?;
    factor_bytes(&mut hash, &source_digest, c)?;
    for &p in pivots.iter() {
        factor_bytes(&mut hash, &p.to_le_bytes(), c)?;
    }
    for i in 0..n {
        c.poll(
            DigestRow,
            Coords {
                row: Some(i as u64),
                ..Coords::default()
            },
            poll,
        )?;
        for &v in &words[i * n..(i + 1) * n] {
            factor_bytes(&mut hash, &v.to_bits().to_le_bytes(), c)?;
        }
    }
    let factor_digest = hash.finish();
    let count = *c.f();
    if words.len() != n * n
        || pivots.len() != n
        || count.source_hash_bytes != q.source_hash_bytes
        || count.factor_hash_bytes != q.factor_hash_bytes
        || count.packed_capacity_bytes != words.capacity() as u64 * 8
        || count.pivot_capacity_bytes != pivots.capacity() as u64 * 8
    {
        return Err(c.error(
            "R_A04_FACTOR_IDENTITY",
            DigestRow,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(PackedMeta {
        seed,
        factor_digest,
    })
}

impl Packed {
    pub(crate) fn identity_ok(&self) -> bool {
        self.n > 0
            && self.n.checked_mul(self.n) == Some(self.words.len())
            && self.words.capacity() == self.words.len()
            && self.pivots.len() == self.n
            && self.pivots.capacity() == self.n
            && self.scale.is_finite()
            && self.scale > 0.0
            && self.eps == 16.0 * f64::EPSILON * self.n as f64
    }
}
pub(crate) fn solve_kernel(
    f: &Packed,
    b: &Affine<'_>,
    q: &LuSolveQuoteV1,
    c: &mut Context,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
) -> L<Vec<f64>> {
    solve_scan(b, c, poll)?;
    let mut x = reserve::<f64>((q.output_bytes / 8) as usize, c, LuPhaseV1::NormalizeColumn)?;
    c.s().output_capacity_bytes = x.capacity() as u64 * 8;
    let view = PackedRef {
        n: f.n,
        scale: f.scale,
        words: &f.words,
        pivots: &f.pivots,
    };
    solve_into(&view, b, q, c, poll, &mut x)?;
    if x.capacity() as u64 * 8 != q.output_bytes {
        return Err(c.error(
            "R_A04_CAPACITY",
            LuPhaseV1::BeforeAdopt,
            Coords::default(),
            None,
            None,
        ));
    }
    Ok(x)
}
pub(crate) fn solve_scan(
    b: &Affine<'_>,
    c: &mut Context,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
) -> L<()> {
    scan(b, c, poll)
}
#[rustfmt::skip] pub(crate) fn solve_into(f:&PackedRef<'_>,b:&Affine<'_>,q:&LuSolveQuoteV1,c:&mut Context,poll:&mut impl FnMut(LuPhaseV1,Coords)->bool,x:&mut Vec<f64>)->L<()>{
    use LuPhaseV1::*;
    let n=f.n;let p=b.cols;
    if !x.is_empty()||x.capacity()<(q.output_bytes/8) as usize{return Err(c.error("R_A04_CAPACITY",NormalizeColumn,Coords::default(),Some("allocate"),None));}
    // All RHS columns normalized before any elimination replay.
    for j in 0..p {
        c.poll(
            NormalizeColumn,
            Coords {
                rhs_col: Some(j as u64),
                ..Coords::default()
            },
            poll,
        )?;
        for i in 0..n {
            let pos = rhs(i, j, None, None);
            c.s().rhs_normalization_attempts += 1;
            c.s().affine_reads += 1;
            let w = b.get(i, j, c, NormalizeColumn, pos)?;
            let z = normalized(
                w,
                f.scale,
                c,
                NormalizeColumn,
                pos,
                "R_A04_B_NORMALIZATION_NONFINITE",
                "R_A04_B_NORMALIZATION_ERASURE",
            )?;
            x.push(z);
            c.s().normalized_rhs_words += 1;
        }
    }
    for j in 0..p {
        let col = &mut x[j * n..(j + 1) * n];
        self::apply_lu_forward!(n,j,c,poll,i,k,pi,









                     f.pivots[k],











                col.swap(k, pi),






                    f.words[i * n + k] , col[k],







                col[i],
                    col[i],








        );
    }
    // All forward passes complete before any back substitution.
    for j in 0..p {
        let col = &mut x[j * n..(j + 1) * n];
        self::apply_lu_back!(n,j,c,poll,i,k,







                    f.words[i * n + k] , col[k],


















                col[i],







            col[i],
                      f.words[i * n + i],







        );
    }
    if x.len() != n * p || x.capacity() as u64 * 8 != c.s().output_capacity_bytes {
        return Err(c.error("R_A04_CAPACITY", BeforeAdopt, Coords::default(), None, None));
    }
    Ok(())
}

#[cfg(feature = "runtime-qr-experimental")]
pub(crate) use super::factor_native::NativeAffine as Affine;
#[cfg(feature = "runtime-qr-experimental")]
impl Affine<'_> {
    fn get(&self, i: usize, j: usize, c: &Context, phase: LuPhaseV1, coords: Coords) -> L<f64> {
        self.read(i, j)
            .ok_or_else(|| c.error("R_A04_LAYOUT", phase, coords, None, None))
    }
}
#[cfg(feature = "runtime-qr-experimental")]
fn reserve<T>(n: usize, c: &Context, phase: LuPhaseV1) -> L<Vec<T>> {
    use super::factor_native::{ReserveError, exact_reserve};
    exact_reserve(n).map_err(|e| {
        c.error(
            match e {
                ReserveError::Alloc => "R_A04_ALLOC",
                ReserveError::Capacity => "R_A04_CAPACITY",
            },
            phase,
            Coords::default(),
            Some("allocate"),
            None,
        )
    })
}
#[cfg(feature = "runtime-qr-experimental")]
fn scan(
    a: &Affine<'_>,
    c: &mut Context,
    poll: &mut impl FnMut(LuPhaseV1, Coords) -> bool,
) -> L<()> {
    use super::factor_native::{ScanEvent, scan_owner};
    scan_owner(a, c, |c, event| match event {
        ScanEvent::Chunk(start) => c.poll(
            LuPhaseV1::ScanChunk,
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
            let code = match &mut c.counts {
                LuCountsPrefixV1::Factor(x) => {
                    x.full_source_scan_words += 1;
                    "R_A04_A_NONFINITE"
                }
                LuCountsPrefixV1::Solve(x) => {
                    x.full_rhs_scan_words += 1;
                    "R_A04_B_NONFINITE"
                }
            };
            if finite {
                Ok(())
            } else {
                Err(c.error(
                    code,
                    LuPhaseV1::ScanChunk,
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
#[cfg(feature = "runtime-qr-experimental")]
fn normalized(
    v: f64,
    scale: f64,
    c: &Context,
    phase: LuPhaseV1,
    coords: Coords,
    nonfinite: &'static str,
    erasure: &'static str,
) -> L<f64> {
    use super::factor_native::{NormError, normalize};
    normalize(v, scale).map_err(|e| {
        let (code, bits) = match e {
            NormError::NonFinite(w) => (nonfinite, w),
            NormError::Erasure(w) => (erasure, w),
        };
        c.error(code, phase, coords, Some("divide_scale"), Some(bits))
    })
}

// Shared LU arithmetic/guards; the call sites supply only storage accesses.
macro_rules! apply_lu_forward {
    ($n:ident, $j:ident, $c:ident, $poll:ident, $i:ident, $k:ident, $pi:ident, $pivot_operand:expr, $swap_operand:expr, $factor_term:expr, $rhs_term:expr, $target_operand:expr, $value_operand:expr,) => {{
        for $k in 0..$n {
            $c.poll(
                ForwardPivot,
                Coords {
                    rhs_col: Some($j as u64),
                    pivot: Some($k as u64),
                    ..Coords::default()
                },
                $poll,
            )?;
            let $pi = $pivot_operand;
            if $pi < $k as u64 || $pi >= $n as u64 {
                return Err($c.error(
                    "R_A04_FACTOR_IDENTITY",
                    ForwardPivot,
                    rhs($k, $j, Some($k), None),
                    None,
                    None,
                ));
            }
            let $pi = $pi as usize;
            if $pi != $k {
                $swap_operand;
                $c.s().forward_row_swaps += 1;
            }
            for $i in $k + 1..$n {
                let pos = rhs($i, $j, Some($k), None);
                $c.s().forward_products += 1;
                let z = finite(
                    $factor_term * $rhs_term,
                    $c,
                    ForwardPivot,
                    pos,
                    "rhs_product",
                    "R_A04_FORWARD_NONFINITE",
                )?;
                $c.s().forward_subtractions += 1;
                $target_operand = finite(
                    $value_operand - z,
                    $c,
                    ForwardPivot,
                    pos,
                    "rhs_subtract",
                    "R_A04_FORWARD_NONFINITE",
                )?;
            }
            $c.s().forward_pivots_completed += 1;
        }
    }};
}
use apply_lu_forward;

macro_rules! apply_lu_back {
    ($n:ident, $j:ident, $c:ident, $poll:ident, $i:ident, $k:ident, $factor_term:expr, $rhs_term:expr, $value_operand:expr, $target_operand:expr, $diagonal_operand:expr,) => {{
        for $i in (0..$n).rev() {
            let pos = rhs($i, $j, None, None);
            $c.poll(BackRow, pos, $poll)?;
            let mut z = -0.0_f64;
            for $k in $i + 1..$n {
                let term = rhs($i, $j, None, Some($k));
                $c.s().back_products += 1;
                let product = finite(
                    $factor_term * $rhs_term,
                    $c,
                    BackRow,
                    term,
                    "back_product",
                    "R_A04_BACK_NONFINITE",
                )?;
                $c.s().back_adds += 1;
                z = finite(
                    z + product,
                    $c,
                    BackRow,
                    term,
                    "back_sum",
                    "R_A04_BACK_NONFINITE",
                )?;
            }
            $c.s().back_numerator_subtractions += 1;
            let num = finite(
                $value_operand - z,
                $c,
                BackRow,
                pos,
                "back_numerator",
                "R_A04_BACK_NONFINITE",
            )?;
            $c.s().back_divisions += 1;
            $target_operand = finite(
                num / $diagonal_operand,
                $c,
                BackRow,
                pos,
                "back_divide",
                "R_A04_BACK_NONFINITE",
            )?;
            $c.s().back_rows_completed += 1;
        }
    }};
}
use apply_lu_back;

#[cfg(feature = "runtime-condition-experimental")]
#[allow(dead_code)]
mod normalized_lu_column {
    use super::*;
    use LuTransposePhaseV1 as T;
    use NormalizedLuBoundaryPhaseV1 as B;
    use NormalizedLuColumnEventV1 as E;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NormalizedLuDirectionV1 {
        Inverse,
        TransposeInverse,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NormalizedLuBoundaryPhaseV1 {
        Entry,
        Admission,
        Admitted,
        InputChunk,
        BeforeBody,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum LuTransposePhaseV1 {
        UpperTransposeRow,
        ReverseHistoryPivot,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NormalizedLuColumnEventV1 {
        Entry,
        Admitted,
        InputChunk {
            start: u64,
        },
        BeforeBody,
        InverseBody {
            phase: LuPhaseV1,
            coords: Coords,
        },
        TransposeBody {
            phase: LuTransposePhaseV1,
            coords: Coords,
        },
    }
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct NormalizedLuColumnProgressV1 {
        pub checked_words: u64,
        pub boundary_polls: u64,
    }
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct LuTransposeCountsV1 {
        pub upper_products: u64,
        pub upper_adds: u64,
        pub upper_numerator_subtractions: u64,
        pub upper_divisions: u64,
        pub upper_rows_completed: u64,
        pub reverse_pivot_reads: u64,
        pub history_products: u64,
        pub history_subtractions: u64,
        pub reverse_row_swaps: u64,
        pub reverse_pivots_completed: u64,
        pub polls: u64,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct LuTransposeErrorV1 {
        pub code: &'static str,
        pub phase: LuTransposePhaseV1,
        pub row: Option<u64>,
        pub pivot: Option<u64>,
        pub rhs_col: Option<u64>,
        pub term: Option<u64>,
        pub operation: Option<&'static str>,
        pub raw_word: Option<u64>,
        pub counts_prefix: LuTransposeCountsV1,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct NormalizedLuBoundaryErrorV1 {
        pub direction: NormalizedLuDirectionV1,
        pub code: &'static str,
        pub phase: NormalizedLuBoundaryPhaseV1,
        pub word: Option<u64>,
        pub raw_word: Option<u64>,
        pub need: Option<u64>,
        pub cap: Option<u64>,
        pub progress: NormalizedLuColumnProgressV1,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[allow(clippy::large_enum_variant)]
    pub(crate) enum NormalizedLuColumnErrorV1 {
        Boundary(NormalizedLuBoundaryErrorV1),
        InverseBody {
            error: LuErrorV1,
            progress: NormalizedLuColumnProgressV1,
        },
        TransposeBody {
            error: LuTransposeErrorV1,
            progress: NormalizedLuColumnProgressV1,
        },
    }
    impl From<NormalizedLuBoundaryErrorV1> for NormalizedLuColumnErrorV1 {
        fn from(value: NormalizedLuBoundaryErrorV1) -> Self {
            Self::Boundary(value)
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum NormalizedLuBodyCountsV1 {
        Inverse(LuSolveCountsV1),
        TransposeInverse(LuTransposeCountsV1),
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct NormalizedLuColumnQuoteV1 {
        pub direction: NormalizedLuDirectionV1,
        pub n: u64,
        pub pivot_metadata: u64,
        pub swap_max: u64,
        pub history_math: u64,
        pub history_access: u64,
        pub upper_dot_math: u64,
        pub upper_dot_access: u64,
        pub upper_cell_math: u64,
        pub upper_cell_access: u64,
        pub index_setup: u64,
        pub body_poll: u64,
        pub finite_check: u64,
        pub boundary_poll: u64,
        pub metadata: u64,
        pub work: u64,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct NormalizedLuColumnReceiptV1 {
        pub direction: NormalizedLuDirectionV1,
        pub reserved_work: u64,
        pub progress: NormalizedLuColumnProgressV1,
        pub body_counts: NormalizedLuBodyCountsV1,
    }

    // Logical active metadata roles only; no native stack/RSS measurement.
    const _: () = assert!(
        std::mem::size_of::<NormalizedLuColumnQuoteV1>()
            + std::mem::size_of::<Context>()
            + std::mem::size_of::<LuTransposeCountsV1>()
            + std::mem::size_of::<NormalizedLuColumnEventV1>()
            + std::mem::size_of::<NormalizedLuColumnErrorV1>()
            + std::mem::size_of::<NormalizedLuBoundaryErrorV1>()
            + std::mem::size_of::<NormalizedLuColumnProgressV1>()
            + std::mem::size_of::<NormalizedLuColumnReceiptV1>()
            + std::mem::size_of::<Coords>()
            + 256
            <= 2048
    );

    type BoundaryResult<T> = Result<T, NormalizedLuBoundaryErrorV1>;
    fn boundary(
        direction: NormalizedLuDirectionV1,
        code: &'static str,
        phase: B,
        progress: NormalizedLuColumnProgressV1,
    ) -> NormalizedLuBoundaryErrorV1 {
        NormalizedLuBoundaryErrorV1 {
            direction,
            code,
            phase,
            word: None,
            raw_word: None,
            need: None,
            cap: None,
            progress,
        }
    }
    fn order(
        f: &Packed,
        direction: NormalizedLuDirectionV1,
        progress: NormalizedLuColumnProgressV1,
    ) -> BoundaryResult<u64> {
        let error = |code| boundary(direction, code, B::Admission, progress);
        if !f.identity_ok() {
            return Err(error("R_A04_LU_NORMALIZED_IDENTITY"));
        }
        let n = u64::try_from(f.n).map_err(|_| error("R_A04_LU_NORMALIZED_RESOURCE_OVERFLOW"))?;
        let square = n
            .checked_mul(n)
            .ok_or_else(|| error("R_A04_LU_NORMALIZED_RESOURCE_OVERFLOW"))?;
        if square > 100_000 {
            return Err(error("R_A04_LU_NORMALIZED_SHAPE"));
        }
        Ok(n)
    }
    fn quote_for_n(
        n: u64,
        direction: NormalizedLuDirectionV1,
        progress: NormalizedLuColumnProgressV1,
    ) -> BoundaryResult<NormalizedLuColumnQuoteV1> {
        let overflow = || {
            boundary(
                direction,
                "R_A04_LU_NORMALIZED_RESOURCE_OVERFLOW",
                B::Admission,
                progress,
            )
        };
        let mul = |a: u64, b: u64| a.checked_mul(b).ok_or_else(overflow);
        let add = |a: u64, b: u64| a.checked_add(b).ok_or_else(overflow);
        let q = mul(n, n.checked_sub(1).ok_or_else(overflow)?)? / 2;
        let chunks = add(n, 255)? / 256;
        let mut quote = NormalizedLuColumnQuoteV1 {
            direction,
            n,
            pivot_metadata: mul(8, n)?,
            swap_max: mul(3, n)?,
            history_math: mul(4, q)?,
            history_access: mul(12, q)?,
            upper_dot_math: mul(4, q)?,
            upper_dot_access: mul(12, q)?,
            upper_cell_math: mul(4, n)?,
            upper_cell_access: mul(12, n)?,
            index_setup: mul(8, n)?,
            body_poll: mul(2, n)?,
            finite_check: n,
            boundary_poll: add(chunks, 3)?,
            metadata: add(1024, mul(64, n)?)?,
            work: 0,
        };
        for group in [
            quote.pivot_metadata,
            quote.swap_max,
            quote.history_math,
            quote.history_access,
            quote.upper_dot_math,
            quote.upper_dot_access,
            quote.upper_cell_math,
            quote.upper_cell_access,
            quote.index_setup,
            quote.body_poll,
            quote.finite_check,
            quote.boundary_poll,
            quote.metadata,
        ] {
            quote.work = add(quote.work, group)?;
        }
        if quote.work > MAX_WORK {
            return Err(NormalizedLuBoundaryErrorV1 {
                need: Some(quote.work),
                cap: Some(MAX_WORK),
                ..boundary(
                    direction,
                    "R_A04_LU_NORMALIZED_WORK_LIMIT",
                    B::Admission,
                    progress,
                )
            });
        }
        Ok(quote)
    }
    pub(crate) fn normalized_lu_column_price(
        f: &Packed,
        direction: NormalizedLuDirectionV1,
    ) -> BoundaryResult<NormalizedLuColumnQuoteV1> {
        let progress = NormalizedLuColumnProgressV1::default();
        quote_for_n(order(f, direction, progress)?, direction, progress)
    }
    fn poll_boundary(
        direction: NormalizedLuDirectionV1,
        event: E,
        phase: B,
        word: Option<u64>,
        progress: &mut NormalizedLuColumnProgressV1,
        poll: &mut impl FnMut(E) -> bool,
    ) -> BoundaryResult<()> {
        progress.boundary_polls += 1;
        if poll(event) {
            return Err(NormalizedLuBoundaryErrorV1 {
                word,
                ..boundary(direction, "R_CANCELLED", phase, *progress)
            });
        }
        Ok(())
    }
    fn trans_error(
        code: &'static str,
        phase: T,
        coords: Coords,
        operation: Option<&'static str>,
        raw_word: Option<u64>,
        counts_prefix: LuTransposeCountsV1,
    ) -> LuTransposeErrorV1 {
        LuTransposeErrorV1 {
            code,
            phase,
            row: coords.row,
            pivot: coords.pivot,
            rhs_col: coords.rhs_col,
            term: coords.term,
            operation,
            raw_word,
            counts_prefix,
        }
    }
    fn trans_finite(
        value: f64,
        phase: T,
        coords: Coords,
        operation: &'static str,
        counts: LuTransposeCountsV1,
    ) -> Result<f64, LuTransposeErrorV1> {
        if value.is_finite() {
            Ok(value)
        } else {
            let code = match phase {
                T::UpperTransposeRow => "R_A04_LU_TRANSPOSE_UPPER_NONFINITE",
                T::ReverseHistoryPivot => "R_A04_LU_TRANSPOSE_HISTORY_NONFINITE",
            };
            Err(trans_error(
                code,
                phase,
                coords,
                Some(operation),
                Some(value.to_bits()),
                counts,
            ))
        }
    }
    #[allow(clippy::needless_range_loop)] // historical scratch order is an explicit contract
    fn transpose(
        f: &Packed,
        col: &mut [f64],
        poll: &mut impl FnMut(E) -> bool,
    ) -> Result<LuTransposeCountsV1, LuTransposeErrorV1> {
        let mut c = LuTransposeCountsV1::default();
        let n = f.n;
        // Solve U^T in ascending row order; do not traverse the row-major U as U.
        for i in 0..n {
            let phase = T::UpperTransposeRow;
            let row = Coords {
                row: Some(i as u64),
                rhs_col: Some(0),
                ..Coords::default()
            };
            c.polls += 1;
            if poll(E::TransposeBody { phase, coords: row }) {
                return Err(trans_error("R_CANCELLED", phase, row, None, None, c));
            }
            let mut z = -0.0f64;
            for k in 0..i {
                let coords = Coords {
                    term: Some(k as u64),
                    ..row
                };
                c.upper_products += 1;
                let p = trans_finite(
                    f.words[k * n + i] * col[k],
                    phase,
                    coords,
                    "transpose_upper_product",
                    c,
                )?;
                c.upper_adds += 1;
                z = trans_finite(z + p, phase, coords, "transpose_upper_sum", c)?;
            }
            c.upper_numerator_subtractions += 1;
            let numerator = trans_finite(col[i] - z, phase, row, "transpose_upper_numerator", c)?;
            c.upper_divisions += 1;
            let value = trans_finite(
                numerator / f.words[i * n + i],
                phase,
                row,
                "transpose_upper_divide",
                c,
            )?;
            col[i] = value;
            c.upper_rows_completed += 1;
        }
        // Reverse historical E_k^T then S_k, not a conventional L^T gather
        // on factors whose earlier multiplier columns were never swapped.
        for k in (0..n).rev() {
            let phase = T::ReverseHistoryPivot;
            let pivot = Coords {
                pivot: Some(k as u64),
                rhs_col: Some(0),
                ..Coords::default()
            };
            c.polls += 1;
            if poll(E::TransposeBody {
                phase,
                coords: pivot,
            }) {
                return Err(trans_error("R_CANCELLED", phase, pivot, None, None, c));
            }
            let row = Coords {
                row: Some(k as u64),
                ..pivot
            };
            c.reverse_pivot_reads += 1;
            let raw = f.pivots[k];
            if raw < k as u64 || raw >= n as u64 {
                return Err(trans_error(
                    "R_A04_FACTOR_IDENTITY",
                    phase,
                    row,
                    None,
                    None,
                    c,
                ));
            }
            let p = raw as usize;
            for i in k + 1..n {
                let coords = Coords {
                    term: Some(i as u64),
                    ..row
                };
                c.history_products += 1;
                let term = trans_finite(
                    f.words[i * n + k] * col[i],
                    phase,
                    coords,
                    "transpose_history_product",
                    c,
                )?;
                c.history_subtractions += 1;
                let value = trans_finite(
                    col[k] - term,
                    phase,
                    coords,
                    "transpose_history_subtract",
                    c,
                )?;
                col[k] = value;
            }
            if p != k {
                col.swap(k, p);
                c.reverse_row_swaps += 1;
            }
            c.reverse_pivots_completed += 1;
        }
        Ok(c)
    }

    pub(crate) fn apply_normalized_lu_column(
        f: &Packed,
        direction: NormalizedLuDirectionV1,
        col: &mut [f64],
        work_cap: u64,
        poll: &mut impl FnMut(E) -> bool,
    ) -> Result<NormalizedLuColumnReceiptV1, NormalizedLuColumnErrorV1> {
        let mut progress = NormalizedLuColumnProgressV1::default();
        poll_boundary(direction, E::Entry, B::Entry, None, &mut progress, poll)?;
        let n = order(f, direction, progress)?;
        if col.len() != f.n {
            return Err(boundary(
                direction,
                "R_A04_LU_NORMALIZED_SHAPE",
                B::Admission,
                progress,
            )
            .into());
        }
        if work_cap > MAX_WORK {
            return Err(NormalizedLuBoundaryErrorV1 {
                need: Some(work_cap),
                cap: Some(MAX_WORK),
                ..boundary(
                    direction,
                    "R_A04_LU_NORMALIZED_WORK_CAPABILITY",
                    B::Admission,
                    progress,
                )
            }
            .into());
        }
        let quote = quote_for_n(n, direction, progress)?;
        if quote.work > work_cap {
            return Err(NormalizedLuBoundaryErrorV1 {
                need: Some(quote.work),
                cap: Some(work_cap),
                ..boundary(
                    direction,
                    "R_A04_LU_NORMALIZED_WORK_LIMIT",
                    B::Admission,
                    progress,
                )
            }
            .into());
        }
        poll_boundary(
            direction,
            E::Admitted,
            B::Admitted,
            None,
            &mut progress,
            poll,
        )?;
        // No mutated scratch word before the entire finite scan and boundary.
        for (chunk, words) in col.chunks(256).enumerate() {
            let start = (chunk * 256) as u64;
            poll_boundary(
                direction,
                E::InputChunk { start },
                B::InputChunk,
                Some(start),
                &mut progress,
                poll,
            )?;
            for &word in words {
                let index = progress.checked_words;
                progress.checked_words += 1;
                if !word.is_finite() {
                    return Err(NormalizedLuBoundaryErrorV1 {
                        word: Some(index),
                        raw_word: Some(word.to_bits()),
                        ..boundary(
                            direction,
                            "R_A04_LU_NORMALIZED_INPUT_NONFINITE",
                            B::InputChunk,
                            progress,
                        )
                    }
                    .into());
                }
            }
        }
        poll_boundary(
            direction,
            E::BeforeBody,
            B::BeforeBody,
            None,
            &mut progress,
            poll,
        )?;
        let body_counts = match direction {
            NormalizedLuDirectionV1::Inverse => {
                let mut context = Context::new(LuStageV1::Solve);
                let native = (|| -> L<()> {
                    use LuPhaseV1::*;
                    let n = f.n;
                    let j = 0usize;
                    let c = &mut context;
                    let poll = &mut |phase, coords| poll(E::InverseBody { phase, coords });
                    super::apply_lu_forward!(
                        n,
                        j,
                        c,
                        poll,
                        i,
                        k,
                        pi,
                        f.pivots[k],
                        col.swap(k, pi),
                        f.words[i * n + k],
                        col[k],
                        col[i],
                        col[i],
                    );
                    super::apply_lu_back!(
                        n,
                        j,
                        c,
                        poll,
                        i,
                        k,
                        f.words[i * n + k],
                        col[k],
                        col[i],
                        col[i],
                        f.words[i * n + i],
                    );
                    Ok(())
                })();
                native
                    .map_err(|error| NormalizedLuColumnErrorV1::InverseBody { error, progress })?;
                NormalizedLuBodyCountsV1::Inverse(*context.s())
            }
            NormalizedLuDirectionV1::TransposeInverse => {
                NormalizedLuBodyCountsV1::TransposeInverse(transpose(f, col, poll).map_err(
                    |error| NormalizedLuColumnErrorV1::TransposeBody { error, progress },
                )?)
            }
        };
        Ok(NormalizedLuColumnReceiptV1 {
            direction,
            reserved_work: quote.work,
            progress,
            body_counts,
        })
    }
}

#[cfg(feature = "runtime-condition-experimental")]
#[allow(unused_imports)]
pub(crate) use normalized_lu_column::*;

#[cfg(all(test, feature = "runtime-condition-experimental"))]
mod resource_regression_tests;
