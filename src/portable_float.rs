//! Portable binary64 primitives. No external runtime or unsafe instructions.
pub(crate) trait PortableFloat {
    fn fused_add(self, b: f64, c: f64) -> f64;
    fn nearest_away(self) -> f64;
}
impl PortableFloat for f64 {
    #[inline]
    fn fused_add(self, b: f64, c: f64) -> f64 {
        #[cfg(all(target_os = "windows", target_env = "gnu"))]
        {
            crate::dyadic::software_fma(self, b, c)
        }
        #[cfg(not(all(target_os = "windows", target_env = "gnu")))]
        {
            self.mul_add(b, c)
        }
    }
    #[inline]
    fn nearest_away(self) -> f64 {
        // A value below 0.5 must never be promoted via rounded x+0.5.
        let bits = self.to_bits();
        let e = ((bits >> 52) & 0x7ff) as i32 - 1023;
        let sign = bits & (1_u64 << 63);
        if e >= 52 {
            return self;
        }
        if e < -1 {
            return f64::from_bits(sign);
        }
        if e == -1 {
            return f64::from_bits(sign | 1.0f64.to_bits());
        }
        let shift = (52 - e) as u32;
        let mask = (1_u64 << shift) - 1;
        let up = (bits & mask) >= (1_u64 << (shift - 1));
        f64::from_bits((bits & !mask) + if up { 1_u64 << shift } else { 0 })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn raw(v: &str) -> f64 {
        f64::from_bits(u64::from_str_radix(v.trim_start_matches('\u{feff}'), 16).unwrap())
    }
    #[test]
    fn frozen_binary64_fma_reference() {
        let mut n = 0;
        for row in include_str!("../tests/platform-fma-frozen.tsv").lines() {
            let v = row.split_ascii_whitespace().map(raw).collect::<Vec<_>>();
            if v.is_empty() {
                continue;
            }
            assert_eq!(v.len(), 4);
            assert_eq!(
                crate::dyadic::software_fma(v[0], v[1], v[2]).to_bits(),
                v[3].to_bits(),
                "row {n}"
            );
            assert_eq!(
                v[0].fused_add(v[1], v[2]).to_bits(),
                v[3].to_bits(),
                "native route row {n}"
            );
            n += 1;
        }
        assert_eq!(n, 609);
    }
    #[test]
    fn fused_nonfinite_specials_do_not_treat_finite_products_as_rounded_infinities() {
        for a in [f64::MAX, -f64::MAX] {
            for b in [f64::MAX, -f64::MAX] {
                for c in [f64::INFINITY, f64::NEG_INFINITY] {
                    assert_eq!(crate::dyadic::software_fma(a, b, c).to_bits(), c.to_bits());
                    assert_eq!(a.fused_add(b, c).to_bits(), c.to_bits());
                }
            }
        }
        for a in [f64::INFINITY, f64::NEG_INFINITY] {
            for b in [0., -0.] {
                assert!(crate::dyadic::software_fma(a, b, 1.).is_nan());
            }
            assert_eq!(crate::dyadic::software_fma(a, 1., a).to_bits(), a.to_bits());
            assert!(crate::dyadic::software_fma(a, 1., -a).is_nan());
        }
        assert!(crate::dyadic::software_fma(f64::NAN, 1., f64::INFINITY).is_nan());
    }
    #[test]
    fn frozen_binary64_round_reference() {
        let mut n = 0;
        for row in include_str!("../tests/platform-round-frozen.tsv").lines() {
            let v = row.split_ascii_whitespace().map(raw).collect::<Vec<_>>();
            if v.is_empty() {
                continue;
            }
            assert_eq!(v[0].nearest_away().to_bits(), v[1].to_bits(), "row {n}");
            n += 1;
        }
        assert_eq!(n, 828);
    }
}
