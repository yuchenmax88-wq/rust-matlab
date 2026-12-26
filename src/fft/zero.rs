//! Exact Gaussian residue proofs by power-of-two Galois class.
use crate::dyadic::ExactSum;
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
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
        return sums[comp].magnitude().iter().all(|&w| w == 0);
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
        if sums.iter().any(|s| s.magnitude().iter().any(|&w| w != 0)) {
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
                let g = gcd(n, k);
                let q = n / g;
                let h = k / g;
                flags[q.trailing_zeros() as usize][if q >= 4 { (h % 4 - 1) / 2 } else { 0 }]
            })
            .collect(),
    )
}
