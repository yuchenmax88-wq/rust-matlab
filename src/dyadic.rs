//! Exact sums on fixed binary grids for bounded streaming measurements.
//! A finite f64 takes <=2098 bits on the 2^-1074 grid. Even u64::MAX
//! readings fit in 34 words per sign. Four half-products of two readings
//! per interval on a 2^-2149 grid fit in 67 words per sign at that count.
pub(crate) struct Bins<const N: usize> {
    positive: [u64; N],
    negative: [u64; N],
}
impl<const N: usize> Default for Bins<N> {
    fn default() -> Self {
        Self {
            positive: [0; N],
            negative: [0; N],
        }
    }
}
pub(crate) enum RoundingError {
    BelowRange,
    AboveRange,
}
pub(crate) fn parts(value: f64) -> (bool, u64, usize) {
    debug_assert!(value.is_finite());
    let raw = value.to_bits();
    let exponent = (raw >> 52 & 0x7ff) as usize;
    let fraction = raw & ((1 << 52) - 1);
    (
        raw >> 63 != 0,
        if exponent == 0 {
            fraction
        } else {
            fraction | (1 << 52)
        },
        exponent.saturating_sub(1),
    )
}
fn add<const N: usize>(words: &mut [u64; N], mut index: usize, mut word: u64) -> usize {
    if word == 0 {
        return 0;
    }
    while word != 0 {
        let (next, carry) = words[index].overflowing_add(word);
        words[index] = next;
        word = u64::from(carry);
        index += 1;
    }
    index - 1
}

pub(crate) fn add_product<const N: usize>(target: &mut [u64; N], shift: usize, v: u128) -> usize {
    let (word, bit) = (shift / 64, shift % 64);
    let mut last =
        add(target, word, (v as u64) << bit).max(add(target, word + 1, (v >> (64 - bit)) as u64));
    if bit != 0 {
        last = last.max(add(target, word + 2, (v >> (128 - bit)) as u64));
    }
    last
}

impl<const N: usize> Bins<N> {
    pub(crate) fn side(&mut self, negative: bool) -> &mut [u64; N] {
        if negative {
            &mut self.negative
        } else {
            &mut self.positive
        }
    }
    pub(crate) fn separate_below(&self, peak_word: usize, top: usize) -> bool {
        peak_word < top / 64
            || peak_word == top / 64
                && (self.positive[top / 64] | self.negative[top / 64]) < 1u64 << (top % 64)
    }
    /// Test cancellation without subtracting or rounding the magnitude.
    pub(crate) fn is_exact_zero(&self) -> bool {
        self.positive == self.negative
    }
    pub(crate) fn sign_magnitude(&self) -> (std::cmp::Ordering, [u64; N]) {
        let Self { positive, negative } = *self;
        let sign = positive.iter().rev().cmp(negative.iter().rev());
        if sign.is_eq() {
            return (sign, [0; N]);
        }
        let (mut magnitude, subtract) = if sign.is_lt() {
            (negative, positive)
        } else {
            (positive, negative)
        };
        let mut borrow = false;
        for (word, other) in magnitude.iter_mut().zip(subtract) {
            let (partial, a) = word.overflowing_sub(other);
            let (final_word, b) = partial.overflowing_sub(u64::from(borrow));
            *word = final_word;
            borrow = a || b;
        }
        debug_assert!(!borrow);

        (sign, magnitude)
    }
    // extra = number of fixed-grid bits below a binary64 subnormal unit.
    // count is the positive divisor (one for an integral).
    pub(crate) fn rounded(&self, count: u64, extra: usize) -> Result<f64, RoundingError> {
        let (sign, magnitude) = self.sign_magnitude();
        Self::round_magnitude(sign, magnitude, count, extra)
    }
    /// Exact magnitude is checked before rounding: an overshoot smaller than
    /// half an ULP beyond MAX still lies outside the domain of finite results.
    pub(crate) fn finite_total(&self, extra: usize) -> Result<f64, RoundingError> {
        let (sign, magnitude) = self.sign_magnitude();
        let bound_shift = 2045 + extra; // MAX = (2^53 - 1) << (2045 + extra)
        let mut bound = [0; N];
        add_product(&mut bound, bound_shift, (1u128 << 53) - 1);
        if magnitude.iter().rev().cmp(bound.iter().rev()).is_gt() {
            return Err(RoundingError::AboveRange);
        }
        Self::round_magnitude(sign, magnitude, 1, extra)
    }
    fn round_magnitude(
        sign: std::cmp::Ordering,
        mut magnitude: [u64; N],
        count: u64,
        extra: usize,
    ) -> Result<f64, RoundingError> {
        debug_assert_ne!(count, 0);
        if sign.is_eq() {
            return Ok(0.);
        }
        let denominator = u128::from(count);
        let mut remainder = 0_u128;
        if count != 1 {
            for word in magnitude.iter_mut().rev() {
                let part = (remainder << 64) | u128::from(*word);
                *word = (part / denominator) as u64;
                remainder = part % denominator;
            }
        }
        let highest = magnitude
            .iter()
            .rposition(|&word| word != 0)
            .map_or(0, |i| i * 64 + 63 - magnitude[i].leading_zeros() as usize);
        let sign_bit = if sign.is_lt() { 1_u64 << 63 } else { 0 };
        let half_round_up = |base: u64| {
            2 * remainder > denominator || 2 * remainder == denominator && base & 1 != 0
        };

        let shift = highest.saturating_sub(52).max(extra);
        let word = shift / 64;
        let bit = shift % 64;
        let mut significand = magnitude[word] >> bit;
        if bit != 0 && word + 1 < N {
            significand |= magnitude[word + 1] << (64 - bit);
        }
        let round_up = if shift == 0 {
            half_round_up(significand)
        } else {
            let guard_index = shift - 1;
            let (guard_word, guard_bit) = (guard_index / 64, guard_index % 64);
            let guard = magnitude[guard_word] & (1_u64 << guard_bit) != 0;
            let sticky = remainder != 0
                || magnitude[guard_word] & ((1_u64 << guard_bit) - 1) != 0
                || magnitude[..guard_word].iter().any(|&v| v != 0);
            guard && (sticky || significand & 1 != 0)
        };
        significand += u64::from(round_up);
        let raw = if significand < 1 << 52 {
            significand
        } else {
            let mut exponent = 1 + shift - extra;
            if significand == 1 << 53 {
                significand >>= 1;
                exponent += 1;
            }
            if exponent >= 0x7ff {
                return Err(RoundingError::AboveRange);
            }
            ((exponent as u64) << 52) | (significand & ((1 << 52) - 1))
        };
        if raw == 0 {
            return Err(RoundingError::BelowRange);
        }
        Ok(f64::from_bits(sign_bit | raw))
    }
}
impl Bins<67> {
    /// |P-N| * 2^48 <= (P+N) * n, no rounded floating residual or denominator.
    /// With <=316 finite binary64 products plus RHS, neither side can overflow 67 limbs.
    pub(crate) fn satisfies_dense_row(&self, n: usize) -> bool {
        let (_, v) = self.sign_magnitude();
        let mut carry = 0u128;
        let mut ord = std::cmp::Ordering::Equal;
        for i in 0..67 {
            let rhs =
                (u128::from(self.positive[i]) + u128::from(self.negative[i])) * (n as u128) + carry;
            let lhs = v[i] << 48 | if i == 0 { 0 } else { v[i - 1] >> 16 };
            let cmp = lhs.cmp(&(rhs as u64));
            if !cmp.is_eq() {
                ord = cmp;
            }
            carry = rhs >> 64;
        }
        debug_assert_eq!(carry, 0);
        debug_assert_eq!(v[66] >> 16, 0);
        !ord.is_gt()
    }
}
#[derive(Default)]
pub(crate) struct ExactSum(Bins<34>);
impl ExactSum {
    pub(crate) fn push(&mut self, value: f64) {
        let (negative, significand, shift) = parts(value);
        let (word, bit) = (shift / 64, shift % 64);
        let target = self.0.side(negative);
        add(target, word, significand << bit);
        if bit != 0 {
            add(target, word + 1, significand >> (64 - bit));
        }
    }
    pub(crate) fn magnitude(&self) -> [u64; 34] {
        self.0.sign_magnitude().1
    }
    /// Unlike a mean, a native total must lie in the finite mathematical
    /// range before rounding. MAX + 1 cannot silently become MAX.
    pub(crate) fn total(self) -> Result<f64, RoundingError> {
        self.0.finite_total(0)
    }
    pub(crate) fn mean(self, count: u64) -> Result<f64, RoundingError> {
        self.0.rounded(count, 0)
    }
}

// Single exact fused operation on the existing binary product grid. Unlike
// finite_total (engineering range policy), rounded uses IEEE nearest-even.
#[cfg(any(all(target_os = "windows", target_env = "gnu"), test))]
pub(crate) fn software_fma(a: f64, b: f64, c: f64) -> f64 {
    // A finite product is mathematically finite even when it would overflow
    // a standalone binary64 multiplication. Do not delegate any nonfinite
    // cases to the platform primitive: Windows GNU incorrectly returned NaN
    // for a finite MAX*MAX plus an opposite infinite addend.
    if a.is_nan() || b.is_nan() || c.is_nan() {
        return f64::NAN;
    }
    if a.is_infinite() || b.is_infinite() {
        if a == 0. || b == 0. {
            return f64::NAN;
        }
        let negative = a.is_sign_negative() != b.is_sign_negative();
        if c.is_infinite() && negative != c.is_sign_negative() {
            return f64::NAN;
        }
        return if negative {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    if c.is_infinite() {
        return c;
    }
    if a == 0. || b == 0. {
        return a * b + c;
    }
    if c == 0. {
        return a * b;
    }
    let (na, ma, ea) = parts(a);
    let (nb, mb, eb) = parts(b);
    let (nc, mc, ec) = parts(c);
    let mut bins = Bins::<67>::default();
    add_product(
        bins.side(na != nb),
        ea + eb,
        u128::from(ma) * u128::from(mb),
    );
    add_product(bins.side(nc), ec + 1074, u128::from(mc));
    let (sign, magnitude) = bins.sign_magnitude();
    let negative = sign.is_lt();
    match Bins::<67>::round_magnitude(sign, magnitude, 1, 1074) {
        Ok(x) => x,
        Err(RoundingError::BelowRange) => f64::from_bits(u64::from(negative) << 63),
        Err(RoundingError::AboveRange) => {
            if negative {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }
        }
    }
}

/// Shared exact trapezoidal accumulator for finite increasing time samples.
#[derive(Default)]
pub(crate) struct Trapezoids {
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
    pub(crate) fn push(&mut self, t0: f64, t1: f64, y0: f64, y1: f64, dt: f64) -> bool {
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
    pub(crate) fn area(&self) -> Result<f64, RoundingError> {
        self.bins.rounded(1, 1075)
    }
}
