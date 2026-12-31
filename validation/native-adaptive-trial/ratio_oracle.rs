// Include in original public V module. Exact dyadic lattice only for the
// predeclared small finite examples. Integer continued fractions compare
// ratios without multiplying two 80-bit magnitudes.
fn ratio_order(mut a: i128, mut b: i128, mut c: i128, mut d: i128) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    assert!(a >= 0 && b > 0 && c >= 0 && d > 0);
    let mut inverted = false;
    loop {
        let qa = a / b;
        let qc = c / d;
        if qa != qc {
            let o = qa.cmp(&qc);
            return if inverted { o.reverse() } else { o };
        }
        let ra = a % b;
        let rc = c % d;
        let o = match (ra == 0, rc == 0) {
            (true, true) => Some(Ordering::Equal),
            (true, false) => Some(Ordering::Less),
            (false, true) => Some(Ordering::Greater),
            (false, false) => None,
        };
        if let Some(o) = o {
            return if inverted { o.reverse() } else { o };
        }
        (a, b, c, d) = (b, ra, d, rc);
        inverted = !inverted;
    }
}
fn independent_worst(
    coarse: &[f64],
    fine: &[f64],
    nodes: u64,
    t: NativeMnaAdaptiveBeToleranceV1,
) -> (usize, u64, u64) {
    use std::cmp::Ordering;
    let mut worst: Option<(usize, f64, f64)> = None;
    for (i, (&c, &f)) in coarse.iter().zip(fine).enumerate() {
        // The exact difference in this fixture grid is evaluated independently.
        let true_diff = (dyadic(c) - dyadic(f)).abs();
        let rounded = (c - f).abs();
        let upper = if dyadic(rounded) < true_diff {
            f64::from_bits(rounded.to_bits() + 1)
        } else {
            rounded
        };
        assert!(dyadic(upper) >= true_diff);
        let a = if (i as u64) < nodes {
            t.absolute_v
        } else {
            t.absolute_a
        };
        let m = c.abs().max(f.abs());
        // Multiplication by 1/16 is exact for all predeclared normal values.
        let product = if t.relative == 0. {
            0.
        } else {
            assert_eq!(t.relative, 1. / 16.);
            m / 16.
        };
        assert_eq!(
            16 * dyadic(product),
            if t.relative == 0. { 0 } else { dyadic(m) }
        );
        let exact = dyadic(a) + dyadic(product);
        let rounded = a + product;
        let lower = if dyadic(rounded) > exact {
            f64::from_bits(rounded.to_bits() - 1)
        } else {
            rounded
        };
        assert!(dyadic(lower) <= exact && lower > 0.);
        if worst.is_none_or(|(_, pu, pl)| {
            ratio_order(dyadic(upper), dyadic(lower), dyadic(pu), dyadic(pl)) == Ordering::Greater
        }) {
            worst = Some((i, upper, lower));
        }
    }
    let (i, u, l) = worst.unwrap();
    (i, u.to_bits(), l.to_bits())
}
