//! Mixed-range operations and an exact componentwise residual acceptance gate.
use super::{Entry, R, Refusal, normal, tick};
use crate::portable_float::PortableFloat;

// For two normal binary64 factors with exponents >= -459, every exact
// product is a multiple of 2^(2*(-459-52)) = 2^-1022. The largest
// possible magnitude is <= 2^500. Adding a checked third operand can
// therefore never turn a nonzero exact FMA result into signed zero.
const FLOOR: i32 = (f64::MIN_EXP - 1) / 2 + (f64::MANTISSA_DIGITS as i32 - 1);
const MIN: f64 = f64::from_bits(((1023 + FLOOR) as u64) << 52);
const MAX: f64 = f64::from_bits((1273u64) << 52);
pub(crate) fn machine(v: f64) -> R<f64> {
    if v == 0.0 || (MIN..=MAX).contains(&v.abs()) {
        Ok(v)
    } else {
        Err(Refusal::Range)
    }
}
fn exponent(v: f64) -> i32 {
    ((v.to_bits() >> 52) & 2047) as i32 - 1023
}
#[derive(Clone, Copy)]
pub(crate) struct Mode(pub bool);
impl Mode {
    // No nonzero result may silently become zero or a subnormal.
    // The upper range guard remains independent of representability.
    fn result(self, v: f64, exact_zero: bool, boundary: bool) -> R<f64> {
        if !self.0 {
            return normal(v);
        }
        if (v == 0.0 && exact_zero)
            || (v.is_normal() && v.abs() <= MAX && (v.abs() != f64::MIN_POSITIVE || boundary))
        {
            Ok(v)
        } else {
            Err(Refusal::Range)
        }
    }
    pub(crate) fn fma(self, a: f64, b: f64, c: f64) -> R<f64> {
        let v = a.fused_add(b, c);
        if !self.0 {
            return normal(v);
        }
        // FMA rounds the *entire* expression once, even when the standalone
        // product would underflow. At a zero output, distinguish true
        // cancellation from rounding by comparing exact signed dyadic terms.
        if v == 0.0 {
            let exact = if a == 0.0 || b == 0.0 {
                c == 0.0
            } else if c == 0.0 {
                false
            } else {
                (a.is_sign_negative() ^ b.is_sign_negative()) != c.is_sign_negative()
                    && same_product(a, b, c)
            };
            return self.result(v, exact, false);
        }
        // If a value rounds onto the normal/subnormal boundary, accept only
        // if its exact lattice step excludes values strictly between 0 and 2^-1022.
        let safe_boundary = v.abs() != f64::MIN_POSITIVE
            || ((a == 0.0 || b == 0.0 || unit(a) + unit(b) >= -1022)
                && (c == 0.0 || unit(c) >= -1022));
        self.result(v, false, safe_boundary)
    }
    pub(crate) fn div(self, a: f64, b: f64) -> R<f64> {
        if b == 0.0 {
            return Err(Refusal::Range);
        }
        let v = a / b;
        if !self.0 {
            return normal(v);
        }
        let safe_boundary = v.abs() != f64::MIN_POSITIVE || same_product(v, b, a);
        self.result(v, a == 0.0, safe_boundary)
    }
}
fn odd(a: f64) -> (u128, i32) {
    let (p, e) = parts(a);
    if p == 0 {
        return (0, 0);
    }
    let z = p.trailing_zeros();
    (p >> z, e + z as i32)
}
fn unit(a: f64) -> i32 {
    odd(a).1
}
fn same_product(a: f64, b: f64, c: f64) -> bool {
    let (ma, ea) = odd(a);
    let (mb, eb) = odd(b);
    let (mc, ec) = odd(c);
    ma * mb == mc && ea + eb == ec
}
// All finite binary64 numbers are multiples of 2^-1074. A 43-limb
// accumulator at 2^-2148 covers every possible product in our upper range.
const BASE: i32 = -2148;
const LIMBS: usize = 43;
#[derive(Clone)]
struct UInt([u64; LIMBS]);
impl Default for UInt {
    fn default() -> Self {
        Self([0; LIMBS])
    }
}
impl UInt {
    fn word(&mut self, mut k: usize, mut v: u64) -> R<()> {
        while v != 0 {
            let x = self.0.get_mut(k).ok_or(Refusal::Range)?;
            let (a, c) = x.overflowing_add(v);
            *x = a;
            v = c as u64;
            k += 1;
        }
        Ok(())
    }
    fn dyadic(&mut self, p: u128, e: i32) -> R<()> {
        if p == 0 {
            return Ok(());
        }
        let off = usize::try_from(e - BASE).map_err(|_| Refusal::Range)?;
        let k = off / 64;
        let s = off % 64;
        for (i, v) in [p as u64, (p >> 64) as u64].into_iter().enumerate() {
            self.word(k + i, v << s)?;
            if s != 0 {
                self.word(k + i + 1, v >> (64 - s))?;
            }
        }
        Ok(())
    }
    fn cmp(&self, b: &Self) -> std::cmp::Ordering {
        self.0.iter().rev().cmp(b.0.iter().rev())
    }
    fn difference(&self, b: &Self) -> Self {
        use std::cmp::Ordering::Less;
        let (a, b) = if self.cmp(b) == Less {
            (b, self)
        } else {
            (self, b)
        };
        let mut out = Self::default();
        let mut borrow = false;
        for i in 0..LIMBS {
            let (x, s) = a.0[i].overflowing_sub(b.0[i]);
            let (y, t) = x.overflowing_sub(borrow as u64);
            out.0[i] = y;
            borrow = s || t;
        }
        debug_assert!(!borrow);
        out
    }
    fn plus(&mut self, b: &Self) -> R<()> {
        for (i, v) in b.0.iter().enumerate() {
            self.word(i, *v)?;
        }
        Ok(())
    }
    fn times(&mut self, num: u64) -> R<()> {
        let mut carry = 0u128;
        for v in &mut self.0 {
            let p = *v as u128 * num as u128 + carry;
            *v = p as u64;
            carry = p >> 64;
        }
        if carry != 0 {
            Err(Refusal::Range)
        } else {
            Ok(())
        }
    }
}
// Inputs to the exact gate are original normal values, signed zero included.
fn parts(a: f64) -> (u128, i32) {
    if a == 0.0 {
        (0, 0)
    } else {
        (
            ((1u64 << 52) | (a.to_bits() & ((1u64 << 52) - 1))) as u128,
            exponent(a) - 52,
        )
    }
}
#[derive(Clone, Default)]
struct ExactRow {
    pos: UInt,
    neg: UInt,
}
impl ExactRow {
    fn term(&mut self, a: f64, b: f64) -> R<()> {
        let (p, x) = parts(a);
        let (q, y) = parts(b);
        if a.is_sign_negative() == b.is_sign_negative() {
            self.pos.dyadic(p * q, x + y)
        } else {
            self.neg.dyadic(p * q, x + y)
        }
    }
    fn accepts(self) -> R<bool> {
        let mut err = self.pos.difference(&self.neg);
        err.times(1_000_000_000_000)?;
        let mut den = self.pos;
        den.plus(&self.neg)?;
        Ok(err.cmp(&den) != std::cmp::Ordering::Greater)
    }
}
pub(crate) fn certify(
    entries: &[Entry],
    b: &[f64],
    x: &[f64],
    work: &mut usize,
    limit: usize,
) -> R<()> {
    let mut rows = vec![ExactRow::default(); b.len()];
    for (i, &v) in b.iter().enumerate() {
        tick(work, limit)?;
        rows[i].term(-v, 1.)?;
    }
    for &(i, j, v) in entries {
        tick(work, limit)?;
        rows[i].term(v, x[j])?;
    }
    for r in rows {
        tick(work, limit)?;
        if !r.accepts()? {
            return Err(Refusal::Residual);
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_cancellation_keeps_low_term() {
        let mut row = ExactRow::default();
        row.term(1., 1.).unwrap();
        row.term(MIN, MIN).unwrap();
        row.term(-1., 1.).unwrap();
        let residual = row.pos.difference(&row.neg);
        // MIN*MIN = 2^-918.
        let bit = (-918 - BASE) as usize;
        assert_eq!(residual.0[bit / 64], 1 << (bit % 64));
        assert_eq!(residual.0.iter().map(|v| v.count_ones()).sum::<u32>(), 1);
        assert!(row.accepts().unwrap());
    }
    #[test]
    fn exact_gate_rejects_wrong_solution() {
        assert_eq!(
            certify(&[(0, 0, MIN)], &[MIN], &[0.], &mut 0, 100),
            Err(Refusal::Residual)
        );
    }
    #[test]
    fn no_underflow_or_silent_clipping() {
        let min_step = f64::from_bits(MIN.to_bits() + 1);
        let m = Mode(true);
        assert_eq!(m.fma(min_step, 1., -MIN), Ok(2f64.powi(-511)));
        assert_eq!(m.fma(MIN, 1., -MIN), Ok(0.));
        assert_eq!(m.div(MIN, MAX), Ok(2f64.powi(-709)));
        assert_eq!(m.fma(MAX, MAX, 0.), Err(Refusal::Range));
    }
    #[test]
    fn representational_edges() {
        let m = Mode(true);
        let tiny = f64::MIN_POSITIVE;
        assert_eq!(m.div(tiny, 2.), Err(Refusal::Range));
        assert_eq!(m.div(tiny, MAX), Err(Refusal::Range));
        assert_eq!(m.div(tiny, 1.), Ok(tiny));
        assert_eq!(m.fma(tiny, tiny, 0.), Err(Refusal::Range));
        assert_eq!(m.fma(tiny, 0.5, 0.), Err(Refusal::Range));
        assert_eq!(m.fma(tiny, 1., -tiny), Ok(0.));
        assert_eq!(
            m.fma(f64::from_bits(tiny.to_bits() + 1), 1., -tiny),
            Err(Refusal::Range)
        );
        assert_eq!(m.fma(tiny, -tiny, tiny), Err(Refusal::Range));
        assert_eq!(m.fma(tiny, tiny, 1.), Ok(1.));
        assert_eq!(m.fma(tiny, 1., 0.), Ok(tiny));
        let mut row = ExactRow::default();
        row.term(1., 1.).unwrap();
        row.term(tiny, tiny).unwrap();
        row.term(-1., 1.).unwrap();
        let d = row.pos.difference(&row.neg);
        let bit = (-2044 - BASE) as usize;
        assert_eq!(d.0[bit / 64], 1 << (bit % 64));
    }
}
