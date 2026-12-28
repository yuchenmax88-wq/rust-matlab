//! One borrowed, metered LLT arithmetic kernel for bounded and scoped-native backends.
use super::super::sparse_symbolic_v1::shared_kernel::IndexWord;
use super::{Co, G, NormError, Ph, col, normalize, original_col, original_slot, target, word};
#[derive(Clone, Copy)]
pub(crate) enum OriginalIndices<'a> {
    U32(&'a [u32]),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    U64(&'a [u64]),
}
impl OriginalIndices<'_> {
    fn at(self, i: usize) -> u64 {
        match self {
            Self::U32(a) => u64::from(a[i]),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::U64(a) => a[i],
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) enum RawWords<'a> {
    Bytes(&'a [u8]),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    F64(&'a [f64]),
}
impl RawWords<'_> {
    pub(crate) fn bits(self, i: usize) -> u64 {
        match self {
            Self::Bytes(a) => u64::from_le_bytes(a.as_chunks::<8>().0[i]),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::F64(a) => a[i].to_bits(),
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) enum PairRead<'a, W> {
    Pairs(&'a [[W; 2]]),
    #[cfg(feature = "runtime-scalable-value-experimental")]
    Flat(&'a [W]),
}
impl<W: Copy> PairRead<'_, W> {
    fn len(self) -> usize {
        match self {
            Self::Pairs(a) => a.len(),
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::Flat(a) => a.len() / 2,
        }
    }
    fn at(self, i: usize) -> [W; 2] {
        match self {
            Self::Pairs(a) => a[i],
            #[cfg(feature = "runtime-scalable-value-experimental")]
            Self::Flat(a) => [a[2 * i], a[2 * i + 1]],
        }
    }
}
pub(crate) struct NumericPlan<'a, W> {
    pub source_ptr: OriginalIndices<'a>,
    pub source_rows: OriginalIndices<'a>,
    pub p: &'a [W],
    pub q: &'a [W],
    pub lptr: &'a [W],
    pub lrows: &'a [W],
    pub incident_ptr: &'a [W],
    pub incident_pairs: PairRead<'a, W>,
}
pub(crate) struct NumericBinding<'a, W> {
    pub plan: NumericPlan<'a, W>,
    pub ptr: &'a [u64],
    pub rows: &'a [u64],
    pub raw: RawWords<'a>,
    pub n: usize,
    pub f: usize,
}
impl<W> NumericBinding<'_, W> {
    fn range(&self, j: usize) -> std::ops::Range<usize> {
        usize::try_from(self.ptr[j]).expect("validated source index")
            ..usize::try_from(self.ptr[j + 1]).expect("validated source index")
    }
}
fn index_usize<W: IndexWord>(w: W) -> usize {
    usize::try_from(w.to_u64()).expect("admitted symbolic index")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum NumericCounterV1 {
    RebindPtrCompleted,
    RebindRowCompleted,
    RawWordsChecked,
    OriginalDiagonalsChecked,
    MirrorSteps,
    MirrorComparisonsCompleted,
    ScaleWordsCompleted,
    SlotsPrepared,
    SourceMapsCompleted,
    NormalizationAttempts,
    NormalizationCompleted,
    IncidentReadsCompleted,
    ProductAttempts,
    ProductsCompleted,
    DotAddAttempts,
    DotAddsCompleted,
    UpdatesCompleted,
    SubtractAttempts,
    SubtractsCompleted,
    DiagonalChecks,
    RatioAttempts,
    RatiosCompleted,
    SqrtAttempts,
    SqrtsCompleted,
    PivotsCompleted,
    DivideAttempts,
    DividesCompleted,
    SlotsWritten,
    ColumnsCompleted,
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub const NUMERIC_COUNTER_COUNT: usize = 29;
pub(crate) trait NumericMeter {
    type Error;
    fn begin(&mut self, ph: Ph) -> Result<(), Self::Error>;
    fn charge(&mut self, g: G, coords: Co) -> Result<(), Self::Error>;
    fn coords(&self) -> Co;
    fn coords_mut(&mut self) -> &mut Co;
    fn bump(&mut self, c: NumericCounterV1);
    fn set_scale(&mut self, s: u64, t: u64);
    fn identity(&self) -> Self::Error;
    fn guard(&self, code: &'static str, op: &'static str, raw: u64) -> Self::Error;
    fn arithmetic(&self, op: &'static str, raw: u64) -> Self::Error;
    fn mismatch(&self, expected: u64, actual: u64) -> Self::Error;
    fn with_mirror(e: Self::Error, raw: u64) -> Self::Error;
    fn with_original(e: Self::Error, raw: u64) -> Self::Error;
}
pub(crate) fn rebind<W: IndexWord, M: NumericMeter>(
    b: &NumericBinding<'_, W>,
    c: &mut M,
) -> Result<(), M::Error> {
    c.begin(Ph::RebindPointers)?;
    for i in 0..b.ptr.len() {
        c.charge(G::RebindPtr, word(i))?;
        let (expected, actual) = (b.plan.source_ptr.at(i), b.ptr[i]);
        if actual != expected {
            return Err(c.mismatch(expected, actual));
        }
        c.bump(NumericCounterV1::RebindPtrCompleted);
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
        let (expected, actual) = (b.plan.source_rows.at(i), b.rows[i]);
        if actual != expected {
            return Err(c.mismatch(expected, actual));
        }
        c.bump(NumericCounterV1::RebindRowCompleted);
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
        let bits = b.raw.bits(i);
        let v = f64::from_bits(bits);
        if !v.is_finite() {
            return Err(c.guard("R_A04_SPLLT_NONFINITE", "source_nonfinite", bits));
        }
        if v == 0.0 {
            return Err(c.guard("R_A04_SPLLT_EXPLICIT_ZERO", "source_explicit_zero", bits));
        }
        c.bump(NumericCounterV1::RawWordsChecked);
    }
    Ok(())
}
pub(crate) fn original_symmetry<W: IndexWord, M: NumericMeter>(
    b: &NumericBinding<'_, W>,
    c: &mut M,
) -> Result<(f64, f64), M::Error> {
    let n = b.n;
    let mut scale = 0.0_f64;
    c.begin(Ph::OriginalSymmetry)?;
    for j in 0..n {
        c.charge(G::OriginalSymCol, original_col(j))?;
        for s in b.range(j) {
            let mut coords = original_slot(j, s);
            c.charge(G::OriginalEntry, coords)?;
            let i = b.rows[s] as usize;
            let bits = b.raw.bits(s);
            let v = f64::from_bits(bits);
            coords.original_row = Some(i as u64);
            *c.coords_mut() = coords;
            if i == j {
                if v <= 0.0 {
                    return Err(c.guard(
                        "R_A04_SPLLT_DIAGONAL_NONPOSITIVE",
                        "original_diagonal_nonpositive",
                        bits,
                    ));
                }
                c.bump(NumericCounterV1::OriginalDiagonalsChecked);
            } else if i > j {
                c.charge(G::MirrorSetup, coords)?;
                let r = b.range(i);
                let (mut lo, mut hi) = (r.start, r.end);
                let mut found = None;
                while lo < hi {
                    c.charge(G::MirrorCompare, coords)?;
                    let mid = lo + (hi - lo) / 2;
                    let row = b.rows[mid];
                    c.bump(NumericCounterV1::MirrorSteps);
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
                c.coords_mut().mirror_slot = Some(s as u64);
                let mirror = b.raw.bits(s);
                if bits != mirror {
                    let e = c.guard(
                        "R_A04_SPLLT_NOT_SYMMETRIC",
                        "original_pair_not_symmetric",
                        bits,
                    );
                    return Err(M::with_mirror(e, mirror));
                }
                c.bump(NumericCounterV1::MirrorComparisonsCompleted);
            }
            scale = scale.max(v.abs());
            c.bump(NumericCounterV1::ScaleWordsCompleted);
        }
    }
    let threshold = (32.0 * f64::EPSILON) * n as f64;
    if !scale.is_finite() || scale <= 0.0 || !threshold.is_finite() || threshold <= 0.0 {
        return Err(c.identity());
    }
    c.set_scale(scale.to_bits(), threshold.to_bits());
    Ok((scale, threshold))
}
fn lrange<W: IndexWord>(p: &NumericPlan<'_, W>, j: usize) -> std::ops::Range<usize> {
    index_usize(p.lptr[j])..index_usize(p.lptr[j + 1])
}
fn target_slot<W: IndexWord, M: NumericMeter>(
    p: &NumericPlan<'_, W>,
    marks: &[W],
    row: usize,
    lo: usize,
    hi: usize,
    c: &M,
) -> Result<usize, M::Error> {
    if row >= marks.len() {
        return Err(c.identity());
    }
    let s = usize::try_from(marks[row].to_u64()).map_err(|_| c.identity())?;
    if s < lo || s >= hi || s >= p.lrows.len() || index_usize(p.lrows[s]) != row {
        return Err(c.identity());
    }
    Ok(s)
}
fn finite<M: NumericMeter>(v: f64, c: &M, op: &'static str) -> Result<f64, M::Error> {
    if !v.is_finite() {
        Err(c.arithmetic(op, v.to_bits()))
    } else {
        Ok(v)
    }
}
pub(crate) fn columns<W: IndexWord, M: NumericMeter>(
    b: &NumericBinding<'_, W>,
    scale: f64,
    eps: f64,
    values: &mut [f64],
    dot: &mut [f64],
    mark: &mut [W],
    c: &mut M,
) -> Result<(), M::Error> {
    let p = &b.plan;
    let n = b.n;
    let f = b.f;
    for j in 0..n {
        c.charge(G::FactorCol, col(j))?;
        let r = lrange(p, j);
        let (lo, hi) = (r.start, r.end);
        let old = index_usize(p.p[j]);
        if lo >= hi || hi > f || old >= n {
            return Err(c.identity());
        }
        for s in lo..hi {
            c.charge(G::SlotPrepare, target(j, s))?;
            let i = index_usize(p.lrows[s]);
            c.coords_mut().row = Some(i as u64);
            if i < j || i >= n || (s == lo && i != j) {
                return Err(c.identity());
            }
            mark[i] = W::from_u64(s as u64).ok_or_else(|| c.identity())?;
            dot[i] = 0.0;
            c.bump(NumericCounterV1::SlotsPrepared);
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
            let i = index_usize(p.q[oldrow]);
            if i >= n {
                return Err(c.identity());
            }
            coords.row = Some(i as u64);
            coords.original_row = Some(oldrow as u64);
            c.bump(NumericCounterV1::SourceMapsCompleted);
            if i < j {
                continue;
            }
            c.charge(G::NormalizeScatter, coords)?;
            let dst = target_slot(p, mark, i, lo, hi, c)?;
            c.coords_mut().target_slot = Some(dst as u64);
            if values[dst].to_bits() != 0 {
                return Err(c.identity());
            }
            let bits = b.raw.bits(s);
            let v = f64::from_bits(bits);
            c.bump(NumericCounterV1::NormalizationAttempts);
            let z = normalize(v, scale).map_err(|err| {
                let e = match err {
                    NormError::Erasure(raw) => c.guard(
                        "R_A04_SPLLT_NORMALIZATION_ERASURE",
                        "normalize_erasure",
                        raw,
                    ),
                    NormError::NonFinite(raw) => c.arithmetic("normalize_nonfinite", raw),
                };
                M::with_original(e, bits)
            })?;
            values[dst] = z;
            c.bump(NumericCounterV1::NormalizationCompleted);
        }
        let (ia, ib) = (
            index_usize(p.incident_ptr[j]),
            index_usize(p.incident_ptr[j + 1]),
        );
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
            let [k, s] = p.incident_pairs.at(ix);
            let (k, s) = (index_usize(k), index_usize(s));
            c.coords_mut().prior_col = Some(k as u64);
            c.coords_mut().prior_slot = Some(s as u64);
            if k >= j || previous.is_some_and(|x| x >= k) {
                return Err(c.identity());
            }
            previous = Some(k);
            let r = lrange(p, k);
            if s <= r.start || s >= r.end || r.end > f || index_usize(p.lrows[s]) != j {
                return Err(c.identity());
            }
            let lj = values[s];
            if !lj.is_finite() {
                return Err(c.identity());
            }
            c.bump(NumericCounterV1::IncidentReadsCompleted);
            for t in s..r.end {
                let coords = Co {
                    col: Some(j as u64),
                    prior_col: Some(k as u64),
                    prior_slot: Some(t as u64),
                    ..Co::default()
                };
                c.charge(G::Update, coords)?;
                let i = index_usize(p.lrows[t]);
                c.coords_mut().row = Some(i as u64);
                if i < j {
                    return Err(c.identity());
                }
                let dst = target_slot(p, mark, i, lo, hi, c)?;
                c.coords_mut().target_slot = Some(dst as u64);
                c.bump(NumericCounterV1::ProductAttempts);
                let product = finite(values[t] * lj, c, "dot_product")?;
                c.bump(NumericCounterV1::ProductsCompleted);
                c.bump(NumericCounterV1::DotAddAttempts);
                let sum = finite(dot[i] + product, c, "dot_add")?;
                c.bump(NumericCounterV1::DotAddsCompleted);
                dot[i] = sum;
                c.bump(NumericCounterV1::UpdatesCompleted);
            }
        }
        let mut cached_diag = 0.0_f64;
        for s in lo..hi {
            c.charge(G::FinalCell, target(j, s))?;
            let i = index_usize(p.lrows[s]);
            c.coords_mut().row = Some(i as u64);
            if target_slot(p, mark, i, lo, hi, c)? != s {
                return Err(c.identity());
            }
            let original = values[s];
            let sum = dot[i];
            c.bump(NumericCounterV1::SubtractAttempts);
            let d = finite(original - sum, c, "cell_subtract")?;
            c.bump(NumericCounterV1::SubtractsCompleted);
            let coords = c.coords();
            let z = if s == lo {
                c.charge(G::DiagGuardSqrt, coords)?;
                c.bump(NumericCounterV1::DiagonalChecks);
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
                c.bump(NumericCounterV1::RatioAttempts);
                let ratio = finite(d / denom, c, "diag_ratio")?;
                c.bump(NumericCounterV1::RatiosCompleted);
                if ratio <= eps {
                    return Err(c.guard(
                        "R_A04_SPLLT_NEAR_PIVOT",
                        "diag_ratio_le_threshold",
                        ratio.to_bits(),
                    ));
                }
                c.bump(NumericCounterV1::SqrtAttempts);
                let z = finite(d.sqrt(), c, "diag_sqrt")?;
                c.bump(NumericCounterV1::SqrtsCompleted);
                if z <= 0.0 {
                    return Err(c.identity());
                }
                cached_diag = z;
                c.bump(NumericCounterV1::PivotsCompleted);
                z
            } else {
                c.charge(G::OffdiagDivide, coords)?;
                c.bump(NumericCounterV1::DivideAttempts);
                let z = finite(d / cached_diag, c, "offdiag_divide")?;
                c.bump(NumericCounterV1::DividesCompleted);
                z
            };
            values[s] = z;
            c.bump(NumericCounterV1::SlotsWritten);
        }
        c.bump(NumericCounterV1::ColumnsCompleted);
    }

    Ok(())
}
