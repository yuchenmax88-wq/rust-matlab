//! Bounded exact helpers specific to observed-data integration and spread.
use crate::dyadic::{ExactSum, add_product, parts};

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
