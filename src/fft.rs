//! Bounded radix-2 interval transform: exact endpoint arithmetic, no fallback.
mod grid;
mod roots;
mod zero;
use crate::dyadic::{Bins, add_product};
use crate::{Matrix, Numeric, Result};
use grid::{Grid, W};
use std::cmp::Ordering;
use zero::{group_cost, grouped_flags};
#[derive(Clone, Copy)]
struct I([Grid; 2]);
#[derive(Clone, Copy)]
struct C([I; 2]);
type Root = [[i128; 2]; 2];
impl I {
    fn from_float(x: f64) -> Option<Self> {
        let g = Grid::from_float(x)?;
        Some(Self([g; 2]))
    }
    fn add(self, b: Self) -> Option<Self> {
        Some(Self([self.0[0].add(b.0[0])?, self.0[1].add(b.0[1])?]))
    }
    fn neg(self) -> Self {
        Self([self.0[1].minus(), self.0[0].minus()])
    }
    fn mul(self, b: [i128; 2]) -> Option<Self> {
        let mut lo: Option<Grid> = None;
        let mut hi: Option<Grid> = None;
        for a in self.0 {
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
        Some(Self([lo?, hi?]))
    }
}
impl C {
    fn add(self, b: Self) -> Option<Self> {
        Some(Self([self.0[0].add(b.0[0])?, self.0[1].add(b.0[1])?]))
    }
    fn neg(self) -> Self {
        Self(self.0.map(I::neg))
    }
    fn mul(self, w: Root) -> Option<Self> {
        let [a, b] = self.0;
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
    if lo.sign() == Ordering::Equal || lo.sign() != hi.sign() {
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
fn fft(re: &[f64], im: &[f64], inv: bool, work: &mut u64) -> Option<Vec<(f64, f64)>> {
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
    let mut out = Vec::with_capacity(n);
    for (x, z) in a.into_iter().zip(zeros) {
        out.push((finish(x.0[0], count, z[0])?, finish(x.0[1], count, z[1])?));
    }
    Some(out)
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
    let output = fft(a.real().values(), im, inv, &mut reserved)
        .ok_or("fft cannot certify every finite nonzero component or exact zero")?;
    debug_assert_eq!(reserved, 0);
    let (re, im): (Vec<_>, Vec<_>) = output.into_iter().unzip();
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
