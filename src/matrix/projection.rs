//! Original-coordinate projection onto one nonzero real or complex line.
//! A general rectangular design is never reduced to normal equations here.
use super::{
    Matrix, WORK,
    contraction::{Grid, ceil_log},
};
use crate::{
    Result,
    dyadic::{Bins, add_product, parts},
};
use std::cmp::Ordering;
type Total = Bins<67>;
fn append(acc: &mut Total, x: f64, y: f64) {
    let (s, a, e) = parts(x);
    let (t, b, f) = parts(y);
    if a != 0 && b != 0 {
        add_product(acc.side(s != t), e + f, u128::from(a) * u128::from(b));
    }
}
// Strip zero whole words independently. At most 100000 finite products occupy
// 4213 bits of the 2^-2148 grid. Alignment plus a 53-bit quotient and a
// midpoint comparison occupy at most 4268 bits, inside the same 67 limbs.
#[derive(Clone)]
struct Mag {
    w: [u64; 67],
    used: usize,
}
impl Mag {
    fn from(mut w: [u64; 67]) -> (Self, i32) {
        let hi = w.iter().rposition(|v| *v != 0).map_or(0, |i| i + 1);
        let lo = w[..hi].iter().position(|v| *v != 0).unwrap_or(hi);
        w.copy_within(lo..hi, 0);
        (Self { w, used: hi - lo }, (64 * lo) as i32)
    }
    fn bits(&self) -> usize {
        if self.used == 0 {
            0
        } else {
            64 * self.used - self.w[self.used - 1].leading_zeros() as usize
        }
    }
    fn cmp(&self, b: &Self) -> Ordering {
        self.used.cmp(&b.used).then_with(|| {
            self.w[..self.used]
                .iter()
                .rev()
                .cmp(b.w[..b.used].iter().rev())
        })
    }
    fn shift(&mut self, n: usize) {
        if n == 0 || self.used == 0 {
            return;
        }
        let (d, b) = (n / 64, n % 64);
        self.w.copy_within(0..self.used, d);
        self.w[..d].fill(0);
        self.used += d;
        if b != 0 {
            let mut c = 0;
            for v in &mut self.w[d..self.used] {
                let old = *v;
                *v = (old << b) | c;
                c = old >> (64 - b);
            }
            if c != 0 {
                self.w[self.used] = c;
                self.used += 1;
            }
        }
    }
    fn minus(&mut self, b: &Self) {
        debug_assert!(!self.cmp(b).is_lt());
        let mut borrow = false;
        for i in 0..self.used {
            let (v, x) = self.w[i].overflowing_sub(if i < b.used { b.w[i] } else { 0 });
            let (w, y) = v.overflowing_sub(u64::from(borrow));
            self.w[i] = w;
            borrow = x || y;
        }
        debug_assert!(!borrow);
        while self.used != 0 && self.w[self.used - 1] == 0 {
            self.used -= 1;
        }
    }
    fn times(&self, k: u64) -> Self {
        let mut out = Self {
            w: [0; 67],
            used: self.used,
        };
        let mut c = 0u128;
        for (dst, &v) in out.w.iter_mut().zip(&self.w[..self.used]) {
            let x = u128::from(v) * u128::from(k) + c;
            *dst = x as u64;
            c = x >> 64;
        }
        if c != 0 {
            out.w[out.used] = c as u64;
            out.used += 1;
        }
        out
    }
    fn word(&self, i: usize) -> u64 {
        if i < self.used { self.w[i] } else { 0 }
    }
    fn window(&self, s: usize) -> u64 {
        let (q, b) = (s / 64, s % 64);
        let low = self.word(q) >> b;
        if b == 0 {
            low
        } else {
            low | (self.word(q + 1) << (64 - b))
        }
    }
}
fn lower() -> String {
    "nonzero line projection below rounding range".into()
}
fn upper() -> String {
    "line projection outside finite range".into()
}
// Exact signed binary64 ratio p/q: estimate the integer significand from
// the denominator's top 64 bits, then certify/correct it on all original bits.
// If s>0, Qh=floor(q/2^s)>=2^63. At <=53 output bits the overestimate
// is <2^53/2^63<1, so its floor is either the right integer or one above.
fn quotient(sum: &Total, den: &Mag, exp: i32) -> Result<f64> {
    let (sign, p) = sum.sign_magnitude();
    if sign.is_eq() {
        return Ok(0.);
    }
    let (sb, mut q) = ((u64::from(sign.is_lt()) << 63), den.clone());
    let (mut p, pe) = Mag::from(p);
    let gap = p.bits() as i32 - q.bits() as i32;
    if gap > 0 {
        q.shift(gap as usize);
    } else {
        p.shift((-gap) as usize);
    }
    let mut e = pe - exp + gap;
    if p.cmp(&q).is_lt() {
        p.shift(1);
        e -= 1;
    }
    if e > 1023 {
        return Err(upper());
    }
    if e < -1075 {
        return Err(lower());
    }
    if e == -1075 {
        return if p.cmp(&q).is_eq() {
            Err(lower())
        } else {
            Ok(f64::from_bits(sb | 1))
        };
    }
    let d = (e + 1075).min(53) as usize;
    p.shift(d - 1);
    let s = q.bits().saturating_sub(64);
    let top = q.window(s);
    let high = u128::from(p.window(s)) | (u128::from(p.window(s + 64)) << 64);
    let mut sig = (high / u128::from(top)) as u64;
    let mut prod = q.times(sig);
    if p.cmp(&prod).is_lt() {
        sig -= 1;
        prod.minus(&q);
    }
    p.minus(&prod);
    debug_assert!(p.cmp(&q).is_lt());
    if e == 1023 && sig == (1 << 53) - 1 && p.used != 0 {
        return Err(upper());
    }
    p.shift(1);
    let cmp = p.cmp(&q);
    sig += u64::from(cmp.is_gt() || (cmp.is_eq() && sig & 1 != 0));
    // For subnormals the integer significand is the entire raw magnitude.
    let raw = if e < -1022 {
        sig
    } else {
        (((e + 1022) as u64) << 52) + sig
    };
    Ok(f64::from_bits(sb | raw))
}
fn exact_grid(g: Grid, m: usize) -> bool {
    g.hi == 0 || (g.lo >= 1074 && g.hi + ceil_log(m) <= 3172 && g.width() + ceil_log(m) <= 53)
}
impl Matrix {
    // Real: a single column. Complex: the caller constructed [ar -ai; ai ar]
    // from ONE original column. The two lanes are exactly orthogonal with
    // identical squared norm. Never infer orthogonality from approximate data.
    pub(super) fn project_line(&self, b: &Self) -> Result<Self> {
        let (m, n) = self.dims();
        let p = b.cols;
        debug_assert!(n == 1 || n == 2);
        if b.rows != m {
            return Err("solve: A and B need the same row count".into());
        }
        if m * n > WORK / (n + p) {
            return Err("solve work limit".into());
        }
        let ag = Grid::of(self);
        if ag.hi == 0 {
            return Err("singular zero matrix".into());
        }
        // After division by its largest component, a nonzero column has
        // norm >=1 and the original 16*m*eps rank threshold is <1.
        let mut out = Self::fill(n, p, 0.)?;
        if exact_grid(ag.times(ag), m) && exact_grid(ag.times(Grid::of(b)), m) {
            // Every individual product and every signed partial, including
            // the norm, is exactly representable on the proven binary grid.
            let den = self.data.chunks(n).map(|r| r[0] * r[0]).sum::<f64>();
            for (ar, br) in self.data.chunks(n).zip(b.data.chunks(p)) {
                for (&a, lane) in ar.iter().zip(out.data.chunks_mut(p)) {
                    for (z, &v) in lane.iter_mut().zip(br) {
                        *z += a * v;
                    }
                }
            }
            let mut edge_den = None;
            for z in &mut out.data {
                let q = *z / den;
                *z = if *z == 0. {
                    0.
                } else if !q.is_finite() || q.abs() == f64::MAX || q == 0. {
                    // Both accumulations are already exact f64. Check the final
                    // strict range without scanning or charging the input terms twice.
                    let (d, shift) = edge_den.get_or_insert_with(|| {
                        let mut t = Total::default();
                        append(&mut t, den, 1.);
                        Mag::from(t.sign_magnitude().1)
                    });
                    let mut t = Total::default();
                    append(&mut t, *z, 1.);
                    quotient(&t, d, *shift)?
                } else {
                    q
                };
            }
            return Ok(out);
        }
        let mut norm = Total::default();
        for r in self.data.chunks(n) {
            append(&mut norm, r[0], r[0]);
        }
        let (_, mag) = norm.sign_magnitude();
        let (den, e) = Mag::from(mag);
        for k in 0..n {
            for j in 0..p {
                let mut sum = Total::default();
                for (a, bb) in self.data.chunks(n).zip(b.data.chunks(p)) {
                    append(&mut sum, a[k], bb[j]);
                }
                out[(k, j)] = quotient(&sum, &den, e)?;
            }
        }
        Ok(out)
    }
    pub(crate) fn project_complex_line(&self, b: &Self) -> Result<Self> {
        debug_assert_eq!(self.cols, 2);
        self.project_line(b)
    }
}

// Co-observed with the pre-existing normalization pass. A nonzero original
// design row must have exactly one owner; overlaps discard this certificate,
// even when an off-diagonal product would round to zero. A generic sufficient
// proof of pairwise exact column orthogonality, not an identity-matrix test.
#[derive(Clone, Copy)]
pub(super) enum Domain {
    Real,
    ComplexBlock,
}
pub(super) struct Split {
    planes: usize,
    support: Vec<Vec<usize>>,
    signs: Vec<u8>,
    chosen: Vec<bool>,
}
impl Split {
    pub(super) fn new(n: usize, p: usize, mode: Domain) -> Self {
        let planes = if matches!(mode, Domain::ComplexBlock) {
            2
        } else {
            1
        };
        Self {
            planes,
            support: vec![Vec::new(); n / planes],
            signs: vec![0; n * p],
            chosen: vec![false; p],
        }
    }
    pub(super) fn pair(&self, first: usize, second: usize) -> bool {
        self.planes == 2 && second == first + self.support.len()
    }
    pub(super) fn observe(&mut self, i: usize, m: usize, parts: &[(usize, bool)], row: &[f64]) {
        if i < m / self.planes {
            let k = parts[0].0 % self.support.len();
            self.support[k].push(i);
        }
        for &(k, neg) in parts {
            for (j, (&b, seen)) in row.iter().zip(&mut self.signs[k * row.len()..]).enumerate() {
                if b != 0. && !self.chosen[j] {
                    *seen |= if b.is_sign_negative() == neg { 1 } else { 2 };
                    self.chosen[j] = *seen == 3;
                }
            }
        }
    }
    pub(super) fn any(&self) -> bool {
        self.chosen.iter().any(|v| *v)
    }
    pub(super) fn selected(&self, j: usize) -> bool {
        self.chosen[j]
    }
    pub(super) fn finish(self, a: &Matrix, b: &Matrix, output: &mut [f64]) -> Result<()> {
        let lanes: Vec<_> = self
            .chosen
            .iter()
            .enumerate()
            .filter_map(|(j, v)| v.then_some(j))
            .collect();
        let q = lanes.len();
        // Full original-design coefficient QR has already passed its original
        // rank guard. Only selected RHS reflectors/substitutions were skipped.
        // For t=1/2 real planes, their m*n*q interactions cover at most
        // m*(1+t*q) line interactions: n>=2*t, q>=1 and supports disjoint.
        // Reconstruct the original single-complex-column block exactly;
        // real and imaginary coefficients share its squared norm. An absent column
        // cannot reach here: the original coefficient QR would have refused.
        let t = self.planes;
        let groups = self.support.len();
        for (k, rows) in self.support.into_iter().enumerate() {
            debug_assert!(!rows.is_empty());
            let mut av = Vec::with_capacity(rows.len() * t * t);
            let mut bv = Vec::with_capacity(rows.len() * t * q);
            for v in 0..t {
                for &i in &rows {
                    let i = i + v * (a.rows / t);
                    av.extend((0..t).map(|w| a[(i, k + w * groups)]));
                    bv.extend(lanes.iter().map(|&j| b[(i, j)]));
                }
            }
            let values = Matrix::new(rows.len() * t, t, av)?.project_line(&Matrix::new(
                rows.len() * t,
                q,
                bv,
            )?)?;
            for v in 0..t {
                for (z, &j) in lanes.iter().enumerate() {
                    output[(k + v * groups) * b.cols + j] = values[(v, z)];
                }
            }
        }
        Ok(())
    }
}

// All original column loadings must be zero. Preflight the complete cost
// before opening any lane. A nonzero first column excludes the lane exactly.
pub(super) fn repair_null(a: &Matrix, b: &Matrix, x: &mut Matrix) {
    let (m, n) = a.dims();
    let p = b.cols;
    // The numerator is 6H <= 6*WORK, safe on the supported 32-bit target.
    let h = n * (n + 1) * (3 * m - n + 1) / 6;
    // Reserve full old coefficient QR, every RHS reflector and every RHS
    // back substitution: their original combined count is h + m*n*p.
    // The expression still has the old bound m*n*(n+p).
    let mut left = m * n * n - h;
    let worst = n + m * n;
    for j in 0..p {
        if left < worst {
            break;
        }
        left -= n;
        let mut differs = false;
        for k in 0..n {
            differs |= x[(k, j)] != 0.;
        }
        if !differs {
            continue;
        }
        let mut null = true;
        for k in 0..n {
            left -= m;
            let mut dot = Total::default();
            for i in 0..m {
                let v = a[(i, k)];
                if v != 0. {
                    append(&mut dot, v, b[(i, j)]);
                }
            }
            if !dot.is_exact_zero() {
                null = false;
                break;
            }
        }
        // The full original design has passed QR's original rank check.
        // A'*b=0 implies ||Ax-b||²=||Ax||²+||b||². With full rank x=0
        // is the unique minimizer. The explicit complex block tests BOTH
        // real and imaginary parts of the original conjugated loadings.
        if null {
            for k in 0..n {
                x[(k, j)] = 0.;
            }
        }
    }
}

#[cfg(test)]
mod split_tests {
    use super::*;
    #[test]
    fn disjoint_observations_preserve_small_real_loading_after_cancellation() {
        let m = 2f64.powi(600);
        let a = Matrix::new(6, 2, vec![1., 0., 1., 0., 1., 0., 0., 2., 0., 2., 0., 2.]).unwrap();
        let b = Matrix::new(6, 2, vec![m, 1., 1., 2., -m, 3., -m, 2., 2., 4., m, 6.]).unwrap();
        let x = a.solve_script(&b).unwrap();
        assert_eq!(x[(0, 0)], 1. / 3.);
        assert_eq!(x[(1, 0)], 1. / 3.);
        assert!((x[(0, 1)] - 2.).abs() < 1e-14 && (x[(1, 1)] - 2.).abs() < 1e-14);
    }

    #[test]
    fn complex_disjoint_phases_share_the_original_conjugate_projection() {
        // Original complex columns are supported on disjoint rows: three
        // 1+i samples on the first, three 2-i samples on the second.
        let h = 2f64.powi(600);
        let mut a = Matrix::fill(12, 4, 0.).unwrap();
        let mut b = Matrix::fill(12, 1, 0.).unwrap();
        for (i, (re, im, br, bi)) in [
            (1., 1., h, h),
            (1., 1., 3., 1.),
            (1., 1., -h, -h),
            (2., -1., -h, h),
            (2., -1., 2., 4.),
            (2., -1., h, -h),
        ]
        .into_iter()
        .enumerate()
        {
            let k = usize::from(i >= 3);
            a[(i, k)] = re;
            a[(i, k + 2)] = -im;
            a[(i + 6, k)] = im;
            a[(i + 6, k + 2)] = re;
            b[(i, 0)] = br;
            b[(i + 6, 0)] = bi;
        }
        let x = a.solve_complex_tall(&b).unwrap();
        assert_eq!(x.data, [4. / 6., 0., -2. / 6., 10. / 15.]);
    }
    #[test]
    fn exact_split_retains_original_global_rank_gate_and_true_underflow_refusal() {
        let h = 2f64.powi(600);
        let a = Matrix::new(5, 2, vec![h, 0., -h, 0., 1., 0., 0., h, 0., -h]).unwrap();
        let b = Matrix::new(5, 1, vec![h, h, f64::from_bits(1), h, h]).unwrap();
        assert!(
            a.solve_script(&b)
                .unwrap_err()
                .contains("below rounding range")
        );
        let tiny = 2f64.powi(-900);
        let a = Matrix::new(4, 2, vec![1., 0., 0., tiny, 1., 0., 0., tiny]).unwrap();
        let b = Matrix::new(4, 1, vec![h, h, -h, -h]).unwrap();
        assert!(a.solve_script(&b).unwrap_err().contains("rank deficient"));
    }
}

#[cfg(test)]
mod null_tests {
    use super::*;
    fn repeated(scale: f64) -> Matrix {
        let w = [2., 1., 0., 1., 2., 1., 0., 1., 2.];
        Matrix::new(6, 3, w.into_iter().chain(w).map(|v| v * scale).collect()).unwrap()
    }
    #[test]
    fn entire_original_null_loading_is_zero_even_if_individual_products_overflow() {
        let v = 2f64.powi(650);
        let b = Matrix::new(6, 1, vec![v, -v, v, -v, v, -v]).unwrap();
        let x = repeated(v).solve_script(&b).unwrap();
        assert_eq!(x.data, [0., 0., 0.]);
        // Exact rank deficiency must continue to refuse rather than returning a zero vector.
        let a = Matrix::new(6, 3, vec![1.; 18]).unwrap();
        assert!(a.solve_script(&b).unwrap_err().contains("rank deficient"));
    }
    #[test]
    fn nonzero_original_products_below_the_binary64_range_are_not_a_null_lane() {
        let s = 2f64.powi(-800);
        let v = 2f64.powi(600);
        let mut raw = repeated(1.).data;
        raw.extend([s, s, 0.]);
        let a = Matrix::new(7, 3, raw).unwrap();
        let b = Matrix::new(7, 1, vec![v, -v, v, -v, v, -v, s]).unwrap();
        let old = a.solve(&b).unwrap();
        assert!(old.data.iter().any(|&x| x != 0.));
        assert_eq!(a.solve_script(&b).unwrap().data, old.data);
    }
    #[test]
    fn a_null_probe_short_of_budget_does_not_replace_the_old_result() {
        let a = Matrix::new(4, 2, vec![2., 1., 1., 2., 2., 1., 1., 2.]).unwrap();
        let v = 2f64.powi(600);
        let b = Matrix::new(4, 1, vec![v, v, -v, -v]).unwrap();
        let mut candidate = Matrix::new(2, 1, vec![1., -1.]).unwrap();
        repair_null(&a, &b, &mut candidate);
        assert_eq!(candidate.data, [1., -1.]);
    }
}
