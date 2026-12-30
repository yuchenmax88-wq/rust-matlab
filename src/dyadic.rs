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
fn add_checked<const N: usize>(
    words: &mut [u64; N],
    mut index: usize,
    mut word: u64,
) -> Option<usize> {
    if word == 0 {
        return Some(0);
    }
    while word != 0 {
        let slot = words.get_mut(index)?;
        let (next, carry) = slot.overflowing_add(word);
        *slot = next;
        word = u64::from(carry);
        index += 1;
    }
    Some(index - 1)
}
fn add<const N: usize>(words: &mut [u64; N], index: usize, word: u64) -> usize {
    add_checked(words, index, word).expect("proved dyadic capacity")
}

pub(crate) fn add_product<const N: usize>(target: &mut [u64; N], shift: usize, v: u128) -> usize {
    checked_add_product(target, shift, v).expect("proved dyadic product capacity")
}
/// Same fixed-grid addition with an explicit impossible-capacity refusal.
pub(crate) fn checked_add_product<const N: usize>(
    target: &mut [u64; N],
    shift: usize,
    v: u128,
) -> Option<usize> {
    let (word, bit) = (shift / 64, shift % 64);
    let mut last = add_checked(target, word, (v as u64) << bit)?.max(add_checked(
        target,
        word + 1,
        (v >> (64 - bit)) as u64,
    )?);
    if bit != 0 {
        last = last.max(add_checked(target, word + 2, (v >> (128 - bit)) as u64)?);
    }
    Some(last)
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
        let (positive, negative) = (&self.positive, &self.negative);
        let sign = positive.iter().rev().cmp(negative.iter().rev());
        if sign.is_eq() {
            return (sign, [0; N]);
        }
        // Only the larger side is copied. The subtrahend stays borrowed
        // from the immutable accumulator. Same exact unsigned subtraction.
        let (mut magnitude, subtract) = if sign.is_lt() {
            (*negative, positive)
        } else {
            (*positive, negative)
        };
        let mut borrow = false;
        for (word, &other) in magnitude.iter_mut().zip(subtract) {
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
#[cfg(feature = "runtime-scalable-value-experimental")]
fn scaled_grid_bounds<const N: usize>(words: &[u64; N], grid: i32) -> Option<[u64; 4]> {
    let Some(i) = words.iter().rposition(|&v| v != 0) else {
        return Some([0; 4]);
    };
    let high = i * 64 + 63 - words[i].leading_zeros() as usize;
    let shift = high.saturating_sub(52);
    let word = shift / 64;
    let bit = shift % 64;
    let mut m = words[word] >> bit;
    if bit != 0 && word + 1 < N {
        m |= words[word + 1] << (64 - bit);
    }
    let sticky = words[..word].iter().any(|&v| v != 0) || words[word] & ((1_u64 << bit) - 1) != 0;
    let low_shift = 52usize.saturating_sub(high);
    m <<= low_shift;
    let e = grid
        .checked_add(i32::try_from(shift).ok()?)?
        .checked_sub(i32::try_from(low_shift).ok()?)?;
    if !((1_u64 << 52)..(1_u64 << 53)).contains(&m) {
        return None;
    }
    let mut upper = m + u64::from(sticky);
    let mut upper_e = e;
    if upper == 1_u64 << 53 {
        upper >>= 1;
        upper_e = upper_e.checked_add(1)?;
    }
    Some([m, e as i64 as u64, upper, upper_e as i64 as u64])
}
#[cfg(feature = "runtime-scalable-value-experimental")]
impl Bins<67> {
    /// Exact outward 53-bit normalized endpoints on the product grid.
    /// Difference and denominator arrays are sequential, never coexist.
    pub(crate) fn defect_bounds(&self) -> Option<[u64; 4]> {
        let (_, magnitude) = self.sign_magnitude();
        scaled_grid_bounds(&magnitude, -2148)
    }
    pub(crate) fn denominator_bounds(&self) -> Option<[u64; 4]> {
        let mut magnitude = [0; 67];
        let mut carry = false;
        for (i, target) in magnitude.iter_mut().enumerate() {
            let (s, a) = self.positive[i].overflowing_add(self.negative[i]);
            let (v, b) = s.overflowing_add(u64::from(carry));
            *target = v;
            carry = a || b;
        }
        if carry {
            return None;
        }
        scaled_grid_bounds(&magnitude, -2148)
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
    /// Exact cancellation only: compare the untouched positive and negative bins.
    pub(crate) fn is_exact_zero(&self) -> bool {
        self.0.is_exact_zero()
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

// Small exact terms use the same integer grid as Bins, but need not materialize
// empty words. A None result means exact larger-grid arithmetic is needed.
fn compact_term_sum<const M: usize>(
    mut terms: [(bool, u128, usize); M],
) -> Option<(std::cmp::Ordering, u128, usize)> {
    let mut base = usize::MAX;
    for (_, m, e) in &mut terms {
        if *m == 0 {
            continue;
        }
        let low = m.trailing_zeros() as usize;
        *m >>= low;
        *e = e.checked_add(low)?;
        base = base.min(*e);
    }
    if base == usize::MAX {
        return Some((std::cmp::Ordering::Equal, 0, 0));
    }
    let (mut pos, mut neg) = (0u128, 0u128);
    for (sign, m, e) in terms {
        if m == 0 {
            continue;
        }
        let shift = e.checked_sub(base)?;
        let v = exact_shift_u128(m, shift)?;
        if sign {
            neg = neg.checked_add(v)?;
        } else {
            pos = pos.checked_add(v)?;
        }
    }
    let sign = pos.cmp(&neg);
    let mag = pos.abs_diff(neg);
    if mag == 0 {
        return Some((sign, 0, 0));
    }
    let low = mag.trailing_zeros() as usize;
    Some((sign, mag >> low, base.checked_add(low)?))
}
fn compact_linear_terms(
    t0: f64,
    t: f64,
    t1: f64,
    y0: f64,
    y1: f64,
) -> Option<Result<f64, RoundingError>> {
    let terms = [
        (t1, y0, false),
        (t, y0, true),
        (t, y1, false),
        (t0, y1, true),
    ]
    .map(|(a, b, flip)| {
        let (na, ma, ea) = parts(a);
        let (nb, mb, eb) = parts(b);
        (na ^ nb ^ flip, u128::from(ma) * u128::from(mb), ea + eb)
    });
    let (sign, ns, nt) = compact_term_sum(terms)?;
    if ns == 0 {
        return Some(Ok(
            if y0.to_bits() == 1u64 << 63 && y1.to_bits() == 1u64 << 63 {
                -0.
            } else {
                0.
            },
        ));
    }
    let dt = [(t1, false), (t0, true)].map(|(v, flip)| {
        let (neg, m, e) = parts(v);
        (neg ^ flip, u128::from(m), e)
    });
    let (dsign, ds, dt) = compact_term_sum(dt)?;
    if !dsign.is_gt() {
        return None;
    }
    compact_grid_ratio_parts(sign, ns, nt, ds, dt)
}

/// Exact, correctly rounded interpolation of two finite binary64 samples.
/// The numerator is four signed products on the 2^-2148 grid and the
/// positive denominator is a difference on the 2^-1074 grid. The existing
/// finite interval and legacy arithmetic guard are applied by the caller.
pub(crate) fn interpolate_linear(
    t0: f64,
    t: f64,
    t1: f64,
    y0: f64,
    y1: f64,
) -> Result<f64, RoundingError> {
    debug_assert!(t0.is_finite() && t1.is_finite() && t.is_finite() && t0 < t && t < t1);
    debug_assert!(y0.is_finite() && y1.is_finite());
    if let Some(exact) = compact_linear_terms(t0, t, t1, y0, y1) {
        return exact;
    }
    let mut numerator = Bins::<67>::default();
    // (t1-t)*y0 + (t-t0)*y1. Keep every signed term before rounding.
    for (a, b, negate) in [
        (t1, y0, false),
        (t, y0, true),
        (t, y1, false),
        (t0, y1, true),
    ] {
        let (na, ma, ea) = parts(a);
        let (nb, mb, eb) = parts(b);
        add_product(
            numerator.side(na ^ nb ^ negate),
            ea + eb,
            u128::from(ma) * u128::from(mb),
        );
    }
    let (sign, mag) = numerator.sign_magnitude();
    if sign.is_eq() {
        return Ok(
            if y0.to_bits() == 1u64 << 63 && y1.to_bits() == 1u64 << 63 {
                -0.
            } else {
                0.
            },
        );
    }
    let mut denominator = Bins::<67>::default();
    for (v, negate) in [(t1, false), (t0, true)] {
        let (neg, m, e) = parts(v);
        add_product(denominator.side(neg ^ negate), e, u128::from(m));
    }
    let (dsign, den) = denominator.sign_magnitude();
    debug_assert!(dsign.is_gt());
    round_grid_ratio(sign, mag, den)
}

fn highest_bit(a: &[u64; 67]) -> Option<usize> {
    a.iter()
        .rposition(|&w| w != 0)
        .map(|i| i * 64 + 63 - a[i].leading_zeros() as usize)
}

fn shift_ratio_words(a: &[u64; 67], shift: usize) -> Result<[u64; 67], RoundingError> {
    if let Some(last) = highest_bit(a)
        && last.checked_add(shift).is_none_or(|k| k >= 67 * 64)
    {
        return Err(RoundingError::AboveRange);
    }
    let mut out = [0u64; 67];
    let words = shift / 64;
    let bits = shift % 64;
    for (i, &w) in a.iter().enumerate().filter(|(_, w)| **w != 0) {
        out[i + words] |= w << bits;
        if bits != 0 && w >> (64 - bits) != 0 {
            out[i + words + 1] |= w >> (64 - bits);
        }
    }
    Ok(out)
}

fn cmp_ratio_words(a: &[u64; 67], b: &[u64; 67]) -> std::cmp::Ordering {
    a.iter().rev().cmp(b.iter().rev())
}

fn subtract_ratio_words(a: &mut [u64; 67], b: &[u64; 67]) {
    let mut borrow = false;
    for (x, &y) in a.iter_mut().zip(b) {
        let (p, b0) = x.overflowing_sub(y);
        let (r, b1) = p.overflowing_sub(u64::from(borrow));
        *x = r;
        borrow = b0 || b1;
    }
    debug_assert!(!borrow)
}

/// Compact exact unsigned significand, with its original low-bit position.
/// At most three physical words are read when a 128-bit value crosses words.
fn compact_ratio_words(a: &[u64; 67]) -> Option<(u128, usize)> {
    let high = highest_bit(a)?;
    let word = a.iter().position(|&w| w != 0)?;
    let bit = a[word].trailing_zeros() as usize;
    let trailing = 64 * word + bit;
    if high - trailing >= 128 {
        return None;
    }
    let get = |i| a.get(i).copied().unwrap_or(0);
    let low = if bit == 0 {
        get(word)
    } else {
        get(word) >> bit | get(word + 1) << (64 - bit)
    };
    let high = if bit == 0 {
        get(word + 1)
    } else {
        get(word + 1) >> bit | get(word + 2) << (64 - bit)
    };
    Some((u128::from(low) | (u128::from(high) << 64), trailing))
}
fn ratio_bitlen(a: u128) -> usize {
    128 - a.leading_zeros() as usize
}
fn exact_shift_u128(a: u128, k: usize) -> Option<u128> {
    (ratio_bitlen(a).checked_add(k)? <= 128 && k < 128).then(|| a << k)
}
/// If the exact normalized ratio can be scaled inside u128, avoid the
/// fixed-array division. None means use the identical exact wider method.
fn compact_grid_ratio(
    sign: std::cmp::Ordering,
    num: &[u64; 67],
    den: &[u64; 67],
) -> Option<Result<f64, RoundingError>> {
    let (ns, nt) = compact_ratio_words(num)?;
    let (ds, dt) = compact_ratio_words(den)?;
    compact_grid_ratio_parts(sign, ns, nt, ds, dt)
}
fn compact_grid_ratio_parts(
    sign: std::cmp::Ordering,
    ns: u128,
    nt: usize,
    ds: u128,
    dt: usize,
) -> Option<Result<f64, RoundingError>> {
    let l = ratio_bitlen(ns) as i32 - ratio_bitlen(ds) as i32;
    let smaller = if l >= 0 {
        ns < exact_shift_u128(ds, l as usize)?
    } else {
        exact_shift_u128(ns, (-l) as usize)? < ds
    };
    let e = l - i32::from(smaller) + nt as i32 - dt as i32;
    // These are integer minsub units, not physical exponents.
    let shift = (e - 52).max(0) as usize;
    let k = nt as i32 - dt as i32 - shift as i32;
    let (a, b) = if k >= 0 {
        (exact_shift_u128(ns, k as usize)?, ds)
    } else {
        (ns, exact_shift_u128(ds, (-k) as usize)?)
    };
    let mut q = a / b;
    let r = a % b;
    let half = r.cmp(&(b - r));
    q += u128::from(half.is_gt() || half.is_eq() && q & 1 != 0);
    if q == 0 {
        return Some(Err(RoundingError::BelowRange));
    }
    let mut exponent = shift + 1;
    if q == 1 << 53 {
        q >>= 1;
        exponent += 1;
    }
    debug_assert!(q < 1 << 53);
    let raw = if q < 1 << 52 {
        debug_assert_eq!(shift, 0);
        q as u64
    } else {
        if exponent >= 0x7ff {
            return Some(Err(RoundingError::AboveRange));
        }
        ((exponent as u64) << 52) | ((q as u64) & ((1 << 52) - 1))
    };
    Some(Ok(f64::from_bits(raw | (u64::from(sign.is_lt()) << 63))))
}

/// Round a nonzero magnitude ratio in binary64 subnormal units. Only 53 bits
/// of the scaled quotient are necessary; the remainder gives the exact tie.
fn round_grid_ratio(
    sign: std::cmp::Ordering,
    mut num: [u64; 67],
    den: [u64; 67],
) -> Result<f64, RoundingError> {
    if let Some(exact) = compact_grid_ratio(sign, &num, &den) {
        return exact;
    }
    let nh = highest_bit(&num).expect("nonzero numerator");
    let dh = highest_bit(&den).expect("positive denominator");

    // Most regular sample clocks have a denominator that is one small integer
    // times a binary power. Reuse the previous proven u64-divisor core.
    let low = den
        .iter()
        .position(|&w| w != 0)
        .expect("positive denominator");
    let trailing = low * 64 + den[low].trailing_zeros() as usize;
    if dh - trailing < 64 {
        let bit = trailing % 64;
        let mut count = den[low] >> bit;
        if bit != 0 && low + 1 < 67 {
            count |= den[low + 1] << (64 - bit);
        }
        return Bins::<67>::round_magnitude(sign, num, count, trailing);
    }

    let log2 = if nh >= dh {
        let diff = nh - dh;
        if cmp_ratio_words(&num, &shift_ratio_words(&den, diff)?).is_lt() {
            diff.saturating_sub(1)
        } else {
            diff
        }
    } else {
        0
    };
    let shift = log2.saturating_sub(52);
    let divisor = shift_ratio_words(&den, shift)?;
    let mut q = 0u64;
    for k in (0..53).rev() {
        let d = shift_ratio_words(&divisor, k)?;
        if !cmp_ratio_words(&num, &d).is_lt() {
            subtract_ratio_words(&mut num, &d);
            q |= 1u64 << k;
        }
    }
    debug_assert!(cmp_ratio_words(&num, &divisor).is_lt());
    let twice = shift_ratio_words(&num, 1)?;
    let half = cmp_ratio_words(&twice, &divisor);
    q += u64::from(half.is_gt() || half.is_eq() && q & 1 != 0);
    if q == 0 {
        return Err(RoundingError::BelowRange);
    }
    let mut exponent = shift + 1;
    if q == 1 << 53 {
        q >>= 1;
        exponent += 1;
    }
    let raw = if q < 1 << 52 {
        debug_assert_eq!(shift, 0);
        q
    } else {
        if exponent >= 0x7ff {
            return Err(RoundingError::AboveRange);
        }
        ((exponent as u64) << 52) | (q & ((1u64 << 52) - 1))
    };
    Ok(f64::from_bits(raw | (u64::from(sign.is_lt()) << 63)))
}

#[cfg(test)]
mod compact_ratio_boundary_contract {
    use super::*;
    fn bits_set(positions: &[usize]) -> [u64; 67] {
        let mut out = [0; 67];
        for &i in positions {
            out[i / 64] |= 1u64 << (i % 64);
        }
        out
    }
    fn odd(k: usize, shift: usize) -> [u64; 67] {
        bits_set(&[k - 1 + shift, shift])
    }
    fn small(v: u128) -> [u64; 67] {
        let mut a = [0; 67];
        a[0] = v as u64;
        a[1] = (v >> 64) as u64;
        a
    }
    #[test]
    fn compact_admission_and_fallback_keep_exact_bits() {
        for (n, d, admitted, want) in [
            (
                odd(128, 63),
                bits_set(&[63]),
                true,
                Some(0x04c0000000000000),
            ),
            (
                odd(129, 63),
                bits_set(&[63]),
                false,
                Some(0x04d0000000000000),
            ),
            (odd(127, 62), odd(127, 63), true, None),
            (odd(128, 62), odd(128, 63), false, None),
            (odd(127, 63), odd(127, 62), true, Some(2)),
            (odd(128, 63), odd(128, 62), false, Some(2)),
            (small(1u128 << 127), small(u128::MAX), true, Some(1)),
            (small((1u128 << 127) - 1), small(u128::MAX), true, None),
            (
                small((1u128 << 53) - 1),
                small(2),
                true,
                Some(0x0010000000000000),
            ),
            (
                small((1u128 << 54) - 1),
                small(2),
                true,
                Some(0x0020000000000000),
            ),
        ] {
            for sign in [std::cmp::Ordering::Greater, std::cmp::Ordering::Less] {
                let check = |result: Result<f64, RoundingError>| match want {
                    Some(x) => assert_eq!(
                        result.ok().unwrap().to_bits(),
                        x | if sign.is_lt() { 1 << 63 } else { 0 }
                    ),
                    None => assert!(matches!(result, Err(RoundingError::BelowRange))),
                };
                let compact = compact_grid_ratio(sign, &n, &d);
                assert_eq!(compact.is_some(), admitted);
                if let Some(result) = compact {
                    check(result);
                }
                check(round_grid_ratio(sign, n, d));
            }
        }
    }
}

#[cfg(test)]
mod compact_term_boundary_contract {
    use super::*;
    use std::cmp::Ordering::{Equal, Greater, Less};
    #[test]
    fn exact_signed_term_admission_and_checked_fallback() {
        assert_eq!(
            compact_term_sum([(false, 0, usize::MAX), (true, 0, usize::MAX)]),
            Some((Equal, 0, 0))
        );
        assert_eq!(
            compact_term_sum([(false, 1, 200), (true, 1, 200)]),
            Some((Equal, 0, 0))
        );
        assert_eq!(
            compact_term_sum([(false, 4, 60), (true, 1, 61)]),
            Some((Greater, 1, 61))
        );
        assert_eq!(
            compact_term_sum([(true, 4, 60), (false, 1, 61)]),
            Some((Less, 1, 61))
        );
        assert!(compact_term_sum([(false, u128::MAX, 0), (false, 1, 0)]).is_none());
        assert!(compact_term_sum([(true, u128::MAX, 0), (true, 1, 0)]).is_none());
        assert_eq!(
            compact_term_sum([(false, (1 << 127) - 1, 0), (false, 1 << 127, 0)]),
            Some((Greater, u128::MAX, 0))
        );
        assert_eq!(
            compact_term_sum([(false, 1, 127), (true, 1, 0)]),
            Some((Greater, (1u128 << 127) - 1, 0))
        );
        assert!(compact_term_sum([(false, 1, 128), (true, 1, 0)]).is_none());
        assert!(
            compact_term_sum([(false, u128::MAX, 0), (false, 1, 0), (true, u128::MAX, 0)])
                .is_none()
        );
        assert!(compact_term_sum([(false, 2, usize::MAX)]).is_none());
        for (t0, t, t1, y0, y1, expected) in [
            (-2f64.powi(54), 0., 1., 2f64.powi(54), 0., 1f64.to_bits()),
            (-3., -2., -1., 1., 3., 2f64.to_bits()),
            (0., 1., 2., -0., -0., 1u64 << 63),
        ] {
            assert_eq!(
                compact_linear_terms(t0, t, t1, y0, y1)
                    .unwrap()
                    .ok()
                    .unwrap()
                    .to_bits(),
                expected
            );
            assert_eq!(
                interpolate_linear(t0, t, t1, y0, y1)
                    .ok()
                    .unwrap()
                    .to_bits(),
                expected
            );
        }
        let a = -f64::MAX / 2.;
        let b = f64::MAX / 2.;
        let t = f64::from_bits(1);
        assert!(compact_linear_terms(a, t, b, 1., -1.).is_none());
        assert!(matches!(
            interpolate_linear(a, t, b, 1., -1.),
            Err(RoundingError::BelowRange)
        ));
    }
    #[test]
    fn physical_alignment_and_sum_overflow_use_the_exact_wider_path() {
        let end = f64::from_bits(0x3fffffffffffffff);
        let t = f64::from_bits(0x3ffffffffffffffd);
        for (a, admitted) in [
            (0x3eafffffffffffff, true),
            (0x3e9fffffffffffff, false),
            (0x3e8fffffffffffff, false),
        ] {
            let a = f64::from_bits(a);
            let compact = compact_linear_terms(a, t, end, end, end);
            assert_eq!(compact.is_some(), admitted);
            if let Some(result) = compact {
                assert_eq!(result.ok().unwrap().to_bits(), end.to_bits());
            }
            assert_eq!(
                interpolate_linear(a, t, end, end, end)
                    .ok()
                    .unwrap()
                    .to_bits(),
                end.to_bits()
            );
        }
        let t = 2f64.next_down();
        assert_eq!(
            interpolate_linear(0., t, 2., t, 0.).ok().unwrap().to_bits(),
            0x3cafffffffffffff
        );
        let tiny = f64::from_bits(1);
        assert_eq!(
            interpolate_linear(0., tiny, 2. * tiny, 0., 3. * tiny)
                .ok()
                .unwrap()
                .to_bits(),
            2
        );
    }
}
