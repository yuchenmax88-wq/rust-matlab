//! Exact Gaussian residue proofs by power-of-two Galois class.
use crate::dyadic::ExactSum;
// n is a nonzero power of two, k<n. gcd(n,k)=2^min(v2(k),log2(n)).
// trailing_zeros(0)=word bits, so k=0 enters q=1,h=0 without a shift overflow.
fn class_index(n: usize, k: usize) -> (usize, usize) {
    debug_assert!(n.is_power_of_two() && k < n);
    let l = n.trailing_zeros();
    let gshift = k.trailing_zeros().min(l);
    let order = l - gshift;
    let h = k >> gshift;
    (order as usize, if order >= 2 { (h % 4 - 1) / 2 } else { 0 })
}
fn rotate(a: f64, b: f64, t: usize) -> (f64, f64) {
    match t % 4 {
        0 => (a, b),
        1 => (-b, a),
        2 => (-a, -b),
        _ => (b, -a),
    }
}
fn stream_zero(re: &[f64], im: &[f64], q: usize, h: usize, inv: bool, comp: usize) -> bool {
    let n = re.len();
    if q < 4 {
        let mut sums = [ExactSum::default(), ExactSum::default()];
        for (j, (&a, &b)) in re.iter().zip(im).enumerate() {
            let (a, b) = if q == 2 && j % 2 == 1 {
                (-a, -b)
            } else {
                (a, b)
            };
            sums[0].push(a);
            sums[1].push(b);
        }
        return sums[comp].is_exact_zero();
    }
    let p = q / 4;
    // h^-1 mod p: for p=1 residue 0; p power of two, hence prime to 3.
    let ih = if p == 1 {
        0
    } else if h == 1 {
        1
    } else if p % 3 == 1 {
        (2 * p + 1) / 3
    } else {
        (p + 1) / 3
    };
    debug_assert_eq!(h * ih % p, 1 % p);
    let exponent = |j: usize| {
        let f = j * h % q;
        if inv { f } else { (q - f) % q }
    };
    for r in 0..p {
        let jr = ih * r % p;
        let first = if inv { jr } else { (p - jr) % p };
        let second = (p - first) % p;
        let mut sums = [ExactSum::default(), ExactSum::default()];
        // e mod p=r, then -e mod p=r. Every original contribution appears
        // exactly once in its respective stream across the r loop.
        for j in (first..n).step_by(p) {
            let e = exponent(j);
            debug_assert_eq!(e % p, r);
            let (a, b) = rotate(re[j], im[j], e / p);
            sums[0].push(a);
            sums[1].push(b);
        }
        for j in (second..n).step_by(p) {
            let e = (q - exponent(j)) % q;
            debug_assert_eq!(e % p, r);
            let (a, b) = if comp == 0 {
                (re[j], -im[j])
            } else {
                (-re[j], im[j])
            };
            let (a, b) = rotate(a, b, e / p);
            sums[0].push(a);
            sums[1].push(b);
        }
        if sums.iter().any(|s| !s.is_exact_zero()) {
            return false;
        }
    }
    true
}
pub(super) fn group_cost(n: usize) -> Option<u64> {
    if n == 0 || n > 1024 || !n.is_power_of_two() {
        return None;
    }
    // Scan + returned flags, then each order class and each component.
    // Each proof max 4N scalar pushes, fixed-limb scans and modular loops.
    let mut work = (n as u64).checked_mul(8)?;
    let mut q = 1;
    while q <= n {
        let p = (q / 4).max(1) as u64;
        let each = (n as u64)
            .checked_mul(512)?
            .checked_add(p.checked_mul(256)?)?
            .checked_add(128)?;
        let reps = if q >= 4 { 2 } else { 1 };
        work = work.checked_add(each.checked_mul(2 * reps)?)?;
        q *= 2;
    }
    Some(work)
}
pub(super) fn grouped_flags(
    re: &[f64],
    im: &[f64],
    inv: bool,
    work: &mut u64,
) -> Option<Vec<[bool; 2]>> {
    let n = re.len();
    if im.len() != n {
        return None;
    }
    *work = work.checked_sub(group_cost(n)?)?;
    if re.iter().chain(im).any(|x| !x.is_finite()) {
        return None;
    }
    // q exponents 0..10, representative h%4=1 or3; q1/2 use slot0.
    let mut flags = [[[false; 2]; 2]; 11];
    for (s, order_flags) in flags
        .iter_mut()
        .enumerate()
        .take(n.trailing_zeros() as usize + 1)
    {
        let q = 1usize << s;
        let count = if q >= 4 { 2 } else { 1 };
        for (slot, class_flags) in order_flags.iter_mut().enumerate().take(count) {
            let h = if q == 1 { 0 } else { 1 + 2 * slot };
            for (comp, value) in class_flags.iter_mut().enumerate() {
                *value = stream_zero(re, im, q, h, inv, comp);
            }
        }
    }
    Some(
        (0..n)
            .map(|k| {
                let (order, slot) = class_index(n, k);
                flags[order][slot]
            })
            .collect(),
    )
}

#[cfg(test)]
mod class_tests {
    use super::*;
    #[test]
    fn frozen_euclidean_map_full_power_scope() {
        let mut nrows = 0;
        for line in include_str!("../../validation/fft-zero-class/map.tsv").lines() {
            let f = line
                .split('\t')
                .map(|x| x.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(class_index(f[0], f[1]), (f[2], f[3]));
            nrows += 1;
        }
        assert_eq!(nrows, 4095);
        // Mapping-only hypothetical 2048 proof is not an admission change.
        assert!(group_cost(2048).is_none());
    }
    #[test]
    fn frozen_exact_zero_matches_old_magnitude() {
        let mut count = 0;
        let mut zero = 0;
        for line in include_str!("../../validation/fft-zero-class/zeros.tsv").lines() {
            let (a, flag) = line.split_once('\t').unwrap();
            let mut s = ExactSum::default();
            for v in a.split(',').filter(|v| !v.is_empty()) {
                s.push(f64::from_bits(u64::from_str_radix(v, 16).unwrap()));
            }
            let expected = flag == "1";
            assert_eq!(s.is_exact_zero(), expected, "case {count}");
            assert_eq!(s.is_exact_zero(), s.magnitude().iter().all(|&w| w == 0));
            count += 1;
            zero += usize::from(expected);
        }
        assert_eq!((count, zero), (568, 149));
    }
    #[test]
    fn inherited_independent_galois_masks() {
        let lane = |s: &str| {
            s.split(',')
                .map(|x| f64::from_bits(u64::from_str_radix(x, 16).unwrap()))
                .collect::<Vec<_>>()
        };
        let mut cases = 0;
        let mut flags = 0;
        for line in include_str!("../../validation/fft-zero-class/galois.tsv").lines() {
            let f = line.split('\t').collect::<Vec<_>>();
            let n = f[0].parse::<usize>().unwrap();
            let a = lane(f[2]);
            let b = lane(f[3]);
            let mut work = group_cost(n).unwrap();
            let out = grouped_flags(&a, &b, f[1] == "1", &mut work).unwrap();
            assert_eq!(work, 0);
            let e = f[4].as_bytes();
            for k in 0..n {
                assert_eq!(
                    out[k],
                    [e[k * 2] == b'1', e[k * 2 + 1] == b'1'],
                    "case {cases} bin {k}"
                );
            }
            cases += 1;
            flags += 2 * n;
        }
        assert_eq!((cases, flags), (328, 37792));
    }
}
