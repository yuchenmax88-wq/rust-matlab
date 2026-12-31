// Independent fixed 2^-2148 grid. 68 words cover every finite binary64
// pair product (up to bit 4195), addition and exact difference. No
// product implementation imported; literal unsigned big-integer bit fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Natural([u64; 68]);
impl Natural {
    fn zero() -> Self {
        Self([0; 68])
    }
    fn field(m: u128, shift: usize) -> Self {
        let mut r = Self::zero();
        for i in 0..128 {
            if (m >> i) & 1 != 0 {
                let bit = shift + i;
                r.0[bit / 64] |= 1u64 << (bit % 64);
            }
        }
        r
    }
    fn add(self, b: Self) -> Self {
        let mut r = Self::zero();
        let mut c = 0u128;
        for i in 0..68 {
            let z = u128::from(self.0[i]) + u128::from(b.0[i]) + c;
            r.0[i] = z as u64;
            c = z >> 64;
        }
        assert_eq!(c, 0);
        r
    }
    fn sub(self, b: Self) -> Self {
        let mut r = Self::zero();
        let mut borrow = false;
        for i in 0..68 {
            let (z, a) = self.0[i].overflowing_sub(b.0[i]);
            let (z, c) = z.overflowing_sub(u64::from(borrow));
            r.0[i] = z;
            borrow = a || c;
        }
        assert!(!borrow);
        r
    }
}
impl Ord for Natural {
    fn cmp(&self, b: &Self) -> std::cmp::Ordering {
        self.0.iter().rev().cmp(b.0.iter().rev())
    }
}
impl PartialOrd for Natural {
    fn partial_cmp(&self, b: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(b))
    }
}
fn raw_mag(x: f64) -> (u64, usize) {
    assert!(x.is_finite());
    let bits = x.to_bits();
    let e = ((bits >> 52) & 2047) as usize;
    let m = bits & ((1 << 52) - 1);
    if e == 0 {
        (m, 0)
    } else {
        (m | (1 << 52), e - 1)
    }
}
fn mag(x: f64) -> Natural {
    let (m, s) = raw_mag(x);
    Natural::field(u128::from(m), s + 1074)
}
fn prod(a: f64, b: f64) -> Natural {
    let (m, s) = raw_mag(a);
    let (n, t) = raw_mag(b);
    Natural::field(u128::from(m) * u128::from(n), s + t)
}
fn diff(a: f64, b: f64) -> Natural {
    let x = mag(a);
    let y = mag(b);
    if a.is_sign_negative() != b.is_sign_negative() {
        x.add(y)
    } else if x >= y {
        x.sub(y)
    } else {
        y.sub(x)
    }
}
fn independently_directed_bounds(c: f64, f: f64, atol: f64, rtol: f64) -> (f64, f64) {
    let d = diff(c, f);
    let mut u = (c - f).abs();
    assert!(u.is_finite());
    if mag(u) < d {
        u = f64::from_bits(u.to_bits() + 1);
    }
    let m = c.abs().max(f.abs());
    let exact = prod(m, rtol);
    let mut p = m * rtol;
    assert!(p.is_finite());
    if mag(p) != exact && p > 0. {
        p = f64::from_bits(p.to_bits() - 1);
    }
    let threshold = mag(atol).add(mag(p));
    let mut l = atol + p;
    assert!(l.is_finite());
    if mag(l) > threshold {
        l = f64::from_bits(l.to_bits() - 1);
    }
    assert!(mag(u) >= d);
    assert!(mag(l) <= mag(atol).add(exact));
    (u, l)
}
fn independent_worst(
    coarse: &[f64],
    fine: &[f64],
    nodes: u64,
    t: NativeMnaAdaptiveBeToleranceV1,
) -> (usize, u64, u64) {
    let mut worst: Option<(usize, f64, f64)> = None;
    for (i, (&c, &f)) in coarse.iter().zip(fine).enumerate() {
        let a = if (i as u64) < nodes {
            t.absolute_v
        } else {
            t.absolute_a
        };
        let (u, l) = independently_directed_bounds(c, f, a, t.relative);
        assert!(l > 0.);
        if worst.is_none_or(|(_, pu, pl)| prod(u, pl) > prod(pu, l)) {
            worst = Some((i, u, l));
        }
    }
    let (i, u, l) = worst.unwrap();
    (i, u.to_bits(), l.to_bits())
}
fn greatest_upper(coarse: &[f64], fine: &[f64]) -> f64 {
    coarse
        .iter()
        .zip(fine)
        .map(|(&c, &f)| independently_directed_bounds(c, f, 1., 0.).0)
        .fold(0., f64::max)
}
#[test]
fn arbitrary_binary64_reference_self_checks() {
    // Tiny RCL coordinate differences are not discarded; minsub against 0,
    // cancellation across signed signs, and rounded-up relative threshold.
    let sub = f64::from_bits(1);
    assert_eq!(diff(0., sub), mag(sub));
    assert_eq!(diff(-sub, sub), mag(f64::from_bits(2)));
    let a = f64::from_bits((7. / 16.0f64).to_bits() - 1);
    let (u, l) = independently_directed_bounds(0.5, 1., a, 1. / 16.);
    assert_eq!(u, 0.5);
    assert_eq!(l, f64::from_bits(0.5f64.to_bits() - 1));
    let (u, l) = independently_directed_bounds(0.5, 1., 7. / 16., 1. / 16.);
    assert_eq!((u, l), (0.5, 0.5));
    assert!(prod(f64::MAX, f64::MAX) > prod(f64::MAX, 1.));
    let (u, l) = independently_directed_bounds(0., sub, sub, 0.5);
    assert_eq!((u, l), (sub, sub));
    // Exact ratio tie between V/A with different positive bounds.
    let t = NativeMnaAdaptiveBeToleranceV1 {
        absolute_v: 0.25,
        absolute_a: 0.5,
        relative: 0.,
    };
    assert_eq!(independent_worst(&[0., 0.], &[0.25, 0.5], 1, t).0, 0);
}
