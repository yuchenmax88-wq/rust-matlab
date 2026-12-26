//! Signed 2^-1154 fixed-grid endpoints for bounded interval transforms.
use crate::dyadic::{add_product, parts};
use std::cmp::Ordering;
pub(super) const W: usize = 35;
pub(super) const S: i128 = 1 << 80;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Grid {
    pub(super) neg: bool,
    pub(super) words: [u64; W],
}
impl Grid {
    fn canonical(mut self) -> Self {
        if self.words.iter().all(|&x| x == 0) {
            self.neg = false;
        }
        self
    }
    pub(super) fn from_float(x: f64) -> Option<Self> {
        if !x.is_finite() {
            return None;
        }
        let (neg, m, shift) = parts(x);
        let mut words = [0; W];
        add_product(&mut words, shift + 80, u128::from(m));
        Some(Self { neg, words }.canonical())
    }
    pub(super) fn sign(&self) -> Ordering {
        if self.words.iter().all(|&x| x == 0) {
            Ordering::Equal
        } else if self.neg {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }
    pub(super) fn cmp(&self, b: &Self) -> Ordering {
        if self.neg != b.neg {
            return if self.neg {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let o = self.words.iter().rev().cmp(b.words.iter().rev());
        if self.neg { o.reverse() } else { o }
    }
    pub(super) fn minus(mut self) -> Self {
        self.neg = !self.neg;
        self.canonical()
    }
    pub(super) fn add(self, b: Self) -> Option<Self> {
        let Self { neg: an, words: aw } = self;
        let Self { neg: bn, words: bw } = b;
        let (words, neg) = if an == bn {
            let mut w = aw;
            let mut carry = false;
            for (x, y) in w.iter_mut().zip(bw) {
                let (v, c) = x.overflowing_add(y);
                let (v, d) = v.overflowing_add(u64::from(carry));
                *x = v;
                carry = c || d;
            }
            if carry {
                return None;
            }
            (w, an)
        } else {
            let cmp = aw.iter().rev().cmp(bw.iter().rev());
            let (mut w, z, neg) = if cmp.is_lt() {
                (bw, aw, bn)
            } else {
                (aw, bw, an)
            };
            let mut borrow = false;
            for (x, y) in w.iter_mut().zip(z) {
                let (v, c) = x.overflowing_sub(y);
                let (v, d) = v.overflowing_sub(u64::from(borrow));
                *x = v;
                borrow = c || d;
            }
            assert!(!borrow);
            (w, neg)
        };
        Some(Self { neg, words }.canonical())
    }
    // Exact unsigned 2240 x 81-bit multiply in 37 words, then directed
    // right shift 80 bits. Overflow in either rounded endpoint refuses.
    #[cfg(test)]
    pub(super) fn mul_coeff(self, c: i128, upper: bool) -> Option<Self> {
        if !(-S..=S).contains(&c) {
            return None;
        }
        let neg = self.neg ^ (c < 0);
        let mag = c.unsigned_abs();
        let mut tmp = [0u64; 37];
        for (i, &w) in self.words.iter().enumerate() {
            add_product(&mut tmp, 64 * i, u128::from(w) * u128::from(mag as u64));
            add_product(&mut tmp, 64 * (i + 1), u128::from(w) * (mag >> 64));
        }
        if tmp[36] >> 16 != 0 {
            return None;
        }
        let discarded = tmp[0] != 0 || tmp[1] & 0xffff != 0;
        let mut words = std::array::from_fn(|i| (tmp[i + 1] >> 16) | (tmp[i + 2] << 48));
        if discarded && (upper != neg) {
            let mut c = true;
            for w in &mut words {
                if !c {
                    break;
                }
                let (v, carry) = w.overflowing_add(1);
                *w = v;
                c = carry;
            }
            if c {
                return None;
            }
        }
        Some(Self { neg, words }.canonical())
    }
    /// Compute the exact magnitude once, then derive both outward endpoints.
    /// Same refusal and canonical-zero policy as the two directed calls.
    pub(super) fn mul_coeff_bounds(self, c: i128) -> Option<[Self; 2]> {
        if !(-S..=S).contains(&c) {
            return None;
        }
        let neg = self.neg ^ (c < 0);
        let mag = c.unsigned_abs();
        let mut tmp = [0u64; 37];
        for (i, &w) in self.words.iter().enumerate() {
            add_product(&mut tmp, 64 * i, u128::from(w) * u128::from(mag as u64));
            add_product(&mut tmp, 64 * (i + 1), u128::from(w) * (mag >> 64));
        }
        if tmp[36] >> 16 != 0 {
            return None;
        }
        let discarded = tmp[0] != 0 || tmp[1] & 0xffff != 0;
        let words = std::array::from_fn(|i| (tmp[i + 1] >> 16) | (tmp[i + 2] << 48));
        let lower_abs = Self { neg, words }.canonical();
        let mut upper_words = words;
        if discarded {
            let mut carry = true;
            for w in &mut upper_words {
                if !carry {
                    break;
                }
                let (v, c) = w.overflowing_add(1);
                *w = v;
                carry = c;
            }
            if carry {
                return None;
            }
        }
        let upper_abs = Self {
            neg,
            words: upper_words,
        }
        .canonical();
        Some(if neg {
            [upper_abs, lower_abs]
        } else {
            [lower_abs, upper_abs]
        })
    }
}
