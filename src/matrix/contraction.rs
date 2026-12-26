//! Each output lane is a single signed dot (possibly two combined planes).
//! Factor/solve, scalar scaling and elementwise multiplication are separate.
use super::{Matrix, WORK};
use crate::{
    Result,
    dyadic::{Bins, RoundingError, add_product, parts},
};
const EXTRA: usize = 1074; // products on 2^-2148
type Full = Bins<67>; // <= 2*100000 binary64 products, including carry.
#[derive(Clone, Copy)]
pub(super) struct Grid {
    pub(super) lo: usize,
    pub(super) hi: usize,
}
impl Grid {
    pub(super) fn of(v: &Matrix) -> Self {
        let mut g = Self {
            lo: usize::MAX,
            hi: 0,
        };
        for &x in &v.data {
            let (_, m, s) = parts(x);
            if m != 0 {
                g.lo = g.lo.min(s + m.trailing_zeros() as usize);
                g.hi = g.hi.max(s + 64 - m.leading_zeros() as usize);
            }
        }
        g
    }
    pub(super) fn times(self, b: Self) -> Self {
        if self.hi == 0 || b.hi == 0 {
            Self {
                lo: usize::MAX,
                hi: 0,
            }
        } else {
            Self {
                lo: self.lo + b.lo,
                hi: self.hi + b.hi,
            }
        }
    }
    pub(super) fn union(self, b: Self) -> Self {
        Self {
            lo: self.lo.min(b.lo),
            hi: self.hi.max(b.hi),
        }
    }
    pub(super) fn width(self) -> usize {
        self.hi.saturating_sub(self.lo)
    }
}
pub(super) fn ceil_log(n: usize) -> usize {
    (usize::BITS - (n - 1).leading_zeros()) as usize
}
fn msg(e: RoundingError) -> String {
    match e {
        RoundingError::AboveRange => "matrix product outside finite range",
        RoundingError::BelowRange => "nonzero matrix product below rounding range",
    }
    .into()
}
// Pack unsigned coefficient in its common grid: strip zeros *before* shift.
pub(super) fn coeff(x: f64, lo: usize) -> (bool, u128) {
    let (neg, m, s) = parts(x);
    if m == 0 {
        return (false, 0);
    }
    let z = m.trailing_zeros() as usize;
    (neg, u128::from(m >> z) << (s + z - lo))
}
fn signed(n: u64, neg: bool) -> i64 {
    if neg { -(n as i64) } else { n as i64 }
}
fn pack<T>(m: &Matrix, transpose: bool, f: impl Fn(f64) -> T) -> Vec<T> {
    if !transpose {
        m.data.iter().map(|&x| f(x)).collect()
    } else {
        (0..m.cols)
            .flat_map(|j| (0..m.rows).map(move |i| (i, j)))
            .map(|(i, j)| f(m[(i, j)]))
            .collect()
    }
}
#[derive(Clone, Copy)]
struct Split {
    low: i64,
    high: i64,
    both: i64,
}
const HALF: usize = 48;
// Each limb <2^48; even the product of two signed high+low operands
// summed over 100000 terms fits in i128, hence Karatsuba is exact here.
fn split(x: f64, lo: usize) -> Split {
    let (neg, v) = coeff(x, lo);
    let low = signed((v & ((1u128 << HALF) - 1)) as u64, neg);
    let high = signed((v >> HALF) as u64, neg);
    Split {
        low,
        high,
        both: low + high,
    }
}
fn mul(a: i64, b: i64) -> i128 {
    i128::from(a) * i128::from(b)
}
#[derive(Clone, Copy)]
struct Raw {
    m: u64,
    s: u16,
    neg: bool,
}
fn raw(x: f64) -> Raw {
    let (neg, m, s) = parts(x);
    Raw {
        m,
        s: s as u16,
        neg,
    }
}
enum Packed {
    Zero,
    Short(Vec<i64>, Vec<i64>),
    Split(Vec<Split>, Vec<Split>),
    Raw(Vec<Raw>, Vec<Raw>),
}
impl Packed {
    fn pair(a: &Matrix, b: &Matrix, ag: Grid, bg: Grid) -> Self {
        if ag.hi == 0 || bg.hi == 0 {
            return Self::Zero;
        }
        if ag.width() <= 63 && bg.width() <= 63 && ag.width() + bg.width() + ceil_log(a.cols) <= 126
        {
            let packi = |x, lo| {
                let (n, v) = coeff(x, lo);
                signed(v as u64, n)
            };
            Self::Short(
                pack(a, false, |x| packi(x, ag.lo)),
                pack(b, true, |x| packi(x, bg.lo)),
            )
        } else if ag.width() <= 2 * HALF && bg.width() <= 2 * HALF {
            Self::Split(
                pack(a, false, |x| split(x, ag.lo)),
                pack(b, true, |x| split(x, bg.lo)),
            )
        } else {
            Self::Raw(pack(a, false, raw), pack(b, true, raw))
        }
    }
    fn emit(&self, i: usize, j: usize, k: usize, lo: usize, minus: bool, acc: &mut Full) {
        let r = i * k..(i + 1) * k;
        let c = j * k..(j + 1) * k;
        let mut put = |z: i128, s: usize| {
            if z != 0 {
                add_product(acc.side((z < 0) != minus), s, z.unsigned_abs());
            }
        };
        match self {
            Self::Zero => {}
            Self::Short(a, b) => put(a[r].iter().zip(&b[c]).map(|(&x, &y)| mul(x, y)).sum(), lo),
            Self::Split(a, b) => {
                let (mut ll, mut hh, mut mix) = (0i128, 0i128, 0i128);
                for (x, y) in a[r].iter().zip(&b[c]) {
                    ll += mul(x.low, y.low);
                    hh += mul(x.high, y.high);
                    mix += mul(x.both, y.both);
                }
                put(ll, lo);
                put(mix - ll - hh, lo + HALF);
                put(hh, lo + 2 * HALF);
            }
            Self::Raw(a, b) => {
                for (x, y) in a[r].iter().zip(&b[c]) {
                    if x.m != 0 && y.m != 0 {
                        add_product(
                            acc.side((x.neg != y.neg) != minus),
                            usize::from(x.s) + usize::from(y.s),
                            u128::from(x.m) * u128::from(y.m),
                        );
                    }
                }
            }
        }
    }
}
impl Matrix {
    pub(crate) fn contraction(
        &self,
        b: &Self,
        second: Option<(&Self, &Self, bool)>,
    ) -> Result<Self> {
        if self.cols != b.rows {
            return Err("matrix multiplication: inner dimensions differ".into());
        }
        let mut out = Self::fill(self.rows, b.cols, 0.)?;
        if out.data.len() > WORK / self.cols {
            return Err("product work limit".into());
        }
        debug_assert!(
            second.is_none_or(|(a, d, _)| a.dims() == self.dims() && d.dims() == b.dims())
        );
        if self.cols == 1 && second.is_none() {
            for (i, row) in out.data.chunks_mut(b.cols).enumerate() {
                for (v, &y) in row.iter_mut().zip(&b.data) {
                    let x = self.data[i];
                    let p = x * y;
                    if !p.is_finite() {
                        return Err(msg(RoundingError::AboveRange));
                    }
                    if p == 0. && x != 0. && y != 0. {
                        return Err(msg(RoundingError::BelowRange));
                    }
                    if p.abs() == f64::MAX {
                        let (a, c) = (raw(x), raw(y));
                        let mut z = Full::default();
                        add_product(
                            z.side(a.neg != c.neg),
                            usize::from(a.s) + usize::from(c.s),
                            u128::from(a.m) * u128::from(c.m),
                        );
                        z.finite_total(EXTRA).map_err(msg)?;
                    }
                    *v = if p == 0. { 0. } else { p };
                }
            }
            return Ok(out);
        }
        let (ag, bg) = (Grid::of(self), Grid::of(b));
        let g = ag.times(bg);
        let ext = second.map(|(a, d, sub)| {
            let (c, e) = (Grid::of(a), Grid::of(d));
            (a, d, sub, c, e, c.times(e))
        });
        let both = ext.map_or(g, |(_, _, _, _, _, h)| g.union(h));
        if both.hi == 0 {
            return Ok(out);
        }
        let top = both.hi
            + ceil_log(
                self.cols
                    * (1 + usize::from(
                        g.hi != 0 && ext.is_some_and(|(_, _, _, _, _, h)| h.hi != 0),
                    )),
            );
        if both.lo >= EXTRA && top - both.lo <= 53 && top <= 3172 {
            // Every nonzero product AND every signed partial is on this
            // representable grid (strict |partial|<2^top); no rounding.
            let mut plane = |a: &Self, d: &Self, minus: bool| {
                for (x, row) in a.data.chunks(a.cols).zip(out.data.chunks_mut(d.cols)) {
                    for (&v, dr) in x.iter().zip(d.data.chunks(d.cols)) {
                        let t = if minus { -v } else { v };
                        for (z, &q) in row.iter_mut().zip(dr) {
                            *z += t * q;
                        }
                    }
                }
            };
            plane(self, b, false);
            if let Some((a, d, minus, ..)) = ext {
                plane(a, d, minus);
            }
            return Ok(out);
        }
        let pair = Packed::pair(self, b, ag, bg);
        let second = ext.map(|(a, d, sub, c, e, h)| (Packed::pair(a, d, c, e), sub, h.lo));
        for (i, row) in out.data.chunks_mut(b.cols).enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                let mut acc = Full::default();
                pair.emit(i, j, self.cols, g.lo, false, &mut acc);
                if let Some((p, sub, lo)) = &second {
                    p.emit(i, j, self.cols, *lo, *sub, &mut acc);
                }
                *v = acc.finite_total(EXTRA).map_err(msg)?;
            }
        }
        Ok(out)
    }
}
