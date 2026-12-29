//! Shared ordinary F64 column-major GEMM. Private closed profile; no heap
//! scratch/packing, no change in each output lane's ascending-k order.
//! Monitors authorize a bounded physical span before it is accessed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GemmCorePlanV1 {
    pub m: usize,
    pub k: usize,
    pub n: usize,
    pub a: usize,
    pub b: usize,
    pub c: usize,
}
impl GemmCorePlanV1 {
    pub(crate) fn new(m: usize, k: usize, n: usize) -> Option<Self> {
        if m == 0 || k == 0 || n == 0 {
            return None;
        }
        let limit = (isize::MAX as usize) / size_of::<f64>();
        let a = m.checked_mul(k).filter(|&x| x <= limit)?;
        let b = k.checked_mul(n).filter(|&x| x <= limit)?;
        let c = m.checked_mul(n).filter(|&x| x <= limit)?;
        Some(Self { m, k, n, a, b, c })
    }
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn work(self) -> Option<u128> {
        (self.c as u128)
            .checked_mul(self.k as u128)?
            .checked_mul(2)?
            .checked_add(self.a as u128)?
            .checked_add(self.b as u128)?
            .checked_add(2 * self.c as u128)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GemmCorePhaseV1 {
    LeftInput,
    RightInput,
    Initialize,
    Multiply,
    Finalize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GemmCoreSpanV1 {
    pub phase: GemmCorePhaseV1,
    pub offset: usize,
    pub elements: usize,
    pub row: Option<usize>,
    pub col: Option<usize>,
    pub inner: Option<usize>,
    pub row_count: Option<usize>,
    pub col_count: Option<usize>,
    pub inner_count: Option<usize>,
}
impl GemmCoreSpanV1 {
    #[cfg(feature = "runtime-scalable-value-experimental")]
    pub(crate) fn work(self) -> u64 {
        self.elements as u64
            * if self.phase == GemmCorePhaseV1::Multiply {
                2
            } else {
                1
            }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GemmCoreRejectV1 {
    Length,
    Capacity,
    NonFinite {
        phase: GemmCorePhaseV1,
        offset: usize,
        row: usize,
        col: usize,
        raw_word: u64,
    },
}
pub(crate) enum Error<E> {
    Kernel(GemmCoreRejectV1),
    Meter(E),
}
pub(crate) trait Monitor {
    type Error;
    fn before(&mut self, span: GemmCoreSpanV1) -> Result<(), Self::Error>;
    fn after(&mut self, span: GemmCoreSpanV1);
}
pub(crate) struct NoMonitor;
impl Monitor for NoMonitor {
    type Error = std::convert::Infallible;
    #[inline]
    fn before(&mut self, _: GemmCoreSpanV1) -> Result<(), Self::Error> {
        Ok(())
    }
    #[inline]
    fn after(&mut self, _: GemmCoreSpanV1) {}
}
const SCAN: usize = 256;
// Column/inner panels keep ascending k, inner row spans traverse neighboring
// column-major words. Independent row lanes enable compiler vectorization
// without FMA or reassociation across k.
const TI: usize = 64;
const TJ: usize = 32;
const TK: usize = 32;
fn linear_span(phase: GemmCorePhaseV1, offset: usize, elements: usize) -> GemmCoreSpanV1 {
    GemmCoreSpanV1 {
        phase,
        offset,
        elements,
        row: None,
        col: None,
        inner: None,
        row_count: None,
        col_count: None,
        inner_count: None,
    }
}
pub(crate) fn scan_inputs<M: Monitor>(
    p: GemmCorePlanV1,
    a: &[f64],
    b: &[f64],
    meter: &mut M,
) -> Result<(), Error<M::Error>> {
    if a.len() != p.a || b.len() != p.b {
        return Err(Error::Kernel(GemmCoreRejectV1::Length));
    }
    for (phase, x) in [
        (GemmCorePhaseV1::LeftInput, a),
        (GemmCorePhaseV1::RightInput, b),
    ] {
        let mut i = 0;
        while i < x.len() {
            let n = (x.len() - i).min(SCAN);
            let span = linear_span(phase, i, n);
            meter.before(span).map_err(Error::Meter)?;
            for (j, v) in x[i..i + n].iter().enumerate() {
                if !v.is_finite() {
                    return Err(Error::Kernel(GemmCoreRejectV1::NonFinite {
                        phase,
                        offset: i + j,
                        row: (i + j)
                            % if phase == GemmCorePhaseV1::LeftInput {
                                p.m
                            } else {
                                p.k
                            },
                        col: (i + j)
                            / if phase == GemmCorePhaseV1::LeftInput {
                                p.m
                            } else {
                                p.k
                            },
                        raw_word: v.to_bits(),
                    }));
                }
            }
            meter.after(span);
            i += n;
        }
    }
    Ok(())
}
pub(crate) fn initialize<M: Monitor>(
    p: GemmCorePlanV1,
    out: &mut Vec<f64>,
    meter: &mut M,
) -> Result<(), Error<M::Error>> {
    if !out.is_empty() || out.capacity() < p.c {
        return Err(Error::Kernel(GemmCoreRejectV1::Capacity));
    }
    let mut i = 0;
    while i < p.c {
        let n = (p.c - i).min(SCAN);
        let span = linear_span(GemmCorePhaseV1::Initialize, i, n);
        meter.before(span).map_err(Error::Meter)?;
        out.resize(i + n, 0.0);
        meter.after(span);
        i += n;
    }
    Ok(())
}
pub(crate) fn multiply_into<M: Monitor>(
    p: GemmCorePlanV1,
    a: &[f64],
    b: &[f64],
    out: &mut [f64],
    meter: &mut M,
) -> Result<(), Error<M::Error>> {
    if a.len() != p.a || b.len() != p.b || out.len() != p.c {
        return Err(Error::Kernel(GemmCoreRejectV1::Length));
    }
    for jj in (0..p.n).step_by(TJ) {
        for ii in (0..p.m).step_by(TI) {
            let ni = (p.m - ii).min(TI);
            for kk in (0..p.k).step_by(TK) {
                for j in jj..jj + (p.n - jj).min(TJ) {
                    let dst = j * p.m + ii;
                    for k in kk..kk + (p.k - kk).min(TK) {
                        let span = GemmCoreSpanV1 {
                            phase: GemmCorePhaseV1::Multiply,
                            offset: dst,
                            elements: ni,
                            row: Some(ii),
                            col: Some(j),
                            inner: Some(k),
                            row_count: None,
                            col_count: None,
                            inner_count: None,
                        };
                        meter.before(span).map_err(Error::Meter)?;
                        let bv = b[j * p.k + k];
                        let src = k * p.m + ii;
                        for (&av, v) in a[src..src + ni].iter().zip(&mut out[dst..dst + ni]) {
                            // Separate RN operations, distinct independent row lanes only.
                            let product = av * bv;
                            *v += product;
                        }
                        meter.after(span);
                    }
                }
            }
        }
    }
    Ok(())
}
pub(crate) fn finalize<M: Monitor>(
    p: GemmCorePlanV1,
    out: &mut [f64],
    meter: &mut M,
) -> Result<(), Error<M::Error>> {
    if out.len() != p.c {
        return Err(Error::Kernel(GemmCoreRejectV1::Length));
    }
    let mut i = 0;
    while i < p.c {
        let n = (p.c - i).min(SCAN);
        let span = linear_span(GemmCorePhaseV1::Finalize, i, n);
        meter.before(span).map_err(Error::Meter)?;
        // With separate mul/add, a nonfinite intermediate cannot recover finite.
        for (j, v) in out[i..i + n].iter_mut().enumerate() {
            if !v.is_finite() {
                return Err(Error::Kernel(GemmCoreRejectV1::NonFinite {
                    phase: GemmCorePhaseV1::Finalize,
                    offset: i + j,
                    row: (i + j) % p.m,
                    col: (i + j) / p.m,
                    raw_word: v.to_bits(),
                }));
            }
            if *v == 0.0 {
                *v = 0.0;
            }
        }
        meter.after(span);
        i += n;
    }
    Ok(())
}

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) mod fast;
