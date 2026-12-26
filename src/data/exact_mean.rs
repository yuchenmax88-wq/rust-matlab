//! Bounded exact helpers specific to observed-data integration and spread.
use crate::dyadic::{Bins, ExactSum, RoundingError, add_product, parts};

#[derive(Default)]
pub(super) struct Trapezoids {
    bins: Bins<67>,
    peak_word: usize,
}
impl Trapezoids {
    fn add_half_product(&mut self, x: f64, y: f64) {
        let (nx, mx, ex) = parts(x);
        let (ny, my, ey) = parts(y);
        let v = u128::from(mx) * u128::from(my);
        let shift = ex + ey;
        self.peak_word = self
            .peak_word
            .max(add_product(self.bins.side(nx != ny), shift, v));
    }
    fn add_pair(&mut self, hi: f64, lo: f64, y0: f64, y1: f64) {
        self.add_half_product(hi, y0);
        self.add_half_product(hi, y1);
        if lo != 0. {
            self.add_half_product(lo, y0);
            self.add_half_product(lo, y1);
        }
    }
    fn bounded_prefix(&self) -> bool {
        // Below 2^1023 neither separate magnitude can cause an infinite net.
        // Never reject on absolute accumulation alone: signed tails may cancel.
        const TOP: usize = 1023 + 2149;
        self.bins.separate_below(self.peak_word, TOP)
            || !matches!(self.area(), Err(RoundingError::AboveRange))
    }
    pub(super) fn push(&mut self, t0: f64, t1: f64, y0: f64, y1: f64, dt: f64) -> bool {
        // FastTwoSum with the larger magnitude first recovers exactly the
        // low part of the already finite signed time difference. Multiplying
        // the two endpoint values separately avoids a rounded midpoint.
        let (large, small) = if t1.abs() >= t0.abs() {
            (t1, -t0)
        } else {
            (-t0, t1)
        };
        let tail = small - (dt - large);
        // The exact interval magnitude is <= exact_dt * max(|y0|,|y1|).
        // For finite rounded dt>0, exact_dt <= 2*dt. For each nonzero
        // finite x, |x| < 2^(e(x)+1), using -1022 for subnormals. Hence a
        // sum of exponents <=1020 puts this area strictly below 2^1023;
        // only the rest need an independent exact per-interval range check.
        let exp = |x: f64| ((x.to_bits() >> 52) & 0x7ff).max(1) as i32 - 1023;
        if exp(dt) + exp(y0).max(exp(y1)) > 1020 {
            let mut single = Self::default();
            single.add_pair(dt, tail, y0, y1);
            if !single.bounded_prefix() {
                return false;
            }
        }
        self.add_pair(dt, tail, y0, y1);
        self.bounded_prefix()
    }
    pub(super) fn area(&self) -> Result<f64, RoundingError> {
        self.bins.rounded(1, 1075)
    }
}

// A possibly late large sample may put the centered-squares bound exactly
// at its limit. Raw squares of earlier samples cannot then be reconstructed
// from a rounded variance or from sum alone. Store just the unsigned grid.
pub(super) struct SquareSum([u64; 67]);
impl Default for SquareSum {
    fn default() -> Self {
        Self([0; 67])
    }
}
impl SquareSum {
    pub(super) fn push(&mut self, x: f64) {
        let (_, m, e) = parts(x);
        add_product(&mut self.0, 2 * e, u128::from(m) * u128::from(m));
    }
    // n*sum(x²) <= sum(x)² + n*MAX is exactly M2 <= binary64::MAX.
    // The sums use the 2^-2148 grid. Even u64::MAX inputs fit in 68
    // words after this extra count multiplication or after squaring sum.
    pub(super) fn centered_fits(&self, sum: &ExactSum, n: u64) -> bool {
        let mut lhs = [0u64; 68];
        let mut carry = 0u128;
        for (dest, &q) in lhs.iter_mut().zip(&self.0) {
            let v = u128::from(q) * u128::from(n) + carry;
            *dest = v as u64;
            carry = v >> 64;
        }
        lhs[67] = carry as u64;
        let mut rhs = [0u64; 68];
        // MAX is (2^53-1)*2^971, which shifts 3119 places on this grid.
        add_product(&mut rhs, 3119, u128::from(n) * ((1u128 << 53) - 1));
        let m = sum.magnitude();
        for (i, &a) in m.iter().enumerate().filter(|(_, a)| **a != 0) {
            for (j, &b) in m.iter().enumerate().filter(|(_, b)| **b != 0) {
                add_product(&mut rhs, (i + j) * 64, u128::from(a) * u128::from(b));
            }
        }
        lhs.iter().rev().cmp(rhs.iter().rev()).is_le()
    }
}
