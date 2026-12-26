//! Comparison always uses the independently supplied reference for relative scaling.
use crate::Result;

/// Decode a waveform/reference scalar without silently accepting a nonzero
/// decimal as zero. Ordinary legacy editing/inspection retains its own policy.
pub fn finite_decimal(word: &str) -> Result<f64> {
    let value = crate::number(word)?;
    // Parsing may round a nonzero decimal all the way to 0. This must not
    // turn an external reference into a perfect match or erase a tolerance.
    if value == 0.
        && word
            .bytes()
            .take_while(|b| !matches!(b, b'e' | b'E'))
            .any(|b| matches!(b, b'1'..=b'9'))
    {
        return Err(format!(
            "number underflow: nonzero value rounds to zero: {word}"
        ));
    }
    Ok(value)
}

#[derive(Clone, Copy, Debug)]
pub struct Tolerance {
    abs: f64,
    rel: f64,
}
#[derive(Debug)]
pub struct Metrics {
    pub max_abs: f64,
    pub rms: f64,
    pub worst: usize,
    pub failures: usize,
    pub first_failure: Option<usize>,
}
impl Tolerance {
    pub fn new(abs: f64, rel: f64) -> Result<Self> {
        if [abs, rel].iter().any(|x| !x.is_finite() || *x < 0.) {
            return Err("tolerances must be finite and nonnegative".into());
        }
        Ok(Self { abs, rel })
    }
    pub fn passes(self, actual: f64, reference: f64) -> bool {
        if !actual.is_finite() || !reference.is_finite() {
            return false;
        }
        if actual == reference {
            return true;
        }
        // Outward-rounded enclosures filter easy cases without allocating or
        // doing exact arithmetic per ordinary waveform sample. A rounded-up
        // relative product must never turn a smaller exact bound into a pass.
        let delta = (actual - reference).abs();
        let product = self.rel * reference.abs();
        let limit = self.abs + product;
        // For finite nonnegative rounded values, bit order is numeric
        // order. The two nonnegative bound operations together perturb
        // limit by at most one maximum adjacent spacing, even at a power
        // of two (at most two predecessor steps). Delta has one rounding.
        // Eight representable steps leave conservative separation.
        if delta.is_finite() && limit.is_finite() {
            let d = delta.to_bits();
            let l = limit.to_bits();
            if d < l && l - d >= 8 {
                return true;
            }
            if l < d && d - l >= 8 {
                return false;
            }
        }
        let lower = (self.abs + product.next_down().max(0.)).next_down().max(0.);
        let upper = (self.abs + product.next_up()).next_up();
        if delta.next_up() <= lower {
            return true;
        }
        if delta.next_down().max(0.) > upper {
            return false;
        }
        exact_pass(actual, reference, self.abs, self.rel)
    }
    pub fn compare(self, actual: &[f64], reference: &[f64]) -> Result<Metrics> {
        if actual.is_empty() || actual.len() != reference.len() {
            return Err("need equal nonempty samples".into());
        }
        let mut m = Metrics {
            max_abs: 0.,
            rms: 0.,
            worst: 0,
            failures: 0,
            first_failure: None,
        };
        let mut sum = 0.;
        for (i, (&a, &b)) in actual.iter().zip(reference).enumerate() {
            let err = (a - b).abs();
            if !err.is_finite() {
                return Err(format!("nonfinite error at sample {i}"));
            }
            if err > m.max_abs {
                sum = sum * (m.max_abs / err).powi(2) + 1.;
                m.max_abs = err;
                m.worst = i;
            } else if err != 0. {
                sum += (err / m.max_abs).powi(2)
            }
            if !self.passes(a, b) {
                m.failures += 1;
                m.first_failure.get_or_insert(i);
            }
        }
        m.rms = m.max_abs * (sum / actual.len() as f64).sqrt();
        Ok(m)
    }
}
// Exact binary64 comparison only for ambiguous enclosures. All finite input
// floats are integer significands times powers of two. The smallest product
// of two nonzero binary64 values has exponent -2148 and even the largest
// product occupies fewer than 4196 bits on that grid. The positive sums below
// have at most three terms. Fixed 67 limbs suffice, with no dynamic allocation.
const EXACT_BASE: i32 = -2148;
struct Exact([u64; 67]);

fn magnitude_parts(value: f64) -> (u64, i32) {
    let bits = value.to_bits() & 0x7fff_ffff_ffff_ffff;
    let exp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if exp == 0 {
        (frac, -1074)
    } else {
        (frac | (1u64 << 52), exp - 1023 - 52)
    }
}

impl Exact {
    fn new() -> Self {
        Self([0; 67])
    }
    fn add_word(&mut self, mut pos: usize, mut word: u64) {
        while word != 0 {
            let (next, carry) = self.0[pos].overflowing_add(word);
            self.0[pos] = next;
            pos += 1;
            word = u64::from(carry);
        }
    }
    fn add_product(&mut self, a: f64, b: f64) {
        let (ma, ea) = magnitude_parts(a);
        let (mb, eb) = magnitude_parts(b);
        let product = u128::from(ma) * u128::from(mb);
        if product == 0 {
            return;
        }
        let shift = (ea + eb - EXACT_BASE) as usize;
        let index = shift / 64;
        let rem = shift % 64;
        for (i, part) in [product as u64, (product >> 64) as u64]
            .into_iter()
            .enumerate()
        {
            self.add_word(index + i, part << rem);
            if rem != 0 {
                self.add_word(index + i + 1, part >> (64 - rem));
            }
        }
    }
}

fn exact_pass(actual: f64, reference: f64, abs: f64, rel: f64) -> bool {
    // Avoid signed cancellation: if signs agree, move the subtracted
    // magnitude to the allowed side. Otherwise add the two magnitudes.
    let (a, b) = (actual.abs(), reference.abs());
    let mut left = Exact::new();
    let mut right = Exact::new();
    right.add_product(abs, 1.);
    right.add_product(rel, b);
    if actual.is_sign_negative() == reference.is_sign_negative() {
        left.add_product(a.max(b), 1.);
        right.add_product(a.min(b), 1.);
    } else {
        left.add_product(a, 1.);
        left.add_product(b, 1.);
    }
    left.0.iter().rev().cmp(right.0.iter().rev()).is_le()
}

pub fn observed_order(coarse: f64, fine: f64, step_ratio: f64) -> Result<f64> {
    if [coarse, fine, step_ratio]
        .iter()
        .any(|v| *v <= 0. || !v.is_finite())
        || step_ratio <= 1.
    {
        return Err("positive errors and step ratio > 1 required".into());
    }
    Ok((coarse.ln() - fine.ln()) / step_ratio.ln())
}

#[cfg(test)]
mod exact_tolerance_tests {
    use super::{Tolerance, exact_pass};

    #[test]
    fn rounded_relative_product_cannot_accept_a_distinct_sample() {
        let m = f64::from_bits(1);
        for r in [0.5, 0.75, 1.0_f64.next_down()] {
            assert!(!Tolerance::new(0., r).unwrap().passes(0., m));
            assert!(!Tolerance::new(0., r).unwrap().passes(2. * m, m));
        }
        assert!(Tolerance::new(0., 1.).unwrap().passes(0., m));
        assert!(Tolerance::new(m, 0.).unwrap().passes(0., m));
    }

    #[test]
    fn exact_sums_and_products_cover_overflow_and_signs() {
        let x = f64::MAX;
        assert!(exact_pass(x, -x, 0., 2.));
        assert!(!exact_pass(x, -x, 0., 2.0_f64.next_down()));
        assert!(exact_pass(x, -x, x, 1.));
        assert!(!exact_pass(x, -x, x.next_down(), 1.));
        assert!(Tolerance::new(x, 1.).unwrap().passes(x, -x));
        assert!(!Tolerance::new(x.next_down(), 1.).unwrap().passes(x, -x));
        assert!(
            !Tolerance::new(0., 0.)
                .unwrap()
                .passes(-f64::from_bits(1), 0.)
        );
    }
}
