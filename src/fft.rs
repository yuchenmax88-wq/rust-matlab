//! Bounded radix-2 interval transform: exact endpoint arithmetic, no fallback.
mod grid;
mod roots;
mod zero;
use crate::dyadic::{Bins, add_product};
use crate::{Matrix, Numeric, Result};
use grid::{Grid, S, W};
use std::cmp::Ordering;
use zero::{group_cost, grouped_flags};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I([Grid; 2]);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct C([I; 2]);
type Root = [[i128; 2]; 2];
impl I {
    fn from_float(x: f64) -> Option<Self> {
        let g = Grid::from_float(x)?;
        Some(Self([g; 2]))
    }
    fn add(self, b: Self) -> Option<Self> {
        let Self([a0, a1]) = self;
        let Self([b0, b1]) = b;
        Some(Self([a0.add(b0)?, a1.add(b1)?]))
    }
    fn neg(self) -> Self {
        let Self([lo, hi]) = self;
        Self([hi.minus(), lo.minus()])
    }
    fn mul(self, b: [i128; 2]) -> Option<Self> {
        if b.iter().any(|&x| !(-S..=S).contains(&x)) {
            return None;
        }
        // Exact zero interval: the four directed products are all zero.
        if b == [0, 0] || self.0.iter().all(|x| x.sign() == Ordering::Equal) {
            return Self::from_float(0.);
        }
        // Both coefficient endpoints must be strictly same-sign and ordered;
        // otherwise keep the existing four-corner path (including zero-touch,
        // zero-straddle, reversed research intervals).
        if b[0] <= b[1] && self.0[0].cmp(&self.0[1]).is_le() {
            if b[0] > 0 {
                return self.mul_positive_extrema(b);
            }
            if b[1] < 0 {
                return Some(self.mul_positive_extrema([-b[1], -b[0]])?.neg());
            }
        }
        self.mul_direct(b)
    }
    fn mul_positive_extrema(self, b: [i128; 2]) -> Option<Self> {
        debug_assert!(0 < b[0] && b[0] <= b[1] && b[1] <= S);
        let [l, h] = self.0;
        // Positive multiplier: choose exact mathematical extrema before
        // outward rounding. Omitted products cannot overflow grid since |b|<=1.
        let (cl, ch) = if l.sign() != Ordering::Less {
            (b[0], b[1])
        } else if h.sign() != Ordering::Greater {
            (b[1], b[0])
        } else {
            (b[1], b[1])
        };
        let [low, _] = l.mul_coeff_bounds(cl)?;
        let [_, high] = h.mul_coeff_bounds(ch)?;
        Some(Self([low, high]))
    }
    fn mul_direct(self, b: [i128; 2]) -> Option<Self> {
        let mut lo: Option<Grid> = None;
        let mut hi: Option<Grid> = None;
        for a in self.0 {
            for v in b {
                let [l, h] = a.mul_coeff_bounds(v)?;
                if lo.is_none_or(|x| l.cmp(&x).is_lt()) {
                    lo = Some(l);
                }
                if hi.is_none_or(|x| h.cmp(&x).is_gt()) {
                    hi = Some(h);
                }
            }
        }
        Some(Self([lo?, hi?]))
    }
}
impl C {
    fn add(self, b: Self) -> Option<Self> {
        let Self([a0, a1]) = self;
        let Self([b0, b1]) = b;
        Some(Self([a0.add(b0)?, a1.add(b1)?]))
    }
    fn neg(self) -> Self {
        Self(self.0.map(I::neg))
    }
    fn mul(self, w: Root) -> Option<Self> {
        // Exact unit roots only. Signed endpoint permutation is identical
        // to directed products by 0 and ±1, including canonical grid zero.
        if w == [[S, S], [0, 0]] {
            return Some(self);
        }
        if w == [[0, 0], [S, S]] {
            let Self([a, b]) = self;
            return Some(Self([b.neg(), a]));
        }
        if w == [[-S, -S], [0, 0]] {
            return Some(self.neg());
        }
        if w == [[0, 0], [-S, -S]] {
            let Self([a, b]) = self;
            return Some(Self([b, a.neg()]));
        }
        let Self([a, b]) = self;
        let [c, d] = w;
        Some(Self([
            a.mul(c)?.add(b.mul(d)?.neg())?,
            a.mul(d)?.add(b.mul(c)?)?,
        ]))
    }
}
fn round(g: Grid, count: u64) -> Option<f64> {
    let mut bound = [0u64; W];
    add_product(&mut bound, 2125, ((1u128 << 53) - 1) * u128::from(count));
    if g.words.iter().rev().cmp(bound.iter().rev()).is_gt() {
        return None;
    }
    let mut b = Bins::<W>::default();
    *b.side(g.neg) = g.words;
    b.rounded(count, 80).ok()
}
fn finish(a: I, count: u64, zero: bool) -> Option<f64> {
    let [lo, hi] = a.0;
    if lo.cmp(&hi).is_gt() {
        return None;
    }
    if zero {
        return (lo.sign() != Ordering::Greater && hi.sign() != Ordering::Less).then_some(0.);
    }
    let lo_sign = lo.sign();
    if lo_sign == Ordering::Equal || lo_sign != hi.sign() {
        return None;
    }
    let a = round(lo, count)?;
    let b = round(hi, count)?;
    (a != 0. && a.to_bits() == b.to_bits()).then_some(a)
}
fn cost(n: usize) -> Option<u64> {
    if n == 0 || n > 1024 || !n.is_power_of_two() {
        return None;
    }
    let butterfly = (n as u64 / 2).checked_mul(u64::from(n.trailing_zeros()))?;
    group_cost(n)?
        .checked_add(butterfly.checked_mul(24576)?)?
        .checked_add((n as u64).checked_mul(4096)?)?
        .checked_add(262144)
}
fn memory(n: usize) -> Option<usize> {
    // Stage allocation + full frozen table + boolean flags + result + explicit
    // 64KiB fixed scratch envelope. Actual peak RSS is not claimed.
    n.checked_mul(
        std::mem::size_of::<C>()
            + std::mem::size_of::<[bool; 2]>()
            + std::mem::size_of::<(f64, f64)>()
            + 3 * std::mem::size_of::<f64>(),
    )?
    .checked_add(1024 * std::mem::size_of::<Root>())?
    .checked_add(65536)
}
fn fft(re: &[f64], im: &[f64], inv: bool, work: &mut u64) -> Option<(Vec<f64>, Vec<f64>)> {
    let n = re.len();
    if im.len() != n {
        return None;
    }
    let total = cost(n)?;
    if memory(n)? > 4 * 1024 * 1024 {
        return None;
    }
    *work = work.checked_sub(total)?;
    let mut proof_cost = group_cost(n)?;
    let zeros = grouped_flags(re, im, inv, &mut proof_cost)?;
    debug_assert_eq!(proof_cost, 0);
    let roots = &roots::ROOTS;
    let mut a = Vec::with_capacity(n);
    let shift = n.trailing_zeros();
    // Initially allocate only one stage; bit reversal in-place.
    for (&r, &i) in re.iter().zip(im) {
        a.push(C([I::from_float(r)?, I::from_float(i)?]));
    }
    if n > 1 {
        for j in 0..n {
            let k = j.reverse_bits() >> (usize::BITS - shift);
            if k > j {
                a.swap(j, k);
            }
        }
    }
    let mut m = 2;
    while m <= n {
        for start in (0..n).step_by(m) {
            for j in 0..m / 2 {
                let h = j * (1024 / m);
                let w = roots[if inv { h } else { (1024 - h) % 1024 }];
                let u = a[start + j];
                let t = a[start + j + m / 2].mul(w)?;
                a[start + j] = u.add(t)?;
                a[start + j + m / 2] = u.add(t.neg())?;
            }
        }
        m *= 2;
    }
    let count = if inv { n as u64 } else { 1 };
    // Preallocate the two final planes directly. Both values are certified
    // in the same order as before; neither plane escapes on a refusal.
    let mut re_out = Vec::with_capacity(n);
    let mut im_out = Vec::with_capacity(n);
    for (C([r, i]), [zr, zi]) in a.into_iter().zip(zeros) {
        let re = finish(r, count, zr)?;
        let im = finish(i, count, zi)?;
        re_out.push(re);
        im_out.push(im);
    }
    Some((re_out, im_out))
}

// Script parser reserves this deterministic logical work before any kernel
// output or imaginary-plane allocation. Shape and memory cap are checked here.
pub(crate) fn script_cost(a: &Numeric) -> Result<u64> {
    let (r, c) = a.dims();
    if r != 1 && c != 1 {
        return Err("fft requires one finite row or column vector".into());
    }
    let n = r.checked_mul(c).ok_or("fft shape overflow")?;
    let charge = cost(n).ok_or("fft length must be a power of two in 1..1024")?;
    if memory(n).ok_or("fft allocation bound")? > 4 * 1024 * 1024 {
        return Err("fft temporary memory limit".into());
    }
    Ok(charge)
}
pub(crate) fn transform(a: Numeric, inv: bool) -> Result<Numeric> {
    let mut reserved = script_cost(&a)?;
    let (r, c) = a.dims();
    let zeros;
    let im = if let Some(m) = a.imaginary() {
        m.values()
    } else {
        zeros = vec![0.; r * c];
        &zeros
    };
    let (re, im) = fft(a.real().values(), im, inv, &mut reserved)
        .ok_or("fft cannot certify every finite nonzero component or exact zero")?;
    debug_assert_eq!(reserved, 0);
    Numeric::complex(Matrix::new(r, c, re)?, Matrix::new(r, c, im)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_twiddle_certificate_members_match() {
        let mut s = String::new();
        use std::fmt::Write;
        for (k, r) in roots::ROOTS.iter().enumerate() {
            writeln!(s, "{k}\t{}\t{}\t{}\t{}", r[0][0], r[0][1], r[1][0], r[1][1]).unwrap();
        }
        assert_eq!(
            crate::content_digest::sha256(s.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "f5f5c57acbef40600bfc7132c227d1698c0a7201816a207a36dfc67b787aae30"
        );
    }
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;
    fn read(s: &str) -> Grid {
        let (neg, s) = if let Some(x) = s.strip_prefix('-') {
            (true, x)
        } else {
            (false, s)
        };
        let mut words = [0; W];
        let mut end = s.len();
        let mut i = 0;
        while end > 0 {
            let start = end.saturating_sub(16);
            words[i] = u64::from_str_radix(&s[start..end], 16).unwrap();
            end = start;
            i += 1;
        }
        Grid {
            neg: neg && words.iter().any(|&x| x != 0),
            words,
        }
    }
    fn old_interval(a: I, b: [i128; 2]) -> Option<I> {
        let mut lo: Option<Grid> = None;
        let mut hi: Option<Grid> = None;
        for a in a.0 {
            for v in b {
                let l = a.mul_coeff(v, false)?;
                let h = a.mul_coeff(v, true)?;
                if lo.is_none_or(|x| l.cmp(&x).is_lt()) {
                    lo = Some(l);
                }
                if hi.is_none_or(|x| h.cmp(&x).is_gt()) {
                    hi = Some(h);
                }
            }
        }
        Some(I([lo?, hi?]))
    }
    fn old_mul(z: C, w: Root) -> Option<C> {
        let [a, b] = z.0;
        let [c, d] = w;
        Some(C([
            old_interval(a, c)?.add(old_interval(b, d)?.neg())?,
            old_interval(a, d)?.add(old_interval(b, c)?)?,
        ]))
    }
    #[test]
    fn exact_axis_fixture_and_generic_endpoint_equivalence() {
        let mut n = 0;
        for line in include_str!("../validation/fft-shortcuts/axis.tsv").lines() {
            let f = line.split('\t').collect::<Vec<_>>();
            let p = f[0].parse::<usize>().unwrap();
            let z = C([I([read(f[1]), read(f[2])]), I([read(f[3]), read(f[4])])]);
            let expected = C([I([read(f[5]), read(f[6])]), I([read(f[7]), read(f[8])])]);
            let w = roots::ROOTS[p * 256];
            assert_eq!(z.mul(w), Some(expected), "axis {n}");
            assert_eq!(z.mul(w), old_mul(z, w), "old axis {n}");
            n += 1;
        }
        assert_eq!(n, 384);
        // All frozen root phases, including non-axis with zero and wide
        // intervals. Old generic path can refuse on out-of-range endpoints.
        let zero = I::from_float(0.).unwrap();
        let huge = I([read("-ffffffffffffffff"), read("ffffffffffffffff")]);
        let max = I([
            Grid::from_float(-f64::MAX).unwrap(),
            Grid::from_float(f64::MAX).unwrap(),
        ]);
        for w in roots::ROOTS {
            for z in [
                C([zero, zero]),
                C([zero, max]),
                C([max, zero]),
                C([huge, max]),
            ] {
                assert_eq!(z.mul(w), old_mul(z, w));
            }
        }
        assert!(zero.mul([S + 1, S + 1]).is_none());
        assert_eq!(zero.mul([S + 1, S + 1]), zero.mul_direct([S + 1, S + 1]));
    }
    #[test]
    fn paired_magnitude_directed_endpoint_equivalence() {
        let mut count = 0;
        let mut rejected = 0;
        for line in include_str!("../validation/fft-paired-bounds/pairs.tsv").lines() {
            let f = line.split('\t').collect::<Vec<_>>();
            let a = read(f[0]);
            let c = f[1].parse::<i128>().unwrap();
            let pair = a.mul_coeff_bounds(c);
            let old = a
                .mul_coeff(c, false)
                .zip(a.mul_coeff(c, true))
                .map(|(l, h)| [l, h]);
            assert_eq!(pair, old, "old directed case {count}");
            if f[2] == "ERR" {
                assert!(pair.is_none(), "case {count}");
                rejected += 1;
            } else {
                let e = f[2].split(',').map(read).collect::<Vec<_>>();
                assert_eq!(pair, Some([e[0], e[1]]), "case {count}");
            }
            count += 1;
        }
        assert_eq!((count, rejected), (463, 44));
    }
    #[test]
    fn signed_extrema_frozen_four_corner_equivalence() {
        let mut count = 0;
        let mut rejected = 0;
        for line in include_str!("../validation/fft-signed-extrema/extrema.tsv").lines() {
            let f = line.split('\t').collect::<Vec<_>>();
            let a = I([read(f[0]), read(f[1])]);
            let b = [f[2].parse::<i128>().unwrap(), f[3].parse::<i128>().unwrap()];
            let got = a.mul(b);
            assert_eq!(got, old_interval(a, b), "old four directed case {count}");
            assert_eq!(got, a.mul_direct(b), "old paired four corner case {count}");
            if f[4] == "ERR" {
                assert!(got.is_none());
                rejected += 1;
            } else {
                let e = f[4].split(',').map(read).collect::<Vec<_>>();
                assert_eq!(
                    got,
                    Some(I([e[0], e[1]])),
                    "independent integer case {count}"
                );
            }
            count += 1;
        }
        assert_eq!((count, rejected), (1665, 90));
        let mut axes = 0;
        let mut nonaxis = 0;
        for (k, w) in roots::ROOTS.iter().enumerate() {
            if k % 256 == 0 {
                axes += 1;
                continue;
            }
            for b in w {
                assert!(
                    (-S..=S).contains(&b[0])
                        && (-S..=S).contains(&b[1])
                        && b[0] <= b[1]
                        && (b[0] > 0 || b[1] < 0),
                    "root {k}"
                );
            }
            nonaxis += 1;
        }
        assert_eq!((axes, nonaxis), (4, 1020));
    }
    #[test]
    fn owned_grid_addition_independent_integer_edges() {
        let mut n = 0;
        for line in include_str!("../validation/fft-copy-avoidance/addition.tsv").lines() {
            let f = line.split('\t').collect::<Vec<_>>();
            let a = read(f[0]);
            let b = read(f[1]);
            let got = a.add(b);
            if f[2] == "ERR" {
                assert!(got.is_none(), "case {n}");
            } else {
                assert_eq!(got, Some(read(f[2])), "case {n}");
            }
            n += 1;
        }
        assert_eq!(n, 272);
    }
}
