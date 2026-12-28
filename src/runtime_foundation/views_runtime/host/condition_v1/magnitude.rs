//! Canonical positive magnitudes with an authoritative binary exponent.
//!
//! A finite scalar view is only an optional, independently rounded projection.
//! Norm, product, ratio, and reciprocal computations never depend on it.
use super::{ConditionMagnitudeV1, ScaledMagnitudeV1};
use std::cmp::Ordering;

const FRACTION_MASK: u64 = (1_u64 << 52) - 1;
const ONE_BITS: u64 = 1023_u64 << 52;
const TWO_BITS: u64 = 1024_u64 << 52;

fn canonical(a: ScaledMagnitudeV1) -> bool {
    let bits = a.mantissa.to_bits();
    (ONE_BITS..TWO_BITS).contains(&bits)
}

/// Decompose a positive finite binary64 exactly, including subnormals.
pub(super) fn from_positive(v: f64) -> Option<ScaledMagnitudeV1> {
    let bits = v.to_bits();
    let biased = (bits >> 52) & 0x7ff;
    let fraction = bits & FRACTION_MASK;
    if bits >> 63 != 0 || bits == 0 || biased == 0x7ff {
        return None;
    }
    if biased != 0 {
        return Some(ScaledMagnitudeV1 {
            mantissa: f64::from_bits(ONE_BITS | fraction),
            exponent2: i32::try_from(biased).ok()? - 1023,
        });
    }
    // A nonzero subnormal fraction has its highest set bit at k<=51.
    let k = 63 - fraction.leading_zeros();
    let aligned = fraction << (52 - k);
    Some(ScaledMagnitudeV1 {
        mantissa: f64::from_bits(ONE_BITS | (aligned & FRACTION_MASK)),
        exponent2: i32::try_from(k).ok()? - 1074,
    })
}

fn combine(rounded: f64, exponent2: i64) -> Option<ScaledMagnitudeV1> {
    let normalized = from_positive(rounded)?;
    // A wide integer intermediate avoids rejecting a final representable
    // exponent solely because the unnormalized exponent was one unit out.
    let exponent2 = i32::try_from(exponent2.checked_add(i64::from(normalized.exponent2))?).ok()?;
    Some(ScaledMagnitudeV1 {
        mantissa: normalized.mantissa,
        exponent2,
    })
}

/// One binary64 multiply, followed by exact bit-level normalization.
pub(super) fn mul(a: ScaledMagnitudeV1, b: ScaledMagnitudeV1) -> Option<ScaledMagnitudeV1> {
    if !canonical(a) || !canonical(b) {
        return None;
    }
    combine(
        a.mantissa * b.mantissa,
        i64::from(a.exponent2) + i64::from(b.exponent2),
    )
}

/// One binary64 divide, followed by exact bit-level normalization.
pub(super) fn div(a: ScaledMagnitudeV1, b: ScaledMagnitudeV1) -> Option<ScaledMagnitudeV1> {
    if !canonical(a) || !canonical(b) {
        return None;
    }
    combine(
        a.mantissa / b.mantissa,
        i64::from(a.exponent2) - i64::from(b.exponent2),
    )
}

pub(super) fn reciprocal(a: ScaledMagnitudeV1) -> Option<ScaledMagnitudeV1> {
    div(
        ScaledMagnitudeV1 {
            mantissa: 1.0,
            exponent2: 0,
        },
        a,
    )
}

/// Lexicographic comparison for canonical inputs; no scalar materialization.
pub(super) fn cmp(a: ScaledMagnitudeV1, b: ScaledMagnitudeV1) -> Ordering {
    a.exponent2.cmp(&b.exponent2).then_with(|| {
        // Positive normal mantissas have the same ordered-bit representation
        // as their numerical ordering.
        a.mantissa.to_bits().cmp(&b.mantissa.to_bits())
    })
}

/// A single round-to-nearest, ties-to-even projection onto positive finite
/// binary64. Reject invalid canonical input, overflow, or rounding to zero.
pub(super) fn finite_view(a: ScaledMagnitudeV1) -> Option<f64> {
    if !canonical(a) || a.exponent2 > 1023 || a.exponent2 < -1075 {
        return None;
    }
    let fraction = a.mantissa.to_bits() & FRACTION_MASK;
    if a.exponent2 >= -1022 {
        let biased = u64::try_from(a.exponent2 + 1023).ok()?;
        return Some(f64::from_bits((biased << 52) | fraction));
    }

    // 1<=d<=53 after the exponent range guard above. Round once with integer
    // quotient, remainder and parity, including carry into the min normal.
    let d = u32::try_from(-1022 - a.exponent2).ok()?;
    let sig = (1_u64 << 52) | fraction;
    let mut q = sig >> d;
    let rem = sig & ((1_u64 << d) - 1);
    let half = 1_u64 << (d - 1);
    q += u64::from(rem > half || (rem == half && q & 1 != 0));
    if q == 0 {
        None
    } else {
        Some(f64::from_bits(q))
    }
}

/// Retains the scaled representation unchanged; no fallback or clamp.
pub(super) fn view(a: ScaledMagnitudeV1) -> ConditionMagnitudeV1 {
    ConditionMagnitudeV1 {
        scaled: a,
        finite_f64: finite_view(a),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(bits: u64, exponent2: i32) -> ScaledMagnitudeV1 {
        ScaledMagnitudeV1 {
            mantissa: f64::from_bits(bits),
            exponent2,
        }
    }

    fn scalar_bits(x: ScaledMagnitudeV1) -> Option<u64> {
        finite_view(x).map(f64::to_bits)
    }

    #[test]
    fn finite_decomposition_roundtrip() {
        for (bits, mantissa, exponent) in [
            (1_u64, ONE_BITS, -1074),
            (3_u64, ONE_BITS | (1 << 51), -1073),
            (1_u64 << 51, ONE_BITS, -1023),
            (FRACTION_MASK, TWO_BITS - 2, -1023),
            (1_u64 << 52, ONE_BITS, -1022),
            (ONE_BITS, ONE_BITS, 0),
            (ONE_BITS | (1 << 51), ONE_BITS | (1 << 51), 0),
            (0x7fef_ffff_ffff_ffff, TWO_BITS - 1, 1023),
        ] {
            let x = from_positive(f64::from_bits(bits)).unwrap();
            assert_eq!((x.mantissa.to_bits(), x.exponent2), (mantissa, exponent));
            assert_eq!(scalar_bits(x), Some(bits));
        }
        for bad in [-0.0, 0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(from_positive(bad).is_none());
        }
    }

    #[test]
    fn scalar_view_ties_even_and_exponent_edges() {
        assert_eq!(scalar_bits(a(ONE_BITS, 1023)), Some(0x7fe0_0000_0000_0000));
        assert_eq!(scalar_bits(a(TWO_BITS - 1, 1023)), Some(f64::MAX.to_bits()));
        assert_eq!(scalar_bits(a(ONE_BITS, 1024)), None);
        assert_eq!(scalar_bits(a(ONE_BITS, -1022)), Some(1 << 52));
        // d=1: exact halfway rounds down to even, then up from odd.
        assert_eq!(scalar_bits(a(ONE_BITS + 1, -1023)), Some(1 << 51));
        assert_eq!(scalar_bits(a(ONE_BITS + 3, -1023)), Some((1 << 51) + 2));
        assert_eq!(scalar_bits(a(TWO_BITS - 1, -1023)), Some(1 << 52));
        assert_eq!(scalar_bits(a(ONE_BITS, -1074)), Some(1));
        assert_eq!(scalar_bits(a(ONE_BITS | (1 << 51), -1074)), Some(2));
        assert_eq!(scalar_bits(a(ONE_BITS, -1075)), None);
        assert_eq!(scalar_bits(a(ONE_BITS + 1, -1075)), Some(1));
        assert_eq!(scalar_bits(a(TWO_BITS - 1, -1076)), None);
        assert_eq!(scalar_bits(a(ONE_BITS, i32::MIN)), None);
        assert_eq!(scalar_bits(a(ONE_BITS, i32::MAX)), None);
        assert_eq!(scalar_bits(a(0, 0)), None);
        assert_eq!(scalar_bits(a(TWO_BITS, 0)), None);
    }

    #[test]
    fn scaled_operations_remain_authoritative() {
        let huge = a(ONE_BITS | (1 << 51), 1023);
        let product = mul(huge, huge).unwrap();
        assert_eq!(product.exponent2, 2047);
        assert_eq!(product.mantissa.to_bits(), 1.125_f64.to_bits());
        assert!(view(product).finite_f64.is_none());
        assert_eq!(view(product).scaled.exponent2, 2047);
        let ratio = div(a(ONE_BITS, 7), a(ONE_BITS | (1 << 51), 3)).unwrap();
        assert_eq!(ratio.exponent2, 3);
        assert_eq!(ratio.mantissa.to_bits(), (2.0_f64 / 1.5).to_bits());
        let inverse = reciprocal(a(ONE_BITS, 1024)).unwrap();
        assert_eq!(
            (inverse.mantissa.to_bits(), inverse.exponent2),
            (ONE_BITS, -1024)
        );
        assert_eq!(scalar_bits(inverse), Some(1 << 50));
        assert_eq!(cmp(inverse, a(TWO_BITS - 1, -1025)), Ordering::Greater);
        assert_eq!(cmp(a(ONE_BITS, 0), a(ONE_BITS, 0)), Ordering::Equal);
        assert_eq!(cmp(a(ONE_BITS + 1, 0), a(ONE_BITS, 0)), Ordering::Greater);
        assert!(mul(a(ONE_BITS, i32::MAX), a(ONE_BITS, 1)).is_none());
        assert!(div(a(ONE_BITS, i32::MIN), a(ONE_BITS, 1)).is_none());
        assert!(reciprocal(a(ONE_BITS, i32::MIN)).is_none());
        // Final normalized exponent remains representable.
        let edge = reciprocal(a(ONE_BITS | (1 << 51), i32::MIN)).unwrap();
        assert_eq!(edge.exponent2, i32::MAX);
        assert!(mul(a(0, 0), a(ONE_BITS, 0)).is_none());
        assert!(div(a(ONE_BITS, 0), a(TWO_BITS, 0)).is_none());
    }
}
