//! Ordinary finite planar radix-2 FFT. Final holders are the work arrays;
//! immutable sources, no interleaving, scratch, or fallback.
use super::context_complex_file::Draft;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeFftQuoteV1 {
    pub n: u64,
    pub complex: bool,
    pub inverse: bool,
    pub work: u128,
    pub output_bytes: [u64; 2],
    pub copied_pairs: u64,
    pub twiddles: u64,
    pub butterflies: u128,
    pub normalized_pairs: u64,
    pub adoption_words: u64,
}
pub fn native_fft_quote_v1(n: u64, complex: bool, inverse: bool) -> Option<NativeFftQuoteV1> {
    if n != 0 && !n.is_power_of_two() {
        return None;
    }
    let bytes = n.checked_mul(8).filter(|b| *b <= isize::MAX as u64)?;
    bytes.checked_mul(2)?;
    let l = if n == 0 { 0 } else { n.trailing_zeros() };
    let butterflies = u128::from(n) * u128::from(l) / 2;
    let twiddles = n.saturating_sub(1);
    let normalized_pairs = if inverse && n > 1 { n } else { 0 };
    let adoption_words = n.checked_mul(2)?;
    let work = u128::from(n) * (if complex { 5 } else { 4 })
        + 4 * u128::from(twiddles)
        + 22 * butterflies
        + 8 * u128::from(normalized_pairs)
        + u128::from(adoption_words);
    // All products above are bounded by u64 N and L<=63, hence <2^80.
    Some(NativeFftQuoteV1 {
        n,
        complex,
        inverse,
        work,
        output_bytes: [bytes; 2],
        copied_pairs: n,
        twiddles,
        butterflies,
        normalized_pairs,
        adoption_words,
    })
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeFftCountsV1 {
    pub copied_pairs: u64,
    pub twiddles: u64,
    pub butterflies: u128,
    pub normalized_pairs: u64,
    pub adoption_words: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeFftReceiptV1 {
    pub n: u64,
    pub complex: bool,
    pub inverse: bool,
    pub source_owner_ids: [Option<ResourceOwnerIdV1>; 2],
    pub source_capacity_bytes: [Option<u64>; 2],
    pub output_owner_ids: [ResourceOwnerIdV1; 2],
    pub output_capacity_bytes: [u64; 2],
    pub reserved_work: u128,
    pub paid_work: u128,
    pub counts: NativeFftCountsV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFftPhaseV1 {
    Bind,
    Admission,
    Allocate,
    Copy,
    Twiddle,
    Butterfly,
    Normalize,
    Adopt,
    Prepare,
    Commit,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeFftSiteV1 {
    pub stage_length: Option<u64>,
    pub j: Option<u64>,
    pub block: Option<u64>,
    pub offset: Option<u64>,
    pub plane: Option<usize>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFftCauseV1 {
    Ledger(ResourceLedgerErrorV1),
    ForeignContext,
    WrongJob,
    Shape,
    Length,
    Nonfinite { raw_bits: u64 },
    Invariant,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeFftErrorV1 {
    pub n: u64,
    pub complex: bool,
    pub inverse: bool,
    pub phase: NativeFftPhaseV1,
    pub site: NativeFftSiteV1,
    pub cause: NativeFftCauseV1,
    pub counts: NativeFftCountsV1,
    pub paid_work: u128,
}
use NativeFftCauseV1 as Cause;
use NativeFftPhaseV1 as PhaseF;
use NativeFftSiteV1 as Site;
type FResult<T> = Result<T, NativeFftErrorV1>;
struct Meter<'a, 'j> {
    job: &'j JobBudgetV1,
    cancel: &'a AtomicBool,
    n: u64,
    complex: bool,
    inverse: bool,
    counts: NativeFftCountsV1,
    paid_work: u128,
}
impl Meter<'_, '_> {
    fn error(&self, phase: PhaseF, site: Site, cause: Cause) -> NativeFftErrorV1 {
        NativeFftErrorV1 {
            n: self.n,
            complex: self.complex,
            inverse: self.inverse,
            phase,
            site,
            cause,
            counts: self.counts,
            paid_work: self.paid_work,
        }
    }
    fn ledger(&self, phase: PhaseF, site: Site, error: E) -> NativeFftErrorV1 {
        self.error(phase, site, Cause::Ledger(error))
    }
    fn poll(&self, phase: PhaseF, site: Site) -> FResult<()> {
        check_cancel(self.cancel).map_err(|e| self.ledger(phase, site, e))
    }
    fn pay(&mut self, phase: PhaseF, site: Site, count: u64, work: u128) -> FResult<()> {
        #[cfg(test)]
        checkpoint(TestPoint::NativeFftBeforePay {
            phase,
            site,
            count,
            work,
            counts: self.counts,
            paid_work: self.paid_work,
        });
        let _ = count;
        self.job
            .debit_work(work, self.cancel)
            .map_err(|e| self.ledger(phase, site, e))?;
        self.paid_work = self
            .paid_work
            .checked_add(work)
            .ok_or_else(|| self.error(phase, site, Cause::Invariant))?;
        #[cfg(test)]
        checkpoint(TestPoint::NativeFftAfterPay {
            phase,
            site,
            count,
            work,
            counts: self.counts,
            paid_work: self.paid_work,
        });
        self.poll(phase, site)
    }
    fn after(&self, phase: PhaseF, site: Site, count: u64, work: u128) -> FResult<()> {
        #[cfg(test)]
        checkpoint(TestPoint::NativeFftAfterChunk {
            phase,
            site,
            count,
            work,
            counts: self.counts,
            paid_work: self.paid_work,
        });
        let _ = (count, work);
        self.poll(phase, site)
    }
    fn finite(&self, v: f64, phase: PhaseF, site: Site) -> FResult<f64> {
        if v.is_finite() {
            Ok(v)
        } else {
            Err(self.error(
                phase,
                site,
                Cause::Nonfinite {
                    raw_bits: v.to_bits(),
                },
            ))
        }
    }
}
struct Input<'a> {
    real: &'a [f64],
    imag: Option<&'a [f64]>,
    ids: [Option<ResourceOwnerIdV1>; 2],
    caps: [Option<u64>; 2],
}
fn bind<'a>(
    m: &Meter<'_, '_>,
    real: &'a PinnedF64V1<'_>,
    imag: Option<&'a PinnedF64V1<'_>>,
) -> FResult<Input<'a>> {
    let mut state = m
        .job
        .ctx
        .admission(m.cancel)
        .map_err(|e| m.ledger(PhaseF::Bind, Site::default(), e))?;
    let mut get = |p: &'a PinnedF64V1<'_>, plane: usize| {
        m.job
            .bind_source(&mut state, p.job, p.key, &p.owner.inner)
            .map_err(|e| {
                let cause = match e {
                    SourceBindingError::Ledger(e) => Cause::Ledger(e),
                    SourceBindingError::ForeignContext => Cause::ForeignContext,
                    SourceBindingError::WrongJob => Cause::WrongJob,
                };
                m.error(
                    PhaseF::Bind,
                    Site {
                        plane: Some(plane),
                        ..Site::default()
                    },
                    cause,
                )
            })
    };
    let a = get(real, 0)?;
    let b = imag.map(|p| get(p, 1)).transpose()?;
    if a.len() as u64 != m.n || b.is_some_and(|b| b.len() != a.len()) {
        return Err(m.error(
            PhaseF::Bind,
            Site {
                plane: Some(1),
                ..Site::default()
            },
            Cause::Shape,
        ));
    }
    Ok(Input {
        real: a,
        imag: b,
        ids: [Some(real.owner_id()), imag.map(PinnedF64V1::owner_id)],
        caps: [
            Some(real.capacity_bytes()),
            imag.map(PinnedF64V1::capacity_bytes),
        ],
    })
}
fn initialize(
    m: &mut Meter<'_, '_>,
    i: &Input<'_>,
    re: &mut Vec<f64>,
    im: &mut Vec<f64>,
) -> FResult<()> {
    let n = m.n;
    let l = if n <= 1 { 0 } else { n.trailing_zeros() };
    let mut at = 0;
    while at < n {
        let count = (n - at).min(256);
        let site = Site {
            offset: Some(at),
            ..Site::default()
        };
        let work = u128::from(count) * (if m.complex { 5 } else { 4 });
        m.pay(PhaseF::Copy, site, count, work)?;
        for k in at..at + count {
            let rev = if l == 0 {
                k
            } else {
                k.reverse_bits() >> (u64::BITS - l)
            };
            re.push(i.real[rev as usize]);
            im.push(i.imag.map_or(0.0, |v| v[rev as usize]));
            m.counts.copied_pairs += 1;
        }
        m.after(PhaseF::Copy, site, count, work)?;
        at += count;
    }
    Ok(())
}
fn transform(m: &mut Meter<'_, '_>, re: &mut [f64], im: &mut [f64]) -> FResult<()> {
    let n = m.n;
    if n <= 1 {
        return Ok(());
    }
    let mut len = 2u64;
    loop {
        let half = len / 2;
        let stage = Site {
            stage_length: Some(len),
            ..Site::default()
        };
        m.poll(PhaseF::Twiddle, stage)?;
        for j in 0..half {
            let site = Site {
                j: Some(j),
                ..stage
            };
            m.pay(PhaseF::Twiddle, site, 1, 4)?;
            let (wr, wi) = if j == 0 {
                (1.0, 0.0)
            } else if len >= 4 && j == len / 4 {
                (0.0, if m.inverse { 1.0 } else { -1.0 })
            } else {
                let theta = (j as f64 / len as f64)
                    * (if m.inverse {
                        std::f64::consts::TAU
                    } else {
                        -std::f64::consts::TAU
                    });
                let (wi, wr) = theta.sin_cos();
                (wr, wi)
            };
            let wr = m.finite(
                wr,
                PhaseF::Twiddle,
                Site {
                    plane: Some(0),
                    ..site
                },
            )?;
            let wi = m.finite(
                wi,
                PhaseF::Twiddle,
                Site {
                    plane: Some(1),
                    ..site
                },
            )?;
            m.counts.twiddles += 1;
            m.after(PhaseF::Twiddle, site, 1, 4)?;
            let blocks = n / len;
            let mut block = 0;
            while block < blocks {
                let count = (blocks - block).min(256);
                let site = Site {
                    block: Some(block),
                    ..site
                };
                let work = u128::from(count) * 22;
                m.pay(PhaseF::Butterfly, site, count, work)?;
                for b in block..block + count {
                    let k = b * len + j;
                    let p = k + half;
                    let (ku, pu) = (k as usize, p as usize);
                    let (ar, ai, br, bi) = (re[ku], im[ku], re[pu], im[pu]);
                    let tr = br * wr - bi * wi;
                    let ti = br * wi + bi * wr;
                    let (xr, xi, yr, yi) = (ar + tr, ai + ti, ar - tr, ai - ti);
                    let site = Site {
                        block: Some(b),
                        ..site
                    };
                    let xr = m.finite(
                        xr,
                        PhaseF::Butterfly,
                        Site {
                            offset: Some(k),
                            plane: Some(0),
                            ..site
                        },
                    )?;
                    let xi = m.finite(
                        xi,
                        PhaseF::Butterfly,
                        Site {
                            offset: Some(k),
                            plane: Some(1),
                            ..site
                        },
                    )?;
                    let yr = m.finite(
                        yr,
                        PhaseF::Butterfly,
                        Site {
                            offset: Some(p),
                            plane: Some(0),
                            ..site
                        },
                    )?;
                    let yi = m.finite(
                        yi,
                        PhaseF::Butterfly,
                        Site {
                            offset: Some(p),
                            plane: Some(1),
                            ..site
                        },
                    )?;
                    re[ku] = xr;
                    im[ku] = xi;
                    re[pu] = yr;
                    im[pu] = yi;
                    m.counts.butterflies += 1;
                }
                m.after(PhaseF::Butterfly, site, count, work)?;
                block += count;
            }
        }
        if len == n {
            break;
        }
        len *= 2; // powers of two, never beyond the checked admitted extent
    }
    if m.inverse {
        let scale = 1.0 / n as f64;
        let mut at = 0;
        while at < n {
            let count = (n - at).min(256);
            let site = Site {
                offset: Some(at),
                ..Site::default()
            };
            let work = u128::from(count) * 8;
            m.pay(PhaseF::Normalize, site, count, work)?;
            for k in at..at + count {
                let a = m.finite(
                    re[k as usize] * scale,
                    PhaseF::Normalize,
                    Site {
                        offset: Some(k),
                        plane: Some(0),
                        ..site
                    },
                )?;
                let b = m.finite(
                    im[k as usize] * scale,
                    PhaseF::Normalize,
                    Site {
                        offset: Some(k),
                        plane: Some(1),
                        ..site
                    },
                )?;
                re[k as usize] = a;
                im[k as usize] = b;
                m.counts.normalized_pairs += 1;
            }
            m.after(PhaseF::Normalize, site, count, work)?;
            at += count;
        }
    }
    Ok(())
}
fn adopt(m: &mut Meter<'_, '_>, planes: [&[f64]; 2]) -> FResult<()> {
    for (plane, words) in planes.into_iter().enumerate() {
        let mut at = 0u64;
        while at < m.n {
            let count = (m.n - at).min(256);
            let site = Site {
                offset: Some(at),
                plane: Some(plane),
                ..Site::default()
            };
            let work = u128::from(count);
            m.pay(PhaseF::Adopt, site, count, work)?;
            for k in at..at + count {
                m.finite(
                    words[k as usize],
                    PhaseF::Adopt,
                    Site {
                        offset: Some(k),
                        ..site
                    },
                )?;
                m.counts.adoption_words += 1;
            }
            m.after(PhaseF::Adopt, site, count, work)?;
            at += count;
        }
    }
    Ok(())
}
type Output<'j> = ([PinnedF64V1<'j>; 2], NativeFftReceiptV1);
impl JobBudgetV1 {
    pub fn fft_native_f64_v1<'j>(
        &'j self,
        source: &PinnedF64V1<'_>,
        inverse: bool,
        cancel: &AtomicBool,
    ) -> FResult<Output<'j>> {
        self.fft_native(source, None, inverse, cancel)
    }
    pub fn fft_native_c64_v1<'j>(
        &'j self,
        source: &[PinnedF64V1<'_>; 2],
        inverse: bool,
        cancel: &AtomicBool,
    ) -> FResult<Output<'j>> {
        self.fft_native(&source[0], Some(&source[1]), inverse, cancel)
    }
    #[inline(never)]
    fn fft_native<'j>(
        &'j self,
        real: &PinnedF64V1<'_>,
        imag: Option<&PinnedF64V1<'_>>,
        inverse: bool,
        cancel: &AtomicBool,
    ) -> FResult<Output<'j>> {
        let mut m = Meter {
            job: self,
            cancel,
            n: real.len(),
            complex: imag.is_some(),
            inverse,
            counts: NativeFftCountsV1::default(),
            paid_work: 0,
        };
        let input = bind(&m, real, imag)?;
        let q = native_fft_quote_v1(m.n, m.complex, inverse)
            .ok_or_else(|| m.error(PhaseF::Admission, Site::default(), Cause::Length))?;
        let mut d = Draft::<true>::new(self);
        d.admit::<false>(q.n, q.work, cancel).map_err(|e| {
            m.ledger(
                PhaseF::Admission,
                Site {
                    plane: e.role,
                    ..Site::default()
                },
                e.error,
            )
        })?;
        let caps = d.allocate(cancel).map_err(|(plane, e)| {
            m.ledger(
                PhaseF::Allocate,
                Site {
                    plane: Some(plane),
                    ..Site::default()
                },
                e.error,
            )
        })?;
        {
            let [re, im] = &mut d.raws;
            let re = re.as_mut().expect("actual final real holder").get_mut();
            let im = im.as_mut().expect("actual final imag holder").get_mut();
            initialize(&mut m, &input, re, im)?;
            transform(&mut m, re, im)?;
            adopt(&mut m, [re, im])?;
        }
        if m.counts
            != (NativeFftCountsV1 {
                copied_pairs: q.copied_pairs,
                twiddles: q.twiddles,
                butterflies: q.butterflies,
                normalized_pairs: q.normalized_pairs,
                adoption_words: q.adoption_words,
            })
            || m.paid_work != q.work
        {
            return Err(m.error(PhaseF::Prepare, Site::default(), Cause::Invariant));
        }
        d.prepare(caps, cancel).map_err(|(plane, e)| {
            m.ledger(
                PhaseF::Prepare,
                Site {
                    plane: Some(plane),
                    ..Site::default()
                },
                e.error,
            )
        })?;
        let outputs = d
            .commit(cancel, |committed| {
                #[cfg(test)]
                if committed {
                    checkpoint(TestPoint::NativeFftAfterCommit {
                        counts: m.counts,
                        paid_work: m.paid_work,
                    });
                } else {
                    checkpoint(TestPoint::NativeFftBeforeCommit {
                        counts: m.counts,
                        paid_work: m.paid_work,
                    });
                }
                #[cfg(not(test))]
                let _ = committed;
            })
            .map_err(|e| m.ledger(PhaseF::Commit, Site::default(), e))?;
        // Both owners are now irrevocably committed. Return actual receipt;
        // no later cancellation check can split the pair.
        let receipt = NativeFftReceiptV1 {
            n: q.n,
            complex: q.complex,
            inverse: q.inverse,
            source_owner_ids: input.ids,
            source_capacity_bytes: input.caps,
            output_owner_ids: outputs.each_ref().map(|p| p.owner_id()),
            output_capacity_bytes: outputs.each_ref().map(|p| p.capacity_bytes()),
            reserved_work: q.work,
            paid_work: m.paid_work,
            counts: m.counts,
        };
        Ok((outputs, receipt))
    }
}
// Same common group reservation/native/commit primitives and actual disjoint
// numeric local phases. No numerical array in the role.
const BASE: usize = size_of::<Draft<'static, true>>()
    + size_of::<Meter<'static, 'static>>()
    + size_of::<Input<'static>>()
    + size_of::<NativeFftQuoteV1>()
    + size_of::<FResult<Output<'static>>>()
    + size_of::<&PinnedF64V1>()
    + size_of::<Option<&PinnedF64V1>>()
    + size_of::<&AtomicBool>()
    + size_of::<[u64; 2]>();
const BIND: usize = 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<PinEntry>()
    + size_of::<&mut LedgerState>()
    + size_of::<Result<&[f64], SourceBindingError>>()
    + size_of::<FResult<Input<'static>>>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<&Meter>()
    + size_of::<&mut std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<Option<FResult<&[f64]>>>()
    + size_of::<FResult<Option<&[f64]>>>();
const GROUP: usize = size_of::<RoleOp>()
    + 2 * size_of::<RoleRecord>()
    + 2 * size_of::<ReservationEntry>()
    + 2 * size_of::<OwnerEntry>()
    + 2 * size_of::<PinEntry>()
    + size_of::<StageFailure>()
    + size_of::<RoleFailure>()
    + size_of::<[PendingCommitMember<'static>; 2]>()
    + size_of::<[CommitKeyRecord; 2]>()
    + size_of::<[Option<(Key, Key)>; 2]>()
    + 2 * size_of::<[Key; 2]>()
    + size_of::<Result<[Key; 2], E>>()
    + 2 * size_of::<&mut OwnerInner<f64>>()
    + size_of::<R<[PinnedF64V1; 2]>>()
    + size_of::<Result<[u64; 2], (usize, RoleFailure)>>()
    + size_of::<Result<(), (usize, RoleFailure)>>()
    + size_of::<Result<(), StageFailure>>()
    + size_of::<&mut Draft<'static, true>>()
    + size_of::<[usize; 2]>()
    + size_of::<[u64; 2]>()
    + 2 * size_of::<Option<&mut OwnerInner<f64>>>()
    + size_of::<&Meter>()
    + size_of::<[PinnedF64V1; 2]>();
const NUMERIC: usize = 2 * size_of::<&mut Vec<f64>>()
    + 2 * size_of::<&mut [f64]>()
    + size_of::<&Input>()
    + size_of::<&mut Meter>()
    + 4 * size_of::<Site>()
    + size_of::<PhaseF>()
    + size_of::<FResult<f64>>()
    + size_of::<FResult<()>>()
    + size_of::<[u64; 16]>()
    + size_of::<[f64; 16]>()
    + 2 * size_of::<u128>()
    + size_of::<Result<(), E>>()
    + size_of::<std::sync::MutexGuard<'static, LedgerState>>()
    + size_of::<std::array::IntoIter<&[f64], 2>>()
    + size_of::<[&[f64]; 2]>()
    + size_of::<std::ops::Range<u64>>()
    + size_of::<NativeFftErrorV1>();
const RETURN: usize = size_of::<[PinnedF64V1; 2]>()
    + size_of::<NativeFftReceiptV1>()
    + size_of::<[Option<ResourceOwnerIdV1>; 2]>()
    + size_of::<[Option<u64>; 2]>();
const fn greater(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}
pub(crate) const NATIVE_FFT_METADATA_ROLE: usize =
    BASE + F64_NATIVE_ROLE_BYTES_V1 + greater(BIND, greater(GROUP, greater(NUMERIC, RETURN)));
const _: () = assert!(NATIVE_FFT_METADATA_ROLE <= SHELL_BYTES as usize);

#[cfg(test)]
#[path = "n7e2_fft_exact_lower_roles_r.rs"]
mod n7e2_fft_exact_lower_roles_r;
